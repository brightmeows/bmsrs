//! `KaleidBeat` declaration header storage and queries.
//!
//! Every field in this module is a `KaleidBeat` extension: none of these
//! commands are defined by the BMS specification or beatoraja. The model keeps
//! them out of the standard header groups so ordinary charts stay unchanged.

use bmsrs_bms_values::{BgaOverflow, BmsHeaderKaleid, SongSoundMode};

/// Borrowed view over the stored `KaleidBeat` declaration headers.
///
/// Every accessor returns a `KaleidBeat` extension value: none of these
/// commands are defined by the BMS specification or beatoraja.
#[derive(Debug, Clone, Copy)]
pub struct Kaleid<'a> {
    /// Header commands in source order.
    pub headers: &'a [BmsHeaderKaleid],
}

impl<'a> Kaleid<'a> {
    /// Return the payload of the last header matching `f`.
    /// Return the payload of the last header matching `f`.
    fn last<T>(&self, f: impl Fn(&BmsHeaderKaleid) -> Option<T>) -> Option<T> {
        self.headers.iter().rev().find_map(f)
    }

    /// Return the string payload of the last header matching `f`.
    /// Return the string payload of the last header matching `f`.
    fn last_str(&self, f: impl Fn(&'a BmsHeaderKaleid) -> Option<&'a str>) -> Option<&'a str> {
        self.headers.iter().rev().find_map(f)
    }

    /// Loading-screen image (`#LOADINGFILE`).
    #[must_use]
    pub fn loading_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::LoadingFile(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// READY-screen image (`#READYFILE`).
    #[must_use]
    pub fn ready_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::ReadyFile(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// BGA overflow mode (`#BGAOVERFLOW`).
    #[must_use]
    pub fn bga_overflow(&self) -> Option<BgaOverflow> {
        self.last(|h| match h {
            BmsHeaderKaleid::BgaOverflow(value) => Some(*value),
            _ => None,
        })
    }

    /// Differential-patch target hash (`#TARGETHASH`).
    #[must_use]
    pub fn target_hash(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::TargetHash(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// `SoundFont` used by `BMD` synthesis (`#SOUNDFONT`).
    #[must_use]
    pub fn sound_font(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::SoundFont(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// Song-select confirm sound (`#DECIDEFILE`).
    #[must_use]
    pub fn decide_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::DecideFile(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// Hard-gauge close sound (`#PLAYSTOPFILE`).
    #[must_use]
    pub fn play_stop_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::PlayStopFile(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// Generic result-screen sound (`#RESULTFILE`).
    #[must_use]
    pub fn result_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::ResultFile(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// Result sound played on clear (`#RESULTCLEARFILE`).
    #[must_use]
    pub fn result_clear_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::ResultClearFile(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// Result sound played on failure (`#RESULTFAILFILE`).
    #[must_use]
    pub fn result_fail_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::ResultFailFile(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// Result sound played only on the first play (`#RESULTFIRSTFILE`).
    #[must_use]
    pub fn result_first_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderKaleid::ResultFirstFile(value) => Some(value.as_str()),
            _ => None,
        })
    }

    /// Song-sound playback mode (`#SONGSOUNDMODE`).
    #[must_use]
    pub fn song_sound_mode(&self) -> Option<SongSoundMode> {
        self.last(|h| match h {
            BmsHeaderKaleid::SongSoundMode(value) => Some(*value),
            _ => None,
        })
    }

    /// Return whether every declaration is absent.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.headers.is_empty()
    }
}
