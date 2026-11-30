//! Atomic batch editing over a lossless document.
//!
//! [`Document::edit`] applies a batch of [`LineEdit`] values and returns a new
//! document. The original document is never mutated: an out-of-range index or
//! an unencodable character fails the whole batch and leaves the caller with
//! the original value.

use std::cmp::Reverse;

use crate::classify::{ScanState, UnitWidth, scan_line};
use crate::encoding::UnmappableCharacter;
use crate::{Document, Line, LineEnding, SourceEncoding};

/// One line edit, applied by [`Document::edit`].
///
/// Indices refer to the document as it was before the batch. Edits are applied
/// from the highest index down, so earlier edits never shift later ones.
///
/// A line index carries at most one meaningful edit: combining [`Remove`] with
/// another edit on the same index is a caller error.
///
/// [`Remove`]: LineEdit::Remove
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineEdit {
    /// Replace the line's content span.
    ///
    /// Prefix and suffix trivia (indentation, inline comments) and the line
    /// terminator are preserved. A line without a content span (blank or
    /// comment-only) is replaced whole, keeping its terminator.
    ReplaceContent {
        /// Zero-based line index.
        index: usize,
        /// New content text.
        text: String,
    },
    /// Insert a whole line before `index`.
    ///
    /// `index` may equal the line count to append. The new line inherits a
    /// neighbouring terminator; when the previous line has no terminator, it
    /// first gains an `LF` so the two lines do not run together.
    Insert {
        /// Zero-based insertion point.
        index: usize,
        /// New line text, without a terminator.
        text: String,
    },
    /// Remove the line at `index`.
    Remove {
        /// Zero-based line index.
        index: usize,
    },
}

impl LineEdit {
    /// Replace a line's content span.
    #[must_use]
    pub fn replace_content(index: usize, text: impl Into<String>) -> Self {
        Self::ReplaceContent {
            index,
            text: text.into(),
        }
    }

    /// Insert a whole line before `index`.
    #[must_use]
    pub fn insert(index: usize, text: impl Into<String>) -> Self {
        Self::Insert {
            index,
            text: text.into(),
        }
    }

    /// Remove the line at `index`.
    #[must_use]
    pub const fn remove(index: usize) -> Self {
        Self::Remove { index }
    }

    /// Return the index this edit targets.
    #[must_use]
    pub const fn index(&self) -> usize {
        match self {
            Self::ReplaceContent { index, .. }
            | Self::Insert { index, .. }
            | Self::Remove { index } => *index,
        }
    }
}

/// Line editing failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum EditError {
    /// A line index is out of bounds.
    #[error("line index {index} out of bounds (len {len})")]
    OutOfBounds {
        /// Requested index.
        index: usize,
        /// Number of lines the edit saw.
        len: usize,
    },
    /// The text cannot be represented in the document encoding.
    #[error(transparent)]
    Unmappable(#[from] UnmappableCharacter),
}

impl Document {
    /// Apply a batch of line edits atomically and return a new document.
    ///
    /// Edits are applied from the highest line index down, so each index refers
    /// to the document before the batch. Untouched lines keep their original
    /// bytes, and the encoding and BOM are preserved.
    ///
    /// A failed edit leaves the original document untouched: either every edit
    /// applies or none does.
    ///
    /// # Errors
    ///
    /// Returns [`EditError::OutOfBounds`] when a `ReplaceContent` or `Remove`
    /// index is not a line, or an `Insert` index is past the end, and
    /// [`EditError::Unmappable`] when the text cannot be encoded.
    pub fn edit(&self, edits: &[LineEdit]) -> Result<Self, EditError> {
        let bytes = self.render();
        let mut lines: Vec<Vec<u8>> = self
            .lines()
            .iter()
            .map(|line| bytes.get(line.span.clone()).unwrap_or_default().to_vec())
            .collect();

        let mut order: Vec<usize> = (0..edits.len()).collect();
        // Stable sort on the reversed index: equal indices keep the caller's
        // order, and higher indices apply first.
        order.sort_by_key(|&position| Reverse(edits.get(position).map_or(0, LineEdit::index)));
        for position in order {
            let Some(edit) = edits.get(position) else {
                continue;
            };
            apply_one(&mut lines, self.lines(), self.encoding(), edit)?;
        }

        let mut output = Vec::with_capacity(bytes.len());
        output.extend_from_slice(self.bom());
        for line in &lines {
            output.extend_from_slice(line);
        }
        Ok(Self::from_bytes_with(output, Some(self.encoding())))
    }
}

/// Apply one edit to the working line set.
fn apply_one(
    lines: &mut Vec<Vec<u8>>,
    meta: &[Line],
    encoding: SourceEncoding,
    edit: &LineEdit,
) -> Result<(), EditError> {
    match edit {
        LineEdit::ReplaceContent { index, text } => {
            let Some(line) = meta.get(*index) else {
                return Err(out_of_bounds(*index, meta.len()));
            };
            let terminator = line.terminator;
            let Some(target) = lines.get_mut(*index) else {
                return Err(out_of_bounds(*index, lines.len()));
            };
            *target = replace_content(target, terminator, encoding, text)?;
        }
        LineEdit::Insert { index, text } => {
            if *index > lines.len() {
                return Err(out_of_bounds(*index, lines.len()));
            }
            let terminator = inherited_terminator(meta, *index);
            // A final line without a terminator would swallow the new line.
            if let Some(previous) = index.checked_sub(1)
                && meta
                    .get(previous)
                    .is_some_and(|line| line.terminator == LineEnding::None)
                && let Some(target) = lines.get_mut(previous)
            {
                LineEnding::Lf.append_to(target, encoding);
            }
            let mut line = encoding.encode(text)?;
            terminator.append_to(&mut line, encoding);
            lines.insert(*index, line);
        }
        LineEdit::Remove { index } => {
            if *index >= lines.len() {
                return Err(out_of_bounds(*index, lines.len()));
            }
            lines.remove(*index);
        }
    }
    Ok(())
}

/// Replace a line's content span, keeping trivia and the terminator.
fn replace_content(
    line: &[u8],
    terminator: LineEnding,
    encoding: SourceEncoding,
    text: &str,
) -> Result<Vec<u8>, EditError> {
    let body_len = line.len().saturating_sub(terminator.byte_len(encoding));
    let (body, term) = line.split_at(body_len);
    let mut state = ScanState::default();
    let scanned = scan_line(body, UnitWidth::for_encoding(encoding), &mut state);
    let encoded = encoding.encode(text)?;

    let mut output = Vec::with_capacity(body.len().saturating_add(encoded.len()));
    if let Some(content) = scanned.content {
        output.extend_from_slice(body.get(..content.start).unwrap_or_default());
        output.extend_from_slice(&encoded);
        output.extend_from_slice(body.get(content.end..).unwrap_or_default());
    } else {
        output.extend_from_slice(&encoded);
    }
    output.extend_from_slice(term);
    Ok(output)
}

/// Terminator a newly inserted line inherits.
fn inherited_terminator(meta: &[Line], index: usize) -> LineEnding {
    let previous = index.checked_sub(1).and_then(|previous| meta.get(previous));
    let next = meta.get(index);
    match previous.or(next).map(|line| line.terminator) {
        Some(LineEnding::None) | None => LineEnding::Lf,
        Some(other) => other,
    }
}

/// Build an out-of-bounds error.
const fn out_of_bounds(index: usize, len: usize) -> EditError {
    EditError::OutOfBounds { index, len }
}
