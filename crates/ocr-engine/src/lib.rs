//! OCR via Tesseract.
//!
//! OCR is a required feature. We reuse Tesseract (the mature open-source engine)
//! through the `leptess` bindings rather than reimplementing recognition, and we
//! own the surroundings: image normalisation, word/line grouping, and mapping
//! results into Docling's coordinate space.
//!
//! Word geometry comes from Tesseract's TSV output, whose columns are:
//! `level page_num block_num par_num line_num word_num left top width height conf text`
//! with `level == 5` marking word rows.

pub mod preprocess;

#[cfg(feature = "tesseract")]
use anyhow::Context;
use anyhow::Result;
#[cfg(feature = "tesseract")]
use std::io::Cursor;
#[cfg(feature = "tesseract")]
use std::path::{Path, PathBuf};

/// A recognised word with a pixel bounding box `[left, top, right, bottom]`.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrWord {
    pub text: String,
    pub bbox: [i32; 4],
    pub confidence: f32,
}

/// A recognised line: its words joined by spaces, plus the union box.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrLine {
    pub text: String,
    pub bbox: [i32; 4],
    pub confidence: f32,
}

/// Everything OCR produced for one image.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OcrResult {
    /// Full text, as Tesseract laid it out.
    pub text: String,
    pub lines: Vec<OcrLine>,
    pub words: Vec<OcrWord>,
}

/// A quarter turn that puts a page upright, applied clockwise.
///
/// A page can be on its side with nothing in the file saying so: a scanner may
/// write the pixels sideways with no PDF `/Rotate`, and an image may carry no
/// EXIF orientation tag at all. Tesseract reads the pixels as stored, so a
/// sideways page comes back as noise unless it is turned first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuarterTurn {
    /// The pixels are already upright.
    #[default]
    AsStored,
    /// Stored on its left side: turn 90° clockwise.
    Clockwise90,
    /// Upside down: turn 180°.
    Clockwise180,
    /// Stored on its right side: turn 270° clockwise (90° anticlockwise).
    Clockwise270,
}

impl QuarterTurn {
    /// Every turn the detector considers, the stored one first.
    pub const ALL: [QuarterTurn; 4] = [
        QuarterTurn::AsStored,
        QuarterTurn::Clockwise90,
        QuarterTurn::Clockwise180,
        QuarterTurn::Clockwise270,
    ];

    /// The turn clockwise, in degrees.
    pub fn degrees(self) -> i32 {
        match self {
            QuarterTurn::AsStored => 0,
            QuarterTurn::Clockwise90 => 90,
            QuarterTurn::Clockwise180 => 180,
            QuarterTurn::Clockwise270 => 270,
        }
    }

    /// True when turning the page swaps its width and height.
    pub fn swaps_axes(self) -> bool {
        matches!(self, QuarterTurn::Clockwise90 | QuarterTurn::Clockwise270)
    }
}

/// True when this build can actually perform OCR.
pub const OCR_ENABLED: bool = cfg!(feature = "tesseract");

/// Default resolution assumed for images that do not declare one. Tesseract
/// warns and assumes badly below ~70 dpi.
#[cfg(feature = "tesseract")]
const FALLBACK_DPI: i32 = 300;

/// The longest edge, in pixels, of the copy the orientation detector reads.
///
/// A page is recognised in up to four orientations to find its upright one, so
/// the detector works on a reduced copy: at 1000 px an A4 page is still around
/// 120 dpi, which is plenty of detail for Tesseract to have an opinion about,
/// at a fraction of the cost of full-size passes.
#[cfg(feature = "tesseract")]
const DETECT_LONG_EDGE: u32 = 1000;

/// The confidence below which a word is noise rather than reading.
#[cfg(feature = "tesseract")]
const DETECT_WORD_CONFIDENCE: f32 = 55.0;

/// The least a reading must contain, in confidence-weighted characters, before
/// it can be a reason to turn the page at all: about a dozen characters at the
/// confidence above.
#[cfg(feature = "tesseract")]
const DETECT_MIN_SCORE: f64 = 600.0;

/// A reading this strong as stored is a page whose lines are the way text
/// reads, so the two *quarter* turns need not be tried — a sideways page can
/// only produce fragments. This is what keeps an upright scan, nearly every
/// page OCR sees, to two recognitions in the detector rather than four: the
/// stored turn and the half turn, which is always read because an upside-down
/// page still has horizontal baselines (see [`OcrEngine::detect_upright`]).
#[cfg(feature = "tesseract")]
const DETECT_SETTLED_SCORE: f64 = 1500.0;

/// How much better another turn must read than the stored pixels before the
/// page is turned. A page that reads a little worse upright than sideways —
/// sparse text, a noisy scan — is not evidence that it was captured sideways.
#[cfg(feature = "tesseract")]
const DETECT_MARGIN: f64 = 1.35;

/// How close to the detector's sample edge a line has to stand to count as flush with it, as
/// a share of the sample's width. Two per cent is a scan's registration error, not a margin.
#[cfg(feature = "tesseract")]
const DETECT_EDGE_TOLERANCE: f64 = 0.02;

/// The same tolerance in pixels: a sample narrow enough that two per cent is under three
/// pixels keeps three, which is the thinnest a stroke is once the page is reduced.
#[cfg(feature = "tesseract")]
const DETECT_EDGE_FLOOR_PX: f64 = 3.0;

/// The fewest lines a page can have and still have an edge share that means anything. With
/// `DETECT_EDGE_MIN_SHARE` below, four lines are two flush ones — the least that can say a
/// page is set to one edge rather than centred. Every scanned fixture here has tens of lines.
#[cfg(feature = "tesseract")]
const DETECT_EDGE_LINES: usize = 4;

/// How much more often the lines must stand flush on the left than on the right: three times.
///
/// The *turned* class is excluded by `DETECT_EDGE_MIN_SHARE`, not by this: C109 measured a page
/// of running text at 1.00 on the left against 0.20–0.33 on the right, and its turned copy at
/// the mirror (0.20–0.33 on the left). What this rejects is justified text, flush on both sides
/// (1.0 against 1.0 fails here) and measured at 1.1–1.5×. It is calibrated to the tightest true
/// positive, `scanned.pdf`'s 1.00 against 0.33 — 3.03 — so a narrower page of running text still
/// clears it.
#[cfg(feature = "tesseract")]
const DETECT_EDGE_MARGIN: f64 = 3.0;

/// At least this share of the lines flush on the left, so two flush lines out of twenty cannot
/// authorize the skip on their own, and so a turned page (0.14–0.33) never does.
#[cfg(feature = "tesseract")]
const DETECT_EDGE_MIN_SHARE: f64 = 0.5;

/// An OCR engine bound to one language.
///
/// `LepTess` is not `Sync`, so each worker owns its own engine. Construction is
/// comparatively expensive, so build one per conversion, not per page.
pub struct OcrEngine {
    #[cfg(feature = "tesseract")]
    tess: leptess::LepTess,
}

/// Where Tesseract should find its data, when the package ships it.
///
/// A released package — the command line's zip, the installed window's bundled
/// copy — carries `tessdata/<lang>.traineddata` beside the executable, so OCR
/// runs on a machine with no Tesseract install of its own (Windows has none to
/// find, and neither macOS nor a minimal container). `None` keeps Tesseract's
/// own default unchanged: its compiled-in data directory, or `TESSDATA_PREFIX`
/// when that is set.
#[cfg(feature = "tesseract")]
fn shipped_datapath(lang: &str) -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let tessdata = tessdata_beside(exe.parent()?, lang)?;
    Some(tessdata.to_string_lossy().into_owned())
}

/// The language data Tesseract could not load, with the language list as the
/// caller wrote it (`deu`, `eng+deu`).
///
/// Tesseract names a missing file on stderr and then hands back an empty page,
/// so a caller that read only the exit status would call a blank document a
/// reading. This is the refusal instead: it names `<lang>.traineddata` and the
/// install routes, and the caller fails without writing anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingLanguageData {
    /// The language list Tesseract was asked for.
    pub lang: String,
}

impl std::fmt::Display for MissingLanguageData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&language_data_refusal(&self.lang))
    }
}

impl std::error::Error for MissingLanguageData {}

/// The sentence a failed engine build carries: the language data Tesseract
/// could not load, and the ways to install it.
///
/// Public because the pipeline's typed refusal says the same words; a caller
/// that adds its own flag name keeps one wording for the routes.
pub fn language_data_refusal(lang: &str) -> String {
    let codes: Vec<&str> = lang.split('+').filter(|l| !l.is_empty()).collect();
    let files = codes
        .iter()
        .map(|code| format!("`{code}.traineddata`"))
        .collect::<Vec<_>>()
        .join(", ");
    let packages = codes
        .iter()
        .map(|code| format!("tesseract-ocr-{code}"))
        .collect::<Vec<_>>()
        .join("` and `");
    if let [code] = codes.as_slice() {
        format!(
            "Tesseract has no {files} for `{lang}`: install the language data — `{packages}` on \
             Debian/Ubuntu, `tesseract-lang` on Homebrew — or put `{code}.traineddata` in the \
             tessdata directory TESSDATA_PREFIX names"
        )
    } else {
        format!(
            "Tesseract could not load the language data for `{lang}` ({files}): install each \
             language's data — `{packages}` on Debian/Ubuntu, `tesseract-lang` on Homebrew — or \
             put the missing files in the tessdata directory TESSDATA_PREFIX names"
        )
    }
}

/// `<beside>/tessdata/<lang>.traineddata`, when the package carries it.
#[cfg(feature = "tesseract")]
fn tessdata_beside(beside: &Path, lang: &str) -> Option<PathBuf> {
    let tessdata = beside.join("tessdata");
    // A package's own tessdata becomes Tesseract's whole world once it is
    // pointed at, so it is pointed at only when it carries *every* requested
    // language: a package with just English must not claim `eng+deu`, or the
    // system's German data would be hidden behind an empty lookup.
    let complete = !lang.is_empty()
        && lang
            .split('+')
            .all(|l| tessdata.join(format!("{l}.traineddata")).is_file());
    complete.then_some(tessdata)
}

impl OcrEngine {
    /// Create an engine for `lang` (e.g. `"eng"`).
    pub fn new(lang: &str) -> Result<Self> {
        #[cfg(feature = "tesseract")]
        {
            // A package that carries its own tessdata points Tesseract at it;
            // anything else leaves Tesseract to its system default.
            let shipped = shipped_datapath(lang);
            // An engine Tesseract will not build is almost always data: the
            // file for a language is not in the tessdata directory it looked
            // in. The refusal names that file and the routes to install it;
            // Tesseract's own stderr lines are still printed above it.
            let tess = leptess::LepTess::new(shipped.as_deref(), lang).map_err(|_| {
                MissingLanguageData {
                    lang: lang.to_string(),
                }
            })?;
            Ok(Self { tess })
        }
        #[cfg(not(feature = "tesseract"))]
        {
            let _ = lang;
            anyhow::bail!("OCR support was not compiled in; rebuild with the `tesseract` feature")
        }
    }

    /// Choose Tesseract's page segmentation mode, 0–13 — the `PageSegMode` of
    /// `publictypes.h` (3 is page mode and 6 one block, which is what the C API
    /// starts in; 7 is one line, 11 sparse text). `leptess` has no typed setter for the mode, but
    /// Tesseract exposes it as a variable and the bindings do.
    pub fn set_psm(&mut self, psm: u8) -> Result<()> {
        #[cfg(feature = "tesseract")]
        {
            if psm > 13 {
                anyhow::bail!("page segmentation mode must be 0–13, got {psm}");
            }
            self.tess
                .set_variable(leptess::Variable::TesseditPagesegMode, &psm.to_string())
                .map_err(|_| anyhow::anyhow!("Tesseract refused the page segmentation mode {psm}"))
        }
        #[cfg(not(feature = "tesseract"))]
        {
            let _ = psm;
            anyhow::bail!("OCR support was not compiled in")
        }
    }

    /// Which way a page has to be turned to be read upright, judged by
    /// Tesseract itself.
    ///
    /// The page is recognised in up to four turns on a reduced copy, and the
    /// turn whose reading holds the most confident text wins.
    /// No extra data is needed: whatever language the engine was built for is
    /// the language the page is judged in.
    ///
    /// The stored pixels keep the page unless another turn reads *clearly*
    /// better (see `DETECT_MARGIN`). A page with little text, a blurry scan
    /// and one this cannot decode all answer [`QuarterTurn::AsStored`], so a
    /// page is never turned on a difference that is only noise.
    ///
    /// The half turn is what catches upside-down text: its baselines are
    /// horizontal, so Tesseract reads it as other words rather than as a turned
    /// page, and only a stronger reading the right way round shows it. It is not
    /// read when the stored reading's own edges say the page is already the right
    /// way up — at least half its lines flush on the left, three times as often as
    /// on the right (`DETECT_EDGE_MARGIN`) — because a recognition is the expensive
    /// half of this check. The two quarter turns are read only when the stored
    /// reading is weak (`DETECT_SETTLED_SCORE`), which is the shape a sideways page
    /// makes.
    /// The detector reduces the page by decoding it, so its `limits` are the
    /// run's image budgets: `--max-image-pixels`, `--max-image-dimension` and
    /// `--max-image-alloc-bytes` govern this decode like every other. A page the
    /// budgets refuse yields the budget's own
    /// [`pdfextractor_limits::LimitError`], and the caller decides what a refused
    /// page means (the command line keeps the stored orientation and reads on).
    pub fn detect_upright(
        &mut self,
        image_bytes: &[u8],
        limits: &pdfextractor_limits::Limits,
    ) -> Result<QuarterTurn> {
        #[cfg(feature = "tesseract")]
        {
            let sample = detection_sample(image_bytes, limits)?;

            let stored = self.read_turn(&sample, QuarterTurn::AsStored)?;
            // The half turn is the expensive half of this check in practice: one more full
            // recognition of the page. The page's own ink says whether it is needed — a page
            // whose lines stand flush on the left `DETECT_EDGE_MARGIN` times as often as on
            // the right is running text the right way up, so the half turn is not read. The
            // quarter turns are still read below when the stored reading is weak, which is
            // the shape a sideways page makes.
            let edges = aligned_edges(&sample);
            let flush = edges.is_some_and(|(left, right)| edges_clear(left, right));
            tracing::debug!(
                "the page's own edges (left, right): {edges:?}; half turn read: {}",
                !flush
            );
            let mut readings = vec![(QuarterTurn::AsStored, stored)];
            if !flush {
                readings.push((
                    QuarterTurn::Clockwise180,
                    self.read_turn(&sample, QuarterTurn::Clockwise180)?,
                ));
            }
            if stored < DETECT_SETTLED_SCORE {
                for turn in [QuarterTurn::Clockwise90, QuarterTurn::Clockwise270] {
                    readings.push((turn, self.read_turn(&sample, turn)?));
                }
            }
            tracing::debug!("orientation readings (turn, score): {readings:?}");
            Ok(choose_upright(&readings))
        }
        #[cfg(not(feature = "tesseract"))]
        {
            let _ = (image_bytes, limits);
            anyhow::bail!("OCR support was not compiled in")
        }
    }

    /// Recognise the reduced page in one turn and score what came back.
    #[cfg(feature = "tesseract")]
    fn read_turn(&mut self, sample: &image::GrayImage, turn: QuarterTurn) -> Result<f64> {
        let turned = match turn {
            QuarterTurn::AsStored => sample.clone(),
            QuarterTurn::Clockwise90 => image::imageops::rotate90(sample),
            QuarterTurn::Clockwise180 => image::imageops::rotate180(sample),
            QuarterTurn::Clockwise270 => image::imageops::rotate270(sample),
        };
        let mut png = Vec::new();
        image::DynamicImage::ImageLuma8(turned)
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .context("failed to encode the image for its orientation check")?;
        Ok(reading_score(&self.recognize(&png)?))
    }

    /// Recognise text in an encoded image (PNG, JPEG, TIFF, BMP...).
    pub fn recognize(&mut self, image_bytes: &[u8]) -> Result<OcrResult> {
        #[cfg(feature = "tesseract")]
        {
            self.tess
                .set_image_from_mem(image_bytes)
                .context("failed to load image into Tesseract (unsupported encoding?)")?;
            // Supply a sane dpi when the image does not carry one.
            self.tess.set_fallback_source_resolution(FALLBACK_DPI);

            let text = self
                .tess
                .get_utf8_text()
                .context("Tesseract failed to produce text")?;
            let tsv = self
                .tess
                .get_tsv_text(0)
                .context("Tesseract failed to produce TSV output")?;

            let mut result = parse_tsv(&tsv);
            result.text = text;
            Ok(result)
        }
        #[cfg(not(feature = "tesseract"))]
        {
            let _ = image_bytes;
            anyhow::bail!("OCR support was not compiled in")
        }
    }
}

impl OcrEngine {
    /// Recognise a page, cutting it at a column band first when it has one.
    ///
    /// Tesseract returns one line per row, so a page set in two columns comes
    /// back with each line holding a line of the left column and the line beside
    /// it (C279). A near-empty vertical band down the middle with ink on both
    /// sides is a column gap: the page is cut there, each half is read on its
    /// own, and the right half's boxes move back by the cut. A page with no such
    /// band is read as one, unchanged.
    pub fn recognize_page(&mut self, image_bytes: &[u8]) -> Result<OcrResult> {
        #[cfg(feature = "tesseract")]
        {
            self.recognize_page_with(image_bytes, None)
        }
        #[cfg(not(feature = "tesseract"))]
        {
            self.recognize(image_bytes)
        }
    }

    /// Recognise a page whose grey pixels the caller already has.
    ///
    /// The column cut reads the pixels in `page` rather than decoding the bytes
    /// again, which is the decode it used to cost on every page. `None` keeps
    /// the old path: the page is decoded here, once.
    pub fn recognize_page_with(
        &mut self,
        image_bytes: &[u8],
        page: Option<&image::GrayImage>,
    ) -> Result<OcrResult> {
        #[cfg(feature = "tesseract")]
        {
            let decoded;
            let page = match page {
                Some(page) => page,
                None => match image::load_from_memory(image_bytes) {
                    Ok(image) => {
                        decoded = image.to_luma8();
                        &decoded
                    }
                    // A page this build cannot decode is handed to the
                    // recogniser as it is, which fails with its own message.
                    Err(_) => return self.recognize(image_bytes),
                },
            };
            if let Some((cut, left, right)) = split_at_column_band(page) {
                let mut result = self.recognize(&left)?;
                let right = self.recognize(&right)?;
                result.lines.extend(right.lines.into_iter().map(|mut line| {
                    line.bbox = offset_bbox(line.bbox, cut);
                    line
                }));
                result.words.extend(right.words.into_iter().map(|mut word| {
                    word.bbox = offset_bbox(word.bbox, cut);
                    word
                }));
                result.text = result
                    .lines
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                return Ok(result);
            }
            self.recognize(image_bytes)
        }
        #[cfg(not(feature = "tesseract"))]
        {
            let _ = page;
            self.recognize(image_bytes)
        }
    }
}

/// A box moved right by the width of the half before it.
#[cfg(feature = "tesseract")]
fn offset_bbox(bbox: [i32; 4], dx: u32) -> [i32; 4] {
    [bbox[0] + dx as i32, bbox[1], bbox[2] + dx as i32, bbox[3]]
}

/// The two halves of a page set in two columns, and the x it is cut at.
#[cfg(feature = "tesseract")]
fn split_at_column_band(image: &image::GrayImage) -> Option<(u32, Vec<u8>, Vec<u8>)> {
    let cut = column_band(image)?;
    let (width, height) = image.dimensions();
    let left = image::imageops::crop_imm(image, 0, 0, cut, height).to_image();
    let right = image::imageops::crop_imm(image, cut, 0, width - cut, height).to_image();
    Some((cut, to_png(left)?, to_png(right)?))
}

/// A grey half-page as the PNG the engine takes.
#[cfg(feature = "tesseract")]
fn to_png(image: image::GrayImage) -> Option<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageLuma8(image)
        .write_to(&mut out, image::ImageFormat::Png)
        .ok()?;
    Some(out.into_inner())
}

/// The x a two-column page is cut at, when it has a column band.
///
/// The band is a run of columns across the middle of the page with almost no
/// ink, and it must have ink on both sides: a short line of text leaves white
/// space to its right, but that is not a column. The run must be at least a
/// fiftieth of the page wide, and each side must hold at least a twentieth of
/// the ink.
#[cfg(feature = "tesseract")]
fn column_band(image: &image::GrayImage) -> Option<u32> {
    let (width, height) = image.dimensions();
    if width < 40 || height < 20 {
        return None;
    }
    let step = 4u32;
    let mut ink = vec![0u32; width as usize];
    let mut rows = 0u32;
    for y in (0..height).step_by(step as usize) {
        rows += 1;
        for x in 0..width {
            if image.get_pixel(x, y)[0] < 128 {
                ink[x as usize] += 1;
            }
        }
    }
    let low = (rows / 100).max(1);
    let (mut best, mut from, mut to) = (0u32, 0u32, 0u32);
    let mut run: Option<u32> = None;
    for x in (width / 4)..(width * 3 / 4) {
        if ink[x as usize] <= low {
            run.get_or_insert(x);
        } else if let Some(start) = run.take() {
            if x - start > best {
                (best, from, to) = (x - start, start, x);
            }
        }
    }
    if let Some(start) = run {
        if width * 3 / 4 - start > best {
            (best, from, to) = (width * 3 / 4 - start, start, width * 3 / 4);
        }
    }
    if best < (width / 50).max(4) {
        return None;
    }
    let left: u32 = ink[..from as usize].iter().sum();
    let right: u32 = ink[to as usize..].iter().sum();
    let total = left + right;
    if total == 0 || left * 20 < total || right * 20 < total {
        return None;
    }
    Some((from + to) / 2)
}

/// The page reduced to the size the orientation detector reads, decoded under
/// the run's image budgets: the detector's decode is one more decode of the
/// page, so it is held to the same ceilings as every other.
#[cfg(feature = "tesseract")]
fn detection_sample(
    image_bytes: &[u8],
    limits: &pdfextractor_limits::Limits,
) -> Result<image::GrayImage> {
    let bitmap = pdfextractor_image_parser::decode_checked(image_bytes, limits)
        .context("failed to decode the image whose orientation was to be found")?;
    Ok(downscale_for_detection(&bitmap))
}

/// The page reduced to the size the orientation detector reads, as grey: the
/// turn is the question, so colour is only a cost here.
#[cfg(feature = "tesseract")]
fn downscale_for_detection(bitmap: &image::DynamicImage) -> image::GrayImage {
    let gray = bitmap.to_luma8();
    let long = gray.width().max(gray.height());
    if long <= DETECT_LONG_EDGE {
        return gray;
    }
    let scale = DETECT_LONG_EDGE as f64 / long as f64;
    let width = ((gray.width() as f64 * scale).round() as u32).max(1);
    let height = ((gray.height() as f64 * scale).round() as u32).max(1);
    image::imageops::resize(&gray, width, height, image::imageops::FilterType::Triangle)
}

/// A pixel darker than this is ink: text or a rule.
///
/// The detector measures on a *downscale*, whose glyph edges are antialiased grey, so this is
/// higher than `preprocess::INK`'s 128 — that one asks a different question of full-resolution
/// pixels (a speck is paper or ink, with nothing in between).
#[cfg(feature = "tesseract")]
const SAMPLE_INK: u8 = 160;

/// A row counts as a line of text when it holds this share of the page's darkest row: the gap
/// between two lines is blank, and a descender must not split one line in two.
#[cfg(feature = "tesseract")]
const LINE_INK_SHARE: f64 = 0.15;

/// The page's lines, each as its ink's `(left, right)` columns, top to bottom.
///
/// One pass over the sample: a row's ink is counted and its extent found together, and a band
/// of rows between two blanks is one line.
#[cfg(feature = "tesseract")]
fn ink_lines(sample: &image::GrayImage) -> Vec<(u32, u32)> {
    let (width, height) = sample.dimensions();
    let raw = sample.as_raw();
    let mut ink = vec![0u64; height as usize];
    let mut extent: Vec<Option<(u32, u32)>> = Vec::with_capacity(height as usize);
    for y in 0..height as usize {
        let row = &raw[y * width as usize..][..width as usize];
        let mut left = u32::MAX;
        let mut right = 0;
        for (x, value) in row.iter().enumerate() {
            if *value < SAMPLE_INK {
                let x = x as u32;
                left = left.min(x);
                right = right.max(x);
                ink[y] += 1;
            }
        }
        extent.push((left != u32::MAX).then_some((left, right)));
    }
    let darkest = ink.iter().copied().max().unwrap_or(0) as f64;
    if darkest <= 0.0 {
        return Vec::new();
    }
    let threshold = darkest * LINE_INK_SHARE;
    let mut lines = Vec::new();
    let mut open: Option<(u32, u32)> = None;
    for y in 0..=height as usize {
        // The row past the page closes a line still open on it.
        if y < height as usize && ink[y] as f64 >= threshold {
            open = Some(match (open, extent[y]) {
                (Some((left, right)), Some((from, to))) => (left.min(from), right.max(to)),
                (Some(edge), None) => edge,
                (None, Some(edge)) => edge,
                (None, None) => (u32::MAX, 0),
            });
        } else if let Some(line) = open.take() {
            lines.push(line);
        }
    }
    lines
}

/// The share of the page's text lines whose left edge stands within
/// `DETECT_EDGE_TOLERANCE` of the page's own leftmost line, and whose right edge stands that
/// close to its rightmost: two numbers in `0..=1`.
///
/// Which side a page of running text is flush on does not change when the page is turned —
/// the turned copy is flush on the other side — so the ratio of the two shares says whether
/// the page is the right way up, without recognising it at all. `None` when the page has too
/// few lines for a share to mean anything.
///
/// The measure is the ink's, not a reading's: Tesseract trims a line's box to the glyphs it
/// is sure of, which is why C109 measured this on the pixels.
#[cfg(feature = "tesseract")]
fn aligned_edges(sample: &image::GrayImage) -> Option<(f64, f64)> {
    let lines = ink_lines(sample);
    if lines.len() < DETECT_EDGE_LINES {
        return None;
    }
    let tolerance = (f64::from(sample.width()) * DETECT_EDGE_TOLERANCE).max(DETECT_EDGE_FLOOR_PX);
    let leftmost = lines.iter().map(|(left, _)| *left).min()? as f64;
    let rightmost = lines.iter().map(|(_, right)| *right).max()? as f64;
    let total = lines.len() as f64;
    let left = lines
        .iter()
        .filter(|(left, _)| (f64::from(*left) - leftmost).abs() <= tolerance)
        .count() as f64
        / total;
    let right = lines
        .iter()
        .filter(|(_, right)| (rightmost - f64::from(*right)).abs() <= tolerance)
        .count() as f64
        / total;
    Some((left, right))
}

/// Whether the page's own edges are decisive enough to believe it without reading the half
/// turn: at least half its lines flush on the left, and `DETECT_EDGE_MARGIN` times as many
/// there as on the right.
#[cfg(feature = "tesseract")]
fn edges_clear(left: f64, right: f64) -> bool {
    left >= DETECT_EDGE_MIN_SHARE && left >= DETECT_EDGE_MARGIN * right
}

/// How much this reading looks like a page: the characters of each confident
/// word, weighted by that word's confidence. A sideways page read as stored
/// yields few words, or short ones, or words the engine is unsure of — all of
/// which score far below the same page read the right way up.
#[cfg(feature = "tesseract")]
fn reading_score(reading: &OcrResult) -> f64 {
    reading
        .words
        .iter()
        .map(|word| {
            let letters = word.text.chars().filter(|c| c.is_alphanumeric()).count();
            if letters < 2 || word.confidence < DETECT_WORD_CONFIDENCE {
                return 0.0;
            }
            word.confidence as f64 * letters as f64
        })
        .sum()
}

/// Pick the turn a page is read best in — or the stored one, unless the gain
/// is large enough to be the page's orientation rather than noise.
#[cfg(feature = "tesseract")]
fn choose_upright(readings: &[(QuarterTurn, f64)]) -> QuarterTurn {
    let stored = readings
        .iter()
        .find(|(turn, _)| *turn == QuarterTurn::AsStored)
        .map(|(_, score)| *score)
        .unwrap_or(0.0);
    // `>` keeps the earlier turn on a tie, so the stored page wins a draw.
    let (best, score) =
        readings
            .iter()
            .copied()
            .fold((QuarterTurn::AsStored, stored), |best, next| {
                if next.1 > best.1 {
                    next
                } else {
                    best
                }
            });
    if best == QuarterTurn::AsStored || score < DETECT_MIN_SCORE || score < stored * DETECT_MARGIN {
        QuarterTurn::AsStored
    } else {
        best
    }
}

/// Parse Tesseract's TSV into words grouped into lines.
#[cfg(feature = "tesseract")]
fn parse_tsv(tsv: &str) -> OcrResult {
    let mut words: Vec<OcrWord> = Vec::new();
    let mut lines: Vec<OcrLine> = Vec::new();
    // (block, paragraph, line) identifying the current line.
    let mut current_key: Option<(i32, i32, i32)> = None;

    for row in tsv.lines().skip(1) {
        // The text column may itself contain tabs, so keep the tail intact.
        let cols: Vec<&str> = row.splitn(12, '\t').collect();
        if cols.len() < 12 {
            continue;
        }
        // Only word-level rows carry the geometry we want.
        if cols[0].trim() != "5" {
            continue;
        }
        let text = cols[11].trim();
        if text.is_empty() {
            continue;
        }

        let key = (
            cols[2].parse().unwrap_or(0),
            cols[3].parse().unwrap_or(0),
            cols[4].parse().unwrap_or(0),
        );
        let left: i32 = cols[6].parse().unwrap_or(0);
        let top: i32 = cols[7].parse().unwrap_or(0);
        let width: i32 = cols[8].parse().unwrap_or(0);
        let height: i32 = cols[9].parse().unwrap_or(0);
        let confidence: f32 = cols[10].parse().unwrap_or(-1.0);
        let bbox = [left, top, left + width, top + height];

        words.push(OcrWord {
            text: text.to_string(),
            bbox,
            confidence,
        });

        match current_key {
            Some(k) if k == key => {
                if let Some(line) = lines.last_mut() {
                    line.text.push(' ');
                    line.text.push_str(text);
                    line.bbox = union(line.bbox, bbox);
                    line.confidence = line.confidence.min(confidence);
                }
            }
            _ => {
                lines.push(OcrLine {
                    text: text.to_string(),
                    bbox,
                    confidence,
                });
                current_key = Some(key);
            }
        }
    }

    OcrResult {
        text: String::new(),
        lines,
        words,
    }
}

#[cfg(feature = "tesseract")]
fn union(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

#[cfg(all(test, feature = "tesseract"))]
mod tests {
    /// The band fires on the two pages that are set in two columns, and on no
    /// other drawn page of the corpus.
    ///
    /// The cut is what keeps a left column's line and the right column's line
    /// beside it apart; a band found on a single-column page would cut a line of
    /// it in two, and a band missed on `10_columns` reads two lines as one item
    /// (C290). The reading tests cannot see this: a cut that fires where it
    /// should not still leaves the words, and one that does not fire still reads
    /// them, in the wrong items.
    #[test]
    fn the_column_band_fires_on_the_two_column_pages_only() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let folder = root.join("test-data/photos");
        let mut names: Vec<String> = std::fs::read_dir(&folder)
            .unwrap_or_else(|err| panic!("{}: {err}", folder.display()))
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .filter(|name| name.ends_with(".png") || name.ends_with(".jpg"))
            .collect();
        names.sort();
        assert!(
            names.len() >= 15,
            "the corpus is the point: {} page(s) in {}",
            names.len(),
            folder.display()
        );
        for name in &names {
            let bytes = std::fs::read(folder.join(name)).unwrap();
            let image = pdfextractor_image_parser::decode_checked(
                &bytes,
                &pdfextractor_limits::Limits::default(),
            )
            .unwrap()
            .to_luma8();
            let band = column_band(&image);
            if matches!(name.as_str(), "09_prose.png" | "10_columns.png") {
                let cut = band.unwrap_or_else(|| {
                    panic!("{name}: the two-column page found no band, so its lines are spliced")
                });
                let share = cut as f64 / image.width() as f64;
                assert!(
                    (0.3..=0.7).contains(&share),
                    "{name}: the band sits at {:.2} of the page's width, not between the columns",
                    share
                );
            } else {
                assert!(
                    band.is_none(),
                    "{name}: a single-column page found a band at {band:?}, so the cut would fire on it"
                );
            }
        }
    }

    use super::*;

    const TSV: &str = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
1\t1\t0\t0\t0\t0\t0\t0\t600\t200\t-1\t\n\
5\t1\t1\t1\t1\t1\t10\t10\t40\t12\t96.5\tHello\n\
5\t1\t1\t1\t1\t2\t55\t10\t45\t12\t95.0\tWorld\n\
5\t1\t1\t1\t2\t1\t10\t40\t30\t12\t90.0\tAgain\n";

    #[test]
    fn parses_words_and_groups_lines() {
        let r = parse_tsv(TSV);
        assert_eq!(r.words.len(), 3);
        assert_eq!(r.words[0].text, "Hello");
        assert_eq!(r.words[0].bbox, [10, 10, 50, 22]);
        assert_eq!(r.lines.len(), 2, "two visual lines");
        assert_eq!(r.lines[0].text, "Hello World");
        // The union box spans both words on line one.
        assert_eq!(r.lines[0].bbox, [10, 10, 100, 22]);
        assert_eq!(r.lines[1].text, "Again");
    }

    #[test]
    fn ignores_non_word_rows_and_blanks() {
        let r = parse_tsv(TSV);
        assert!(r.words.iter().all(|w| !w.text.trim().is_empty()));
    }

    /// The detector decodes the page to reduce it; that decode is the run's,
    /// so a ceiling that refuses the page refuses the detection too.
    #[cfg(feature = "tesseract")]
    #[test]
    fn a_one_pixel_ceiling_refuses_the_orientation_decode() {
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 0, 255]))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .expect("encode the test picture");

        let limits = pdfextractor_limits::Limits {
            max_image_pixels: 1,
            ..pdfextractor_limits::Limits::default()
        };
        let refused = detection_sample(&png, &limits)
            .expect_err("a one-pixel ceiling decoded a 2x2 page to find its orientation");
        assert!(
            refused.chain().any(|cause| cause
                .downcast_ref::<pdfextractor_limits::LimitError>()
                .is_some()),
            "the refusal is not the budget's: {refused:#}"
        );

        assert!(
            detection_sample(&png, &pdfextractor_limits::Limits::default()).is_ok(),
            "the defaults decode a 2x2 page"
        );
    }

    /// A reading with just these words, at these confidences.
    fn reading(words: &[(&str, f32)]) -> OcrResult {
        OcrResult {
            text: String::new(),
            lines: Vec::new(),
            words: words
                .iter()
                .map(|(text, confidence)| OcrWord {
                    text: text.to_string(),
                    bbox: [0, 0, 1, 1],
                    confidence: *confidence,
                })
                .collect(),
        }
    }

    /// The scores of the same page read in all four turns, upright and
    /// `(turn, words)`.
    fn turns(
        upright: &[(&str, f32)],
        others: &[(QuarterTurn, &[(&str, f32)])],
    ) -> Vec<(QuarterTurn, f64)> {
        let mut scores = vec![(QuarterTurn::AsStored, reading_score(&reading(upright)))];
        for (turn, words) in others {
            scores.push((*turn, reading_score(&reading(words))));
        }
        scores
    }

    #[test]
    fn a_page_is_read_best_in_its_upright_turn() {
        let sideways = reading(&[("|", 91.0), ("I", 88.0), ("-", 95.0)]);
        assert_eq!(
            reading_score(&sideways),
            0.0,
            "a turn that finds no words is no reason to turn the page"
        );

        let scores = turns(
            &[("ACME", 90.0), ("Invoice", 85.0)],
            &[
                (QuarterTurn::Clockwise90, &[("|", 91.0)]),
                (QuarterTurn::Clockwise180, &[("3W3", 70.0)]),
                (QuarterTurn::Clockwise270, &[]),
            ],
        );
        assert_eq!(choose_upright(&scores), QuarterTurn::AsStored);

        // The same page, read better by the quarter turn: the page is sideways.
        let scores = turns(
            &[("|", 80.0)],
            &[
                (
                    QuarterTurn::Clockwise90,
                    &[("ACME", 92.0), ("Invoice", 88.0)],
                ),
                (QuarterTurn::Clockwise180, &[]),
                (QuarterTurn::Clockwise270, &[]),
            ],
        );
        assert_eq!(choose_upright(&scores), QuarterTurn::Clockwise90);
    }

    /// A page this wide with one ink run per line, at these `(left, right)` columns.
    fn page(width: u32, edges: &[(u32, u32)]) -> image::GrayImage {
        let mut img =
            image::GrayImage::from_pixel(width, 4 + edges.len() as u32 * 6, image::Luma([255]));
        for (line, (left, right)) in edges.iter().enumerate() {
            let y = 2 + line as u32 * 6;
            for x in *left..*right {
                img.put_pixel(x, y, image::Luma([0]));
            }
        }
        img
    }

    #[test]
    fn a_page_flush_on_the_left_is_believed_without_the_half_turn() {
        // C109's measurement on the corpus's scans: a page of running text stands flush on the
        // left 1.00 of the time and on the right 0.20-0.33, and its flipped copy is the mirror
        // of that. The ratio is what says which way up the page is, and which side the lines
        // share is what the ratio reads.
        let running = page(
            1000,
            &[
                (20, 700),
                (20, 780),
                (20, 760),
                (20, 650),
                (20, 820),
                (20, 700),
            ],
        );
        let (left, right) = aligned_edges(&running).expect("six lines are a page");
        assert!(left >= 0.99, "every line starts at one column: {left}");
        assert!(right < 0.3, "the right edge is ragged: {right}");
        assert!(edges_clear(left, right));

        // The same text stored upside down: the lines share their *right* edge instead.
        let flipped = page(
            1000,
            &[
                (180, 980),
                (100, 980),
                (120, 980),
                (250, 980),
                (60, 980),
                (100, 980),
            ],
        );
        let (left, right) = aligned_edges(&flipped).expect("six lines are a page");
        assert!(right >= 0.99 && left < 0.3, "left {left}, right {right}");
        assert!(
            !edges_clear(left, right),
            "an upside-down page keeps the half turn"
        );

        // Centred text is flush on neither side, so the half turn is still read.
        let centred = page(
            1000,
            &[
                (300, 700),
                (320, 680),
                (280, 720),
                (300, 700),
                (310, 690),
                (290, 710),
            ],
        );
        let (left, right) = aligned_edges(&centred).expect("six lines are a page");
        assert!(!edges_clear(left, right), "left {left}, right {right}");

        // Too few lines to have an edge, and a blank page, say nothing at all.
        assert_eq!(
            aligned_edges(&page(1000, &[(20, 700), (20, 780), (20, 760)])),
            None
        );
        assert_eq!(aligned_edges(&page(1000, &[])), None);
    }

    #[test]
    fn an_upside_down_page_is_turned_round() {
        let scores = turns(
            &[("ıuǝɹɐdS", 52.0)],
            &[
                (QuarterTurn::Clockwise90, &[]),
                (
                    QuarterTurn::Clockwise180,
                    &[("ACME", 91.0), ("Supplies", 89.0)],
                ),
                (QuarterTurn::Clockwise270, &[]),
            ],
        );
        assert_eq!(choose_upright(&scores), QuarterTurn::Clockwise180);
    }

    #[test]
    fn a_close_reading_is_not_a_reason_to_turn_a_page() {
        // Sideways reads a little better by accident; the margin says that is
        // not the page's orientation.
        let scores = turns(
            &[("invoice", 80.0), ("total", 78.0)],
            &[
                (
                    QuarterTurn::Clockwise90,
                    &[("invoice", 84.0), ("total", 80.0)],
                ),
                (QuarterTurn::Clockwise180, &[]),
                (QuarterTurn::Clockwise270, &[]),
            ],
        );
        assert_eq!(choose_upright(&scores), QuarterTurn::AsStored);
    }

    #[test]
    fn a_settled_upright_reading_needs_no_other_turn() {
        // The detector stops after the stored turn when it is already strong;
        // what it is left holding is still the stored page.
        let scores = vec![(
            QuarterTurn::AsStored,
            DETECT_SETTLED_SCORE.max(DETECT_MIN_SCORE) + 1.0,
        )];
        assert_eq!(choose_upright(&scores), QuarterTurn::AsStored);
    }

    #[test]
    fn a_page_with_almost_no_text_is_left_as_stored() {
        // A one-word page reads better turned, but not enough to be evidence:
        // four turns of a nearly empty page must not rotate a document.
        let scores = turns(
            &[("42", 90.0)],
            &[
                (QuarterTurn::Clockwise90, &[("42", 95.0)]),
                (QuarterTurn::Clockwise180, &[]),
                (QuarterTurn::Clockwise270, &[]),
            ],
        );
        assert_eq!(choose_upright(&scores), QuarterTurn::AsStored);
    }

    /// A unique scratch directory under the system temp.
    fn scratch(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "pdfextractor-ocr-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// English data from the machine running the test, when it has any.
    fn system_eng() -> Option<PathBuf> {
        let mut candidates = Vec::new();
        if let Ok(prefix) = std::env::var("TESSDATA_PREFIX") {
            let prefix = PathBuf::from(prefix);
            candidates.push(prefix.join("tessdata").join("eng.traineddata"));
            candidates.push(prefix.join("eng.traineddata"));
        }
        candidates.extend([
            PathBuf::from("/usr/share/tesseract-ocr/5/tessdata/eng.traineddata"),
            PathBuf::from("/usr/share/tesseract-ocr/4.00/tessdata/eng.traineddata"),
            PathBuf::from("/opt/homebrew/share/tessdata/eng.traineddata"),
            PathBuf::from("/usr/local/share/tessdata/eng.traineddata"),
        ]);
        candidates.into_iter().find(|p| p.is_file())
    }

    #[test]
    fn a_tessdata_dir_beside_the_binary_is_recognised() {
        let dir = scratch("layout");
        // Nothing beside the binary, nothing to point Tesseract at: the system
        // default stays in force, exactly as before this existed.
        assert_eq!(tessdata_beside(&dir, "eng"), None);

        std::fs::create_dir_all(dir.join("tessdata")).unwrap();
        std::fs::write(dir.join("tessdata").join("eng.traineddata"), b"").unwrap();
        assert_eq!(
            tessdata_beside(&dir, "eng"),
            Some(dir.join("tessdata")),
            "a package's own tessdata directory is recognised"
        );
        // A combined language list needs every file: the package is
        // Tesseract's whole world once pointed at, so one language is not
        // enough to claim two.
        assert_eq!(tessdata_beside(&dir, "eng+deu"), None);
        std::fs::write(dir.join("tessdata").join("deu.traineddata"), b"").unwrap();
        assert_eq!(tessdata_beside(&dir, "eng+deu"), Some(dir.join("tessdata")));
        // The language must match: other languages are not ours to provide.
        assert_eq!(tessdata_beside(&dir, "fra"), None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_package_laid_out_this_way_can_start_ocr() {
        let Some(eng) = system_eng() else {
            eprintln!("no eng.traineddata on this machine; layout test only");
            return;
        };
        let dir = scratch("shipped");
        std::fs::create_dir_all(dir.join("tessdata")).unwrap();
        std::fs::copy(&eng, dir.join("tessdata").join("eng.traineddata")).unwrap();

        let datapath = tessdata_beside(&dir, "eng").expect("the layout is recognised");
        leptess::LepTess::new(Some(datapath.to_str().unwrap()), "eng")
            .expect("Tesseract starts on the package's own tessdata alone");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_datapath_does_not_silently_read_the_system_copy() {
        // The test above proves nothing if Tesseract falls back to its
        // compiled-in data directory whenever the given one comes up empty;
        // on a machine that has system data, this is what rules that out.
        let dir = scratch("empty");
        let started = leptess::LepTess::new(Some(dir.to_str().unwrap()), "eng");
        assert!(
            started.is_err(),
            "an empty datapath started anyway, so Tesseract consulted data outside it"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
