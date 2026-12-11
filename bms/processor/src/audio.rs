//! WAV asset table construction.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use bmsrs_bms_model::Audio;
use bmsrs_bms_values::WavIndex;
use bmsrs_chart::{AudioAsset, AudioIndex, ChartError, sanitize_asset_path};

use super::{BmsConverter, ProcessError};

/// WAV lookup, audio asset table, and BMD synthesis sidecar.
type AudioAssets = (
    BTreeMap<WavIndex, AudioIndex>,
    Vec<AudioAsset>,
    BTreeMap<AudioIndex, bmsrs_bms_model::SynthParams>,
);

impl BmsConverter<'_> {
    /// Build WAV audio assets and return the lookup table and asset vector.
    ///
    /// # Errors
    ///
    /// Returns [`ProcessError::ChartData`] when a resolved path is not a safe
    /// relative path.
    pub fn build_audio_assets(bms_audio: &Audio) -> Result<AudioAssets, ProcessError> {
        let mut wav_map = BTreeMap::new();
        let mut audio_assets = Vec::new();
        let mut synth_assets = BTreeMap::new();
        let path_prefix = bms_audio.path_wav();
        for (&wav_id, source) in &bms_audio.wav_sources() {
            #[expect(clippy::cast_possible_truncation, reason = "WAV count fits in u32")]
            let idx = AudioIndex::new(audio_assets.len() as u32);
            match source {
                bmsrs_bms_model::WavSource::File(path) => {
                    let resolved_path = path_prefix.map_or_else(
                        || PathBuf::from(path),
                        |prefix| Path::new(prefix).join(path),
                    );
                    let safe_path = sanitize_asset_path(&resolved_path)
                        .map_err(|error| ProcessError::ChartData(ChartError::from(error)))?;
                    audio_assets.push(AudioAsset {
                        path: Arc::from(safe_path),
                        start: Duration::ZERO,
                        duration: None,
                    });
                }
                bmsrs_bms_model::WavSource::Synth(params) => {
                    audio_assets.push(AudioAsset {
                        path: Arc::from(PathBuf::from(format!("bmd:{wav_id}"))),
                        start: Duration::ZERO,
                        duration: None,
                    });
                    synth_assets.insert(idx, params.clone());
                }
            }
            wav_map.insert(wav_id, idx);
        }
        Ok((wav_map, audio_assets, synth_assets))
    }
}
