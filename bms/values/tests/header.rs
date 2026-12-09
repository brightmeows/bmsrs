//! Integration tests for parsing [`BmsHeader`] through [`BmsHeader::parse`].
//!
//! Single-command recognition is table-driven: each table maps raw lines to
//! the exact headers they must produce, grouped by domain. Dispatch semantics
//! (command precedence, colon splitting, fallback capture, write-back) stay
//! as dedicated tests below the tables.

use bmsrs_bms_values::{
    ArgbParams, AtBgaParams, BgaOverflow, BgaParams, BmpIndex, BmsBase, BmsCondition,
    BmsConditionOperator, BmsConditionVariable, BmsHeader, BmsHeaderConditional,
    BmsHeaderControlFlow, BmsHeaderDisplay, BmsHeaderFallback, BmsHeaderGameplay, BmsHeaderKaleid,
    BmsHeaderMetadata, BmsHeaderResDefAudio, BmsHeaderResDefVisual, BmsHeaderTiming, BmsOptionWord,
    BpmIndex, ChangeOptionIndex, DifficultyLevel, ExBmpParams, ExRankIndex, ExWavParams, LnMode,
    LnNotation, LnObjIndex, PlayerMode, PoorBgaMode, Rank, ScrollIndex, SeekIndex, SongSoundMode,
    SpeedIndex, StopIndex, StpParams, SwBgaParams, TextIndex, WavCmdKind, WavCmdParams, WavIndex,
};

/// Assert every `(line, expected)` case parses to the expected header.
fn assert_parses_to(cases: &[(&str, BmsHeader)]) {
    for (line, expected) in cases {
        let parsed = match BmsHeader::parse(line, &['#', '%']) {
            Ok(Some(parsed)) => parsed,
            other => panic!("known command must be recognized, got {other:?}, line: {line}"),
        };
        assert_eq!(parsed, *expected, "line: {line}");
    }
}

#[test]
fn metadata_headers_parse_to_expected_variants() {
    let text = |id: &str, value: &str| BmsHeaderMetadata::Text {
        id: TextIndex::try_from(id).unwrap(),
        value: value.to_owned(),
    };
    assert_parses_to(&[
        (
            "#TITLE My Song",
            BmsHeaderMetadata::Title("My Song".into()).into(),
        ),
        ("#TITLE", BmsHeaderMetadata::Title(String::new()).into()),
        (
            "#SUBTITLE (short ver.)",
            BmsHeaderMetadata::Subtitle("(short ver.)".into()).into(),
        ),
        (
            "#ARTIST composer",
            BmsHeaderMetadata::Artist("composer".into()).into(),
        ),
        (
            "#SUBARTIST co-writer",
            BmsHeaderMetadata::SubArtist("co-writer".into()).into(),
        ),
        (
            "#GENRE Piano",
            BmsHeaderMetadata::Genre("Piano".into()).into(),
        ),
        // The misspelled alias seen in real charts still parses as GENRE.
        ("#GENLE Pop", BmsHeaderMetadata::Genre("Pop".into()).into()),
        (
            "#MAKER chart-creator",
            BmsHeaderMetadata::Maker("chart-creator".into()).into(),
        ),
        (
            "#COMMENT hello",
            BmsHeaderMetadata::Comment("hello".into()).into(),
        ),
        (
            "#CHARSET UTF-8",
            BmsHeaderMetadata::Charset("UTF-8".into()).into(),
        ),
        (
            "%URL https://example.com",
            BmsHeaderMetadata::Url("https://example.com".into()).into(),
        ),
        (
            "%EMAIL user@example.com",
            BmsHeaderMetadata::Email("user@example.com".into()).into(),
        ),
        ("#TEXT01 in-game text", text("01", "in-game text").into()),
        ("#TEXT00 \"MISS!!\"", text("00", "\"MISS!!\"").into()),
        // #SONGnn is a TEXT definition alias.
        ("#SONG01 some text", text("01", "some text").into()),
        // Command matching is case-insensitive.
        (
            "#title lowercase",
            BmsHeaderMetadata::Title("lowercase".into()).into(),
        ),
        // Inner spaces are part of the value.
        (
            "#TITLE   My   Song",
            BmsHeaderMetadata::Title("My   Song".into()).into(),
        ),
    ]);
}

#[test]
fn gameplay_headers_parse_to_expected_variants() {
    let changeoption = |id: &str, value: &str| {
        BmsHeaderGameplay::ChangeOption {
            id: ChangeOptionIndex::try_from(id).unwrap(),
            value: value.to_owned(),
        }
        .into()
    };
    let exrank = |id: &str, value: f64| {
        BmsHeaderGameplay::ExRank {
            id: ExRankIndex::try_from(id).unwrap(),
            value,
        }
        .into()
    };
    assert_parses_to(&[
        (
            "#PLAYER 1",
            BmsHeaderGameplay::Player(PlayerMode::Single).into(),
        ),
        ("#RANK 2", BmsHeaderGameplay::Rank(Rank::Normal).into()),
        ("#DEFEXRANK 3", BmsHeaderGameplay::DefExRank(3.0).into()),
        ("#TOTAL 300", BmsHeaderGameplay::Total(300.0).into()),
        ("#VOLWAV 100", BmsHeaderGameplay::VolWav(100.0).into()),
        (
            "#LNTYPE 1",
            BmsHeaderGameplay::LnType(LnNotation::Rdm).into(),
        ),
        (
            "#LNOBJ 01",
            BmsHeaderGameplay::LnObj(LnObjIndex::try_from("01").unwrap()).into(),
        ),
        ("#LNMODE 1", BmsHeaderGameplay::LnMode(LnMode::Ln).into()),
        ("#OCT 1", BmsHeaderGameplay::OctFp.into()),
        ("#FP 1", BmsHeaderGameplay::OctFp.into()),
        ("#OCT/FP 1", BmsHeaderGameplay::OctFp.into()),
        (
            "#OPTION -R",
            BmsHeaderGameplay::Option("-R".parse().unwrap()).into(),
        ),
        (
            "#CHANGEOPTION01 774:HIDDEN_STEALTH",
            changeoption("01", "774:HIDDEN_STEALTH"),
        ),
        ("#BASE 16", BmsHeaderGameplay::Base(BmsBase::Base16).into()),
        ("#BASE 36", BmsHeaderGameplay::Base(BmsBase::Base36).into()),
        ("#BASE 62", BmsHeaderGameplay::Base(BmsBase::Base62).into()),
        ("#EXRANK01 5", exrank("01", 5.0)),
    ]);
}

#[test]
fn display_headers_parse_to_expected_variants() {
    assert_parses_to(&[
        (
            "#STAGEFILE stage.png",
            BmsHeaderDisplay::StageFile("stage.png".into()).into(),
        ),
        (
            "#BANNER banner.bmp",
            BmsHeaderDisplay::Banner("banner.bmp".into()).into(),
        ),
        (
            "#BACKBMP bg.png",
            BmsHeaderDisplay::BackBmp("bg.png".into()).into(),
        ),
        (
            "#CHARFILE char.bmp",
            BmsHeaderDisplay::CharFile("char.bmp".into()).into(),
        ),
        ("#PLAYLEVEL 12", BmsHeaderDisplay::PlayLevel(12.0).into()),
        (
            "#DIFFICULTY 3",
            BmsHeaderDisplay::Difficulty("3".parse::<DifficultyLevel>().unwrap()).into(),
        ),
        (
            "#PREVIEW preview.ogg",
            BmsHeaderDisplay::Preview("preview.ogg".into()).into(),
        ),
    ]);
}

#[test]
fn timing_headers_parse_to_expected_variants() {
    let bpm_def = |id: &str, value: f64| {
        BmsHeaderTiming::BpmDef {
            id: BpmIndex::try_from(id).unwrap(),
            value,
        }
        .into()
    };
    let stop_def = |id: &str, value: f64| {
        BmsHeaderTiming::StopDef {
            id: StopIndex::try_from(id).unwrap(),
            value,
        }
        .into()
    };
    let scroll_def = |id: &str, value: f64| {
        BmsHeaderTiming::ScrollDef {
            id: ScrollIndex::try_from(id).unwrap(),
            value,
        }
        .into()
    };
    let speed_def = |id: &str, value: f64| {
        BmsHeaderTiming::SpeedDef {
            id: SpeedIndex::try_from(id).unwrap(),
            value,
        }
        .into()
    };
    let stp = |measure: u16, position: u16, duration_ms: f64| {
        BmsHeaderTiming::Stp {
            params: StpParams {
                measure,
                position,
                duration_ms,
            },
        }
        .into()
    };
    assert_parses_to(&[
        ("#BPM 180", BmsHeaderTiming::Bpm(180.0).into()),
        ("#BPM 180.0", BmsHeaderTiming::Bpm(180.0).into()),
        ("#BASEBPM 180", BmsHeaderTiming::BaseBpm(180.0).into()),
        ("#BPM01 180.0", bpm_def("01", 180.0)),
        (
            "#EXBPM01 180.0",
            BmsHeaderTiming::ExBpm {
                id: BpmIndex::try_from("01").unwrap(),
                value: 180.0,
            }
            .into(),
        ),
        ("#STOP01 192", stop_def("01", 192.0)),
        ("#SCROLL01 1.5", scroll_def("01", 1.5)),
        ("#SPEED01 2.0", speed_def("01", 2.0)),
        ("#STP 001.128 500", stp(1, 128, 500.0)),
        // A missing position defaults to 0.
        ("#STP 001 500.5", stp(1, 0, 500.5)),
        ("#STP 000 500", stp(0, 0, 500.0)),
        ("#STP 999 500", stp(999, 0, 500.0)),
    ]);
}

#[test]
fn audio_resource_headers_parse_to_expected_variants() {
    let wav = |s: &str| WavIndex::try_from(s).unwrap();
    let wav_def = |id: &str, filename: &str| {
        BmsHeaderResDefAudio::Wav {
            id: wav(id),
            filename: filename.to_owned(),
        }
        .into()
    };
    let wavcmd = |command: WavCmdKind, id: &str, value: u32| {
        BmsHeaderResDefAudio::WavCmd {
            params: WavCmdParams {
                command,
                wav_index: wav(id),
                value,
            },
        }
        .into()
    };
    let exwav = |pan: Option<i32>, volume: Option<i32>, frequency: Option<u32>, filename: &str| {
        BmsHeaderResDefAudio::ExWav {
            id: wav("01"),
            params: ExWavParams {
                pan,
                volume,
                frequency,
                filename: filename.to_owned(),
            },
        }
        .into()
    };
    assert_parses_to(&[
        ("#WAV01 kick.wav", wav_def("01", "kick.wav")),
        // Base-36 indices are accepted.
        ("#WAV2A snare.wav", wav_def("2A", "snare.wav")),
        (
            "#CDDA track01.bin",
            BmsHeaderResDefAudio::Cdda("track01.bin".into()).into(),
        ),
        (
            "#MIDIFILE song.mid",
            BmsHeaderResDefAudio::Midifile("song.mid".into()).into(),
        ),
        (
            "#PATH_WAV ./sounds/",
            BmsHeaderResDefAudio::PathWav("./sounds/".into()).into(),
        ),
        ("#WAVCMD 01 05 100", wavcmd(WavCmdKind::Volume, "05", 100)),
        ("#WAVCMD 00 01 0", wavcmd(WavCmdKind::Pitch, "01", 0)),
        ("#WAVCMD 00 01 127", wavcmd(WavCmdKind::Pitch, "01", 127)),
        // EXWAV flags sit at their inclusive bounds.
        ("#EXWAV01 extra.ogg", exwav(None, None, None, "extra.ogg")),
        (
            "#EXWAV01 p 10000 sound.wav",
            exwav(Some(10000), None, None, "sound.wav"),
        ),
        (
            "#EXWAV01 p -10000 sound.wav",
            exwav(Some(-10000), None, None, "sound.wav"),
        ),
        (
            "#EXWAV01 v 0 sound.wav",
            exwav(None, Some(0), None, "sound.wav"),
        ),
        (
            "#EXWAV01 v -10000 sound.wav",
            exwav(None, Some(-10000), None, "sound.wav"),
        ),
        (
            "#EXWAV01 f 100 sound.wav",
            exwav(None, None, Some(100), "sound.wav"),
        ),
        (
            "#EXWAV01 f 100000 sound.wav",
            exwav(None, None, Some(100_000), "sound.wav"),
        ),
        (
            "#EXWAV01 pvf -100 -50 440 sound.wav",
            exwav(Some(-100), Some(-50), Some(440), "sound.wav"),
        ),
        (
            "#EXWAV01 pf 10000 440 sound.wav",
            exwav(Some(10000), None, Some(440), "sound.wav"),
        ),
    ]);
}

#[test]
fn visual_resource_headers_parse_to_expected_variants() {
    let bmp = |s: &str| BmpIndex::try_from(s).unwrap();
    let bmp_def = |id: &str, filename: &str| {
        BmsHeaderResDefVisual::Bmp {
            id: bmp(id),
            filename: filename.to_owned(),
        }
        .into()
    };
    let seek = |id: &str, value: f64| {
        BmsHeaderResDefVisual::Seek {
            id: SeekIndex::try_from(id).unwrap(),
            value,
        }
        .into()
    };
    let exbmp = |a: u8, r: u8, g: u8, b: u8, filename: &str| {
        BmsHeaderResDefVisual::ExBmp {
            id: bmp("01"),
            params: ExBmpParams {
                a,
                r,
                g,
                b,
                filename: filename.to_owned(),
            },
        }
        .into()
    };
    assert_parses_to(&[
        ("#BMP01 bg.bmp", bmp_def("01", "bg.bmp")),
        (
            "#VIDEOFILE bg.avi",
            BmsHeaderResDefVisual::VideoFile("bg.avi".into()).into(),
        ),
        (
            "#MOVIE intro.mpg",
            BmsHeaderResDefVisual::Movie("intro.mpg".into()).into(),
        ),
        (
            "#ExtChr extra",
            BmsHeaderResDefVisual::ExtChr("extra".into()).into(),
        ),
        (
            "#POORBGA 0",
            BmsHeaderResDefVisual::PoorBga(PoorBgaMode::Default).into(),
        ),
        (
            "#POORBGA 1",
            BmsHeaderResDefVisual::PoorBga(PoorBgaMode::Overlay).into(),
        ),
        (
            "#POORBGA 2",
            BmsHeaderResDefVisual::PoorBga(PoorBgaMode::Hidden).into(),
        ),
        ("#SEEK01 1.5", seek("01", 1.5)),
        (
            "#EXBMP01 255,0,128,64 overlay.png",
            exbmp(255, 0, 128, 64, "overlay.png"),
        ),
    ]);
}

#[test]
fn bga_coordinate_headers_parse_to_expected_variants() {
    let bmp = |s: &str| BmpIndex::try_from(s).unwrap();
    // bmp_index, x1, y1, x2, y2, dx, dy
    let bga = |id: &str, bmp_index: u16, x1: i32, y1: i32, x2: i32, y2: i32, dx: i32, dy: i32| {
        BmsHeaderResDefVisual::Bga {
            id: bmp(id),
            params: BgaParams {
                bmp_index,
                x1,
                y1,
                x2,
                y2,
                dx,
                dy,
            },
        }
        .into()
    };
    // bmp_index, sx, sy, w, h, dx, dy
    let atbga = |id: &str, bmp_index: u16, sx: i32, sy: i32, w: i32, h: i32, dx: i32, dy: i32| {
        BmsHeaderResDefVisual::AtBga {
            id: bmp(id),
            params: AtBgaParams {
                bmp_index,
                sx,
                sy,
                w,
                h,
                dx,
                dy,
            },
        }
        .into()
    };
    assert_parses_to(&[
        // Coordinates accept single digits, negatives, zero sizes, and the
        // full i32 range.
        ("#BGA01 1 0 0 9 8 1 2", bga("01", 1, 0, 0, 9, 8, 1, 2)),
        (
            "#BGA01 02 -10 -20 100 200 5 15",
            bga("01", 2, -10, -20, 100, 200, 5, 15),
        ),
        (
            "#BGA01 02 50 50 50 100 0 0",
            bga("01", 2, 50, 50, 50, 100, 0, 0),
        ),
        (
            "#BGA01 02 0 0 4095 8191 999 -999",
            bga("01", 2, 0, 0, 4095, 8191, 999, -999),
        ),
        (
            "#BGA01 02 0 0 100 100 10 20",
            bga("01", 2, 0, 0, 100, 100, 10, 20),
        ),
        ("#@BGA01 03 5 10 0 0 0 0", atbga("01", 3, 5, 10, 0, 0, 0, 0)),
        (
            "#@BGA01 03 5 10 200 150 -5 -10",
            atbga("01", 3, 5, 10, 200, 150, -5, -10),
        ),
        (
            "#@BGA01 03 5 10 4095 8191 0 0",
            atbga("01", 3, 5, 10, 4095, 8191, 0, 0),
        ),
        (
            "#@BGA01 03 5 10 200 150 0 0",
            atbga("01", 3, 5, 10, 200, 150, 0, 0),
        ),
    ]);
}

#[test]
fn swbga_and_argb_headers_parse_to_expected_variants() {
    let bmp = |s: &str| BmpIndex::try_from(s).unwrap();
    let swbga = |id: &str,
                 fr: u32,
                 time: u32,
                 line: u8,
                 r#loop: bool,
                 a: u8,
                 r: u8,
                 g: u8,
                 b: u8,
                 pattern: &str| {
        BmsHeaderResDefVisual::SwBga {
            id: bmp(id),
            params: SwBgaParams {
                fr,
                time,
                line,
                r#loop,
                a,
                r,
                g,
                b,
                pattern: pattern.to_owned(),
            },
        }
        .into()
    };
    let argb = |id: &str, a: u8, r: u8, g: u8, b: u8| {
        BmsHeaderResDefVisual::Argb {
            id: bmp(id),
            params: ArgbParams { a, r, g, b },
        }
        .into()
    };
    assert_parses_to(&[
        (
            "#SWBGA01 30:60:1:0:255,0,0,128 pattern.bmp",
            swbga("01", 30, 60, 1, false, 255, 0, 0, 128, "pattern.bmp"),
        ),
        ("#ARGB01 128,255,0,64", argb("01", 128, 255, 0, 64)),
    ]);
}

#[test]
fn control_flow_headers_parse_to_expected_variants() {
    assert_parses_to(&[
        ("#RANDOM 10", BmsHeaderControlFlow::Random(10).into()),
        // The misspelled alias seen in real charts still parses as RANDOM.
        ("#RONDAM 5", BmsHeaderControlFlow::Random(5).into()),
        ("#SETRANDOM 5", BmsHeaderControlFlow::SetRandom(5).into()),
        ("#IF 1", BmsHeaderControlFlow::If(1).into()),
        ("#ELSEIF 0", BmsHeaderControlFlow::ElseIf(0).into()),
        ("#ELSE", BmsHeaderControlFlow::Else.into()),
        ("#ENDIF", BmsHeaderControlFlow::EndIf.into()),
        ("#ENDRANDOM", BmsHeaderControlFlow::EndRandom.into()),
        ("#SWITCH 3", BmsHeaderControlFlow::Switch(3).into()),
        ("#SETSWITCH 2", BmsHeaderControlFlow::SetSwitch(2).into()),
        ("#CASE 1", BmsHeaderControlFlow::Case(1).into()),
        ("#SKIP", BmsHeaderControlFlow::Skip.into()),
        ("#DEF", BmsHeaderControlFlow::Def.into()),
        // Both spellings resolve to the same command.
        ("#ENDSW", BmsHeaderControlFlow::EndSwitch.into()),
        ("#ENDSWITCH", BmsHeaderControlFlow::EndSwitch.into()),
    ]);
}

#[test]
fn kaleid_headers_parse_to_expected_variants() {
    assert_parses_to(&[
        (
            "#LOADINGFILE load.png",
            BmsHeaderKaleid::LoadingFile("load.png".into()).into(),
        ),
        (
            "#READYFILE ready.png",
            BmsHeaderKaleid::ReadyFile("ready.png".into()).into(),
        ),
        (
            "#BGAOVERFLOW Y",
            BmsHeaderKaleid::BgaOverflow(BgaOverflow::Up).into(),
        ),
        (
            "#TARGETHASH abc",
            BmsHeaderKaleid::TargetHash("abc".into()).into(),
        ),
        (
            "#SOUNDFONT piano.sf2",
            BmsHeaderKaleid::SoundFont("piano.sf2".into()).into(),
        ),
        (
            "#SONGSOUNDMODE mix",
            BmsHeaderKaleid::SongSoundMode(SongSoundMode::Mix).into(),
        ),
    ]);
}

#[test]
fn conditional_headers_parse_to_expected_variants() {
    let when = |variable: BmsConditionVariable, operator: BmsConditionOperator, value: f64| {
        BmsHeaderConditional::When(BmsCondition {
            variable,
            operator,
            value,
        })
        .into()
    };
    let elsewhen = |variable: BmsConditionVariable, operator: BmsConditionOperator, value: f64| {
        BmsHeaderConditional::ElseWhen(BmsCondition {
            variable,
            operator,
            value,
        })
        .into()
    };
    assert_parses_to(&[
        (
            "#CONDITIONAL 65.5",
            BmsHeaderConditional::Conditional(65.5).into(),
        ),
        (
            "#WHEN MISS>=100",
            when(
                BmsConditionVariable::Miss,
                BmsConditionOperator::GreaterEqual,
                100.0,
            ),
        ),
        (
            "#ELSEWHEN GAUGE<30",
            elsewhen(
                BmsConditionVariable::Gauge,
                BmsConditionOperator::Less,
                30.0,
            ),
        ),
        ("#DEFAULT", BmsHeaderConditional::Default.into()),
        (
            "#ENDCONDITIONAL",
            BmsHeaderConditional::EndConditional.into(),
        ),
    ]);
}

#[test]
fn unparseable_values_fall_back_to_captured_fallback() {
    // A recognized command whose value fails to parse falls through to the
    // fallback variant, which captures the original command and value. One
    // out-of-range flag makes the whole EXWAV line fall back.
    let lines = [
        "#POORBGA 3",
        "#BGA01 bad",
        "#ARGB01 bad",
        "#STP invalid",
        "#STP 1000 500",
        "#BASE 99",
        "#WAVCMD 00 01 128",
        "#EXWAV01 p 10001 sound.wav",
        "#EXWAV01 p -10001 sound.wav",
        "#EXWAV01 v 1 sound.wav",
        "#EXWAV01 f 99 sound.wav",
        "#EXWAV01 f 100001 sound.wav",
        "#EXWAV01 pf 10001 440 sound.wav",
    ];
    for line in lines {
        let parsed = BmsHeader::parse(line, &['#', '%'])
            .expect("tokenization must succeed")
            .expect("a failed value parse must fall back, not error");
        assert!(
            matches!(parsed, BmsHeader::Fallback(BmsHeaderFallback { .. })),
            "line: {line}"
        );
    }
}

#[test]
fn non_header_lines_return_none() {
    let lines = [
        "",
        "   ",
        "// comment",
        "#",
        "%",
        "just some text",
        // Channel lines belong to BmsMessage.
        "#00111:1122",
        // A leading ## is a comment, not a header.
        "## just a comment",
        // Unknown commands with a colon are not headers either.
        "#FOOBAR01:x",
        "%URL:x",
    ];
    for line in lines {
        assert_eq!(
            BmsHeader::parse(line, &['#', '%']).unwrap(),
            None,
            "line: {line}"
        );
    }
}

#[test]
fn malformed_known_commands_return_parse_errors() {
    let lines = [
        "#PLAYER xyz",
        "#DIFFICULTY 0",
        "#RANK abc",
        "#WAV!! file.wav",
        "#BPM notanumber",
    ];
    for line in lines {
        assert!(BmsHeader::parse(line, &['#', '%']).is_err(), "line: {line}");
    }
}

#[test]
fn wavcmd_is_not_confused_as_a_wav_indexed_definition() {
    // WAVCMD must win over the indexed WAV definition match, even though both
    // start with `#WAV`.
    let wavcmd = |command: WavCmdKind, id: &str, value: u32| {
        BmsHeader::ResDefAudio(BmsHeaderResDefAudio::WavCmd {
            params: WavCmdParams {
                command,
                wav_index: WavIndex::try_from(id).unwrap(),
                value,
            },
        })
    };
    assert_parses_to(&[("#WAVCMD 00 01 100", wavcmd(WavCmdKind::Pitch, "01", 100))]);
}

#[test]
fn wavcmd_pitch_range_applies_only_to_the_pitch_command() {
    // The volume command (01) is not subject to the pitch range.
    let parsed = BmsHeader::parse("#WAVCMD 01 01 200", &['#', '%'])
        .unwrap()
        .unwrap();
    assert!(matches!(
        parsed,
        BmsHeader::ResDefAudio(BmsHeaderResDefAudio::WavCmd { .. })
    ));
}

#[test]
fn colon_separated_indexed_definitions_parse() {
    assert_parses_to(&[
        (
            "#BPM0A:240",
            BmsHeader::Timing(BmsHeaderTiming::BpmDef {
                id: BpmIndex::try_from("0A").unwrap(),
                value: 240.0,
            }),
        ),
        (
            "#STOP01:48",
            BmsHeader::Timing(BmsHeaderTiming::StopDef {
                id: StopIndex::try_from("01").unwrap(),
                value: 48.0,
            }),
        ),
        (
            "#SCROLL01:1.5",
            BmsHeader::Timing(BmsHeaderTiming::ScrollDef {
                id: ScrollIndex::try_from("01").unwrap(),
                value: 1.5,
            }),
        ),
        (
            "#SPEED01:2.0",
            BmsHeader::Timing(BmsHeaderTiming::SpeedDef {
                id: SpeedIndex::try_from("01").unwrap(),
                value: 2.0,
            }),
        ),
    ]);
}

#[test]
fn colon_separated_plain_commands_parse() {
    assert_parses_to(&[
        (
            "#TITLE:My Song",
            BmsHeader::Metadata(BmsHeaderMetadata::Title("My Song".to_owned())),
        ),
        (
            "#RANK:3",
            BmsHeader::Gameplay(BmsHeaderGameplay::Rank(Rank::Easy)),
        ),
        (
            "#TOTAL:100",
            BmsHeader::Gameplay(BmsHeaderGameplay::Total(100.0)),
        ),
    ]);
}

#[test]
fn colon_separator_tolerates_space_before_value() {
    assert_parses_to(&[(
        "#STOP01: 192",
        BmsHeader::Timing(BmsHeaderTiming::StopDef {
            id: StopIndex::try_from("01").unwrap(),
            value: 192.0,
        }),
    )]);
}

#[test]
fn colon_in_value_after_whitespace_is_kept() {
    // SWBGA's own colons stay in the value: only the first separator splits.
    let parsed = BmsHeader::parse("#SWBGA01 30:60:1:0:255,0,0,128 pattern.bmp", &['#', '%'])
        .unwrap()
        .unwrap();
    assert!(matches!(
        parsed,
        BmsHeader::ResDefVisual(BmsHeaderResDefVisual::SwBga { .. })
    ));
}

#[test]
fn option_words_are_typed_and_preserved() {
    let header = BmsHeader::parse("#OPTION CONSTANT FORECAST,STRICTMINE", &['#', '%'])
        .unwrap()
        .unwrap();
    let BmsHeader::Gameplay(BmsHeaderGameplay::Option(option)) = header else {
        panic!("expected an OPTION header");
    };
    assert_eq!(
        option.words(),
        &[
            BmsOptionWord::Constant,
            BmsOptionWord::Forecast,
            BmsOptionWord::StrictMine
        ]
    );
    assert_eq!(option.raw(), "CONSTANT FORECAST,STRICTMINE");
    assert_eq!(option.to_string(), "CONSTANT FORECAST,STRICTMINE");
}

#[test]
fn format_header_forwards_domain_and_fallback() {
    // A domain variant forwards to the sub-enum's derive-generated
    // `format_header`, which keeps the `#` prefix.
    let known = BmsHeader::parse("#TITLE My Song", &['#', '%'])
        .unwrap()
        .unwrap();
    assert_eq!(
        known.format_header(),
        ("#TITLE".to_owned(), "My Song".to_owned())
    );

    // The fallback variant formats its own captured pair with the prefix
    // restored, so every variant comes back with its `#`.
    let unknown = BmsHeader::parse("#MYEXT abc123", &['#', '%'])
        .unwrap()
        .unwrap();
    assert_eq!(
        unknown.format_header(),
        ("#MYEXT".to_owned(), "abc123".to_owned())
    );
}
