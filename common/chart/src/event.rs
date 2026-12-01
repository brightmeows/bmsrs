//! Unified event types and format-extension traits.
//!
//! All timed events live in a single `Vec<Event<T, C>>` sorted by tick, enabling
//! uniform iteration and binary search.
//!
//! [`Event`] separates the tick position from the event kind ([`EventKind`]),
//! avoiding a repeated `tick` field on every variant.
//!
//! Generic parameters:
//! - `T`: per-note extension data (carried in [`Note`]).
//! - `C`: format-specific custom event type (carried in [`EventKind::Custom`]).
//!
//! # Ordering
//!
//! Processors sort events by `(tick, priority)`. [`EventKind::priority`] defines
//! the order of events at the same tick:
//!
//! `Bar(0)`, then `Note`/`BGA`/`BGM` (1), then `BPM`/`JudgeRank` (2), then
//! `Stop` (3), then `Scroll` (4), then `Speed` (5), then `Custom` (6).

use std::fmt::Debug;
use std::time::Duration;

use crate::audio::AudioIndex;
use crate::mode::{Lane, NoteSide};
use crate::note::{LnJudgeHint, LnLifeHint, LnTypeHint, NoteAudio, NoteKind, NoteRole};
use crate::visual::{BgaLayer, BgaResourceId};

// EventKind enum

/// Event kind (without the tick position).
///
/// [`Event`] extracts `tick` into the outer struct; this enum only expresses
/// "what happened".
#[derive(Clone, Debug, PartialEq)]
pub enum EventKind<T, C: CustomEvent = NoCustomEvent> {
    /// Playable note.
    Note(Note<T>),
    /// BGM (background music) event: triggers audio without gameplay interaction.
    Bgm {
        /// Index into [`crate::ChartData::audio_assets`].
        audio_index: AudioIndex,
    },
    /// BPM change.
    Bpm {
        /// New BPM value.
        bpm: f64,
    },
    /// Judgment width override (channel `A0` referencing `#EXRANKxx`).
    ///
    /// The percentage defines the judgment window from this tick onward
    /// (`100` is the standard width); the engine-specific mapping from the
    /// percentage to concrete windows stays with the caller.
    JudgeRank {
        /// Judgment width percentage (`100` is standard).
        percent: f64,
    },
    /// Stop / pause event.
    Stop {
        /// Pause duration; scrolling freezes while time keeps flowing.
        duration: Duration,
    },
    /// Scroll speed multiplier change.
    Scroll {
        /// Scroll speed multiplier (`1.0` is standard; negative means reverse).
        rate: f64,
    },
    /// Visual note spacing (SPEED) keyframe change.
    ///
    /// Controls the visual density of notes between keyframes through linear
    /// interpolation. Unlike [`Scroll`](Self::Scroll), which affects scroll
    /// speed, SPEED only affects how tightly notes are packed on screen and is
    /// unrelated to timing.
    Speed {
        /// Spacing multiplier at this keyframe.
        rate: f64,
    },
    /// BGA (background animation) display event.
    Bga {
        /// BGA layer targeted by this event.
        layer: BgaLayer,
        /// Index into [`crate::ChartInfo::bga_resources`].
        ///
        /// [`None`] clears the layer: referencing an undefined BMP index
        /// leaves the layer blank instead of showing a resource.
        resource_id: Option<BgaResourceId>,
    },
    /// Barline for visual display.
    Bar,
    /// Format-specific custom event.
    Custom(C),
}

impl<T, C: CustomEvent> EventKind<T, C> {
    /// Return the sort priority (lower numbers come first).
    ///
    /// Events at the same tick sort by ascending priority. The convention is:
    ///
    /// `Bar(0)`, then `Note`/`BGA`/`BGM` (1), then `BPM`/`JudgeRank` (2), then
    /// `Stop` (3), then `Scroll` (4), then `Speed` (5), then `Custom` (6).
    #[must_use]
    pub const fn priority(&self) -> u8 {
        match self {
            Self::Bar => 0,
            Self::Note(_) | Self::Bga { .. } | Self::Bgm { .. } => 1,
            Self::Bpm { .. } | Self::JudgeRank { .. } => 2,
            Self::Stop { .. } => 3,
            Self::Scroll { .. } => 4,
            Self::Speed { .. } => 5,
            Self::Custom(_) => 6,
        }
    }

    /// Map the `Custom` variant's payload from `C` to `D`, rebuilding every other
    /// variant as-is.
    ///
    /// Changes the event's [`CustomEvent`] type parameter while keeping non-
    /// `Custom` variants unchanged. The closure runs only for the `Custom`
    /// variant; every other variant passes through without calling it. A caller
    /// that has no custom payload of its own uses [`NoCustomEvent`] as `D`
    /// rather than inventing a placeholder variant inside its own event type.
    /// Typical use: dropping engine-specific custom events to convert
    /// `Chart<T, BmsCustomEvent>` into `Chart<T, NoCustomEvent>`.
    ///
    /// # Example
    ///
    /// ```
    /// use bmsrs_chart::{EventKind, NoCustomEvent};
    ///
    /// let kind: EventKind<(), NoCustomEvent> = EventKind::Bar;
    // Bar is not Custom: the closure never runs and Bar comes back unchanged.
    /// let mapped = kind.map_custom(|_| NoCustomEvent);
    /// assert!(matches!(mapped, EventKind::Bar));
    /// ```
    #[must_use]
    pub fn map_custom<F, D: CustomEvent>(self, f: F) -> EventKind<T, D>
    where
        F: FnOnce(C) -> D,
    {
        match self {
            Self::Note(note) => EventKind::Note(note),
            Self::Bgm { audio_index } => EventKind::Bgm { audio_index },
            Self::Bpm { bpm } => EventKind::Bpm { bpm },
            Self::JudgeRank { percent } => EventKind::JudgeRank { percent },
            Self::Stop { duration } => EventKind::Stop { duration },
            Self::Scroll { rate } => EventKind::Scroll { rate },
            Self::Speed { rate } => EventKind::Speed { rate },
            Self::Bga { layer, resource_id } => EventKind::Bga { layer, resource_id },
            Self::Bar => EventKind::Bar,
            Self::Custom(c) => EventKind::Custom(f(c)),
        }
    }

    /// Map the `Note` variant's `ext` field from `T` to `U`, rebuilding every
    /// other variant as-is.
    ///
    /// Changes the event's [`NoteExt`] type parameter while keeping non-`Note`
    /// variants unchanged. The closure runs only for the `Note` variant; every
    /// other variant passes through without calling it. Typical use: erasing
    /// BMSON extension data to convert `Chart<BmsonNoteExt>` into `Chart<()>`.
    ///
    /// # Example
    ///
    /// ```
    /// use std::num::NonZeroU8;
    /// use bmsrs_chart::{EventKind, Lane, Note, NoteKind, NoteSide};
    ///
    /// let kind = EventKind::<i32, bmsrs_chart::NoCustomEvent>::Note(Note {
    ///     side: NoteSide::P1,
    ///     lane: Lane::Key(NonZeroU8::new(1).unwrap()),
    ///     kind: NoteKind::Normal,
    ///     role: bmsrs_chart::NoteRole::Normal,
    ///     audio: bmsrs_chart::NoteAudio::none(),
    ///     ext: 42,
    /// });
    /// let mapped = kind.map_ext(|_| ());
    /// if let EventKind::Note(Note { ext, .. }) = mapped {
    ///     assert_eq!(ext, ());
    /// }
    /// ```
    #[must_use]
    pub fn map_ext<U, F>(self, f: F) -> EventKind<U, C>
    where
        F: FnOnce(T) -> U,
    {
        match self {
            Self::Note(note) => EventKind::Note(note.map_ext(f)),
            Self::Bgm { audio_index } => EventKind::Bgm { audio_index },
            Self::Bpm { bpm } => EventKind::Bpm { bpm },
            Self::JudgeRank { percent } => EventKind::JudgeRank { percent },
            Self::Stop { duration } => EventKind::Stop { duration },
            Self::Scroll { rate } => EventKind::Scroll { rate },
            Self::Speed { rate } => EventKind::Speed { rate },
            Self::Bga { layer, resource_id } => EventKind::Bga { layer, resource_id },
            Self::Bar => EventKind::Bar,
            Self::Custom(c) => EventKind::Custom(c),
        }
    }
}

// Event struct

/// A single timed event in a chart.
///
/// Separates the tick position from the event kind. The tick of every event
/// variant is stored here instead of being repeated per variant.
///
/// Processors must insert events in the desired same-tick order before sorting,
/// because the stable sort preserves insertion order.
///
/// # Construction
///
/// ```rust
/// use bmsrs_chart::{Event, EventKind};
///
/// let ev: Event = Event::bar(480);
/// assert_eq!(ev.tick(), 480);
/// assert_eq!(ev.kind.priority(), 0);
/// ```
///
#[derive(Clone, Debug, PartialEq)]
pub struct Event<T: NoteExt = (), C: CustomEvent = NoCustomEvent> {
    /// Tick position.
    tick: u64,
    /// Event kind.
    pub kind: EventKind<T, C>,
}

impl<T: NoteExt, C: CustomEvent> Event<T, C> {
    /// Create a new event.
    #[must_use]
    pub const fn new(tick: u64, kind: EventKind<T, C>) -> Self {
        Self { tick, kind }
    }

    /// Return this event's tick position.
    #[must_use]
    pub const fn tick(&self) -> u64 {
        self.tick
    }

    /// Return the sort priority (delegates to [`EventKind::priority`]).
    #[must_use]
    pub const fn priority(&self) -> u8 {
        self.kind.priority()
    }

    /// Composite key for stable sorting: `(tick, priority)`.
    ///
    /// Centralizes the "same-tick event ordering" convention (see
    /// [`EventKind::priority`]). Processors should use this method as the only
    /// sorting entry point so the rule does not scatter.
    #[must_use]
    pub const fn sort_key(&self) -> (u64, u8) {
        (self.tick, self.kind.priority())
    }

    // Convenience constructors

    /// Create a barline event.
    #[must_use]
    pub const fn bar(tick: u64) -> Self {
        Self::new(tick, EventKind::Bar)
    }

    /// Create a BGM event.
    #[must_use]
    pub const fn bgm(tick: u64, audio_index: AudioIndex) -> Self {
        Self::new(tick, EventKind::Bgm { audio_index })
    }

    /// Create a BPM change event.
    #[must_use]
    pub const fn bpm(tick: u64, bpm: f64) -> Self {
        Self::new(tick, EventKind::Bpm { bpm })
    }

    /// Create a stop event.
    #[must_use]
    pub const fn stop(tick: u64, duration: Duration) -> Self {
        Self::new(tick, EventKind::Stop { duration })
    }

    /// Create a scroll speed change event.
    #[must_use]
    pub const fn scroll(tick: u64, rate: f64) -> Self {
        Self::new(tick, EventKind::Scroll { rate })
    }

    /// Create a SPEED keyframe event.
    #[must_use]
    pub const fn speed(tick: u64, rate: f64) -> Self {
        Self::new(tick, EventKind::Speed { rate })
    }

    /// Create a note event from a [`Note`].
    #[must_use]
    pub const fn note(tick: u64, note: Note<T>) -> Self {
        Self::new(tick, EventKind::Note(note))
    }
}

// NoteExt trait

/// Trait for format-specific per-note extension data.
///
/// Every accessor defaults to `None`, so a format that lacks a concept
/// implements nothing. The player copies these values into
/// `NotePoint`, which is the only polymorphic read site: a field the trait
/// does not expose is invisible through `NoteRef`.
///
/// The built-in `()` implements this trait at zero cost.
pub trait NoteExt: Clone + Debug + PartialEq + Eq + Default {
    /// Per-note volume override (percentage), if the format provides one.
    fn volume(&self) -> Option<i8> {
        None
    }

    /// Per-note pan override, if the format provides one.
    fn pan(&self) -> Option<i8> {
        None
    }

    /// Per-note long-note type override, if the format provides one.
    fn ln_type_hint(&self) -> Option<LnTypeHint> {
        None
    }

    /// Per-note long-note judgment override, if the format provides one.
    fn ln_judge_hint(&self) -> Option<LnJudgeHint> {
        None
    }

    /// Per-note long-note life override, if the format provides one.
    fn ln_life_hint(&self) -> Option<LnLifeHint> {
        None
    }
}

impl NoteExt for () {}

/// A playable note payload.
///
/// Groups the six fields that always travel together: player side, lane, note
/// kind, gameplay role, audio layers, and format-specific extension data.
#[derive(Clone, Debug, PartialEq)]
pub struct Note<T = ()> {
    /// Player side.
    pub side: NoteSide,
    /// Key / scratch / pedal.
    pub lane: Lane,
    /// Note kind (normal, long, mine, invisible).
    pub kind: NoteKind,
    /// Note role during gameplay (normal or release).
    pub role: NoteRole,
    /// Audio layers played by this note.
    pub audio: NoteAudio,
    /// Format-specific extension data (`()` when there is none).
    pub ext: T,
}

impl<T> Note<T> {
    /// Map the extension data.
    #[must_use]
    pub fn map_ext<U>(self, f: impl FnOnce(T) -> U) -> Note<U> {
        Note {
            side: self.side,
            lane: self.lane,
            kind: self.kind,
            role: self.role,
            audio: self.audio,
            ext: f(self.ext),
        }
    }
}

impl<T: NoteExt> Note<T> {
    /// Construct a note with default extension data.
    #[must_use]
    pub fn new(
        side: NoteSide,
        lane: Lane,
        kind: NoteKind,
        role: NoteRole,
        audio: NoteAudio,
    ) -> Self {
        Self {
            side,
            lane,
            kind,
            role,
            audio,
            ext: T::default(),
        }
    }
}

// CustomEvent trait

/// Trait for format-specific custom event types (a marker trait).
pub trait CustomEvent: Clone + Debug + PartialEq + Eq {}

/// Sentinel type: no custom events.
///
/// When `C = NoCustomEvent`, the Custom variant carries this type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NoCustomEvent;

impl CustomEvent for NoCustomEvent {}
