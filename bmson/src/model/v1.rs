//! **bmson v1.0.0**: flat schema.
//!
//! This module corresponds to the v1.0.0 specification, where `Bmson` is a flat
//! object containing both metadata and chart data.
//!
//! # Conversion
//!
//! [`Bmson`] and [`crate::model::Bmson`] convert through [`TryFrom`]; the only
//! failure is a non-positive `init_bpm`.
//!
//! v1 to root (v2) splits [`BmsonInfo`] into [`crate::model::SongInfo`],
//! [`crate::model::ChartInfo`], and [`crate::model::ChartData`]. Root to v1 merges them back.
//!
//! # Serde
//!
//! Top-level types use v1-specific field names (`info`, `sound_channels`, and
//! `notes` as root keys). Leaf types are reused from the root module.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::model::{
    BGA, BarLine, BpmEvent, KeyChannel, LnMode, MineChannel, ModeHint, ScrollEvent, StopEvent,
};

/// Top-level bmson object in the v1.0.0 schema.
///
/// ```json
/// {
///   "version": "1.0.0",
///   "info": { "title": "...", ... },
///   "lines": [ ... ],
///   "bpm_events": [ ... ],
///   "stop_events": [ ... ],
///   "sound_channels": [ ... ],
///   "bga": { ... }
/// }
/// ```
///
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bmson {
    /// bmson format version (should be `"1.0.0"`).
    pub version: String,

    /// Metadata object.
    pub info: BmsonInfo,

    /// Barline positions. `None` auto-generates 4/4; `Some([])` means no
    /// barlines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<BarLine>>,

    /// BPM change events (the specification allows null; null is treated as
    /// empty).
    #[serde(default, deserialize_with = "crate::model::null_to_default")]
    pub bpm_events: Vec<BpmEvent>,

    /// Stop (pause) events (the specification allows null; null is treated as
    /// empty).
    #[serde(default, deserialize_with = "crate::model::null_to_default")]
    pub stop_events: Vec<StopEvent>,

    /// Sound channels (v1 uses `notes` inside each channel).
    #[serde(default)]
    pub sound_channels: Vec<SoundChannel>,

    /// Background animation data.
    pub bga: BGA,

    /// Scroll speed events.
    #[serde(default)]
    pub scroll_events: Vec<ScrollEvent>,
    /// Mine channels.
    #[serde(default)]
    pub mine_channels: Vec<MineChannel>,
    /// Invisible key channels.
    #[serde(default)]
    pub key_channels: Vec<KeyChannel>,
}

/// Metadata object in the v1 schema.
///
/// Contains all information about the song and this specific chart.
///
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BmsonInfo {
    /// Song title.
    pub title: String,

    /// Subtitle (default `""`).
    #[serde(default)]
    pub subtitle: String,

    /// Main artist.
    pub artist: String,

    /// Other contributors (`["key:value", ...]`).
    #[serde(default, deserialize_with = "crate::model::null_to_default")]
    pub subartists: Vec<String>,

    /// Genre.
    pub genre: String,

    /// Game mode hint (default `"beat-7k"`).
    #[serde(default)]
    pub mode_hint: ModeHint,

    /// Chart name / difficulty label (default `""`).
    #[serde(default)]
    pub chart_name: String,

    /// Numeric difficulty level.
    pub level: u64,

    /// Initial BPM.
    pub init_bpm: f64,

    /// Judgment window (0-100 scale, default 100).
    #[serde(default = "default_100")]
    pub judge_rank: f64,

    /// Life gauge charge amount (0-100 scale, default 100).
    #[serde(default = "default_100")]
    pub total: f64,

    /// Background image (during gameplay).
    #[serde(
        default,
        deserialize_with = "crate::model::de_opt_path",
        skip_serializing_if = "Option::is_none"
    )]
    pub back_image: Option<PathBuf>,

    /// Eyecatch image (loading screen).
    #[serde(
        default,
        deserialize_with = "crate::model::de_opt_path",
        skip_serializing_if = "Option::is_none"
    )]
    pub eyecatch_image: Option<PathBuf>,

    /// Banner image (song selection and result screens).
    #[serde(
        default,
        deserialize_with = "crate::model::de_opt_path",
        skip_serializing_if = "Option::is_none"
    )]
    pub banner_image: Option<PathBuf>,

    /// Preview audio path.
    #[serde(
        default,
        deserialize_with = "crate::model::de_opt_path",
        skip_serializing_if = "Option::is_none"
    )]
    pub preview_music: Option<PathBuf>,

    /// Title image shown before gameplay starts. Equivalent to `#BACKBMP` in the
    /// OADX+ skin system.
    #[serde(
        default,
        deserialize_with = "crate::model::de_opt_path",
        skip_serializing_if = "Option::is_none"
    )]
    pub title_image: Option<PathBuf>,

    /// Beat resolution (default 240).
    #[serde(
        default = "crate::model::default_resolution",
        deserialize_with = "crate::model::deserialize_resolution"
    )]
    pub resolution: u64,

    /// Long-note type, a beatoraja extension (JSON key `lnType`).
    #[serde(alias = "lnType", default, skip_serializing_if = "Option::is_none")]
    pub ln_type: Option<LnMode>,
}

/// Default value 100.0 used by `#[serde(default)]` on fields such as `judge_rank`.
const fn default_100() -> f64 {
    100.0
}

/// Sound channel in the v1 schema.
///
/// Same as [`crate::model::SoundChannel`], except the note field is `notes` (v1
/// convention) rather than `note_events` (v2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoundChannel {
    /// Audio file name.
    #[serde(deserialize_with = "crate::model::de_path")]
    pub name: PathBuf,
    /// Notes referencing this audio file.
    #[serde(rename = "notes")]
    pub notes: Vec<crate::model::NoteEvent>,
}

impl SoundChannel {}

use crate::model::{Bmson as RootBmson, ChartData, ChartInfo, SongInfo};

impl TryFrom<Bmson> for RootBmson {
    type Error = crate::model::UpgradeError;

    fn try_from(v1: Bmson) -> Result<Self, Self::Error> {
        let info = v1.info;
        if info.init_bpm <= 0.0 {
            return Err(crate::model::UpgradeError::InvalidInitBpm { bpm: info.init_bpm });
        }

        let song_info = SongInfo {
            title: info.title,
            artist: info.artist,
            genre: info.genre,
        };

        let chart_info = ChartInfo {
            subtitle: info.subtitle,
            subartists: info.subartists,
            chart_name: info.chart_name,
            level: info.level,
            back_image: info.back_image,
            eyecatch_image: info.eyecatch_image,
            banner_image: info.banner_image,
            preview_music: info.preview_music,
            title_image: info.title_image,
            bga: v1.bga,
        };

        let chart_data = ChartData {
            mode_hint: info.mode_hint,
            ln_type_hint: info.ln_type.map(crate::model::ln_mode_to_type_hint),
            ln_judge_hint: crate::model::LnJudge::Normal,
            ln_life_hint: crate::model::LnLife::Normal,
            init_bpm: info.init_bpm,
            judge_multiplier: info.judge_rank / 100.0,
            life_multiplier: info.total / 100.0,
            resolution: info.resolution,
            lines: v1.lines,
            bpm_events: v1.bpm_events,
            stop_events: v1.stop_events,
            sound_channels: v1
                .sound_channels
                .into_iter()
                .map(|ch| crate::model::SoundChannel {
                    name: ch.name,
                    note_events: ch
                        .notes
                        .into_iter()
                        .map(|mut note| {
                            crate::model::common::backfill_ln_type_hint(&mut note);
                            note
                        })
                        .collect(),
                })
                .collect(),
            judge_deltas: None,
            life_deltas: None,
        };

        Ok(Self {
            version: v1.version,
            song_info,
            chart_info,
            chart_data,
            scroll_events: v1.scroll_events,
            mine_channels: v1.mine_channels,
            key_channels: v1.key_channels,
        })
    }
}

impl TryFrom<RootBmson> for Bmson {
    type Error = crate::model::UpgradeError;

    fn try_from(root: RootBmson) -> Result<Self, Self::Error> {
        if root.chart_data.init_bpm <= 0.0 {
            return Err(crate::model::UpgradeError::InvalidInitBpm {
                bpm: root.chart_data.init_bpm,
            });
        }
        let info = BmsonInfo {
            title: root.song_info.title,
            subtitle: root.chart_info.subtitle,
            artist: root.song_info.artist,
            subartists: root.chart_info.subartists,
            genre: root.song_info.genre,
            mode_hint: root.chart_data.mode_hint,
            chart_name: root.chart_info.chart_name,
            level: root.chart_info.level,
            init_bpm: root.chart_data.init_bpm,
            judge_rank: root.chart_data.judge_multiplier * 100.0,
            total: root.chart_data.life_multiplier * 100.0,
            back_image: root.chart_info.back_image,
            eyecatch_image: root.chart_info.eyecatch_image,
            banner_image: root.chart_info.banner_image,
            preview_music: root.chart_info.preview_music,
            title_image: root.chart_info.title_image,
            resolution: root.chart_data.resolution,
            ln_type: root.chart_data.ln_type_hint.map(|hint| match hint {
                crate::model::LnType::Cn => crate::model::LnMode::Cn,
                crate::model::LnType::Hcn => crate::model::LnMode::Hcn,
                crate::model::LnType::Hln => crate::model::LnMode::Hln,
                // An explicit `ln` stays explicit so the undeclared state
                // survives v2 -> v1 -> v2 roundtrips.
                crate::model::LnType::Ln => crate::model::LnMode::Ln,
            }),
        };

        Ok(Self {
            version: root.version,
            info,
            lines: root.chart_data.lines,
            bpm_events: root.chart_data.bpm_events,
            stop_events: root.chart_data.stop_events,
            sound_channels: root
                .chart_data
                .sound_channels
                .into_iter()
                .map(|ch| SoundChannel {
                    name: ch.name,
                    notes: ch.note_events,
                })
                .collect(),
            bga: root.chart_info.bga,
            scroll_events: root.scroll_events,
            mine_channels: root.mine_channels,
            key_channels: root.key_channels,
        })
    }
}
