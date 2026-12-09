//! Integration tests for `bmsrs-player`.
use std::num::NonZeroU8;
use std::path::PathBuf;
use std::time::Duration;

use bmsrs_chart::{
    AudioAsset, AudioIndex, BgaLayer, BgaResourceContent, BgaResourceId, Chart, ChartData,
    ChartInfo, Event, EventKind, Lane, Note, NoteAudio, NoteKind, NoteRole, NoteSide, SongInfo,
    TimingTrack, TimingTrackError,
};
use bmsrs_player::Player;

const fn nz(n: u8) -> NonZeroU8 {
    match NonZeroU8::new(n) {
        Some(v) => v,
        None => panic!("nz: n must be non-zero"),
    }
}

const fn key(n: u8) -> Lane {
    Lane::Key(nz(n))
}

/// Create a simple test chart.
fn make_test_chart() -> Chart {
    make_test_chart_with(vec![])
}

/// Create the simple test chart with additional events.
#[expect(clippy::unwrap_used, reason = "test fixture construction")]
fn make_test_chart_with(extra_events: Vec<Event>) -> Chart {
    let mut events = vec![
        Event::bar(0),
        Event::bgm(240, AudioIndex::new(0)),
        Event::new(
            480,
            EventKind::Note(Note {
                side: NoteSide::P1,
                lane: key(1),
                kind: NoteKind::Normal,
                role: NoteRole::Normal,
                audio: NoteAudio::none(),
                ext: (),
            }),
        ),
        Event::bar(960),
        Event::bpm(960, 180.0),
    ];
    events.extend(extra_events);
    let data = ChartData::new(
        120.0,
        240,
        events,
        vec![AudioAsset::from_path_buf(
            PathBuf::from("test.wav"),
            Duration::ZERO,
            None,
        )],
    )
    .unwrap();
    Chart::new(
        SongInfo {
            title: "Test".into(),
            ..Default::default()
        },
        ChartInfo::default(),
        data,
    )
    .unwrap()
}

// Player creation and basic operations

#[test]
fn player_new_starts_at_zero() {
    let chart = make_test_chart();
    let player = Player::new(chart);
    assert_eq!(player.current_tick(), 0);
    assert!(player.current_time().is_zero());
}

#[test]
fn player_advance_moves_time_and_tick() {
    let chart = make_test_chart();
    let mut player = Player::new(chart);
    player.advance(Duration::from_secs(1));
    // 120 BPM, resolution 240: 1 second = 480 ticks
    assert_eq!(player.current_tick(), 480);
}

#[test]
fn player_current_time() {
    let chart = make_test_chart();
    let mut player = Player::new(chart);
    player.advance(Duration::from_secs_f64(2.0));
    assert!((player.current_time().as_secs_f64() - 2.0).abs() < 1e-9);
}

#[test]
fn player_seek() {
    let chart = make_test_chart();
    let mut player = Player::new(chart);

    player.seek(Duration::from_secs_f64(1.0));
    assert_eq!(player.current_tick(), 480);
    assert!((player.current_time().as_secs_f64() - 1.0).abs() < 1e-6);
}

#[test]
fn player_reset() {
    let chart = make_test_chart();
    let mut player = Player::new(chart);
    player.advance(Duration::from_secs(2));
    assert!(player.current_tick() > 0);

    player.reset();
    assert_eq!(player.current_tick(), 0);
    assert!(player.current_time().is_zero());
}

#[test]
fn player_duration() {
    let chart = make_test_chart();
    let player = Player::new(chart);
    // With events up to tick 960 at 120 BPM, duration = 2 seconds
    assert!((player.duration().as_secs_f64() - 2.0).abs() < f64::EPSILON);
}

#[test]
fn player_current_bpm_initial() {
    let chart = make_test_chart();
    let player = Player::new(chart);
    assert!((player.current_bpm() - 120.0).abs() < 1e-9);
}

#[test]
fn player_current_bpm_before_change() {
    let chart = make_test_chart();
    let mut player = Player::new(chart);
    // Seek to a known tick before the BPM change at 960
    player.seek(Duration::from_secs_f64(1.5));
    assert!(
        (player.current_bpm() - 120.0).abs() < 1e-9,
        "BPM should be 120 before change, tick={}",
        player.current_tick()
    );
}

#[test]
fn player_current_bpm_at_change_tick() {
    let chart = make_test_chart();
    let mut player = Player::new(chart);
    // Seek to exactly the BPM change tick. At tick 960, BPM should be 180.
    player.seek(Duration::from_secs_f64(2.0));
    let tick = player.current_tick();
    let bpm = player.current_bpm();
    // The BPM change at tick 960 sets BPM to 180.
    // At tick 960, the new BPM is in effect.
    assert!(
        (bpm - 180.0).abs() < 1e-6,
        "expected BPM≈180.0 at tick {tick}, got {bpm}"
    );
}

// Event queries

#[test]
fn player_events_in_range() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let events = player.events_in_range(0..=480);
    // Should contain: Bar(0), Bgm(240), Note(480), Bar(960 is outside range)
    // Actually range is 0..=480 so tick 960 is not included
    let ticks: Vec<u64> = events.iter().map(Event::tick).collect();
    assert_eq!(ticks, vec![0, 240, 480]);
}

#[test]
fn player_events_unbounded_range() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let all_events = player.events_in_range(..);
    assert_eq!(all_events.len(), 5);
}

#[test]
fn player_events_in_range_includes_max_tick() {
    let chart = make_test_chart_with(vec![Event::bar(u64::MAX)]);
    let player = Player::new(chart);

    assert_eq!(
        player.events_in_range(..).last().map(Event::tick),
        Some(u64::MAX)
    );
    assert_eq!(
        player.events_in_range(..=u64::MAX).last().map(Event::tick),
        Some(u64::MAX)
    );
}

#[test]
fn player_next_event_after_is_strict() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    assert_eq!(player.next_event_after(240).map(Event::tick), Some(480));
    assert_eq!(player.next_event_after(480).map(Event::tick), Some(960));
    assert!(player.next_event_after(u64::MAX).is_none());
}

#[test]
fn player_events_in_time_range_handles_stop() {
    let chart = make_test_chart_with(vec![
        Event::stop(240, Duration::from_millis(500)),
        Event::bar(300),
    ]);
    let player = Player::new(chart);

    // The stop at tick 240 runs from 0.5s to 1.0s. Tick 300 activates at
    // 1.0s + 60 ticks at 120 BPM = 1.125s.
    let ticks: Vec<u64> = player
        .events_in_time_range(Duration::from_secs_f64(1.0)..Duration::from_secs_f64(1.2))
        .map(Event::tick)
        .collect();
    assert_eq!(ticks, vec![300]);
}

#[test]
fn player_events_in_time_range_includes_stop_tick_event() {
    let chart = make_test_chart_with(vec![Event::stop(240, Duration::from_millis(500))]);
    let player = Player::new(chart);

    // The STOP and the BGM at tick 240 both activate at 0.5s. The coarse tick
    // range must include the end tick so the exact time filter can see them.
    let events: Vec<_> = player
        .events_in_time_range(Duration::from_millis(400)..Duration::from_millis(700))
        .collect();
    assert!(
        events
            .iter()
            .any(|event| matches!(event.kind, EventKind::Bgm { .. })),
        "BGM at the STOP tick should be included"
    );
    assert!(events.iter().all(|event| event.tick() == 240));
}

#[test]
#[expect(
    clippy::reversed_empty_ranges,
    reason = "regression test for reverse and empty ranges"
)]
fn player_events_in_range_reverse_range_is_empty() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    assert_eq!(player.events_in_range(480..240).len(), 0);
    assert_eq!(player.events_in_range(480..=240).len(), 0);
    assert_eq!(player.events_in_range(240..240).len(), 0);
    assert_eq!(player.notes_in_range(480..240).len(), 0);
}

#[test]
fn player_notes_in_range() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let notes: Vec<_> = player
        .notes_in_range(..)
        .iter()
        .map(|note| note.tick)
        .collect();
    assert_eq!(notes, vec![480]);
}

#[test]
fn player_bga_events_empty() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let bga = player
        .events_in_range(..)
        .iter()
        .find(|e| matches!(e.kind, EventKind::Bga { .. }));
    assert!(bga.is_none());
}

// Scroll cache

#[test]
fn player_scroll_rate_default() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let rate = player.scroll_rate_at(0);
    assert!((rate - 1.0).abs() < f64::EPSILON);
}

#[test]
fn player_scroll_rate_with_events() {
    let chart = make_test_chart_with(vec![Event::scroll(480, 2.0)]);
    let player = Player::new(chart);

    // Before scroll event
    assert!((player.scroll_rate_at(0) - 1.0).abs() < f64::EPSILON);
    // After scroll event
    assert!((player.scroll_rate_at(480) - 2.0).abs() < f64::EPSILON);
    // At event
    assert!((player.scroll_rate_at(500) - 2.0).abs() < f64::EPSILON);
}

// Timeline queries

#[test]
fn player_tick_to_duration() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let dur = player.tick_to_duration(240);
    assert!((dur.as_secs_f64() - 0.5).abs() < 1e-9);
}

#[test]
fn player_duration_to_tick() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let tick = player.duration_to_tick(Duration::from_secs_f64(0.5));
    assert_eq!(tick, 240);
}

// Chart access

#[test]
fn player_chart_ref() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let chart_ref = player.chart();
    assert_eq!(chart_ref.song().title, "Test");
}

#[test]
fn player_into_chart() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let chart_back = player.into_chart();
    assert_eq!(chart_back.song().title, "Test");
}

#[test]
fn player_audio_assets() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    // The fixture has one audio asset (validate requires BGM references to
    // resolve).
    let assets = player.audio_assets();
    assert_eq!(assets.len(), 1);
}

#[test]
fn player_bga_resources() {
    let chart = make_test_chart();
    let player = Player::new(chart);

    let resources = player.bga_resources();
    assert_eq!(resources, []);
}

// Larger-range tests with BPM changes

#[test]
fn player_advance_with_bpm_change() {
    let chart = make_test_chart_with(vec![Event::bpm(240, 240.0)]);
    let mut player = Player::new(chart);

    // 0-240 ticks at 120 BPM = 0.5s
    player.advance(Duration::from_secs_f64(0.5));
    assert_eq!(player.current_tick(), 240);

    // 240-480 ticks at 240 BPM = 0.25s
    player.advance(Duration::from_secs_f64(0.25));
    assert_eq!(player.current_tick(), 480);
}

// Tests with stop events

#[test]
fn player_advance_with_stop() {
    let chart = make_test_chart_with(vec![Event::stop(240, Duration::from_millis(500))]);
    let mut player = Player::new(chart);

    // 0 to 0.5s (240 ticks at 120 BPM): should be at tick 240
    player.advance(Duration::from_secs_f64(0.5));
    assert_eq!(player.current_tick(), 240);

    // Advance 1.2s total (0.7 more): the stop at tick 240 consumes 0.5s
    // of real time (240 ticks / 240 res * 60 / 120 BPM = 0.5s).
    // After the stop, remaining 0.2s advances 96 more ticks.
    // Total tick = 240 + 96 = 336.
    player.advance(Duration::from_secs_f64(0.7));
    assert_eq!(player.current_tick(), 336);
}

#[test]
fn frame_wise_advance_crosses_stop() {
    let chart = make_test_chart_with(vec![Event::stop(240, Duration::from_millis(500))]);
    let mut player = Player::new(chart);

    // A 3-second 60fps frame loop: 180 frames at 1/60s. The frozen segment is
    // [0.5, 1.0)s, so ticks should reach (3.0 - 1.0)s * 480 ticks/s + 240 = 1200;
    // with ticks as state and time derived from ticks, it would stay stuck at
    // 240 forever.
    for _ in 0..180 {
        player.advance(Duration::from_secs_f64(1.0 / 60.0));
    }
    assert!(player.current_tick() > 1000);
}

#[test]
fn chart_data_rejects_negative_bpm() {
    let result =
        ChartData::<(), bmsrs_chart::NoCustomEvent>::new(-120.0, 240, vec![Event::bar(0)], vec![]);
    assert!(result.is_err());
}

// F7: BGM and BGA event queries

/// Create a chart with multiple BGM events.
#[expect(clippy::unwrap_used, reason = "test fixture construction")]
fn make_chart_with_bgm() -> Chart {
    let data = ChartData::new(
        120.0,
        240,
        vec![
            Event::bar(0),
            Event::bgm(120, AudioIndex::new(0)),
            Event::bgm(240, AudioIndex::new(1)),
            Event::bgm(360, AudioIndex::new(2)),
            Event::bar(960),
        ],
        ["a.wav", "b.wav", "c.wav"]
            .iter()
            .map(|&name| AudioAsset::from_path_buf(PathBuf::from(name), Duration::ZERO, None))
            .collect(),
    )
    .unwrap();
    Chart::new(
        SongInfo {
            title: "BGM Test".into(),
            ..Default::default()
        },
        ChartInfo::default(),
        data,
    )
    .unwrap()
}

/// Create a chart with multiple BGA events (one per layer).
#[expect(clippy::unwrap_used, reason = "test fixture construction")]
fn make_chart_with_bga() -> Chart {
    let chart_info = ChartInfo {
        bga_resources: vec![
            BgaResourceContent::File {
                path: "base.png".into(),
                crop: None,
            },
            BgaResourceContent::File {
                path: "layer.png".into(),
                crop: None,
            },
            BgaResourceContent::File {
                path: "poor.png".into(),
                crop: None,
            },
            BgaResourceContent::File {
                path: "layer2.png".into(),
                crop: None,
            },
        ],
        ..Default::default()
    };
    let data = ChartData::new(
        120.0,
        240,
        vec![
            Event::bar(0),
            Event::new(
                120,
                EventKind::Bga {
                    layer: BgaLayer::Base,
                    resource_id: Some(BgaResourceId::new(0)),
                },
            ),
            Event::new(
                240,
                EventKind::Bga {
                    layer: BgaLayer::Layer,
                    resource_id: Some(BgaResourceId::new(1)),
                },
            ),
            Event::new(
                360,
                EventKind::Bga {
                    layer: BgaLayer::Poor,
                    resource_id: Some(BgaResourceId::new(2)),
                },
            ),
            Event::new(
                480,
                EventKind::Bga {
                    layer: BgaLayer::Layer2,
                    resource_id: Some(BgaResourceId::new(3)),
                },
            ),
            Event::bar(960),
        ],
        vec![],
    )
    .unwrap();
    Chart::new(
        SongInfo {
            title: "BGA Test".into(),
            ..Default::default()
        },
        chart_info,
        data,
    )
    .unwrap()
}

/// BGM events are extracted through `events_in_range` plus caller-side kind
/// filtering.
#[test]
fn player_bgm_in_range_returns_events() {
    let chart = make_chart_with_bgm();
    let player = Player::new(chart);

    let bgm: Vec<_> = player
        .events_in_range(..)
        .iter()
        .filter_map(|e| {
            if let EventKind::Bgm { audio_index } = &e.kind {
                Some((e.tick(), audio_index.get()))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(bgm, vec![(120, 0), (240, 1), (360, 2)]);
}

/// BGM subranges are extracted through `events_in_range`.
#[test]
fn player_bgm_in_range_subrange_returns_subset() {
    let chart = make_chart_with_bgm();
    let player = Player::new(chart);

    let bgm: Vec<_> = player
        .events_in_range(120..=360)
        .iter()
        .filter_map(|e| {
            if let EventKind::Bgm { .. } = &e.kind {
                Some(e.tick())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(bgm, vec![120, 240, 360]);
}

/// BGA events for every layer are extracted through `events_in_range` plus
/// caller-side kind filtering.
#[test]
fn player_bga_events_base_returns_all_events() {
    let chart = make_chart_with_bga();
    let player = Player::new(chart);

    let bga: Vec<_> = player
        .events_in_range(..)
        .iter()
        .filter_map(|e| {
            if let EventKind::Bga { layer, resource_id } = &e.kind {
                Some((*layer, resource_id.as_ref().map(|id| id.get())?, e.tick()))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(bga.len(), 4);
    assert_eq!(bga[0], (BgaLayer::Base, 0, 120));
    assert_eq!(bga[1], (BgaLayer::Layer, 1, 240));
    assert_eq!(bga[2], (BgaLayer::Poor, 2, 360));
    assert_eq!(bga[3], (BgaLayer::Layer2, 3, 480));
}

/// Filter by `BgaLayer`.
#[test]
fn player_bga_events_filter_by_layer() {
    let chart = make_chart_with_bga();
    let player = Player::new(chart);

    let base: Vec<_> = player
        .events_in_range(..)
        .iter()
        .filter(|e| {
            matches!(
                &e.kind,
                EventKind::Bga {
                    layer: BgaLayer::Base,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(base.len(), 1);
    assert_eq!(base[0].tick(), 120);

    let layer: Vec<_> = player
        .events_in_range(..)
        .iter()
        .filter(|e| {
            matches!(
                &e.kind,
                EventKind::Bga {
                    layer: BgaLayer::Layer,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(layer.len(), 1);
    assert_eq!(layer[0].tick(), 240);

    let poor: Vec<_> = player
        .events_in_range(..)
        .iter()
        .filter(|e| {
            matches!(
                &e.kind,
                EventKind::Bga {
                    layer: BgaLayer::Poor,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(poor.len(), 1);
    assert_eq!(poor[0].tick(), 360);

    let layer2: Vec<_> = player
        .events_in_range(..)
        .iter()
        .filter(|e| {
            matches!(
                &e.kind,
                EventKind::Bga {
                    layer: BgaLayer::Layer2,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(layer2.len(), 1);
    assert_eq!(layer2[0].tick(), 480);
}

/// Multiple BGM channels (different `audio_index` values).
#[test]
fn player_bgm_multiple_channels_returns_all() {
    let chart = make_chart_with_bgm();
    let player = Player::new(chart);

    let mut bgm_pairs: Vec<_> = player
        .events_in_range(..)
        .iter()
        .filter_map(|e| {
            if let EventKind::Bgm { audio_index } = &e.kind {
                Some((e.tick(), audio_index.get()))
            } else {
                None
            }
        })
        .collect();
    bgm_pairs.sort_unstable();
    assert_eq!(bgm_pairs, vec![(120, 0), (240, 1), (360, 2)]);
}

#[test]
fn timing_track_rejects_invalid_bpm() {
    let result = TimingTrack::simple(0.0, 240);
    assert!(result.is_err());
    assert_eq!(result, Err(TimingTrackError::InvalidBpm { bpm: 0.0 }));
}

#[test]
fn player_debug_reports_time_and_counts() {
    let player = Player::new(make_test_chart());
    let rendered = format!("{player:?}");
    assert!(rendered.starts_with("Player {"));
    assert!(rendered.contains("current_time: 0ns"));
    assert!(rendered.contains("notes: "));
    assert!(rendered.contains("events: "));
}

/// Build a chart from raw events for scroll-domain tests.
#[expect(clippy::unwrap_used, reason = "test fixture construction")]
fn scroll_chart(events: Vec<Event>) -> Chart {
    let data = ChartData::new(120.0, 240, events, vec![]).unwrap();
    Chart::new(SongInfo::default(), ChartInfo::default(), data).unwrap()
}

const fn note_at(tick: u64) -> Event {
    Event::new(
        tick,
        EventKind::Note(Note {
            side: NoteSide::P1,
            lane: key(1),
            kind: NoteKind::Normal,
            role: NoteRole::Normal,
            audio: NoteAudio::none(),
            ext: (),
        }),
    )
}

const fn long_note_at(tick: u64, duration: u64) -> Event {
    Event::new(
        tick,
        EventKind::Note(Note {
            side: NoteSide::P1,
            lane: key(1),
            kind: NoteKind::Long { duration },
            role: NoteRole::Normal,
            audio: NoteAudio::none(),
            ext: (),
        }),
    )
}

#[test]
fn player_scroll_delta_freezes_during_stop() {
    // The cursor reaches tick 240 at 0.5 s and freezes there for the 500 ms
    // STOP, so the note delta and the long-note body deltas are identical at
    // the start, middle, and end of the pause.
    let player = Player::new(scroll_chart(vec![
        Event::bar(240),
        note_at(300),
        long_note_at(200, 200),
        Event::stop(240, Duration::from_millis(500)),
    ]));
    let deltas = |time: Duration| {
        let cursor = player.duration_to_tick_f64(time);
        (
            player.scroll_delta(cursor, 300.0),
            player.scroll_delta(cursor, 200.0),
            player.scroll_delta(cursor, 400.0),
        )
    };
    let at_start = deltas(Duration::from_millis(500));
    let at_middle = deltas(Duration::from_millis(600));
    let at_end = deltas(Duration::from_millis(999));
    assert_eq!(at_start, at_middle);
    assert_eq!(at_middle, at_end);
    assert!((at_middle.0 - 0.25).abs() < 1e-9, "{at_middle:?}");
    assert!(
        at_middle.1 < 0.0 && at_middle.2 > 0.0,
        "the body straddles the frozen cursor: {at_middle:?}"
    );
}

#[test]
fn player_spacing_at_time_interpolates_between_keyframes() {
    // SPEED keyframes at (0 s, 1.0) and (1.0 s, 2.0): halfway through the
    // interval the spacing is the midpoint, and after the last keyframe it
    // holds.
    let player = Player::new(scroll_chart(vec![
        Event::speed(0, 1.0),
        Event::speed(480, 2.0),
        note_at(480),
    ]));
    assert_eq!(player.spacing_at_time(Duration::ZERO), 1.0);
    let middle = player.spacing_at_time(Duration::from_secs_f64(0.5));
    assert!((middle - 1.5).abs() < 1e-9, "{middle}");
    let after = player.spacing_at_time(Duration::from_secs(3));
    assert!((after - 2.0).abs() < 1e-9, "{after}");
}

#[test]
fn player_scroll_delta_is_signed_in_reverse_section() {
    // The rate flips to -0.5 at tick 480. Positions: bar 0 is 0, note 240 is
    // 1, bar 480 is 2, note 720 is 1.5, bar and note 960 are 1. At T(700)
    // the cursor sits at 2 - 0.5 * 220/240, so every note and the outer bars
    // are below the line and only bar 480 is above it.
    let player = Player::new(scroll_chart(vec![
        Event::bar(0),
        Event::scroll(480, -0.5),
        note_at(240),
        Event::bar(480),
        note_at(720),
        Event::bar(960),
        note_at(960),
    ]));
    let time = Duration::from_secs_f64(700.0 / 480.0);
    let cursor = player.scroll_position_at_f64(player.duration_to_tick_f64(time));
    let note_deltas: Vec<f64> = [240, 720, 960]
        .iter()
        .map(|tick| player.scroll_position_at(*tick) - cursor)
        .collect();
    assert!(
        note_deltas.iter().all(|delta| *delta < 0.0),
        "{note_deltas:?}"
    );
    let bar_deltas: Vec<f64> = player
        .events_in_range(..)
        .iter()
        .filter(|event| matches!(event.kind, EventKind::Bar))
        .map(|event| player.scroll_position_at(event.tick()) - cursor)
        .collect();
    assert_eq!(bar_deltas.iter().filter(|delta| **delta < 0.0).count(), 2);
    assert_eq!(bar_deltas.iter().filter(|delta| **delta > 0.0).count(), 1);
}

#[test]
fn player_long_note_body_crosses_line_in_reverse_section() {
    // Long note [480, 960] under rate -1.0 from tick 480: the start sits at
    // position 2 and the end at 0. At tick 600 the cursor is at 1.5, so the
    // body runs from +0.5 down to -1.5 across the judgment line.
    let player = Player::new(scroll_chart(vec![
        Event::bar(0),
        Event::scroll(480, -1.0),
        long_note_at(480, 480),
    ]));
    let cursor = player.duration_to_tick_f64(Duration::from_secs_f64(1.25));
    let [pair] = player.long_notes() else {
        panic!("one long-note pair");
    };
    assert_eq!((pair.start_tick, pair.end_tick), (480, 960));
    let start = player.scroll_delta(cursor, 480.0);
    let end = player.scroll_delta(cursor, 960.0);
    assert!(start > 0.0 && end < 0.0, "start {start}, end {end}");
}

/// A note extension that overrides every `NoteExt` accessor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct FullExt {
    volume: Option<i8>,
    pan: Option<i8>,
    ln_type: Option<bmsrs_chart::LnTypeHint>,
}

impl bmsrs_chart::NoteExt for FullExt {
    fn volume(&self) -> Option<i8> {
        self.volume
    }

    fn pan(&self) -> Option<i8> {
        self.pan
    }

    fn ln_type_hint(&self) -> Option<bmsrs_chart::LnTypeHint> {
        self.ln_type
    }
}

#[test]
fn note_ref_carries_every_ext_accessor() {
    // `NotePoint` is the only polymorphic read site: whatever the trait
    // exposes must reach the renderer through `NoteRef::point`.
    let event: Event<FullExt> = Event::new(
        480,
        EventKind::Note(Note {
            side: NoteSide::P1,
            lane: key(1),
            kind: NoteKind::Normal,
            role: NoteRole::Normal,
            audio: NoteAudio::none(),
            ext: FullExt {
                volume: Some(-50),
                pan: Some(100),
                ln_type: Some(bmsrs_chart::LnTypeHint::Cn),
            },
        }),
    );
    let data = ChartData::new(120.0, 240, vec![event], vec![]).unwrap();
    let chart = Chart::new(SongInfo::default(), ChartInfo::default(), data).unwrap();
    let player = Player::new(chart);

    let note = player.note(bmsrs_player::NoteId::new(0)).expect("one note");
    let point = note.point();
    assert_eq!(point.volume, Some(-50));
    assert_eq!(point.pan, Some(100));
    assert_eq!(point.ln_type_hint, Some(bmsrs_chart::LnTypeHint::Cn));
}
