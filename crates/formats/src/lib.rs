//! What a file actually is, and the one family we hand to somebody else.
//!
//! An extension is a claim, not a fact. `.wps` alone has named at least three
//! unrelated formats: Microsoft Works' DOS-era record stream, the compound-file
//! Works of 3.0 and later, and Kingsoft WPS Office's own files — and WPS Office
//! also writes OOXML under that name when the user saves in its format. So the
//! bytes decide: [`sniff`] reads the magic, [`detect`] turns that into the
//! reader to use, and the extension is consulted only where the bytes leave a
//! question open. That is what makes a DOCX called `report.wps` readable, and
//! what keeps a Word binary `.doc` named `letter.wps` going to the Word reader.
//!
//! The Works family has no reader here, and a cheap one does not exist: there
//! is no published specification, the only documentation is libwps' reverse
//! engineering, and the last writer of these files stopped around 2007. What
//! does exist is LibreOffice's importer, so that is the bridge — the same route
//! Docling itself takes for legacy `.doc`. The converted document is read by
//! our own readers afterwards, and the command line gives the result the
//! identity of the file the user handed over (its name, MIME type and hash, in
//! `relabel`): what was read is what the user gave us, however it was read.
//!
//! This is a crate rather than a module of the command line because more than
//! one thing asks its question and they must not answer it differently. The run
//! asks it to choose a reader for each file ([`detect`]); the `--compare` mode's
//! gate asks it to decide, before anything is converted, which documents this
//! machine may hold ([`reads_through_libreoffice`], in `crates/cli/src/compare.rs`);
//! and the corpus report (`crates/ui/tests/corpus_report_test.rs`) asks it for
//! the same reason and must get the same answer — a report that kept its own
//! list of extensions beside this one would leave out a document the gate holds,
//! or hold one the gate leaves out, on nothing but the name it was saved under.

use anyhow::{bail, Context, Result};
use pdfextractor_limits::{LimitError, Limits};
use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// How often a running conversion is measured, while it runs.
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// The environment variable a PDF password is read from (the command line's
/// supported route — its `--pdf-password` argument is refused — and what the
/// window sets for its child).
///
/// A conversion hands a document to another program, and the password is a
/// secret about a *different* document in the same run, so the bridge removes
/// it from the child's environment ([`bridge_command`]).
pub const PDF_PASSWORD_ENV: &str = "PDFE_PDF_PASSWORD";

/// A fresh, private scratch directory under the system temporary directory.
///
/// The name carries the process, a timestamp and an attempt counter, and the
/// directory is created rather than reused: a predictable name in a
/// world-writable directory can be pre-created by another user (as a symlink,
/// say) and made to redirect or expose what a conversion writes there. On Unix
/// the new directory is `0700`, so the converted document is readable by its
/// owner alone while the bridge runs.
pub fn private_scratch_dir(tag: &str) -> std::io::Result<PathBuf> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let mut collision = None;
    for attempt in 0..16u32 {
        let path = std::env::temp_dir().join(format!(
            "pdfe-{tag}-{}-{nanos}-{attempt}",
            std::process::id()
        ));
        match create_private_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                collision = Some(error);
            }
            Err(error) => return Err(error),
        }
    }
    Err(collision.unwrap_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "no free scratch directory name",
        )
    }))
}

#[cfg(unix)]
fn create_private_dir(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    let mut builder = std::fs::DirBuilder::new();
    builder.mode(0o700).create(path)
}

#[cfg(not(unix))]
fn create_private_dir(path: &Path) -> std::io::Result<()> {
    std::fs::create_dir(path)
}

/// The MIME type a Works document is published under; WordPerfect's and the
/// legacy Excel one are here for the same reason.
const WORKS_MIME: &str = "application/vnd.ms-works";
const WORDPERFECT_MIME: &str = "application/vnd.wordperfect";
const EXCEL_MIME: &str = "application/vnd.ms-excel";
const POWERPOINT_MIME: &str = "application/vnd.ms-powerpoint";

/// What a file's first bytes say it is — before the extension gets a vote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sniffed {
    /// `%PDF-`.
    Pdf,
    /// `D0 CF 11 E0 A1 B1 1A E1`: an OLE2 compound file — Word binary, `.xls`,
    /// `.ppt`, and Works from 3.0 on all live in one.
    Compound,
    /// `01 FE`: Works for DOS and Works 2 for Windows wrote their own stream,
    /// not a compound file (PRONOM fmt/163).
    WorksDos,
    /// `PK\x03\x04`: an OPC package or another ZIP container.
    Zip,
    /// A plain image, named by the media type its signature declares.
    Image(&'static str),
    /// `{\rtf`.
    Rtf,
    /// `<!DOCTYPE html` or `<html`.
    Html,
    /// No binary marker: letters, in UTF-8 or UTF-16.
    Text,
    /// Binary bytes with no marker this knows.
    Unknown,
}

/// Which reader a file needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Docx,
    /// An OpenDocument text document, read by `odt-parser`.
    Odt,
    /// An OpenDocument spreadsheet, read by `ods-parser`.
    Ods,
    /// An OpenDocument presentation, read by `odp-parser`.
    Odp,
    /// An EPUB book, read by `epub-parser`: its container names the package
    /// document, whose spine is the reading order.
    Epub,
    /// An e-mail message, read by `eml-parser`: RFC 5322 headers around the
    /// MIME parts that hold the body and the pictures.
    Eml,
    Xlsx,
    /// PowerPoint's OPC package, read by `pptx-parser`.
    Pptx,
    /// One plain image, read as a single page. The media type is the one its
    /// bytes declare, so an image called `scan.dat` still reports what it is.
    Image {
        mimetype: &'static str,
    },
    /// Word 97 binary, read by `doc-parser` through the compound file.
    Doc,
    /// One of the flow formats, under the name the text readers take (`rtf`,
    /// `html`, `md`, `csv`, `tsv`, `txt`).
    Flow(&'static str),
    /// No reader here: LibreOffice reads it and we read what it writes.
    Bridge {
        target: BridgeTarget,
        mimetype: &'static str,
        /// What to call the format in a message, e.g. "a Microsoft Works
        /// document".
        label: &'static str,
    },
    /// A format this tool does not read, with the phrase that says what it is.
    Unsupported(&'static str),
}

/// The format LibreOffice should write for a bridged read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BridgeTarget {
    /// `.wps`, `.wp`, `.wpd` — a writer document.
    Docx,
    /// `.wks`, `.xls` — a grid with sheets.
    Xlsx,
    /// `.wdb` — a database whose main table is what a CSV can hold.
    Csv,
    /// `.ppt` — a deck of slides, which Impress writes as a package our own
    /// PPTX reader reads.
    Pptx,
}

impl BridgeTarget {
    /// The extension LibreOffice writes under, which is also its
    /// `--convert-to` filter name.
    pub fn extension(self) -> &'static str {
        match self {
            BridgeTarget::Docx => "docx",
            BridgeTarget::Xlsx => "xlsx",
            BridgeTarget::Csv => "csv",
            BridgeTarget::Pptx => "pptx",
        }
    }

    /// What to tell somebody whose machine has no LibreOffice: the one action
    /// they can take without installing anything.
    fn escape(self) -> &'static str {
        match self {
            BridgeTarget::Docx => "re-save it as .docx",
            BridgeTarget::Xlsx => "re-save it as .xlsx",
            BridgeTarget::Csv => "export it as .csv",
            BridgeTarget::Pptx => "re-save it as .pptx",
        }
    }
}

/// The magic bytes at the top of a file, as far as they go.
///
/// A UTF-16 file is text, not binary, even though every other byte is a NUL —
/// the text readers decode it, so the NUL test has to look past the BOM.
pub fn sniff(data: &[u8]) -> Sniffed {
    if data.starts_with(b"%PDF-") {
        return Sniffed::Pdf;
    }
    // An image's signature is as good as a PDF's: a TIFF starts with NULs and
    // a WebP with ASCII, so the binary/text test below cannot name either.
    if let Some(mimetype) = pdfextractor_image_parser::mimetype(data) {
        return Sniffed::Image(mimetype);
    }
    if data.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        return Sniffed::Compound;
    }
    if data.starts_with(&[0x01, 0xFE]) {
        return Sniffed::WorksDos;
    }
    if data.starts_with(b"PK\x03\x04") {
        return Sniffed::Zip;
    }
    if data.starts_with(b"{\\rtf") {
        return Sniffed::Rtf;
    }
    // A UTF-16 file is text, whatever its bytes look like without the BOM.
    if data.starts_with(&[0xFF, 0xFE]) || data.starts_with(&[0xFE, 0xFF]) {
        return Sniffed::Text;
    }
    // One NUL in the first half-kilobyte is what separates a binary from a
    // text file here. A BOM-less UTF-16 file lands on `Unknown`, and its
    // extension still sends it to the text reader — a `.txt` stays readable.
    let head = &data[..data.len().min(512)];
    if head.contains(&0) {
        return Sniffed::Unknown;
    }
    let start = String::from_utf8_lossy(&head[..head.len().min(64)])
        .trim_start()
        .to_ascii_lowercase();
    if start.starts_with("<!doctype html") || start.starts_with("<html") {
        return Sniffed::Html;
    }
    Sniffed::Text
}

/// The format a file holds, decided by its bytes and then its extension.
pub fn detect(path: &Path) -> Result<Format> {
    let data = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    Ok(detect_bytes(path, &data))
}

/// [`detect`] over bytes already in hand, for tests and for callers that have
/// read the file anyway.
pub fn detect_bytes(path: &Path, data: &[u8]) -> Format {
    let ext = extension(path);
    match sniff(data) {
        Sniffed::Pdf => Format::Pdf,
        Sniffed::Image(mimetype) => Format::Image { mimetype },
        Sniffed::Zip => zip_family(data),
        Sniffed::Compound => compound_family(data, &ext),
        // The DOS-era signature is Works' own, and only Works wrote it: the
        // bridge is the only reader that exists.
        Sniffed::WorksDos => Format::Bridge {
            target: BridgeTarget::Docx,
            mimetype: WORKS_MIME,
            label: "a Microsoft Works document",
        },
        Sniffed::Rtf => Format::Flow("rtf"),
        Sniffed::Html => Format::Flow("html"),
        // Plain words under an extension we read natively keep that reader, so
        // a truncated PDF is still reported as a broken PDF; anything else is
        // text under the name its extension asks for.
        // A truncated image still goes to the image reader, so the failure
        // names a broken PNG rather than a file of no known format.
        Sniffed::Text => match image_family(&ext) {
            Some(mimetype) => Format::Image { mimetype },
            None => match ext.as_str() {
                "pdf" => Format::Pdf,
                "docx" => Format::Docx,
                "odt" => Format::Odt,
                "ods" => Format::Ods,
                "odp" => Format::Odp,
                "xlsx" => Format::Xlsx,
                "pptx" => Format::Pptx,
                "doc" => Format::Doc,
                // A message is text, and its extension is the only thing that
                // says so: a mail saved under another name is prose here.
                "eml" => Format::Eml,
                other => text_family(other),
            },
        },
        // Binary bytes with no marker this knows. Older Works files are their
        // own streams rather than containers — every one of the 26 Works
        // spreadsheets starts `00 00` or `FF 00`, none is a compound file — so
        // for that family the extension is the only identifier there is, and
        // LibreOffice, which sniffs the same header itself, is the reader.
        Sniffed::Unknown => by_extension(&ext).unwrap_or_else(|| {
            if let Some(mimetype) = image_family(&ext) {
                return Format::Image { mimetype };
            }
            match ext.as_str() {
                // A text extension still means text, and the reader decodes
                // whatever it is given; anything else is named and refused
                // rather than poured out as characters.
                "eml" => Format::Eml,
                "txt" | "md" | "markdown" | "csv" | "tsv" | "html" | "htm" | "rtf" => {
                    text_family(&ext)
                }
                _ => Format::Unsupported("a binary file of no format this reads"),
            }
        }),
    }
}

/// A ZIP's family is in its part names. The central directory stores them
/// plainly, so one pass over the file finds the part that names the format.
fn zip_family(data: &[u8]) -> Format {
    if contains(data, b"word/document.xml") {
        return Format::Docx;
    }
    if contains(data, b"xl/workbook.xml") {
        return Format::Xlsx;
    }
    if contains(data, b"ppt/presentation.xml") {
        return Format::Pptx;
    }
    if contains(data, b"META-INF/container.xml") {
        return Format::Epub;
    }
    // ODF states its type in the stored `mimetype` part. Every family has a
    // reader here, so a presentation is not reported as a broken text document.
    if contains(data, b"application/vnd.oasis.opendocument.text") {
        return Format::Odt;
    }
    if contains(data, b"application/vnd.oasis.opendocument.spreadsheet") {
        return Format::Ods;
    }
    if contains(data, b"application/vnd.oasis.opendocument.presentation") {
        return Format::Odp;
    }
    if contains(data, b"content.xml") {
        return Format::Unsupported("an OpenDocument file of a type this build cannot name");
    }
    Format::Unsupported("a ZIP package with no document part this reads")
}

/// A compound file is Word's when it holds a `WordDocument` stream, and
/// PowerPoint's when it holds a `PowerPoint Document` stream. The directory
/// stores names in UTF-16LE with no terminator, so the name itself is the
/// signature; Word writes the first, and no Works file in the 40-sample corpus
/// has it (Word's four `.doc` fixtures all do). Legacy PowerPoint has no reader
/// here — Impress does, and it writes a package the PPTX reader reads — so the
/// stream sends the file to the bridge rather than to a parser, and BIFF's
/// `Workbook` (or BIFF5's `Book`) does the same for a legacy workbook.
/// WordPerfect's `PerfectOffice_MAIN` is the fourth: Corel's own writer named the
/// stream it keeps the document in, and every `.wpd` carries it, so a WordPerfect
/// file called `manual.docx` is Writer's business all the same — a reader chosen
/// by the name would hand a package reader a binary it cannot open. Those four are
/// the compound families whose bytes name them, so a file is read for what it
/// holds even when the name promises something else; the rest — Works, an older
/// PowerPoint that named its stream otherwise — are the extension's to say,
/// because nothing in their bytes is theirs alone.
fn compound_family(data: &[u8], ext: &str) -> Format {
    if contains_utf16(data, "WordDocument") {
        return Format::Doc;
    }
    if contains_utf16(data, "PowerPoint Document") {
        return Format::Bridge {
            target: BridgeTarget::Pptx,
            mimetype: POWERPOINT_MIME,
            label: "a legacy PowerPoint presentation",
        };
    }
    // `Book` is BIFF5's name for the same stream, and what Calc opens either way.
    if contains_utf16(data, "Workbook") || contains_utf16(data, "Book") {
        return Format::Bridge {
            target: BridgeTarget::Xlsx,
            mimetype: EXCEL_MIME,
            label: "a legacy Excel workbook",
        };
    }
    if contains_utf16(data, "PerfectOffice_MAIN") {
        return Format::Bridge {
            target: BridgeTarget::Docx,
            mimetype: WORDPERFECT_MIME,
            label: "a WordPerfect document",
        };
    }
    by_extension(ext).unwrap_or(match ext {
        "doc" => Format::Unsupported("a compound file with no Word stream"),
        _ => Format::Unsupported("a compound (OLE2) file of no format this reads"),
    })
}

/// The bridge for an extension the bytes cannot name on their own, or whose
/// family has no reader here at all.
fn by_extension(ext: &str) -> Option<Format> {
    Some(match ext {
        "wps" | "wp" => Format::Bridge {
            target: BridgeTarget::Docx,
            mimetype: WORKS_MIME,
            label: "a Microsoft Works document",
        },
        "wks" => Format::Bridge {
            target: BridgeTarget::Xlsx,
            mimetype: WORKS_MIME,
            label: "a Microsoft Works spreadsheet",
        },
        "wdb" => Format::Bridge {
            target: BridgeTarget::Csv,
            mimetype: WORKS_MIME,
            label: "a Microsoft Works database",
        },
        // WordPerfect names its stream, so this is the fallback for a `.wpd`
        // whose directory does not (a file saved before the stream was named,
        // or one cut short): the promise is still the extension's.
        "wpd" => Format::Bridge {
            target: BridgeTarget::Docx,
            mimetype: WORDPERFECT_MIME,
            label: "a WordPerfect document",
        },
        // BIFF is a compound file with `Workbook`/`Book` streams; Calc reads it
        // and writes a workbook this already reads, so it costs one line.
        "xls" => Format::Bridge {
            target: BridgeTarget::Xlsx,
            mimetype: EXCEL_MIME,
            label: "a legacy Excel workbook",
        },
        // PowerPoint's binary format is a compound file whose stream names it,
        // but an older producer that wrote the file with the stream under
        // another name is still Impress' to read: the extension is the promise.
        "ppt" => Format::Bridge {
            target: BridgeTarget::Pptx,
            mimetype: POWERPOINT_MIME,
            label: "a legacy PowerPoint presentation",
        },
        _ => return None,
    })
}

/// Whether a name is read only through LibreOffice.
///
/// The bridge is what the help's `*` marks mean: a `.wps` or an `.xls` is
/// accepted, and a machine without LibreOffice cannot read it, so the list a
/// user is shown says which names carry that condition instead of leaving it to
/// the failure message.
pub fn is_bridged(extension: &str) -> bool {
    matches!(by_extension(extension), Some(Format::Bridge { .. }))
}

/// Whether what a document *reads as* depends on LibreOffice having read it.
///
/// The wider question, and not the same one as [`is_bridged`]: a legacy `.doc`
/// has a reader here, so it is not bridged — and the two readers do not make the
/// same reading of it. Writer gives the headings, the list markers, the merged
/// tables and the pictures; the built-in reader gives the container's words — a
/// paragraph where a heading was, a list item with its style's marker, a link
/// from a `HYPERLINK` field — but no run formatting. A caller holding a reading
/// against numbers that were measured somewhere else therefore has to know about
/// both: what only the bridge can read at all, and what it reads another way.
pub fn reads_through_libreoffice(format: Format) -> bool {
    matches!(format, Format::Bridge { .. } | Format::Doc)
}

/// The image media type an extension asks for, when the bytes said nothing.
///
/// This is the extension's only job: naming the reader so a truncated file is
/// reported as the image it was meant to be. It never overrides a signature.
/// The names come from the shared picture table, narrowed to the encodings the
/// image reader can turn into a page: a carried format that is only ever a
/// picture inside a document (an SVG, a metafile) names no reader here.
fn image_family(ext: &str) -> Option<&'static str> {
    let format = pdfextractor_picture_formats::format_for_extension(ext)?;
    pdfextractor_image_parser::is_document_media_type(format.mime).then_some(format.mime)
}

/// The flow reader an extension asks for; an unknown name is plain text.
fn text_family(ext: &str) -> Format {
    match ext {
        "md" | "markdown" => Format::Flow("md"),
        "csv" => Format::Flow("csv"),
        "tsv" => Format::Flow("tsv"),
        "html" | "htm" => Format::Flow("html"),
        "rtf" => Format::Flow("rtf"),
        _ => Format::Flow("txt"),
    }
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default()
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

/// A name as a compound file's directory stores it: UTF-16LE.
fn contains_utf16(haystack: &[u8], text: &str) -> bool {
    let needle: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    contains(haystack, &needle)
}

// --- the bridge -----------------------------------------------------------

/// LibreOffice's executable, if this machine has it installed.
///
/// `PDFE_SOFFICE` names the program outright — the override for an install in
/// an unusual place, or for a test. When it is set it is the only place looked,
/// so a value that names no program is refused rather than quietly replaced by
/// something else.
///
/// Without it the lookup reads a fixed list of the paths the installers write
/// ([`fixed_soffice_locations`]). `PATH` is deliberately not searched: it is
/// read from the environment, so a planted `soffice` in any directory it names
/// would run on every bridged document with the user's own privileges. A fixed
/// install path cannot be planted without write access to the install itself.
pub fn libreoffice() -> Option<PathBuf> {
    resolve_soffice(std::env::var_os("PDFE_SOFFICE").map(PathBuf::from))
}

/// The lookup behind [`libreoffice`], with its input passed in so a test does
/// not have to touch the process environment.
fn resolve_soffice(explicit: Option<PathBuf>) -> Option<PathBuf> {
    match explicit {
        Some(path) => verified_soffice(&path),
        None => fixed_soffice_locations()
            .into_iter()
            .find_map(|path| verified_soffice(&path)),
    }
}

/// Where LibreOffice's installer puts its executable, by platform.
///
/// These are fixed paths on purpose — see [`libreoffice`]. `/usr/bin/soffice`
/// is the link the Debian and RPM packages write, `/usr/lib/libreoffice/...`
/// the program it points at, and the snap is the other package a distribution
/// ships; macOS has one place an application can be, and Windows the two
/// Program Files trees.
fn fixed_soffice_locations() -> Vec<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        vec![PathBuf::from(
            "/Applications/LibreOffice.app/Contents/MacOS/soffice",
        )]
    }
    #[cfg(target_os = "windows")]
    {
        vec![
            PathBuf::from(r"C:\Program Files\LibreOffice\program\soffice.exe"),
            PathBuf::from(r"C:\Program Files (x86)\LibreOffice\program\soffice.exe"),
        ]
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        vec![
            PathBuf::from("/usr/bin/soffice"),
            PathBuf::from("/usr/bin/libreoffice"),
            PathBuf::from("/usr/lib/libreoffice/program/soffice"),
            PathBuf::from("/snap/bin/libreoffice"),
        ]
    }
}

/// `path`, when it is a file this process may execute.
///
/// This is the "verified" half of a location: a directory, a dangling link or
/// a file with no execute bit is not a program, so it is not reported as one.
/// A link is followed — `/usr/bin/soffice` in the packages is one — and the
/// target is what has to be executable.
fn verified_soffice(path: &Path) -> Option<PathBuf> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if metadata.permissions().mode() & 0o111 == 0 {
            return None;
        }
    }
    Some(path.to_path_buf())
}

/// A document LibreOffice wrote for us, and the scratch directory holding it.
///
/// The directory goes away when this value does, so a run leaves nothing behind
/// — the converted file is a means of reading, not an output.
pub struct Bridged {
    path: PathBuf,
    // Shared with the other documents of a run that were converted by the same
    // LibreOffice: the directory goes away when the last of them does. `None` for a
    // conversion read from the disk cache, whose file the run does not own.
    _scratch: Option<Arc<Scratch>>,
}

impl Bridged {
    /// The converted file, ready for the reader its format names.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Convert `input` with LibreOffice and hand back the file it wrote.
///
/// `label` names the format in the failure, because "LibreOffice is not
/// installed" is not useful without saying what needed it.
pub fn bridge(input: &Path, target: BridgeTarget, label: &str) -> Result<Arc<Bridged>> {
    bridge_with_limits(input, target, label, &Limits::default())
}

/// Conversions this process has already made, by input and target.
///
/// Filled by [`preconvert`] before a run reads anything and read by
/// [`bridge_with_limits`], so a run's legacy documents share one LibreOffice
/// start instead of paying one each.
type Conversions = Mutex<HashMap<(PathBuf, BridgeTarget), Arc<Bridged>>>;

fn preconverted() -> &'static Conversions {
    static CACHE: OnceLock<Conversions> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The bridge target `path` needs, if any, judged from its head alone.
///
/// A run's pre-pass asks this of every input it holds. [`detect`] reads the
/// whole file, and doing that to every PDF in a folder to find out that it is
/// not a legacy document would read the run's documents twice. Everything the
/// bridge answers for — a compound file, or Works' DOS-era signature — is in
/// the first little while of the file.
///
/// A file whose head cannot tell is reported as needing nothing: the document
/// is then converted when it is read, exactly as before.
pub fn bridge_target(path: &Path) -> Option<BridgeTarget> {
    use std::io::Read as _;
    let mut head = Vec::with_capacity(8192);
    File::open(path)
        .ok()?
        .take(8192)
        .read_to_end(&mut head)
        .ok()?;
    // A PDF, a package or an image is never bridged, and its signature says so
    // in its first bytes. Everything else — a compound file, Works' DOS stream,
    // or a head that names nothing — is asked in full: a `.doc`'s Word stream is
    // named in a directory sector, not in its header.
    match sniff(&head) {
        Sniffed::Pdf | Sniffed::Image(_) | Sniffed::Zip => None,
        _ => match detect(path).ok()? {
            Format::Bridge { target, .. } => Some(target),
            Format::Doc => Some(BridgeTarget::Docx),
            _ => None,
        },
    }
}

/// Convert every input of a run with as few LibreOffice starts as its targets
/// allow.
///
/// A conversion is almost all of LibreOffice's own start-up: on this machine a
/// one-line document costs 2.5 s with a profile already built and 3.2 s with a
/// new one, and four real documents cost 13.9 s one at a time against 4.2 s in
/// one invocation. So the documents of a run are handed over together, and each
/// conversion this makes is kept for [`bridge_with_limits`], which returns it
/// instead of starting another.
///
/// Best effort by design, and therefore no `Result`. A document this could not
/// convert is simply not kept: reading it starts a conversion of its own, which
/// then reports the failure against that document's label the way it always
/// has, and a document the run would have fallen back from the bridge for still
/// falls back.
pub fn preconvert(inputs: &[(PathBuf, BridgeTarget)], budget: &Limits) {
    preconvert_in(inputs, budget, cache_dir().as_deref());
}

/// [`preconvert`], with the disk cache named rather than looked up: a test can then
/// work in a directory of its own instead of the user's cache.
fn preconvert_in(inputs: &[(PathBuf, BridgeTarget)], budget: &Limits, disk: Option<&Path>) {
    if inputs.len() < 2 {
        return;
    }
    let Some(soffice) = libreoffice() else {
        return;
    };
    // One invocation writes one target's answer at a time; the run is grouped so
    // a `.doc` and a `.xls` do not make each other's conversions fail.
    for target in [
        BridgeTarget::Docx,
        BridgeTarget::Xlsx,
        BridgeTarget::Csv,
        BridgeTarget::Pptx,
    ] {
        let group: Vec<&PathBuf> = inputs
            .iter()
            .filter(|(input, wanted)| {
                *wanted == target && !already_converted(input, target, &soffice, disk)
            })
            .map(|(input, _)| input)
            .collect();
        if group.len() < 2 {
            continue;
        }
        // An input over the size budget is left to its own read, which refuses
        // it with the flag that would allow it.
        let group: Vec<PathBuf> = group
            .into_iter()
            .filter(|input| {
                std::fs::metadata(input.as_path())
                    .map(|metadata| budget.check_input(metadata.len() as usize).is_ok())
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
        if group.len() < 2 {
            continue;
        }
        for batch in batches(&group) {
            // A document on its own gains nothing here: its read converts it.
            if batch.len() > 1 {
                preconvert_group(&soffice, &batch, target, budget, disk);
            }
        }
    }
}

/// Most documents one LibreOffice run is given. The run has one time budget, so a
/// document that hangs it costs its batch and not the whole folder's.
const BATCH: usize = 16;

/// The inputs cut into runs whose answers cannot be mistaken for each other.
///
/// LibreOffice names what it writes after the input's stem, in one directory, so
/// `2024/report.doc` and `2025/report.doc` — or `report.doc` and `report.wps` —
/// would write one file, and each would be read as the other's conversion. No
/// two inputs of a batch share a stem, compared without case because a file
/// system may not tell the two apart.
fn batches(inputs: &[PathBuf]) -> Vec<Vec<PathBuf>> {
    let mut batches: Vec<(std::collections::HashSet<String>, Vec<PathBuf>)> = Vec::new();
    for input in inputs {
        let stem = output_stem(input).to_lowercase();
        match batches
            .iter_mut()
            .find(|(stems, batch)| batch.len() < BATCH && !stems.contains(&stem))
        {
            Some((stems, batch)) => {
                stems.insert(stem);
                batch.push(input.clone());
            }
            None => batches.push((std::iter::once(stem).collect(), vec![input.clone()])),
        }
    }
    batches.into_iter().map(|(_, batch)| batch).collect()
}

/// Whether this process already holds a conversion of `input` to `target`, in memory
/// or in the disk cache.
fn already_converted(
    input: &Path,
    target: BridgeTarget,
    soffice: &Path,
    cache: Option<&Path>,
) -> bool {
    if preconverted()
        .lock()
        .map(|cache| cache.contains_key(&(input.to_path_buf(), target)))
        .unwrap_or(false)
    {
        return true;
    }
    cache.is_some_and(|dir| cached_entry(dir, input, target, soffice).is_some())
}

/// One LibreOffice start for one target's documents.
fn preconvert_group(
    soffice: &Path,
    inputs: &[PathBuf],
    target: BridgeTarget,
    budget: &Limits,
    disk: Option<&Path>,
) {
    let Ok(scratch) = Scratch::new("bridge") else {
        return;
    };
    let scratch = Arc::new(scratch);
    let out = scratch.path.join("out");
    if std::fs::create_dir_all(&out).is_err() {
        return;
    }
    let profile = scratch.path.join("profile");
    let Ok(log) = File::create(scratch.path.join("libreoffice.log")) else {
        return;
    };
    let Ok(log_copy) = log.try_clone() else {
        return;
    };
    let produced: Vec<PathBuf> = inputs
        .iter()
        .map(|input| output_path(&out, input, target))
        .collect();
    let Ok(mut child) = bridge_command(soffice, &profile, &out, inputs, target)
        .stdout(Stdio::from(log_copy))
        .stderr(Stdio::from(log))
        .spawn()
    else {
        return;
    };
    // A conversion that outlives the budget, or writes more than the output
    // budget allows, is stopped here; whatever it did write is still kept, and
    // the document whose file is missing reads with its own conversion.
    // A run that was stopped, or failed, may have left a half-written package
    // behind, which looks like any other file: nothing of it is kept, and each
    // document is converted on its own when it is read.
    match wait_for_bridge(&mut child, &produced, budget) {
        Ok(status) if status.success() => {}
        _ => return,
    }
    let Ok(mut cache) = preconverted().lock() else {
        return;
    };
    for (input, produced) in inputs.iter().zip(produced) {
        let Ok(metadata) = std::fs::metadata(&produced) else {
            continue;
        };
        if !produced.is_file() || budget.check_bridge_output(metadata.len()).is_err() {
            continue;
        }
        if let Some(dir) = disk {
            store_entry(dir, &produced, input, target, soffice);
        }
        cache.insert(
            (input.clone(), target),
            Arc::new(Bridged {
                path: produced,
                _scratch: Some(Arc::clone(&scratch)),
            }),
        );
    }
}

/// Where LibreOffice writes `input`'s conversion, under `out`.
fn output_path(out: &Path, input: &Path, target: BridgeTarget) -> PathBuf {
    out.join(format!("{}.{}", output_stem(input), target.extension()))
}

/// The stem LibreOffice names an input's conversion after.
fn output_stem(input: &Path) -> &str {
    input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document")
}

/// Convert `input` with LibreOffice under `budget`.
///
/// The conversion is a program this tool did not write, running on a file it
/// did not write, so it is held to the shared budgets: a wall-clock ceiling and
/// a ceiling on the file it hands back, both checked while it runs (a
/// conversion that outlives its budget is killed rather than waited on) and
/// once it has finished.
pub fn bridge_with_limits(
    input: &Path,
    target: BridgeTarget,
    label: &str,
    budget: &Limits,
) -> Result<Arc<Bridged>> {
    // A run's pre-pass may have converted this document already, together with
    // the rest of its family.
    if let Some(bridged) = preconverted()
        .lock()
        .ok()
        .and_then(|cache| cache.get(&(input.to_path_buf(), target)).cloned())
    {
        return Ok(bridged);
    }
    let Some(soffice) = libreoffice() else {
        bail!(
            "this is {label}; reading it needs LibreOffice (`soffice`), which is not at any \
             location this looks in — install LibreOffice, set `PDFE_SOFFICE` to its \
             executable, or {}",
            target.escape()
        );
    };

    // The input is read by another program, so its size is checked here: the
    // reader that would have done it downstream only sees what came back.
    let input_bytes = std::fs::metadata(input)
        .with_context(|| format!("read the size of {}", input.display()))?
        .len();
    budget.check_input(usize::try_from(input_bytes).unwrap_or(usize::MAX))?;

    bridge_with_program(
        input,
        target,
        label,
        budget,
        &soffice,
        cache_dir().as_deref(),
    )
}

/// [`bridge_with_limits`] with the program and the cache named: a test can then run a
/// stand-in LibreOffice in a directory of its own instead of the user's.
///
/// The input's size is checked by the caller, before any of this: a document a budget
/// refuses is refused whether the conversion is cached or not.
fn bridge_with_program(
    input: &Path,
    target: BridgeTarget,
    label: &str,
    budget: &Limits,
    soffice: &Path,
    disk: Option<&Path>,
) -> Result<Arc<Bridged>> {
    // A conversion of these bytes by this LibreOffice is the same package, so the
    // cache answers before another start-up is paid. It is still held to this run's
    // output budget: a limit lowered since the entry was written refuses the reading
    // warm as it would cold.
    if let Some((path, size)) = disk.and_then(|dir| cached_entry(dir, input, target, soffice)) {
        budget.check_bridge_output(size)?;
        return Ok(Arc::new(Bridged {
            path,
            _scratch: None,
        }));
    }

    let scratch = Scratch::new("bridge")?;
    let out = scratch.path.join("out");
    std::fs::create_dir_all(&out)?;
    // A profile of its own: a LibreOffice the user already has open keeps the
    // default one locked, and a locked profile makes `--headless` exit without
    // converting anything.
    let profile = scratch.path.join("profile");
    let produced = output_path(&out, input, target);

    // LibreOffice's diagnostics go to a file rather than a pipe: a program
    // that talks a lot must not block on a pipe nobody is draining while the
    // budget is being watched.
    let log_path = scratch.path.join("libreoffice.log");
    let log = File::create(&log_path)?;
    let mut child = bridge_command(soffice, &profile, &out, &[input.to_path_buf()], target)
        .stdout(Stdio::from(log.try_clone()?))
        .stderr(Stdio::from(log))
        .spawn()
        .with_context(|| format!("run {}", soffice.display()))?;
    let status = wait_for_bridge(&mut child, std::slice::from_ref(&produced), budget)
        .with_context(|| format!("run {}", soffice.display()))?;
    if !status.success() || !produced.is_file() {
        // LibreOffice's last log line is the one that names the problem.
        let log = std::fs::read_to_string(&log_path).unwrap_or_default();
        let detail = log
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("no diagnostic");
        bail!("LibreOffice could not read {label} ({status}): {detail}");
    }
    let size = std::fs::metadata(&produced)
        .with_context(|| format!("measure {}", produced.display()))?
        .len();
    budget.check_bridge_output(size)?;
    if let Some(dir) = disk {
        store_entry(dir, &produced, input, target, soffice);
    }
    Ok(Arc::new(Bridged {
        path: produced,
        _scratch: Some(Arc::new(scratch)),
    }))
}

/// The `-env:UserInstallation` URI for a profile directory.
///
/// LibreOffice takes this as a URI rather than as a path: a backslash is not a
/// separator in one, and a space or `#` — a Windows temporary directory such as
/// `C:\Users\John Smith\AppData\Local\Temp` is both — would split or end it.
/// The path is written with forward slashes and percent-encoded, which spells
/// the same on every platform; the drive colon stays, as a `file:` URI's
/// authority-less form expects.
fn profile_url(profile: &Path) -> String {
    let text = profile.to_string_lossy().replace('\\', "/");
    // `file:///` already ends with the separator an absolute path starts with.
    let mut url = String::from("file:///");
    for byte in text.trim_start_matches('/').bytes() {
        // Unreserved characters keep their spelling, and so do the separators
        // and the drive colon a path needs; everything else is escaped.
        if byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b':' | b'-' | b'_' | b'.' | b'~') {
            url.push(byte as char);
        } else {
            url.push_str(&format!("%{byte:02X}"));
        }
    }
    url
}

/// The command that runs one conversion.
///
/// The PDF password is removed from the child's environment: the bridge is
/// handed the document it was asked about, and an unrelated `.doc` in the same
/// run must not carry a secret about an encrypted PDF into a program that has
/// no use for it. (The command line also clears the variable once its arguments
/// are parsed, so no other child inherits it either.)
fn bridge_command(
    soffice: &Path,
    profile: &Path,
    out: &Path,
    inputs: &[PathBuf],
    target: BridgeTarget,
) -> Command {
    let mut command = Command::new(soffice);
    command
        .arg("--headless")
        .arg("--norestore")
        .arg(format!("-env:UserInstallation={}", profile_url(profile)))
        .arg("--convert-to")
        .arg(target.extension())
        .arg("--outdir")
        .arg(out)
        // One invocation converts every document it is given, which is what
        // makes a run of legacy documents pay one start-up instead of one each.
        .args(inputs)
        .env_remove(PDF_PASSWORD_ENV);
    // `soffice` is a launcher: on Linux and macOS a script, on Windows an exe,
    // that starts `soffice.bin` and waits for it. The conversion is put in a
    // process group of its own so that stopping it stops the converter too,
    // not only the launcher (see `stop_bridge`).
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
}

/// Wait for a bridge conversion to finish, killing it when it outlives the
/// time budget or writes more than the output budget allows.
///
/// `produced` is the file LibreOffice is expected to write. It is measured
/// while the child runs, so a conversion that expands a small input without
/// bound is stopped rather than discovered afterwards.
fn wait_for_bridge(child: &mut Child, produced: &[PathBuf], budget: &Limits) -> Result<ExitStatus> {
    let deadline = budget.bridge_deadline();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        for path in produced {
            if let Ok(metadata) = std::fs::metadata(path) {
                if metadata.len() > budget.max_bridge_output_bytes {
                    stop_bridge(child);
                    return Err(LimitError::BridgeOutputTooLarge {
                        actual: metadata.len(),
                        limit: budget.max_bridge_output_bytes,
                    }
                    .into());
                }
            }
        }
        if let Err(error) = deadline.check("the LibreOffice bridge") {
            stop_bridge(child);
            return Err(error.into());
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Kill a bridge conversion and reap it, so nothing is left running.
///
/// Killing the launcher alone would orphan `soffice.bin`, which keeps the
/// document, the CPU and the scratch profile. On Unix the whole process group
/// the conversion was started in is killed; on Windows the process tree, with
/// the system's own `taskkill` at its fixed path.
fn stop_bridge(child: &mut Child) {
    #[cfg(unix)]
    {
        if let Some(group) = rustix::process::Pid::from_raw(child.id() as i32) {
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::Kill);
        }
    }
    #[cfg(windows)]
    {
        let system = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let _ = Command::new(system.join("System32").join("taskkill.exe"))
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

// --- the conversion cache ------------------------------------------------

/// How long a conversion may go unused before the next entry written removes it.
///
/// A conversion is the same package for the same bytes, so age is not a correctness
/// question: it is what keeps a cache of documents long since deleted from filling the
/// disk a little more every year.
const CACHE_MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// What the whole cache may hold. A converted package carries the document's pictures, and
/// a `.doc` of eighty pages can be tens of megabytes; the oldest-used entries go first.
const CACHE_MAX_BYTES: u64 = 512 * 1024 * 1024;

/// Where conversions are kept between runs.
///
/// `PDFE_CACHE_DIR` names it outright, and an empty value turns the cache off. Without
/// it, the directory follows the platform's cache convention, which is what makes a
/// second run of the same legacy document cheap without the user configuring anything.
fn cache_dir() -> Option<PathBuf> {
    let explicit = std::env::var_os("PDFE_CACHE_DIR").map(PathBuf::from);
    resolve_cache_dir(explicit)
}

/// The lookup behind [`cache_dir`], with its input passed in so a test does not have
/// to touch the process environment.
fn resolve_cache_dir(explicit: Option<PathBuf>) -> Option<PathBuf> {
    match explicit {
        Some(path) => (!path.as_os_str().is_empty()).then_some(path),
        None => default_cache_dir(),
    }
}

/// The cache directory the platform names, by convention.
fn default_cache_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("LOCALAPPDATA")?;
        Some(PathBuf::from(base).join("pdfextractor").join("bridge"))
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join("Library/Caches/pdfextractor/bridge"))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        // `XDG_CACHE_HOME` is a full directory, not a base to append `~/.cache` to, and
        // the specification says a relative one is ignored.
        if let Some(base) = std::env::var_os("XDG_CACHE_HOME") {
            let base = PathBuf::from(base);
            if base.is_absolute() {
                return Some(base.join("pdfextractor").join("bridge"));
            }
        }
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join(".cache/pdfextractor/bridge"))
    }
}

/// The name one conversion is kept under: the input's bytes, the target it was read as,
/// and the LibreOffice that did it.
///
/// The bytes and not the path, so the same document in two folders is one entry, and an
/// edited document is a different one. The program is part of it because a LibreOffice
/// upgrade can change what it writes: serving a package written by the previous version
/// would make the reading depend on which machine converted it first.
fn cache_key(input: &Path, target: BridgeTarget, soffice: &Path) -> Option<String> {
    use sha2::{Digest as _, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(b"pdfextractor-bridge/2\0");
    hasher.update(target.extension().as_bytes());
    hasher.update([0u8]);
    let program = std::fs::metadata(soffice).ok()?;
    hasher.update(soffice.as_os_str().as_encoded_bytes());
    hasher.update(program.len().to_le_bytes());
    if let Ok(modified) = program.modified() {
        if let Ok(since) = modified.duration_since(std::time::UNIX_EPOCH) {
            hasher.update(since.as_secs().to_le_bytes());
            hasher.update(since.subsec_nanos().to_le_bytes());
        }
    }
    let mut file = File::open(input).ok()?;
    std::io::copy(&mut file, &mut hasher).ok()?;
    Some(
        hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    )
}

/// `input`'s conversion and its size, when the cache holds one. A hit is a use: the
/// entry's modified time is what the pruning reads.
fn cached_entry(
    dir: &Path,
    input: &Path,
    target: BridgeTarget,
    soffice: &Path,
) -> Option<(PathBuf, u64)> {
    let path = dir.join(format!(
        "{}.{}",
        cache_key(input, target, soffice)?,
        target.extension()
    ));
    let metadata = std::fs::metadata(&path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    if let Ok(file) = File::options().write(true).open(&path) {
        let now = std::time::SystemTime::now();
        let _ = file.set_times(
            std::fs::FileTimes::new()
                .set_accessed(now)
                .set_modified(now),
        );
    }
    Some((path, metadata.len()))
}

/// Keep `produced` as the conversion of `input`, and tidy the cache afterwards.
///
/// The copy lands under a name of its own and takes the entry's name in one rename, so a
/// reader never sees half a package; a copy that fails leaves no entry, and the run that
/// made it reads its own scratch file as before. The directory and the entry are private:
/// what is kept there is a copy of a document the user read.
fn store_entry(dir: &Path, produced: &Path, input: &Path, target: BridgeTarget, soffice: &Path) {
    let Some(key) = cache_key(input, target, soffice) else {
        return;
    };
    if create_cache_dir(dir).is_err() {
        return;
    }
    let path = dir.join(format!("{key}.{}", target.extension()));
    if path.is_file() {
        return;
    }
    // Named for this write, not only this process: two workers holding copies of
    // one document store the same key at once.
    static WRITES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let staging = dir.join(format!(
        "{key}.{}-{}.{}",
        std::process::id(),
        WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        target.extension()
    ));
    if std::fs::copy(produced, &staging).is_err() || keep_private(&staging).is_err() {
        let _ = std::fs::remove_file(&staging);
        return;
    }
    if std::fs::rename(&staging, &path).is_err() {
        let _ = std::fs::remove_file(&staging);
        return;
    }
    prune_cache(dir, CACHE_MAX_AGE, CACHE_MAX_BYTES);
}

/// Make the cache directory if it is not there, private to the user: what it holds is a
/// copy of a document the user read.
fn create_cache_dir(dir: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir_all(dir)
    }
}

/// Make a file readable and writable only by its owner.
fn keep_private(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}

/// Remove entries nobody has used for `max_age`, then the oldest until the cache is
/// within `max_bytes`.
///
/// Best effort: pruning is housekeeping, and a cache that cannot be tidied is worse to
/// refuse a reading over than to leave large.
fn prune_cache(dir: &Path, max_age: Duration, max_bytes: u64) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let now = std::time::SystemTime::now();
    let mut kept: Vec<(PathBuf, std::time::SystemTime, u64)> = Vec::new();
    for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        let used = metadata.modified().unwrap_or(now);
        if now.duration_since(used).is_ok_and(|age| age > max_age) {
            let _ = std::fs::remove_file(entry.path());
            continue;
        }
        kept.push((entry.path(), used, metadata.len()));
    }
    let mut total: u64 = kept.iter().map(|(_, _, size)| size).sum();
    if total <= max_bytes {
        return;
    }
    kept.sort_by_key(|(_, used, _)| *used);
    for (path, _, size) in kept {
        if total <= max_bytes {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= size;
        }
    }
}

/// A directory under the system's temporary area, removed on drop.
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(tag: &str) -> Result<Self> {
        let path = private_scratch_dir(tag)
            .with_context(|| format!("create a {tag} scratch directory"))?;
        Ok(Self { path })
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A conversion that outlives its budget is killed rather than waited on.
    #[cfg(unix)]
    #[test]
    fn a_bridge_conversion_over_its_time_budget_is_killed() {
        let mut child = Command::new("sh")
            .arg("-c")
            .arg("sleep 30")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn a sleeping child");
        let budget = Limits {
            bridge_timeout: Duration::ZERO,
            ..Limits::default()
        };
        let started = std::time::Instant::now();
        let error = wait_for_bridge(
            &mut child,
            &[PathBuf::from("/nonexistent/bridge/out.docx")],
            &budget,
        )
        .expect_err("a spent budget kills the conversion");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "waited {:?} for a killed child",
            started.elapsed()
        );
        assert!(error.to_string().contains("timed out"), "{error}");
        assert!(
            child.try_wait().expect("reap the child").is_some(),
            "the conversion was left running"
        );
    }

    /// LibreOffice is handed a URI, and the spelling has to survive the paths
    /// it runs under: a space or a `#` in the temporary directory (a Windows
    /// user's name, most often) must not split or end it.
    #[test]
    fn a_profile_path_is_a_file_uri() {
        assert_eq!(
            profile_url(Path::new("/tmp/pdfe-bridge-1-2-0/profile")),
            "file:///tmp/pdfe-bridge-1-2-0/profile"
        );
        assert_eq!(
            profile_url(Path::new(r"C:\Users\John Smith\AppData\Local\Temp\p")),
            "file:///C:/Users/John%20Smith/AppData/Local/Temp/p"
        );
        assert_eq!(profile_url(Path::new("/tmp/a#b/c")), "file:///tmp/a%23b/c");
    }

    /// A conversion that writes more than the output budget is stopped while it
    /// runs, not measured after it has finished.
    #[cfg(unix)]
    #[test]
    fn a_bridge_output_over_its_budget_is_refused_while_it_runs() {
        let dir = std::env::temp_dir().join(format!("pdfe-bridge-budget-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("make the scratch directory");
        let produced = dir.join("out.docx");
        let mut child = Command::new("sh")
            .arg("-c")
            .arg(format!(
                "printf 'far too big' > '{}'; sleep 30",
                produced.display()
            ))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn a writing child");
        let budget = Limits {
            max_bridge_output_bytes: 4,
            bridge_timeout: Duration::from_secs(20),
            ..Limits::default()
        };
        let error = wait_for_bridge(&mut child, std::slice::from_ref(&produced), &budget)
            .expect_err("eleven bytes are over a four-byte budget");
        assert!(error.to_string().contains("limit is 4 bytes"), "{error}");
        assert!(
            child.try_wait().expect("reap the child").is_some(),
            "the conversion was left running"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `soffice` is a launcher that starts the real converter and waits for it.
    /// Stopping a conversion stops the process the launcher started too, not
    /// only the launcher: the stand-in here starts a `sleep` the way the launcher
    /// starts `soffice.bin`, and that grandchild must be gone afterwards.
    #[cfg(unix)]
    #[test]
    fn stopping_a_bridge_stops_the_converter_its_launcher_started() {
        let dir = private_scratch_dir("bridge-group").expect("scratch");
        let pid_file = dir.join("grandchild.pid");
        let mut command = Command::new("sh");
        command
            .arg("-c")
            .arg(format!(
                "sleep 60 & echo $! > '{}'; wait",
                pid_file.display()
            ))
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let mut child = command.spawn().expect("spawn the launcher stand-in");
        let mut grandchild = None;
        for _ in 0..200 {
            if let Some(pid) = std::fs::read_to_string(&pid_file)
                .ok()
                .and_then(|text| text.trim().parse::<i32>().ok())
            {
                grandchild = Some(pid);
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let grandchild = grandchild.expect("the launcher started its converter");
        stop_bridge(&mut child);
        // Gone, or a zombie waiting for init to reap it: either way not running.
        let running = |pid: i32| {
            std::fs::read_to_string(format!("/proc/{pid}/stat"))
                .map(|stat| !stat.contains(") Z "))
                .unwrap_or(false)
                || (!std::path::Path::new("/proc").exists()
                    && Command::new("kill")
                        .args(["-0", &pid.to_string()])
                        .status()
                        .is_ok_and(|status| status.success()))
        };
        let mut still = true;
        for _ in 0..200 {
            if !running(grandchild) {
                still = false;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            !still,
            "the converter {grandchild} outlived its stopped launcher"
        );
    }

    /// The bridge is watched while it runs: a conversion that outlives its time
    /// budget is killed and reaped rather than waited out.
    #[test]
    fn a_bridge_that_outlives_its_budget_is_stopped() {
        let dir = std::env::temp_dir().join(format!("pdfe-bridge-timeout-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("make the scratch directory");
        let produced = dir.join("out.docx");
        let mut child = Command::new("sh")
            .arg("-c")
            .arg("sleep 30")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn a sleeping child");
        let budget = Limits {
            bridge_timeout: Duration::ZERO,
            ..Limits::default()
        };
        let error = wait_for_bridge(&mut child, std::slice::from_ref(&produced), &budget)
            .expect_err("the child outlives a zero budget");
        assert!(error.to_string().contains("timed out"), "{error}");
        assert!(
            child.try_wait().expect("reap the child").is_some(),
            "the conversion was left running"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn named(name: &str) -> PathBuf {
        PathBuf::from(name)
    }

    /// A compound-file header, so `sniff` calls the bytes one.
    fn compound(streams: &[&str]) -> Vec<u8> {
        let mut data = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        for stream in streams {
            let name: Vec<u8> = stream.encode_utf16().flat_map(u16::to_le_bytes).collect();
            data.extend_from_slice(&name);
            data.extend_from_slice(&[0, 0]);
        }
        data
    }

    /// A ZIP whose central directory names `parts`, as a real package does.
    fn package(parts: &[&str]) -> Vec<u8> {
        let mut data = b"PK\x03\x04".to_vec();
        for part in parts {
            data.extend_from_slice(part.as_bytes());
            data.extend_from_slice(&[0, 0]);
        }
        data
    }

    #[test]
    fn the_extension_does_not_decide_the_format() {
        assert_eq!(
            detect_bytes(&named("report.wps"), b"%PDF-1.7\n%\xE2\xE3"),
            Format::Pdf
        );
        assert_eq!(
            detect_bytes(&named("letter.wps"), b"{\\rtf1\\ansi"),
            Format::Flow("rtf")
        );
        assert_eq!(
            detect_bytes(&named("page.wps"), b"<!DOCTYPE html><html>"),
            Format::Flow("html")
        );
    }

    #[test]
    fn a_zip_is_what_its_parts_say() {
        assert_eq!(
            detect_bytes(&named("letter.wps"), &package(&["word/document.xml"])),
            Format::Docx
        );
        assert_eq!(
            detect_bytes(&named("sheet.wps"), &package(&["xl/workbook.xml"])),
            Format::Xlsx
        );
        assert_eq!(
            detect_bytes(
                &named("ledger.wps"),
                &package(&["application/vnd.oasis.opendocument.spreadsheet"])
            ),
            Format::Ods,
            "an ODF spreadsheet is read whatever it is called"
        );
        assert_eq!(
            detect_bytes(
                &named("deck.wps"),
                &package(&["application/vnd.oasis.opendocument.presentation"])
            ),
            Format::Odp,
            "an ODF presentation is read whatever it is called"
        );
        assert_eq!(
            detect_bytes(&named("book.epub"), &package(&["META-INF/container.xml"])),
            Format::Epub
        );
        assert_eq!(
            detect_bytes(&named("book.wps"), &package(&["META-INF/container.xml"])),
            Format::Epub,
            "a book is a book whatever it is called"
        );
        assert_eq!(
            detect_bytes(&named("deck.wps"), &package(&["ppt/presentation.xml"])),
            Format::Pptx,
            "a deck is a deck whatever it is called"
        );
    }

    #[test]
    fn a_plain_image_is_named_by_its_signature() {
        let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
        assert_eq!(
            detect_bytes(&named("scan.dat"), png),
            Format::Image {
                mimetype: "image/png"
            },
            "an image is an image whatever its name says"
        );
        assert_eq!(
            detect_bytes(&named("photo.dat"), &[0xFF, 0xD8, 0xFF, 0xE0]),
            Format::Image {
                mimetype: "image/jpeg"
            }
        );
        assert_eq!(
            detect_bytes(&named("page.dat"), b"II*\0\x08\0\0\0"),
            Format::Image {
                mimetype: "image/tiff"
            }
        );
        let mut bmp = b"BM".to_vec();
        bmp.extend_from_slice(&[0; 12]);
        assert_eq!(
            detect_bytes(&named("shot.dat"), &bmp),
            Format::Image {
                mimetype: "image/bmp"
            }
        );
        assert_eq!(
            detect_bytes(&named("still.dat"), b"RIFF\x18\0\0\0WEBPVP8X"),
            Format::Image {
                mimetype: "image/webp"
            }
        );
        // A JP2 opens with its signature box; the box's own length and the
        // four magic bytes are what name it, so the extension gets no vote.
        assert_eq!(
            detect_bytes(
                &named("scan.dat"),
                b"\0\0\0\x0cjP  \r\n\x87\n\0\0\0\x14ftypjp2 "
            ),
            Format::Image {
                mimetype: "image/jp2"
            }
        );
    }

    #[test]
    fn a_message_is_read_by_its_name() {
        // A message's bytes are prose, so the extension is what names it: the
        // same text under another name is text, and it reads as it always did.
        let message = b"Subject: hello\nMIME-Version: 1.0\n\nHi.\n";
        assert_eq!(detect_bytes(&named("message.eml"), message), Format::Eml);
        assert_eq!(
            detect_bytes(&named("message.wps"), message),
            Format::Flow("txt")
        );
        assert_eq!(
            detect_bytes(&named("MESSAGE.EML"), message),
            Format::Eml,
            "an extension is matched without its case"
        );
    }

    #[test]
    fn a_broken_image_keeps_the_reader_its_extension_asks_for() {
        // Words under an image's name are a broken image, not a document:
        // the parse error names what was expected.
        for (name, mimetype) in [
            ("broken.png", "image/png"),
            ("broken.jpg", "image/jpeg"),
            ("broken.tiff", "image/tiff"),
            ("broken.bmp", "image/bmp"),
            ("broken.webp", "image/webp"),
            ("broken.jp2", "image/jp2"),
        ] {
            assert_eq!(
                detect_bytes(&named(name), b"not really an image"),
                Format::Image { mimetype },
                "{name}"
            );
        }
    }

    #[test]
    fn a_word_stream_makes_a_compound_file_a_word_document() {
        assert_eq!(
            detect_bytes(&named("letter.wps"), &compound(&["WordDocument", "1Table"])),
            Format::Doc
        );
    }

    #[test]
    fn works_compound_files_go_to_the_bridge_by_family() {
        let writer = compound(&["CompObj", "Contents"]);
        assert_eq!(
            detect_bytes(&named("old.wps"), &writer),
            Format::Bridge {
                target: BridgeTarget::Docx,
                mimetype: WORKS_MIME,
                label: "a Microsoft Works document",
            }
        );
        assert_eq!(
            detect_bytes(&named("old.wks"), &writer),
            Format::Bridge {
                target: BridgeTarget::Xlsx,
                mimetype: WORKS_MIME,
                label: "a Microsoft Works spreadsheet",
            }
        );
        assert_eq!(
            detect_bytes(&named("old.xls"), &compound(&["Workbook"])),
            Format::Bridge {
                target: BridgeTarget::Xlsx,
                mimetype: EXCEL_MIME,
                label: "a legacy Excel workbook",
            }
        );
        assert_eq!(
            detect_bytes(&named("manual.wpd"), &compound(&["PerfectOffice_MAIN"])),
            Format::Bridge {
                target: BridgeTarget::Docx,
                mimetype: WORDPERFECT_MIME,
                label: "a WordPerfect document",
            }
        );
    }

    #[test]
    fn a_wordperfect_stream_names_the_document_whatever_it_is_called() {
        // The directory is the signature: Corel's writer named the stream the
        // document lives in, and `.docx` is a name the built-in readers own. A
        // reader chosen by that name would hand Writer's package reader a binary
        // stream it cannot open; the bytes say the bridge is the only reader.
        let wordperfect = compound(&["PerfectOffice_MAIN"]);
        for name in ["manual.wpd", "manual.docx", "manual.wps"] {
            assert_eq!(
                detect_bytes(&named(name), &wordperfect),
                Format::Bridge {
                    target: BridgeTarget::Docx,
                    mimetype: WORDPERFECT_MIME,
                    label: "a WordPerfect document",
                },
                "{name}"
            );
        }
    }

    #[test]
    fn a_powerpoint_stream_sends_a_compound_file_to_the_bridge() {
        // The stream is the signature a real PowerPoint 97-2003 file carries;
        // it decides even when the name says nothing (`deck.bin` is refused
        // before detection runs, so the name here is a `.pptx` that is not one).
        assert_eq!(
            detect_bytes(
                &named("deck.ppt"),
                &compound(&["PowerPoint Document", "Current User"])
            ),
            Format::Bridge {
                target: BridgeTarget::Pptx,
                mimetype: POWERPOINT_MIME,
                label: "a legacy PowerPoint presentation",
            }
        );
        assert_eq!(
            detect_bytes(&named("deck.pptx"), &compound(&["PowerPoint Document"])),
            Format::Bridge {
                target: BridgeTarget::Pptx,
                mimetype: POWERPOINT_MIME,
                label: "a legacy PowerPoint presentation",
            },
            "a compound deck is a legacy deck whatever it is called"
        );
    }

    #[test]
    fn a_workbook_stream_sends_a_compound_file_to_the_bridge() {
        // BIFF's stream is its signature in the same way: a workbook saved under
        // a name that promises a package is Calc's to read, not ours to refuse.
        assert_eq!(
            detect_bytes(&named("ledger.xls"), &compound(&["Workbook", "CompObj"])),
            Format::Bridge {
                target: BridgeTarget::Xlsx,
                mimetype: EXCEL_MIME,
                label: "a legacy Excel workbook",
            }
        );
        assert_eq!(
            detect_bytes(&named("ledger.docx"), &compound(&["Workbook"])),
            Format::Bridge {
                target: BridgeTarget::Xlsx,
                mimetype: EXCEL_MIME,
                label: "a legacy Excel workbook",
            },
            "a compound workbook is a legacy workbook whatever it is called"
        );
        // BIFF5 called the same stream `Book`.
        assert_eq!(
            detect_bytes(&named("ledger.docx"), &compound(&["Book"])),
            Format::Bridge {
                target: BridgeTarget::Xlsx,
                mimetype: EXCEL_MIME,
                label: "a legacy Excel workbook",
            }
        );
    }

    #[test]
    fn a_legacy_presentation_without_the_stream_is_still_bridged_by_name() {
        // PowerPoint 4 and 95 wrote a binary deck that is not this container;
        // Impress reads those too, so the extension is the promise the run
        // makes and the bridge is where it is kept.
        let ppt4 = [0x00, 0x00, 0x0E, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            detect_bytes(&named("deck.ppt"), &ppt4),
            Format::Bridge {
                target: BridgeTarget::Pptx,
                mimetype: POWERPOINT_MIME,
                label: "a legacy PowerPoint presentation",
            }
        );
        // A compound file with no PowerPoint stream is the same promise: the
        // extension says what it is meant to be, and LibreOffice decides.
        assert_eq!(
            detect_bytes(&named("deck.ppt"), &compound(&["CompObj"])),
            Format::Bridge {
                target: BridgeTarget::Pptx,
                mimetype: POWERPOINT_MIME,
                label: "a legacy PowerPoint presentation",
            }
        );
    }

    #[test]
    fn an_older_works_file_is_recognised_by_its_header_and_name() {
        // Every one of the 26 Works spreadsheet samples starts with its own
        // header rather than a container signature — `FF 00 02 00 04 04 05 54`
        // is Works 4/5's — so the extension is what names the format there.
        let sheet = [0xFF, 0x00, 0x02, 0x00, 0x04, 0x04, 0x05, 0x54];
        assert_eq!(
            detect_bytes(&named("SHEET1.WKS"), &sheet),
            Format::Bridge {
                target: BridgeTarget::Xlsx,
                mimetype: WORKS_MIME,
                label: "a Microsoft Works spreadsheet",
            }
        );
    }

    #[test]
    fn the_dos_era_works_signature_is_recognised() {
        let dos = [0x01, 0xFE, 0x01, 0x00, 0x0D, 0x00, 0x00, 0x00, 0xD0, 0x02];
        assert!(matches!(
            detect_bytes(&named("SIMPLE.WPS"), &dos),
            Format::Bridge {
                target: BridgeTarget::Docx,
                ..
            }
        ));
    }

    #[test]
    fn text_keeps_the_reader_its_extension_asks_for() {
        assert_eq!(
            detect_bytes(&named("notes.md"), b"# heading"),
            Format::Flow("md")
        );
        assert_eq!(
            detect_bytes(&named("t.csv"), b"a,b\n1,2"),
            Format::Flow("csv")
        );
        assert_eq!(detect_bytes(&named("t.tsv"), b"a\tb"), Format::Flow("tsv"));
        // A `.wps` that is only words is read as words rather than refused.
        assert_eq!(
            detect_bytes(&named("letter.wps"), b"hello"),
            Format::Flow("txt")
        );
        // A UTF-16 text file is text, not binary.
        let utf16 = [0xFF, 0xFE, b'h', 0, b'i', 0];
        assert_eq!(detect_bytes(&named("t.txt"), &utf16), Format::Flow("txt"));
    }

    #[test]
    fn a_broken_pdf_is_still_reported_as_a_pdf() {
        // Bytes that say nothing must not turn a declared PDF into plain text:
        // the parse error is the useful answer, not a page of binary.
        assert_eq!(
            detect_bytes(&named("broken.pdf"), b"not really a pdf"),
            Format::Pdf
        );
    }

    #[test]
    fn an_unknown_binary_is_named_and_refused() {
        // An ELF header has NULs in the first eight bytes: binary, and no text
        // extension to excuse it.
        let mut binary = vec![0x7F, b'E', b'L', b'F', 0x02, 0x01, 0x01, 0x00];
        binary.extend_from_slice(&[0, 0, 0, 0]);
        assert_eq!(
            detect_bytes(&named("a.bin"), &binary),
            Format::Unsupported("a binary file of no format this reads")
        );
        // The same bytes under a `.txt` name are still text: the text reader
        // decodes whatever it is given, and refusing would help nobody.
        assert_eq!(detect_bytes(&named("a.txt"), &binary), Format::Flow("txt"));
        assert_eq!(
            detect_bytes(&named("a.doc"), &compound(&["CompObj"])),
            Format::Unsupported("a compound file with no Word stream")
        );
    }

    #[test]
    fn what_the_bridge_reads_is_more_than_what_only_it_can_read() {
        // A legacy `.doc`: read here, and read differently here than through
        // Writer, so its reading depends on the bridge without the bridge being
        // its only reader.
        assert_eq!(
            detect_bytes(&named("brief.doc"), &compound(&["WordDocument"])),
            Format::Doc
        );
        assert!(reads_through_libreoffice(Format::Doc));
        assert!(!is_bridged("doc"), "a `.doc` has a reader here");

        // A Works file: no reader here at all, so the bridge is not a better
        // reading of it but the only one.
        let works = [0x01, 0xFE, 0x00, 0x00];
        assert!(reads_through_libreoffice(detect_bytes(
            &named("ledger.wks"),
            &works
        )));
        assert!(is_bridged("wks"));

        // And the formats that are neither: what is read here is read here.
        assert!(!reads_through_libreoffice(Format::Pdf));
        assert!(!reads_through_libreoffice(Format::Flow("html")));
        assert!(!reads_through_libreoffice(detect_bytes(
            &named("report.docx"),
            &package(&["word/document.xml"])
        )));
    }

    /// An override is used or refused, and the file has to be a program this
    /// process may execute: a missing name, a directory or a file with no
    /// execute bit is none.
    #[test]
    fn an_override_is_verified_and_never_falls_back() {
        let missing =
            std::env::temp_dir().join(format!("pdfe-no-such-soffice-{}", std::process::id()));
        assert_eq!(resolve_soffice(Some(missing)), None);
        let real = std::env::current_exe().expect("the test binary");
        assert_eq!(resolve_soffice(Some(real.clone())), Some(real));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let directory =
                std::env::temp_dir().join(format!("pdfe-soffice-{}", std::process::id()));
            std::fs::create_dir_all(&directory).expect("scratch dir");
            let fake = directory.join("soffice");
            std::fs::write(&fake, b"#!/bin/sh\n").expect("fake binary");
            assert_eq!(
                resolve_soffice(Some(fake.clone())),
                None,
                "a file with no execute bit was taken as the program"
            );
            std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755))
                .expect("make it executable");
            assert_eq!(resolve_soffice(Some(fake.clone())), Some(fake));
            let _ = std::fs::remove_dir_all(&directory);
        }
    }

    /// The implicit lookup is a list of install paths, not `PATH`: an
    /// executable planted in a searched directory is never chosen.
    #[test]
    fn the_implicit_locations_are_absolute_install_paths() {
        let locations = fixed_soffice_locations();
        assert!(!locations.is_empty(), "no install location is checked");
        assert!(
            locations.iter().all(|path| path.is_absolute()),
            "an implicit location is relative: {locations:?}"
        );
    }

    /// A PDF, a package or an image is never asked anything further: its own
    /// signature settles it in the first bytes, without reading the file.
    #[test]
    fn only_a_possible_legacy_document_is_read_in_full() {
        let dir = std::env::temp_dir().join(format!("pdfe-bridge-target-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("make the scratch directory");
        let pdf = dir.join("a.pdf");
        std::fs::write(&pdf, b"%PDF-1.7\n1 0 obj\n").expect("write the PDF head");
        assert_eq!(bridge_target(&pdf), None);
        let package = dir.join("b.wps");
        std::fs::write(&package, b"PK\x03\x04 rest of a package").expect("write the package head");
        assert_eq!(bridge_target(&package), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A compound file is read whole: its Word stream is named in a directory
    /// sector, not in its header, so the head alone cannot answer.
    #[test]
    fn a_compound_word_document_is_a_legacy_word_document() {
        let dir = std::env::temp_dir().join(format!("pdfe-bridge-doc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("make the scratch directory");
        let path = dir.join("letter.doc");
        let mut bytes = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        for unit in "WordDocument".encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        // Enough zeros that the stream name sits past any small head.
        bytes.extend(std::iter::repeat_n(0u8, 16 * 1024));
        std::fs::write(&path, &bytes).expect("write the compound file");
        assert_eq!(bridge_target(&path), Some(BridgeTarget::Docx));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// One invocation converts every document it is given: that is what makes a
    /// run's legacy documents pay one start-up.
    /// Two documents of one stem write one file, so they never share a run: read
    /// from one output directory, each would be taken for the other.
    #[test]
    fn inputs_that_would_write_one_file_are_never_in_one_batch() {
        let inputs: Vec<PathBuf> = [
            "2024/report.doc",
            "2025/report.doc",
            "2025/Report.wps",
            "2025/letter.doc",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let cut = batches(&inputs);
        assert_eq!(cut.iter().map(Vec::len).sum::<usize>(), inputs.len());
        for batch in &cut {
            let names: std::collections::HashSet<String> = batch
                .iter()
                .map(|input| {
                    output_path(Path::new("out"), input, BridgeTarget::Docx)
                        .to_string_lossy()
                        .to_lowercase()
                })
                .collect();
            assert_eq!(names.len(), batch.len(), "{batch:?} share an output");
        }
        let many: Vec<PathBuf> = (0..40).map(|n| PathBuf::from(format!("{n}.doc"))).collect();
        assert!(batches(&many).iter().all(|batch| batch.len() <= BATCH));
        assert_eq!(batches(&many).concat(), many, "the order is the run's own");
    }

    /// A batch LibreOffice failed or was stopped in is not evidence of anything:
    /// the half-written file it left must be neither kept nor cached.
    #[cfg(unix)]
    #[test]
    fn a_failed_batch_leaves_nothing_behind() {
        use std::os::unix::fs::PermissionsExt as _;
        let scratch = TempDir::new("failed-batch");
        let script = scratch.path.join("soffice");
        std::fs::write(
            &script,
            r#"#!/bin/sh
while [ $# -gt 0 ]; do
  case "$1" in
    --outdir) out="$2"; shift ;;
    *.doc) printf half > "$out/$(basename "$1" .doc).docx" ;;
  esac
  shift
done
exit 1
"#,
        )
        .expect("write the fake soffice");
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
            .expect("make it executable");
        let inputs: Vec<PathBuf> = ["a.doc", "b.doc"]
            .iter()
            .map(|name| scratch.path.join(name))
            .collect();
        for input in &inputs {
            std::fs::write(input, input.to_string_lossy().as_bytes()).expect("an input");
        }
        let cache = scratch.path.join("cache");
        preconvert_group(
            &script,
            &inputs,
            BridgeTarget::Docx,
            &Limits::default(),
            Some(&cache),
        );
        for input in &inputs {
            assert!(
                !already_converted(input, BridgeTarget::Docx, &script, Some(&cache)),
                "{} was kept from a failed run",
                input.display()
            );
        }
    }

    #[test]
    fn one_command_carries_every_input() {
        let command = bridge_command(
            Path::new("soffice"),
            Path::new("/tmp/profile"),
            Path::new("/tmp/out"),
            &[PathBuf::from("a.doc"), PathBuf::from("b.doc")],
            BridgeTarget::Docx,
        );
        let args: Vec<String> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args.iter().filter(|arg| *arg == "a.doc").count(), 1);
        assert_eq!(args.iter().filter(|arg| *arg == "b.doc").count(), 1);
        assert!(args.iter().any(|arg| arg == "--convert-to"));
    }

    /// The bridge is handed the document it is asked about, never a secret
    /// about another document in the same run: `Command` records the removal,
    /// so the child inherits no value even when the parent's environment has
    /// one.
    #[test]
    fn the_bridge_does_not_inherit_the_pdf_password() {
        let command = bridge_command(
            Path::new("soffice"),
            Path::new("/tmp/profile"),
            Path::new("/tmp/out"),
            &[PathBuf::from("in.doc")],
            BridgeTarget::Docx,
        );
        assert!(
            command.get_envs().any(
                |(key, value)| key == std::ffi::OsStr::new(PDF_PASSWORD_ENV) && value.is_none()
            ),
            "the child would inherit {PDF_PASSWORD_ENV}"
        );
    }

    /// Scratch directories are created, not reused, and are private: a stale one
    /// from a crashed run is never written into, and another user cannot read the
    /// converted document while it is there.
    #[test]
    fn scratch_directories_are_fresh_and_private() {
        let first = private_scratch_dir("test").expect("a scratch directory");
        let second = private_scratch_dir("test").expect("a second scratch directory");
        assert_ne!(first, second, "two runs shared a scratch directory");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&first)
                .expect("the scratch directory")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o700, "the scratch directory is not private");
        }
        let _ = std::fs::remove_dir_all(&first);
        let _ = std::fs::remove_dir_all(&second);
    }

    /// A directory under the temporary area that removes itself, so the cache tests
    /// work in one of their own rather than in the user's cache.
    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("pdfe-cache-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("a test cache directory");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    /// A `soffice` that records each call and copies `package` into the `--outdir` under
    /// the input's stem: enough of a conversion to see whether one was started.
    #[cfg(unix)]
    fn fake_soffice(scratch: &Path, log: &Path, package: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt as _;
        let script = scratch.join("soffice");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\n\
                 printf '%s\\n' \"$*\" >> '{log}'\n\
                 outdir=''\n\
                 prev=''\n\
                 for arg in \"$@\"; do\n\
                 \tif [ \"$prev\" = '--outdir' ]; then outdir=\"$arg\"; fi\n\
                 \tprev=\"$arg\"\n\
                 done\n\
                 name=$(basename \"$prev\")\n\
                 stem=\"${{name%.*}}\"\n\
                 cp '{package}' \"$outdir/$stem.docx\"\n",
                log = log.display(),
                package = package.display(),
            ),
        )
        .expect("write the fake soffice");
        let mut permissions = std::fs::metadata(&script)
            .expect("stat the fake soffice")
            .permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script, permissions).expect("make it executable");
        script
    }

    /// The cache is the override or the platform's own directory, and an empty override
    /// turns it off rather than naming the current directory.
    #[test]
    fn the_cache_is_the_override_or_the_platforms_own_directory() {
        assert_eq!(
            resolve_cache_dir(Some(PathBuf::from("/tmp/pdfe-cache"))),
            Some(PathBuf::from("/tmp/pdfe-cache"))
        );
        assert_eq!(
            resolve_cache_dir(Some(PathBuf::new())),
            None,
            "an empty override named a directory"
        );
        if let Some(default) = default_cache_dir() {
            assert!(default.is_absolute(), "{default:?}");
            assert!(default.ends_with("bridge"), "{default:?}");
        }
    }

    /// The same bytes under another name are the same conversion, and an edited
    /// document is a different one: the key reads the bytes, never the path.
    #[cfg(unix)]
    #[test]
    fn a_conversion_is_reused_for_the_same_bytes_and_not_for_changed_ones() {
        let scratch = TempDir::new("reuse");
        let docs = scratch.path.join("docs");
        std::fs::create_dir_all(&docs).expect("make the input directory");
        let doc = docs.join("letter.doc");
        std::fs::write(&doc, b"a legacy document").expect("write the input");
        let package = scratch.path.join("converted.docx");
        std::fs::write(&package, b"a package").expect("write the conversion");
        let log = scratch.path.join("calls.log");
        let soffice = fake_soffice(&scratch.path, &log, &package);
        let cache = scratch.path.join("cache");
        let budget = Limits::default();
        let calls = || {
            std::fs::read_to_string(&log)
                .unwrap_or_default()
                .lines()
                .count()
        };
        let read = |input: &Path| {
            bridge_with_program(
                input,
                BridgeTarget::Docx,
                "a legacy .doc",
                &budget,
                &soffice,
                Some(&cache),
            )
            .expect("the document is read")
        };

        let first = read(&doc);
        assert_eq!(std::fs::read(first.path()).expect("read it"), b"a package");
        assert_eq!(calls(), 1, "the first read did not convert");

        // The same bytes under another name: the path is not in the key, so no start-up is
        // paid again.
        let copy = docs.join("again.doc");
        std::fs::copy(&doc, &copy).expect("copy the input");
        let second = read(&copy);
        assert_eq!(std::fs::read(second.path()).expect("read it"), b"a package");
        assert_eq!(
            calls(),
            1,
            "LibreOffice was started again for the same bytes"
        );

        // An edited document is a different reading, and gets its own entry.
        std::fs::write(&copy, b"a legacy document, edited").expect("edit the input");
        let third = read(&copy);
        assert_eq!(std::fs::read(third.path()).expect("read it"), b"a package");
        assert_eq!(
            calls(),
            2,
            "the edited document was served from the old entry"
        );
        assert_eq!(std::fs::read_dir(&cache).expect("the cache").count(), 2);

        // What is kept is a copy of the user's document: only the user may read it.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = |path: &Path| {
                std::fs::metadata(path)
                    .expect("the entry")
                    .permissions()
                    .mode()
                    & 0o777
            };
            assert_eq!(mode(&cache), 0o700, "the cache directory is not private");
            for entry in std::fs::read_dir(&cache).expect("the cache").flatten() {
                assert_eq!(mode(&entry.path()), 0o600, "{:?}", entry.path());
            }
        }
    }

    /// A package kept under a larger budget is still held to this run's: a limit that would
    /// refuse the reading cold must refuse it warm, and the cache is not asked to convert
    /// again to say so.
    #[cfg(unix)]
    #[test]
    fn a_cached_package_over_this_runs_budget_is_refused() {
        let scratch = TempDir::new("budget");
        let doc = scratch.path.join("letter.doc");
        std::fs::write(&doc, b"a legacy document").expect("write the input");
        let package = scratch.path.join("converted.docx");
        std::fs::write(&package, vec![b'x'; 4096]).expect("write the conversion");
        let log = scratch.path.join("calls.log");
        let soffice = fake_soffice(&scratch.path, &log, &package);
        let cache = scratch.path.join("cache");
        let read = |budget: &Limits| {
            bridge_with_program(
                &doc,
                BridgeTarget::Docx,
                "a legacy .doc",
                budget,
                &soffice,
                Some(&cache),
            )
        };

        read(&Limits::default()).expect("the first read keeps its conversion");
        let calls = std::fs::read_to_string(&log)
            .unwrap_or_default()
            .lines()
            .count();
        let small = Limits {
            max_bridge_output_bytes: 1024,
            ..Limits::default()
        };
        match read(&small) {
            Ok(_) => panic!("a package over the budget was served from the cache"),
            Err(error) => assert!(error.to_string().contains("1024"), "{error}"),
        }
        assert_eq!(
            std::fs::read_to_string(&log)
                .unwrap_or_default()
                .lines()
                .count(),
            calls,
            "the refusal started LibreOffice again"
        );
    }

    /// Unused entries go by age, and the oldest-used go when the cache is over its size:
    /// a cache is housekeeping, and it must not grow without end.
    #[test]
    fn an_entry_goes_when_it_is_old_and_the_oldest_goes_when_the_cache_is_full() {
        let scratch = TempDir::new("prune");
        let old = scratch.path.join("old.docx");
        std::fs::write(&old, vec![0u8; 64]).expect("write an entry");
        let a_year_ago = std::time::SystemTime::now() - Duration::from_secs(365 * 24 * 60 * 60);
        let file = File::options().write(true).open(&old).expect("open it");
        file.set_times(
            std::fs::FileTimes::new()
                .set_accessed(a_year_ago)
                .set_modified(a_year_ago),
        )
        .expect("age the entry");
        drop(file);
        let fresh = scratch.path.join("fresh.docx");
        std::fs::write(&fresh, vec![0u8; 64]).expect("write a fresh entry");

        prune_cache(
            &scratch.path,
            Duration::from_secs(30 * 24 * 60 * 60),
            1 << 20,
        );
        assert!(!old.exists(), "an entry a year unused stayed");
        assert!(fresh.exists(), "an entry in use was removed by age");

        prune_cache(&scratch.path, Duration::from_secs(30 * 24 * 60 * 60), 32);
        assert!(!fresh.exists(), "the cache stayed over its size");
    }
}
