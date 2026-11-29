#![expect(missing_docs, reason = "integration test")]

use bmsrs_chart::{AudioAsset, AudioIndex, Event, EventKind, sanitize_asset_path};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn audio_asset_bms_style() {
    let asset = AudioAsset {
        path: Arc::from(Path::new("kick.wav")),
        start: Duration::ZERO,
        duration: None,
    };
    assert_eq!(&*asset.path, Path::new("kick.wav"));
    assert_eq!(asset.start, Duration::ZERO);
    assert!(asset.duration.is_none());
}

#[test]
fn audio_asset_bmson_slice_style() {
    let asset = AudioAsset {
        path: Arc::from(Path::new("vox.wav")),
        start: Duration::from_millis(250),
        duration: Some(Duration::from_millis(750)),
    };
    assert_eq!(asset.start, Duration::from_millis(250));
    assert_eq!(asset.duration, Some(Duration::from_millis(750)));
}

#[test]
fn bgm_event_fields() {
    let ev: Event<()> = Event::bgm(960, AudioIndex::new(3));
    assert_eq!(ev.tick(), 960);
    assert!(
        matches!(ev.kind, EventKind::Bgm { audio_index } if audio_index.get() == 3),
        "expected Bgm with audio_index 3"
    );
}

#[test]
fn sanitize_asset_path_normalizes_backslashes_and_dot_segments() {
    let path = sanitize_asset_path(Path::new("sub\\dir\\.\\kick.wav")).expect("safe path");
    assert_eq!(path, Path::new("sub/dir/kick.wav"));
}

#[test]
fn sanitize_asset_path_rejects_unsafe_forms() {
    assert!(sanitize_asset_path(Path::new("")).is_err());
    assert!(sanitize_asset_path(Path::new("/absolute.wav")).is_err());
    assert!(sanitize_asset_path(Path::new("C:\\music\\kick.wav")).is_err());
    assert!(sanitize_asset_path(Path::new("../outside.wav")).is_err());
    assert!(sanitize_asset_path(Path::new("sub/../../outside.wav")).is_err());
    assert!(sanitize_asset_path(Path::new("bad\0name.wav")).is_err());
}
