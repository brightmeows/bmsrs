//! Full-text decoding tests.

use bmsrs_bms_source::{Document, SourceEncoding, TextDecodeError};

/// Encode text with the given encoding.
fn encode(text: &str, encoding: &'static encoding_rs::Encoding) -> Vec<u8> {
    let (bytes, _, had_unmappable) = encoding.encode(text);
    assert!(!had_unmappable, "test fixture must be encodable");
    bytes.into_owned()
}

#[test]
fn shift_jis_text_preserves_crlf() {
    let source = "#TITLE テスト\r\n#ARTIST ねこ\r\n";
    let document = Document::from_bytes(encode(source, encoding_rs::SHIFT_JIS));
    assert_eq!(document.to_text(), source);
}

#[test]
fn utf16_text_strips_bom() {
    let source = "#TITLE テスト\n";
    let mut bytes = vec![0xFF, 0xFE];
    for unit in source.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    let document = Document::from_bytes(bytes);
    assert_eq!(document.to_text(), source);
}

#[test]
fn invalid_utf8_try_to_text_returns_error() {
    let Some(encoding) = SourceEncoding::from_label(b"utf-8") else {
        panic!("UTF-8 must be supported");
    };
    let document = Document::from_bytes_with(vec![0xFF, 0xFE, 0x00], Some(encoding));
    assert!(matches!(
        document.try_to_text(),
        Err(TextDecodeError { encoding: "UTF-8" })
    ));
}
