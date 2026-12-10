//! Display header storage and queries.

use bmsrs_bms_values::{BmsHeaderDisplay, DifficultyLevel};

/// Borrowed view over the stored display headers.
#[derive(Debug, Clone, Copy)]
pub struct Display<'a> {
    /// Header commands in source order.
    pub headers: &'a [BmsHeaderDisplay],
}

impl<'a> Display<'a> {
    /// Return the payload of the last header matching `f`.
    /// Return the payload of the last header matching `f`.
    fn last<T>(&self, f: impl Fn(&BmsHeaderDisplay) -> Option<T>) -> Option<T> {
        self.headers.iter().rev().find_map(f)
    }

    /// Return the string payload of the last header matching `f`.
    /// Return the string payload of the last header matching `f`.
    fn last_str(&self, f: impl Fn(&'a BmsHeaderDisplay) -> Option<&'a str>) -> Option<&'a str> {
        self.headers.iter().rev().find_map(f)
    }

    /// Loading screen image (`#STAGEFILE`).
    #[must_use]
    pub fn stage_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderDisplay::StageFile(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Banner image (`#BANNER`).
    #[must_use]
    pub fn banner(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderDisplay::Banner(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Background image (`#BACKBMP`).
    #[must_use]
    pub fn back_bmp(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderDisplay::BackBmp(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Character animation file (`#CHARFILE`).
    #[must_use]
    pub fn char_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderDisplay::CharFile(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Difficulty value (`#PLAYLEVEL`).
    #[must_use]
    pub fn play_level(&self) -> Option<f64> {
        self.last(|h| match h {
            BmsHeaderDisplay::PlayLevel(v) => Some(*v),
            _ => None,
        })
    }

    /// Difficulty category 1-5 (`#DIFFICULTY`).
    #[must_use]
    pub fn difficulty(&self) -> Option<DifficultyLevel> {
        self.last(|h| match h {
            BmsHeaderDisplay::Difficulty(d) => Some(*d),
            _ => None,
        })
    }

    /// Preview audio file (`#PREVIEW`).
    #[must_use]
    pub fn preview(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderDisplay::Preview(s) => Some(s.as_str()),
            _ => None,
        })
    }
}
