//! Visual header storage and queries.

use std::collections::BTreeMap;

use bmsrs_bms_values::{
    ArgbParams, AtBgaParams, BgaParams, BmpIndex, BmsBase, BmsHeaderResDefVisual, ExBmpParams,
    PoorBgaMode, SeekIndex, SwBgaParams,
};

// Visual resources

/// Borrowed view over the stored visual headers.
#[derive(Debug, Clone, Copy)]
pub struct Visual<'a> {
    /// Header commands in source order.
    pub headers: &'a [BmsHeaderResDefVisual],
}

impl<'a> Visual<'a> {
    /// Return the payload of the last header matching `f`.
    /// Return the payload of the last header matching `f`.
    fn last<T>(&self, f: impl Fn(&BmsHeaderResDefVisual) -> Option<T>) -> Option<T> {
        self.headers.iter().rev().find_map(f)
    }

    /// Return the string payload of the last header matching `f`.
    /// Return the string payload of the last header matching `f`.
    fn last_str(
        &self,
        f: impl Fn(&'a BmsHeaderResDefVisual) -> Option<&'a str>,
    ) -> Option<&'a str> {
        self.headers.iter().rev().find_map(f)
    }

    /// Image and BGA file definitions (`#BMP`), last value per id.
    #[must_use]
    pub fn bmp_files(&self) -> BTreeMap<BmpIndex, String> {
        let mut files = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderResDefVisual::Bmp { id, filename } = header {
                files.insert(*id, filename.clone());
            }
        }
        files
    }

    /// Video seek position definitions (`#SEEKxx`), last value per id.
    #[must_use]
    pub fn seek_defs(&self) -> BTreeMap<SeekIndex, f64> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderResDefVisual::Seek { id, value } = header {
                defs.insert(*id, *value);
            }
        }
        defs
    }

    /// Extended BMP definitions with ARGB tinting (`#EXBMPxx`), last value
    /// per id.
    #[must_use]
    pub fn ex_bmp_defs(&self) -> BTreeMap<BmpIndex, ExBmpParams> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderResDefVisual::ExBmp { id, params } = header {
                defs.insert(*id, params.clone());
            }
        }
        defs
    }

    /// BGA crop-and-place definitions (`#BGAxx`), last value per id.
    #[must_use]
    pub fn crop_defs(&self) -> BTreeMap<BmpIndex, BgaParams> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderResDefVisual::Bga { id, params } = header {
                defs.insert(*id, params.clone());
            }
        }
        defs
    }

    /// BGA crop-and-place, width/height form (`#@BGAxx`), last value per id.
    #[must_use]
    pub fn alt_crop_defs(&self) -> BTreeMap<BmpIndex, AtBgaParams> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderResDefVisual::AtBga { id, params } = header {
                defs.insert(*id, params.clone());
            }
        }
        defs
    }

    /// Key-bound BGA animation definitions (`#SWBGAxx`), last value per id.
    #[must_use]
    pub fn sw_bga_defs(&self) -> BTreeMap<BmpIndex, SwBgaParams> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderResDefVisual::SwBga { id, params } = header {
                defs.insert(*id, params.clone());
            }
        }
        defs
    }

    /// Per-layer color and alpha overlay definitions (`#ARGBxx`), last value
    /// per id.
    #[must_use]
    pub fn argb_defs(&self) -> BTreeMap<BmpIndex, ArgbParams> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderResDefVisual::Argb { id, params } = header {
                defs.insert(*id, params.clone());
            }
        }
        defs
    }

    /// Video file used as BGA (`#VIDEOFILE`).
    #[must_use]
    pub fn video_file(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderResDefVisual::VideoFile(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Video file used as BGA without looping (`#MOVIE`).
    #[must_use]
    pub fn movie(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderResDefVisual::Movie(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// External character animation file (`#EXTCHR`).
    #[must_use]
    pub fn ext_chr(&self) -> Option<&str> {
        self.last_str(|h| match h {
            BmsHeaderResDefVisual::ExtChr(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Video frame-rate override (`#VIDEOf/s`).
    #[must_use]
    pub fn video_fps(&self) -> Option<f64> {
        self.last(|h| match h {
            BmsHeaderResDefVisual::VideoFps(v) => Some(*v),
            _ => None,
        })
    }

    /// Video color-count override (`#VIDEOCOLORS`).
    #[must_use]
    pub fn video_colors(&self) -> Option<f64> {
        self.last(|h| match h {
            BmsHeaderResDefVisual::VideoColors(c) => Some(*c),
            _ => None,
        })
    }

    /// Video start delay (`#VIDEODLY`).
    #[must_use]
    pub fn video_dly(&self) -> Option<f64> {
        self.last(|h| match h {
            BmsHeaderResDefVisual::VideoDly(d) => Some(*d),
            _ => None,
        })
    }

    /// BGA display mode on POOR or miss (`#POORBGA`).
    #[must_use]
    pub fn poor_bga_mode(&self) -> Option<PoorBgaMode> {
        self.last(|h| match h {
            BmsHeaderResDefVisual::PoorBga(m) => Some(*m),
            _ => None,
        })
    }
}

/// Normalize the index ids of one visual header in place.
///
/// Only `#BMPxx` (and its `#EXBMPxx` alias) are in the Base62 command list.
/// The `#SEEKxx`, `#BGAxx`/`#@BGAxx`, `#SWBGAxx`, and `#ARGBxx` namespaces
/// keep Base36 case-insensitivity even in Base62 files.
pub fn normalize(header: &mut BmsHeaderResDefVisual, global: BmsBase) {
    let bmp_base = crate::family_base(global, true);
    let ext_base = crate::family_base(global, false);
    match header {
        BmsHeaderResDefVisual::Bmp { id, .. } | BmsHeaderResDefVisual::ExBmp { id, .. } => {
            *id = BmpIndex::from(id.normalize(bmp_base));
        }
        BmsHeaderResDefVisual::Bga { id, .. }
        | BmsHeaderResDefVisual::AtBga { id, .. }
        | BmsHeaderResDefVisual::SwBga { id, .. }
        | BmsHeaderResDefVisual::Argb { id, .. } => {
            *id = BmpIndex::from(id.normalize(ext_base));
        }
        BmsHeaderResDefVisual::Seek { id, .. } => {
            *id = SeekIndex::from(id.normalize(ext_base));
        }
        _ => {}
    }
}
