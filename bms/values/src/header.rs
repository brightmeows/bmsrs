//! BMS header command parsing, grouped by semantic domain.

mod conditional;
mod control_flow;
mod display;
mod gameplay;
mod kaleid;
mod metadata;
mod res_def_audio;
mod res_def_visual;
mod timing;

pub use conditional::{
    BmsCondition, BmsConditionOperator, BmsConditionVariable, BmsHeaderConditional,
};
pub use control_flow::BmsHeaderControlFlow;
pub use display::{BmsHeaderDisplay, DifficultyLevel, ParseDifficultyError, PoorBgaMode};
pub use gameplay::{
    BmsHeaderGameplay, BmsOptionWord, LnMode, LnNotation, OptionWords, PlayerMode, Rank,
};
pub use kaleid::{BgaOverflow, BmsHeaderKaleid, SongSoundMode};
pub use metadata::BmsHeaderMetadata;
pub use res_def_audio::{BmsHeaderResDefAudio, ExWavParams, WavCmdKind, WavCmdParams};
pub use res_def_visual::{
    ArgbParams, AtBgaParams, BgaParams, BmsHeaderResDefVisual, ExBmpParams, SwBgaParams,
};
pub use timing::{BmsHeaderTiming, StpParams};

use crate::BmsTokenAttr;
use crate::BmsTokenizeError;

/// Header commands in a BMS file, grouped by semantic domain.
///
/// Dispatch follows the variant declaration order below. A variant marked
/// `#[bms_fallback]` does not participate in dispatch; it captures anything
/// that does not match a concrete variant.
#[derive(Debug, Clone, PartialEq, BmsTokenAttr, derive_more::From)]
pub enum BmsHeader {
    /// Audio resource definitions (`#WAV`, `#EXWAV`, `#WAVCMD`, and so on).
    ResDefAudio(BmsHeaderResDefAudio),
    /// Timing definitions (`#BPM`, `#STOP`, `#SCROLL`, `#SPEED`, and so on).
    Timing(BmsHeaderTiming),
    /// Visual resource definitions (`#BMP`, `#BGA`, `#ARGB`, and so on).
    ResDefVisual(BmsHeaderResDefVisual),
    /// Control-flow commands (`#RANDOM`, `#SWITCH`, `#IF`, and so on).
    ControlFlow(BmsHeaderControlFlow),
    /// Gameplay behavior (`#PLAYER`, `#RANK`, `#TOTAL`, `#LNTYPE`, and so on).
    Gameplay(BmsHeaderGameplay),
    /// `KaleidBeat` declaration headers (dialect extension).
    Kaleid(BmsHeaderKaleid),
    /// `KaleidBeat` runtime conditional-branch commands (dialect extension).
    Conditional(BmsHeaderConditional),
    /// Display and difficulty markers (`#STAGEFILE`, `#DIFFICULTY`, and so on).
    Display(BmsHeaderDisplay),
    /// Song and chart identity (`#TITLE`, `#ARTIST`, `#GENRE`, and so on).
    Metadata(BmsHeaderMetadata),
    /// Unrecognized or engine-specific header commands.
    #[bms_fallback]
    Fallback(BmsHeaderFallback),
}

impl BmsHeader {
    /// Parse a single header line into a [`BmsHeader`].
    ///
    /// `prefixes` controls which leading characters are recognized as header
    /// markers (default: `#` and `%`). Returns `Ok(None)` when the line is not
    /// a header (blank line, comment, or channel data).
    ///
    /// # Errors
    ///
    /// Returns [`BmsTokenizeError`] when a recognized header command's value
    /// cannot be parsed into the expected type.
    pub fn parse(line: &str, prefixes: &[char]) -> Result<Option<Self>, BmsTokenizeError> {
        parse_header_line(line, prefixes)
    }
}

/// Fallback type for unrecognized header commands.
///
/// Captures the prefix character, the raw command name, and the value so
/// downstream consumers (parsers, tools) can handle engine extensions the
/// tokenizer does not know, and so the writer reproduces the original token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BmsHeaderFallback {
    /// Header prefix the line was written with (`#` or `%`).
    pub prefix: char,
    /// Raw command name after the prefix (for example, `"MYEXT"`).
    pub command: String,
    /// Value after the space separator.
    pub value: String,
}

impl BmsHeaderFallback {
    /// Return the `(command, value)` pair with the prefix restored.
    ///
    /// Mirrors the derive-generated `format_header` on the domain enums, so
    /// the dispatch enum forwards every variant through the same method and
    /// every variant comes back with its `#` / `%` prefix.
    #[must_use]
    pub fn format_header(&self) -> (String, String) {
        (
            format!("{}{}", self.prefix, self.command),
            self.value.clone(),
        )
    }
}

/// Parse a single header line into a `BmsHeader`.
///
/// `prefixes` controls which leading characters are recognized as header
/// markers (default: `#` and `%`). Lines that do not start with a configured
/// prefix are skipped.
///
/// Returns `Ok(None)` when the line is not a header (blank line, comment, or
/// channel data).
///
/// # Errors
///
/// Returns `Err(BmsTokenizeError)` when a header command is recognized but its
/// value cannot be parsed into the expected type.
#[expect(
    clippy::string_slice,
    reason = "BMS header lines are ASCII-only; byte indexing at whitespace boundaries is safe"
)]
fn parse_header_line(line: &str, prefixes: &[char]) -> Result<Option<BmsHeader>, BmsTokenizeError> {
    let trimmed = line.trim();

    if trimmed.is_empty() {
        return Ok(None);
    }

    // Lines starting with `##` are comments.
    if trimmed.starts_with("##") {
        return Ok(None);
    }

    // Determine the prefix character from the configured list.
    // `trimmed` is non-empty (checked above).
    let Some(first) = trimmed.chars().next() else {
        return Ok(None);
    };
    if !prefixes.contains(&first) {
        return Ok(None);
    }
    let prefix = first;
    let rest = &trimmed[prefix.len_utf8()..];

    if rest.is_empty() {
        return Ok(None);
    }

    // Split the command name and value at the first whitespace.
    let split_pos = rest
        .find(|c: char| c.is_ascii_whitespace())
        .unwrap_or(rest.len());
    let command = &rest[..split_pos];
    let value = rest[split_pos..].trim();

    if command.is_empty() {
        return Ok(None);
    }

    // jbms-parser compatibility: a colon directly after the command word
    // (before any whitespace) acts as the name/value separator, for both
    // plain commands (`#TITLE:value`) and indexed ones (`#STOP01:value`).
    // Only the first colon splits; later colons (`#SEEK01:0:30`) and colons
    // behind whitespace (`#SWBGA01 30:...`) stay in the value. Channel
    // messages (`#00108:...`) never reach this function; `%` commands and
    // unrecognized commands keep the old unrecognized path.
    if command.contains(':') {
        if prefix == '#'
            && let Some(colon_pos) = command.find(':')
            && colon_pos > 0
        {
            return BmsHeader::try_match_header(
                &command[..colon_pos],
                rest[colon_pos + 1..].trim(),
            );
        }
        return Ok(None);
    }

    // `%` commands: only `%URL` and `%EMAIL` are valid BMS headers; everything
    // else is an engine-specific extension. Unknown `%` commands must not fall
    // back (otherwise `%TITLE` could impersonate `#TITLE`).
    if prefix == '%'
        && !command.eq_ignore_ascii_case("URL")
        && !command.eq_ignore_ascii_case("EMAIL")
    {
        return Ok(Some(BmsHeader::Fallback(BmsHeaderFallback {
            prefix,
            command: command.to_owned(),
            value: value.to_owned(),
        })));
    }

    // Dispatch to the sub-enum `try_match_header` functions.
    // `command` carries the input lifetime so index-slice errors can store the
    // correct part of the command.
    if let Some(header) = BmsHeader::try_match_header(command, value)? {
        return Ok(Some(header));
    }

    // No match: use the fallback.
    Ok(Some(BmsHeader::Fallback(BmsHeaderFallback {
        prefix,
        command: command.to_owned(),
        value: value.to_owned(),
    })))
}
