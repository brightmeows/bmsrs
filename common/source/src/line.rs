//! Line model: terminators, content spans, and classification.

use std::ops::Range;

use crate::SourceEncoding;

/// Line terminator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    /// `LF` (`\n`).
    Lf,
    /// `CRLF` (`\r\n`).
    CrLf,
    /// A lone `CR` (`\r`).
    Cr,
    /// The final line has no terminator.
    None,
}

impl LineEnding {
    /// Return the byte length of this terminator in the given encoding.
    pub(crate) fn byte_len(self, encoding: SourceEncoding) -> usize {
        // Wide encodings store each ASCII character in one unit of 2 (UTF-16)
        // or 4 (UTF-32) bytes; CRLF spans two units.
        let unit = if encoding.is_utf16() {
            2
        } else if encoding.utf32_big_endian().is_some() {
            4
        } else {
            1
        };
        match self {
            Self::None => 0,
            Self::Lf | Self::Cr => unit,
            Self::CrLf => unit * 2,
        }
    }

    /// Append this terminator's bytes in the given encoding.
    pub(crate) fn append_to(self, bytes: &mut Vec<u8>, encoding: SourceEncoding) {
        match self {
            Self::Lf => push_unit(bytes, encoding, b'\n'),
            Self::Cr => push_unit(bytes, encoding, b'\r'),
            Self::CrLf => {
                push_unit(bytes, encoding, b'\r');
                push_unit(bytes, encoding, b'\n');
            }
            Self::None => {}
        }
    }
}

/// Append one ASCII byte in the encoding's code-unit width and endianness.
fn push_unit(bytes: &mut Vec<u8>, encoding: SourceEncoding, byte: u8) {
    if let Some(little_endian) = encoding.utf16_little_endian() {
        let unit = u16::from(byte);
        if little_endian {
            bytes.extend_from_slice(&unit.to_le_bytes());
        } else {
            bytes.extend_from_slice(&unit.to_be_bytes());
        }
    } else if let Some(big_endian) = encoding.utf32_big_endian() {
        let unit = u32::from(byte);
        if big_endian {
            bytes.extend_from_slice(&unit.to_be_bytes());
        } else {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
    } else {
        bytes.push(byte);
    }
}

/// A line in a document.
///
/// A line consists of prefix trivia, content, suffix trivia, and a terminator.
/// The document stores the raw byte range and classification; it never
/// re-encodes a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Raw byte range, including the terminator.
    pub(crate) span: Range<usize>,
    /// Line terminator.
    pub(crate) terminator: LineEnding,
    /// Semantic classification of the line.
    pub(crate) kind: LineKind,
}

impl Line {
    /// Return the semantic classification of the line.
    #[must_use]
    pub const fn kind(&self) -> &LineKind {
        &self.kind
    }

    /// Return the line terminator.
    #[must_use]
    pub const fn terminator(&self) -> LineEnding {
        self.terminator
    }

    /// Return whether the line is blank or comment-only.
    #[must_use]
    pub const fn is_trivia(&self) -> bool {
        self.kind.is_trivia()
    }
}

/// Semantic classification of a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineKind {
    /// Blank line.
    Blank,
    /// Comment-only line.
    Comment,
    /// A text line that is neither a comment nor a command.
    Text,
    /// A line that failed to decode.
    Error(LineError),
}

impl LineKind {
    /// Return whether the line is blank or comment-only.
    #[must_use]
    pub const fn is_trivia(&self) -> bool {
        matches!(self, Self::Blank | Self::Comment)
    }
}

/// Line parsing error.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LineError {
    /// The line bytes cannot be decoded completely with the document encoding.
    #[error("line cannot be decoded with {encoding}")]
    Decode {
        /// Document encoding name.
        encoding: &'static str,
    },
}
