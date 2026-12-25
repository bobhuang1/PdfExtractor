//! What the CJK and right-to-left fixtures read.
//!
//! `test-data/make_multiscript_pdfs.py` writes four one-page PDFs through
//! LibreOffice — Chinese, Japanese, Hebrew and Arabic — each with a heading and two
//! paragraphs and nothing else — and `test-data/golden/docling/` carries Docling's
//! reading of each. All four pages are held word for word, and the two right-to-left
//! ones in reading order: the words of each heading and paragraph are asserted against
//! the sentences the generator wrote.
//!
//! Two changes brought the right-to-left pages here. The letters used to be lost:
//! LibreOffice sets such a line in more than one font — the digits and punctuation in a
//! Latin face, the letters in the Hebrew or Arabic one — and the reader decoded every
//! run with the font the line began with, so the letters were read through the Latin
//! font's `/ToUnicode`, which does not map them, and dropped. Each run is now decoded
//! with the font it names. The words then arrived in the visual order the PDF stores —
//! the last word first, each word's letters back to front — because LibreOffice draws
//! such a line from its right edge, in several text objects on one baseline. The reader
//! joins those pieces, reverses the line at glyph-cluster level, turns the Latin and
//! digit runs back around, and places each run by where it was drawn
//! (`crates/pdf-parser/src/bidi.rs`); what this test holds is the result.
//!
//! The page's own punctuation is kept where the PDF draws it, so a full stop between
//! two sentences arrives as its own token (`בעברית .`) — Docling reads the same space.
//! The words are compared, not the spacing, which no right-to-left producer in the
//! corpus fixes in the text layer.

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

/// The words of a text in the order it reads.
///
/// The page draws punctuation as runs of its own, so a full stop can arrive as a
/// token by itself; those are left out and what is compared is the words. That is
/// the order this test is about, and it is what a visual-order reading cannot pass.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|token| token.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|token| !token.is_empty())
        .map(str::to_string)
        .collect()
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
    // which is why this fixture measures the text rather than a heading label of
    // its own. The line is still the heading, and the document says so twice: its
    // source marks it level 1, and `/Info /Title` names it.
    assert_eq!(
        labels(&document),
        ["section_header", "paragraph", "paragraph"],
        "the Chinese heading is read at body size"
    );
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
    // The heading is the document's own title, which `/Info /Title` states and the
    // page draws at body size in the regular face: no size or font rule can see it,
    // so layout is told. Docling labels the same line `section_header`.
    assert_eq!(
        labels(&document),
        ["section_header", "paragraph", "paragraph"],
        "the Japanese heading is the one the document names"
    );
    assert_eq!(
        reference("cjk_japanese")["texts"][0]["label"].as_str(),
        Some("section_header")
    );
}

/// The sentences `test-data/make_multiscript_pdfs.py` sets on the Hebrew page.
const HEBREW_HEADING: &str = "בדיקת חילוץ טקסט";
const HEBREW_PARAGRAPHS: [&str; 2] = [
    "זהו מסמך לבדיקת חילוץ טקסט בעברית. הוא כולל מספרים 2026 וראשי תיבות PDF.",
    "סדר הקריאה הוא מימין לשמאל, והפיסוק נכתב במקום המתאים.",
];

/// ...and the sentences it sets on the Arabic page.
const ARABIC_HEADING: &str = "اختبار استخراج النص";
const ARABIC_PARAGRAPHS: [&str; 2] = [
    "هذا مستند لاختبار استخراج النص العربي. يحتوي على أرقام 2026 واختصار PDF.",
    "تُكتب العربية من اليمين إلى اليسار، ويتصل الحرف بما بعده.",
];

#[test]
fn the_hebrew_fixture_is_read_in_reading_order() {
    let document = convert("rtl_hebrew");
    let ours = texts(&document);
    let read = joined(&document);
    let theirs = joined(&reference("rtl_hebrew"));
    let hebrew = |text: &str| count_in_script(text, '\u{0590}', '\u{05FF}');

    assert_eq!(ours.len(), 3, "a heading and two paragraphs");
    assert_eq!(ours[0], HEBREW_HEADING, "the heading reads as it is typed");
    assert_eq!(words(&ours[1]), words(HEBREW_PARAGRAPHS[0]));
    assert_eq!(words(&ours[2]), words(HEBREW_PARAGRAPHS[1]));
    // Every letter the reference holds is held, and nothing of the visual order
    // (the heading reversed, or the line's Latin tail in front) survives.
    assert_eq!(
        hebrew(&read),
        hebrew(&theirs),
        "every Hebrew letter the reference holds is held: {read:?}"
    );
    assert!(!read.contains("טסקט ץוליח תקידב"));
    // The digits and the acronym read forwards inside the line.
    assert!(ours[1].contains("2026"), "{ours:?}");
    assert!(ours[1].contains("PDF"), "{ours:?}");
}

#[test]
fn the_arabic_fixture_is_read_in_reading_order() {
    let document = convert("rtl_arabic");
    let ours = texts(&document);
    let read = joined(&document);
    let theirs = joined(&reference("rtl_arabic"));
    let arabic = |text: &str| count_in_script(text, '\u{0600}', '\u{06FF}');

    assert_eq!(ours.len(), 3, "a heading and two paragraphs");
    assert_eq!(ours[0], ARABIC_HEADING, "the heading reads as it is typed");
    assert_eq!(words(&ours[1]), words(ARABIC_PARAGRAPHS[0]));
    assert_eq!(words(&ours[2]), words(ARABIC_PARAGRAPHS[1]));
    assert_eq!(
        arabic(&read),
        arabic(&theirs),
        "every Arabic letter the reference holds is held: {read:?}"
    );
    assert!(!read.contains("صنلا جارختسا رابتخا"));
    assert!(ours[1].contains("2026"), "{ours:?}");
    assert!(ours[1].contains("PDF"), "{ours:?}");
    // The damma stays on the letter it belongs to, first in `تُكتب`.
    assert!(ours[2].starts_with("تُكتب"), "{ours:?}");
}
