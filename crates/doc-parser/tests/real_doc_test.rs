//! Regression tests against real legacy `.doc` files (Apache POI test data).
//!
//! See `test-data/real/README.md` for provenance. These documents are OLE
//! compound files, so they exercise the container reader, the piece table and
//! the character-stream control codes at once.

use pdfextractor_doc_parser::{DocDocument, DocItem};
use pdfextractor_limits::Limits;
use std::path::PathBuf;
use std::time::Duration;

fn real(name: &str) -> Vec<u8> {
    let path = PathBuf::from("../../test-data/real").join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("missing corpus file {}: {e}", path.display()))
}

fn parse(name: &str) -> DocDocument {
    DocDocument::parse_bytes(&real(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn body_text(doc: &DocDocument) -> String {
    doc.items
        .iter()
        .filter_map(|i| match i {
            DocItem::Text { text, .. } => Some(text.as_str()),
            DocItem::Picture { .. } | DocItem::Table { .. } => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn pictures(doc: &DocDocument) -> usize {
    doc.items
        .iter()
        .filter(|i| matches!(i, DocItem::Picture { .. }))
        .count()
}

/// A budget is checked before the container is opened, so a file over it is
/// refused by name rather than walked.
#[test]
fn a_custom_input_budget_is_enforced() {
    let data = real("equation.doc");
    let budget = Limits {
        max_input_bytes: 8,
        ..Limits::default()
    };
    let error = DocDocument::parse_bytes_with_limits(&data, budget)
        .expect_err("the file is longer than eight bytes");
    assert!(error.to_string().contains("limit is 8 bytes"), "{error}");
}

/// The walk is timed, so a spent deadline refuses the document before its words
/// are read.
#[test]
fn a_spent_deadline_is_enforced() {
    let data = real("equation.doc");
    let budget = Limits {
        timeout: Duration::ZERO,
        ..Limits::default()
    };
    let error =
        DocDocument::parse_bytes_with_limits(&data, budget).expect_err("the deadline is spent");
    assert!(error.to_string().contains("timed out"), "{error}");
}

/// The blocks the document produces are held to the budget, so a caller that
/// lowers it is not handed more than it asked for.
#[test]
fn a_custom_block_budget_is_enforced() {
    let data = real("two_images.doc");
    let budget = Limits {
        max_flow_blocks: 0,
        ..Limits::default()
    };
    let error =
        DocDocument::parse_bytes_with_limits(&data, budget).expect_err("the document has blocks");
    assert!(error.to_string().contains("limit is 0"), "{error}");
}

/// Every fixture must open: the container, the Fib and the piece table all have
/// to agree before a single character is read.
#[test]
fn every_fixture_opens() {
    for name in [
        "equation.doc",
        "two_images.doc",
        "testPictures.doc",
        "FloatingPictures.doc",
    ] {
        let doc = parse(name);
        assert!(
            !doc.items.is_empty(),
            "{name}: parsed but produced no blocks"
        );
    }
}

/// `equation.doc` holds exactly one thing: an embedded OLE object wrapped in a
/// field. The instruction text (`EMBED opendocument.MathDocument.1`) is not part
/// of the document, and only the picture placeholder should remain.
#[test]
fn an_embedded_object_leaves_no_field_instruction_text() {
    let doc = parse("equation.doc");
    let text = body_text(&doc);
    assert!(
        text.is_empty(),
        "field instruction leaked into the text: {text:?}"
    );
    assert!(
        !text.contains("EMBED") && !text.contains("MathDocument"),
        "field instruction leaked: {text:?}"
    );
    assert_eq!(
        pictures(&doc),
        1,
        "the embedded object should be one picture"
    );
}

/// Two inline images, each with its own caption.
#[test]
fn two_images_are_reported_alongside_their_captions() {
    let doc = parse("two_images.doc");
    let text = body_text(&doc);
    assert!(text.contains("the jpg file"), "caption lost: {text:?}");
    assert!(text.contains("the png file"), "caption lost: {text:?}");
    assert_eq!(pictures(&doc), 2, "expected two pictures: {text:?}");
}

/// The pictures fixture mixes captions, a `SHAPE` field and a page break. The
/// field's instruction must be dropped while every caption survives.
#[test]
fn pictures_doc_keeps_captions_and_drops_field_instructions() {
    let doc = parse("testPictures.doc");
    let text = body_text(&doc);
    for caption in ["Sunset:", "Winter:", "Auto shape picture:", "Dino.wmf:"] {
        assert!(text.contains(caption), "caption {caption:?} lost: {text:?}");
    }
    assert!(
        !text.contains("MERGEFORMAT") && !text.contains("SHAPE"),
        "a field instruction leaked: {text:?}"
    );
    assert!(
        pictures(&doc) >= 8,
        "expected the picture placeholders, got {}: {text:?}",
        pictures(&doc)
    );
}

/// A styles-and-fonts listing: plain prose in a single stream.
#[test]
fn floating_pictures_doc_reads_its_prose() {
    let doc = parse("FloatingPictures.doc");
    let text = body_text(&doc);
    assert!(text.contains("Heading 1"), "heading text lost: {text:?}");
    assert!(text.contains("Arial, 8pt"), "styled run lost: {text:?}");
    assert!(
        text.len() > 1000,
        "expected a long document, got {} chars",
        text.len()
    );
}

fn furniture_text(doc: &DocDocument) -> String {
    doc.furniture
        .iter()
        .filter_map(|i| match i {
            DocItem::Text { text, .. } => Some(text.as_str()),
            DocItem::Picture { .. } | DocItem::Table { .. } => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn footnote_text(doc: &DocDocument) -> String {
    doc.items
        .iter()
        .filter_map(|i| match i {
            DocItem::Text { text, label, .. } if label == "footnote" => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A headline the document makes by its formatting alone: every run of
/// `Outlook` is bold and set at 16 pt over the 12 pt body around it, and no
/// style names a heading — so the character properties (`CHPX`), read over the
/// piece table, are what raise it, and a reading that does not read them
/// leaves it flat as prose.
#[test]
fn a_headline_in_formatting_is_a_heading() {
    let path = PathBuf::from("../../test-data/headline_in_formatting.doc");
    let data = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let doc = DocDocument::parse_bytes(&data).expect("the formatted-headline fixture");
    let labelled = |words: &str, label: &str| {
        assert!(
            doc.items.iter().any(
                |item| matches!(item, DocItem::Text { text, label: actual, .. }
                    if text == words && actual == label)
            ),
            "no {label} saying {words:?}: {:?}",
            body_text(&doc)
        );
    };
    labelled("Outlook", "section_header");
    labelled(
        "The quarter closed ahead of plan: revenue held flat while costs fell.",
        "paragraph",
    );
    labelled("Supply stayed tight through the quarter.", "paragraph");
    // The formatting the character properties (`CHPX`) state, read over the
    // piece table: the headline bold at 16 pt over the 12 pt body, and the
    // bold body line at the body's own size, so it stays prose.
    let format = |words: &str| -> pdfextractor_doc_parser::DocFormat {
        doc.items
            .iter()
            .find_map(|item| match item {
                DocItem::Text {
                    text, formatting, ..
                } if text == words => Some(*formatting),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no text saying {words:?}"))
    };
    assert_eq!(
        format("Outlook"),
        pdfextractor_doc_parser::DocFormat {
            bold: true,
            italic: false,
            size: Some(16.0),
        }
    );
    assert_eq!(
        format("Directions held."),
        pdfextractor_doc_parser::DocFormat {
            bold: true,
            italic: false,
            size: Some(12.0),
        }
    );
    assert_eq!(
        format("Supply stayed tight through the quarter."),
        pdfextractor_doc_parser::DocFormat {
            bold: false,
            italic: false,
            size: Some(12.0),
        }
    );
}

/// Headers, footers and comments are separate subdocuments of the character
/// stream, so nothing in the body points at them and they used to vanish
/// silently. `FloatingPictures.doc` is the fixture that has them (bug 47).
#[test]
fn headers_footers_and_comments_come_out() {
    let doc = parse("FloatingPictures.doc");
    let furniture = furniture_text(&doc);
    assert!(
        furniture.contains("This is plain text in the header"),
        "header lost: {furniture:?}"
    );
    assert!(
        furniture.contains("This is plain text in the footer"),
        "footer lost: {furniture:?}"
    );
    // A field prints its result, which is what the document stores - not a
    // re-evaluation of it. `FILENAME` is stored as the name the file had.
    assert!(
        furniture.contains("Office Open XML sample.doc"),
        "the FILENAME field's result was lost: {furniture:?}"
    );
    assert!(
        !furniture.contains("FILENAME") && !furniture.contains("AUTHOR"),
        "a field instruction leaked into the header: {furniture:?}"
    );

    let comments = footnote_text(&doc);
    assert!(
        comments.contains("This is a comment."),
        "the comment was lost: {comments:?}"
    );
}

/// A document without headers or comments must report neither: the extraction
/// is driven by the Fib's own counts, not by a guess at the stream.
#[test]
fn a_document_without_headers_reports_no_furniture() {
    for name in ["equation.doc", "two_images.doc", "testPictures.doc"] {
        let doc = parse(name);
        assert!(
            doc.furniture.is_empty(),
            "{name} grew furniture: {:?}",
            furniture_text(&doc)
        );
        assert!(
            footnote_text(&doc).is_empty(),
            "{name} grew a comment: {:?}",
            footnote_text(&doc)
        );
    }
}

/// A file that is not a compound document must fail clearly, not panic.
#[test]
fn a_non_doc_file_is_rejected() {
    let bytes =
        std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test-data/hello.pdf"))
            .expect("hello.pdf");
    let err = DocDocument::parse_bytes(&bytes).unwrap_err();
    assert!(
        err.to_string().contains("OLE compound file"),
        "unexpected error: {err}"
    );
}

/// A legacy `.doc` picture is the OfficeArt blip its character names, not a
/// placeholder, and the scan finds the blips in order: the pair's one JPEG,
/// and the two-picture fixture's JPEG and then PNG.
#[test]
fn a_legacy_picture_carries_its_own_bytes_and_media_type() {
    fn pictures(name: &str) -> Vec<pdfextractor_doc_parser::DocImage> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../test-data")
            .join(name);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let doc = DocDocument::parse_bytes(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        doc.items
            .into_iter()
            .filter_map(|item| match item {
                DocItem::Picture { image } => image,
                _ => None,
            })
            .collect()
    }

    let pair = pictures("legacy_brief.doc");
    assert_eq!(pair.len(), 1, "the pair has one picture");
    let image = &pair[0];
    assert_eq!(image.mime, "image/jpeg", "the pair's picture is a JPEG");
    assert!(
        image.data.len() > 100,
        "the blip is {} bytes",
        image.data.len()
    );
    assert!(
        image.data.starts_with(&[0xFF, 0xD8]),
        "a JPEG's own signature"
    );

    let two = pictures("two_pictures.doc");
    assert_eq!(two.len(), 2, "the fixture has two pictures");
    let (first, second) = (&two[0], &two[1]);
    assert_eq!(first.mime, "image/jpeg", "the first picture is a JPEG");
    assert_eq!(second.mime, "image/png", "the second picture is a PNG");
    assert!(
        first.data.starts_with(&[0xFF, 0xD8]),
        "the first picture keeps a JPEG's own signature"
    );
    assert!(
        second.data.starts_with(b"\x89PNG\r\n\x1a\n"),
        "the second picture keeps a PNG's own signature"
    );
    assert!(
        first.data.len() > 100 && second.data.len() > 100,
        "the blips are {} and {} bytes",
        first.data.len(),
        second.data.len()
    );
}

/// Every picture the reference has is here with an image: rasters, metafiles, the
/// pictures that float, and the shapes Word draws from their records.
#[test]
fn every_picture_has_an_image() {
    for (name, expected) in [
        ("equation.doc", 1),
        ("FloatingPictures.doc", 20),
        ("testPictures.doc", 8),
        ("two_images.doc", 2),
    ] {
        let doc = parse(name);
        let drawn = doc
            .items
            .iter()
            .filter(|item| matches!(item, DocItem::Picture { image: Some(_) }))
            .count();
        assert_eq!((drawn, pictures(&doc)), (expected, expected), "{name}");
    }
}

/// The images of a document Word drew, from `test-data`.
fn drawings(name: &str) -> Vec<image::RgbaImage> {
    parse_fixture(name)
        .items
        .iter()
        .filter_map(|item| match item {
            DocItem::Picture { image } => Some(image.as_ref().expect("a drawn shape")),
            _ => None,
        })
        .map(|image| {
            image::load_from_memory(&image.data)
                .expect("a PNG")
                .to_rgba8()
        })
        .collect()
}

/// `word_shapes.doc` holds one of every autoshape Word 97-2003 offers.
#[test]
fn every_autoshape_word_offers_is_drawn() {
    assert_eq!(drawings("word_shapes.doc").len(), 137);
}

/// `word_shape_variants.doc` holds shapes turned, mirrored and adjusted, freeforms,
/// connectors and a group, the last drawn first.
#[test]
fn shapes_are_turned_mirrored_and_joined_as_word_shows_them() {
    let drawings = drawings("word_shape_variants.doc");
    assert_eq!(drawings.len(), 18);
    const BLUE: [u8; 4] = [68, 114, 196, 255];
    // How much of a row, counted from the top in hundredths, is the fill.
    let filled = |index: usize, share: u32| {
        let image: &image::RgbaImage = &drawings[index];
        let y = image.height() * share / 100;
        (0..image.width())
            .filter(|x| image.get_pixel(*x, y).0 == BLUE)
            .count()
    };
    // A right arrow turned a quarter points down; mirrored as well, it points up.
    assert!(drawings[16].height() > drawings[16].width());
    assert!(filled(16, 80) > filled(16, 20), "down");
    assert!(filled(11, 20) > filled(11, 80), "up");
    // A closed freeform is filled and an open one is a line.
    assert!(filled(5, 50) > 40, "closed");
    assert!((0..100).all(|share| filled(4, share) == 0), "open");
    // A line drawn from bottom left to top right climbs.
    let line = &drawings[1];
    let (right, bottom) = (line.width() - 8, line.height() - 6);
    let dark = |x: u32, y: u32| (0..6).any(|dy| line.get_pixel(x, y + dy).0[0] < 128);
    assert!(dark(right, 0) && dark(7, bottom), "the line climbs");
    assert!(!dark(7, 0) && !dark(right, bottom));
}

/// `word_shape_words.doc` holds words in shapes and in a plain text box, and two
/// WordArts. The words are the document's where the shape is anchored, and are painted
/// in the shape; the plain box is its words alone.
#[test]
fn the_words_of_shapes_are_read_and_painted() {
    let doc = parse_fixture("word_shape_words.doc");
    let texts: Vec<&str> = doc
        .items
        .iter()
        .filter_map(|item| match item {
            DocItem::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        texts,
        [
            "Before the shapes.",
            "Rectangle with words that wrap onto a second line",
            "Oval centred",
            "Go this way",
            "First paragraph",
            "Second, right",
            "Star",
            "A callout says something",
            "A plain text box",
            "with two paragraphs",
            "On a cube",
            "Turned",
            "After the shapes.",
        ]
    );

    let drawings = drawings("word_shape_words.doc");
    assert_eq!(drawings.len(), 10, "eight shapes and two WordArts");
    // The oval's words are red on its green, and the arrow's are white.
    let near = |image: &image::RgbaImage, color: [u8; 3]| {
        let close = |pixel: &&image::Rgba<u8>| {
            (0..3).all(|channel| pixel.0[channel].abs_diff(color[channel]) < 60)
        };
        image.pixels().filter(close).count()
    };
    assert!(near(&drawings[1], [192, 0, 0]) > 50, "the oval's words");
    let arrow = &drawings[2];
    let middle = |x: u32| arrow.get_pixel(x, arrow.height() / 2).0;
    let row = 40..arrow.width() - 40;
    assert!(
        row.clone().any(|x| middle(x) != [68, 114, 196, 255]),
        "the arrow's words"
    );
    // Word paints a cube's top lighter than its front, and its side darker.
    let cube = &drawings[6];
    let (width, height) = cube.dimensions();
    let red = |x: u32, y: u32| cube.get_pixel(x, y).0[0];
    let front = red(10, height - 10);
    assert!(red(width / 2, 10) > front, "the top");
    assert!(red(width - 8, height / 2) < front, "the side");
}

fn parse_fixture(name: &str) -> DocDocument {
    let path = PathBuf::from("../../test-data").join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocDocument::parse_bytes(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// `word_header_boxes.doc` has a text box in each header and footer, one in the body,
/// and running heads beside them. The header's drawing comes before the body's in it.
#[test]
fn text_boxes_in_headers_are_read() {
    let doc = parse_fixture("word_header_boxes.doc");
    let read = |items: &[DocItem]| -> Vec<String> {
        let text = |item: &DocItem| match item {
            DocItem::Text { text, .. } => text.clone(),
            DocItem::Picture { image } => format!("picture {}", image.is_some()),
            DocItem::Table { .. } => "table".to_string(),
        };
        items.iter().map(text).collect()
    };
    assert_eq!(
        read(&doc.items),
        [
            "The body of the first section.",
            "picture true",
            "A box in the body",
            "The body of the second section.",
        ]
    );
    assert_eq!(
        read(&doc.furniture),
        [
            "First running head",
            "picture true",
            "Case number 4471",
            "Sealed copy",
            "Foot of the page",
            "picture true",
            "Draft of March",
            "Second running head",
            "Appendix B",
        ]
    );
}

/// `word_wordart.doc` holds a WordArt of each of the 40 types, from 136 to 175.
#[test]
fn wordart_is_bent_as_its_type_says() {
    let drawings = drawings("word_wordart.doc");
    assert_eq!(drawings.len(), 40);
    // How far down the picture, of its height, the ink starts in a share of its width.
    let top = |kind: usize, share: f64| {
        let image = &drawings[kind - 136];
        let (width, height) = image.dimensions();
        let from = (f64::from(width) * share) as u32;
        let columns = from..(from + width / 6).min(width);
        let inked = |y: &u32| {
            columns
                .clone()
                .any(|x| image.get_pixel(x, *y).0[2] > 150 && image.get_pixel(x, *y).0[0] < 120)
        };
        f64::from((0..height).find(inked).unwrap_or(height)) / f64::from(height)
    };
    assert!(top(136, 0.0) < 0.05 && top(136, 0.8) < 0.05, "level");
    assert!(top(138, 0.0) > top(138, 0.5) + 0.2, "a peak in the middle");
    assert!(top(172, 0.0) > top(172, 0.8) + 0.2, "climbing");
    assert!(top(173, 0.8) > top(173, 0.0) + 0.2, "falling");
    // Letters on an arch reach out of the shape's frame.
    assert!(drawings[8].width() > drawings[0].width());
}
