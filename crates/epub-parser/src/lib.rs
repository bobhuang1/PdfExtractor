//! Reading an EPUB book into the flow document model.
//!
//! An EPUB is a ZIP package around a book, and the format says where everything
//! is rather than implying it: `META-INF/container.xml` names the package
//! document (the OPF), the OPF's manifest names every part with its media type,
//! and its spine names the reading order. That order is what this reader
//! follows — never a directory listing and never a name sort, so a book whose
//! parts are saved out of order still reads as the book.
//!
//! A spine document is XHTML. Rather than parse it twice, the chapter's pictures
//! are resolved here — a relative `src` is looked up in the manifest and read
//! from the package — and written inline as the `data:` URI the flow readers
//! already carry, and the chapter is then handed to the HTML reader. The book
//! comes back as the blocks that reader produces, one chapter after another.
//!
//! What is not read: the book's navigation document as a table of contents (its
//! headings are read as the chapters they stand in), the spine's `linear="no"`
//! flag (auxiliary content is still content and still appears in spine order),
//! and CSS, fonts and media other than pictures — none of them is text or a
//! picture the document model can hold.

use anyhow::{bail, Context, Result};
use pdfextractor_limits::{Limits, Package};
use pdfextractor_text_parser::{flow_units, Block, TextDocument};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use std::collections::HashMap;

/// The media type an EPUB book is published under.
pub const MIMETYPE: &str = "application/epub+zip";

/// The container part every EPUB names its package document in.
const CONTAINER: &str = "META-INF/container.xml";

/// A part the package document's manifest names.
struct ManifestItem {
    /// The entry's name in the ZIP, with the manifest's href resolved against
    /// the package document's own directory.
    path: String,
    media_type: String,
}

/// What the OPF says about the book: its title, its parts and its order.
struct Book {
    title: Option<String>,
    manifest: HashMap<String, ManifestItem>,
    /// The manifest ids the spine names, in reading order.
    spine: Vec<String>,
}

/// Read an EPUB book as the blocks a flow document is made of.
///
/// The publisher's title becomes the document's `title` when no chapter states
/// one of its own; a chapter's own heading is never overwritten.
pub fn read(data: &[u8], limits: &Limits) -> Result<TextDocument> {
    limits.check_input(data.len())?;
    let mut package = Package::new(data, limits).context("the EPUB is not a ZIP package")?;
    package.gate()?;

    let container = package
        .read_name(CONTAINER)
        .context("the EPUB has no META-INF/container.xml")?;
    let opf_path = rootfile(&container)?;
    let opf = package
        .read_name(&opf_path)
        .with_context(|| format!("the EPUB names {opf_path} as its package document"))?;
    let book = package_document(&opf, &opf_path)?;

    // The manifest by the entry name a chapter or a picture resolves to, so a
    // spine item and an `img src` are both looked up by where they actually are.
    let mut media_types: HashMap<String, String> = HashMap::new();
    for item in book.manifest.values() {
        media_types.insert(item.path.clone(), item.media_type.clone());
    }

    let mut items: Vec<Block> = Vec::new();
    // The book's cost against the flow budget, chapter after chapter: a table
    // costs its cells, so a book of many small tables is priced by what it
    // holds rather than by the few blocks those tables become.
    let mut units = 0usize;
    let mut chapters = 0usize;
    for id in &book.spine {
        let Some(item) = book.manifest.get(id) else {
            continue;
        };
        if !is_chapter(&item.media_type) {
            continue;
        }
        let Some(bytes) = package.read_name(&item.path) else {
            // A part that is there and was not read is one the package budget
            // refused: the rest of the book would come back as though it were
            // the whole of it. Only a part the book does not have is skipped.
            if package.entries().iter().any(|(name, _)| *name == item.path) {
                bail!(
                    "the chapter {} could not be read within the package's budget",
                    item.path
                );
            }
            tracing::warn!(
                "{}: the spine names a part the book does not have",
                item.path
            );
            continue;
        };
        chapters += 1;
        let xhtml = pdfextractor_text_parser::decode(&bytes);
        let chapter_dir = item
            .path
            .rsplit_once('/')
            .map_or("", |(directory, _)| directory);
        let with_pictures = embed_pictures(&xhtml, chapter_dir, &media_types, &mut package);
        let parsed =
            pdfextractor_text_parser::html::parse_with_limits(with_pictures.as_bytes(), limits)
                .with_context(|| format!("reading the spine part {}", item.path))?;
        // Each chapter was priced against the flow budget on its own; the book
        // is the sum of them, and the sum is what the budget sees.
        units += flow_units(&parsed.items);
        limits.check_flow_blocks(units)?;
        items.extend(parsed.items);
    }

    if chapters == 0 {
        bail!("the book's spine names no XHTML chapter");
    }
    // A book whose chapters carry no heading of their own is still a book with
    // a name the package document states; it is the document's title.
    let has_title = items
        .iter()
        .any(|item| matches!(item, Block::Text { label, .. } if label == "title"));
    if !has_title {
        if let Some(title) = book.title {
            items.insert(
                0,
                Block::Text {
                    text: title,
                    label: "title".to_string(),
                    marker: None,
                    level: None,
                    hyperlink: None,
                    quote: false,
                },
            );
            // The title the package states is one more block the book costs.
            limits.check_flow_blocks(units + 1)?;
        }
    }

    Ok(TextDocument {
        items,
        ..Default::default()
    })
}

/// The package document the container names.
fn rootfile(container: &[u8]) -> Result<String> {
    let mut reader = Reader::from_reader(container);
    let mut buffer = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                if local_name(event.name().as_ref()) == "rootfile" {
                    if let Some(path) = attr(&event, "full-path") {
                        if path.is_empty() {
                            bail!("the EPUB's container names an empty package document");
                        }
                        return Ok(path);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => bail!("the EPUB's container.xml is not XML: {error}"),
            _ => {}
        }
        buffer.clear();
    }
    bail!("the EPUB's container.xml names no package document")
}

/// Read the OPF: its title, its manifest and its spine.
fn package_document(opf: &[u8], opf_path: &str) -> Result<Book> {
    let directory = opf_path
        .rsplit_once('/')
        .map_or("", |(directory, _)| directory);
    let mut reader = Reader::from_reader(opf);
    let mut buffer = Vec::new();
    let mut book = Book {
        title: None,
        manifest: HashMap::new(),
        spine: Vec::new(),
    };
    let mut in_metadata = false;
    let mut in_title = false;
    let mut title = String::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) => match local_name(event.name().as_ref()) {
                "metadata" => in_metadata = true,
                "title" if in_metadata => {
                    in_title = true;
                    title.clear();
                }
                "item" => add_manifest_item(&mut book, &event, directory),
                "itemref" => {
                    if let Some(id) = attr(&event, "idref") {
                        book.spine.push(id);
                    }
                }
                _ => {}
            },
            Ok(Event::Empty(event)) => match local_name(event.name().as_ref()) {
                "item" => add_manifest_item(&mut book, &event, directory),
                "itemref" => {
                    if let Some(id) = attr(&event, "idref") {
                        book.spine.push(id);
                    }
                }
                _ => {}
            },
            Ok(Event::End(event)) => match local_name(event.name().as_ref()) {
                "metadata" => in_metadata = false,
                "title" if in_title => {
                    in_title = false;
                    let words = title.trim();
                    if !words.is_empty() && book.title.is_none() {
                        book.title = Some(words.to_string());
                    }
                }
                _ => {}
            },
            Ok(Event::Text(event)) => {
                if in_title {
                    title.push_str(&event.xml_content(XmlVersion::Implicit1_0));
                }
            }
            Ok(Event::GeneralRef(reference)) => {
                if in_title {
                    pdfextractor_limits::push_reference(&mut title, &reference);
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => bail!("the package document {opf_path} is not XML: {error}"),
            _ => {}
        }
        buffer.clear();
    }
    if book.manifest.is_empty() {
        bail!("the package document {opf_path} names no parts");
    }
    if book.spine.is_empty() {
        bail!("the package document {opf_path} names no reading order");
    }
    Ok(book)
}

/// One `<item>` of the manifest, its href resolved against the package
/// document's directory.
fn add_manifest_item(book: &mut Book, event: &BytesStart, directory: &str) {
    let (Some(id), Some(href), Some(media_type)) = (
        attr(event, "id"),
        attr(event, "href"),
        attr(event, "media-type"),
    ) else {
        return;
    };
    let Some(path) = resolve(directory, &href) else {
        return;
    };
    book.manifest.insert(id, ManifestItem { path, media_type });
}

/// Whether a manifest media type is a spine document this reads.
fn is_chapter(media_type: &str) -> bool {
    let media_type = media_type.trim().to_ascii_lowercase();
    media_type == "application/xhtml+xml" || media_type == "text/html"
}

/// Write each picture a chapter names into the chapter as the `data:` URI the
/// flow readers carry.
///
/// A reference is resolved relative to the chapter's own directory, looked up in
/// the manifest for its media type, and read from the package. Anything that
/// cannot be resolved — a remote URL, a `data:` URI already carried, a part the
/// book does not have — is left exactly as written, so the chapter reads as it
/// always did rather than losing the picture silently.
fn embed_pictures(
    xhtml: &str,
    chapter_dir: &str,
    media_types: &HashMap<String, String>,
    package: &mut Package<'_>,
) -> String {
    let mut out = String::with_capacity(xhtml.len());
    let mut cursor = 0;
    while let Some(tag_start) = next_element(&xhtml[cursor..], &["img", "image"]) {
        let tag_start = cursor + tag_start;
        out.push_str(&xhtml[cursor..tag_start]);
        let Some(end) = xhtml[tag_start..].find('>') else {
            break;
        };
        let tag_end = tag_start + end + 1;
        let tag = &xhtml[tag_start..tag_end];
        let rewritten = ["src", "xlink:href", "href"]
            .iter()
            .find_map(|attribute| {
                rewrite_attribute(tag, attribute, chapter_dir, media_types, package)
            })
            .unwrap_or_else(|| tag.to_string());
        out.push_str(&rewritten);
        cursor = tag_end;
    }
    out.push_str(&xhtml[cursor..]);
    out
}

/// The start of the next `<img` or `<image` element in `source`, if any.
///
/// One pass over the tags, whatever they are: looking for each name on its own
/// would read to the end of the chapter for the one that is not there, once per
/// picture.
fn next_element(source: &str, names: &[&str]) -> Option<usize> {
    source.match_indices('<').map(|(at, _)| at).find(|at| {
        names.iter().any(|name| {
            source[at + 1..].strip_prefix(name).is_some_and(|rest| {
                rest.chars()
                    .next()
                    .is_none_or(|next| next.is_whitespace() || next == '>' || next == '/')
            })
        })
    })
}

/// `tag` with the message of `attribute` replaced by the picture's `data:` URI,
/// when the attribute names a picture the book carries.
fn rewrite_attribute(
    tag: &str,
    attribute: &str,
    chapter_dir: &str,
    media_types: &HashMap<String, String>,
    package: &mut Package<'_>,
) -> Option<String> {
    let mut search = 0;
    while let Some(found) = tag[search..].find(attribute) {
        let start = search + found;
        let boundary = tag[..start]
            .chars()
            .next_back()
            .is_none_or(|before| before.is_whitespace() || before == '<');
        let after_name = &tag[start + attribute.len()..];
        let equals = after_name.trim_start();
        if !boundary || !equals.starts_with('=') {
            search = start + attribute.len();
            continue;
        }
        let value_start = start + attribute.len() + (after_name.len() - equals.len()) + 1;
        let quoted = &tag[value_start..];
        let quote = quoted.chars().next()?;
        if quote != '"' && quote != '\'' {
            return None;
        }
        let value_start = value_start + quote.len_utf8();
        let value_end = value_start + tag[value_start..].find(quote)?;
        let uri = picture_uri(
            &tag[value_start..value_end],
            chapter_dir,
            media_types,
            package,
        )?;
        return Some(format!(
            "{}{}{}{}",
            &tag[..value_start],
            uri,
            quote,
            &tag[value_end + 1..]
        ));
    }
    None
}

/// The `data:` URI of the picture `reference` names, when this package carries
/// it under a media type the document model can hold.
fn picture_uri(
    reference: &str,
    chapter_dir: &str,
    media_types: &HashMap<String, String>,
    package: &mut Package<'_>,
) -> Option<String> {
    // The value is XML, so a file name's `&` is written `&amp;`.
    let reference = quick_xml::escape::unescape(reference).ok()?;
    let path = resolve(chapter_dir, &reference)?;
    let media_type = media_types.get(&path)?;
    let format = pdfextractor_picture_formats::format_for_mime(media_type.trim())?;
    let bytes = package.read_name(&path)?;
    Some(format!(
        "data:{};base64,{}",
        format.mime,
        base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes)
    ))
}

/// Resolve a manifest href or a chapter's reference against `base_dir`.
///
/// A reference is a URI, so its percent escapes are decoded and its query and
/// fragment dropped; `..` may not climb above the package root, and a reference
/// that names no entry of the package (a remote URL, a `data:` URI) is no
/// picture.
fn resolve(base_dir: &str, reference: &str) -> Option<String> {
    let reference = reference.trim();
    if reference.is_empty() || reference.starts_with('#') {
        return None;
    }
    let lowered = reference.to_ascii_lowercase();
    if lowered.starts_with("data:") || reference.contains("://") {
        return None;
    }
    let reference = reference.split(['#', '?']).next()?;
    let decoded = percent_decode(reference)?;
    let mut parts: Vec<&str> = if decoded.starts_with('/') {
        Vec::new()
    } else {
        base_dir
            .split('/')
            .filter(|part| !part.is_empty())
            .collect()
    };
    for segment in decoded.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            segment => parts.push(segment),
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

/// A URI's percent escapes, decoded to the bytes they name.
fn percent_decode(reference: &str) -> Option<String> {
    let bytes = reference.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = reference.get(at + 1..at + 3)?;
            if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            out.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Strip a namespace prefix: `dc:title` -> `title`.
fn local_name(name: &str) -> &str {
    match name.rfind(':') {
        Some(index) => &name[index + 1..],
        None => name,
    }
}

/// The value of an attribute, by its local name.
fn attr(event: &BytesStart, key: &str) -> Option<String> {
    event
        .attributes()
        .flatten()
        .find(|attribute| local_name(attribute.key.as_ref()) == key)
        .and_then(|attribute| {
            attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .ok()
                .map(|value| value.into_owned())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    /// A minimal book: container, package document, two chapters and a picture.
    fn book(opf: &str, chapters: &[(&str, &str)], media: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut zip = zip::ZipWriter::new(Cursor::new(&mut out));
            let stored = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            let container = br#"<?xml version="1.0"?>
                <container xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
                  <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
                </container>"#;
            zip.start_file("META-INF/container.xml", stored)
                .expect("container");
            zip.write_all(container).expect("container bytes");
            zip.start_file("OEBPS/content.opf", stored).expect("opf");
            zip.write_all(opf.as_bytes()).expect("opf bytes");
            for (name, text) in chapters {
                zip.start_file(*name, stored).expect("chapter");
                zip.write_all(text.as_bytes()).expect("chapter bytes");
            }
            for (name, bytes) in media {
                zip.start_file(*name, stored).expect("media");
                zip.write_all(bytes).expect("media bytes");
            }
            zip.finish().expect("finish");
        }
        out
    }

    const OPF: &str = r#"<?xml version="1.0"?>
        <package xmlns="http://www.idpf.org/2007/opf" version="3.0">
          <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
            <dc:title>The Test Book</dc:title>
          </metadata>
          <manifest>
            <item id="one" href="chapter1.xhtml" media-type="application/xhtml+xml"/>
            <item id="two" href="text/chapter2.xhtml" media-type="application/xhtml+xml"/>
            <item id="pic" href="images/dot.png" media-type="image/png"/>
          </manifest>
          <spine><itemref idref="two"/><itemref idref="one"/></spine>
        </package>"#;

    const CH1: &str = r#"<html><head><title>One</title></head><body>
        <h1>Chapter One</h1><p>The first chapter.</p>
        <p><img src="images/dot.png" alt="a dot"/></p></body></html>"#;

    const CH2: &str = r#"<html><body><h1>Chapter Two</h1><p>The second chapter.</p></body></html>"#;

    /// One pixel, as a PNG: the bytes are never decoded here, only carried.
    const PNG: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, b'I', b'H', b'D',
        b'R', 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0a, b'I', b'D', b'A', b'T', 0x78, 0x9c, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, b'\xb4', 0x00, 0x00, 0x00, 0x00,
        b'I', b'E', b'N', b'D', b'\xae', b'B', 0x60, b'\x82',
    ];

    #[test]
    fn the_spine_order_is_the_reading_order() {
        let package = book(
            OPF,
            &[
                ("OEBPS/chapter1.xhtml", CH1),
                ("OEBPS/text/chapter2.xhtml", CH2),
            ],
            &[("OEBPS/images/dot.png", PNG)],
        );
        let doc = read(&package, &Limits::default()).expect("a book");
        let headings: Vec<&str> = doc
            .items
            .iter()
            .filter_map(|item| match item {
                Block::Text { text, label, .. }
                    if label == "title" || label == "section_header" =>
                {
                    Some(text.as_str())
                }
                _ => None,
            })
            .collect();
        assert_eq!(headings, ["Chapter Two", "Chapter One"]);
    }

    #[test]
    fn a_chapter_picture_is_carried_as_the_uri_a_flow_document_reads() {
        let package = book(
            OPF,
            &[
                ("OEBPS/chapter1.xhtml", CH1),
                ("OEBPS/text/chapter2.xhtml", CH2),
            ],
            &[("OEBPS/images/dot.png", PNG)],
        );
        let doc = read(&package, &Limits::default()).expect("a book");
        let source = doc
            .items
            .iter()
            .find_map(|item| match item {
                Block::Picture { source, .. } => Some(source.clone()),
                _ => None,
            })
            .expect("the chapter's picture");
        assert!(source.starts_with("data:image/png;base64,"), "{source}");
        let payload = source
            .split_once(";base64,")
            .map(|(_, payload)| payload)
            .expect("a base64 payload");
        let decoded = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, payload)
            .expect("the payload decodes");
        assert_eq!(decoded, PNG, "the picture's own bytes were not carried");
    }

    #[test]
    fn a_title_the_chapters_do_not_state_is_the_packages() {
        let chapter = r#"<html><body><p>No heading here.</p></body></html>"#;
        let package = book(OPF, &[("OEBPS/chapter1.xhtml", chapter)], &[]);
        let doc = read(&package, &Limits::default()).expect("a book");
        match &doc.items[0] {
            Block::Text { text, label, .. } => {
                assert_eq!(text, "The Test Book");
                assert_eq!(label, "title");
            }
            other => panic!("the title is not first: {other:?}"),
        }
    }

    #[test]
    fn a_books_tables_cost_their_cells_against_the_flow_budget() {
        // Three chapters of one two-by-two table each: three blocks, twelve
        // cells. A budget charged only the blocks would let the book through,
        // because three blocks fit in six.
        let chapter = r#"<html><body><table>
            <tr><td>a</td><td>b</td></tr>
            <tr><td>c</td><td>d</td></tr>
        </table></body></html>"#;
        let manifest: String = (1..=3)
            .map(|n| {
                format!(
                    "<item id=\"c{n}\" href=\"chapter{n}.xhtml\" media-type=\"application/xhtml+xml\"/>\n"
                )
            })
            .collect();
        let spine: String = (1..=3)
            .map(|n| format!("<itemref idref=\"c{n}\"/>\n"))
            .collect();
        let opf = format!(
            r#"<?xml version="1.0"?>
            <package xmlns="http://www.idpf.org/2007/opf" version="3.0">
              <manifest>
                {manifest}
              </manifest>
              <spine>{spine}</spine>
            </package>"#
        );
        let package = book(
            opf.as_str(),
            &[
                ("OEBPS/chapter1.xhtml", chapter),
                ("OEBPS/chapter2.xhtml", chapter),
                ("OEBPS/chapter3.xhtml", chapter),
            ],
            &[],
        );
        let limits = Limits {
            max_flow_blocks: 6,
            ..Limits::default()
        };
        let error = read(&package, &limits).expect_err("a book over its flow budget");
        // The second chapter is where the running total passes: its two tables
        // hold eight cells between them and only two blocks.
        assert!(
            error.to_string().contains("8 blocks"),
            "the book's cells were not counted: {error}"
        );
    }

    #[test]
    fn a_book_whose_spine_names_no_chapter_is_refused() {
        let opf = OPF.replace("application/xhtml+xml", "text/plain");
        let package = book(opf.as_str(), &[("OEBPS/chapter1.xhtml", CH1)], &[]);
        let error = read(&package, &Limits::default()).expect_err("a book with no chapter");
        assert!(error.to_string().contains("no XHTML chapter"), "{error}");
    }

    #[test]
    fn a_reference_outside_the_package_is_not_read() {
        let chapter =
            r#"<html><body><h1>One</h1><p><img src="../../etc/passwd"/></p></body></html>"#;
        let package = book(OPF, &[("OEBPS/chapter1.xhtml", chapter)], &[]);
        let doc = read(&package, &Limits::default()).expect("a book");
        // The chapter still names the reference — the HTML reader records what
        // the page wrote — but nothing was read from the package for it, so it
        // carries no bytes and the pipeline leaves it as the words it is.
        assert!(
            !doc.items.iter().any(|item| matches!(
                item,
                Block::Picture { source, .. } if source.starts_with("data:")
            )),
            "a reference climbing out of the package was read"
        );
    }

    #[test]
    fn a_manifest_href_is_resolved_against_the_package_documents_directory() {
        assert_eq!(
            resolve("OEBPS/text", "../images/a%20b.png").as_deref(),
            Some("OEBPS/images/a b.png")
        );
        assert_eq!(resolve("OEBPS", "../up.png").as_deref(), Some("up.png"));
        assert_eq!(resolve("OEBPS", "../../up.png"), None);
        assert_eq!(resolve("OEBPS", "https://example.com/a.png"), None);
        assert_eq!(resolve("OEBPS", "data:image/png;base64,AAAA"), None);
        assert_eq!(
            resolve("OEBPS", "chapter.xhtml#part"),
            Some("OEBPS/chapter.xhtml".to_string())
        );
    }
}
