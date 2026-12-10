//! Integration tests for `Bmson::from_json`.

use bmsrs_bmson::model::{Bmson, BmsonError, UpgradeError};

const fn v2_json() -> &'static str {
    r#"{
        "version": "2.0.0",
        "song_info": { "title": "T", "artist": "A", "genre": "G" },
        "chart_info": { "level": 1, "bga": { "bga_header": [], "bga_events": [], "layer_events": [], "poor_events": [] } },
        "chart_data": { "init_bpm": 120.0 }
    }"#
}

const fn v1_json() -> &'static str {
    r#"{
        "version": "1.0.0",
        "info": {
            "title": "T", "artist": "A", "genre": "G", "level": 1,
            "init_bpm": 120.0
        },
        "bga": { "bga_header": [], "bga_events": [], "layer_events": [], "poor_events": [] }
    }"#
}

const fn v0_json() -> &'static str {
    r#"{
        "info": {
            "title": "T", "artist": "A", "genre": "G", "level": 1,
            "initBPM": 120.0
        },
        "soundChannel": [],
        "bga": { "bgaHeader": [], "bgaNotes": [], "layerNotes": [], "poorNotes": [] }
    }"#
}

#[test]
fn from_json_parses_v2_directly() {
    let bmson = Bmson::from_json(v2_json()).unwrap();
    assert_eq!(bmson.version, "2.0.0");
    assert_eq!(bmson.song_info.title, "T");
    assert_eq!(bmson.chart_data.init_bpm, 120.0);
}

#[test]
fn from_json_upgrades_v1_to_the_root_schema() {
    let bmson = Bmson::from_json(v1_json()).unwrap();
    assert_eq!(bmson.song_info.title, "T");
    assert_eq!(bmson.chart_data.init_bpm, 120.0);
}

#[test]
fn from_json_upgrades_v0_to_the_root_schema() {
    let bmson = Bmson::from_json(v0_json()).unwrap();
    assert_eq!(bmson.song_info.title, "T");
    assert_eq!(bmson.chart_data.init_bpm, 120.0);
}

#[test]
fn from_json_reports_invalid_json() {
    let error = Bmson::from_json(r#"{"version":"2.0.0","song_info":"#).unwrap_err();
    assert!(matches!(error, BmsonError::Json(_)), "{error:?}");
}

#[test]
fn from_json_reports_unknown_version() {
    let error = Bmson::from_json(r#"{"version":"3.0.0"}"#).unwrap_err();
    assert!(
        matches!(error, BmsonError::UnknownVersion(ref version) if version == "3.0.0"),
        "{error:?}"
    );
}

#[test]
fn from_json_reports_v1_zero_init_bpm_as_upgrade_error() {
    let json = r#"{"version":"1.0.0","info":{"title":"T","artist":"A","genre":"G","level":1,"init_bpm":0},"bga":{"bga_header":[],"bga_events":[],"layer_events":[],"poor_events":[]}}"#;
    let error = Bmson::from_json(json).unwrap_err();
    assert!(matches!(
        error,
        BmsonError::Upgrade(UpgradeError::InvalidInitBpm { bpm: 0.0 })
    ));
}
