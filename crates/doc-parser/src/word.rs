//! Legacy Word `.doc` (Word 6/95/97-2003 binary format) text extraction.
//!
//! Unlike `.docx`, a `.doc` is not a package of XML parts: it is an OLE compound
//! file (see [`crate::cfb`]) holding a `WordDocument` stream with a binary
//! `Fib`, plus a `1Table`/`0Table` stream carrying the piece table. The text is
//! read through the *piece table* (`Clx`), which says where each run of
//! characters lives and how it is encoded - 8-bit bytes in the document code
//! page, or UTF-16 - so a document written in either form reads correctly.
//!
//! The character stream is not plain prose. It carries control characters that
//! stand for structure: a paragraph mark (`0x0D`), a table cell mark (`0x07`), a
//! field (`0x13`..`0x15`), an inline picture (`0x01`) and a page break
//! (`0x0C`). Those are resolved into blocks rather than left as raw bytes.
//!
//! A list paragraph's marker is read from its style's name: the fixture's list
//! tables name no style for a level (`PlcfLst`'s `rgistd` are `0x0FFF`), so the
//! bullet or number Word 97 wrote is the style's own (`List Bullet`, `List
//! Number`), and a numbered paragraph counts its place in the list. A
//! `HYPERLINK` field's result is an item of its own with the URL its
//! instruction names.
//!
//! Character properties (`CHPX`) are read over the piece table: a run's bold
//! and its size, from the FKPs `PlcfBteChpx` names. The model has nowhere to
//! hold a face or an italic, so only what it can say is read: a paragraph
//! whose every run is bold and whose words are set above the size the body is
//! written in is a `section_header`, the same shape the DOCX reader reads.
//! A picture is the image its OfficeArt blip carries, and a table is rebuilt
//! from its cell marks
//! rather than from every property. See the crate docs.

use anyhow::{bail, Context, Result};
use pdfextractor_limits::Guard;
use pdfextractor_metafile as metafile;
use std::collections::{HashMap, HashSet};
use std::io::Read;

use crate::cfb::CompoundFile;
use crate::office_art::{self, Drawings, Floating, Inline};
use crate::text_boxes::{self, TextBox};

/// One block of document content, in document order.
#[derive(Debug, Clone, PartialEq)]
pub enum DocItem {
    Text {
        text: String,
        label: String,
        /// Heading depth, when the paragraph's style says it is a heading.
        level: Option<i32>,
        /// The marker a list entry is printed with, when the paragraph is in a
        /// list: a bullet, or `1.`, `2.`, … for a numbered list.
        marker: Option<String>,
        /// The URL the words point at, when they are a `HYPERLINK` field's
        /// result.
        hyperlink: Option<String>,
        /// How the paragraph is set: every run bold and italic, and the size
        /// its words are set in, when the character properties say.
        formatting: DocFormat,
    },
    /// A table rebuilt from its cell marks and its row properties: a cell a
    /// merge covers is left out, its slots held by the spanning cell.
    Table { table: DocTable },
    /// An inline picture: the bytes and media type the OfficeArt records at
    /// its `sprmCPicLocation` hold: a raster, or a metafile played into one.
    Picture {
        /// The picture's own bytes and the media type they are in; `None`
        /// when the records carry none this reads.
        image: Option<DocImage>,
    },
}

/// A picture's own bytes and the media type they are in, from an OfficeArt
/// blip: a PNG or a JPEG as itself, a DIB, or a metafile played into a PNG.
#[derive(Debug, Clone, PartialEq)]
pub struct DocImage {
    pub mime: &'static str,
    pub data: Vec<u8>,
}

/// How a paragraph is set, from its runs' character properties.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DocFormat {
    /// Every run of the paragraph is bold.
    pub bold: bool,
    /// Every run of the paragraph is italic.
    pub italic: bool,
    /// The size the paragraph's words are set in, in points.
    pub size: Option<f64>,
}

/// A table read from a Word table: its grid and the cells that are the table.
#[derive(Debug, Clone, PartialEq)]
pub struct DocTable {
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<DocCell>,
}

/// One cell of a [`DocTable`], at the top-left slot it starts in.
#[derive(Debug, Clone, PartialEq)]
pub struct DocCell {
    pub text: String,
    pub row: usize,
    pub col: usize,
    pub row_span: usize,
    pub col_span: usize,
}

/// A parsed legacy Word document.
#[derive(Debug, Clone)]
pub struct DocDocument {
    /// Page size in points. `.doc` keeps page geometry in its section table,
    /// which this parser does not read, so the Word default is reported.
    pub page_width: f64,
    pub page_height: f64,
    /// Body content, in document order.
    pub items: Vec<DocItem>,
    /// Header and footer content.
    ///
    /// Headers and footers are a separate subdocument in the same character
    /// stream, so nothing in the body points at them and they used to be
    /// dropped entirely (bug 47).
    pub furniture: Vec<DocItem>,
}

impl Default for DocDocument {
    fn default() -> Self {
        Self {
            page_width: 612.0,
            page_height: 792.0,
            items: Vec::new(),
            furniture: Vec::new(),
        }
    }
}

impl DocDocument {
    pub fn parse_file(path: &str) -> anyhow::Result<Self> {
        let data = std::fs::read(path)?;
        Self::parse_bytes(&data)
    }

    pub fn parse_bytes(data: &[u8]) -> Result<Self> {
        Self::parse_bytes_with_limits(data, pdfextractor_limits::Limits::default())
    }

    /// Read a legacy Word document under an explicit input, block and time
    /// budget.
    ///
    /// The budget is checked before the container is opened (its directory can
    /// name streams that are not there), as the character stream is walked, and
    /// once the blocks are known.
    pub fn parse_bytes_with_limits(
        data: &[u8],
        budget: pdfextractor_limits::Limits,
    ) -> Result<Self> {
        let guard = budget.guard();
        guard.check_input(data.len())?;
        guard.check("reading a legacy Word container")?;
        let compound =
            CompoundFile::open(data).context("not a legacy Word (.doc) OLE compound file")?;
        let word = compound
            .stream("WordDocument")
            .context("compound file has no WordDocument stream")?;

        let fib = Fib::parse(&word)?;
        let table = compound
            .stream(fib.table_stream())
            .with_context(|| format!("compound file has no {} stream", fib.table_stream()))?;

        let pieces = piece_table(&table, &fib)?;
        guard.check("reading a legacy Word piece table")?;
        let chars = text_in_range(&word, &pieces, 0, fib.ccp_text, &guard)?;

        // Paragraph properties say what a paragraph *is*: its style (a heading,
        // a title) and, for a table row's last mark, that the row ends here and
        // how wide its cells are. The stylesheet turns a style index into that
        // name, and the PAPX FKPs give every character position its properties.
        let styles = stylesheet(&table, &fib);
        let papx = papx_runs(&word, &table, &fib, &guard)?;
        let chpx = chpx_runs(&word, &table, &fib, &guard)?;

        // The subdocuments that follow the body share its character stream:
        // footnotes (`ccpFtn`), then headers and footers (`ccpHdd`), then the
        // story that holds comments, the endnotes, and the words in the shapes of
        // the body and of the headers. Their lengths are in the Fib.
        let header_start = fib.ccp_text.saturating_add(fib.ccp_ftn);
        let header_end = header_start.saturating_add(fib.ccp_hdd);
        let boxes = header_end
            .saturating_add(fib.ccp_atn)
            .saturating_add(fib.ccp_edn);
        let header_boxes = boxes.saturating_add(fib.ccp_txbx);
        let part = |(fc, lcb): (u32, u32)| {
            table
                .get(fc as usize..(fc as usize).saturating_add(lcb as usize))
                .unwrap_or_default()
        };
        let body_stories = text_boxes::stories(part(fib.boxes), fib.ccp_txbx);
        let header_stories = text_boxes::stories(part(fib.header_boxes), fib.ccp_hdr_txbx);

        // Character properties are keyed by the byte a run is stored at, so the
        // piece table is what turns them into the position a character sits at.
        let end = if !header_stories.is_empty() {
            header_boxes.saturating_add(fib.ccp_hdr_txbx)
        } else if !body_stories.is_empty() {
            header_boxes
        } else {
            header_end
        };
        // A character is a byte or two, so a longer text than the stream is false.
        let end = Some(end as usize).filter(|end| *end <= word.len());
        let end = end.unwrap_or(0).max(chars.len());
        let facts = facts_by_character(&papx, &pieces, end, &guard)?;
        let characters = character_facts_by_position(&chpx, &pieces, end, &guard)?;

        let (mut items, locations) =
            structure_with(&chars, &papx, &facts, &chpx, &characters, &styles, &guard)?;
        let (mut furniture, mut header_locations) = structure_with(
            &text_in_range(&word, &pieces, header_start, header_end, &guard)?,
            &[],
            &[],
            &chpx,
            characters.get(header_start as usize..).unwrap_or_default(),
            &[],
            &guard,
        )?;
        for item in &mut furniture {
            // A running head is one however it is set.
            if let DocItem::Text {
                label, formatting, ..
            } = item
            {
                *label = "paragraph".to_string();
                *formatting = DocFormat::default();
            }
        }
        for place in &mut header_locations {
            // The Data stream's order is the body's: it says nothing of these.
            if *place == Place::Unnamed {
                *place = Place::Data(u32::MAX);
            }
        }
        // A picture's bytes are beside the text, in the Data stream: each
        // picture character's properties name where its own records are, and
        // the OfficeArt record there holds the blip the picture is.
        // A drawing that floats is in the table stream instead.
        let data = compound.stream("Data").unwrap_or_default();
        let fonts = text_boxes::fonts(part(fib.fonts));
        let look = text_boxes::Look {
            papx: &papx,
            chpx: &chpx,
            styles: &styles,
            fonts: &fonts,
        };
        // The words in the shapes, each story by the shape that shows it.
        let words = |stories: Vec<(u32, std::ops::Range<usize>)>, first: u32, length: u32| {
            let mut found = text_boxes::TextBoxes::new();
            let last = first.saturating_add(length);
            if stories.is_empty() || last as usize > end {
                return anyhow::Ok(found);
            }
            let chars = text_in_range(&word, &pieces, first, last, &guard)?;
            for (shape, story) in stories {
                let Some(chars) = chars.get(story.clone()) else {
                    continue;
                };
                let held = first as usize + story.start..first as usize + story.end;
                let (facts, characters) = (&facts[held.clone()], &characters[held]);
                let (mut items, places) =
                    structure_with(chars, &papx, facts, &chpx, characters, &styles, &guard)?;
                // A picture in the line is the box's; a drawing in a box is none.
                if places.iter().all(|place| matches!(place, Place::Data(_))) {
                    let streams = Streams {
                        data: &data,
                        word: &word,
                        drawings: &Drawings::default(),
                    };
                    fill_picture_images(&streams, &places, &mut items, &budget, &guard)?;
                }
                items.retain(|item| !matches!(item, DocItem::Picture { image: None }));
                let markup = text_boxes::markup(chars, facts, characters, &look);
                found.insert(shape, TextBox { items, markup });
            }
            Ok(found)
        };
        for (items, locations, anchors, header, words) in [
            (
                &mut items,
                &locations,
                fib.anchors,
                false,
                words(body_stories, boxes, fib.ccp_txbx)?,
            ),
            (
                &mut furniture,
                &header_locations,
                fib.header_anchors,
                true,
                words(header_stories, header_boxes, fib.ccp_hdr_txbx)?,
            ),
        ] {
            let mut drawings = Drawings::read(part(anchors), part(fib.drawings), header);
            drawings.words = words;
            let streams = Streams {
                data: &data,
                word: &word,
                drawings: &drawings,
            };
            fill_picture_images(&streams, locations, items, &budget, &guard)?;
        }
        if fib.comments > 0 {
            let stories = text_in_range(
                &word,
                &pieces,
                header_end,
                header_end
                    .saturating_add(fib.ccp_atn)
                    .saturating_add(fib.ccp_edn),
                &guard,
            )?;
            for comment in comment_stories(&stories, fib.comments as usize) {
                items.push(DocItem::Text {
                    text: comment,
                    label: "footnote".to_string(),
                    level: None,
                    marker: None,
                    hyperlink: None,
                    formatting: DocFormat::default(),
                });
            }
        }

        guard.check_flow_blocks(items.len() + furniture.len())?;
        Ok(DocDocument {
            items,
            furniture,
            ..Default::default()
        })
    }
}

/// Fill each placeholder picture with the blip its own character names.
///
/// A picture character's `sprmCPicLocation` is the offset of its `PICF` in the
/// Data stream, and the OfficeArt records after it hold the blip the picture
/// is. Two characters that name one location are one picture drawn twice, and
/// both read it — which a walk of the stream in order cannot do: it fills a
/// reused blip once and gives every picture after it the next one's.
///
/// A floating drawing is looked up by its character position instead, and a
/// character that only keeps the place of one in the line is no picture: its item
/// is dropped. A document where no picture names a location falls back to the Data
/// stream's own order, which is what the reader did before it read the locations.
///
/// Any number of characters may name one location — a logo repeated down a
/// document does — so what each location holds is looked for once, and every copy
/// of it is charged to the document's total.
fn fill_picture_images(
    streams: &Streams<'_>,
    locations: &[Place],
    items: &mut Vec<DocItem>,
    limits: &pdfextractor_limits::Limits,
    guard: &Guard<'_>,
) -> pdfextractor_limits::Result<()> {
    let mut copied = limits.document_budget();
    let mut found: HashMap<Place, Content> = HashMap::new();
    let named = locations.iter().any(|at| matches!(at, Place::Data(_)));
    let mut ordered = if named {
        Vec::new().into_iter()
    } else {
        pictures_in(streams.data).into_iter()
    };
    let mut places = locations.iter().copied();
    let mut dropped = Vec::new();
    // The words of the shapes, which stand after the shape that shows them.
    let mut words: Vec<(usize, Vec<DocItem>)> = Vec::new();
    let mut told: HashSet<u32> = HashSet::new();
    for (index, item) in items.iter_mut().enumerate() {
        let DocItem::Picture { image: None } = item else {
            continue;
        };
        let place = places.next().unwrap_or(Place::Unnamed);
        let mut held = Vec::new();
        if let Place::Floating(cp) = place {
            for shape in streams.drawings.shapes_at(cp) {
                if let Some(text) = streams.drawings.words.get(&shape) {
                    if told.insert(shape) {
                        held.extend(text.items.iter().cloned());
                    }
                }
            }
        }
        let content = match place {
            Place::Unnamed => match ordered.next() {
                Some(blip) => Content::of(blip.image(limits, guard)?),
                None => Content::Empty,
            },
            place => {
                // Two characters can show one floating shape, as they can one blip.
                let key = match place {
                    Place::Floating(cp) => match streams.drawings.shape_at(cp) {
                        Some(id) => Place::Floating(id),
                        None => continue,
                    },
                    place => place,
                };
                match found.entry(key) {
                    std::collections::hash_map::Entry::Occupied(held) => held.get().clone(),
                    std::collections::hash_map::Entry::Vacant(slot) => {
                        slot.insert(streams.content(place, limits, guard)?).clone()
                    }
                }
            }
        };
        match content {
            Content::Image(image) => {
                copied.charge(image.data.len() as u64)?;
                *item = DocItem::Picture { image: Some(image) };
            }
            Content::Placeholder => dropped.push(index),
            // A box that only holds words is its words.
            Content::Empty if !held.is_empty() => dropped.push(index),
            Content::Empty => {}
        }
        if !held.is_empty() {
            words.push((index, held));
        }
    }
    // A shape whose anchor is not in the body, such as one in a table of pictures,
    // still has its words told.
    let mut rest: Vec<(&u32, &TextBox)> = streams
        .drawings
        .words
        .iter()
        .filter(|(shape, _)| !told.contains(shape))
        .collect();
    rest.sort_unstable_by_key(|(shape, _)| **shape);
    if dropped.is_empty() && words.is_empty() && rest.is_empty() {
        return Ok(());
    }
    let mut dropped = dropped.into_iter().peekable();
    let mut words = words.into_iter().peekable();
    for (index, item) in std::mem::take(items).into_iter().enumerate() {
        if dropped.next_if_eq(&index).is_none() {
            items.push(item);
        }
        if let Some((_, held)) = words.next_if(|(at, _)| *at == index) {
            items.extend(held);
        }
    }
    for (_, text) in rest {
        items.extend(text.items.iter().cloned());
    }
    Ok(())
}

/// What a picture character turned out to show.
#[derive(Clone)]
enum Content {
    Image(DocImage),
    /// The place in the line of a drawing that floats, which is its own picture.
    Placeholder,
    Empty,
}

impl Content {
    fn of(image: Option<DocImage>) -> Content {
        image.map_or(Content::Empty, Content::Image)
    }

    fn drawn(png: Vec<u8>) -> Content {
        Content::Image(DocImage {
            mime: "image/png",
            data: png,
        })
    }
}

/// The streams a picture's records are in.
struct Streams<'a> {
    data: &'a [u8],
    word: &'a [u8],
    drawings: &'a Drawings,
}

impl Streams<'_> {
    fn content(
        &self,
        place: Place,
        limits: &pdfextractor_limits::Limits,
        guard: &Guard<'_>,
    ) -> pdfextractor_limits::Result<Content> {
        guard.check("drawing a legacy Word picture")?;
        Ok(match place {
            Place::Data(at) => {
                let at = at as usize;
                match picture_at(self.data, at, guard)? {
                    Some(blip) => Content::of(blip.image(limits, guard)?),
                    None => match office_art::inline(picture_records(self.data, at)) {
                        Inline::Drawn(png) => Content::drawn(png),
                        Inline::Placeholder => Content::Placeholder,
                        Inline::Unknown => Content::Empty,
                    },
                }
            }
            // Word keeps the outline of a WordArt's type as a shape it does not show.
            Place::Floating(cp) if self.drawings.hides(cp) => Content::Placeholder,
            Place::Floating(cp) => match self.drawings.at(cp) {
                Some(Floating::Drawn(png)) => Content::drawn(png),
                Some(Floating::Blip(at)) => match blip_at(self.word, at as usize) {
                    Some((blip, _)) => Content::of(blip.image(limits, guard)?),
                    None => Content::Empty,
                },
                None => Content::Empty,
            },
            Place::Unnamed => Content::Empty,
        })
    }
}

/// The `PICF` a picture's location names is 68 bytes, and the OfficeArt record
/// holding its blip follows it inside the same inline shape.
const PICF_LENGTH: usize = 68;

/// How far the search reaches when a location states no usable length: the
/// `PICF`'s `lcb` is what bounds it, and this is only the fallback.
const PICTURE_WINDOW: usize = 64 * 1024;

/// The `PICF` at `at` and the records after it: the container's own length, when it
/// states one that fits; otherwise a window wide enough for the frame and the
/// drawing around it.
fn picture_records(data: &[u8], at: usize) -> &[u8] {
    let own = le32(data, at).unwrap_or(0) as usize;
    let end = if own >= PICF_LENGTH && at.saturating_add(own) <= data.len() {
        at + own
    } else {
        at.saturating_add(PICTURE_WINDOW).min(data.len())
    };
    data.get(at..end).unwrap_or_default()
}

/// The blip the picture at `at` carries, or `None` when it carries none.
///
/// The search is bounded by the picture's own `PICF`, whose first field is the
/// length of its data. Without that bound a drawn shape — whose data holds no
/// blip — would read the next picture's blip, the same way a walk in order did.
fn picture_at(
    data: &[u8],
    at: usize,
    guard: &Guard<'_>,
) -> pdfextractor_limits::Result<Option<Found>> {
    let end = at + picture_records(data, at).len();
    let mut cursor = at;
    while cursor + 8 <= end {
        if (cursor - at).is_multiple_of(1 << 20) {
            guard.check("looking for a legacy Word picture")?;
        }
        if let Some((found, _)) = blip_at(data, cursor) {
            return Ok(Some(found));
        }
        cursor += 1;
    }
    Ok(None)
}

/// What a blip record says its picture is.
///
/// A raster is carried: its bytes are the image after the entry's `rgbUid`
/// (one, or two when the instance's low bit is set) and its one-byte tag — 17
/// bytes, or 33. A metafile (`0xF01A` EMF, `0xF01B` WMF) is a drawing rather than
/// pixels, stored after an `OfficeArtMetafileHeader`; see [`Metafile`].
#[derive(Clone, Copy)]
enum Blip {
    Raster(&'static str),
    Metafile,
}

fn blip(kind: u16, instance: u16) -> Option<Blip> {
    match (kind, instance) {
        (0xF01D, 0x46A | 0x46B) => Some(Blip::Raster("image/jpeg")),
        (0xF01E, 0x6E0 | 0x6E1) => Some(Blip::Raster("image/png")),
        (0xF01F, 0x7A8 | 0x7A9) => Some(Blip::Raster("image/bmp")),
        (0xF01A, 0x3D4 | 0x3D5) | (0xF01B, 0x216 | 0x217) => Some(Blip::Metafile),
        _ => None,
    }
}

/// A blip found in the Data stream.
#[derive(Debug, Clone, PartialEq)]
enum Found {
    Raster(DocImage),
    Metafile(Metafile),
}

/// A drawing as its blip stores it. It is played only for a picture that uses it.
#[derive(Debug, Clone, PartialEq)]
struct Metafile {
    /// The size the document draws it at, in points.
    size_pt: (f64, f64),
    deflated: bool,
    /// The records, still deflated when `deflated` says so.
    data: Vec<u8>,
}

/// `OfficeArtMetafileHeader`: the inflated size, the bounds, the size in EMU, the
/// stored size, the compression and the filter.
const METAFILE_HEADER: usize = 34;

impl Found {
    /// The picture's image; `None` for a drawing that cannot be played.
    fn image(
        self,
        limits: &pdfextractor_limits::Limits,
        guard: &Guard<'_>,
    ) -> pdfextractor_limits::Result<Option<DocImage>> {
        match self {
            Found::Raster(image) => Ok(Some(image)),
            Found::Metafile(drawing) => {
                guard.check("drawing a legacy Word picture")?;
                drawing.to_png(limits)
            }
        }
    }
}

impl Metafile {
    /// The drawing in a blip's `body`, which starts at the `rgbUid`.
    fn read(body: &[u8], ids: usize) -> Option<Metafile> {
        let header = body.get(ids..ids + METAFILE_HEADER)?;
        let points = |at| le32(header, at).map(|emu| f64::from(emu as i32) / 12_700.0);
        let stored = le32(header, 28)? as usize;
        let data = &body[ids + METAFILE_HEADER..];
        Some(Metafile {
            size_pt: (points(20)?, points(24)?),
            deflated: header[32] == 0,
            data: data[..stored.min(data.len())].to_vec(),
        })
    }

    /// The drawing played into a PNG at the size the document draws it.
    ///
    /// `None` when it cannot be played or paints nothing: the picture then keeps
    /// its place without an image, as a DOCX drawing does.
    fn to_png(
        &self,
        limits: &pdfextractor_limits::Limits,
    ) -> pdfextractor_limits::Result<Option<DocImage>> {
        let mut inflated = Vec::new();
        let records = if self.deflated {
            // One byte past the bound is enough to know it is passed, whatever
            // size the header states.
            let ceiling = limits.max_decoded_stream_bytes.saturating_add(1);
            let mut reader = flate2::read::ZlibDecoder::new(&self.data[..]).take(ceiling);
            if reader.read_to_end(&mut inflated).is_err() {
                return Ok(None);
            }
            limits.check_decoded_stream(inflated.len())?;
            &inflated
        } else {
            &self.data
        };
        let options = metafile::Options::default().at_size(self.size_pt.0, self.size_pt.1);
        let Ok(raster) = metafile::rasterize(records, options) else {
            return Ok(None);
        };
        if raster.inked_pixels() == 0 {
            return Ok(None);
        }
        Ok(raster.to_png().ok().map(|data| DocImage {
            mime: "image/png",
            data,
        }))
    }
}

/// The blips the Data stream carries, in order, one entry per picture.
///
/// The record header is the format's own (instance, type, length). The scan
/// has no tree to walk — Word writes the OfficeArt records into the stream
/// without the containers that would say where each one begins — so it reads
/// a header at each byte and steps over the record it names. A body shorter
/// than a hundred bytes is a false start rather than a picture.
fn pictures_in(data: &[u8]) -> Vec<Found> {
    let mut images = Vec::new();
    let mut at = 0usize;
    while at + 8 <= data.len() && images.len() < 64 {
        let Some((found, end)) = blip_at(data, at) else {
            at += 1;
            continue;
        };
        images.push(found);
        at = end;
    }
    images
}

/// The blip record at `at` and the byte it ends at. A metafile is stepped over
/// whole like any other: a shape inside it can look like a blip header.
///
/// A header that names no blip, a record that runs past the stream, or a raster
/// body too short to be an image is not a record at this byte.
fn blip_at(data: &[u8], at: usize) -> Option<(Found, usize)> {
    let header = le16(data, at)?;
    let kind = le16(data, at + 2)?;
    let length = le32(data, at + 4)? as usize;
    let instance = header >> 4;
    let blip = blip(kind, instance)?;
    let end = at
        .checked_add(8 + length)
        .filter(|end| *end <= data.len())?;
    let ids = if instance & 1 == 1 { 32 } else { 16 };
    let Blip::Raster(mime) = blip else {
        let drawing = Metafile::read(data.get(at + 8..end)?, ids)?;
        return Some((Found::Metafile(drawing), end));
    };
    let skip = ids + 1;
    let body = data.get(at + 8 + skip..end)?;
    if body.len() < 100 {
        return None;
    }
    Some((
        Found::Raster(DocImage {
            mime,
            data: body.to_vec(),
        }),
        end,
    ))
}

// --- control characters in the Word character stream ----------------------

pub(crate) const PARAGRAPH: char = '\u{000D}';
pub(crate) const CELL_MARK: char = '\u{0007}';
pub(crate) const LINE_BREAK: char = '\u{000B}';
const PAGE_BREAK: char = '\u{000C}';
const COLUMN_BREAK: char = '\u{000E}';
pub(crate) const FIELD_BEGIN: char = '\u{0013}';
pub(crate) const FIELD_SEPARATOR: char = '\u{0014}';
pub(crate) const FIELD_END: char = '\u{0015}';
const PICTURE: char = '\u{0001}';
const DRAWN_OBJECT: char = '\u{0008}';
const FOOTNOTE_REF: char = '\u{0002}';
const OPTIONAL_HYPHEN: char = '\u{001F}';
const NON_BREAKING_HYPHEN: char = '\u{001E}';
const NON_BREAKING_SPACE: char = '\u{00A0}';
pub(crate) const TAB: char = '\u{0009}';
/// The second position of a character two UTF-16 units long.
pub(crate) const FILLER: char = '\u{0000}';

/// Resolve the control characters into ordered blocks.
///
/// This is a pure function of the character stream so it can be tested against
/// synthetic sequences for structures the corpus does not contain.
fn structure(chars: &[char]) -> Vec<DocItem> {
    structure_checked(chars, &Guard::unbudgeted()).expect("a guard with no budget refuses nothing")
}

/// [`structure`] under a budget: the walk is bounded in time, so a character
/// stream that is one enormous paragraph cannot run past the deadline.
fn structure_checked(
    chars: &[char],
    guard: &Guard<'_>,
) -> pdfextractor_limits::Result<Vec<DocItem>> {
    structure_with(chars, &[], &[], &[], &[], &[], guard).map(|(items, _)| items)
}

/// Resolve the character stream into blocks, using the paragraph properties the
/// PAPX FKPs give each position.
///
/// A paragraph's style names it (a title, a heading), and a table's cell marks
/// are only cell marks because the properties say the paragraph is in a table:
/// the last mark of a row is the row's end and carries the row's cell widths.
/// A document whose properties could not be read (older writers store none) is
/// structured exactly as before: cell marks become tabs and every paragraph is
/// body text.
fn structure_with(
    chars: &[char],
    papx: &[PapxRun],
    facts: &[u32],
    chpx: &[ChpxRun],
    characters: &[u32],
    styles: &[StyleFacts],
    guard: &Guard<'_>,
) -> pdfextractor_limits::Result<(Vec<DocItem>, Vec<Place>)> {
    let mut items = Vec::new();
    let mut text = String::new();
    let mut pictures = Pictures::default();
    // One entry per open field: its instruction while it is read, and the URL a
    // `HYPERLINK` instruction names. Text in an instruction ("PAGE",
    // "MERGEFORMAT", ...) is not part of the document.
    let mut fields: Vec<Field> = Vec::new();
    let styled = !papx.is_empty();
    let mut row: Vec<String> = Vec::new();
    let mut rows: Vec<(Vec<String>, Option<RowGrid>)> = Vec::new();
    let mut table_open = false;
    // How many paragraphs each list style has answered, for its numbering.
    let mut answered: Vec<u32> = vec![0; styles.len()];
    // The shape each paragraph makes when no style names one: whether every run
    // of it is bold and the size its words are set in, from the CHPX run the
    // piece table puts each character in.
    let mut shape = ParagraphShape::default();
    let mut shapes: Vec<(usize, DocFormat)> = Vec::new();

    for (index, &c) in chars.iter().enumerate() {
        if index.is_multiple_of(4096) {
            guard.check("reading a legacy Word character")?;
        }
        let property = if styled {
            facts.get(index).and_then(|&run| papx.get(run as usize))
        } else {
            None
        };
        // A character the paragraph carries counts toward its shape, unless it is
        // a control character or part of a field's instruction.
        if chpx.is_empty() {
        } else if !fields.iter().any(|field| field.instruction)
            && !matches!(
                c,
                PARAGRAPH | PAGE_BREAK | CELL_MARK | FIELD_BEGIN | FIELD_SEPARATOR | FIELD_END
            )
            && c > '\u{001F}'
        {
            let run = characters.get(index).copied().unwrap_or(u32::MAX);
            shape.note(run, chpx.get(run as usize).map(|run| run.facts));
        }
        match c {
            FIELD_BEGIN => fields.push(Field {
                instruction: true,
                ..Field::default()
            }),
            FIELD_SEPARATOR => {
                let link = fields.last_mut().and_then(|field| {
                    field.instruction = false;
                    field.link = hyperlink_url(&field.text);
                    field.link.clone()
                });
                if link.is_some() {
                    // The words before the link are their own item.
                    commit_shaped(
                        &mut items,
                        &mut text,
                        Block {
                            label: "paragraph",
                            ..Block::default()
                        },
                        &mut pictures,
                        &mut shape,
                        &mut shapes,
                    );
                }
            }
            FIELD_END => {
                let link = fields.pop().and_then(|field| field.link);
                if let Some(link) = link {
                    commit_shaped(
                        &mut items,
                        &mut text,
                        Block {
                            label: "paragraph",
                            hyperlink: Some(link),
                            ..Block::default()
                        },
                        &mut pictures,
                        &mut shape,
                        &mut shapes,
                    );
                }
            }
            _ if fields.iter().any(|field| field.instruction) => {
                // Inside a field's instruction: it is not the document's text,
                // but a `HYPERLINK` names its URL there.
                if let Some(field) = fields.last_mut().filter(|_| c != FILLER) {
                    field.text.push(c);
                }
            }
            PARAGRAPH | PAGE_BREAK => {
                if property.is_some_and(|p| p.facts.in_table) {
                    // A paragraph inside a cell: its words are the cell's, on
                    // one line with the paragraph before it.
                    if !text.trim().is_empty() {
                        text.push(' ');
                    }
                } else {
                    if table_open {
                        push_table(&mut items, &mut rows);
                        table_open = false;
                    }
                    let istd = property.map_or(0, |p| p.facts.istd as usize);
                    let style = styles.get(istd);
                    let (label, level, marker) = if style.is_some_and(|s| s.ilfo.is_some()) {
                        let count = match answered.get_mut(istd) {
                            Some(count) => {
                                *count += 1;
                                *count
                            }
                            None => 1,
                        };
                        list_label(
                            style.and_then(|s| s.name.as_deref()),
                            property
                                .and_then(|p| p.facts.ilvl)
                                .or(style.and_then(|s| s.ilvl)),
                            count,
                        )
                    } else {
                        let (label, level) = style_label(style.and_then(|s| s.name.as_deref()));
                        (label, level, None)
                    };
                    commit_shaped(
                        &mut items,
                        &mut text,
                        Block {
                            label: &label,
                            level,
                            marker,
                            ..Block::default()
                        },
                        &mut pictures,
                        &mut shape,
                        &mut shapes,
                    );
                }
            }
            CELL_MARK => match property {
                // The row's last mark: the cells collected so far are the row.
                Some(p) if p.facts.row_end => {
                    rows.push((std::mem::take(&mut row), p.row.clone()));
                    table_open = true;
                    text.clear();
                    // The row's shape is not a paragraph's.
                    shape.take();
                }
                Some(p) if p.facts.in_table => {
                    row.push(collapse(&std::mem::take(&mut text)));
                }
                _ => text.push('\t'),
            },
            LINE_BREAK => text.push('\n'),
            COLUMN_BREAK => text.push(' '),
            PICTURE | DRAWN_OBJECT => {
                let run = characters.get(index).copied().unwrap_or(u32::MAX);
                let location = chpx
                    .get(run as usize)
                    .and_then(|run| run.facts.pic_location);
                pictures.pending.push(match location {
                    _ if c == DRAWN_OBJECT => Place::Floating(index as u32),
                    Some(at) => Place::Data(at),
                    None => Place::Unnamed,
                });
            }
            FOOTNOTE_REF => {}
            OPTIONAL_HYPHEN => {}
            TAB => text.push('\t'),
            NON_BREAKING_SPACE => text.push(NON_BREAKING_SPACE),
            NON_BREAKING_HYPHEN => text.push('\u{2011}'),
            c if (c as u32) < 0x20 => {}
            c => text.push(c),
        }
    }
    if table_open {
        push_table(&mut items, &mut rows);
    }
    commit_shaped(
        &mut items,
        &mut text,
        Block {
            label: "paragraph",
            ..Block::default()
        },
        &mut pictures,
        &mut shape,
        &mut shapes,
    );
    mark_headings(&mut items, shapes);
    Ok((items, pictures.locations))
}

/// Where a picture character says its picture is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Place {
    /// At this offset in the Data stream.
    Data(u32),
    /// It is the floating drawing anchored at this character position.
    Floating(u32),
    /// It does not say.
    Unnamed,
}

/// The pictures the walk has seen: those waiting for the block they stand in to
/// be committed, and the place each committed picture item named.
#[derive(Default)]
struct Pictures {
    pending: Vec<Place>,
    /// One entry per picture item pushed, in that order.
    locations: Vec<Place>,
}

impl Pictures {
    /// Commit the pending pictures after their block's words.
    fn commit(&mut self, items: &mut Vec<DocItem>) {
        for location in self.pending.drain(..) {
            items.push(DocItem::Picture { image: None });
            self.locations.push(location);
        }
    }
}

/// Commit the words collected so far as a block, with its label, heading depth,
/// list marker or link, and the pictures that stood among them after it.
fn commit(
    items: &mut Vec<DocItem>,
    text: &mut String,
    label: &str,
    level: Option<i32>,
    marker: Option<String>,
    hyperlink: Option<String>,
    pictures: &mut Pictures,
) {
    let trimmed = text.trim();
    if !trimmed.is_empty() {
        items.push(DocItem::Text {
            text: trimmed.to_string(),
            label: label.to_string(),
            level,
            marker,
            hyperlink,
            formatting: DocFormat::default(),
        });
    }
    text.clear();
    pictures.commit(items);
}

/// What a committed paragraph is: its label, heading depth, list marker and the
/// URL its words point at.
#[derive(Default)]
struct Block<'a> {
    label: &'a str,
    level: Option<i32>,
    marker: Option<String>,
    hyperlink: Option<String>,
}

/// Commit the paragraph with the shape it made, so a heading the document makes
/// by formatting can be told from prose once the body's size is known.
fn commit_shaped(
    items: &mut Vec<DocItem>,
    text: &mut String,
    block: Block<'_>,
    pictures: &mut Pictures,
    shape: &mut ParagraphShape,
    shapes: &mut Vec<(usize, DocFormat)>,
) {
    let before = items.len();
    let format = shape.take();
    commit(
        items,
        text,
        block.label,
        block.level,
        block.marker,
        block.hyperlink,
        pictures,
    );
    if items.len() > before {
        if let Some(DocItem::Text { formatting, .. }) = items.get_mut(before) {
            *formatting = format;
        }
        shapes.push((before, format));
    }
}

/// The shape a paragraph makes without any style naming it: whether every run
/// of it is bold and the size its words are set in. A heading made by
/// formatting is one such paragraph set above the size the body is written in.
#[derive(Debug, Default)]
struct ParagraphShape {
    /// The CHPX run the last counted character belonged to.
    run: Option<u32>,
    /// Runs that carry a character of the paragraph.
    runs: usize,
    bold_runs: usize,
    italic_runs: usize,
    /// The characters the paragraph has in each size, in half-points.
    size_chars: HashMap<u32, usize>,
}

impl ParagraphShape {
    /// Count a character the paragraph carries, in the run it is set in: a run
    /// that is not bold makes the paragraph not bold.
    fn note(&mut self, run: u32, facts: Option<CharacterFacts>) {
        if self.run != Some(run) {
            self.run = Some(run);
            self.runs += 1;
            if facts.is_some_and(|facts| facts.bold) {
                self.bold_runs += 1;
            }
            if facts.is_some_and(|facts| facts.italic) {
                self.italic_runs += 1;
            }
        }
        if let Some(size) = facts.and_then(|facts| facts.size) {
            *self
                .size_chars
                .entry((size * 2.0).round() as u32)
                .or_default() += 1;
        }
    }

    /// Whether every run is bold and italic and the size its words are set in,
    /// then start over: one paragraph's shape is not the next's.
    fn take(&mut self) -> DocFormat {
        let all = self.runs > 0;
        let format = DocFormat {
            bold: all && self.bold_runs == self.runs,
            italic: all && self.italic_runs == self.runs,
            size: self
                .size_chars
                .iter()
                // Two sizes may cover as many characters: the larger is taken, so
                // the answer is the document's and not the hash map's order.
                .max_by_key(|(half_points, chars)| (**chars, **half_points))
                .map(|(half_points, _)| *half_points as f64 / 2.0),
        };
        *self = ParagraphShape::default();
        format
    }
}

/// Label the paragraphs a document makes headings by *shape* rather than by
/// style: one whose runs are all bold and whose words are set above the size
/// the body is written in is a `section_header`, as the DOCX reader reads the
/// same shape.
///
/// Only a document that already names no heading is read this way: one that
/// names them is laid out around them, and relabelling its prose costs the
/// boundaries the stylesheet already gets right (measured on the DOCX reader,
/// 2026-12-03). A style the stylesheet merely *defines* is not one the
/// document uses, so the test is the items read rather than the table.
fn mark_headings(items: &mut [DocItem], shapes: Vec<(usize, DocFormat)>) {
    let named = items
        .iter()
        .any(|item| matches!(item, DocItem::Text { label, .. } if label == "section_header"));
    if named {
        return;
    }
    let mut chars_by_size: HashMap<u32, usize> = HashMap::new();
    for (index, format) in &shapes {
        let Some(size) = format.size else { continue };
        let chars = match items.get(*index) {
            Some(DocItem::Text { text, .. }) => text.chars().count(),
            _ => 0,
        };
        *chars_by_size
            .entry((size * 2.0).round() as u32)
            .or_default() += chars;
    }
    // On a tie the smaller size is the body, for the same reason and because a
    // heading is what stands above it.
    let Some((body, _)) = chars_by_size
        .iter()
        .max_by_key(|(size, chars)| (**chars, std::cmp::Reverse(**size)))
    else {
        return;
    };
    let body = *body as f64 / 2.0;
    for (index, format) in shapes {
        let Some(size) = format.size else { continue };
        if !format.bold || size <= body {
            continue;
        }
        if let Some(DocItem::Text { label, .. }) = items.get_mut(index) {
            if label == "paragraph" {
                *label = "section_header".to_string();
            }
        }
    }
}

/// The label and depth a paragraph style carries, by the name the stylesheet
/// gives it: Word's own `Title` and `Heading N` are the structure, everything
/// else is body text.
fn style_label(style: Option<&str>) -> (String, Option<i32>) {
    let Some(style) = style else {
        return ("paragraph".to_string(), None);
    };
    let name: String = style
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    if name.starts_with("heading") {
        let level = name
            .strip_prefix("heading")
            .and_then(|rest| rest.parse::<i32>().ok());
        ("section_header".to_string(), level)
    } else if name == "title" || name == "subtitle" {
        ("section_header".to_string(), None)
    } else {
        ("paragraph".to_string(), None)
    }
}

/// The label, level and marker a list paragraph reads.
///
/// The list tables name no style for a level (`PlcfLst`'s `rgistd` are
/// `0x0FFF`), so a `List Number` paragraph's marker is its place in the list,
/// and a `List Bullet`'s is the bullet Word 97 wrote for it — the fixture's
/// native twin states the same `%1.` and `&#xF0B7;` level texts.
fn list_label(
    style: Option<&str>,
    ilvl: Option<u8>,
    answered: u32,
) -> (String, Option<i32>, Option<String>) {
    let name: String = style
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    let marker = if name.starts_with("listnumber") {
        Some(format!("{answered}."))
    } else if name.starts_with("listbullet") {
        Some("\u{F0B7}".to_string())
    } else {
        None
    };
    (
        "list_item".to_string(),
        ilvl.map(i32::from).or(Some(0)),
        marker,
    )
}

/// The URL a `HYPERLINK` field's instruction names (`HYPERLINK "…"`).
fn hyperlink_url(instruction: &str) -> Option<String> {
    let rest = instruction.trim_start().strip_prefix("HYPERLINK ")?;
    let start = rest.find('"')?;
    let end = rest[start + 1..].find('"')?;
    let url = rest[start + 1..start + 1 + end].trim();
    if url.is_empty() {
        None
    } else {
        Some(url.to_string())
    }
}

/// A field that is open in the character stream.
#[derive(Debug, Default)]
struct Field {
    /// True while the field's instruction is being read.
    instruction: bool,
    /// The instruction's words, which are not the document's.
    text: String,
    /// The URL the instruction names, when it is a `HYPERLINK` field.
    link: Option<String>,
}

/// What a stylesheet says about one style.
#[derive(Debug, Clone, Default)]
pub(crate) struct StyleFacts {
    /// The name the stylesheet gives it.
    name: Option<String>,
    /// `sprmPIlfo` in the style's paragraph properties: the list it is in.
    ilfo: Option<u16>,
    /// `sprmPIlvl`: the level in that list.
    ilvl: Option<u8>,
    /// How it sets a paragraph and its words, with what the styles it is based on say.
    pub(crate) paragraph: ParagraphFacts,
    pub(crate) character: CharacterFacts,
    base: u16,
}

/// Collapse a cell's paragraphs onto one line, the way a cell's words are one
/// text: `North` and `South` in one cell read `North South`.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Emit the rows collected so far as one table.
fn push_table(items: &mut Vec<DocItem>, rows: &mut Vec<(Vec<String>, Option<RowGrid>)>) {
    if rows.is_empty() {
        return;
    }
    items.push(DocItem::Table {
        table: build_table(std::mem::take(rows)),
    });
}

// --- Fib and the piece table ----------------------------------------------

/// Word's identifier for a `.doc` stream; anything else is not a Word file.
const WORD_SIGNATURE: u16 = 0xA5EC;

struct Fib {
    /// Whole main-document text length, in character positions.
    ccp_text: u32,
    /// Length of the footnotes, headers/footers, comment and endnote
    /// subdocuments that follow the body in the same character stream.
    ccp_ftn: u32,
    ccp_hdd: u32,
    ccp_atn: u32,
    ccp_edn: u32,
    /// The words in the shapes and text boxes of the body, and of the headers.
    ccp_txbx: u32,
    ccp_hdr_txbx: u32,
    /// How many comments the document has, from `PlcfandRef`: one 30-byte
    /// annotation record each, after the leading character position.
    comments: u32,
    /// `fWhichTblStm`: which of the two table streams is in use.
    which_table: bool,
    fc_clx: u32,
    lcb_clx: u32,
    /// Where the stylesheet lives in the table stream.
    fc_stshf: u32,
    lcb_stshf: u32,
    /// Where the paragraph-property FKPs live (`PlcfBtePapx`).
    fc_papx: u32,
    lcb_papx: u32,
    /// Where the character-property FKPs live (`PlcfBteChpx`).
    fc_chpx: u32,
    lcb_chpx: u32,
    /// Offset and length in the table stream of where the floating drawings of the
    /// body and of the headers are anchored (`PlcfSpaMom`, `PlcfSpaHdr`), and of the
    /// drawing records themselves (`OfficeArtContent`).
    anchors: (u32, u32),
    header_anchors: (u32, u32),
    drawings: (u32, u32),
    /// Where each text box's story starts, in the body and in the headers
    /// (`PlcftxbxTxt`, `PlcfHdrtxbxTxt`), and the font table.
    boxes: (u32, u32),
    header_boxes: (u32, u32),
    fonts: (u32, u32),
}

impl Fib {
    fn parse(word: &[u8]) -> Result<Self> {
        if word.len() < 34 || le16(word, 0) != Some(WORD_SIGNATURE) {
            bail!("WordDocument stream is not a Word binary document");
        }
        let flags = le16(word, 10).unwrap_or(0);
        let which_table = (flags >> 9) & 1 == 1;

        // FIB: FibBase (32 bytes) then length-prefixed arrays. Their sizes are
        // version dependent, so each one is stepped over rather than assumed.
        let mut offset = 32usize;
        let csw = le16(word, offset).unwrap_or(0) as usize;
        offset = offset
            .checked_add(2 + csw * 2)
            .context("truncated FibRgW")?;
        let cslw = le16(word, offset).unwrap_or(0) as usize;
        offset += 2;
        let rglw = offset;
        offset = offset.checked_add(cslw * 4).context("truncated FibRgLw")?;
        let cb_rg_fc_lcb = le16(word, offset).unwrap_or(0) as usize;
        offset += 2;

        if word.len() < offset + cb_rg_fc_lcb * 8 {
            bail!("WordDocument stream is truncated mid-Fib");
        }

        // FibRgLw97: the character counts of the body and of each subdocument
        // that follows it in the same stream.
        let ccp = |index: usize| -> u32 {
            if cslw > index {
                le32(word, rglw + 4 * index).unwrap_or(0)
            } else {
                0
            }
        };
        let ccp_text = ccp(3);

        // FibRgFcLcb97 pairs: `fcPlcfandRef` 4, `fcStshf` 1,
        // `fcPlcfbteChpx` 12, `fcPlcfbtePapx` 13, `fcClx` 33, `fcPlcSpaMom` 40,
        // `fcPlcSpaHdr` 41, `fcDggInfo` 50, `fcPlcftxbxTxt` 56,
        // `fcPlcfHdrtxbxTxt` 58, `fcSttbfFfn` 15.
        const FC_PLCFANDREF_INDEX: usize = 4;
        const FC_STSHF_INDEX: usize = 1;
        const FC_PLCFBTECHPLX_INDEX: usize = 12;
        const FC_PLCFBTEPAPX_INDEX: usize = 13;
        const FC_CLX_INDEX: usize = 33;
        const FC_PLCSPAMOM_INDEX: usize = 40;
        const FC_PLCSPAHDR_INDEX: usize = 41;
        const FC_DGGINFO_INDEX: usize = 50;
        const FC_PLCFTXBXTXT_INDEX: usize = 56;
        const FC_PLCFHDRTXBXTXT_INDEX: usize = 58;
        const FC_STTBFFFN_INDEX: usize = 15;
        if cb_rg_fc_lcb <= FC_CLX_INDEX {
            bail!("document has no piece table (Clx)");
        }
        // An older Fib ends before the drawings' entries.
        let pair = |index: usize| {
            if index < cb_rg_fc_lcb {
                let at = offset + index * 8;
                (le32(word, at).unwrap_or(0), le32(word, at + 4).unwrap_or(0))
            } else {
                (0, 0)
            }
        };
        let at = offset + FC_CLX_INDEX * 8;
        let annotations = offset + FC_PLCFANDREF_INDEX * 8;
        // `PlcfandRef` is a character position per comment followed by a 30-byte
        // annotation record, so the count follows from its length.
        let lcb_annotations = le32(word, annotations + 4).unwrap_or(0);
        let comments = lcb_annotations.saturating_sub(4) / 34;

        Ok(Self {
            ccp_text,
            ccp_ftn: ccp(4),
            ccp_hdd: ccp(5),
            ccp_atn: ccp(7),
            ccp_edn: ccp(8),
            ccp_txbx: ccp(9),
            ccp_hdr_txbx: ccp(10),
            comments,
            which_table,
            fc_clx: le32(word, at).unwrap_or(0),
            lcb_clx: le32(word, at + 4).unwrap_or(0),
            fc_stshf: le32(word, offset + FC_STSHF_INDEX * 8).unwrap_or(0),
            lcb_stshf: le32(word, offset + FC_STSHF_INDEX * 8 + 4).unwrap_or(0),
            fc_papx: le32(word, offset + FC_PLCFBTEPAPX_INDEX * 8).unwrap_or(0),
            lcb_papx: le32(word, offset + FC_PLCFBTEPAPX_INDEX * 8 + 4).unwrap_or(0),
            fc_chpx: le32(word, offset + FC_PLCFBTECHPLX_INDEX * 8).unwrap_or(0),
            lcb_chpx: le32(word, offset + FC_PLCFBTECHPLX_INDEX * 8 + 4).unwrap_or(0),
            anchors: pair(FC_PLCSPAMOM_INDEX),
            header_anchors: pair(FC_PLCSPAHDR_INDEX),
            drawings: pair(FC_DGGINFO_INDEX),
            boxes: pair(FC_PLCFTXBXTXT_INDEX),
            header_boxes: pair(FC_PLCFHDRTXBXTXT_INDEX),
            fonts: pair(FC_STTBFFFN_INDEX),
        })
    }

    fn table_stream(&self) -> &'static str {
        if self.which_table {
            "1Table"
        } else {
            "0Table"
        }
    }
}

// --- paragraph properties and the stylesheet ------------------------------

/// What a paragraph's PAPX says about it.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ParagraphFacts {
    /// Index into the stylesheet: which style the paragraph is set in.
    pub(crate) istd: u16,
    /// `sprmPFInTable`: the paragraph is a table cell's (or the row's end).
    in_table: bool,
    /// `sprmPFTtp`: this is the mark that ends a table row.
    row_end: bool,
    /// `sprmPIlfo`: the list the paragraph is in, when it is in one.
    ilfo: Option<u16>,
    /// `sprmPIlvl`: the level in that list.
    ilvl: Option<u8>,
    /// `sprmPJc`: 0 left, 1 centred, 2 right, 3 justified.
    pub(crate) align: Option<u8>,
    /// The space before and after, in twips, and the lines' height in 240ths.
    pub(crate) before: Option<u16>,
    pub(crate) after: Option<u16>,
    pub(crate) line: Option<u16>,
}

/// The cell layout a row-end paragraph carries (`sprmTDefTable`).
#[derive(Debug, Clone, Default)]
struct RowGrid {
    /// `itcMac + 1` boundaries, in twips, from the left edge of the text.
    boundaries: Vec<i32>,
    /// One `TC` flag word per cell: bit 5 is a vertical merge's continuation,
    /// bit 6 a vertical merge that starts here.
    flags: Vec<u16>,
}

/// One PAPX run: the `WordDocument` byte range it covers, its facts and, for a
/// row-end paragraph, its row's layout.
pub(crate) struct PapxRun {
    fc_start: usize,
    fc_end: usize,
    pub(crate) facts: ParagraphFacts,
    row: Option<RowGrid>,
}

/// The names a stylesheet gives its paragraph styles, by style index.
///
/// `STSH` is a `STSHI` header followed by `STD` records; a record with a zero
/// length is an empty slot, one that is not is a length, the base record, a
/// name and its properties. The name is what says the paragraph is a title or a
/// heading; the properties are what the words of a shape are painted with.
fn stylesheet(table: &[u8], fib: &Fib) -> Vec<StyleFacts> {
    let Some(bytes) =
        table.get(fib.fc_stshf as usize..fib.fc_stshf as usize + fib.lcb_stshf as usize)
    else {
        return Vec::new();
    };
    let cb_stshi = le16(bytes, 0).unwrap_or(0) as usize;
    let cstd = le16(bytes, 2).unwrap_or(0) as usize;
    let cb_base = le16(bytes, 4).unwrap_or(0) as usize;
    // The font of a style that names none.
    let font = (cb_stshi >= 14).then(|| le16(bytes, 14)).flatten();
    let mut styles: Vec<StyleFacts> = Vec::with_capacity(cstd.min(4096));
    let mut at = 2 + cb_stshi;
    while styles.len() < cstd && styles.len() < 4096 {
        let Some(cb_std) = le16(bytes, at) else {
            break;
        };
        if cb_std == 0 {
            styles.push(StyleFacts::default());
            at += 2;
            continue;
        }
        let name_at = at + 2 + cb_base;
        let name = le16(bytes, name_at).and_then(|cch| {
            let cch = cch as usize;
            if cch == 0 || name_at + 2 + cch * 2 > bytes.len() {
                return None;
            }
            let units: Vec<u16> = (0..cch)
                .filter_map(|k| le16(bytes, name_at + 2 + k * 2))
                .collect();
            Some(String::from_utf16_lossy(&units))
        });
        // The style's own paragraph properties are its first UPX: a record
        // count, then a two-byte length and a grpprl each, after the name and
        // its null.
        let cupx = le16(bytes, at + 8).unwrap_or(0) as usize;
        let upx = name_at + 2 + le16(bytes, name_at).unwrap_or(0) as usize * 2 + 2;
        let mut facts = StyleFacts {
            name,
            // The kind of style is the low four bits, and the style it is based on
            // the rest; 0xFFF is none.
            base: le16(bytes, at + 4).unwrap_or(u16::MAX) >> 4,
            ..StyleFacts::default()
        };
        let paragraph_style = le16(bytes, at + 4).is_some_and(|word| word & 0xF == 1);
        if cupx > 0 {
            if let Some(grpprl) =
                le16(bytes, upx).and_then(|cb| bytes.get(upx + 2..upx + 2 + cb as usize))
            {
                let (paragraph, _) = paragraph_properties(grpprl);
                facts.ilfo = paragraph.ilfo;
                facts.ilvl = paragraph.ilvl;
                facts.paragraph = paragraph;
                // Its words' properties are the next, at an even place.
                let next = upx + 2 + grpprl.len().next_multiple_of(2);
                let words = le16(bytes, next)
                    .and_then(|cb| bytes.get(next + 2..next + 2 + cb as usize))
                    .filter(|_| paragraph_style);
                facts.character = words.map(character_properties).unwrap_or_default();
            }
        }
        styles.push(facts);
        at = at.saturating_add(2 + cb_std as usize);
    }
    let own: Vec<(ParagraphFacts, CharacterFacts, u16)> = styles
        .iter()
        .map(|style| (style.paragraph, style.character, style.base))
        .collect();
    for style in &mut styles {
        let (paragraph, character) = (&mut style.paragraph, &mut style.character);
        let mut base = style.base;
        // A style is at most a few steps from the one it all rests on.
        for _ in 0..12 {
            let Some((of, words, next)) = own.get(usize::from(base)) else {
                break;
            };
            paragraph.align = paragraph.align.or(of.align);
            paragraph.before = paragraph.before.or(of.before);
            paragraph.after = paragraph.after.or(of.after);
            paragraph.line = paragraph.line.or(of.line);
            character.bold_state = character.bold_state.or(words.bold_state);
            character.italic_state = character.italic_state.or(words.italic_state);
            character.size = character.size.or(words.size);
            character.font = character.font.or(words.font);
            character.color = character.color.or(words.color);
            base = *next;
        }
        character.font = character.font.or(font);
    }
    styles
}

/// Every PAPX run the document's FKPs describe.
fn papx_runs(word: &[u8], table: &[u8], fib: &Fib, guard: &Guard<'_>) -> Result<Vec<PapxRun>> {
    if fib.lcb_papx == 0 {
        return Ok(Vec::new());
    }
    let Some(plc) = table.get(fib.fc_papx as usize..fib.fc_papx as usize + fib.lcb_papx as usize)
    else {
        return Ok(Vec::new());
    };
    if plc.len() < 4 {
        return Ok(Vec::new());
    }
    // `PlcBtePapx`: n+1 file offsets, then n page numbers (the low 22 bits name
    // the 512-byte FKP page).
    let n = (plc.len() - 4) / 8;
    let mut runs = Vec::new();
    // Each page of properties is named once, so there are no more of them than the
    // stream has pages: a table that names one page a million times is not read.
    for index in 0..n.min(word.len() / 512) {
        if index.is_multiple_of(64) {
            guard.check("reading a legacy Word paragraph property")?;
        }
        let page = (le32(plc, 4 * (n + 1) + 4 * index).unwrap_or(0) & 0x003F_FFFF) as usize;
        let Some(fkp) = word.get(page * 512..page * 512 + 512) else {
            continue;
        };
        let crun = fkp[511] as usize;
        if crun == 0 || crun > 39 {
            continue;
        }
        for k in 0..crun {
            let (Some(fc_start), Some(fc_end)) = (le32(fkp, 4 * k), le32(fkp, 4 * (k + 1))) else {
                continue;
            };
            let Some(&bx) = fkp.get(4 * (crun + 1) + k * 13) else {
                continue;
            };
            let at = bx as usize * 2;
            let Some(&first) = fkp.get(at) else {
                continue;
            };
            // A zero length byte means the real length is the next byte, doubled.
            let (length, start) = if first == 0 {
                (fkp.get(at + 1).copied().unwrap_or(0) as usize * 2, at + 2)
            } else {
                (first as usize, at + 1)
            };
            let Some(grpprl) = fkp.get(start..start + length) else {
                continue;
            };
            if grpprl.len() < 2 || fc_end as usize <= fc_start as usize {
                continue;
            }
            let (facts, row) = paragraph_properties(grpprl);
            runs.push(PapxRun {
                fc_start: fc_start as usize,
                fc_end: fc_end as usize,
                facts,
                row,
            });
        }
    }
    Ok(runs)
}

/// What a run's `CHPX` says that the model can hold: whether it is bold, the
/// size it is set in, in points, and where a picture's records are.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CharacterFacts {
    bold: bool,
    italic: bool,
    /// What `sprmCFBold` and `sprmCFItalic` hold: off, on, as the style, not as the
    /// style.
    pub(crate) bold_state: Option<u8>,
    pub(crate) italic_state: Option<u8>,
    pub(crate) size: Option<f64>,
    /// `sprmCRgFtc0`: a number in the font table.
    pub(crate) font: Option<u16>,
    pub(crate) color: Option<[u8; 3]>,
    /// `sprmCPicLocation`: the offset in the Data stream of the `PICF` a picture
    /// character stands for.
    pic_location: Option<u32>,
}

/// One CHPX run: the `WordDocument` byte range it covers and its facts.
pub(crate) struct ChpxRun {
    fc_start: usize,
    fc_end: usize,
    pub(crate) facts: CharacterFacts,
}

/// Every CHPX run the document's FKPs describe.
///
/// `PlcfBteChpx` names the 512-byte FKP pages the character properties live
/// on: a page holds `crun` runs, their byte ranges and one offset each into a
/// `CHPX` — a length byte (or, when it is zero, the next byte doubled) and the
/// grpprl the run's properties are stored in.
fn chpx_runs(word: &[u8], table: &[u8], fib: &Fib, guard: &Guard<'_>) -> Result<Vec<ChpxRun>> {
    if fib.lcb_chpx == 0 {
        return Ok(Vec::new());
    }
    let Some(plc) = table.get(fib.fc_chpx as usize..fib.fc_chpx as usize + fib.lcb_chpx as usize)
    else {
        return Ok(Vec::new());
    };
    if plc.len() < 4 {
        return Ok(Vec::new());
    }
    // `PlcBteChpx`: n+1 file offsets, then n page numbers.
    let n = (plc.len() - 4) / 8;
    let mut runs = Vec::new();
    // Each page of properties is named once, so there are no more of them than the
    // stream has pages: a table that names one page a million times is not read.
    for index in 0..n.min(word.len() / 512) {
        if index.is_multiple_of(64) {
            guard.check("reading a legacy Word character property")?;
        }
        let page = (le32(plc, 4 * (n + 1) + 4 * index).unwrap_or(0) & 0x003F_FFFF) as usize;
        let Some(fkp) = word.get(page * 512..page * 512 + 512) else {
            continue;
        };
        let crun = fkp[511] as usize;
        if crun == 0 || crun > 101 {
            continue;
        }
        for k in 0..crun {
            let (Some(fc_start), Some(fc_end)) = (le32(fkp, 4 * k), le32(fkp, 4 * (k + 1))) else {
                continue;
            };
            let Some(&offset) = fkp.get(4 * (crun + 1) + k) else {
                continue;
            };
            let at = offset as usize * 2;
            let Some(&first) = fkp.get(at) else {
                continue;
            };
            let (length, start) = if first == 0 {
                (fkp.get(at + 1).copied().unwrap_or(0) as usize * 2, at + 2)
            } else {
                (first as usize, at + 1)
            };
            let Some(grpprl) = fkp.get(start..start + length) else {
                continue;
            };
            if fc_end as usize <= fc_start as usize {
                continue;
            }
            runs.push(ChpxRun {
                fc_start: fc_start as usize,
                fc_end: fc_end as usize,
                facts: character_properties(grpprl),
            });
        }
    }
    Ok(runs)
}

/// The colours `sprmCIco` counts, from one.
const ICO: [[u8; 3]; 16] = [
    [0, 0, 0],
    [0, 0, 255],
    [0, 255, 255],
    [0, 255, 0],
    [255, 0, 255],
    [255, 0, 0],
    [255, 255, 0],
    [255, 255, 255],
    [0, 0, 128],
    [0, 128, 128],
    [0, 128, 0],
    [128, 0, 128],
    [128, 0, 0],
    [128, 128, 0],
    [128, 128, 128],
    [192, 192, 192],
];

/// Read the character properties out of a CHPX grpprl: `sprmCFBold`,
/// `sprmCFItalic` and `sprmCHps` are the three the model can hold.
fn character_properties(grpprl: &[u8]) -> CharacterFacts {
    let mut facts = CharacterFacts::default();
    let mut at = 0usize;
    while at + 2 <= grpprl.len() {
        let sprm = le16(grpprl, at).unwrap_or(0);
        let spra = (sprm >> 13) & 7;
        let (length, header) = match spra {
            6 => (grpprl.get(at + 2).copied().unwrap_or(0) as usize, 3),
            0 | 1 => (1, 2),
            2 | 4 | 5 => (2, 2),
            3 => (4, 2),
            _ => (3, 2),
        };
        let Some(operand) = grpprl.get(at + header..at + header + length) else {
            break;
        };
        match sprm {
            // `sprmCFBold` and `sprmCFItalic`: 1 is on, 0 is off; 128
            // (`use style`) and 129 (`invert style`) state nothing the
            // stylesheet here says.
            0x0835 => {
                facts.bold_state = operand.first().copied();
                facts.bold = facts.bold_state == Some(1);
            }
            0x0836 => {
                facts.italic_state = operand.first().copied();
                facts.italic = facts.italic_state == Some(1);
            }
            // `sprmCHps`: half-points.
            0x4A43 => {
                facts.size = le16(operand, 0)
                    .filter(|half| *half > 0)
                    .map(|half| half as f64 / 2.0);
            }
            0x4A4F => facts.font = le16(operand, 0),
            // `sprmCCv`: a colour whose last byte says it is the window's.
            0x6870 => {
                if let &[r, g, b, 0] = operand {
                    facts.color = Some([r, g, b]);
                }
            }
            // `sprmCIco`: one of sixteen.
            0x2A42 => {
                facts.color = operand
                    .first()
                    .and_then(|index| ICO.get(usize::from(*index).checked_sub(1)?))
                    .copied();
            }
            // `sprmCPicLocation`: where the picture's records are in the Data
            // stream. The stream's first picture sits at 0, so zero is a
            // location and not an absence.
            0x6A03 => facts.pic_location = le32(operand, 0),
            _ => {}
        }
        at += header + length;
    }
    facts
}

/// Read the paragraph properties out of a PAPX grpprl: its style index, the two
/// table flags, and the row's cell layout when the mark ends a row.
fn paragraph_properties(grpprl: &[u8]) -> (ParagraphFacts, Option<RowGrid>) {
    let mut facts = ParagraphFacts {
        istd: le16(grpprl, 0).unwrap_or(0),
        ..Default::default()
    };
    let mut row = None;
    let mut at = 2;
    while at + 2 <= grpprl.len() {
        let sprm = le16(grpprl, at).unwrap_or(0);
        let spra = (sprm >> 13) & 7;
        // Most variable-length sprms carry a one-byte length; `TDefTable` and
        // the tab sprms carry two.
        let (length, header) = match spra {
            6 if matches!(sprm, 0xD608 | 0xC615 | 0xC60D) => {
                (le16(grpprl, at + 2).unwrap_or(0) as usize, 4)
            }
            6 => (grpprl.get(at + 2).copied().unwrap_or(0) as usize, 3),
            0 | 1 => (1, 2),
            2 | 4 | 5 => (2, 2),
            3 => (4, 2),
            _ => (3, 2),
        };
        let Some(operand) = grpprl.get(at + header..at + header + length) else {
            break;
        };
        match sprm {
            0x2416 => facts.in_table = operand.first().is_some_and(|b| b & 1 != 0),
            0x2417 => facts.row_end = operand.first().is_some_and(|b| b & 1 != 0),
            0x460B => facts.ilfo = le16(operand, 0),
            0x260A => facts.ilvl = operand.first().copied(),
            0xD608 => row = row_grid(operand),
            // `sprmPJc80` and `sprmPJc`.
            0x2403 | 0x2461 => facts.align = operand.first().copied(),
            0xA413 => facts.before = le16(operand, 0),
            0xA414 => facts.after = le16(operand, 0),
            // `sprmPDyaLine`, when it counts lines and is not a height.
            0x6412 if le16(operand, 2) == Some(1) => {
                facts.line = le16(operand, 0).filter(|line| (1..=2_400).contains(line));
            }
            _ => {}
        }
        at += header + length;
    }
    (facts, row)
}

/// A `TDefTableOperand`: the cell count, the boundaries between cells and one
/// 20-byte cell block each. The boundaries are what give a cell its width, so a
/// cell covering two columns is simply twice as wide as its narrowest sibling.
fn row_grid(operand: &[u8]) -> Option<RowGrid> {
    let cells = *operand.first()? as usize;
    if cells == 0 || cells > 32 {
        return None;
    }
    let flags_at = 1 + 2 * (cells + 1);
    if operand.len() < flags_at + 20 * cells {
        return None;
    }
    let boundaries: Vec<i32> = (0..=cells)
        .map(|k| le16(operand, 1 + 2 * k).unwrap_or(0) as i16 as i32)
        .collect();
    let flags: Vec<u16> = (0..cells)
        .map(|k| le16(operand, flags_at + 20 * k).unwrap_or(0))
        .collect();
    Some(RowGrid { boundaries, flags })
}

/// Which of the runs whose `WordDocument` byte ranges are `ranges` covers each
/// character position. Positions no run describes keep `u32::MAX`.
fn runs_by_character(
    ranges: &[(usize, usize)],
    pieces: &[Piece],
    characters: usize,
    guard: &Guard<'_>,
) -> pdfextractor_limits::Result<Vec<u32>> {
    let mut by_character = vec![u32::MAX; characters];
    // Every range is held against every piece, and ranges may overlap: the clock is
    // read by the work done, not by the range.
    let mut work = 0usize;
    for (index, &(fc_start, fc_end)) in ranges.iter().enumerate() {
        for piece in pieces {
            work += 1;
            if work >= 1 << 20 {
                guard.check("matching legacy Word properties to their text")?;
                work = 0;
            }
            let width = if piece.compressed { 1 } else { 2 };
            let piece_end = piece.fc + piece.ccp as usize * width;
            let start = fc_start.max(piece.fc);
            let end = fc_end.min(piece_end);
            if end <= start {
                continue;
            }
            let cp_start = piece.cp as usize + (start - piece.fc) / width;
            let cp_end = piece.cp as usize + (end - piece.fc) / width;
            let covered = cp_start.min(characters)..cp_end.min(characters);
            if let Some(slots) = by_character.get_mut(covered) {
                work += slots.len();
                slots.fill(index as u32);
            }
        }
    }
    Ok(by_character)
}

/// Which PAPX run covers each character position.
fn facts_by_character(
    runs: &[PapxRun],
    pieces: &[Piece],
    characters: usize,
    guard: &Guard<'_>,
) -> pdfextractor_limits::Result<Vec<u32>> {
    let ranges: Vec<(usize, usize)> = runs.iter().map(|run| (run.fc_start, run.fc_end)).collect();
    runs_by_character(&ranges, pieces, characters, guard)
}

/// Which CHPX run covers each character position: the piece table turns the
/// file offsets a run's FKP covers into the positions it sits at.
fn character_facts_by_position(
    runs: &[ChpxRun],
    pieces: &[Piece],
    characters: usize,
    guard: &Guard<'_>,
) -> pdfextractor_limits::Result<Vec<u32>> {
    let ranges: Vec<(usize, usize)> = runs.iter().map(|run| (run.fc_start, run.fc_end)).collect();
    runs_by_character(&ranges, pieces, characters, guard)
}

/// Most columns a Word table can have.
const MAX_COLUMNS: usize = 63;

/// Assemble the rows' cells into one grid: a row's cell widths come from its
/// boundaries, and a vertical merge's continuation is covered by the cell that
/// started it, which grows its row span.
fn build_table(rows: Vec<(Vec<String>, Option<RowGrid>)>) -> DocTable {
    let spans: Vec<Vec<usize>> = rows
        .iter()
        .map(|(cells, grid)| {
            let mut spans = vec![1usize; cells.len()];
            if let Some(grid) = grid {
                if grid.boundaries.len() == cells.len() + 1 && !cells.is_empty() {
                    let widths: Vec<i32> = grid
                        .boundaries
                        .windows(2)
                        .map(|pair| pair[1] - pair[0])
                        .collect();
                    let narrowest = widths
                        .iter()
                        .copied()
                        .filter(|width| *width > 0)
                        .min()
                        .unwrap_or(1)
                        .max(1);
                    for (slot, width) in spans.iter_mut().zip(widths.iter()) {
                        *slot = ((*width as f64 / narrowest as f64).round() as usize).max(1);
                    }
                    // Word draws no more columns than this. A row that seems to need
                    // more has a sliver of a cell in it — a border's width, a rounding
                    // — and measuring the others in slivers says nothing.
                    if spans.iter().sum::<usize>() > MAX_COLUMNS {
                        spans.fill(1);
                    }
                }
            }
            spans
        })
        .collect();
    let cols = spans
        .iter()
        .map(|row| row.iter().sum::<usize>())
        .max()
        .unwrap_or(0);
    let mut cells: Vec<DocCell> = Vec::new();
    let mut open: Vec<Option<usize>> = vec![None; cols];
    for (row_index, ((texts, grid), row_spans)) in rows.iter().zip(spans.iter()).enumerate() {
        let flags = grid.as_ref().map(|g| g.flags.as_slice()).unwrap_or(&[]);
        let mut column = 0usize;
        for (slot, text) in texts.iter().enumerate() {
            let span = row_spans.get(slot).copied().unwrap_or(1).max(1);
            let flag = flags.get(slot).copied().unwrap_or(0);
            let continues = flag & 0x0020 != 0;
            let starts = flag & 0x0040 != 0;
            if continues && !starts {
                if let Some(Some(above)) = open.get(column) {
                    cells[*above].row_span += 1;
                }
            } else {
                cells.push(DocCell {
                    text: text.clone(),
                    row: row_index,
                    col: column,
                    row_span: 1,
                    col_span: span,
                });
                if starts {
                    if let Some(slot) = open.get_mut(column) {
                        *slot = Some(cells.len() - 1);
                    }
                }
            }
            column += span;
        }
    }
    DocTable {
        rows: rows.len(),
        cols,
        cells,
    }
}

/// One run of characters: where it starts in `WordDocument`, and whether it is
/// stored as 8-bit bytes or UTF-16.
struct Piece {
    /// Character position the run starts at, counted over the whole character
    /// stream — the body and every subdocument that follows it.
    cp: u32,
    /// Byte offset of the run in the `WordDocument` stream. The piece table
    /// stores 8-bit text at twice this offset; the FKP's FCs are byte offsets,
    /// so this is the one both are compared in.
    fc: usize,
    /// Number of character positions the run covers.
    ccp: u32,
    compressed: bool,
}

/// The character positions of `from`..`to` in the stream.
///
/// The piece table covers the body *and* the subdocuments after it (footnotes,
/// headers and footers, comments, endnotes) as one run of character positions,
/// so any of them can be read from its position alone.
fn text_in_range(
    word: &[u8],
    pieces: &[Piece],
    from: u32,
    to: u32,
    guard: &Guard<'_>,
) -> pdfextractor_limits::Result<Vec<char>> {
    // The Fib's counts are a claim: reserving what they say can ask for a
    // multi-gigabyte vector before a byte is decoded, so the reservation is
    // clamped to what the stream could hold.
    let claimed = to.saturating_sub(from) as usize;
    let mut chars = Vec::with_capacity(claimed.min(word.len()));
    for (index, piece) in pieces.iter().enumerate() {
        if index.is_multiple_of(4096) {
            guard.check("reading a legacy Word piece")?;
        }
        let piece_end = piece.cp + piece.ccp;
        if piece_end <= from {
            continue;
        }
        if piece.cp >= to {
            break;
        }
        let start = from.saturating_sub(piece.cp);
        let end = to.min(piece_end) - piece.cp;
        // Every character is one byte of the stream or two, so a piece table whose
        // pieces give more characters than that names the same bytes over and over.
        let total = chars.len() as u64 + u64::from(end - start);
        if total > word.len() as u64 {
            return Err(pdfextractor_limits::LimitError::DocumentTooLarge {
                actual: total,
                limit: word.len() as u64,
            });
        }
        decode_piece(word, piece, start, end, &mut chars);
    }
    Ok(chars)
}

/// Parse the piece table (`Clx`) into the runs of the character stream.
fn piece_table(table: &[u8], fib: &Fib) -> Result<Vec<Piece>> {
    let clx = table
        .get(fib.fc_clx as usize..fib.fc_clx as usize + fib.lcb_clx as usize)
        .context("piece table lies outside the table stream")?;

    // A `Clx` is a sequence of `Prc` entries (0x01) followed by one `Pcdt`
    // (0x02). The formatting blocks are skipped; only the piece descriptors
    // matter here.
    let mut i = 0usize;
    while clx.get(i) == Some(&0x01) {
        let cb = le16(clx, i + 1).unwrap_or(0) as usize;
        i = i
            .checked_add(3 + cb)
            .context("truncated Prc in piece table")?;
    }
    if clx.get(i) != Some(&0x02) {
        bail!("piece table has no Pcdt entry");
    }
    let lcb = le32(clx, i + 1).unwrap_or(0) as usize;
    let plc = clx
        .get(i + 5..i + 5 + lcb)
        .context("truncated Pcdt in piece table")?;

    // `PlcPcd`: n+1 character positions (CPs), then n 8-byte descriptors.
    if plc.len() < 4 {
        bail!("piece table is too small");
    }
    let n = (plc.len() - 4) / 12;
    if n == 0 {
        return Ok(Vec::new());
    }
    let cps: Vec<u32> = (0..=n).map(|k| le32(plc, 4 * k).unwrap_or(0)).collect();
    let pcd_base = 4 * (n + 1);

    let mut pieces = Vec::with_capacity(n);
    for k in 0..n {
        let pcd = &plc[pcd_base + 8 * k..pcd_base + 8 * (k + 1)];
        let fc = le32(pcd, 2).unwrap_or(0);
        let compressed = fc & 0x4000_0000 != 0;
        let fc_fc = (fc & 0x3FFF_FFFF) as usize;
        pieces.push(Piece {
            cp: cps[k],
            // In the compressed form the stored byte offset is doubled.
            fc: if compressed { fc_fc / 2 } else { fc_fc },
            ccp: cps[k + 1].saturating_sub(cps[k]),
            compressed,
        });
    }
    Ok(pieces)
}

/// Append character positions `start`..`end` of a piece (relative to the piece)
/// to `out`.
fn decode_piece(word: &[u8], piece: &Piece, start: u32, end: u32, out: &mut Vec<char>) {
    if end <= start {
        return;
    }
    if piece.compressed {
        let slice = word
            .get(piece.fc + start as usize..piece.fc + end as usize)
            .unwrap_or(&[]);
        for &b in slice {
            out.push(cp1252(b));
        }
    } else {
        let Some(slice) = word.get(piece.fc + start as usize * 2..piece.fc + end as usize * 2)
        else {
            return;
        };
        let units: Vec<u16> = slice
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        // The document's positions count UTF-16 units, and every property is found
        // by position: a character outside the basic plane is one character and
        // two positions, so its second is held by a filler no reading keeps.
        for unit in char::decode_utf16(units) {
            let c = unit.unwrap_or(char::REPLACEMENT_CHARACTER);
            out.push(c);
            if c.len_utf16() == 2 {
                out.push(FILLER);
            }
        }
    }
}

/// The first `count` comment texts in the annotation stories of `chars`.
///
/// A comment is a story of the character stream, and a story opens with a
/// control character (`0x05` for an annotation). Word stores as many stories as
/// the document has notes of each kind, so the count from `PlcfandRef` is what
/// says whether a `0x05` story is a comment at all — without it, macro text
/// could be mistaken for one.
fn comment_stories(chars: &[char], count: usize) -> Vec<String> {
    const STORY_START: char = '\u{0005}';
    let mut stories = Vec::new();
    let mut current: Option<String> = None;
    for &c in chars {
        if c == STORY_START {
            if let Some(story) = current.take() {
                stories.push(story);
            }
            current = Some(String::new());
            continue;
        }
        if let Some(story) = current.as_mut() {
            story.push(c);
        }
    }
    if let Some(story) = current {
        stories.push(story);
    }
    stories
        .into_iter()
        .take(count)
        .filter_map(|story| {
            let text = structure(&story.chars().collect::<Vec<_>>())
                .iter()
                .filter_map(|item| match item {
                    DocItem::Text { text, .. } => Some(text.clone()),
                    DocItem::Picture { .. } | DocItem::Table { .. } => None,
                })
                .collect::<Vec<_>>()
                .join(" ");
            if text.trim().is_empty() {
                None
            } else {
                Some(text)
            }
        })
        .collect()
}

/// Decode one byte of a compressed piece.
///
/// Word stores 8-bit text in the document's code page. CP1252 is the common case
/// and the only one that differs from Latin-1 in the 0x80..0x9F range, where the
/// punctuation that matters (curly quotes, dashes) lives.
fn cp1252(byte: u8) -> char {
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}',
        '\u{017D}', '\u{008F}', '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}',
        '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}',
        '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
    ];
    match byte {
        0x80..=0x9F => HIGH[(byte - 0x80) as usize],
        _ => byte as char,
    }
}

pub(crate) fn le16(data: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        data.get(offset..offset + 2)?.try_into().ok()?,
    ))
}

pub(crate) fn le32(data: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        data.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Size is checked before the container is opened, so an oversized input
    /// is refused by name rather than by a failing parse.
    #[test]
    fn a_custom_input_budget_is_enforced() {
        let budget = pdfextractor_limits::Limits {
            max_input_bytes: 4,
            ..pdfextractor_limits::Limits::default()
        };
        let error = DocDocument::parse_bytes_with_limits(b"\xd0\xcf\x11\xe0 longer", budget)
            .expect_err("the input is longer than four bytes");
        assert!(error.to_string().contains("limit is 4 bytes"), "{error}");
    }

    /// The container, piece table and character stream each check the clock, so
    /// a spent deadline refuses the file before anything is opened.
    #[test]
    fn a_spent_deadline_is_enforced() {
        let budget = pdfextractor_limits::Limits {
            timeout: std::time::Duration::ZERO,
            ..pdfextractor_limits::Limits::default()
        };
        let error = DocDocument::parse_bytes_with_limits(b"\xd0\xcf\x11\xe0", budget)
            .expect_err("the deadline is spent");
        assert!(error.to_string().contains("timed out"), "{error}");
    }

    fn text_of(items: &[DocItem]) -> String {
        items
            .iter()
            .filter_map(|i| match i {
                DocItem::Text { text, .. } => Some(text.as_str()),
                DocItem::Picture { .. } | DocItem::Table { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn paragraphs_split_on_the_paragraph_mark() {
        let chars: Vec<char> = "one\r\r two \rthree".chars().collect();
        let items = structure(&chars);
        assert_eq!(
            items,
            vec![
                DocItem::Text {
                    text: "one".into(),
                    label: "paragraph".into(),
                    level: None,
                    marker: None,
                    hyperlink: None,
                    formatting: DocFormat::default(),
                },
                DocItem::Text {
                    text: "two".into(),
                    label: "paragraph".into(),
                    level: None,
                    marker: None,
                    hyperlink: None,
                    formatting: DocFormat::default(),
                },
                DocItem::Text {
                    text: "three".into(),
                    label: "paragraph".into(),
                    level: None,
                    marker: None,
                    hyperlink: None,
                    formatting: DocFormat::default(),
                },
            ]
        );
    }

    #[test]
    fn a_field_instruction_is_not_document_text() {
        // `PAGE` is the instruction, `7` the printed result.
        let chars: Vec<char> = "\u{13} PAGE \\* MERGEFORMAT \u{14}7\u{15}\r"
            .chars()
            .collect();
        let items = structure(&chars);
        assert_eq!(text_of(&items), "7");
        assert!(!text_of(&items).contains("MERGEFORMAT"));
    }

    #[test]
    fn a_nested_field_instruction_is_dropped_and_its_result_kept() {
        let chars: Vec<char> = "\u{13}IF\u{14}\u{13}REF x\u{14}42\u{15} is the answer\u{15}\r"
            .chars()
            .collect();
        let items = structure(&chars);
        assert_eq!(text_of(&items), "42 is the answer");
    }

    #[test]
    fn a_field_with_only_a_picture_yields_a_picture_not_text() {
        let chars: Vec<char> = "\u{13} EMBED opendocument.MathDocument.1 \u{14}\u{01}\u{15}\r"
            .chars()
            .collect();
        let items = structure(&chars);
        assert_eq!(items, vec![DocItem::Picture { image: None }]);
    }

    #[test]
    fn cell_marks_become_tabs_and_control_bytes_are_dropped() {
        let chars: Vec<char> = "a\u{07}b\u{0c}c\u{1f}d\u{00a0}e".chars().collect();
        let items = structure(&chars);
        // The cell mark is a tab, the page break ends the paragraph, the
        // optional hyphen vanishes and the non-breaking space survives.
        assert_eq!(text_of(&items), "a\tb\ncd\u{00a0}e");
    }

    #[test]
    fn a_drawn_object_is_reported_as_a_picture() {
        let chars: Vec<char> = "text\r\u{08}\u{01}\r".chars().collect();
        let items = structure(&chars);
        assert_eq!(
            items[0],
            DocItem::Text {
                text: "text".into(),
                label: "paragraph".into(),
                level: None,
                marker: None,
                hyperlink: None,
                formatting: DocFormat::default(),
            }
        );
        assert_eq!(items[1], DocItem::Picture { image: None });
    }

    /// The Fib's character count is a claim, and so is every piece: neither may ask
    /// for more characters than the stream has bytes.
    #[test]
    fn pieces_that_repeat_the_same_bytes_are_refused() {
        let word = vec![b'a'; 1_000];
        let pieces: Vec<Piece> = (0..1_000u32)
            .map(|k| Piece {
                cp: k * 1_000,
                fc: 0,
                ccp: 1_000,
                compressed: true,
            })
            .collect();
        let error = text_in_range(&word, &pieces, 0, u32::MAX, &Guard::unbudgeted())
            .expect_err("a million characters from a thousand bytes");
        assert!(
            matches!(
                error,
                pdfextractor_limits::LimitError::DocumentTooLarge { .. }
            ),
            "{error:?}"
        );
        let text = text_in_range(&word, &pieces[..1], 0, u32::MAX, &Guard::unbudgeted());
        assert_eq!(text.expect("one piece").len(), 1_000);
    }

    /// Properties are found by position, and an emoji is one character and two
    /// positions: what follows it must still find its own.
    #[test]
    fn a_character_of_two_units_keeps_its_two_positions() {
        let word: Vec<u8> = "a\u{1F600}b"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let piece = Piece {
            cp: 0,
            fc: 0,
            ccp: 4,
            compressed: false,
        };
        let chars = text_in_range(&word, &[piece], 0, 4, &Guard::unbudgeted()).expect("text");
        assert_eq!(chars, ['a', '\u{1F600}', FILLER, 'b']);
        let items = structure(&chars);
        assert!(
            matches!(&items[..], [DocItem::Text { text, .. }] if text == "a\u{1F600}b"),
            "{items:?}"
        );
    }

    /// One location named by many characters is found once and charged each time it
    /// is copied, so a small file cannot repeat a picture past the document's total.
    #[test]
    fn a_repeated_picture_is_charged_to_the_document() {
        let mut data = vec![0u8; PICF_LENGTH];
        data.extend_from_slice(&(0x6E0u16 << 4).to_le_bytes());
        data.extend_from_slice(&0xF01Eu16.to_le_bytes());
        data.extend_from_slice(&1_017u32.to_le_bytes());
        data.extend(std::iter::repeat_n(7u8, 1_017));
        let locations = vec![Place::Data(0); 100];
        let blank = || vec![DocItem::Picture { image: None }; 100];

        let mut items = blank();
        let limits = pdfextractor_limits::Limits::default();
        fill(&data, &locations, &mut items, &limits).expect("within the budget");
        assert!(items.iter().all(
            |item| matches!(item, DocItem::Picture { image: Some(i) } if i.data.len() == 1_000)
        ));

        let small = pdfextractor_limits::Limits {
            max_document_bytes: 50_000,
            ..limits
        };
        fill(&data, &locations, &mut blank(), &small)
            .expect_err("a hundred copies pass fifty kilobytes");
    }

    /// A cell one twip wide does not make its neighbours thousands of columns wide.
    #[test]
    fn a_sliver_of_a_cell_does_not_widen_the_table() {
        let row = |boundaries: Vec<i32>| {
            let cells = vec!["x".to_string(); boundaries.len() - 1];
            (
                cells,
                Some(RowGrid {
                    boundaries,
                    flags: Vec::new(),
                }),
            )
        };
        let table = build_table(vec![row(vec![0, 1, 9_000, 18_000])]);
        assert_eq!((table.cols, table.cells.len()), (3, 3));
        let table = build_table(vec![row(vec![0, 1_000, 3_000])]);
        assert_eq!(table.cols, 3, "a cell twice as wide still spans two");
    }

    /// A comment is a story of the character stream; the count from the Fib is
    /// what says whether a `0x05` story is a comment at all.
    #[test]
    fn comment_stories_are_split_on_the_story_marker() {
        let chars: Vec<char> = "\u{5}First comment.\r\r\u{5}Second comment.\r\u{5}Third.\r"
            .chars()
            .collect();
        assert_eq!(
            comment_stories(&chars, 2),
            vec!["First comment.".to_string(), "Second comment.".to_string()]
        );
        // A document with no comments reports none, whatever the stream holds.
        assert!(comment_stories(&chars, 0).is_empty());
    }

    #[test]
    fn a_hyperlink_field_is_its_own_item_with_the_url() {
        let chars: Vec<char> =
            "Before \u{13} HYPERLINK \"https://example.com/filing\" \u{14}The filing\u{15} after.\r"
                .chars()
                .collect();
        let items = structure(&chars);
        let [before, link, after] = items.as_slice() else {
            panic!("expected three items, got {items:#?}");
        };
        assert_eq!(
            before,
            &DocItem::Text {
                text: "Before".into(),
                label: "paragraph".into(),
                level: None,
                marker: None,
                hyperlink: None,
                formatting: DocFormat::default(),
            }
        );
        assert_eq!(
            link,
            &DocItem::Text {
                text: "The filing".into(),
                label: "paragraph".into(),
                level: None,
                marker: None,
                hyperlink: Some("https://example.com/filing".into()),
                formatting: DocFormat::default(),
            }
        );
        assert_eq!(
            after,
            &DocItem::Text {
                text: "after.".into(),
                label: "paragraph".into(),
                level: None,
                marker: None,
                hyperlink: None,
                formatting: DocFormat::default(),
            }
        );
    }

    #[test]
    fn a_list_style_names_its_marker() {
        // `List Bullet` and `List Number` are the fixture's styles: its list
        // tables name no level text, so the marker is the style's own.
        let chars: Vec<char> = "First bullet\rSecond bullet\rNumbered one\rNumbered two\r"
            .chars()
            .collect();
        let facts: Vec<u32> = vec![0; chars.len()];
        let styles = vec![
            StyleFacts::default(),
            StyleFacts {
                name: Some("List Number".into()),
                ilfo: Some(4),
                ilvl: Some(0),
                ..StyleFacts::default()
            },
            StyleFacts {
                name: Some("List Bullet".into()),
                ilfo: Some(1),
                ilvl: Some(0),
                ..StyleFacts::default()
            },
        ];
        // `First bullet\r` and `Second bullet\r` are 13 and 14 characters, so
        // the numbered pair starts at 27.
        let runs: Vec<PapxRun> = [(0usize, 2u32), (27usize, 1u32)]
            .into_iter()
            .map(|(at, istd)| PapxRun {
                fc_start: at,
                fc_end: usize::MAX,
                facts: ParagraphFacts {
                    istd: istd as u16,
                    ..ParagraphFacts::default()
                },
                row: None,
            })
            .collect();
        let mut facts = facts;
        for slot in facts.iter_mut().take(27) {
            *slot = 0;
        }
        for slot in facts.iter_mut().skip(27) {
            *slot = 1;
        }
        let items = structure_with(
            &chars,
            &runs,
            &facts,
            &[],
            &[],
            &styles,
            &Guard::unbudgeted(),
        )
        .expect("no budget refuses nothing")
        .0;
        let texts: Vec<(&str, Option<&str>)> = items
            .iter()
            .filter_map(|item| match item {
                DocItem::Text {
                    text,
                    label,
                    marker,
                    ..
                } if label == "list_item" => Some((text.as_str(), marker.as_deref())),
                _ => None,
            })
            .collect();
        assert_eq!(
            texts,
            vec![
                ("First bullet", Some("\u{F0B7}")),
                ("Second bullet", Some("\u{F0B7}")),
                ("Numbered one", Some("1.")),
                ("Numbered two", Some("2.")),
            ]
        );
    }

    #[test]
    fn a_style_name_says_which_headings_a_paragraph_has() {
        assert_eq!(
            style_label(Some("Title")),
            ("section_header".to_string(), None)
        );
        assert_eq!(
            style_label(Some("Heading 2")),
            ("section_header".to_string(), Some(2))
        );
        assert_eq!(
            style_label(Some("List Bullet")),
            ("paragraph".to_string(), None)
        );
        assert_eq!(style_label(None), ("paragraph".to_string(), None));
    }

    #[test]
    fn a_row_grid_gives_a_wide_cell_its_columns() {
        // The fixture's rows: boundaries in twips, and the vertical-merge bits
        // on the row that starts the merge (0x60) and the rows that continue it
        // (0x20).
        let rows = vec![
            (
                vec!["Region".to_string(), "Revenue".to_string()],
                Some(RowGrid {
                    boundaries: vec![-108, 2772, 8532],
                    flags: vec![0, 0],
                }),
            ),
            (
                vec!["North South".to_string(), "42".to_string(), "7".to_string()],
                Some(RowGrid {
                    boundaries: vec![-108, 2772, 5652, 8532],
                    flags: vec![0x0060, 0, 0],
                }),
            ),
            (
                vec![String::new(), "18".to_string(), "3".to_string()],
                Some(RowGrid {
                    boundaries: vec![-108, 2772, 5652, 8532],
                    flags: vec![0x0020, 0, 0],
                }),
            ),
        ];
        let table = build_table(rows);
        assert_eq!((table.rows, table.cols), (3, 3));
        let cell = |text: &str| table.cells.iter().find(|c| c.text == text).unwrap();
        assert_eq!((cell("Region").row, cell("Region").col), (0, 0));
        assert_eq!((cell("Revenue").col, cell("Revenue").col_span), (1, 2));
        assert_eq!(
            (cell("North South").row, cell("North South").row_span),
            (1, 2)
        );
        assert_eq!((cell("18").row, cell("18").col), (2, 1));
        assert_eq!(table.cells.len(), 7, "the covered slot is not a cell");
    }

    #[test]
    fn a_row_ends_properties_carry_its_cell_widths() {
        // istd, fInTable, fTtp, then a TDefTable with one cell from 0 to 10.
        let mut grpprl = vec![0u8, 0, 0x16, 0x24, 0x01, 0x17, 0x24, 0x01];
        let mut operand = vec![1u8, 0, 0, 10, 0];
        operand.extend([0x60, 0]);
        operand.extend([0u8; 18]);
        grpprl.extend([0x08, 0xD6]);
        grpprl.extend((operand.len() as u16).to_le_bytes());
        grpprl.extend(operand);

        let (facts, row) = paragraph_properties(&grpprl);
        assert_eq!(facts.istd, 0);
        assert!(facts.in_table);
        assert!(facts.row_end);
        let row = row.expect("the row's layout");
        assert_eq!(row.boundaries, vec![0, 10]);
        assert_eq!(row.flags, vec![0x0060]);
    }

    #[test]
    fn a_row_end_mark_builds_the_row_it_ends() {
        // `A`, its cell mark, `B`, its cell mark, the row's end, then a
        // paragraph outside the table. The row's end carries a two-cell layout
        // whose second cell is twice as wide.
        let chars: Vec<char> = "A\u{7}B\u{7}\u{7}x\r".chars().collect();
        let cell = PapxRun {
            fc_start: 0,
            fc_end: 2,
            facts: ParagraphFacts {
                istd: 0,
                in_table: true,
                row_end: false,
                ..ParagraphFacts::default()
            },
            row: None,
        };
        let end = PapxRun {
            fc_start: 2,
            fc_end: 3,
            facts: ParagraphFacts {
                istd: 0,
                in_table: true,
                row_end: true,
                ..ParagraphFacts::default()
            },
            row: Some(RowGrid {
                boundaries: vec![0, 10, 30],
                flags: vec![0, 0],
            }),
        };
        let runs = vec![cell, end];
        // One entry per position: both cell marks and the words are in the
        // cell's run; the row's end is the run that ends the row.
        let facts = vec![0, 0, 0, 0, 1, u32::MAX, u32::MAX];
        let items = structure_with(&chars, &runs, &facts, &[], &[], &[], &Guard::unbudgeted())
            .expect("no budget refuses nothing")
            .0;
        let [DocItem::Table { table }, DocItem::Text { text, label, .. }] = items.as_slice() else {
            panic!("expected a table and a paragraph, got {items:#?}");
        };
        assert_eq!((table.rows, table.cols), (1, 3));
        assert_eq!(table.cells[0].text, "A");
        assert_eq!(table.cells[1].col, 1);
        assert_eq!(table.cells[1].col_span, 2);
        assert_eq!(text, "x");
        assert_eq!(label, "paragraph");
    }

    #[test]
    fn cp1252_punctuation_is_not_the_raw_byte() {
        // 0x93/0x94 are the curly double quotes; passing them through as bytes
        // would put C1 control characters in the text.
        assert_eq!(cp1252(0x93), '\u{201C}');
        assert_eq!(cp1252(0x94), '\u{201D}');
        assert_eq!(cp1252(0x41), 'A');
    }

    /// One OfficeArt record: instance, type and body length, then the body.
    fn record(instance: u16, kind: u16, body: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(instance << 4).to_le_bytes());
        out.extend_from_slice(&kind.to_le_bytes());
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(body);
        out
    }

    /// A raster blip whose bytes are not a real image: the scan carries the
    /// body after the `rgbUid` and tag, and does not look at what it is.
    fn raster(instance: u16, kind: u16, byte: u8) -> Vec<u8> {
        let mut body = vec![0u8; 17];
        body.extend(std::iter::repeat_n(byte, 120));
        record(instance, kind, &body)
    }

    #[test]
    fn a_metafile_record_is_stepped_over_whole() {
        // A WMF record whose payload holds bytes that look like a JPEG blip.
        // A byte-by-byte rescan would carry that shape as a picture of its
        // own; the metafile's record is stepped over instead.
        let mut wmf = vec![0u8; 16];
        wmf.extend_from_slice(&[0u8; 34]);
        wmf.extend(raster(0x46A, 0xF01D, 0xBB));
        let mut data = raster(0x6E0, 0xF01E, 0xAA);
        data.extend(record(0x216, 0xF01B, &wmf));
        data.extend(raster(0x46A, 0xF01D, 0xCC));

        let blips = pictures_in(&data);
        assert_eq!(blips.len(), 3);
        assert_eq!(raster_byte(&blips[0]), 0xAA);
        assert!(matches!(blips[1], Found::Metafile(_)), "it holds its place");
        assert_eq!(raster_byte(&blips[2]), 0xCC);
    }

    /// Fill `items` from a Data stream alone.
    fn fill(
        data: &[u8],
        locations: &[Place],
        items: &mut Vec<DocItem>,
        limits: &pdfextractor_limits::Limits,
    ) -> pdfextractor_limits::Result<()> {
        let streams = Streams {
            data,
            word: &[],
            drawings: &Drawings::default(),
        };
        fill_picture_images(&streams, locations, items, limits, &Guard::unbudgeted())
    }

    /// Two pictures in one paragraph are two pictures: only the last was kept.
    #[test]
    fn every_picture_of_a_paragraph_is_kept() {
        let items = structure(&['a', PICTURE, DRAWN_OBJECT, PICTURE, PARAGRAPH]);
        let pictures = items
            .iter()
            .filter(|item| matches!(item, DocItem::Picture { .. }))
            .count();
        assert_eq!(pictures, 3, "{items:?}");
    }

    fn raster_byte(found: &Found) -> u8 {
        match found {
            Found::Raster(image) => image.data[0],
            Found::Metafile(_) => panic!("expected a raster"),
        }
    }

    /// A WMF blip holding `drawing` deflated, 72 points square.
    fn wmf_blip(drawing: &[u8]) -> Vec<u8> {
        use std::io::Write;
        let mut encoder =
            flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(drawing).unwrap();
        let stored = encoder.finish().unwrap();
        let mut body = vec![0u8; 16 + METAFILE_HEADER];
        body[36..40].copy_from_slice(&914_400u32.to_le_bytes());
        body[40..44].copy_from_slice(&914_400u32.to_le_bytes());
        body[44..48].copy_from_slice(&(stored.len() as u32).to_le_bytes());
        body.extend(stored);
        record(0x216, 0xF01B, &body)
    }

    /// A WMF that fills a rectangle with the default brush and pen.
    fn wmf_rectangle() -> Vec<u8> {
        let words: [&[u16]; 5] = [
            &[1, 9, 0x0300, 0, 0, 0, 0, 0, 0],
            &[5, 0, 0x020B, 0, 0],
            &[5, 0, 0x020C, 100, 100],
            &[7, 0, 0x041B, 80, 80, 20, 20],
            &[3, 0, 0],
        ];
        words
            .concat()
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect()
    }

    #[test]
    fn a_metafile_is_played_into_a_png() {
        let mut items = vec![DocItem::Picture { image: None }];
        fill(
            &wmf_blip(&wmf_rectangle()),
            &[Place::Data(0)],
            &mut items,
            &pdfextractor_limits::Limits::default(),
        )
        .expect("in budget");
        let DocItem::Picture { image: Some(image) } = &items[0] else {
            panic!("the drawing has no image: {items:?}");
        };
        assert_eq!(image.mime, "image/png");
        // 72 points at 144 dpi: the PNG header's width and height.
        assert_eq!(image.data[16..24], [0, 0, 0, 144, 0, 0, 0, 144]);
    }

    #[test]
    fn a_metafile_that_cannot_be_played_keeps_its_place() {
        let limits = pdfextractor_limits::Limits::default();
        for drawing in [&b"not a drawing"[..], &wmf_rectangle()[..18]] {
            let found = pictures_in(&wmf_blip(drawing)).remove(0);
            assert_eq!(found.image(&limits, &Guard::unbudgeted()).unwrap(), None);
        }
    }

    /// What a deflated drawing grows to is bounded, whatever its header states.
    #[test]
    fn a_metafile_that_inflates_past_the_limit_is_refused() {
        let limits = pdfextractor_limits::Limits {
            max_decoded_stream_bytes: 10_000,
            ..Default::default()
        };
        let found = pictures_in(&wmf_blip(&vec![0u8; 1_000_000])).remove(0);
        found
            .image(&limits, &Guard::unbudgeted())
            .expect_err("a megabyte is past ten kilobytes");
    }

    #[test]
    fn a_metafile_keeps_the_next_raster_on_its_own_picture() {
        // The metafile has no bytes to carry, but it still owns the picture
        // item its character made; the raster after it must not slide up into
        // that item, where it would be the wrong picture in the wrong place.
        let mut wmf = vec![0u8; 16];
        wmf.extend_from_slice(&[0u8; 34]);
        let mut data = record(0x216, 0xF01B, &wmf);
        let raster_at = data.len();
        data.extend(raster(0x46A, 0xF01D, 0xCC));
        let locations = vec![Place::Data(0), Place::Data(raster_at as u32)];
        let mut items = vec![
            DocItem::Picture { image: None },
            DocItem::Picture { image: None },
        ];
        fill(
            &data,
            &locations,
            &mut items,
            &pdfextractor_limits::Limits::default(),
        )
        .expect("within the budget");
        assert!(matches!(items[0], DocItem::Picture { image: None }));
        let DocItem::Picture { image: Some(image) } = &items[1] else {
            panic!("expected the raster on the second picture, got {items:#?}");
        };
        assert_eq!(image.data[0], 0xCC);
    }

    #[test]
    fn a_reused_blip_fills_every_picture_that_names_it() {
        // One picture drawn twice: both characters name the same location, and
        // a walk of the stream in order would fill the first and leave the
        // second to take a blip that is not its own.
        let mut data = raster(0x46A, 0xF01D, 0xAA);
        let second_at = data.len();
        data.extend(raster(0x6E0, 0xF01E, 0xBB));
        let locations = vec![
            Place::Data(0),
            Place::Data(second_at as u32),
            Place::Data(0),
        ];
        let mut items = vec![
            DocItem::Picture { image: None },
            DocItem::Picture { image: None },
            DocItem::Picture { image: None },
        ];
        fill(
            &data,
            &locations,
            &mut items,
            &pdfextractor_limits::Limits::default(),
        )
        .expect("within the budget");
        for (index, expected) in [(0, 0xAA), (1, 0xBB), (2, 0xAA)] {
            let DocItem::Picture { image: Some(image) } = &items[index] else {
                panic!("expected an image on picture {index}, got {items:#?}");
            };
            assert_eq!(image.data[0], expected, "picture {index}");
        }
    }

    #[test]
    fn a_shape_with_no_blip_does_not_read_the_next_picture() {
        // A drawn shape's own data is bounded by its `PICF`'s length: the
        // picture after it is not part of it, so its item stays empty.
        let mut data = vec![0u8; PICF_LENGTH];
        data[0..4].copy_from_slice(&100u32.to_le_bytes());
        data.resize(100, 0);
        let next_at = data.len();
        data.extend(raster(0x6E0, 0xF01E, 0xDD));

        assert!(
            picture_at(&data, 0, &Guard::unbudgeted())
                .expect("in time")
                .is_none(),
            "the shape owns no blip"
        );
        let image = picture_at(&data, next_at, &Guard::unbudgeted())
            .expect("in time")
            .expect("the next picture is its own");
        assert_eq!(raster_byte(&image), 0xDD);
    }

    #[test]
    fn a_picture_that_names_no_location_borrows_none() {
        // The drawn shapes of the corpus carry no location: with every entry
        // absent, the reader falls back to the stream's order, so the pictures
        // still read; a mix keeps each absent picture empty.
        let mut data = raster(0x46A, 0xF01D, 0xAA);
        let second_at = data.len();
        data.extend(raster(0x6E0, 0xF01E, 0xBB));
        let mut items = vec![
            DocItem::Picture { image: None },
            DocItem::Picture { image: None },
        ];
        fill(
            &data,
            &[Place::Unnamed, Place::Unnamed],
            &mut items,
            &pdfextractor_limits::Limits::default(),
        )
        .expect("within the budget");
        for (index, expected) in [(0, 0xAA), (1, 0xBB)] {
            let DocItem::Picture { image: Some(image) } = &items[index] else {
                panic!("the fallback fills picture {index}, got {items:#?}");
            };
            assert_eq!(image.data[0], expected);
        }

        let mut items = vec![
            DocItem::Picture { image: None },
            DocItem::Picture { image: None },
            DocItem::Picture { image: None },
        ];
        fill(
            &data,
            &[
                Place::Data(second_at as u32),
                Place::Unnamed,
                Place::Data(0),
            ],
            &mut items,
            &pdfextractor_limits::Limits::default(),
        )
        .expect("within the budget");
        assert!(matches!(items[1], DocItem::Picture { image: None }));
    }
}
