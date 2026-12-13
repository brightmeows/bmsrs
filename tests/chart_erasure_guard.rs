//! Guard: the real erasure path from BMS format extensions to the core IR.
//!
//! Renderers consume a chart carrying `BmsNoteExt`/`BmsCustomEvent` by
//! erasing it to `Chart<(), NoCustomEvent>` through
//! `ChartData::try_filter_map_events`. These tests pin that path with real
//! format types produced by the BMS processor: full erasure drops custom
//! events, keeps notes and timing, and the erased chart still builds a
//! player.

/// The canonical full-erasure mapping: custom events drop, everything else
/// keeps its tick and kind with the custom parameter erased.
fn erase_to_core<T: bmsrs::chart::NoteExt, C: bmsrs::chart::CustomEvent>(
    data: bmsrs::chart::ChartData<T, C>,
) -> bmsrs::chart::ChartData<(), bmsrs::chart::NoCustomEvent> {
    data.try_filter_map_events(|event| {
        let tick = event.tick();
        match event.kind {
            bmsrs::chart::EventKind::Custom(_) => None,
            kind => Some(bmsrs::chart::Event::new(
                tick,
                kind.map_ext(|_| ())
                    .map_custom(|_| bmsrs::chart::NoCustomEvent),
            )),
        }
    })
    .expect("erased events stay valid")
}

/// Parse and process a minimal chart whose events exercise both extension
/// points: one CNOBJ long note (per-note ext) and one channel `0B` BGA
/// opacity line (custom event).
fn fixture_chart() -> bmsrs::chart::Chart<bmsrs::bms::BmsNoteExt, bmsrs::bms::BmsCustomEvent> {
    let parsed = bmsrs::bms::parse(bmsrs::bms::Input::text(
        "\
#TITLE Erase Guard
#BPM 120
#TOTAL 100
#WAV01 a.wav
#CNOBJ FF
#00111:01
#00211:FF
#0010B:80
",
        bmsrs::pipeline::SourceFormat::Bms,
    ))
    .expect("fixture parses");
    let processed = bmsrs::bms::process(&parsed.value).expect("fixture processes");
    assert!(
        processed.diagnostics.is_empty(),
        "fixture carries no diagnostics"
    );
    processed.value.chart
}

#[test]
fn bms_full_erasure_drops_customs_and_keeps_notes() {
    let chart = fixture_chart();
    let data = chart.data().clone();
    let total_before = data.events().len();

    let customs: Vec<_> = data
        .events()
        .iter()
        .filter(|event| matches!(event.kind, bmsrs::chart::EventKind::Custom(_)))
        .collect();
    assert_eq!(customs.len(), 1, "fixture carries one custom event");
    assert!(
        matches!(
            &customs[0].kind,
            bmsrs::chart::EventKind::Custom(bmsrs::bms::BmsCustomEvent::BgaOpacity {
                layer: bmsrs::chart::BgaLayer::Base,
                opacity: 0x80
            })
        ),
        "the custom event is the channel 0B opacity"
    );

    let notes: Vec<_> = data
        .events()
        .iter()
        .filter_map(|event| match &event.kind {
            bmsrs::chart::EventKind::Note(note) => Some(note),
            _ => None,
        })
        .collect();
    assert_eq!(notes.len(), 1, "fixture carries one long note");
    assert_eq!(
        notes[0].ext.ln_type_hint,
        Some(bmsrs::chart::LnTypeHint::Cn),
        "the long note carries the CNOBJ hint"
    );
    let kind_before = notes[0].kind;

    let erased = erase_to_core(data);
    assert_eq!(
        erased.events().len(),
        total_before - 1,
        "erasure drops exactly the custom event"
    );
    assert!(
        !erased
            .events()
            .iter()
            .any(|event| matches!(event.kind, bmsrs::chart::EventKind::Custom(_))),
        "erasure leaves no custom events"
    );
    let kept: Vec<_> = erased
        .events()
        .iter()
        .filter_map(|event| match &event.kind {
            bmsrs::chart::EventKind::Note(note) => Some(note),
            _ => None,
        })
        .collect();
    assert_eq!(kept.len(), 1, "erasure keeps the note");
    assert_eq!(
        kept[0].kind, kind_before,
        "the kept note survives with tick and kind intact"
    );
    assert!(
        (erased.init_bpm() - 120.0).abs() < f64::EPSILON,
        "erasure preserves the initial BPM"
    );
    assert_eq!(erased.resolution(), 240, "erasure preserves the resolution");
}

#[test]
fn erased_bms_chart_builds_a_player() {
    let chart = fixture_chart();
    let erased = erase_to_core(chart.data().clone());
    let core = bmsrs::chart::Chart::new(chart.song().clone(), chart.chart_info().clone(), erased)
        .expect("erased chart rebuilds into a valid core chart");
    let player = bmsrs::player::Player::new(core);
    assert!(
        player.duration() > std::time::Duration::ZERO,
        "the erased chart drives a player with a positive duration"
    );
}
