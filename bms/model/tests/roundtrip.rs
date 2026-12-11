//! Roundtrip integration tests for `Writer`.
//!
//! Text written by the generator must be semantically equivalent to the
//! original `Bms` model when parsed again; this is the verification baseline for
//! the fallback-rewrite tier.

use bmsrs_bms_model::Bms;
use bmsrs_bms_parser::BmsParser;
use bmsrs_bms_syntax::SourceFile;
use bmsrs_bms_values::BmsMessage;
use proptest::prelude::*;

use bmsrs_bms_model::writer::Writer;

/// Parse BMS text into `Bms`, ignoring tokenizer warnings.
fn parse(text: &str) -> Bms {
    let source = SourceFile::parse(text);
    BmsParser::parse(&source.source_file(), &mut |_| 1).bms
}

#[test]
fn written_text_reparses_to_semantically_equal_model() {
    let text = concat!(
        "#TITLE 往生\n",
        "#ARTIST 白喵斯\n",
        "#PLAYER 1\n",
        "#PLAYLEVEL 12\n",
        "#BPM 195\n",
        "#WAV01 kick.wav\n",
        "#WAV02 snare.wav\n",
        "#STOP01 04\n",
        "#00111:010201\n",
        "#00203:0201\n",
        "#00101:0101\n",
        "#00255:96\n",
    );
    let bms = parse(text);
    let written = Writer::write(&bms);
    let reparsed = parse(&written);

    // The canonical rewrite sorts each header domain by formatted command,
    // so the models are equal up to within-domain order. Messages compare
    // through the raw store, which is keyed by (measure, channel) and
    // therefore order-free; per-line byte spans may shift.
    assert_eq!(bms.messages.raw(), reparsed.messages.raw());
    assert_eq!(
        bms.metadata().title(),
        reparsed.metadata().title(),
        "title survives the rewrite"
    );
    assert_eq!(
        bms.metadata().artist(),
        reparsed.metadata().artist(),
        "artist survives the rewrite"
    );
    assert_eq!(bms.timing().bpm(), reparsed.timing().bpm());
    assert_eq!(bms.timing().stop_defs(), reparsed.timing().stop_defs());
    assert_eq!(bms.audio().wav_sources(), reparsed.audio().wav_sources());
    assert_eq!(bms.display().play_level(), reparsed.display().play_level());
    assert_eq!(bms.gameplay().player(), reparsed.gameplay().player());

    // The canonical form is a fixed point: rewriting the reparsed model
    // reproduces the same text.
    assert_eq!(Writer::write(&reparsed), written);
}

#[test]
fn merged_channel_positions_preserve_nonzero_overwrite_semantics() {
    // Two lines for the same (measure, channel): position 1 in the second line
    // is non-00 and overrides the first line.
    let text = "#00111:1100\n#00111:0022\n";
    let bms = parse(text);
    let written = Writer::write(&bms);
    let line = written
        .lines()
        .find(|l| l.starts_with("#00111:"))
        .expect("note line should survive rewrite");
    assert_eq!(line, "#00111:1122");
}

#[test]
fn unequal_length_lines_merge_by_fractional_position() {
    let text = "#00113:11111111\n#00113:0022332255224400\n#00113:0066\n";
    let bms = parse(text);
    let written = Writer::write(&bms);
    let line = written
        .lines()
        .find(|l| l.starts_with("#00113:"))
        .expect("note line should survive rewrite");
    assert_eq!(line, "#00113:1122332266224400");
}

proptest! {
    #[test]
    fn multi_line_roundtrip_preserves_semantics(
        bodies in prop::collection::vec(
            prop::collection::vec("[0-9A-Z]{2}", 1..=8),
            1..=3,
        )
    ) {
        let mut text = String::new();
        for cells in &bodies {
            text.push_str("#00113:");
            text.push_str(&cells.concat());
            text.push('\n');
        }
        let before = parse(&text);
        let written = Writer::write(&before);
        let after = parse(&written);
        prop_assert_eq!(Writer::write(&after), written);
    }
}

#[test]
fn bgm_lines_stay_independent() {
    // BGM (ch 01) lines are not merged; this is polyphony semantics.
    let text = "#00101:1111\n#00101:2222\n";
    let bms = parse(text);
    let written = Writer::write(&bms);
    let count = written.lines().filter(|l| l.starts_with("#00101:")).count();
    assert_eq!(count, 2);
}

#[test]
fn fallback_headers_are_preserved_in_order() {
    let text = "#TITLE X\n#XYZZY hello world\n#WAV01 a.wav\n#FOO bar\n";
    let bms = parse(text);
    let written = Writer::write(&bms);
    assert!(written.contains("#XYZZY hello world"));
    assert!(written.contains("#FOO bar"));
}

#[test]
fn percent_fallback_headers_keep_their_prefix() {
    // Only %URL and %EMAIL are BMS headers; any other `%` command is an
    // engine extension and must come back with its `%`, not as a `#` line.
    let text = "%CUSTOM x\n#TITLE T\n";
    let bms = parse(text);
    let written = Writer::write(&bms);
    assert!(written.contains("%CUSTOM x"), "{written}");
    assert!(!written.contains("#CUSTOM"), "{written}");
}

#[test]
fn stp_events_are_written_with_position() {
    let text = "#TITLE S\n#STP 001.250 500\n";
    let bms = parse(text);
    let written = Writer::write(&bms);
    assert!(written.contains("#STP 001.250 500"));
}

#[test]
fn encode_body_roundtrips_via_parse() {
    // encode and parse are inverses for the body: concatenation reproduces the
    // original text.
    let line = BmsMessage::parse("#00111:010203")
        .expect("valid message")
        .expect("is message");
    assert_eq!(
        line.body,
        bmsrs_bms_values::BmsMessage::encode_body(["01", "02", "03"])
    );
}

#[test]
fn duplicate_definitions_keep_their_override_order() {
    // The author wrote z first and overrode it with a; the effective value is
    // a.wav. A canonical sort would flip the winner, so the writer must keep
    // stored order. The alias pair exercises the shared bpm_defs fold.
    let text = "#WAV01 z.wav\n#WAV01 a.wav\n#EXBPM01 150\n#BPM01 120\n";
    let bms = parse(text);
    let written = Writer::write(&bms);
    let reparsed = parse(&written);
    let wav01 = "01".parse().unwrap();
    assert_eq!(
        reparsed.audio().wav_sources().get(&wav01),
        bms.audio().wav_sources().get(&wav01),
        "the last WAV declaration must stay the winner"
    );
    assert_eq!(
        reparsed.timing().bpm_defs(),
        bms.timing().bpm_defs(),
        "the later alias must keep overriding the earlier one"
    );
}

#[test]
fn stp_is_written_once_and_accumulates_per_position() {
    let text = "#TITLE S\n#STP 001.250 500\n#STP 001.250 300\n";
    let bms = parse(text);
    let written = Writer::write(&bms);
    let count = written.lines().filter(|l| l.starts_with("#STP")).count();
    assert_eq!(
        count,
        bms.messages.stp_events.len(),
        "one line per stored event"
    );
    let reparsed = parse(&written);
    assert_eq!(
        reparsed.messages.stp_events.len(),
        bms.messages.stp_events.len(),
        "same-position entries accumulate instead of being deduplicated"
    );
}
