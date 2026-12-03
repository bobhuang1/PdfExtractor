use pdfextractor_pdf_parser::{objects::PdfValue, PdfDocument};
use std::fs;

#[test]
fn parses_indirect_objects_and_streams() {
    let data = fs::read("../../test-data/hello.pdf").expect("read test-data/hello.pdf");
    let doc = PdfDocument::parse(&data).expect("parse pdf");

    assert!(!doc.objects.is_empty(), "expected indirect objects");
    assert_eq!(doc.version, "1.4", "header version should be parsed");

    // Object 4 0 is the content stream in the generated fixture.
    let stream = doc.objects.get(&(4, 0)).expect("object 4 0 exists");
    assert!(
        matches!(stream, PdfValue::Stream(_, _)),
        "object 4 0 should be a stream, got {stream:?}"
    );

    // The catalog must be discoverable.
    let has_catalog = doc.objects.values().any(|v| {
        v.as_dict()
            .and_then(|d| d.get("Type"))
            .map(|t| matches!(t, PdfValue::Name(n) if n == "Catalog"))
            .unwrap_or(false)
    });
    assert!(has_catalog, "no /Type /Catalog object found");
}

/// A form's box states its on/off state as an appearance name: `/AS /Off` is a
/// box a reader left empty, any other name is the one the document drew, and a
/// widget whose parent states nothing has its type on the widget itself. The
/// trailer has no cross-reference table, so this also says the repair path
/// finds annotations.
#[test]
fn a_button_widget_reports_its_state_and_box() {
    let pdf = b"%PDF-1.4\n\
1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n\
2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n\
3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]/Annots[4 0 R 5 0 R]>>endobj\n\
4 0 obj<</Type/Annot/Subtype/Widget/FT/Btn/Ff 0/Rect[10 10 18 18]/AS/Off/P 3 0 R>>endobj\n\
5 0 obj<</Type/Annot/Subtype/Widget/FT/Btn/Ff 0/Rect[30 10 38 18]/AS/Yes/P 3 0 R>>endobj\n\
trailer<</Root 1 0 R>>\n\
%%EOF\n";
    let doc = PdfDocument::parse(pdf).expect("parse pdf");
    let pages = doc.extract();
    assert_eq!(pages.len(), 1, "one page");
    let boxes = &pages[0].checkboxes;
    assert_eq!(boxes.len(), 2, "both widgets are boxes");
    assert!(!boxes[0].selected, "an /Off appearance is an empty box");
    assert!(boxes[1].selected, "a named appearance is the box drawn");
    // Flipped out of PDF's bottom-left origin: the page is 200 points tall.
    assert_eq!(boxes[0].rect, [10.0, 182.0, 18.0, 190.0]);
}
