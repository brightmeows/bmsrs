//! Gameplay header storage and queries.
//!
//! The stored representation is the tokenizer's [`BmsHeaderGameplay`] list in
//! source order; this module provides the borrowed view and its queries.
//! Scalars are last-wins, indexed definitions collect every occurrence with
//! the last value per id.

use std::collections::BTreeMap;

use bmsrs_bms_values::{
    BmsBase, BmsHeaderGameplay, ChangeOptionIndex, ExRankIndex, LnMode, LnNotation, LnObjIndex,
    OptionWords, PlayerMode, Rank,
};

/// Borrowed view over the stored gameplay headers.
#[derive(Debug, Clone, Copy)]
pub struct Gameplay<'a> {
    /// Header commands in source order.
    pub headers: &'a [BmsHeaderGameplay],
}

impl Gameplay<'_> {
    /// Return the payload of the last header matching `f`.
    /// Return the payload of the last header matching `f`.
    fn last<T>(&self, f: impl Fn(&BmsHeaderGameplay) -> Option<T>) -> Option<T> {
        self.headers.iter().rev().find_map(f)
    }

    /// Game mode (`#PLAYER`).
    #[must_use]
    pub fn player(&self) -> Option<PlayerMode> {
        self.last(|h| match h {
            BmsHeaderGameplay::Player(m) => Some(*m),
            _ => None,
        })
    }

    /// Judgment difficulty (`#RANK`).
    #[must_use]
    pub fn rank(&self) -> Option<Rank> {
        self.last(|h| match h {
            BmsHeaderGameplay::Rank(r) => Some(*r),
            _ => None,
        })
    }

    /// Fine-grained judgment difficulty as a percentage (`#DEFEXRANK`).
    #[must_use]
    pub fn def_ex_rank(&self) -> Option<f64> {
        self.last(|h| match h {
            BmsHeaderGameplay::DefExRank(v) => Some(*v),
            _ => None,
        })
    }

    /// Maximum life gauge increase (`#TOTAL`).
    #[must_use]
    pub fn total(&self) -> Option<f64> {
        self.last(|h| match h {
            BmsHeaderGameplay::Total(v) => Some(*v),
            _ => None,
        })
    }

    /// Master volume percentage (`#VOLWAV`).
    #[must_use]
    pub fn vol_wav(&self) -> Option<f64> {
        self.last(|h| match h {
            BmsHeaderGameplay::VolWav(v) => Some(*v),
            _ => None,
        })
    }

    /// Long-note notation (`#LNTYPE`).
    #[must_use]
    pub fn ln_type(&self) -> Option<LnNotation> {
        self.last(|h| match h {
            BmsHeaderGameplay::LnType(t) => Some(*t),
            _ => None,
        })
    }

    /// WAV index used as a long-note terminator marker (`#LNOBJ`).
    #[must_use]
    pub fn ln_obj(&self) -> Option<LnObjIndex> {
        self.last(|h| match h {
            BmsHeaderGameplay::LnObj(id) => Some(*id),
            _ => None,
        })
    }

    /// WAV index used as a charge-note terminator marker (`#CNOBJ`).
    #[must_use]
    pub fn cn_obj(&self) -> Option<LnObjIndex> {
        self.last(|h| match h {
            BmsHeaderGameplay::CnObj(id) => Some(*id),
            _ => None,
        })
    }

    /// WAV index used as a hell-charge-note terminator marker (`#HCNOBJ`).
    #[must_use]
    pub fn hcn_obj(&self) -> Option<LnObjIndex> {
        self.last(|h| match h {
            BmsHeaderGameplay::HcnObj(id) => Some(*id),
            _ => None,
        })
    }

    /// WAV index used as a hell-long-note terminator marker (`#HLNOBJ`).
    #[must_use]
    pub fn hln_obj(&self) -> Option<LnObjIndex> {
        self.last(|h| match h {
            BmsHeaderGameplay::HlnObj(id) => Some(*id),
            _ => None,
        })
    }

    /// Forced LN / CN / HCN mode (`#LNMODE`).
    #[must_use]
    pub fn ln_mode(&self) -> Option<LnMode> {
        self.last(|h| match h {
            BmsHeaderGameplay::LnMode(m) => Some(*m),
            _ => None,
        })
    }

    /// Radix base for indexed commands (`#BASE`).
    #[must_use]
    pub fn base(&self) -> Option<BmsBase> {
        self.last(|h| match h {
            BmsHeaderGameplay::Base(m) => Some(*m),
            _ => None,
        })
    }

    /// Per-position judgment width overrides (`#EXRANKxx`), last value per id.
    #[must_use]
    pub fn ex_rank_defs(&self) -> BTreeMap<ExRankIndex, f64> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderGameplay::ExRank { id, value } = header {
                defs.insert(*id, *value);
            }
        }
        defs
    }

    /// Dynamic option change definitions (`#CHANGEOPTIONxx`), last value per
    /// id.
    #[must_use]
    pub fn change_option_defs(&self) -> BTreeMap<ChangeOptionIndex, String> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderGameplay::ChangeOption { id, value } = header {
                defs.insert(*id, value.clone());
            }
        }
        defs
    }

    /// Octave / fold-point flag (`#OCT` / `#FP` / `#OCT/FP`).
    #[must_use]
    pub fn oct_fp(&self) -> bool {
        self.headers
            .iter()
            .any(|h| matches!(h, BmsHeaderGameplay::OctFp))
    }

    /// Engine-specific option lines (`#OPTION`), in source order.
    ///
    /// `KaleidBeat` adds the four chart-local words documented on
    /// [`BmsOptionWord`](bmsrs_bms_values::BmsOptionWord); the `#OPTION` header
    /// itself is a nanasi extension.
    #[must_use]
    pub fn option(&self) -> Vec<OptionWords> {
        self.headers
            .iter()
            .filter_map(|h| match h {
                BmsHeaderGameplay::Option(words) => Some(words.clone()),
                _ => None,
            })
            .collect()
    }
}

/// Normalize the index ids of one gameplay header in place.
///
/// `#EXRANKxx` and `#CHANGEOPTIONxx` are not in the Base62 command list and
/// keep Base36 case-insensitivity even in Base62 files; the OBJ family
/// follows the global base.
pub fn normalize(header: &mut BmsHeaderGameplay, global: BmsBase) {
    let ext_base = crate::family_base(global, false);
    match header {
        BmsHeaderGameplay::ExRank { id, .. } => {
            *id = ExRankIndex::from(id.normalize(ext_base));
        }
        BmsHeaderGameplay::ChangeOption { id, .. } => {
            *id = ChangeOptionIndex::from(id.normalize(ext_base));
        }
        BmsHeaderGameplay::LnObj(id)
        | BmsHeaderGameplay::CnObj(id)
        | BmsHeaderGameplay::HcnObj(id)
        | BmsHeaderGameplay::HlnObj(id) => {
            // Base36 uppercases (note events carry uppercase ids), Base62
            // keeps the original case. Without this, a lowercase `#LNOBJ zz`
            // never matched the normalized note events in Base36 files.
            *id = LnObjIndex::from(id.normalize(global));
        }
        _ => {}
    }
}
