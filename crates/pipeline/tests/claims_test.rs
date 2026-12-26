//! Small files whose numbers claim far more than the files hold.
//!
//! A span, a repeat, a count of spaces and a cell reference are all stated by the
//! file, and each once sized an allocation or a loop. Every case here is a few
//! hundred bytes that used to end the process, or keep it for minutes; each must
//! come back, as a document or as a refusal, in the time a small file takes.

use pdfextractor_core::DoclingDocument;
use pdfextractor_pipeline::{build_document, ConvertOptions, OcrMode, PipelineError};
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// A number no table, sheet or paragraph has.
const HUGE: &str = "4000000000";

fn convert(name: &str, bytes: &[u8]) -> Result<DoclingDocument, PipelineError> {
    let dir = std::env::temp_dir().join(format!("pdfe-claims-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch");
    let path: PathBuf = dir.join(name);
    std::fs::write(&path, bytes).expect("the document");
    let options = ConvertOptions {
        ocr: OcrMode::Never,
        no_bridge: true,
        ..ConvertOptions::default()
    };
    let started = Instant::now();
    let result = build_document(&path, &options);
    let took = started.elapsed();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(took < Duration::from_secs(30), "{name} took {took:?}");
    result
}

fn package(parts: &[(&str, String)]) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    // Stored: a package states what it is in a first entry read without inflating.
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, text) in parts {
        zip.start_file(*name, options).expect("entry");
        zip.write_all(text.as_bytes()).expect("bytes");
    }
    zip.finish().expect("finish");
    out.into_inner()
}

fn odf(kind: &str, body: &str) -> Vec<u8> {
    let content = format!(
        r#"<office:document-content
            xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"
            xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"
            xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
            xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"><office:body>
            <office:{kind}>{body}</office:{kind}></office:body></office:document-content>"#
    );
    package(&[
        (
            "mimetype",
            format!("application/vnd.oasis.opendocument.{kind}"),
        ),
        ("content.xml", content),
    ])
}

fn sheet(rows: &str, merges: &str) -> Vec<u8> {
    let main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    let office = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let relations = "http://schemas.openxmlformats.org/package/2006/relationships";
    let relation = |kind: &str, target: &str| {
        format!(
            r#"<Relationships xmlns="{relations}"><Relationship Id="rId1" Type="{office}/{kind}" Target="{target}"/></Relationships>"#
        )
    };
    package(&[
        ("[Content_Types].xml", r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/></Types>"#.to_string()),
        ("_rels/.rels", relation("officeDocument", "xl/workbook.xml")),
        ("xl/workbook.xml", format!(r#"<workbook xmlns="{main}" xmlns:r="{office}"><sheets><sheet name="s" sheetId="1" r:id="rId1"/></sheets></workbook>"#)),
        ("xl/_rels/workbook.xml.rels", relation("worksheet", "worksheets/sheet1.xml")),
        ("xl/worksheets/sheet1.xml", format!(r#"<worksheet xmlns="{main}"><sheetData>{rows}</sheetData><mergeCells>{merges}</mergeCells></worksheet>"#)),
    ])
}

fn docx(body: &str) -> Vec<u8> {
    package(&[
        ("[Content_Types].xml", r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#.to_string()),
        ("_rels/.rels", r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#.to_string()),
        ("word/document.xml", format!(r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#)),
    ])
}

/// Every table's grid is one a writer can lay out, and no cell leaves it.
fn assert_bounded(name: &str, document: &DoclingDocument) {
    for table in &document.tables {
        let data = &table.data;
        assert!(
            data.num_rows.saturating_mul(data.num_cols) <= 10_000_000,
            "{name}: a grid of {} x {}",
            data.num_rows,
            data.num_cols
        );
        for cell in &data.table_cells {
            assert!(cell.row_span >= 1 && cell.col_span >= 1, "{name}: {cell:?}");
        }
    }
}

#[test]
fn a_span_or_a_repeat_the_file_only_claims_is_bounded() {
    let cell = format!(
        r#"<table:table-cell table:number-columns-spanned="{HUGE}" table:number-rows-spanned="{HUGE}"><text:p>x</text:p></table:table-cell>"#
    );
    let table = format!(
        r#"<table:table><table:table-column table:number-columns-repeated="{HUGE}"/><table:table-row>{cell}</table:table-row><table:table-row>{cell}</table:table-row></table:table>"#
    );
    let grid_span = format!(
        r#"<w:tc><w:tcPr><w:gridSpan w:val="{HUGE}"/></w:tcPr><w:p><w:r><w:t>x</w:t></w:r></w:p></w:tc>"#
    );
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("span.odt", odf("text", &table)),
        ("span.ods", odf("spreadsheet", &table)),
        (
            "span.html",
            format!(r#"<table><tr><td colspan="{HUGE}" rowspan="{HUGE}">x</td></tr><tr><td colspan="18446744073709551615">y</td></tr></table>"#).into_bytes(),
        ),
        ("span.docx", docx(&format!("<w:tbl><w:tr>{grid_span}{grid_span}</w:tr></w:tbl>"))),
        (
            "merge.xlsx",
            sheet(
                r#"<row r="1"><c r="A1"><v>1</v></c></row>"#,
                r#"<mergeCell ref="A1:XFD1048576"/>"#,
            ),
        ),
    ];
    for (name, bytes) in cases {
        match convert(name, &bytes) {
            Ok(document) => {
                assert!(!document.tables.is_empty(), "{name} lost its table");
                assert_bounded(name, &document);
            }
            // A budget's refusal is an answer; a panic or an abort is not.
            Err(PipelineError::Limit(_)) => {}
            Err(error) => panic!("{name}: {error}"),
        }
    }
}

#[test]
fn a_count_of_spaces_is_not_taken_at_its_word() {
    let text = format!(r#"<text:p>a<text:s text:c="{HUGE}"/>b</text:p>"#);
    let document = convert("space.odt", &odf("text", &text)).expect("a paragraph");
    let words = &document.texts[0].text;
    assert!(words.starts_with('a') && words.ends_with('b'), "{words:?}");
    assert!(words.len() <= 200, "{} characters", words.len());
}

#[test]
fn a_cell_reference_past_the_sheet_names_no_cell() {
    let bytes = sheet(
        r#"<row r="1"><c r="A1"><v>1</v></c><c r="ZZZZZZZZZZZZZZZZ9999999999999999999999"><v>2</v></c></row>"#,
        r#"<mergeCell ref="A1:ZZZZZZZZZZZZZZZZ18446744073709551615"/>"#,
    );
    let document = convert("reference.xlsx", &bytes).expect("a sheet");
    assert_bounded("reference.xlsx", &document);
}

/// A merge down a whole column is ordinary styling: the sheet is read, not refused.
#[test]
fn a_merge_of_a_whole_column_is_cut_to_the_sheets_used_rows() {
    let bytes = sheet(
        r#"<row r="1"><c r="A1"><v>1</v></c><c r="B1"><v>2</v></c></row><row r="2"><c r="B2"><v>3</v></c></row>"#,
        r#"<mergeCell ref="A1:A1048576"/>"#,
    );
    let document = convert("column.xlsx", &bytes).expect("a sheet");
    let table = &document.tables[0].data;
    assert_eq!((table.num_rows, table.num_cols), (2, 2));
    assert_eq!(table.table_cells[0].row_span, 2);
}

/// Brackets and parentheses that close nothing, and an ampersand that names nothing,
/// are words: looking for their end must not read the line once for each.
#[test]
fn unclosed_marks_cost_one_pass() {
    for (name, unit) in [
        ("bracket.md", "["),
        ("link.md", "[a]("),
        ("image.md", "![a]("),
        ("amp.html", "&"),
    ] {
        let text = unit.repeat(200_000);
        convert(name, text.as_bytes()).unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}

/// Ten forms that each draw the next ten times: the depth limit alone allows a
/// hundred million walks.
#[test]
fn a_page_of_forms_within_forms_ends() {
    let mut pdf = String::from(
        "%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n\
         3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]/Contents 4 0 R/Resources<</XObject<</N 6 0 R>>>>>>endobj\n\
         4 0 obj<</Length 5>>stream\n/N Do\nendstream endobj\n",
    );
    let content = "/N Do ".repeat(10);
    for number in 6..20 {
        pdf.push_str(&format!(
            "{number} 0 obj<</Type/XObject/Subtype/Form/BBox[0 0 9 9]/Resources<</XObject<</N {} 0 R>>>>/Length {}>>stream\n{content}\nendstream endobj\n",
            number + 1,
            content.len()
        ));
    }
    pdf.push_str("trailer<</Root 1 0 R>>\n");
    convert("forms.pdf", pdf.as_bytes()).expect("a page");
}
