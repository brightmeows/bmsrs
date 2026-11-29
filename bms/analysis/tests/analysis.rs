//! Analysis-layer tests.

use bmsrs_bms_analysis::{Analysis, DiagnosticCode, SymbolKind};

#[test]
fn wav_definition_and_reference_are_indexed() {
    let analysis = Analysis::from_text("#WAV01 kick.wav\n#00111:0100\n");
    let definitions = analysis
        .index()
        .definitions_for(SymbolKind::Wav, "01")
        .count();
    let references = analysis
        .index()
        .references_for(SymbolKind::Wav, "01")
        .count();
    assert_eq!((definitions, references), (1, 1));
}

#[test]
fn missing_wav_reference_is_reported() {
    let analysis = Analysis::from_text("#00111:0200\n");
    assert!(
        analysis
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.message().contains("undefined WAV 02"))
    );
}

#[test]
fn duplicate_definition_is_reported() {
    let analysis = Analysis::from_text("#WAV01 a.wav\n#WAV01 b.wav\n");
    assert!(analysis.diagnostics().iter().any(|diagnostic| {
        diagnostic
            .message()
            .contains("duplicate definition of WAV 01")
    }));
}

#[test]
fn bga_reference_accepts_bmp_fallback() {
    let analysis = Analysis::from_text("#BMP01 bg.png\n#00104:0100\n");
    assert!(
        !analysis
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.message().contains("undefined BGA 01"))
    );
}

#[test]
fn unclosed_random_is_reported() {
    let analysis = Analysis::from_text("#RANDOM 1\n#IF 1\n#TITLE A\n");
    assert!(
        analysis
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.message().contains("unclosed #RANDOM"))
    );
}

#[test]
fn invalid_header_value_is_reported() {
    let analysis = Analysis::from_text("#BPM abc\n");
    assert!(
        analysis
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.message().contains("invalid float"))
    );
}

#[test]
fn header_doc_matches_command_with_id() {
    let found = bmsrs_bms_analysis::Docs::header("#WAV01");
    assert_eq!(found.map(|doc| doc.command), Some("WAV"));
}

#[test]
fn header_doc_matches_at_bga() {
    let found = bmsrs_bms_analysis::Docs::header("#@BGA01");
    assert_eq!(found.map(|doc| doc.command), Some("@BGA"));
}

#[test]
fn channel_doc_matches_note_group() {
    let found = bmsrs_bms_analysis::Docs::channel("11");
    assert_eq!(
        found.map(|doc| (doc.code, doc.title)),
        Some(("1x", "1P visible notes"))
    );
    assert_eq!(
        bmsrs_bms_analysis::Docs::channel("D1").map(|doc| doc.code),
        Some("Dx")
    );
}

#[test]
fn noncanonical_message_line_indexes_references() {
    let analysis = Analysis::from_text("#1:0101\n");
    assert_eq!(
        analysis
            .index()
            .references_for(SymbolKind::Wav, "01")
            .count(),
        2
    );
}

#[test]
fn update_refreshes_diagnostics_and_index() {
    let mut analysis = Analysis::from_text("#TITLE A\n");
    analysis.update("#WAV01 a.wav\n#00111:0100\n");
    assert_eq!(
        analysis
            .index()
            .definitions_for(SymbolKind::Wav, "01")
            .count(),
        1
    );
    assert_eq!(
        analysis
            .index()
            .references_for(SymbolKind::Wav, "01")
            .count(),
        1
    );
    assert_eq!(analysis.diagnostics().len(), 0);

    analysis.update("#WAV01 a.wav\n#00111:0200\n");
    assert!(
        analysis
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.message().contains("undefined WAV 02"))
    );
}

#[test]
fn update_shifts_line_starts_for_later_entries() {
    let mut analysis = Analysis::from_text("#WAV01 a.wav\n#00111:0100\n#WAV02 b.wav\n");
    analysis.update("#WAV01 a-longer.wav\n#00111:0100\n#WAV02 b.wav\n");

    assert_eq!(
        analysis
            .index()
            .definitions_for(SymbolKind::Wav, "02")
            .count(),
        1
    );
    assert_eq!(
        analysis
            .index()
            .references_for(SymbolKind::Wav, "01")
            .count(),
        1
    );

    let offset = analysis.text().find("WAV02").unwrap();
    let text_offset = bmsrs_bms_syntax::TextSize::from(u32::try_from(offset).unwrap());
    assert_eq!(
        analysis
            .index()
            .definition_at(text_offset)
            .map(bmsrs_bms_analysis::SymbolDefinition::id),
        Some("02")
    );
}

#[test]
fn kaleid_bmd_trigger_reports_information_diagnostic() {
    let analysis = Analysis::from_text("#TITLE t\n#BMD\n");

    let extensions: Vec<_> = analysis
        .diagnostics()
        .iter()
        .filter(|d| d.code() == Some(DiagnosticCode::Extension))
        .collect();
    assert_eq!(extensions.len(), 1);
    assert!(
        extensions
            .iter()
            .all(|d| d.message().contains("preserved verbatim"))
    );
}

#[test]
fn conditional_structure_reports_warnings() {
    let analysis = Analysis::from_text(
        "#CONDITIONAL 1\n#WHEN MISS>=100\n#00111:01\n#DEFAULT\n#00111:02\n#DEFAULT\n#ENDCONDITIONAL\n#WHEN SCORE>1\n#CONDITIONAL 2\n#00111:01\n#ENDCONDITIONAL\n#CONDITIONAL 3\n#00111:01\n",
    );

    let conditional: Vec<_> = analysis
        .diagnostics()
        .iter()
        .filter(|d| d.code() == Some(DiagnosticCode::Conditional))
        .collect();
    assert!(
        conditional
            .iter()
            .any(|d| d.message().contains("duplicate #DEFAULT"))
    );
    assert!(
        conditional
            .iter()
            .any(|d| d.message().contains("#WHEN outside"))
    );
    assert!(
        conditional
            .iter()
            .any(|d| d.message().contains("missing #DEFAULT"))
    );
    assert!(
        conditional
            .iter()
            .any(|d| d.message().contains("not closed"))
    );
}
#[test]
fn kaleid_extension_channels_report_and_skip_symbol_index() {
    let analysis = Analysis::from_text("#WAV01 a.wav\n#001ST:0101\n#001SF:0101\n#00111:01\n");

    assert_eq!(
        analysis
            .diagnostics()
            .iter()
            .filter(|d| d.code() == Some(DiagnosticCode::Extension))
            .count(),
        2
    );
    // Ordinary notes keep their references.
    assert_eq!(
        analysis
            .index()
            .references_for(SymbolKind::Wav, "01")
            .count(),
        1
    );
}

#[test]
fn ordinary_key_seven_channels_are_not_extension_channels() {
    let analysis = Analysis::from_text("#WAV01 a.wav\n#00117:0101\n#00127:0101\n");

    assert!(
        analysis
            .diagnostics()
            .iter()
            .all(|d| d.code() != Some(DiagnosticCode::Extension))
    );
}

#[test]
fn kaleid_docs_are_reachable() {
    assert!(bmsrs_bms_analysis::Docs::header("CONDITIONAL").is_some());
    assert!(bmsrs_bms_analysis::Docs::header("WHEN").is_some());
    assert!(bmsrs_bms_analysis::Docs::header("ENDCONDITIONAL").is_some());
}

#[test]
fn lnobj_family_definitions_enter_the_symbol_index() {
    let analysis =
        Analysis::from_text("#LNOBJ ZZ\n#CNOBJ zy\n#HCNOBJ ZX\n#HLNOBJ zw\n#WAVZZ a.wav\n");
    let ids: Vec<_> = analysis
        .index()
        .definitions()
        .filter(|definition| definition.kind() == SymbolKind::LnObj)
        .map(bmsrs_bms_analysis::SymbolDefinition::id)
        .collect();
    assert_eq!(ids, ["ZZ", "ZY", "ZX", "ZW"]);
}

#[test]
fn holder_line_style_extension_channel_reports_like_a_message_line() {
    // `#1ST:...` has a head short enough to classify as a Header line, but it
    // parses as a channel message; the extension check must still apply.
    let analysis = Analysis::from_text("#WAV01 a.wav\n#1ST:0101\n");
    assert_eq!(
        analysis
            .diagnostics()
            .iter()
            .filter(|diagnostic| diagnostic.code() == Some(DiagnosticCode::Extension))
            .count(),
        1
    );
    assert_eq!(
        analysis
            .index()
            .references_for(SymbolKind::Wav, "01")
            .count(),
        0
    );
}

#[test]
fn kaleid_extension_channels_have_hover_docs() {
    for code in [
        "ST", "SF", "SG", "SH", "SI", "F1", "G9", "H1", "I2", "J1", "K2", "L1", "M2", "N1", "O9",
    ] {
        let found = bmsrs_bms_analysis::Docs::channel(code);
        assert!(found.is_some(), "missing channel doc for {code}");
        assert!(
            found.is_some_and(|entry| entry.summary.contains("KaleidBeat")),
            "{code}"
        );
    }
    assert_eq!(
        bmsrs_bms_analysis::Docs::channel("F1").map(|doc| doc.code),
        Some("F-O")
    );
    assert_eq!(
        bmsrs_bms_analysis::Docs::channel("SF").map(|doc| doc.code),
        Some("SF/17")
    );
    // Every dialect entry links to the contract document, not the repo root.
    for code in ["ST", "SF", "SG", "SH", "SI", "F1", "J1"] {
        assert!(
            bmsrs_bms_analysis::Docs::channel(code)
                .is_some_and(|entry| entry.link.ends_with("/docs/kaleid.md")),
            "missing contract link for {code}"
        );
    }
    for command in [
        "CONDITIONAL",
        "WHEN",
        "BMD",
        "BGAOVERFLOW",
        "DECIDEFILE",
        "PLAYSTOPFILE",
        "RESULTFILE",
        "RESULTCLEARFILE",
        "RESULTFAILFILE",
        "RESULTFIRSTFILE",
        "SONGSOUNDMODE",
        "SOUNDFONT",
        "TARGETHASH",
        "LOADINGFILE",
        "READYFILE",
    ] {
        assert!(
            bmsrs_bms_analysis::Docs::header(command)
                .is_some_and(|entry| entry.link.ends_with("/docs/kaleid.md")),
            "missing contract link for {command}"
        );
    }
    // Standard channels keep their docs.
    assert!(bmsrs_bms_analysis::Docs::channel("17").is_some());
}

#[test]
fn control_flow_diagnostics_carry_the_syntax_layer_code() {
    let analysis = Analysis::from_text("#RANDOM 2\n#IF 1\n#TITLE A\n");
    assert!(
        analysis
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.code() == Some(DiagnosticCode::ControlFlow)),
        "an unclosed block is reported as a control-flow warning"
    );
}
