//! Timing header storage and queries.
//!
//! Position-based timing events (BPM changes, stops, scroll, and so on) live
//! in [`Messages`](crate::messages::Messages), alongside channel events, so
//! they share the same position model.

use std::collections::BTreeMap;

use bmsrs_bms_values::{BmsBase, BmsHeaderTiming, BpmIndex, ScrollIndex, SpeedIndex, StopIndex};

/// Borrowed view over the stored timing headers.
#[derive(Debug, Clone, Copy)]
pub struct Timing<'a> {
    /// Header commands in source order.
    pub headers: &'a [BmsHeaderTiming],
}

impl Timing<'_> {
    /// Return the payload of the last header matching `f`.
    /// Return the payload of the last header matching `f`.
    fn last<T>(&self, f: impl Fn(&BmsHeaderTiming) -> Option<T>) -> Option<T> {
        self.headers.iter().rev().find_map(f)
    }

    /// Global initial BPM (`#BPM`).
    #[must_use]
    pub fn bpm(&self) -> Option<f64> {
        self.last(|h| match h {
            BmsHeaderTiming::Bpm(v) => Some(*v),
            _ => None,
        })
    }

    /// Reference BPM for automatic HI-SPEED (`#BASEBPM`).
    #[must_use]
    pub fn base_bpm(&self) -> Option<f64> {
        self.last(|h| match h {
            BmsHeaderTiming::BaseBpm(v) => Some(*v),
            _ => None,
        })
    }

    /// Extended BPM definitions (`#BPMxx`, `#EXBPMxx`), last value per id.
    #[must_use]
    pub fn bpm_defs(&self) -> BTreeMap<BpmIndex, f64> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderTiming::BpmDef { id, value } | BmsHeaderTiming::ExBpm { id, value } =
                header
            {
                defs.insert(*id, *value);
            }
        }
        defs
    }

    /// Stop sequence definitions (`#STOPxx`), last value per id.
    #[must_use]
    pub fn stop_defs(&self) -> BTreeMap<StopIndex, f64> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderTiming::StopDef { id, value } = header {
                defs.insert(*id, *value);
            }
        }
        defs
    }

    /// Scroll speed multiplier definitions (`#SCROLLxx`), last value per id.
    #[must_use]
    pub fn scroll_defs(&self) -> BTreeMap<ScrollIndex, f64> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderTiming::ScrollDef { id, value } = header {
                defs.insert(*id, *value);
            }
        }
        defs
    }

    /// Visual note spacing definitions (`#SPEEDxx`), last value per id.
    #[must_use]
    pub fn speed_defs(&self) -> BTreeMap<SpeedIndex, f64> {
        let mut defs = BTreeMap::new();
        for header in self.headers {
            if let BmsHeaderTiming::SpeedDef { id, value } = header {
                defs.insert(*id, *value);
            }
        }
        defs
    }
}

/// Normalize the index ids of one timing header in place.
pub fn normalize(header: &mut BmsHeaderTiming, global: BmsBase) {
    let base = crate::family_base(global, true);
    match header {
        BmsHeaderTiming::BpmDef { id, .. } | BmsHeaderTiming::ExBpm { id, .. } => {
            *id = BpmIndex::from(id.normalize(base));
        }
        BmsHeaderTiming::StopDef { id, .. } => {
            *id = StopIndex::from(id.normalize(base));
        }
        BmsHeaderTiming::ScrollDef { id, .. } => {
            *id = ScrollIndex::from(id.normalize(base));
        }
        BmsHeaderTiming::SpeedDef { id, .. } => {
            *id = SpeedIndex::from(id.normalize(base));
        }
        _ => {}
    }
}
