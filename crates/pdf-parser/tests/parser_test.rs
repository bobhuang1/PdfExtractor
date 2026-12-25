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
/// widget whose parent states nothing has its type on the widget itself. A
/// widget with no `/AS` takes the state its field states as `/V`, on the
/// `/Parent` it names, and `/V /Off` is an empty box there too. A push button
/// (`/Ff` bit 17) and a hidden widget (`/F` bit 2) are not boxes at all. The
/// trailer has no cross-reference table, so this also says the repair path
/// finds annotations.
#[test]
fn a_button_widget_reports_its_state_and_box() {
    let pdf = b"%PDF-1.4\n\
1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n\
2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n\
3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]/Annots[4 0 R 5 0 R 6 0 R 7 0 R 9 0 R 11 0 R]>>endobj\n\
4 0 obj<</Type/Annot/Subtype/Widget/FT/Btn/Ff 0/Rect[10 10 18 18]/AS/Off/P 3 0 R>>endobj\n\
5 0 obj<</Type/Annot/Subtype/Widget/FT/Btn/Ff 0/Rect[30 10 38 18]/AS/Yes/P 3 0 R>>endobj\n\
6 0 obj<</Type/Annot/Subtype/Widget/FT/Btn/Ff 65536/Rect[50 10 58 18]/AS/Yes/P 3 0 R>>endobj\n\
7 0 obj<</Type/Annot/Subtype/Widget/FT/Btn/Ff 0/F 2/Rect[70 10 78 18]/AS/Yes/P 3 0 R>>endobj\n\
8 0 obj<</FT/Btn/Ff 0/T(received)/V/Yes/Kids[9 0 R]>>endobj\n\
9 0 obj<</Type/Annot/Subtype/Widget/Parent 8 0 R/Rect[90 10 98 18]/P 3 0 R>>endobj\n\
10 0 obj<</FT/Btn/Ff 0/T(other)/V/Off/Kids[11 0 R]>>endobj\n\
11 0 obj<</Type/Annot/Subtype/Widget/Parent 10 0 R/Rect[110 10 118 18]/P 3 0 R>>endobj\n\
\ntrailer<</Root 1 0 R>>\n\
%%EOF\n";
    let doc = PdfDocument::parse(pdf).expect("parse pdf");
    let pages = doc.extract();
    assert_eq!(pages.len(), 1, "one page");
    let boxes = &pages[0].checkboxes;
    assert_eq!(boxes.len(), 4, "the button widgets that are boxes");
    assert!(!boxes[0].selected, "an /Off appearance is an empty box");
    assert!(boxes[1].selected, "a named appearance is the box drawn");
    // No `/AS`: the state is the `/V` the widget's field states.
    assert!(boxes[2].selected, "a field's /V /Yes is the box drawn");
    assert!(!boxes[3].selected, "a field's /V /Off is an empty box");
    assert_eq!(boxes[2].rect, [90.0, 182.0, 98.0, 190.0]);
    // Flipped out of PDF's bottom-left origin: the page is 200 points tall.
    assert_eq!(boxes[0].rect, [10.0, 182.0, 18.0, 190.0]);
}
