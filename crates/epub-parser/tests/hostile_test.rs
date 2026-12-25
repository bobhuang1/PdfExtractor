//! Books that are legal but awkward, and books written to be expensive.

use pdfextractor_epub_parser::read;
use pdfextractor_limits::Limits;
use pdfextractor_text_parser::Block;
use std::io::{Cursor, Write};
use std::time::{Duration, Instant};

fn book(chapters: &[(&str, &str)], media: &[(&str, &[u8])]) -> Vec<u8> {
    let mut manifest = String::new();
    let mut spine = String::new();
    for (index, (name, _)) in chapters.iter().enumerate() {
        manifest.push_str(&format!(
            r#"<item id="c{index}" href="{name}" media-type="application/xhtml+xml"/>"#
        ));
        spine.push_str(&format!(r#"<itemref idref="c{index}"/>"#));
    }
    for (index, (name, _)) in media.iter().enumerate() {
        let href = name.replace('&', "&amp;");
        manifest.push_str(&format!(
            r#"<item id="m{index}" href="{href}" media-type="image/png"/>"#
        ));
    }
    let opf = format!("<package><manifest>{manifest}</manifest><spine>{spine}</spine></package>");
    let container =
        r#"<container><rootfiles><rootfile full-path="book.opf"/></rootfiles></container>"#;

    let mut out = Vec::new();
    let mut zip = zip::ZipWriter::new(Cursor::new(&mut out));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut add = |name: &str, bytes: &[u8]| {
        zip.start_file(name, stored).expect("entry");
        zip.write_all(bytes).expect("bytes");
    };
    add("META-INF/container.xml", container.as_bytes());
    add("book.opf", opf.as_bytes());
    for (name, text) in chapters {
        add(name, text.as_bytes());
    }
    for (name, bytes) in media {
        add(name, bytes);
    }
    zip.finish().expect("finish");
    out
}

/// A `src` is an attribute of an XML document, so `&` in a file name is written
/// `&amp;` — and names the same picture.
#[test]
fn a_picture_named_with_an_ampersand_is_found() {
    let package = book(
        &[(
            "one.xhtml",
            r#"<html><body><p>Text</p><img src="a&amp;b.png"/></body></html>"#,
        )],
        &[("a&b.png", b"bytes")],
    );
    let doc = read(&package, &Limits::default()).expect("a book");
    let source = doc.items.iter().find_map(|item| match item {
        Block::Picture { source, .. } => Some(source.clone()),
        _ => None,
    });
    assert!(
        source.is_some_and(|source| source.starts_with("data:image/png;base64,")),
        "the picture was not found in the package"
    );
}

/// Finding the next picture must not rescan the rest of the chapter for the
/// element that is not there: a chapter of many `<img>` and no `<image>` would
/// cost its length once per picture.
#[test]
fn a_chapter_of_many_pictures_is_scanned_once() {
    let mut chapter = String::from("<html><body><p>Text</p>");
    for _ in 0..200_000 {
        chapter.push_str(r#"<img src="missing.png"/>"#);
    }
    chapter.push_str("</body></html>");
    let package = book(&[("one.xhtml", &chapter)], &[]);
    let started = Instant::now();
    let _ = read(&package, &Limits::default());
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "took {:?}",
        started.elapsed()
    );
}

/// A chapter the package budget refuses is a book that cannot be read whole,
/// and is refused by name — never returned with the chapter silently missing.
#[test]
fn a_chapter_over_the_package_budget_is_not_dropped_silently() {
    let picture = vec![7u8; 40_000];
    let page = r#"<html><body><p>Text</p><img src="p.png"/><img src="p.png"/></body></html>"#;
    let last = format!(
        "<html><body><p>The last chapter.{}</p></body></html>",
        " word".repeat(1_000)
    );
    let package = book(
        &[("one.xhtml", page), ("two.xhtml", &last)],
        &[("p.png", &picture)],
    );
    let limits = Limits {
        // Enough for the package itself, spent by reading the picture twice.
        max_zip_total_bytes: 82_000,
        ..Limits::default()
    };
    let result = read(&package, &limits);
    let error = result.err().map(|error| format!("{error:#}"));
    assert!(
        error.as_deref().is_some_and(|e| e.contains("two.xhtml")),
        "the book lost its last chapter without saying so: {error:?}"
    );
}
