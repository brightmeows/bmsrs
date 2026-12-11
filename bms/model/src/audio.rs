//! Audio header storage and queries.

use std::collections::BTreeMap;

use bmsrs_bms_values::{BmsBase, BmsHeaderResDefAudio, ExWavParams, WavCmdParams, WavIndex};
use bmsrs_pipeline::SourceFormat;

use crate::SynthParams;

/// One `#WAV` source.
///
/// `File` is the standard BMS file reference. `Synth` is a `KaleidBeat`
/// extension used by BMD charts and is not part of the BMS specification or
/// beatoraja.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WavSource {
    /// Ordinary audio file name.
    File(String),
    /// BMD synthesis parameters.
    Synth(SynthParams),
}

impl WavSource {
    /// Return the file name when this is a file source.
    #[must_use]
    pub fn file(&self) -> Option<&str> {
        match self {
            Self::File(path) => Some(path),
            Self::Synth(_) => None,
        }
    }
}

/// Borrowed view over the stored audio headers.
#[derive(Debug, Clone, Copy)]
pub struct Audio<'a> {
    /// Header commands in source order.
    pub headers: &'a [BmsHeaderResDefAudio],
    /// Source format, deciding the BMD synthesis derivation.
    pub(crate) format: SourceFormat,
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

    /// `#WAV` definitions: file names or BMD synthesis parameters, folded in
    /// source order with last-wins per id.
    ///
    /// In a `BMD` chart, a `#WAV` value that parses as synthesis parameters
    /// becomes [`WavSource::Synth`]; otherwise every definition is
    /// [`WavSource::File`]. An `#EXWAV` entry also supplies the file source
    /// for its index.
    ///
    /// `BMD` synthesis entries are a `KaleidBeat` extension; ordinary charts
    /// only contain [`WavSource::File`].
    #[must_use]
    pub fn wav_sources(&self) -> BTreeMap<WavIndex, WavSource> {
        let mut sources = BTreeMap::new();
        for header in self.headers {
            match header {
                BmsHeaderResDefAudio::Wav { id, filename } => {
                    let source = if self.format == SourceFormat::Bmd
                        && let Some(params) = SynthParams::parse(filename)
                    {
                        WavSource::Synth(params)
                    } else {
                        WavSource::File(filename.clone())
                    };
                    sources.insert(*id, source);
                }
                BmsHeaderResDefAudio::ExWav { id, params } => {
                    sources.insert(*id, WavSource::File(params.filename.clone()));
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
