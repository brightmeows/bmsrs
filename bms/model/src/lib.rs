//! Structured whole-file model for the BMS format.
//!
//! [`Bms`] aggregates the header groups, resource definitions, timing, and
//! channel messages parsed from a BMS file. It is a faithful mapping: derived
//! values and reference resolution belong to `bmsrs-bms-processor`.

mod audio;
mod conditional;
mod display;
mod gameplay;
mod kaleid;
mod messages;
mod metadata;
mod synth;
mod timing;
mod visual;
mod warnings;
pub mod writer;

use std::num::NonZeroU32;

use bmsrs_bms_values::{
    BmsBase, BmsHeader, BmsHeaderConditional, BmsHeaderDisplay, BmsHeaderGameplay, BmsHeaderKaleid,
    BmsHeaderMetadata, BmsHeaderResDefAudio, BmsHeaderResDefVisual, BmsHeaderTiming, BmsToken,
};
use bmsrs_pipeline::SourceFormat;

// Re-export all public types from the submodules.
pub use audio::{Audio, WavSource};
pub use conditional::{ConditionalBlock, ConditionalBranch};
pub use display::Display;
pub use gameplay::Gameplay;
pub use kaleid::Kaleid;
pub use messages::{
    BgaEvent, BgmEvent, BmsBgaLayer, BpmChange, BpmValue, KeyType, LongNoteEvent, MeasureLength,
    Messages, MessagesBuilder, MineEvent, NonEventData, NoteEvent, Position, ScrollEvent,
    SpeedEvent, StopEvent, StpEvent,
};
pub use metadata::Metadata;
pub use synth::SynthParams;
pub use timing::Timing;
pub use visual::Visual;
pub use warnings::ChannelValueWarning;
pub use writer::Writer;

/// Convert a value known to be non-zero into a [`NonZeroU32`].
///
/// Used where the source format guarantees a positive count, such as a
/// channel body with at least one cell or the fixed `#STP` denominator.
pub(crate) const fn nonzero(value: u32) -> NonZeroU32 {
    match NonZeroU32::new(value) {
        Some(non_zero) => non_zero,
        None => panic!("value must be non-zero"),
    }
}

// Bms: root document model

/// Structured representation of a BMS file built from a flat token stream.
///
/// Header commands are stored as one list per tokenizer group, in source
/// order, with index ids already normalized against the file's `#BASE`
/// radix. The view accessors (`metadata()`, `gameplay()`, and so on)
/// provide last-wins and per-id queries; the lists themselves stay faithful
/// to the file, including repeated commands. The only routing exception is
/// `#STP` (Timing to Messages), which crosses boundaries because it uses the
/// same position model as channel events.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bms {
    /// Song and chart identity metadata (`BmsHeaderMetadata`), source order.
    pub metadata: Vec<BmsHeaderMetadata>,
    /// Gameplay behavior settings (`BmsHeaderGameplay`), source order.
    pub gameplay: Vec<BmsHeaderGameplay>,
    /// `KaleidBeat` chart-local declarations (dialect extension), source
    /// order.
    pub kaleid: Vec<BmsHeaderKaleid>,
    /// Source format selected by the entry layer.
    pub format: SourceFormat,
    /// Timing definitions (`BmsHeaderTiming`), source order.
    pub timing: Vec<BmsHeaderTiming>,
    /// Display resources and difficulty markers (`BmsHeaderDisplay`), source
    /// order.
    pub display: Vec<BmsHeaderDisplay>,
    /// Audio resource definitions (`BmsHeaderResDefAudio`), source order.
    pub audio: Vec<BmsHeaderResDefAudio>,
    /// Visual and BGA resource definitions (`BmsHeaderResDefVisual`), source
    /// order.
    pub visual: Vec<BmsHeaderResDefVisual>,
    /// Channel message data (raw data plus parsed events).
    pub messages: messages::Messages,
    /// `KaleidBeat` runtime conditional blocks (dialect extension).
    pub conditional: Vec<conditional::ConditionalBlock>,
    /// Unrecognized or engine-specific header commands as
    /// `(command token, value)` pairs in source order. The command token keeps
    /// its `#` / `%` prefix so the writer reproduces the original line.
    pub fallback_headers: Vec<(String, String)>,
}

/// Move the branch under construction into its block.
fn flush_branch(
    block: Option<&mut conditional::ConditionalBlock>,
    branch: &mut Option<conditional::ConditionalBranch>,
) {
    if let (Some(current), Some(pending)) = (block, branch.take()) {
        current.branches.push(pending);
    }
}

impl Bms {
    /// Borrowed view over the stored metadata headers.
    #[must_use]
    pub fn metadata(&self) -> Metadata<'_> {
        Metadata {
            headers: &self.metadata,
        }
    }

    /// Borrowed view over the stored gameplay headers.
    #[must_use]
    pub fn gameplay(&self) -> Gameplay<'_> {
        Gameplay {
            headers: &self.gameplay,
        }
    }

    /// Borrowed view over the stored `KaleidBeat` declaration headers.
    #[must_use]
    pub fn kaleid(&self) -> Kaleid<'_> {
        Kaleid {
            headers: &self.kaleid,
        }
    }

    /// Borrowed view over the stored timing headers.
    #[must_use]
    pub fn timing(&self) -> Timing<'_> {
        Timing {
            headers: &self.timing,
        }
    }

    /// Borrowed view over the stored display headers.
    #[must_use]
    pub fn display(&self) -> Display<'_> {
        Display {
            headers: &self.display,
        }
    }

    /// Borrowed view over the stored audio headers.
    #[must_use]
    pub fn audio(&self) -> Audio<'_> {
        Audio {
            headers: &self.audio,
            format: self.format,
        }
    }

    /// Borrowed view over the stored visual headers.
    #[must_use]
    pub fn visual(&self) -> Visual<'_> {
        Visual {
            headers: &self.visual,
        }
    }

    /// Build `Bms` from a flat token stream (without control-flow commands).
    ///
    /// Two-phase processing:
    /// 1. Pre-scan for `#BASE` to determine the radix base.
    /// 2. Process every token with the correct base, normalizing index keys
    ///    (`WavIndex`, `BmpIndex`, and so on) for case-insensitive comparison
    ///    in standard (Base36) BMS files.
    pub fn from_flat_tokens(tokens: impl IntoIterator<Item = BmsToken>) -> Self {
        Self::from_flat_tokens_with(tokens, SourceFormat::Bms)
    }

    /// Build `Bms` from a flat token stream with an explicit source format.
    ///
    /// `.bmd` forces Base62 normalization regardless of a `#BASE` header;
    /// other formats keep the normal pre-scan.
    pub fn from_flat_tokens_with(
        tokens: impl IntoIterator<Item = BmsToken>,
        format: SourceFormat,
    ) -> Self {
        let mut bms = Self {
            format,
            ..Self::default()
        };

        // Pre-scan #BASE. Collect the token iterator first because it is
        // iterated twice (once for BASE, once for processing).
        let all_tokens: Vec<_> = tokens.into_iter().collect();
        let bms_base = if format == SourceFormat::Bmd {
            BmsBase::Base62
        } else {
            detect_base(&all_tokens)
        };
        let mut messages = messages::MessagesBuilder::new();
        let mut conditional = vec![];
        let mut current_block: Option<conditional::ConditionalBlock> = None;
        let mut current_branch: Option<conditional::ConditionalBranch> = None;

        for token in &all_tokens {
            match token {
                BmsToken::Header(header) => {
                    if let BmsHeader::Conditional(command) = header {
                        match command {
                            BmsHeaderConditional::Conditional(position) => {
                                flush_branch(current_block.as_mut(), &mut current_branch);
                                if let Some(block) = current_block.take() {
                                    conditional.push(block);
                                }
                                current_block = Some(conditional::ConditionalBlock {
                                    position: *position,
                                    branches: vec![],
                                });
                            }
                            BmsHeaderConditional::When(condition)
                            | BmsHeaderConditional::ElseWhen(condition) => {
                                if let Some(block) = current_block.as_mut() {
                                    flush_branch(Some(block), &mut current_branch);
                                    current_branch = Some(conditional::ConditionalBranch {
                                        condition: Some(*condition),
                                        messages: vec![],
                                    });
                                }
                            }
                            BmsHeaderConditional::Default => {
                                if let Some(block) = current_block.as_mut() {
                                    flush_branch(Some(block), &mut current_branch);
                                    current_branch = Some(conditional::ConditionalBranch {
                                        condition: None,
                                        messages: vec![],
                                    });
                                }
                            }
                            BmsHeaderConditional::EndConditional => {
                                flush_branch(current_block.as_mut(), &mut current_branch);
                                if let Some(block) = current_block.take() {
                                    conditional.push(block);
                                }
                            }
                        }
                        continue;
                    }
                    bms.process_header(header.clone(), bms_base, &mut messages);
                }
                BmsToken::Message(msg) => {
                    if let Some(branch) = current_branch.as_mut() {
                        branch.messages.push(msg.clone());
                    } else {
                        messages.push_message(msg);
                    }
                }
            }
        }

        flush_branch(current_block.as_mut(), &mut current_branch);
        if let Some(block) = current_block {
            conditional.push(block);
        }

        bms.messages = messages.finish(bms_base);
        bms.conditional = conditional;
        bms
    }

    // Header dispatch: normalize ids against the file's base, then store.

    /// Store one header command in its domain list.
    ///
    /// Index ids are normalized against `base`, the radix determined by
    /// `#BASE` (defaults to [`BmsBase::Base36`]), so lookups hit directly.
    fn process_header(
        &mut self,
        header: BmsHeader,
        base: BmsBase,
        messages: &mut messages::MessagesBuilder,
    ) {
        match header {
            BmsHeader::Metadata(m) => self.metadata.push(m),
            BmsHeader::Gameplay(mut g) => {
                gameplay::normalize(&mut g, base);
                self.gameplay.push(g);
            }
            BmsHeader::Kaleid(k) => self.kaleid.push(k),
            BmsHeader::Timing(mut t) => {
                timing::normalize(&mut t, base);
                // #STP crosses sub-structure boundaries: it shares the
                // message position model, so `messages.stp_events` is its
                // single store and it never enters the timing list (which
                // the writer would otherwise emit a second time).
                if let BmsHeaderTiming::Stp { params } = t {
                    messages.push_stp(messages::StpEvent {
                        position: messages::Position::new(
                            params.measure,
                            u32::from(params.position),
                            nonzero(1000),
                        ),
                        duration_ms: params.duration_ms,
                    });
                } else {
                    self.timing.push(t);
                }
            }
            BmsHeader::ResDefAudio(mut a) => {
                audio::normalize(&mut a, base);
                self.audio.push(a);
            }
            BmsHeader::ResDefVisual(mut v) => {
                visual::normalize(&mut v, base);
                self.visual.push(v);
            }
            BmsHeader::Display(d) => self.display.push(d),
            BmsHeader::ControlFlow(_) | BmsHeader::Conditional(_) => { /* structural, handled elsewhere */
            }
            BmsHeader::Fallback(f) => {
                self.fallback_headers.push(f.format_header());
            }
        }
    }
}

/// Pre-scan tokens for `#BASE` to determine the radix base.
///
/// Defaults to [`BmsBase::Base36`] when no `#BASE` header command is found.
fn detect_base(tokens: &[BmsToken]) -> BmsBase {
    tokens
        .iter()
        .find_map(|token| {
            if let BmsToken::Header(BmsHeader::Gameplay(BmsHeaderGameplay::Base(b))) = token {
                Some(*b)
            } else {
                None
            }
        })
        .unwrap_or(BmsBase::Base36)
}

/// Return the effective base for one definition family.
///
/// The Base62 specification (`#BASE 62`) lists exactly seven families that
/// switch to case-sensitive Base62: `#WAVxx`, `#BMPxx`, `#BPMxx`, `#STOPxx`,
/// `#SCROLLxx`, `#SPEEDxx`, and `#LNOBJ`. Every other definition family
/// (`#TEXTxx`, `#EXRANKxx`, `#CHANGEOPTIONxx`, `#SEEKxx`, `#ARGBxx`,
/// `#SWBGAxx`, and the `#BGA`/`#@BGA` crop namespace) keeps Base36
/// case-insensitivity even in Base62 files.
#[must_use]
pub(crate) const fn family_base(global: BmsBase, is_base62_family: bool) -> BmsBase {
    match global {
        BmsBase::Base16 => BmsBase::Base16,
        _ if is_base62_family => global,
        _ => BmsBase::Base36,
    }
}
