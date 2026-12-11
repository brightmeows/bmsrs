//! Metadata header storage and queries.

use std::collections::BTreeMap;

use bmsrs_bms_values::{BmsHeaderMetadata, TextIndex};

/// Borrowed view over the stored metadata headers.
#[derive(Debug, Clone, Copy)]
pub struct Metadata<'a> {
    /// Header commands in source order.
    pub headers: &'a [BmsHeaderMetadata],
}

impl<'a> Metadata<'a> {
    /// Return the string payload of the last header matching `f`.
    fn last_str(&self, f: impl Fn(&'a BmsHeaderMetadata) -> Option<&'a str>) -> Option<&'a str> {
        self.headers.iter().rev().find_map(f)
    }

    /// Song title (`#TITLE`).
    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::Title(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Song subtitle (`#SUBTITLE`).
    #[must_use]
    pub fn subtitle(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::Subtitle(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Main artist / composer (`#ARTIST`).
    #[must_use]
    pub fn artist(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::Artist(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Co-creators (`#SUBARTIST`).
    #[must_use]
    pub fn sub_artist(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::SubArtist(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Music genre (`#GENRE` / `#GENLE`).
    #[must_use]
    pub fn genre(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::Genre(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// BMS chart author name (`#MAKER`).
    #[must_use]
    pub fn maker(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::Maker(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Text shown in the song list (`#COMMENT`).
    #[must_use]
    pub fn comment(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::Comment(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Character encoding hint (`#CHARSET`).
    #[must_use]
    pub fn charset(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::Charset(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Author website URL (`%URL`).
    #[must_use]
    pub fn url(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::Url(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Author email address (`%EMAIL`).
    #[must_use]
    pub fn email(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderMetadata::Email(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Timed on-screen text definitions (`#TEXTxx`, `#SONGxx`), last value
    /// per id.
    #[must_use]
    pub fn text_defs(&self) -> BTreeMap<TextIndex, String> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderMetadata::Text { id, value } = header {
                defs.insert(*id, value.clone());
            }
        }
        defs
    }
}
