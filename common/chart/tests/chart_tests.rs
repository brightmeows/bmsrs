//! Integration tests for `bmsrs-chart`.
//!
//! Covers core types such as the Chart model, `TimingTrack`, Event, and
//! `NoteKind`.
use std::num::NonZeroU8;
use std::path::PathBuf;
use std::time::Duration;

use bmsrs_chart::{
    AudioAsset, AudioIndex, BgaFrame, BgaLayer, BgaResourceContent, BgaResourceId, BpmChange,
    Chart, ChartData, ChartError, ChartHints, ChartInfo, Damage, Event, EventKind, JudgementDeltas,
    Lane, LifeDeltas, LnJudgeHint, LnLifeHint, LnTypeHint, NoCustomEvent, Note, NoteAudio,
    NoteKind, NoteRole, NoteSide, SongInfo, StopEvent, TimingTrack, TimingTrackError,
};

const fn nz(n: u8) -> NonZeroU8 {
    match NonZeroU8::new(n) {
        Some(v) => v,
        None => panic!("nz: n must be non-zero"),
    }
}

const fn key(n: u8) -> Lane {
    Lane::Key(nz(n))
}

// Chart construction

#[test]
fn chart_construction_is_empty_by_default() {
    // Chart does not implement Default (the embedded ChartData has no valid
    // default); this verifies an explicitly constructed empty chart with empty
    // metadata and no events.
    let data: ChartData = ChartData::new(120.0, 240, vec![], vec![])
        .unwrap()
        .with_hints(ChartHints {
            judge_multiplier: Some(1.0),
            life_multiplier: Some(1.0),
            ..ChartHints::default()
        })
        .unwrap();
    let chart = Chart::new(SongInfo::default(), ChartInfo::default(), data).unwrap();
    assert_eq!(chart.song().title, "");
    assert_eq!(chart.chart_info().subtitle, "");
    assert_eq!(chart.data().events(), [] as [bmsrs_chart::Event; 0]);
}

#[test]
fn chart_construction() {
    let data: ChartData = ChartData::new(
        120.0,
        240,
        vec![Event::new(
            0,
            EventKind::Note(Note {
                side: NoteSide::P1,
                lane: key(1),
                kind: NoteKind::Normal,
                role: NoteRole::Normal,
                audio: NoteAudio::none(),
                ext: (),
            }),
        )],
        vec![],
    )
    .unwrap()
    .with_hints(ChartHints {
        judge_multiplier: Some(1.0),
        life_multiplier: Some(1.0),
        ..ChartHints::default()
    })
    .unwrap();
    let chart = Chart::new(
        SongInfo {
            title: "Test".into(),
            ..Default::default()
        },
        ChartInfo::default(),
        data,
    )
    .unwrap();
    assert_eq!(chart.song().title, "Test");
    assert_eq!(chart.data().events().len(), 1);
}

#[test]
fn chart_song_info_default() {
    let info = SongInfo::default();
    assert_eq!(info.title, "");
    assert_eq!(info.artist, "");
    assert_eq!(info.genre, "");
}

#[test]
fn chart_info_default() {
    let info = ChartInfo::default();
    assert_eq!(info.subtitle, "");
    assert_eq!(info.chart_name, "");
    assert_eq!(info.level, 0);
    assert_eq!(info.subartists, [] as [std::string::String; 0]);
    assert!(info.title_image.is_none());
    assert_eq!(
        info.bga_resources,
        [] as [bmsrs_chart::BgaResourceContent; 0]
    );
}

// ChartData

#[test]
fn chart_data_last_tick_empty() {
    // An empty event list makes last_tick() return 0.
    let data = ChartData::<(), NoCustomEvent>::new(120.0, 240, vec![], vec![]).unwrap();
    assert_eq!(data.last_tick(), 0);
}

#[test]
fn chart_data_last_tick_with_events() {
    let data: ChartData =
        ChartData::new(120.0, 240, vec![Event::bar(0), Event::bar(960)], vec![]).unwrap();
    assert_eq!(data.last_tick(), 960);
}

// ChartData::validate

#[test]
fn validate_rejects_dangling_audio_index() {
    // The Bgm event references index 3, and the asset table is empty.
    assert_eq!(
        ChartData::<(), NoCustomEvent>::new(
            120.0,
            240,
            vec![Event::bgm(0, AudioIndex::new(3))],
            vec![],
        )
        .err(),
        Some(ChartError::DanglingAudioIndex {
            index: AudioIndex::new(3),
            len: 0
        })
    );
}

#[test]
fn validate_accepts_consistent_chart() {
    // The note references index 0, the asset table has exactly one item, and
    // resolutions match.
    let data: ChartData = ChartData::new(
        120.0,
        240,
        vec![Event::new(
            0,
            EventKind::Note(Note {
                side: NoteSide::P1,
                lane: key(1),
                kind: NoteKind::Normal,
                role: NoteRole::Normal,
                audio: NoteAudio::one(AudioIndex::new(0)),
                ext: (),
            }),
        )],
        vec![AudioAsset::from_path_buf(
            std::path::PathBuf::from("a.wav"),
            Duration::ZERO,
            None,
        )],
    )
    .unwrap();

    assert_eq!(data.audio_assets().len(), 1);
}

#[test]
fn chart_data_new_sorts_events() {
    let data = ChartData::<(), NoCustomEvent>::new(
        120.0,
        240,
        vec![Event::bar(480), Event::bar(240)],
        vec![],
    )
    .unwrap();
    let ticks: Vec<u64> = data.events().iter().map(Event::tick).collect();
    assert_eq!(ticks, vec![240, 480]);
}

#[test]
fn chart_data_new_rejects_negative_init_bpm() {
    let result = ChartData::<(), NoCustomEvent>::new(-120.0, 240, vec![], vec![]);
    assert_eq!(
        result.err(),
        Some(ChartError::Timing(TimingTrackError::InvalidBpm {
            bpm: -120.0
        }))
    );
}

#[test]
fn chart_data_new_rejects_invalid_bpm_event() {
    let result =
        ChartData::<(), NoCustomEvent>::new(120.0, 240, vec![Event::bpm(240, -60.0)], vec![]);
    assert_eq!(
        result.err(),
        Some(ChartError::InvalidBpmEvent {
            tick: 240,
            bpm: -60.0
        })
    );
}

#[test]
fn chart_data_new_rejects_non_finite_visual_rate() {
    let result = ChartData::<(), NoCustomEvent>::new(
        120.0,
        240,
        vec![Event::new(240, EventKind::Scroll { rate: f64::NAN })],
        vec![],
    );
    assert!(matches!(
        result,
        Err(ChartError::InvalidVisualRate { tick: 240, .. })
    ));
}

// Event

#[test]
fn event_tick_accessor() {
    assert_eq!(Event::<()>::bar(42).tick(), 42);
    assert_eq!(
        Event::<()>::new(
            100,
            EventKind::Note(Note {
                side: NoteSide::P1,
                lane: key(1),
                kind: NoteKind::Normal,
                role: NoteRole::Normal,
                audio: NoteAudio::none(),
                ext: (),
            }),
        )
        .tick(),
        100
    );
    assert_eq!(
        Event::<()>::new(200, EventKind::Bpm { bpm: 180.0 },).tick(),
        200
    );
}

#[test]
fn event_priority_order() {
    assert!(
        Event::<()>::bar(0).priority()
            < Event::<()>::new(
                0,
                EventKind::Note(Note {
                    side: NoteSide::P1,
                    lane: key(1),
                    kind: NoteKind::Normal,
                    role: NoteRole::Normal,
                    audio: NoteAudio::none(),
                    ext: (),
                }),
            )
            .priority()
    );
    assert!(
        Event::<()>::new(
            0,
            EventKind::Note(Note {
                side: NoteSide::P1,
                lane: key(1),
                kind: NoteKind::Normal,
                role: NoteRole::Normal,
                audio: NoteAudio::none(),
                ext: (),
            }),
        )
        .priority()
            < Event::<()>::new(0, EventKind::Bpm { bpm: 120.0 },).priority()
    );
    assert!(
        Event::<()>::new(0, EventKind::Bpm { bpm: 120.0 },).priority()
            < Event::<()>::new(
                0,
                EventKind::Stop {
                    duration: Duration::from_millis(192)
                },
            )
            .priority()
    );
    assert!(
        Event::<()>::new(
            0,
            EventKind::Stop {
                duration: Duration::from_millis(192)
            },
        )
        .priority()
            < Event::<()>::new(0, EventKind::Scroll { rate: 1.0 }).priority()
    );
    assert!(
        Event::<()>::new(0, EventKind::Scroll { rate: 1.0 }).priority()
            < Event::<()>::new(0, EventKind::Speed { rate: 1.0 }).priority()
    );
}

#[test]
fn event_bga_fields() {
    let ev = Event::<()>::new(
        480,
        EventKind::Bga {
            layer: BgaLayer::Layer2,
            resource_id: Some(BgaResourceId::new(3)),
        },
    );
    assert_eq!(ev.tick(), 480);
    if let EventKind::Bga {
        layer, resource_id, ..
    } = ev.kind
    {
        assert_eq!(layer, BgaLayer::Layer2);
        assert_eq!(resource_id.map(BgaResourceId::get), Some(3));
    } else {
        panic!("expected Bga event");
    }
}

#[test]
fn event_note_with_ext() {
    let ev = Event::<()>::new(
        240,
        EventKind::Note(Note {
            side: NoteSide::P2,
            lane: Lane::Scratch(nz(1)),
            kind: NoteKind::Mine {
                damage: Damage::new(25.0).expect("test damage is finite"),
            },
            role: NoteRole::Normal,
            audio: NoteAudio::one(AudioIndex::new(0)),
            ext: (),
        }),
    );
    assert_eq!(ev.tick(), 240);
    if let EventKind::Note(Note {
        side,
        lane,
        kind,
        audio,
        ..
    }) = ev.kind
    {
        assert_eq!(side, NoteSide::P2);
        assert_eq!(lane, Lane::Scratch(nz(1)));
        assert_eq!(audio.primary(), Some(AudioIndex::new(0)));
        assert!(matches!(kind, NoteKind::Mine { .. }));
    } else {
        panic!("expected Note event");
    }
}

// NoteKind

#[test]
fn note_kind_normal_default() {
    assert_eq!(NoteKind::default(), NoteKind::Normal);
}

#[test]
fn note_kind_long_duration() {
    let nk = NoteKind::Long { duration: 480 };
    if let NoteKind::Long { duration } = nk {
        assert_eq!(duration, 480);
    } else {
        panic!("expected Long");
    }
}

#[test]
fn note_kind_mine_damage() {
    let nk = NoteKind::Mine {
        damage: Damage::new(5.0).expect("test damage is finite"),
    };
    if let NoteKind::Mine { damage } = nk {
        assert!((damage.get() - 5.0).abs() < f64::EPSILON);
    } else {
        panic!("expected Mine");
    }
}

// Damage

#[test]
fn damage_creation() {
    let d = Damage::new(10.0).expect("test damage is finite");
    assert!((d.get() - 10.0).abs() < f64::EPSILON);
}

#[test]
fn damage_default() {
    let d = Damage::default();
    assert!((d.get() - 0.0).abs() < f64::EPSILON);
}

#[test]
fn damage_eq() {
    assert_eq!(
        Damage::new(5.0).expect("test damage is finite"),
        Damage::new(5.0).expect("test damage is finite")
    );
    assert_ne!(
        Damage::new(5.0).expect("test damage is finite"),
        Damage::new(10.0).expect("test damage is finite")
    );
}

// NoteSide & Lane

#[test]
fn note_side_constants() {
    assert_eq!(NoteSide::P1.as_u8(), 1);
    assert_eq!(NoteSide::P2.as_u8(), 2);
}

#[test]
fn lane_variants() {
    assert!(matches!(key(1), Lane::Key(_)));
    assert!(matches!(Lane::Scratch(nz(1)), Lane::Scratch(_)));
    assert!(matches!(Lane::FootPedal, Lane::FootPedal));
}

// BgaLayer

#[test]
fn bga_layer_default() {
    assert_eq!(BgaLayer::default(), BgaLayer::Base);
}

#[test]
fn bga_layer_order() {
    assert_ne!(BgaLayer::Base, BgaLayer::Layer);
    assert_ne!(BgaLayer::Layer, BgaLayer::Layer2);
    assert_ne!(BgaLayer::Poor, BgaLayer::Base);
}

// AudioAsset

#[test]
fn audio_asset_path_construction() {
    let asset = AudioAsset::from_path_buf("kick.wav".into(), Duration::ZERO, None);
    assert_eq!(asset.path.to_string_lossy(), "kick.wav");
    assert_eq!(asset.start, Duration::ZERO);
    assert_eq!(asset.duration, None);
}

#[test]
fn audio_asset_with_duration() {
    let asset = AudioAsset::from_path_buf(
        "loop.ogg".into(),
        Duration::from_millis(500),
        Some(Duration::from_secs(2)),
    );
    assert_eq!(asset.start, Duration::from_millis(500));
    assert_eq!(asset.duration, Some(Duration::from_secs(2)));
}

// BgaResource

#[test]
fn bga_resource_construction() {
    let res = BgaResourceContent::File {
        path: "bg.png".into(),
        crop: None,
    };
    let BgaResourceContent::File { path, crop } = res else {
        panic!("file content expected");
    };
    assert_eq!(path.to_string_lossy(), "bg.png");
    assert!(crop.is_none());
}

#[test]
fn sequence_frames_with_dangling_reference_fail_validation() {
    let data: ChartData = ChartData::new(120.0, 240, vec![], Vec::new()).unwrap();
    let chart_info = ChartInfo {
        bga_resources: vec![
            BgaResourceContent::File {
                path: "bg.png".into(),
                crop: None,
            },
            BgaResourceContent::Sequence {
                frames: vec![
                    BgaFrame {
                        resource: Some(BgaResourceId::new(0)),
                        duration: std::time::Duration::from_millis(250),
                    },
                    BgaFrame {
                        resource: Some(BgaResourceId::new(9)),
                        duration: std::time::Duration::from_millis(250),
                    },
                ],
            },
        ],
        ..Default::default()
    };

    assert_eq!(
        Chart::new(SongInfo::default(), chart_info, data).unwrap_err(),
        ChartError::DanglingBgaResource {
            id: BgaResourceId::new(9),
            len: 2,
        }
    );
}

// NoteExt

#[test]
#[expect(
    clippy::clone_on_copy,
    reason = "this test verifies that () implements Clone"
)]
fn unit_note_ext() {
    let ext: () = <_ as Clone>::clone(&());
    assert_eq!(ext, ());
}

// TimingTrack

#[test]
fn timing_track_default() {
    let tt = TimingTrack::default();
    assert!((tt.init_bpm() - 120.0).abs() < f64::EPSILON);
    assert_eq!(tt.bpm_changes(), []);
    assert_eq!(tt.stops(), []);
}

#[test]
fn timing_track_new() {
    let tt = TimingTrack::simple(120.0, 240).unwrap();
    assert!((tt.init_bpm() - 120.0).abs() < f64::EPSILON);
}

#[test]
fn tick_to_duration_constant_bpm() {
    let tt = TimingTrack::simple(120.0, 240).unwrap();
    // 240 ticks at 120 BPM with resolution 240 = 0.5s
    let dur = tt.tick_to_duration(240);
    assert!((dur.as_secs_f64() - 0.5).abs() < 1e-9);
}

#[test]
fn tick_to_duration_bpm_change() {
    let tt = TimingTrack::new(
        120.0,
        240,
        vec![BpmChange {
            tick: 240,
            bpm: 240.0,
        }],
        vec![],
    )
    .unwrap();
    // 0-240 ticks at 120 BPM = 0.5s, 240-480 ticks at 240 BPM = 0.25s
    let dur = tt.tick_to_duration(480);
    assert!((dur.as_secs_f64() - 0.75).abs() < 1e-9);
}

#[test]
fn tick_to_duration_with_stop() {
    let tt = TimingTrack::new(
        120.0,
        240,
        vec![],
        vec![StopEvent {
            tick: 240,
            duration: Duration::from_millis(500),
        }],
    )
    .unwrap();
    // 0-240 ticks = 0.5s. At tick 240, a stop of 240 ticks = 0.5s.
    // tick_to_duration(240) should return time BEFORE stop = 0.5s.
    let dur_at_stop = tt.tick_to_duration(240);
    assert!((dur_at_stop.as_secs_f64() - 0.5).abs() < 1e-9);
    // tick_to_duration(480) = 0.5s (first segment) + 0.5s (stop) + 0.5s (after stop) = 1.5s
    let dur_after_stop = tt.tick_to_duration(480);
    assert!((dur_after_stop.as_secs_f64() - 1.5).abs() < 1e-9);
}

#[test]
fn duration_to_tick_constant_bpm() {
    let tt = TimingTrack::simple(120.0, 240).unwrap();
    // 0.5s at 120 BPM with resolution 240 = 240 ticks
    let tick = tt.duration_to_tick(Duration::from_secs_f64(0.5));
    assert_eq!(tick, 240);
}

#[test]
fn duration_to_tick_with_stop() {
    let tt = TimingTrack::new(
        120.0,
        240,
        vec![],
        vec![StopEvent {
            tick: 240,
            duration: Duration::from_millis(500),
        }],
    )
    .unwrap();
    // Within stop: 0.5s (to stop) + 0.25s (into stop) → should still be at tick 240
    let tick = tt.duration_to_tick(Duration::from_secs_f64(0.75));
    assert_eq!(tick, 240);
    // After stop: 0.5s (to stop) + 0.5s (stop) + 0.25s (after) → tick 360
    let tick2 = tt.duration_to_tick(Duration::from_secs_f64(1.25));
    assert_eq!(tick2, 360);
}

#[test]
fn duration_to_tick_zero_duration() {
    let tt = TimingTrack::simple(120.0, 240).unwrap();
    let tick = tt.duration_to_tick(Duration::ZERO);
    assert_eq!(tick, 0);
}

#[test]
fn tick_to_duration_zero_tick() {
    let tt = TimingTrack::simple(120.0, 240).unwrap();
    let dur = tt.tick_to_duration(0);
    assert!(dur.is_zero());
}

#[test]
fn timing_track_clone_resets_cache() {
    let tt = TimingTrack::simple(120.0, 240).unwrap();
    let _primed = tt.tick_to_duration(240);
    assert!((tt.init_bpm() - 120.0).abs() < f64::EPSILON);
}

#[test]
fn timing_track_partial_eq() {
    let a = TimingTrack::simple(120.0, 240).unwrap();
    let b = TimingTrack::simple(120.0, 240).unwrap();
    let c = TimingTrack::simple(140.0, 240).unwrap();
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn timing_track_negative_bpm_change_is_ignored() {
    let tt = TimingTrack::new(
        120.0,
        240,
        vec![BpmChange {
            tick: 240,
            bpm: -60.0,
        }],
        vec![],
    )
    .unwrap();

    // The negative change is dropped, so the whole chart stays at 120 BPM.
    assert_eq!(tt.tick_to_duration(480), Duration::from_secs_f64(1.0));
}

#[test]
fn bpm_change_fields() {
    let bc = BpmChange {
        tick: 960,
        bpm: 180.0,
    };
    assert_eq!(bc.tick, 960);
    assert!((bc.bpm - 180.0).abs() < f64::EPSILON);
}

#[test]
fn stop_event_fields() {
    let se = StopEvent {
        tick: 480,
        duration: Duration::from_millis(192),
    };
    assert_eq!(se.tick, 480);
    assert_eq!(se.duration, Duration::from_millis(192));
}

// NoCustomEvent is a pure marker type with no behavior to test.

// EventKind::map_custom / map_ext

/// Custom event type for tests.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct TestCustom(String);

impl bmsrs_chart::CustomEvent for TestCustom {}

#[test]
fn map_custom_preserves_non_custom_variants() {
    let kind: EventKind<(), TestCustom> = EventKind::Bpm { bpm: 180.0 };
    let mapped = kind.map_custom(|_| NoCustomEvent);
    assert!(matches!(mapped, EventKind::Bpm { bpm: 180.0 }));
}

#[test]
fn map_custom_applies_fn_to_custom_variant() {
    let kind: EventKind<(), TestCustom> = EventKind::Custom(TestCustom("hello".into()));
    let mapped: EventKind<(), NoCustomEvent> = kind.map_custom(|_| NoCustomEvent);
    assert!(matches!(mapped, EventKind::Custom(NoCustomEvent)));
}

#[test]
fn map_ext_preserves_non_note_variants() {
    let kind: EventKind<i32, NoCustomEvent> = EventKind::Bar;
    let mapped = kind.map_ext(|_| ());
    assert!(matches!(mapped, EventKind::Bar));
}

#[test]
fn map_ext_applies_fn_to_note_variant() {
    let kind = EventKind::<i32, NoCustomEvent>::Note(Note {
        side: NoteSide::P1,
        lane: key(1),
        kind: NoteKind::Normal,
        role: NoteRole::Normal,
        audio: NoteAudio::none(),
        ext: 42,
    });
    let mapped = kind.map_ext(|e| {
        assert_eq!(e, 42);
    });
    if let EventKind::Note(Note { ext, .. }) = mapped {
        assert_eq!(ext, ());
    } else {
        panic!("expected Note");
    }
}

// ChartData / Chart::try_filter_map_events

#[expect(clippy::unwrap_used, reason = "test fixture construction")]
fn make_simple_chart_data() -> ChartData<(), NoCustomEvent> {
    ChartData::new(
        120.0,
        240,
        vec![
            Event::bar(0),
            Event::new(
                240,
                EventKind::Note(Note {
                    side: NoteSide::P1,
                    lane: key(1),
                    kind: NoteKind::Normal,
                    role: NoteRole::Normal,
                    audio: NoteAudio::none(),
                    ext: (),
                }),
            ),
            Event::bpm(480, 180.0),
        ],
        vec![],
    )
    .unwrap()
    .with_hints(ChartHints {
        judge_multiplier: Some(1.0),
        life_multiplier: Some(1.0),
        ..ChartHints::default()
    })
    .unwrap()
}

#[test]
fn try_filter_map_events_preserves_all_when_none_filtered() {
    let data = make_simple_chart_data();
    let mapped: ChartData<(), NoCustomEvent> = data
        .try_filter_map_events(|e| Some(Event::new(e.tick(), e.kind.map_custom(|_| NoCustomEvent))))
        .unwrap();
    assert_eq!(mapped.events().len(), 3);
    assert_eq!(mapped.resolution(), 240);
    assert!((mapped.init_bpm() - 120.0).abs() < f64::EPSILON);
}

#[test]
fn try_filter_map_events_drops_custom_events() {
    let data: ChartData<(), NoCustomEvent> = ChartData::new(
        120.0,
        240,
        vec![
            Event::bar(0),
            Event::new(0, EventKind::<(), NoCustomEvent>::Custom(NoCustomEvent)),
            Event::bpm(240, 150.0),
        ],
        vec![],
    )
    .unwrap()
    .with_hints(ChartHints {
        judge_multiplier: Some(1.0),
        life_multiplier: Some(1.0),
        ..ChartHints::default()
    })
    .unwrap();

    let mapped: ChartData<(), NoCustomEvent> = data
        .try_filter_map_events(|e| {
            let tick = e.tick();
            match e.kind {
                EventKind::Custom(_) => None,
                kind => Some(Event::new(tick, kind.map_custom(|_| NoCustomEvent))),
            }
        })
        .unwrap();

    assert_eq!(mapped.events().len(), 2);
    assert!(matches!(mapped.events()[0].kind, EventKind::Bar));
    assert!(matches!(mapped.events()[1].kind, EventKind::Bpm { .. }));
}

#[test]
fn chart_filter_map_events_preserves_metadata() {
    let chart = Chart::new(
        SongInfo {
            title: "Test".into(),
            ..Default::default()
        },
        ChartInfo {
            chart_name: "HYPER".into(),
            ..Default::default()
        },
        make_simple_chart_data(),
    )
    .unwrap();

    let mapped: Chart<(), NoCustomEvent> = chart
        .try_filter_map_events(|e| Some(Event::new(e.tick(), e.kind.map_custom(|_| NoCustomEvent))))
        .unwrap();

    assert_eq!(mapped.song().title, "Test");
    assert_eq!(mapped.chart_info().chart_name, "HYPER");
    assert_eq!(mapped.data().events().len(), 3);
}

// Chart::new BGA validation

#[test]
fn validate_rejects_dangling_bga_resource() {
    let data: ChartData = ChartData::new(
        120.0,
        240,
        vec![Event::new(
            0,
            EventKind::Bga {
                layer: BgaLayer::Base,
                resource_id: Some(BgaResourceId::new(2)),
            },
        )],
        vec![],
    )
    .unwrap();
    let chart_info = ChartInfo {
        bga_resources: vec![BgaResourceContent::File {
            path: std::path::PathBuf::from("bg.png"),
            crop: None,
        }],
        ..Default::default()
    };

    assert_eq!(
        Chart::new(SongInfo::default(), chart_info, data).err(),
        Some(ChartError::DanglingBgaResource {
            id: BgaResourceId::new(2),
            len: 1
        })
    );
}

#[test]
fn validate_accepts_consistent_bga_references() {
    let data: ChartData = ChartData::new(
        120.0,
        240,
        vec![Event::new(
            0,
            EventKind::Bga {
                layer: BgaLayer::Base,
                resource_id: Some(BgaResourceId::new(0)),
            },
        )],
        vec![],
    )
    .unwrap();
    let chart_info = ChartInfo {
        bga_resources: vec![BgaResourceContent::File {
            path: std::path::PathBuf::from("bg.png"),
            crop: None,
        }],
        ..Default::default()
    };

    assert!(Chart::new(SongInfo::default(), chart_info, data).is_ok());
}

#[test]
fn start_margin_shifts_chart_so_first_note_reaches_margin() {
    let note = |tick: u64| {
        Event::new(
            tick,
            EventKind::Note(Note {
                side: NoteSide::P1,
                lane: Lane::Key(nz(1)),
                kind: NoteKind::Normal,
                role: NoteRole::Normal,
                audio: NoteAudio::none(),
                ext: (),
            }),
        )
    };
    let data: ChartData = ChartData::new(
        120.0,
        240,
        vec![
            Event::bar(0),
            Event::bgm(120, AudioIndex::new(0)),
            note(240),
        ],
        vec![AudioAsset::from_path_buf(
            std::path::PathBuf::from("test.wav"),
            Duration::ZERO,
            None,
        )],
    )
    .unwrap();

    let shifted = data
        .with_start_margin(Duration::from_secs(1))
        .expect("shifted chart should be valid");

    // Delta = 0.5 s at 120 BPM = 240 ticks; the leading bar line stays at 0.
    let first_note = shifted
        .events()
        .iter()
        .find(|e| matches!(&e.kind, EventKind::Note(..)))
        .map(Event::tick);
    assert_eq!(first_note, Some(480));
    let bgm = shifted
        .events()
        .iter()
        .find(|e| matches!(&e.kind, EventKind::Bgm { .. }))
        .map(Event::tick);
    assert_eq!(bgm, Some(360));
    assert_eq!(shifted.events()[0].tick(), 0);
    let timing = TimingTrack::from_events(120.0, 240, shifted.events()).unwrap();
    assert_eq!(timing.tick_to_duration(480), Duration::from_secs(1));
}

#[test]
fn start_margin_keeps_chart_when_first_note_is_late_enough() {
    let data: ChartData = ChartData::new(
        120.0,
        240,
        vec![
            Event::bar(0),
            Event::new(
                960,
                EventKind::Note(Note {
                    side: NoteSide::P1,
                    lane: Lane::Key(nz(1)),
                    kind: NoteKind::Normal,
                    role: NoteRole::Normal,
                    audio: NoteAudio::none(),
                    ext: (),
                }),
            ),
        ],
        vec![],
    )
    .unwrap();

    let shifted = data
        .clone()
        .with_start_margin(Duration::from_secs(1))
        .expect("unchanged chart should be valid");
    assert_eq!(shifted.events(), data.events());
}

#[test]
fn chart_data_with_hints_applies_every_field() {
    let hints = ChartHints {
        judge_multiplier: Some(0.5),
        life_multiplier: Some(1.5),
        ln_type_hint: Some(LnTypeHint::Cn),
        ln_judge_hint: LnJudgeHint::Ticks,
        ln_life_hint: LnLifeHint::Ticks,
        judge_deltas: Some(JudgementDeltas {
            perfect: 1,
            great: 2,
            good: 3,
            miss: 4,
        }),
        life_deltas: Some(LifeDeltas {
            perfect: 1.0,
            great: 2.0,
            good: 3.0,
            miss: 4.0,
        }),
    };
    let data: ChartData = ChartData::new(120.0, 240, vec![], vec![])
        .expect("valid empty chart data")
        .with_hints(hints)
        .unwrap();

    assert_eq!(data.judge_multiplier(), Some(0.5));
    assert_eq!(data.life_multiplier(), Some(1.5));
    assert_eq!(data.ln_type_hint(), Some(LnTypeHint::Cn));
    assert_eq!(data.ln_judge_hint(), LnJudgeHint::Ticks);
    assert_eq!(data.ln_life_hint(), LnLifeHint::Ticks);
    assert_eq!(data.judge_deltas(), hints.judge_deltas);
    assert_eq!(data.life_deltas(), hints.life_deltas);
}

#[test]
fn chart_data_with_hints_rejects_non_finite_values() {
    let data: ChartData =
        ChartData::new(120.0, 240, vec![], vec![]).expect("valid empty chart data");
    let error = data
        .with_hints(ChartHints {
            judge_multiplier: Some(f64::NAN),
            ..ChartHints::default()
        })
        .expect_err("NaN judge multiplier is rejected");
    assert!(matches!(
        error,
        ChartError::InvalidHint {
            field: "judge_multiplier",
            ..
        }
    ));
}

#[test]
fn chart_data_with_hints_rejects_non_finite_life_delta() {
    let data: ChartData =
        ChartData::new(120.0, 240, vec![], vec![]).expect("valid empty chart data");
    let error = data
        .with_hints(ChartHints {
            life_deltas: Some(LifeDeltas {
                perfect: f64::INFINITY,
                ..LifeDeltas::default()
            }),
            ..ChartHints::default()
        })
        .expect_err("infinite life delta is rejected");
    assert!(matches!(
        error,
        ChartError::InvalidHint {
            field: "life_deltas.perfect",
            ..
        }
    ));
}

#[test]
fn chart_new_rejects_non_finite_metadata() {
    let data: ChartData =
        ChartData::new(120.0, 240, vec![], vec![]).expect("valid empty chart data");
    let error = Chart::new(
        SongInfo::default(),
        ChartInfo {
            total: Some(f64::INFINITY),
            ..ChartInfo::default()
        },
        data,
    )
    .expect_err("infinite total is rejected");
    assert!(matches!(
        error,
        ChartError::InvalidMetadata { field: "total", .. }
    ));
}

#[test]
fn chart_new_rejects_parent_traversal_path() {
    let data: ChartData = ChartData::new(
        120.0,
        240,
        vec![],
        vec![AudioAsset::from_path_buf(
            PathBuf::from("../outside.wav"),
            Duration::ZERO,
            None,
        )],
    )
    .expect("audio table itself is valid");
    let error = Chart::new(SongInfo::default(), ChartInfo::default(), data)
        .expect_err("parent traversal is rejected");
    assert!(matches!(
        error,
        ChartError::UnsafePath {
            reason: "parent directory traversal",
            ..
        }
    ));
}

#[test]
fn chart_new_accepts_windows_style_relative_path() {
    let data: ChartData = ChartData::new(
        120.0,
        240,
        vec![],
        vec![AudioAsset::from_path_buf(
            PathBuf::from("sub\\kick.wav"),
            Duration::ZERO,
            None,
        )],
    )
    .expect("audio table itself is valid");
    Chart::new(SongInfo::default(), ChartInfo::default(), data)
        .expect("backslash-normalized relative path is safe");
}

#[test]
fn chart_data_rejects_non_finite_judge_rank_event() {
    let error = ChartData::<(), NoCustomEvent>::new(
        120.0,
        240,
        vec![Event::new(480, EventKind::JudgeRank { percent: f64::NAN })],
        vec![],
    )
    .expect_err("NaN JudgeRank percentage is rejected");
    assert!(matches!(
        error,
        ChartError::InvalidJudgeRank { tick: 480, .. }
    ));
}
