//! Format-agnostic music game chart data model.
//!
//! [`Chart`] is the core type: the intermediate representation produced by the
//! format processors (`bmsrs-bmson-processor` and `bmsrs-bms-processor`) and
//! consumed by the player (`bmsrs-player`).
//!
//! # Structure
//!
//! A chart is split into three sub-structures corresponding to BMSON v2:
//!
//! | Component | BMSON v2 counterpart | Content |
//! |------|--------------|------|
//! | [`SongInfo`] | `SongInfo` | song-level metadata (title, artist, genre) |
//! | [`ChartInfo`] | `ChartInfo` | chart-level metadata plus BGA resources |
//! | [`ChartData`] | `ChartData` | gameplay data (timing, events, audio) |
//!
//! # Time model
//!
//! All event positions are absolute [`u64`] ticks.
//! [`ChartData::resolution`] defines ticks per quarter note (default 240).
//! BPM changes and stops live in the event stream; [`TimingTrack::from_events`]
//! derives a [`TimingTrack`] from them, which `bmsrs-player` builds on player
//! construction. Wall-clock time is obtained through
//! [`TimingTrack::tick_to_duration`].
//!
//! Stop pauses are [`Duration`] values on [`EventKind::Stop`], not quantized
//! to ticks: during a pause, ticks freeze while time keeps flowing.
//! [`TimingTrack::tick_to_musical_duration`] converts ticks excluding stop
//! pauses; it is the right domain for audio slicing.
//!
//! # Unified event timeline
//!
//! All timed events live in a single [`events`](ChartData::events) vector sorted
//! by tick. Each variant of the [`Event`] enum represents one event kind (note,
//! BGM, BPM change, stop, scroll, BGA, barline, or a format-specific custom
//! event).
//!
//! # Generic parameters
//!
//! - `T: NoteExt`: per-note extension data (default `()`).
//! - `C: CustomEvent`: format-specific custom event type (default
//!   [`NoCustomEvent`]).
//!
//! # Erasing format extensions
//!
//! Processors may produce a `Chart` with format extensions (such as
//! `BmsonNoteExt` or `BmsCustomEvent`). After consuming those extensions,
//! callers can use [`ChartData::try_filter_map_events`] to erase the chart to
//! `Chart<(), NoCustomEvent>` for renderers that only depend on the core IR. To
//! replace only the per-note extension while keeping custom events, use
//! [`ChartData::try_map_events`].
//!
//! # Example
//!
//! ```
//! use std::num::NonZeroU8;
//! use bmsrs_chart::{
//!     Chart, SongInfo, ChartInfo, ChartData, Event, Lane, Note, NoteKind, NoteSide,
//! };
//!
//! let data: ChartData = ChartData::new(
//!     120.0,
//!     240,
//!     vec![Event::note(
//!         0,
//!         Note::<()>::new(
//!             NoteSide::P1,
//!             Lane::Key(NonZeroU8::new(1).unwrap()),
//!             NoteKind::Normal,
//!             bmsrs_chart::NoteRole::Normal,
//!             bmsrs_chart::NoteAudio::none(),
//!         ),
//!     )],
//!     vec![],
//! )
//! .unwrap();
//! let chart: Chart = Chart::new(
//!     SongInfo {
//!         title: "Test".into(),
//!         ..Default::default()
//!     },
//!     ChartInfo::default(),
//!     data,
//! )
//! .unwrap();
//! assert_eq!(chart.song().title, "Test");
//! assert_eq!(chart.data().events().len(), 1);
//! ```

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub mod audio;
pub mod event;
pub mod mode;
pub mod note;
pub mod timing;
pub mod visual;

/// Define a `u32` index newtype with the shared constructor, getter, and
/// conversions.
///
/// [`AudioIndex`], [`BgaResourceId`], and [`SwBgaResourceId`] each name a
/// different table; the newtype keeps them from being assigned to each other,
/// and their boilerplate is identical, so it lives here once.
macro_rules! index_newtype {
    ($(#[$meta:meta])* $vis:vis struct $name:ident;) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        $vis struct $name(u32);

        impl $name {
            /// Create the index from a raw value.
            #[must_use]
            pub const fn new(value: u32) -> Self {
                Self(value)
            }

            /// Return the raw index value.
            #[must_use]
            pub const fn get(self) -> u32 {
                self.0
            }
        }

        impl From<u32> for $name {
            fn from(value: u32) -> Self {
                Self(value)
            }
        }

        impl From<$name> for u32 {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}
pub(crate) use index_newtype;

pub use audio::{AudioAsset, AudioIndex};
pub use event::{CustomEvent, Event, EventKind, NoCustomEvent, Note, NoteExt};
pub use mode::{Lane, NoteSide};
pub use note::{Damage, LnJudgeHint, LnLifeHint, LnTypeHint, NoteAudio, NoteKind, NoteRole};
pub use timing::{BpmChange, BpmLookup, StopEvent, TimingTrack, TimingTrackError};
pub use visual::{
    BgaFrame, BgaLayer, BgaResourceContent, BgaResourceId, BgaResourceKind, CropRect,
    SwBgaResource, SwBgaResourceId, VideoAsset,
};

/// Chart-level judgment difficulty specification: the raw source value plus
/// which command defined it.
///
/// The mapping from the percentage to concrete judgment windows is
/// engine-specific and stays with the caller; this type carries the source
/// value faithfully.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JudgeRankSpec {
    /// Raw judgment width percentage (`100` is the standard width).
    pub value: f64,
    /// Which source command defined the value.
    pub kind: JudgeRankKind,
}

/// Source of a chart-level judgment difficulty value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JudgeRankKind {
    /// BMS `#RANK` index; the percentage meaning differs between engines.
    BmsRank,
    /// BMS `#DEFEXRANK` percentage.
    DefExRank,
    /// BMSON `judge_rank` percentage.
    BmsonJudgeRank,
}

/// Song-level metadata, corresponding to BMSON v2's `SongInfo`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SongInfo {
    /// Song title.
    pub title: String,
    /// Main artist.
    pub artist: String,
    /// Song genre.
    pub genre: String,
}

/// Chart-level metadata and resources, corresponding to BMSON v2's `ChartInfo`.
///
/// In a validated [`Chart`], numeric metadata is finite and every file path is
/// a safe relative path. Processors normalize paths before construction, and
/// [`Chart::new`] rejects absolute paths, drive prefixes, parent traversal,
/// NUL bytes, and empty paths.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartInfo {
    /// Song subtitle (may be empty).
    pub subtitle: String,
    /// Chart name / difficulty label (for example, `"HYPER"`, `"ANOTHER"`).
    ///
    /// Empty for BMS, which has no label command; its `#PLAYLEVEL` is
    /// carried by [`level`](Self::level) alone.
    pub chart_name: String,
    /// Numeric difficulty level (usually 1-12 in beat modes).
    pub level: u64,
    /// Other contributors (for example, `["music:composer", "chart:charter"]`).
    pub subartists: Vec<String>,
    /// Title image path (shown before the song starts).
    pub title_image: Option<String>,
    /// Background image path (shown during gameplay).
    pub back_image: Option<String>,
    /// Eyecatch image path (shown while loading).
    pub eyecatch_image: Option<String>,
    /// Banner image path (shown during song selection).
    pub banner_image: Option<String>,
    /// Preview audio path (short clip during song selection).
    pub preview_music: Option<String>,
    /// Text shown when the player misses (nanasi `#TEXT00`). `None` means the
    /// source chart did not define it.
    pub miss_text: Option<String>,
    /// BGA resource declarations: still image / video files, or frame
    /// sequence animations (poor-animation channel, bmson `bga_sequence`).
    pub bga_resources: Vec<BgaResourceContent>,
    /// Key-bound BGA animation definitions (`#SWBGAxx`). BMSON has no such
    /// concept, so its processor produces an empty vector.
    pub swbga_resources: Vec<SwBgaResource>,
    /// Background video (BMS `#VIDEOFILE` / `#MOVIE`). BMSON has no such
    /// concept, so it is `None`.
    pub video: Option<VideoAsset>,
    /// Total playable keys; `None` means the source format did not provide it or
    /// it cannot be inferred.
    pub key_count: Option<u8>,
    /// Chart-level judgment difficulty. `None` means the source did not
    /// specify it.
    pub judge_rank: Option<JudgeRankSpec>,
    /// Maximum life gauge increase (`#TOTAL`). `None` means the source did not
    /// specify it.
    pub total: Option<f64>,
    /// Source `TOTAL` as a percentage of the engine's default gauge total.
    ///
    /// Unlike [`total`](Self::total), this keeps the bmson `info.total`
    /// percentage uninterpreted: the conversion into a concrete gauge total
    /// depends on the engine's note-count formula and stays with the caller.
    /// `None` for BMS (where `#TOTAL` is already the concrete value) and when
    /// bmson omits the field.
    pub total_percent: Option<f64>,
    /// Master volume percentage (`#VOLWAV`; `100` is the original volume).
    /// `None` means the source did not specify it.
    pub volwav_percent: Option<u8>,
}

/// Custom judgment-window offsets (DJ.NEXT extension).
///
/// Each field specifies an additional offset (milliseconds) for that judgment
/// level's window. Sourced from BMSON `judgement_deltas`; BMS charts have no
/// such concept (processors fill `None`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JudgementDeltas {
    /// Additional offset for the PERFECT window (milliseconds).
    pub perfect: u64,
    /// Additional offset for the GREAT window (milliseconds).
    pub great: u64,
    /// Additional offset for the GOOD window (milliseconds).
    pub good: u64,
    /// Additional offset for the MISS window (milliseconds).
    pub miss: u64,
}

/// Custom life gauge deltas (DJ.NEXT extension).
///
/// Each field specifies the life change (percentage) for that judgment level;
/// negative values drain life. Sourced from BMSON `life_deltas`; BMS charts have
/// no such concept (processors fill `None`).
///
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LifeDeltas {
    /// Life change on PERFECT (percentage, may be negative).
    pub perfect: f64,
    /// Life change on GREAT (percentage, may be negative).
    pub great: f64,
    /// Life change on GOOD (percentage, may be negative).
    pub good: f64,
    /// Life change on MISS (percentage, may be negative).
    pub miss: f64,
}

/// Optional chart-level hints set together.
///
/// Groups the source hints that the BMSON processor sets as one block.
/// [`ChartData::with_hints`] validates the block and replaces every hint at
/// once, so a `ChartData` never carries a non-finite hint value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChartHints {
    /// Judgment window multiplier (`Some(1.0)` is standard).
    pub judge_multiplier: Option<f64>,
    /// Life gauge multiplier (`Some(1.0)` is standard).
    pub life_multiplier: Option<f64>,
    /// Chart-level long-note type hint.
    pub ln_type_hint: Option<LnTypeHint>,
    /// Chart-level long-note judgment hint.
    pub ln_judge_hint: LnJudgeHint,
    /// Chart-level long-note life hint.
    pub ln_life_hint: LnLifeHint,
    /// Custom judgment-window offsets.
    pub judge_deltas: Option<JudgementDeltas>,
    /// Custom life gauge deltas.
    pub life_deltas: Option<LifeDeltas>,
}

/// `ChartData` validation error type.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ChartError {
    /// The initial BPM or beat resolution is invalid.
    Timing(TimingTrackError),
    /// A BPM event carries a non-positive or non-finite value.
    InvalidBpmEvent {
        /// Tick where the invalid BPM event occurs.
        tick: u64,
        /// Invalid BPM value.
        bpm: f64,
    },
    /// A SCROLL or SPEED event carries a non-finite rate.
    InvalidVisualRate {
        /// Tick where the invalid event occurs.
        tick: u64,
        /// Invalid rate value.
        rate: f64,
    },
    /// A `JudgeRank` event carries a non-finite percentage.
    InvalidJudgeRank {
        /// Tick where the invalid event occurs.
        tick: u64,
        /// Invalid percentage.
        percent: f64,
    },
    /// An event references an out-of-range audio asset index.
    DanglingAudioIndex {
        /// Out-of-range index value.
        index: AudioIndex,
        /// Audio asset table length.
        len: usize,
    },
    /// A BGA event references an out-of-range resource id.
    ///
    /// Both processors renumber to dense indices, so `resource_id` must fall
    /// within [`ChartInfo::bga_resources`](crate::ChartInfo::bga_resources).
    DanglingBgaResource {
        /// Out-of-range resource id.
        id: BgaResourceId,
        /// BGA resource table length.
        len: usize,
    },
    /// A chart-level hint carries a non-finite value.
    InvalidHint {
        /// Hint field name, using the [`ChartHints`] spelling.
        field: &'static str,
        /// Invalid value.
        value: f64,
    },
    /// A chart-level numeric metadata field carries a non-finite value.
    InvalidMetadata {
        /// Metadata field name.
        field: &'static str,
        /// Invalid value.
        value: f64,
    },
    /// A resource path is not a safe relative path.
    UnsafePath {
        /// Original path.
        path: String,
        /// Rejection reason.
        reason: &'static str,
    },
}

impl fmt::Display for ChartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Timing(error) => error.fmt(f),
            Self::InvalidBpmEvent { tick, bpm } => {
                write!(
                    f,
                    "invalid BPM event at tick {tick}: {bpm} (must be positive finite)"
                )
            }
            Self::InvalidVisualRate { tick, rate } => {
                write!(
                    f,
                    "invalid visual rate at tick {tick}: {rate} (must be finite)"
                )
            }
            Self::InvalidJudgeRank { tick, percent } => {
                write!(
                    f,
                    "invalid JudgeRank percentage at tick {tick}: {percent} (must be finite)"
                )
            }
            Self::DanglingAudioIndex { index, len } => {
                write!(f, "audio index {index} out of range (0..{len})")
            }
            Self::DanglingBgaResource { id, len } => {
                write!(f, "bga resource id {id} out of range (0..{len})")
            }
            Self::InvalidHint { field, value } => {
                write!(f, "chart hint {field} must be finite, got {value}")
            }
            Self::InvalidMetadata { field, value } => {
                write!(f, "chart metadata {field} must be finite, got {value}")
            }
            Self::UnsafePath { path, reason } => {
                write!(f, "unsafe resource path \"{path}\": {reason}")
            }
        }
    }
}

impl std::error::Error for ChartError {}

impl From<TimingTrackError> for ChartError {
    fn from(error: TimingTrackError) -> Self {
        Self::Timing(error)
    }
}

/// Error returned by [`sanitize_asset_path`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetPathError {
    /// Original path as written.
    pub path: String,
    /// Rejection reason.
    pub reason: &'static str,
}

impl fmt::Display for AssetPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unsafe resource path \"{}\": {}", self.path, self.reason)
    }
}

impl std::error::Error for AssetPathError {}

/// Normalize a resource path into a safe relative path.
///
/// Backslashes are treated as separators, empty segments and `.` are dropped,
/// and the result is rebuilt as a portable [`PathBuf`]. Absolute paths, drive
/// prefixes, `..` segments, NUL bytes, and paths that normalize to empty are
/// rejected.
///
/// # Errors
///
/// Returns [`AssetPathError`] when the path is not a safe relative path.
pub fn sanitize_asset_path(path: &Path) -> Result<PathBuf, AssetPathError> {
    let raw = path.to_string_lossy();
    if raw.is_empty() {
        return Err(AssetPathError {
            path: raw.into_owned(),
            reason: "empty path",
        });
    }
    if raw.contains('\0') {
        return Err(AssetPathError {
            path: raw.into_owned(),
            reason: "NUL byte",
        });
    }

    let normalized = raw.replace('\\', "/");
    if normalized.starts_with('/') {
        return Err(AssetPathError {
            path: raw.into_owned(),
            reason: "absolute path",
        });
    }
    if normalized.as_bytes().get(1) == Some(&b':')
        && normalized
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
    {
        return Err(AssetPathError {
            path: raw.into_owned(),
            reason: "drive prefix",
        });
    }

    let mut safe = PathBuf::new();
    for segment in normalized.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                return Err(AssetPathError {
                    path: raw.into_owned(),
                    reason: "parent directory traversal",
                });
            }
            part => safe.push(part),
        }
    }
    if safe.as_os_str().is_empty() {
        return Err(AssetPathError {
            path: raw.into_owned(),
            reason: "empty path",
        });
    }
    Ok(safe)
}

/// Gameplay data, corresponding to BMSON v2's `ChartData`.
///
/// Does not implement [`Default`]: a valid state requires a positive initial BPM
/// and a positive `resolution`, so there is no meaningful zero default. BPM
/// changes and stops live in `events`; [`TimingTrack::from_events`] derives a
/// [`TimingTrack`] from them, which `bmsrs-player` builds on player
/// construction.
///
/// Fields are private. A value is always produced by [`ChartData::new`] or a
/// fallible transformation, so the event stream is sorted, every audio
/// reference resolves, and every hint is finite.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartData<T: NoteExt = (), C: CustomEvent = NoCustomEvent> {
    /// BPM in effect at tick 0.
    init_bpm: f64,
    /// Ticks per quarter note (beat resolution).
    resolution: u64,
    /// Chart-level source hints, validated as one block.
    hints: ChartHints,
    /// All timed events, sorted ascending by tick.
    events: Vec<Event<T, C>>,
    /// Audio assets referenced by note and BGM events.
    audio_assets: Vec<AudioAsset>,
}

impl<T: NoteExt, C: CustomEvent> ChartData<T, C> {
    /// Construct chart data, sort events, and validate the result.
    ///
    /// `init_bpm` and `resolution` are the scalar timing configuration; BPM
    /// changes and stops live only in `events`. The player derives its
    /// [`TimingTrack`] from these events, so the event stream is the single
    /// source of truth for timing changes.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError`] when the initial BPM or resolution is invalid,
    /// an event value is invalid, or an audio reference is out of range.
    pub fn new(
        init_bpm: f64,
        resolution: u64,
        mut events: Vec<Event<T, C>>,
        audio_assets: Vec<AudioAsset>,
    ) -> Result<Self, ChartError> {
        events.sort_by_key(Event::sort_key);
        let data = Self {
            init_bpm,
            resolution,
            hints: ChartHints::default(),
            events,
            audio_assets,
        };
        data.validate()?;
        Ok(data)
    }

    /// Return the initial BPM.
    #[must_use]
    pub const fn init_bpm(&self) -> f64 {
        self.init_bpm
    }

    /// Return the ticks-per-quarter-note resolution.
    #[must_use]
    pub const fn resolution(&self) -> u64 {
        self.resolution
    }

    /// Return the judgment window multiplier, if the source specified one.
    #[must_use]
    pub const fn judge_multiplier(&self) -> Option<f64> {
        self.hints.judge_multiplier
    }

    /// Return the life gauge multiplier, if the source specified one.
    #[must_use]
    pub const fn life_multiplier(&self) -> Option<f64> {
        self.hints.life_multiplier
    }

    /// Return the chart-level long-note type hint, if the source declared it.
    #[must_use]
    pub const fn ln_type_hint(&self) -> Option<LnTypeHint> {
        self.hints.ln_type_hint
    }

    /// Return the chart-level long-note judgment hint.
    #[must_use]
    pub const fn ln_judge_hint(&self) -> LnJudgeHint {
        self.hints.ln_judge_hint
    }

    /// Return the chart-level long-note life hint.
    #[must_use]
    pub const fn ln_life_hint(&self) -> LnLifeHint {
        self.hints.ln_life_hint
    }

    /// Return the custom judgment-window offsets, if present.
    #[must_use]
    pub const fn judge_deltas(&self) -> Option<JudgementDeltas> {
        self.hints.judge_deltas
    }

    /// Return the custom life gauge deltas, if present.
    #[must_use]
    pub const fn life_deltas(&self) -> Option<LifeDeltas> {
        self.hints.life_deltas
    }

    /// Return all timed events, sorted ascending by tick.
    #[must_use]
    pub fn events(&self) -> &[Event<T, C>] {
        &self.events
    }

    /// Return the audio asset table.
    #[must_use]
    pub fn audio_assets(&self) -> &[AudioAsset] {
        &self.audio_assets
    }

    /// Replace every chart-level hint, validating the block.
    ///
    /// The hints are set once on a one-shot value. `judge_multiplier`,
    /// `life_multiplier`, and the `life_deltas` fields must be finite; a
    /// non-finite value returns [`ChartError::InvalidHint`] and leaves no
    /// partially updated value behind.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError::InvalidHint`] when a hint value is not finite.
    pub fn with_hints(mut self, hints: ChartHints) -> Result<Self, ChartError> {
        Self::validate_hints(&hints)?;
        self.hints = hints;
        Ok(self)
    }

    /// Shift the whole chart forward so that the first judgeable note lands at
    /// least `margin` after tick 0 (beatoraja `setStartNoteTime` semantics).
    ///
    /// The shift is computed against the initial BPM; every event moves by the
    /// same tick delta except the leading bar line, which stays at tick 0.
    /// Invisible notes do not count as triggers. The chart data is returned
    /// unchanged when the first note already sits at or after `margin`.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError`] when the shifted event stream violates a
    /// chart invariant.
    pub fn with_start_margin(self, margin: Duration) -> Result<Self, ChartError> {
        let timing = TimingTrack::from_events(self.init_bpm, self.resolution, &self.events)?;
        let Some(first_tick) = self.events.iter().find_map(|event| match &event.kind {
            EventKind::Note(note) if note.kind != NoteKind::Invisible => Some(event.tick()),
            _ => None,
        }) else {
            return Ok(self);
        };
        let first_time = timing.tick_to_duration(first_tick);
        if first_time >= margin {
            return Ok(self);
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "the margin exceeds the first note time, so the delta is positive and small"
        )]
        let delta_ticks = margin
            .checked_sub(first_time)
            // Defensive: `first_time >= margin` was rejected above.
            .unwrap_or_default()
            .as_secs_f64()
            * self.init_bpm
            / 60.0
            * self.resolution as f64;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "ceil() makes the delta a positive integer; one tick is the minimum shift"
        )]
        let delta = delta_ticks.ceil() as u64;
        self.rebuild_events(|event| {
            // The bar line at tick 0 stays: it doubles as the leading bar line
            // beatoraja shows before the shifted chart.
            let tick = if matches!(event.kind, EventKind::Bar) && event.tick() == 0 {
                0
            } else {
                event.tick().saturating_add(delta)
            };
            Some(Event::new(tick, event.kind))
        })
    }

    /// Return the tick of the last event in the chart data.
    #[must_use]
    pub fn last_tick(&self) -> u64 {
        self.events.last().map_or(0, Event::tick)
    }

    /// Validate the key invariants of the chart data.
    ///
    /// Checks:
    /// - `init_bpm` is positive and finite, and `resolution` is positive
    /// - chart-level hints are finite
    /// - events are sorted ascending by [`Event::sort_key`]
    /// - BPM events are positive and finite; SCROLL/SPEED rates and `JudgeRank`
    ///   percentages are finite
    /// - reference integrity: audio indices of `Note`/`Bgm` events fall within
    ///   the audio asset table
    ///
    /// # Errors
    ///
    /// Returns [`ChartError`] when any check fails.
    fn validate(&self) -> Result<(), ChartError> {
        if !BpmChange::is_valid(self.init_bpm) {
            return Err(TimingTrackError::InvalidBpm { bpm: self.init_bpm }.into());
        }
        if self.resolution == 0 {
            return Err(TimingTrackError::ZeroResolution.into());
        }
        Self::validate_hints(&self.hints)?;

        let len = self.audio_assets.len();
        for event in &self.events {
            match &event.kind {
                EventKind::Bpm { bpm } if !BpmChange::is_valid(*bpm) => {
                    return Err(ChartError::InvalidBpmEvent {
                        tick: event.tick(),
                        bpm: *bpm,
                    });
                }
                EventKind::Scroll { rate } | EventKind::Speed { rate } if !rate.is_finite() => {
                    return Err(ChartError::InvalidVisualRate {
                        tick: event.tick(),
                        rate: *rate,
                    });
                }
                EventKind::JudgeRank { percent } if !percent.is_finite() => {
                    return Err(ChartError::InvalidJudgeRank {
                        tick: event.tick(),
                        percent: *percent,
                    });
                }
                EventKind::Note(Note { audio, .. }) => {
                    for &audio_index in audio.as_slice() {
                        if audio_index.get() as usize >= len {
                            return Err(ChartError::DanglingAudioIndex {
                                index: audio_index,
                                len,
                            });
                        }
                    }
                }
                EventKind::Bgm { audio_index } if audio_index.get() as usize >= len => {
                    return Err(ChartError::DanglingAudioIndex {
                        index: *audio_index,
                        len,
                    });
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Validate every chart-level hint.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError::InvalidHint`] when a hint value is not finite.
    fn validate_hints(hints: &ChartHints) -> Result<(), ChartError> {
        for (field, candidate) in [
            ("judge_multiplier", hints.judge_multiplier),
            ("life_multiplier", hints.life_multiplier),
        ] {
            if let Some(value) = candidate
                && !value.is_finite()
            {
                return Err(ChartError::InvalidHint { field, value });
            }
        }
        if let Some(deltas) = hints.life_deltas {
            for (field, value) in [
                ("life_deltas.perfect", deltas.perfect),
                ("life_deltas.great", deltas.great),
                ("life_deltas.good", deltas.good),
                ("life_deltas.miss", deltas.miss),
            ] {
                if !value.is_finite() {
                    return Err(ChartError::InvalidHint { field, value });
                }
            }
        }
        Ok(())
    }

    /// Transform every event through a mapping function and return a new
    /// `ChartData` with all other fields unchanged.
    ///
    /// The `NoteExt` type may change (for example, erasing `BmsonNoteExt` to
    /// `()`), while the `CustomEvent` type stays the same.
    ///
    /// Typical use: when a renderer consumes only core note fields, replace the
    /// per-note extension of `Chart<BmsonNoteExt, NoCustomEvent>` with `()`;
    /// the custom event type stays unchanged.
    ///
    /// To change the `CustomEvent` type or filter events at the same time, use
    /// [`try_filter_map_events`](Self::try_filter_map_events).
    ///
    /// The result is re-sorted and re-validated. Returns [`ChartError`] when
    /// the mapped events violate a chart invariant.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError`] when the mapped events violate a chart
    /// invariant.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use bmsrs_chart::{ChartData, Event, NoteExt, NoCustomEvent, EventKind};
    /// # fn example(data: ChartData<(), NoCustomEvent>) {
    /// let mapped: ChartData<(), NoCustomEvent> = data
    ///     .try_map_events(|e| Event::new(e.tick(), e.kind.map_ext(|_| ())))
    ///     .unwrap();
    /// # }
    /// ```
    pub fn try_map_events<U: NoteExt>(
        self,
        mut f: impl FnMut(Event<T, C>) -> Event<U, C>,
    ) -> Result<ChartData<U, C>, ChartError> {
        self.rebuild_events(|e| Some(f(e)))
    }

    /// Transform every event through a mapping-and-filter function, changing
    /// both the `T` and `C` generic parameters.
    ///
    /// Events returning [`None`] are dropped. All other fields are unchanged.
    ///
    /// Difference from [`try_map_events`](Self::try_map_events):
    /// - `try_map_events` changes only `T: NoteExt` and keeps `C: CustomEvent`;
    /// - `try_filter_map_events` can change both and supports dropping events.
    ///
    /// Typical use: convert `Chart<T, BmsCustomEvent>` into
    /// `Chart<U, NoCustomEvent>` while dropping every `Custom` event. After
    /// consuming `BmsCustomEvent`, the upper layer uses this method to erase the
    /// chart to `Chart<(), NoCustomEvent>` for renderers that only depend on the
    /// core IR.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError`] when the mapped events violate a chart
    /// invariant.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use bmsrs_chart::{
    /// #     ChartData, Event, EventKind, NoCustomEvent, NoteExt,
    /// #     CustomEvent,
    /// # };
    /// # fn example(data: ChartData<(), NoCustomEvent>) {
    /// // Drop Custom events and convert the C type of the rest.
    /// let mapped: ChartData<(), NoCustomEvent> = data
    ///     .try_filter_map_events(|e| {
    ///         let tick = e.tick();
    ///         match e.kind {
    ///             EventKind::Custom(_) => None,
    ///             kind => Some(Event::new(tick, kind.map_custom(|_| NoCustomEvent))),
    ///         }
    ///     })
    ///     .unwrap();
    /// # }
    /// ```
    pub fn try_filter_map_events<U: NoteExt, D: CustomEvent>(
        self,
        f: impl FnMut(Event<T, C>) -> Option<Event<U, D>>,
    ) -> Result<ChartData<U, D>, ChartError> {
        self.rebuild_events(f)
    }

    /// Rebuild the event vector through a mapping function, sort it, and
    /// validate the result.
    ///
    /// Shared implementation of [`try_map_events`](Self::try_map_events) and
    /// [`try_filter_map_events`](Self::try_filter_map_events); field
    /// destructuring is centralized here, so adding a field only requires
    /// updating this method.
    fn rebuild_events<U: NoteExt, D: CustomEvent>(
        self,
        f: impl FnMut(Event<T, C>) -> Option<Event<U, D>>,
    ) -> Result<ChartData<U, D>, ChartError> {
        let Self {
            init_bpm,
            resolution,
            hints,
            events,
            audio_assets,
        } = self;
        let mut mapped_events: Vec<_> = events.into_iter().filter_map(f).collect();
        mapped_events.sort_by_key(Event::sort_key);
        let data = ChartData {
            init_bpm,
            resolution,
            hints,
            events: mapped_events,
            audio_assets,
        };
        data.validate()?;
        Ok(data)
    }
}

/// Top-level chart, corresponding to BMSON v2's `Bmson` root object.
///
/// Contains song metadata, chart metadata, and gameplay data.
///
/// Does not implement [`Default`] because the embedded [`ChartData`] has no
/// valid default. Song-level and chart-level metadata ([`SongInfo`],
/// [`ChartInfo`]) still implement [`Default`].
#[derive(Clone, Debug, PartialEq)]
#[expect(
    clippy::struct_field_names,
    reason = "the chart-level metadata field mirrors BMSON's chart_info naming"
)]
pub struct Chart<T: NoteExt = (), C: CustomEvent = NoCustomEvent> {
    /// Song-level metadata (title, artist, genre).
    song: SongInfo,
    /// Chart-level metadata and resources.
    chart: ChartInfo,
    /// Gameplay data (timing configuration, events, audio).
    data: ChartData<T, C>,
}

impl<T: NoteExt, C: CustomEvent> Chart<T, C> {
    /// Construct a chart and validate its metadata, resource paths, and BGA
    /// references.
    ///
    /// The embedded [`ChartData`] is already valid. This constructor
    /// additionally checks that numeric metadata is finite, that every resource
    /// path is a safe relative path, and that every BGA event's `resource_id`
    /// falls within [`bga_resources`](crate::ChartInfo::bga_resources).
    ///
    /// # Errors
    ///
    /// Returns [`ChartError::InvalidMetadata`] for a non-finite metadata value,
    /// [`ChartError::UnsafePath`] for an unsafe resource path, and
    /// [`ChartError::DanglingBgaResource`] for an out-of-range BGA reference.
    pub fn new(
        song: SongInfo,
        chart: ChartInfo,
        data: ChartData<T, C>,
    ) -> Result<Self, ChartError> {
        let validated = Self { song, chart, data };
        validated.validate_metadata()?;
        validated.validate_paths()?;
        validated.validate_bga()?;
        Ok(validated)
    }

    /// Return the song-level metadata.
    #[must_use]
    pub const fn song(&self) -> &SongInfo {
        &self.song
    }

    /// Return the chart-level metadata and resources.
    #[must_use]
    pub const fn chart_info(&self) -> &ChartInfo {
        &self.chart
    }

    /// Return the gameplay data.
    #[must_use]
    pub const fn data(&self) -> &ChartData<T, C> {
        &self.data
    }

    /// Validate finite numeric metadata.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError::InvalidMetadata`] when a metadata value is not
    /// finite.
    fn validate_metadata(&self) -> Result<(), ChartError> {
        let values = [
            (
                "judge_rank",
                self.chart
                    .judge_rank
                    .map(|specification| specification.value),
            ),
            ("total", self.chart.total),
            ("total_percent", self.chart.total_percent),
            (
                "video.fps",
                self.chart.video.as_ref().and_then(|video| video.fps),
            ),
        ];
        for (field, candidate) in values {
            if let Some(value) = candidate
                && !value.is_finite()
            {
                return Err(ChartError::InvalidMetadata { field, value });
            }
        }
        Ok(())
    }

    /// Validate every resource path.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError::UnsafePath`] when a path is absolute, carries a
    /// drive prefix or parent traversal, contains a NUL byte, or is empty.
    fn validate_paths(&self) -> Result<(), ChartError> {
        let check = |path: &Path| {
            sanitize_asset_path(path)
                .map(|_normalized| ())
                .map_err(|error| ChartError::UnsafePath {
                    path: error.path,
                    reason: error.reason,
                })
        };

        for asset in &self.data.audio_assets {
            check(&asset.path)?;
        }
        for resource in &self.chart.bga_resources {
            if let BgaResourceContent::File { path, .. } = resource {
                check(path)?;
            }
        }
        if let Some(video) = &self.chart.video {
            check(&video.path)?;
        }
        for path in [
            self.chart.title_image.as_deref(),
            self.chart.back_image.as_deref(),
            self.chart.eyecatch_image.as_deref(),
            self.chart.banner_image.as_deref(),
            self.chart.preview_music.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            check(Path::new(path))?;
        }
        Ok(())
    }

    /// Validate BGA resource references.
    ///
    /// [`ChartData`] validates every other invariant at construction, so this
    /// method only checks the cross-structure BGA reference.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError::DanglingBgaResource`] when an event references
    /// an out-of-range resource.
    fn validate_bga(&self) -> Result<(), ChartError> {
        let len = self.chart.bga_resources.len();
        for event in &self.data.events {
            if let EventKind::Bga {
                resource_id: Some(resource_id),
                ..
            } = &event.kind
                && resource_id.get() as usize >= len
            {
                return Err(ChartError::DanglingBgaResource {
                    id: *resource_id,
                    len,
                });
            }
        }
        for swbga in &self.chart.swbga_resources {
            for frame in swbga.pattern.iter().flatten() {
                if frame.get() as usize >= len {
                    return Err(ChartError::DanglingBgaResource { id: *frame, len });
                }
            }
        }
        for resource in &self.chart.bga_resources {
            if let BgaResourceContent::Sequence { frames } = resource {
                for frame in frames.iter().filter_map(|frame| frame.resource) {
                    if frame.get() as usize >= len {
                        return Err(ChartError::DanglingBgaResource { id: frame, len });
                    }
                }
            }
        }
        Ok(())
    }

    /// Transform every event through a mapping function and return a new
    /// `Chart` with all other fields unchanged.
    ///
    /// See [`ChartData::try_map_events`]. BGA references are revalidated.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError`] when the mapped events violate a chart
    /// invariant.
    pub fn try_map_events<U: NoteExt>(
        self,
        f: impl FnMut(Event<T, C>) -> Event<U, C>,
    ) -> Result<Chart<U, C>, ChartError> {
        let Self { song, chart, data } = self;
        Chart::<U, C>::new(song, chart, data.try_map_events(f)?)
    }

    /// Transform every event through a mapping-and-filter function, changing
    /// both the `T` and `C` generic parameters.
    ///
    /// See [`ChartData::try_filter_map_events`]. BGA references are revalidated.
    ///
    /// # Errors
    ///
    /// Returns [`ChartError`] when the mapped events violate a chart
    /// invariant.
    pub fn try_filter_map_events<U: NoteExt, D: CustomEvent>(
        self,
        f: impl FnMut(Event<T, C>) -> Option<Event<U, D>>,
    ) -> Result<Chart<U, D>, ChartError> {
        let Self { song, chart, data } = self;
        Chart::<U, D>::new(song, chart, data.try_filter_map_events(f)?)
    }
}
