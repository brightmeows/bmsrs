//! Lossless documents: construction, line indexing, and byte-preserving render.

use crate::classify::{ScanState, UnitWidth, classify_line, scan_line};
use crate::source::split_lines;
use crate::{DetectedEncoding, DetectionMethod, Line, SourceEncoding};
use std::fmt;

/// A lossless BMS document.
///
/// The document owns the raw bytes and the encoding. [`render`](Self::render)
/// returns those bytes without decoding or re-encoding, so comments, blank
/// lines, indentation, unknown commands, and original casing are all preserved.
pub struct Document {
    /// Raw bytes.
    bytes: Vec<u8>,
    /// Encoding in use.
    encoding: SourceEncoding,
    /// BOM length in bytes.
    bom_len: usize,
    /// Encoding detection result.
    detection: DetectedEncoding,
    /// Lines.
    lines: Vec<Line>,
}

impl fmt::Debug for Document {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Document")
            .field("bytes", &self.bytes.len())
            .field("encoding", &self.encoding)
            .field("bom_len", &self.bom_len)
            .field("detection", &self.detection)
            .field("lines", &self.lines)
            .finish()
    }
}

impl Document {
    /// Build a document from bytes, detecting the encoding automatically.
    #[must_use]
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self::from_bytes_with(bytes, None)
    }

    /// Build a document from bytes with an explicit encoding, or automatic
    /// detection when `encoding` is [`None`].
    #[must_use]
    pub fn from_bytes_with(bytes: Vec<u8>, explicit: Option<SourceEncoding>) -> Self {
        let detection = explicit.map_or_else(
            || SourceEncoding::detect(&bytes),
            |declared| DetectedEncoding {
                encoding: declared,
                bom_len: declared.bom_len(&bytes),
                declared: None,
                method: DetectionMethod::Explicit,
            },
        );
        let selected = detection.encoding;
        let bom_len = detection.bom_len;

        let body = bytes.get(bom_len..).unwrap_or(&[]);
        let width = selected.utf16_little_endian().map_or_else(
            || {
                selected
                    .utf32_big_endian()
                    .map_or(UnitWidth::Single, UnitWidth::Utf32)
            },
            UnitWidth::Utf16,
        );
        let mut state = ScanState::default();
        let mut lines = Vec::new();

        for span in split_lines(body, selected) {
            let line_body = body.get(span.body.clone()).unwrap_or(&[]);
            let scanned = scan_line(line_body, width, &mut state);
            let kind = classify_line(line_body, &scanned, selected);
            let line_start = bom_len + span.range.start;
            lines.push(Line {
                span: line_start..bom_len + span.range.end,
                terminator: span.terminator,
                kind,
            });
        }

        Self {
            bytes,
            encoding: selected,
            bom_len,
            detection,
            lines,
        }
    }

    /// Build a document from UTF-8 text.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        Self::from_bytes_with(text.as_bytes().to_vec(), Some(SourceEncoding::UTF8))
    }

    /// Return the encoding used by the document.
    #[must_use]
    pub const fn encoding(&self) -> SourceEncoding {
        self.encoding
    }

    /// Return the encoding detection result.
    #[must_use]
    pub const fn detection(&self) -> &DetectedEncoding {
        &self.detection
    }

    /// Return the BOM bytes.
    #[must_use]
    pub fn bom(&self) -> &[u8] {
        self.bytes.get(..self.bom_len).unwrap_or(&[])
    }

    /// Return the lines.
    #[must_use]
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// Return the number of lines.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.lines.len()
    }

    /// Return whether the document has no lines.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Return the line at the given index.
    #[must_use]
    pub fn line(&self, index: usize) -> Option<&Line> {
        self.lines.get(index)
    }

    /// Return the text of the given line, excluding the terminator.
    #[must_use]
    pub fn line_text(&self, index: usize) -> Option<String> {
        let line = self.lines.get(index)?;
        let bytes = self.bytes.get(line.span.clone()).unwrap_or_default();
        let body_len = bytes
            .len()
            .saturating_sub(line.terminator.byte_len(self.encoding));
        let body = bytes.get(..body_len)?;
        Some(self.encoding.decode(body).0.into_owned())
    }

    /// Emit the full file bytes.
    ///
    /// The document is lossless, so this is exactly the input byte sequence,
    /// including the BOM and every terminator. A document produced by
    /// [`edit`](Self::edit) returns the edited sequence.
    #[must_use]
    pub fn render(&self) -> Vec<u8> {
        self.bytes.clone()
    }

    /// Return the full text of the current document.
    ///
    /// The BOM is removed and line endings are preserved from the original
    /// file; decode errors are represented with replacement characters.
    #[must_use]
    pub fn to_text(&self) -> String {
        let body = self.bytes.get(self.bom_len..).unwrap_or(&[]);
        self.encoding.decode(body).0.into_owned()
    }

    /// Return the full text of the current document; returns
    /// [`TextDecodeError`] when decoding fails.
    ///
    /// # Errors
    ///
    /// Returns an error when the document contains bytes the current encoding
    /// cannot decode.
    pub fn try_to_text(&self) -> Result<String, TextDecodeError> {
        let body = self.bytes.get(self.bom_len..).unwrap_or(&[]);
        let (text, had_errors) = self.encoding.decode(body);
        if had_errors {
            Err(TextDecodeError {
                encoding: self.encoding.name(),
            })
        } else {
            Ok(text.into_owned())
        }
    }
}

/// Failed to decode the document text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("document contains bytes undecodable with {encoding}")]
pub struct TextDecodeError {
    /// Document encoding name.
    pub encoding: &'static str,
}
