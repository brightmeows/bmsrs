//! Source-text layer: bytes to lines, shared by the BMS and BMSON pipelines.
//!
//! This crate handles only the "bytes to lines" part and parses no chart
//! syntax:
//!
//! - **Byte fidelity**: it retains the raw bytes and encoding, and returns them
//!   verbatim without decoding or re-encoding.
//! - **Line structure**: it splits the file into lines and records each line's
//!   byte range, terminator, and whitespace/comment classification.
//! - **Byte-preserving render**: [`Document::render`] returns the original byte
//!   sequence, including the BOM and every terminator.
//! - **Atomic batch edits**: [`Document::edit`] applies a batch of
//!   [`LineEdit`] values and returns a new document, leaving untouched lines
//!   byte-exact and failing the whole batch on any invalid edit.
//!
//! BMS header commands, channel lines, and the structure of `#RANDOM` /
//! `#SWITCH` are handled by the CST in `bmsrs-bms-syntax`; BMSON text is
//! decoded here and parsed by `bmsrs-bmson-model`. This layer only classifies
//! a line as blank, comment, plain text, or a decode error.
//!
//! # Line model
//!
//! A line consists of four segments:
//!
//! ```text
//! <prefix trivia><content span><suffix trivia><line terminator>
//! ```
//!
//! The content is the first contiguous non-trivia region; the prefix and
//! suffix contain indentation, inline comments, and remnants of multi-line
//! block comments. The document records the ranges but never rewrites them.
//!
//! # Encoding
//!
//! Supports every ASCII-compatible, stateless encoding (UTF-8, `Shift_JIS`,
//! `EUC-KR`, `GBK`, `Big5`, and so on), plus UTF-16LE and UTF-16BE with a BOM.
//! `ISO-2022-JP` and the `replacement` encoding are rejected: the former has
//! cross-line state and cannot be encoded line by line; the latter cannot
//! decode.

mod classify;
mod document;
mod edit;
mod encoding;
mod line;
mod source;

pub use classify::{ScanState, Scanned};
pub use document::{Document, TextDecodeError};
pub use edit::{EditError, LineEdit};
pub use encoding::{
    DetectedEncoding, DetectionMethod, SourceEncoding, UnmappableCharacter, UnsupportedEncoding,
};
pub use line::{Line, LineEnding, LineError, LineKind};
