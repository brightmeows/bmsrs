//! BMS text writer: full-rewrite generator from the
//! [`Bms`] model.
//!
//! [`Writer`] regenerates BMS text from the structured model. The output is
//! **canonical**: headers are emitted grouped by domain in stored (source)
//! order, and channel lines are sorted and merged by (measure, channel);
//! comments, original line formatting, and blank lines are not preserved.
//! Repeated commands all survive in their stored order, so a last-wins
//! override keeps its winner. Keep the original source text when byte
//! fidelity matters; this module is the canonical rewrite after structural
//! changes.
//!
//! # Pipeline
//!
//! ```text
//! Bms -> Writer::write -> String (BMS text)
//! ```

mod conditional;
mod headers;
mod messages;

use crate::Bms;

/// BMS text generator.
///
/// Zero-sized type; all functionality is exposed through the associated
/// function [`Writer::write`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Writer;

impl Writer {
    /// Generate BMS text from the [`Bms`] model.
    ///
    /// Output layout:
    /// 1. Header commands grouped as metadata, gameplay, timing, display,
    ///    audio, visual, then unrecognized headers (original order)
    /// 2. `KaleidBeat` conditional blocks in source order
    /// 3. Channel lines sorted ascending by (measure, channel); multiple lines
    ///    for the same (measure, channel) are merged into one line by position
    ///    (non-`00` overrides, `00` preserves the position), matching
    ///    this module's parse-time merge semantics
    /// 4. Terminated by a newline
    ///
    /// Output is Unicode text; character-encoding conversion (`Shift-JIS` and
    /// so on) is the caller's responsibility.
    #[must_use]
    pub fn write(bms: &Bms) -> String {
        let mut lines = headers::write_headers(bms);
        lines.extend(conditional::write_blocks(&bms.conditional));
        lines.extend(messages::write_messages(&bms.messages));
        let mut text = lines.join("\n");
        if !text.is_empty() {
            text.push('\n');
        }
        text
    }
}
