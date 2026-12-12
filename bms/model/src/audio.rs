//! Audio header storage and queries.

use std::collections::BTreeMap;

use bmsrs_bms_values::{BmsBase, BmsHeaderResDefAudio, ExWavParams, WavCmdParams, WavIndex};

/// Borrowed view over the stored audio headers.
#[derive(Debug, Clone, Copy)]
pub struct Audio<'a> {
    /// Header commands in source order.
    pub headers: &'a [BmsHeaderResDefAudio],
}

impl<'a> Audio<'a> {
    /// Return the payload of the last header matching `f`.
    /// Return the payload of the last header matching `f`.
    fn last<T>(&self, f: impl Fn(&BmsHeaderResDefAudio) -> Option<T>) -> Option<T> {
        self.headers.iter().rev().find_map(f)
    }

    /// Return the string payload of the last header matching `f`.
    /// Return the string payload of the last header matching `f`.
    fn last_str(&self, f: impl Fn(&'a BmsHeaderResDefAudio) -> Option<&'a str>) -> Option<&'a str> {
        self.headers.iter().rev().find_map(f)
    }

    /// `#WAV` file names by index, folded in source order with last-wins per
    /// id. An `#EXWAV` entry also supplies the file name for its index.
    #[must_use]
    pub fn wav_sources(&self) -> BTreeMap<WavIndex, String> {
        let mut sources = BTreeMap::new();
        for header in self.headers {
            match header {
                BmsHeaderResDefAudio::Wav { id, filename } => {
                    sources.insert(*id, filename.clone());
                }
                BmsHeaderResDefAudio::ExWav { id, params } => {
                    sources.insert(*id, params.filename.clone());
                }
                _ => {}
            }
        }
        sources
    }

    /// `#EXWAV` effect parameters by index (pan, volume, frequency), last
    /// value per id.
    #[must_use]
    pub fn ex_wav_params(&self) -> BTreeMap<WavIndex, ExWavParams> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderResDefAudio::ExWav { id, params } = header {
                defs.insert(*id, params.clone());
            }
        }
        defs
    }

    /// Audio playback command (`#WAVCMD`).
    #[must_use]
    pub fn wav_cmd(&self) -> Option<WavCmdParams> {
        self.last(|h| match h {
            BmsHeaderResDefAudio::WavCmd { params } => Some(params.clone()),
            _ => None,
        })
    }

    /// CD track reference (`#CDDA`).
    #[must_use]
    pub fn cdda(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderResDefAudio::Cdda(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// MIDI file reference (`#MIDIFILE`).
    #[must_use]
    pub fn midifile(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderResDefAudio::Midifile(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Directory prefix for audio file lookup (`#PATH_WAV`).
    #[must_use]
    pub fn path_wav(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderResDefAudio::PathWav(s) => Some(s.as_str()),
            _ => None,
        })
    }
}

/// Normalize the index ids of one audio header in place.
pub fn normalize(header: &mut BmsHeaderResDefAudio, global: BmsBase) {
    let base = crate::family_base(global, true);
    match header {
        BmsHeaderResDefAudio::Wav { id, .. } | BmsHeaderResDefAudio::ExWav { id, .. } => {
            *id = WavIndex::from(id.normalize(base));
        }
        _ => {}
    }
}
