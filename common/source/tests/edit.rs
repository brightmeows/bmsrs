//! Integration tests for atomic batch editing.

use bmsrs_source::{Document, EditError, LineEdit, SourceEncoding};

#[expect(clippy::expect_used, reason = "test helper on decodable fixtures")]
fn text(document: &Document) -> String {
    document.try_to_text().expect("decodable text")
}

#[test]
fn replace_content_keeps_prefix_suffix_trivia_and_terminator() {
    let document = Document::from_text("  #TITLE old // note\r\n#BPM 120\r\n");
    let edited = document
        .edit(&[LineEdit::replace_content(0, "#TITLE new")])
        .expect("edit");
    assert_eq!(text(&edited), "  #TITLE new // note\r\n#BPM 120\r\n");
}

#[test]
fn replace_content_on_blank_line_keeps_terminator() {
    let document = Document::from_text("\n#BPM 120\n");
    let edited = document
        .edit(&[LineEdit::replace_content(0, "#TITLE A")])
        .expect("edit");
    assert_eq!(text(&edited), "#TITLE A\n#BPM 120\n");
}

#[test]
fn insert_inherits_neighbour_terminator() {
    let document = Document::from_text("#A\r\n#B\r\n");
    let edited = document.edit(&[LineEdit::insert(1, "#C")]).expect("edit");
    assert_eq!(text(&edited), "#A\r\n#C\r\n#B\r\n");
}

#[test]
fn insert_after_final_line_without_terminator_adds_lf() {
    let document = Document::from_text("#A\n#B");
    let edited = document.edit(&[LineEdit::insert(2, "#C")]).expect("edit");
    assert_eq!(text(&edited), "#A\n#B\n#C\n");
}

#[test]
fn remove_line_drops_it() {
    let document = Document::from_text("#A\n#B\n#C\n");
    let edited = document.edit(&[LineEdit::remove(1)]).expect("edit");
    assert_eq!(text(&edited), "#A\n#C\n");
}

#[test]
fn batch_indices_refer_to_the_document_before_the_batch() {
    let document = Document::from_text("#A\n#B\n#C\n#D\n");
    let edited = document
        .edit(&[
            LineEdit::replace_content(0, "#A2"),
            LineEdit::remove(2),
            LineEdit::insert(1, "#X"),
        ])
        .expect("edit");
    assert_eq!(text(&edited), "#A2\n#X\n#B\n#D\n");
}

#[test]
fn out_of_bounds_fails_the_whole_batch() {
    let document = Document::from_text("#A\n#B\n");
    let original = document.render();
    let error = document
        .edit(&[LineEdit::replace_content(0, "#A2"), LineEdit::remove(5)])
        .expect_err("index past the end");
    assert!(matches!(error, EditError::OutOfBounds { index: 5, len: 2 }));
    assert_eq!(document.render(), original);
}

#[test]
fn unencodable_text_fails_the_batch() {
    let encoding = SourceEncoding::from_label(b"Shift_JIS").expect("Shift_JIS");
    let document = Document::from_bytes_with(b"#TITLE A\n".to_vec(), Some(encoding));
    let error = document
        .edit(&[LineEdit::replace_content(0, "#TITLE \u{1F600}")])
        .expect_err("emoji is not Shift_JIS");
    assert!(matches!(error, EditError::Unmappable(_)));
}

#[test]
fn untouched_lines_keep_their_original_bytes() {
    let document = Document::from_text("#a  \n// c\n#B\r\n#C");
    let edited = document
        .edit(&[LineEdit::replace_content(2, "#B2")])
        .expect("edit");
    assert_eq!(text(&edited), "#a  \n// c\n#B2\r\n#C");
}

#[test]
fn utf16_document_edit_roundtrips() {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in "#A\r\n#B\r\n".encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    let document = Document::from_bytes(bytes);
    let edited = document.edit(&[LineEdit::insert(1, "#C")]).expect("edit");

    let mut expected = vec![0xFF, 0xFE];
    for unit in "#A\r\n#C\r\n#B\r\n".encode_utf16() {
        expected.extend_from_slice(&unit.to_le_bytes());
    }
    assert_eq!(edited.render(), expected);
}
