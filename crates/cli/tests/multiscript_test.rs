//! What the CJK and right-to-left fixtures read **today**.
//!
//! `test-data/make_multiscript_pdfs.py` writes four one-page PDFs through
//! LibreOffice — Chinese, Japanese, Hebrew and Arabic — each with a heading and two
//! paragraphs and nothing else — and `test-data/golden/docling/` carries Docling's
//! reading of each. The CJK pages are held word for word; the two right-to-left pages
//! now hold every letter, but in the visual order the PDF stores rather than in reading
//! order.
//!
//! The letters used to be lost. LibreOffice sets a right-to-left line in more than one
//! font: the digits and punctuation are drawn with a Latin face, then the line switches
//! to the Hebrew or Arabic face — inside the same text object, after a text-matrix move
//! that keeps the line on one baseline. The content reader fixed the line's decoder when
//! the line started and decoded every show with it, so the letters were read through the
//! Latin font's `/ToUnicode`, which does not map them, and dropped. It now decodes each
//! run with the font in effect at that point, and the counts below are the reference's.
//!
//! What remains is order. A right-to-left producer draws the line from its right edge, so
//! the glyphs arrive in visual order — the last word first, each word's letters reversed.
//! Putting them back into reading order is the bidi algorithm work, and this test pins the
//! visual order today so that change can state the new reading deliberately.

use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Convert one fixture with the built CLI and read our JSON back.
fn convert(stem: &str) -> Value {
    let root = repository_root();
    let scratch =
        std::env::temp_dir().join(format!("pdfe-multiscript-{}-{stem}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("create the scratch directory");
    let input = root.join("test-data").join(format!("{stem}.pdf"));
    let output = scratch.join("out.json");

    let result = Command::new(env!("CARGO_BIN_EXE_pdfextractor-cli"))
        .args([
            "-i",
            input.to_str().expect("a UTF-8 path"),
            "-o",
            output.to_str().expect("a UTF-8 path"),
            "--ocr",
            "never",
        ])
        .output()
        .expect("run the CLI over the fixture");
    assert!(
        result.status.success(),
        "{stem} did not convert: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = std::fs::read_to_string(&output).expect("read our output");
    let _ = std::fs::remove_dir_all(&scratch);
    serde_json::from_str(&text).expect("our output is JSON")
}

/// The text items of a document we wrote, in order.
fn texts(document: &Value) -> Vec<String> {
    document["texts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|item| item["text"].as_str().unwrap_or_default().to_string())
        .collect()
}

/// The labels of a document we wrote, in order.
fn labels(document: &Value) -> Vec<String> {
    document["texts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|item| item["label"].as_str().unwrap_or_default().to_string())
        .collect()
}

/// Docling's committed reading of one fixture.
fn reference(stem: &str) -> Value {
    let path = repository_root()
        .join("test-data/golden/docling")
        .join(format!("{stem}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!("read {}: {e}", path.display());
    });
    serde_json::from_str(&text).expect("the reference is JSON")
}

/// How many characters of a script a text holds.
fn count_in_script(text: &str, first: char, last: char) -> usize {
    text.chars().filter(|c| (first..=last).contains(c)).count()
}

fn joined(document: &Value) -> String {
    texts(document).join("\n")
}

#[test]
fn the_chinese_fixture_is_read_in_full() {
    let document = convert("cjk_chinese");
    assert_eq!(
        texts(&document),
        [
            "中文排版与文本抽取",
            // The space the source has around the digits and the acronym is gone:
            // the line joins the runs a font switch split without one. The words
            // themselves are all here.
            "这是一个用于测试中文文本抽取的示例文档，包含标点符号、数字2026和英文缩写PDF。",
            "中文通常不在字与字之间加空格，这是它与拉丁文本最明显的区别。《测试报告》（第二版）说明了这一点。",
        ]
    );
    // Docling reads the same two body items; the heading it merged into the first,
    // which is why this fixture measures the text rather than a heading label.
    assert_eq!(
        reference("cjk_chinese")["texts"].as_array().map(Vec::len),
        Some(2)
    );
}

#[test]
fn the_japanese_fixture_is_read_in_full() {
    let document = convert("cjk_japanese");
    assert_eq!(
        texts(&document),
        [
            "日本語の組版と抽出",
            "これは日本語のテキスト抽出を確認するための文書です。ひらがな、カタカナ、漢字が混在しています。",
            "句読点には「、」と「。」を使い、数字は2026年、英字はPDFと書きます。",
        ]
    );
    // The heading is held, but as body text: Docling labels it `section_header`, and
    // the heading rule has not been taught a CJK line. The golden suite records the
    // one demotion in `LABEL_BUDGETS`; this pins which line it is.
    assert_eq!(
        labels(&document),
        ["paragraph", "paragraph", "paragraph"],
        "the Japanese heading is read as body text today"
    );
    assert_eq!(
        reference("cjk_japanese")["texts"][0]["label"].as_str(),
        Some("section_header")
    );
}

#[test]
fn the_hebrew_fixture_reads_its_letters_in_visual_order_today() {
    let document = convert("rtl_hebrew");
    let ours = joined(&document);
    let theirs = joined(&reference("rtl_hebrew"));
    let hebrew = |text: &str| count_in_script(text, '\u{0590}', '\u{05FF}');

    assert_eq!(
        hebrew(&ours),
        hebrew(&theirs),
        "every Hebrew letter the reference holds is held: {ours:?}"
    );
    assert_eq!(texts(&document).len(), 3, "a heading and two paragraphs");
    // The visual order the PDF stores: the logical heading reversed.
    assert_eq!(texts(&document)[0], "טסקט ץוליח תקידב");
    assert!(
        !ours.contains("בדיקת חילוץ טקסט"),
        "the order is not logical yet"
    );
    assert!(ours.contains("2026"), "{ours:?}");
    assert!(ours.contains("PDF"), "{ours:?}");
}

#[test]
fn the_arabic_fixture_reads_its_letters_in_visual_order_today() {
    let document = convert("rtl_arabic");
    let ours = joined(&document);
    let theirs = joined(&reference("rtl_arabic"));
    let arabic = |text: &str| count_in_script(text, '\u{0600}', '\u{06FF}');

    assert_eq!(
        arabic(&ours),
        arabic(&theirs),
        "every Arabic letter the reference holds is held: {ours:?}"
    );
    assert_eq!(texts(&document).len(), 3, "a heading and two paragraphs");
    assert_eq!(texts(&document)[0], "صنلا جارختسا رابتخا");
    assert!(
        !ours.contains("اختبار استخراج النص"),
        "the order is not logical yet"
    );
    assert!(ours.contains("2026"), "{ours:?}");
    assert!(ours.contains("PDF"), "{ours:?}");
}
