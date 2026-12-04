use pdfextractor_pdf_parser::PdfDocument;
use std::fs;

fn hello_bytes() -> Vec<u8> {
    fs::read("../../test-data/hello.pdf").expect("read test-data/hello.pdf")
}

#[test]
fn extracts_text_from_content_stream() {
    let data = hello_bytes();
    let doc = PdfDocument::parse(&data).expect("parse pdf");
    let pages = doc.extract();

    assert_eq!(pages.len(), 1, "hello.pdf has exactly one page");

    let text = pages[0]
        .spans
        .iter()
        .map(|s| s.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");

    assert!(
        text.contains("Hello World"),
        "expected to extract 'Hello World', got {text:?}"
    );
}

#[test]
fn page_size_comes_from_mediabox() {
    let data = hello_bytes();
    let doc = PdfDocument::parse(&data).expect("parse pdf");
    let pages = doc.extract();
    assert_eq!(pages[0].width, 612.0);
    assert_eq!(pages[0].height, 792.0);
}

/// Two lines drawn in the producer style that put each run in its own `Td`:
/// the first repositions the pen exactly where the glyph advances stopped, the
/// second jumps a further `0.3 em` before drawing. The first jump is not a word
/// break and must not become a space; the second is, and must.
///
/// `dummy.pdf` writes every run this way and used to come out as
/// `Dumm y  PDF  fi le` — each run's repositioning read as a gap even though
/// the text carried its own space characters.
fn positioned_runs_pdf() -> Vec<u8> {
    // /Widths for codes 97..=100 (`a`..`d`): 500 units each, so at size 10 the
    // pen advances 0.5 em per glyph and `abc` measures exactly 15 pt.
    let stream = "BT /F1 10 Tf 10 50 Td (abc) Tj 15 0 Td (d) Tj ET\n\
                  BT /F1 10 Tf 10 70 Td (abc) Tj 18 0 Td (d) Tj ET\n";
    format!(
        "%PDF-1.4\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] \
         /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >> endobj\n\
         4 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
         /FirstChar 97 /LastChar 100 /Widths [500 500 500 500] >> endobj\n\
         5 0 obj << /Length {} >>\nstream\n{stream}endstream\nendobj\n",
        stream.len()
    )
    .into_bytes()
}

/// Two text objects in a regular face, the first set with `Tr 2` — fill and
/// stroke, the producer's synthetic bold — and the second back at `Tr 0`.
/// The face says nothing, so only the render mode can make the run bold.
fn synthetic_bold_pdf() -> Vec<u8> {
    let stream = "BT /F1 10 Tf 2 Tr 10 50 Td (abc) Tj ET\n\
                  BT /F1 10 Tf 0 Tr 10 70 Td (abc) Tj ET\n";
    format!(
        "%PDF-1.4\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] \
         /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >> endobj\n\
         4 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
         /FirstChar 97 /LastChar 99 /Widths [500 500 500] >> endobj\n\
         5 0 obj << /Length {} >>\nstream\n{stream}endstream\nendobj\n",
        stream.len()
    )
    .into_bytes()
}

#[test]
fn a_render_mode_that_strokes_the_glyphs_is_bold() {
    let doc = PdfDocument::parse(&synthetic_bold_pdf()).expect("parse");
    let pages = doc.extract();
    let spans = &pages[0].spans;
    assert_eq!(spans.len(), 2, "each text object is one run");
    assert_eq!(spans[0].text, "abc");
    assert!(
        spans[0].bold,
        "`Tr 2` fills and strokes the glyphs, so the run is bold"
    );
    assert!(!spans[1].bold, "`Tr 0` returns the text to a plain fill");
}

#[test]
fn a_repositioning_td_is_not_a_space_but_an_overshoot_is() {
    let doc = PdfDocument::parse(&positioned_runs_pdf()).expect("parse");
    let pages = doc.extract();
    let spans = &pages[0].spans;
    assert_eq!(spans.len(), 2, "each text object is one run");

    assert_eq!(
        spans[0].text, "abcd",
        "a Td landing on the drawn advance is repositioning, not a word gap"
    );
    assert_eq!(
        spans[1].text, "abc d",
        "a Td that overshoots the drawn advance is a word gap the producer \
         expressed by moving the pen"
    );
}

/// One text object drawing a capital at 20 pt and then a run at 10 pt, with the
/// second run's `Td` given in points from the same line origin. `A` advances
/// 10 pt at 20 pt (500-unit width), so `dx` is 10 pt plus whatever gap the test
/// is about, measured in em of the 10 pt run.
///
/// `math_seq2seq` writes every heading this way — a large capital, then small
/// capitals that carry letter-spacing — and read `A BSTRACT` until the tracking
/// between them stopped being taken for a word gap.
fn size_change_pdf(first: &str, dx: f64) -> Vec<u8> {
    let stream = format!("BT /F1 20 Tf 10 50 Td ({first}) Tj /F1 10 Tf {dx} 0 Td (BB) Tj ET\n");
    // Codes 65..=97 (`A`..`a`), all 500 units: `A` and `a` advance half their
    // size, and the second run is `BB`.
    let widths = vec!["500"; 33].join(" ");
    format!(
        "%PDF-1.4\n\
         1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] \
         /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >> endobj\n\
         4 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica \
         /FirstChar 65 /LastChar 97 /Widths [{widths}] >> endobj\n\
         5 0 obj << /Length {} >>\nstream\n{stream}endstream\nendobj\n",
        stream.len()
    )
    .into_bytes()
}

#[test]
fn tracking_after_a_larger_capital_is_not_a_space() {
    // 10 pt of advance plus 0.5 pt: 0.05 em of the small run's size, the
    // letter-spacing a small-caps heading carries after its first letter.
    let doc = PdfDocument::parse(&size_change_pdf("A", 10.5)).expect("parse");
    let pages = doc.extract();
    assert_eq!(
        pages[0].spans[0].text, "ABB",
        "the jump after a capital into its small capitals is tracking, not a word gap"
    );
}

#[test]
fn a_word_gap_after_a_capital_at_a_size_change_is_a_space() {
    // 0.3 em at the smaller size: the narrowest gap the corpus uses for a word
    // after a size change, and wider than the tracking band.
    let doc = PdfDocument::parse(&size_change_pdf("A", 13.0)).expect("parse");
    let pages = doc.extract();
    assert_eq!(
        pages[0].spans[0].text, "A BB",
        "a jump wider than the tracking band is still a word gap"
    );
}

#[test]
fn a_small_gap_after_a_lowercase_letter_is_a_space() {
    // The same 0.05 em jump out of `a`: `math_batchnorm`'s `for k` and
    // `Figure 3: For` end in a lowercase letter or punctuation, where this
    // magnitude is the space the producer means.
    let doc = PdfDocument::parse(&size_change_pdf("a", 10.5)).expect("parse");
    let pages = doc.extract();
    assert_eq!(
        pages[0].spans[0].text, "a BB",
        "only a jump out of a capital is read as that capital's tracking"
    );
}
