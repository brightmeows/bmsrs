//! Public facade integration tests.

#[test]
fn bms_parse_and_process_return_outcomes() {
    let parsed = bmsrs::bms::parse(bmsrs::bms::Input::text(
        "#TITLE A\n#BPM 120\n#TOTAL 100\n#WAV01 a.wav\n#00111:0100\n",
        bmsrs::pipeline::SourceFormat::Bms,
    ))
    .expect("valid BMS");
    assert_eq!(parsed.value.metadata.title.as_deref(), Some("A"));

    let processed = bmsrs::bms::process(&parsed.value).expect("valid chart");
    assert_ne!(processed.value.chart.data().events().len(), 0);
    assert_eq!(processed.diagnostics.len(), 0);

    let text = bmsrs::bms::write(&parsed.value);
    assert!(text.contains("#TITLE A"));
}

#[test]
fn bms_parse_reads_a_chart_from_a_path() {
    let path = std::env::temp_dir().join(format!("bmsrs-facade-test-{}.bms", std::process::id()));
    std::fs::write(&path, "#TITLE A\n#BPM 120\n#WAV01 a.wav\n#00111:0100\n")
        .expect("write fixture");
    let parsed = bmsrs::bms::parse(&path).expect("valid BMS file");
    std::fs::remove_file(&path).expect("remove fixture");
    assert_eq!(parsed.value.metadata.title.as_deref(), Some("A"));
}

#[test]
fn bms_parse_with_accepts_declared_bytes_and_curated_option_types() {
    // Bytes declare their format; the option types resolve through `bms::`,
    // not only through the low-level `raw` path this facade is meant to hide.
    let bytes = b"#TITLE A\n#BPM 120\n".to_vec();
    let parsed = bmsrs::bms::parse_with(
        bmsrs::bms::Input::bytes(bytes, bmsrs::pipeline::SourceFormat::Bms),
        &bmsrs::bms::SyntaxOptions::default(),
        &mut |_| 1,
    )
    .expect("valid BMS bytes");
    assert_eq!(parsed.value.metadata.title.as_deref(), Some("A"));
}

#[test]
fn java_random_seed_reproduces_branch_layout_and_replays() {
    let text =
        "#RANDOM 5\n#IF 1\n#TITLE ONE\n#ENDIF\n#IF 5\n#TITLE FIVE\n#ENDIF\n#ENDRANDOM\n#BPM 120\n";
    let mut rng = bmsrs::bms::JavaRandom::new(123_456_789);
    let (recorded, selection) = bmsrs::bms::parse_with_recording(
        bmsrs::bms::Input::text(text, bmsrs::pipeline::SourceFormat::Bms),
        &bmsrs::bms::SyntaxOptions::default(),
        &mut rng,
    )
    .expect("valid BMS");
    let title_from_seed = recorded.value.metadata.title;
    assert!(
        title_from_seed.as_deref() == Some("ONE") || title_from_seed.as_deref() == Some("FIVE"),
        "a branch was selected: {title_from_seed:?}"
    );

    let replayed = bmsrs::bms::parse_from_selection(
        bmsrs::bms::Input::text(text, bmsrs::pipeline::SourceFormat::Bms),
        &selection,
        &bmsrs::bms::SyntaxOptions::default(),
    )
    .expect("replay ok");
    assert_eq!(replayed.value.metadata.title, title_from_seed);

    let drifted = text.replace("#RANDOM 5", "#RANDOM 4");
    let error = bmsrs::bms::parse_from_selection(
        bmsrs::bms::Input::text(&drifted, bmsrs::pipeline::SourceFormat::Bms),
        &selection,
        &bmsrs::bms::SyntaxOptions::default(),
    );
    assert!(matches!(error, Err(bmsrs::bms::ParseError::Branch(_))));
}

#[cfg(feature = "bmson")]
#[test]
fn bmson_parse_and_process_return_outcomes() {
    let json = r#"{
        "version": "2.0.0",
        "song_info": {"title": "T", "artist": "A", "genre": "G"},
        "chart_info": {"level": 1, "bga": {"bga_header": [], "bga_events": [], "layer_events": [], "poor_events": []}},
        "chart_data": {"init_bpm": 120}
    }"#;
    let bmson = bmsrs::bmson::parse_str(json).expect("valid BMSON");
    let processed = bmsrs::bmson::process(&bmson).expect("valid chart");
    assert_ne!(processed.value.chart.data().events().len(), 0);
}

#[cfg(feature = "bmson")]
#[test]
fn bmson_parse_file_reads_chart_from_path() {
    let path = std::env::temp_dir().join(format!("bmsrs-facade-test-{}.bmson", std::process::id()));
    let json = r#"{
        "version": "2.0.0",
        "song_info": {"title": "T", "artist": "A", "genre": "G"},
        "chart_info": {"level": 1, "bga": {"bga_header": [], "bga_events": [], "layer_events": [], "poor_events": []}},
        "chart_data": {"init_bpm": 120}
    }"#;
    std::fs::write(&path, json).expect("write fixture");
    let bmson = bmsrs::bmson::parse_file(&path).expect("valid BMSON file");
    std::fs::remove_file(&path).expect("remove fixture");
    assert_eq!(bmson.song_info.title, "T");
}

#[test]
fn jbms_compat_mode_and_lr2_rng_run_through_the_facade() {
    use bmsrs::bms::{ControlFlowCompat, ControlFlowRng as _, JavaRandom, Lr2Mt19937};

    // beatoraja-jbms behavior: `#RANDOM 0` clamps to 1 and draws once.
    let parsed = bmsrs::bms::parse_with(
        bmsrs::bms::Input::text(
            "#RANDOM 0\n#IF 1\n#TITLE zero\n#ENDIF\n",
            bmsrs::pipeline::SourceFormat::Bms,
        ),
        &bmsrs::bms::SyntaxOptions {
            control_flow_compat: ControlFlowCompat::Jbms,
            ..Default::default()
        },
        &mut |_| 1,
    )
    .expect("parse should succeed");
    assert_eq!(parsed.value.metadata.title.as_deref(), Some("zero"));

    // Both standard sources satisfy the draw contract, so one call site can
    // swap engines.
    let mut java = JavaRandom::new(1);
    let mut lr2 = Lr2Mt19937::new(1);
    assert!((1..=4).contains(&java.draw(4)));
    assert!((1..=4).contains(&lr2.draw(4)));
}

#[test]
fn bmd_parse_file_selects_the_dialect_format() {
    let path = std::env::temp_dir().join(format!("bmsrs-facade-test-{}.bmd", std::process::id()));
    std::fs::write(
        &path,
        "#WAV01 P0 N60 V100 G48\n#00111:01 ; inline comment\n",
    )
    .expect("write fixture");
    let parsed = bmsrs::bms::parse(&path).expect("valid BMD file");
    std::fs::remove_file(&path).expect("remove fixture");

    assert_eq!(parsed.value.format, bmsrs::pipeline::SourceFormat::Bmd);
    assert_eq!(parsed.value.audio.wav_sources.len(), 1);
    assert!(matches!(
        parsed.value.audio.wav_sources.values().next(),
        Some(bmsrs::raw::bms::model::WavSource::Synth(_))
    ));
}

#[test]
fn curated_modules_name_the_types_their_signatures_use() {
    fn named<T>() -> &'static str {
        std::any::type_name::<T>()
    }
    fn bms_layout<T: bmsrs::bms::Layout>() {}

    // Each path below appears in a curated entry point's signature, so a
    // caller must be able to name it from the same module without reaching
    // into `raw`.
    let resolved = [
        named::<bmsrs::bms::Bms>(),
        named::<bmsrs::bms::Outcome<bmsrs::bms::Bms, bmsrs::bms::Diagnostic>>(),
        named::<bmsrs::bms::Processed>(),
        named::<bmsrs::bms::ProcessError>(),
        named::<bmsrs::bms::AssetLookup>(),
        named::<bmsrs::bms::BmsAudio>(),
        named::<bmsrs::bms::BmsCustomEvent>(),
        named::<bmsrs::bms::BmsGameplay>(),
        named::<bmsrs::bms::BmsKaleid>(),
        named::<bmsrs::bms::BmsNoteExt>(),
        named::<bmsrs::bms::KaleidObject>(),
        named::<bmsrs::bms::KaleidObjectKind>(),
        named::<bmsrs::bms::SourceEncoding>(),
        named::<bmsrs::bms::layout::ChannelPos>(),
        named::<bmsrs::bms::layout::DscOctFp>(),
        named::<bmsrs::bms::layout::Nanasi>(),
        named::<bmsrs::bms::layout::Pms>(),
        named::<bmsrs::bms::layout::PmsBme>(),
        named::<bmsrs::bms::TextDecodeError>(),
        named::<bmsrs::bms::SyntaxOptions>(),
        named::<bmsrs::bms::Input>(),
        named::<bmsrs::bms::SourceFormat>(),
        named::<bmsrs::bms::BranchSelection>(),
        named::<bmsrs::bms::BranchMismatch>(),
        named::<bmsrs::bms::ControlFlowCompat>(),
        named::<bmsrs::bms::ParseError>(),
        named::<bmsrs::bms::Diagnostic>(),
        named::<bmsrs::bms::DiagnosticCode>(),
        named::<bmsrs::bms::Severity>(),
        named::<bmsrs::bms::SourceSpan>(),
    ];
    assert_eq!(resolved.len(), 30);
    // `type_name` reports the defining crate, not the re-export path, so the
    // value only has to exist; resolving these paths is the assertion.
    assert!(resolved.iter().all(|name| !name.is_empty()));

    // The layout family is a bound, not a value, so name it through a call.
    bms_layout::<bmsrs::bms::Bme>();
    bms_layout::<bmsrs::bms::layout::PmsLayout>();
}

#[cfg(feature = "bmson")]
#[test]
fn curated_bmson_module_names_the_types_its_signatures_use() {
    fn named<T>() -> &'static str {
        std::any::type_name::<T>()
    }
    fn bmson_layout<T: bmsrs::bmson::Layout>() {}

    let resolved = [
        named::<bmsrs::bmson::Bmson>(),
        named::<bmsrs::bmson::Input>(),
        named::<bmsrs::bmson::SourceFormat>(),
        named::<bmsrs::bmson::layout::GenericLayout>(),
        named::<bmsrs::bmson::Outcome<bmsrs::bmson::Processed, bmsrs::bmson::Diagnostic>>(),
        named::<bmsrs::bmson::Processed>(),
        named::<bmsrs::bmson::ProcessError>(),
        named::<bmsrs::bmson::ParseError>(),
        named::<bmsrs::bmson::BmsonNoteExt>(),
        named::<bmsrs::bmson::BmsonKaleid>(),
        named::<bmsrs::bmson::BmsonError>(),
        named::<bmsrs::bmson::DetectedVersion>(),
        named::<bmsrs::bmson::UpgradeError>(),
        named::<bmsrs::bmson::TextDecodeError>(),
        named::<bmsrs::bmson::Diagnostic>(),
        named::<bmsrs::bmson::DiagnosticCode>(),
        named::<bmsrs::bmson::Severity>(),
        named::<bmsrs::bmson::SourceSpan>(),
    ];
    assert_eq!(resolved.len(), 18);
    assert!(resolved.iter().all(|name| !name.is_empty()));

    bmson_layout::<bmsrs::bmson::Beat>();
    bmson_layout::<bmsrs::bmson::layout::GenericLayout>();
}

#[test]
fn pipeline_diagnostics_keep_the_syntax_control_flow_distinction() {
    use bmsrs::pipeline::DiagnosticCode;

    // An unclosed control-flow block is a structure warning, not a syntax one.
    let unclosed = bmsrs::bms::parse(bmsrs::bms::Input::text(
        "#RANDOM 2\n#IF 1\n#TITLE A\n",
        bmsrs::pipeline::SourceFormat::Bms,
    ))
    .expect("valid BMS");
    let codes: Vec<_> = unclosed
        .diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic.code)
        .collect();
    assert!(codes.contains(&DiagnosticCode::ControlFlow));
    assert!(!codes.contains(&DiagnosticCode::Syntax));

    // A line whose command word is empty is a syntax error.
    let invalid = bmsrs::bms::parse(bmsrs::bms::Input::text(
        "# BAD\n",
        bmsrs::pipeline::SourceFormat::Bms,
    ))
    .expect("valid BMS");
    let invalid_codes: Vec<_> = invalid
        .diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic.code)
        .collect();
    assert!(invalid_codes.contains(&DiagnosticCode::Syntax));
    assert!(!invalid_codes.contains(&DiagnosticCode::ControlFlow));
}

#[test]
fn control_flow_warning_stays_in_diagnostics() {
    use bmsrs::bms::SyntaxOptions;
    use bmsrs::pipeline::{DiagnosticCode, Severity};

    // An unclosed `#RANDOM` is warning-grade in the syntax layer; the facade
    // keeps parsing and reports it in the diagnostics list.
    let parsed = bmsrs::bms::parse_with(
        bmsrs::bms::Input::text(
            "#RANDOM 2\n#IF 1\n#TITLE A\n",
            bmsrs::pipeline::SourceFormat::Bms,
        ),
        &SyntaxOptions::default(),
        &mut |_| 1,
    )
    .expect("a control-flow warning is not fatal");
    assert_eq!(parsed.value.metadata.title.as_deref(), Some("A"));

    let unclosed = parsed
        .diagnostics
        .iter()
        .find(|warning| warning.code == Some(DiagnosticCode::ControlFlow))
        .expect("the unclosed block is reported");
    assert_eq!(unclosed.severity, Severity::Warning);
    assert!(!unclosed.is_error());
}

#[test]
fn syntax_error_keeps_error_severity_at_the_pipeline_exit() {
    let parsed = bmsrs::bms::parse(bmsrs::bms::Input::text(
        "# BAD\n",
        bmsrs::pipeline::SourceFormat::Bms,
    ))
    .expect("collect-all parses");
    let diagnostic = parsed
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == Some(bmsrs::pipeline::DiagnosticCode::Syntax))
        .expect("one CST diagnostic");

    assert_eq!(diagnostic.severity, bmsrs::pipeline::Severity::Error);
    assert_eq!(
        diagnostic.code,
        Some(bmsrs::pipeline::DiagnosticCode::Syntax)
    );
    assert!(diagnostic.span.is_some_and(|span| !span.is_empty()));
}

#[test]
fn bmd_bytes_declare_their_format() {
    use bmsrs::bms::Input;
    use bmsrs::pipeline::SourceFormat;

    let bytes = b"#WAV01 P0 N60 V100 G48\n".to_vec();
    let declared =
        bmsrs::bms::parse(Input::bytes(bytes.clone(), SourceFormat::Bmd)).expect("valid BMD bytes");
    assert_eq!(declared.value.format, SourceFormat::Bmd);
    assert!(matches!(
        declared.value.audio.wav_sources.values().next(),
        Some(bmsrs::raw::bms::model::WavSource::Synth(_))
    ));

    // The same bytes declared as plain BMS keep the literal `#WAV` value.
    let plain = bmsrs::bms::parse(Input::bytes(bytes, SourceFormat::Bms)).expect("valid BMS bytes");
    assert_eq!(plain.value.format, SourceFormat::Bms);
    assert!(matches!(
        plain.value.audio.wav_sources.values().next(),
        Some(bmsrs::raw::bms::model::WavSource::File(_))
    ));
}

#[test]
fn replay_takes_the_options_the_recording_was_made_with() {
    use bmsrs::bms::Input;
    use bmsrs::pipeline::SourceFormat;

    let bytes = b"#WAV01 P0 N60 V100 G48\n".to_vec();
    let (recorded, selection) = bmsrs::bms::parse_with_recording(
        Input::bytes(bytes.clone(), SourceFormat::Bmd),
        &bmsrs::bms::SyntaxOptions::default(),
        &mut |_| 1,
    )
    .expect("record");
    let replayed = bmsrs::bms::parse_from_selection(
        Input::bytes(bytes, SourceFormat::Bmd),
        &selection,
        &bmsrs::bms::SyntaxOptions::default(),
    )
    .expect("replay");

    assert_eq!(recorded.value.format, replayed.value.format);
    assert_eq!(
        recorded.value.audio.wav_sources,
        replayed.value.audio.wav_sources
    );
    assert!(matches!(
        replayed.value.audio.wav_sources.values().next(),
        Some(bmsrs::raw::bms::model::WavSource::Synth(_))
    ));
}

#[test]
fn prelude_exports_every_type_and_no_functions() {
    use bmsrs::prelude::*;

    // Traits are named through a bound, not a type argument.
    fn bounded_by<T: Layout>() {}
    fn drawn_by<T: ControlFlowRng>() {}

    fn named<T>() -> &'static str {
        std::any::type_name::<T>()
    }

    // The prelude is types and traits only; every item is named here so a
    // dropped re-export fails to compile. The bmson Processed, ParseError, and
    // Layout share their names with bms and stay behind `bmsrs::bmson::`.
    let resolved = [
        named::<AssetLookup>(),
        named::<Bms>(),
        named::<BmsAudio>(),
        named::<BmsCustomEvent>(),
        named::<BmsGameplay>(),
        named::<BmsKaleid>(),
        named::<BmsNoteExt>(),
        named::<BranchMismatch>(),
        named::<BranchSelection>(),
        named::<ControlFlowCompat>(),
        named::<FirstBranch>(),
        named::<Input>(),
        named::<JavaRandom>(),
        named::<KaleidObject>(),
        named::<KaleidObjectKind>(),
        named::<Lr2Mt19937>(),
        named::<Outcome<Bms, Diagnostic>>(),
        named::<ParseError>(),
        named::<SyntaxOptions>(),
        named::<ProcessError>(),
        named::<Processed>(),
        named::<SourceEncoding>(),
        named::<SourceFormat>(),
        named::<TextDecodeError>(),
        named::<Bme>(),
        named::<Chart>(),
        named::<ChartData>(),
        named::<ChartError>(),
        named::<ChartHints>(),
        named::<Event>(),
        named::<EventKind<()>>(),
        named::<JudgementDeltas>(),
        named::<Lane>(),
        named::<LifeDeltas>(),
        named::<LnJudgeHint>(),
        named::<LnLifeHint>(),
        named::<LnTypeHint>(),
        named::<Note>(),
        named::<NoteKind>(),
        named::<NoteRole>(),
        named::<TimingTrack>(),
        named::<Diagnostic>(),
        named::<DiagnosticCode>(),
        named::<OutcomeError<Diagnostic>>(),
        named::<Severity>(),
        named::<SourceSpan>(),
        named::<Player>(),
    ];
    #[cfg(feature = "bmson")]
    let bmson_only = [
        named::<Beat>(),
        named::<Bmson>(),
        named::<BmsonKaleid>(),
        named::<BmsonNoteExt>(),
        named::<GenericLayout>(),
    ];
    #[cfg(not(feature = "bmson"))]
    let bmson_only: [&'static str; 0] = [];
    let expected = if cfg!(feature = "bmson") { 52 } else { 47 };
    assert_eq!(resolved.len() + bmson_only.len(), expected);
    assert!(resolved.iter().all(|name| !name.is_empty()));
    assert!(bmson_only.iter().all(|name| !name.is_empty()));
    bounded_by::<Bme>();
    drawn_by::<JavaRandom>();
}

#[test]
fn bms_parse_rejects_a_bmson_path() {
    // A `.bmson` path used to decode as an empty BMS chart with zero
    // warnings; the BMS entry points refuse the format before reading.
    let name = [
        "bmsrs-facade-bmson-",
        &std::process::id().to_string(),
        ".bmson",
    ]
    .concat();
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, r#"{"version":"2.0.0"}"#).expect("write fixture");
    let error = bmsrs::bms::parse(&path).expect_err("a bmson path is not BMS input");
    std::fs::remove_file(&path).expect("remove fixture");
    assert!(matches!(
        error,
        bmsrs::bms::ParseError::Format {
            format: bmsrs::bms::SourceFormat::Bmson
        }
    ));

    // Text and bytes carry the format explicitly and hit the same check.
    let text_error = bmsrs::bms::parse(bmsrs::bms::Input::text(
        "{}",
        bmsrs::bms::SourceFormat::Bmson,
    ))
    .expect_err("declared Bmson text is not BMS input");
    assert!(matches!(text_error, bmsrs::bms::ParseError::Format { .. }));
}

#[test]
fn parse_from_selection_returns_recovered_error_in_diagnostics() {
    use bmsrs::bms::{Input, SyntaxOptions};
    use bmsrs::pipeline::{DiagnosticCode, SourceFormat};

    // The syntax error stays in the diagnostics list.
    let text = "# BAD\n#RANDOM 2\n#IF 1\n#TITLE A\n#ENDIF\n#ENDRANDOM\n#BPM 120\n";
    let (_, selection) = bmsrs::bms::parse_with_recording(
        Input::text(text, SourceFormat::Bms),
        &SyntaxOptions::default(),
        &mut |_| 1,
    )
    .expect("record");

    // Replay returns the chart value plus the recovered error diagnostic.
    let replay = bmsrs::bms::parse_from_selection(
        Input::text(text, SourceFormat::Bms),
        &selection,
        &SyntaxOptions::default(),
    )
    .expect("replay collects diagnostics");
    let diagnostic = replay
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.is_error())
        .expect("the syntax error is recovered");
    assert_eq!(diagnostic.code, Some(DiagnosticCode::Syntax));
    assert!(replay.into_result().is_err());
}

#[cfg(feature = "bmson")]
#[test]
fn bmson_v1_zero_init_bpm_fails_at_parse_like_v0() {
    use bmsrs::raw::bmson::model::{BmsonError, UpgradeError};

    // v1 and v0 used to disagree on where an invalid init_bpm surfaced:
    // v0 failed at parse, v1 only at process. Both now fail at parse.
    let bga = r#""bga":{"bga_header":[],"bga_events":[],"layer_events":[],"poor_events":[]}"#;
    let v1 = [
        r#"{"version":"1.0.0","info":{"title":"T","artist":"A","genre":"G","level":1,"init_bpm":0},"#,
        bga,
        "}",
    ]
    .concat();
    let error = bmsrs::bmson::parse_str(&v1).expect_err("v1 init_bpm 0 is rejected");
    assert!(matches!(
        error,
        bmsrs::bmson::ParseError::Version(BmsonError::Upgrade(UpgradeError::InvalidInitBpm {
            bpm: 0.0
        }))
    ));
}

#[cfg(feature = "bmson")]
#[test]
fn bmson_parse_reads_a_json_path_through_input() {
    use bmsrs::bmson::Input;

    // `.json` was never a BMS text extension; it now selects the BMSON
    // format so parse_file can be a thin wrapper over parse(Input::file).
    // The leading BOM is stripped by the lossless document.
    let name = [
        "bmsrs-facade-json-",
        &std::process::id().to_string(),
        ".json",
    ]
    .concat();
    let path = std::env::temp_dir().join(name);
    std::fs::write(
        &path,
        "\u{FEFF}{\"version\":\"2.0.0\",\"song_info\":{\"title\":\"T\",\"artist\":\"A\",\"genre\":\"G\"},\
         \"chart_info\":{\"level\":1,\"bga\":{\"bga_header\":[],\"bga_events\":[],\"layer_events\":[],\"poor_events\":[]}},\
         \"chart_data\":{\"init_bpm\":120}}",
    )
    .expect("write fixture");
    let bmson = bmsrs::bmson::parse(Input::file(&path)).expect("valid BMSON file");
    std::fs::remove_file(&path).expect("remove fixture");
    assert_eq!(bmson.song_info.title, "T");

    // parse_file is the same call with the path wrapped for the caller.
    let file_name = [
        "bmsrs-facade-json-file-",
        &std::process::id().to_string(),
        ".json",
    ]
    .concat();
    let file_path = std::env::temp_dir().join(file_name);
    std::fs::write(&file_path, "{\"version\":\"2.0.0\"}").expect("write fixture");
    let result = bmsrs::bmson::parse_file(&file_path);
    std::fs::remove_file(&file_path).expect("remove fixture");
    // The `.json` extension passed the format gate; a bare version object
    // fails later as JSON, not as Format.
    assert!(matches!(result, Err(bmsrs::bmson::ParseError::Json(_))));
}

#[cfg(feature = "bmson")]
#[test]
fn bmson_parse_rejects_a_non_bmson_format() {
    use bmsrs::bmson::Input;
    use bmsrs::pipeline::SourceFormat;

    let error = bmsrs::bmson::parse(Input::text("{}", SourceFormat::Bms))
        .expect_err("declared BMS text is not BMSON input");
    assert!(matches!(
        error,
        bmsrs::bmson::ParseError::Format {
            format: SourceFormat::Bms
        }
    ));
}

#[cfg(feature = "bmson")]
#[test]
fn bmson_parse_slice_reports_undecodable_bytes() {
    // JSON is UTF-8; the lossless document is pinned to UTF-8 so invalid
    // bytes surface as a decode error instead of being claimed by another
    // encoding detector.
    let error = bmsrs::bmson::parse_slice(&[0xFF, 0xFE, 0x00, 0x7B])
        .expect_err("invalid UTF-8 is rejected");
    assert!(matches!(error, bmsrs::bmson::ParseError::Decode(_)));
}
