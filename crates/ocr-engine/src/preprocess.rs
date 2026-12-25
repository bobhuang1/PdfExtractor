//! Despeckle: the defect a faxed page has that a born-digital page does not.
//!
//! A fax line that drops paints isolated black pixels on white paper, or white
//! ones inside ink. Tesseract copes with a little noise, but it costs: a speck
//! between two letters joins them into a word that is not there, and a speck
//! inside a glyph splits it. Replacing the pixels no neighbour agrees with,
//! before recognition, is cheaper than asking the recogniser to be tolerant.
//!
//! **What this is not.** It does not threshold, binarise, denoise a photograph
//! or remove a background. Those change the pixels Tesseract reads, and its own
//! binning is better than a naive threshold. This pass only replaces a pixel
//! that is isolated from every neighbour, so a page without the defect comes
//! through it unchanged.
//!
//! **Deskew.** [`prepare_page`] reads the page's tilt from the sharpness of its
//! row projection: for each candidate angle the ink is binned into rows along
//! that direction, and the angle whose rows separate the text lines most is
//! the page's. The first attempt at this measured the *vertical* projection —
//! it binned ink along `x - t*y`, which straightens upright strokes rather than
//! text lines — and so peaked at zero on a page turned four degrees. Measuring
//! the direction the text actually runs fixed it: on a real scan turned by
//! 2, 4 and 6 degrees and back, the estimator returned exactly those angles,
//! and zero on the upright page. The turn is about the page's centre and keeps
//! its grid, so the caller maps boxes back through the same turn.
//!
//! **The ink budget.** A large page is scored from every n-th *ink* pixel, not
//! from every n-th pixel of the grid. A regular step across a 200 dpi fax page
//! lands on ink every ninth pixel of each row, and that period beat against the
//! shear: the page turned 1 degree scored highest at 8.75, where the sampling
//! pattern lined its ink up again, so `--ocr-deskew` turned it past flat and the
//! lines merged (C245). Stepping through the ink list has no such period and
//! reads the turn; `fax_200dpi_g3_skewed.pdf` pins the reading at 1.0 degree.
//!
//! **Budgets.** The decode is held to the run's image limits like every other
//! decode, and the pass works on a grey copy of the page, so it costs one byte
//! per pixel beyond the decoded image itself.

use anyhow::{Context, Result};
use image::{GrayImage, Luma};
use pdfextractor_limits::Limits;

/// A dark speck: darker than this, and every neighbour lighter than
/// [`SPECK_LIGHT`]. Values come from a fax's two-tone output, which leaves
/// pixels far from the paper and far from the ink, never in between.
const SPECK_DARK: u8 = 55;
/// A light speck: lighter than this, with every neighbour darker than
/// [`SPECK_DARK`].
const SPECK_LIGHT: u8 = 200;

/// A page decoded once and prepared for recognition.
///
/// The despeckle pass, the skew estimate and the column cut each used to decode
/// the page for themselves: three decodes of the same pixels. This holds the one
/// decode and the grey page it gives, so the cut reads the pixels that are
/// already there (C302).
pub struct Prepared {
    /// The page to recognise: the caller's own bytes when neither pass changed
    /// the page, so a page nobody touched reads exactly as it did.
    pub png: Vec<u8>,
    /// The same page as grey pixels, after both passes.
    pub gray: GrayImage,
    /// The tilt the estimator read, in degrees. Zero when the page was not
    /// measured, or was measured and left as it is.
    pub skew: f64,
    /// Whether the page was turned flat.
    pub turned: bool,
}

/// Decode a page once and run the passes the run asks for.
///
/// The order is despeckle, then the turn: the estimator reads the page the
/// recogniser will see. The result is the same pixels as decoding for each pass
/// in turn, and one decode instead of two.
pub fn prepare_page(
    image_bytes: &[u8],
    limits: &Limits,
    despeckle_page: bool,
    min_degrees: Option<f64>,
) -> Result<Prepared> {
    let bitmap = pdfextractor_image_parser::decode_checked(image_bytes, limits)
        .context("failed to decode a page for preprocessing")?;
    let mut gray = bitmap.to_luma8();
    let mut changed = false;
    if despeckle_page {
        despeckle(&mut gray);
        changed = true;
    }
    let mut skew = 0.0;
    let mut turned = false;
    if let Some(min) = min_degrees {
        let measured = estimate_skew(&gray);
        if measured.abs() >= min {
            gray = rotate_about_centre(&gray, measured);
            skew = measured;
            turned = true;
            changed = true;
        }
    }
    let png = if changed {
        let mut out = Vec::new();
        image::DynamicImage::ImageLuma8(gray.clone())
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .context("failed to encode a prepared page")?;
        out
    } else {
        image_bytes.to_vec()
    };
    Ok(Prepared {
        png,
        gray,
        skew,
        turned,
    })
}

/// The largest tilt this pass measures, in degrees.
///
/// A page turned further is not searched: the sweep at 13, 14 and 15 degrees
/// found some lines still reading as stored, so that band is not confidently
/// sideways either, and the quarter-turn reading is what decides a page
/// actually stored on its side. Widening this range without a measurement of
/// that band would only let the noise guess pass for a reading.
const SKEW_RANGE: f64 = 12.0;
/// The candidate step: a quarter of a degree.
const SKEW_STEP: f64 = 0.25;
/// Ink, for the skew estimate. The pages this runs on are text on paper; a dark
/// photograph has no line structure to sharpen, so its estimate is noise. The
/// caller's half-degree threshold only keeps a straight page from being
/// resampled; it cannot tell a photograph from a page, so a picture handed in
/// with deskew on can be turned by a few degrees it did not have.
const INK: u8 = 128;
/// The most ink points one estimate scores. A larger page keeps its ink and
/// drops every n-th point: see [`estimate_skew`]. The sweep scores every point
/// at each of the 97 candidate directions, so this number is most of the
/// estimate's cost; 40,000 points still leave a page's rows well sampled and
/// read every drawn angle exactly (C296).
const MAX_POINTS: usize = 40_000;

/// The page's skew in degrees: positive when its lines descend to the right.
///
/// The estimator bins the ink into rows along each candidate direction and
/// keeps the direction whose rows separate the text lines most sharply, so it
/// reads the direction the text runs rather than the direction the page's
/// frame is drawn in. The sweep is a quarter of a degree at a time over
/// ±[`SKEW_RANGE`] degrees.
///
/// A page with too little ink to measure — a blank page — comes back as zero
/// rather than a guess; a photograph has ink but no line structure, so its
/// reading is noise and the caller has no way to tell.
fn estimate_skew(image: &GrayImage) -> f64 {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return 0.0;
    }
    // The ink is collected once: every candidate bins the same pixels, only
    // the row each one falls in changes.
    let width_usize = width as usize;
    let ink = image.pixels().filter(|pixel| pixel[0] < INK).count();
    if ink < 16 {
        return 0.0;
    }
    // The budget drops ink, not grid positions: a regular step across a 200 dpi
    // fax page lands on ink every ninth pixel of each row, and that period beats
    // against the shear (see the module note). The ink is counted first and only
    // the kept points stored: a dark photograph is ink all over, and holding all
    // of it would cost sixteen bytes a pixel.
    let points: Vec<(f64, f64)> = image
        .pixels()
        .enumerate()
        .filter(|(_, pixel)| pixel[0] < INK)
        .step_by(ink.div_ceil(MAX_POINTS))
        .map(|(index, _)| ((index % width_usize) as f64, (index / width_usize) as f64))
        .collect();

    // One bin per row. Ink sheared outside the page is skipped rather than
    // wrapped into row zero.
    let mut rows = vec![0u32; height as usize];
    let mut best = (0.0f64, f64::MIN);
    let mut candidate = -SKEW_RANGE;
    while candidate <= SKEW_RANGE + 1e-9 {
        rows.iter_mut().for_each(|count| *count = 0);
        let tangent = candidate.to_radians().tan();
        for &(x, y) in &points {
            let row = (y - tangent * x).round();
            if row < 0.0 || row >= height as f64 {
                continue;
            }
            rows[row as usize] += 1;
        }
        // Sharp rows: a line of text occupies few rows, so its edges are steep.
        let mut score = 0.0f64;
        let mut previous = rows[0] as f64;
        for &count in &rows[1..] {
            let difference = count as f64 - previous;
            score += difference * difference;
            previous = count as f64;
        }
        if score > best.1 {
            best = (candidate, score);
        }
        candidate += SKEW_STEP;
    }
    best.0
}

/// Rotate `image` by `degrees` about its centre, sampling bilinearly.
///
/// The sampling matrix is the one the caller must invert to map a box back: an
/// output row corresponds to the input line of slope `tan(degrees)`, which is
/// what makes [`estimate_skew`]'s reading the argument to pass here. The grid
/// does not change: the page keeps its width and height and the corners the
/// turn uncovers are paper, so the caller's boxes still fit.
fn rotate_about_centre(image: &GrayImage, degrees: f64) -> GrayImage {
    let (width, height) = image.dimensions();
    let (cx, cy) = (width as f64 / 2.0, height as f64 / 2.0);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let mut out = GrayImage::from_pixel(width, height, Luma([255]));
    for y in 0..height {
        for x in 0..width {
            let dx = x as f64 + 0.5 - cx;
            let dy = y as f64 + 0.5 - cy;
            let sx = cx + dx * cos - dy * sin - 0.5;
            let sy = cy + dx * sin + dy * cos - 0.5;
            out.put_pixel(x, y, Luma([sample(image, sx, sy)]));
        }
    }
    out
}

/// The bilinear value at a fractional position, paper outside the page.
///
/// The turn is the pass's cost, so the page's own pixels take the short route:
/// four reads from the raw buffer and no bounds test per neighbour. Only the
/// edge — a pixel whose 2 x 2 cell leaves the page — falls back to the slow
/// path, and that is paper. The arithmetic is the loop's, term for term, so the
/// turned page is the same bytes.
fn sample(image: &GrayImage, x: f64, y: f64) -> u8 {
    let (width, height) = image.dimensions();
    if x < -1.0 || y < -1.0 || x > width as f64 || y > height as f64 {
        return 255;
    }
    let (x0, y0) = (x.floor() as i64, y.floor() as i64);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let (w00, w10) = ((1.0 - fx) * (1.0 - fy), fx * (1.0 - fy));
    let (w01, w11) = ((1.0 - fx) * fy, fx * fy);
    if x0 >= 0 && y0 >= 0 && x0 + 1 < width as i64 && y0 + 1 < height as i64 {
        let raw = image.as_raw();
        let stride = width as usize;
        let start = y0 as usize * stride + x0 as usize;
        let value = raw[start] as f64 * w00
            + raw[start + 1] as f64 * w10
            + raw[start + stride] as f64 * w01
            + raw[start + stride + 1] as f64 * w11;
        return value.round().clamp(0.0, 255.0) as u8;
    }
    let mut value = 0.0;
    for (dx, dy, weight) in [(0, 0, w00), (1, 0, w10), (0, 1, w01), (1, 1, w11)] {
        let px = x0 + dx;
        let py = y0 + dy;
        let pixel = if px < 0 || py < 0 || px >= width as i64 || py >= height as i64 {
            255
        } else {
            image.get_pixel(px as u32, py as u32)[0]
        };
        value += pixel as f64 * weight;
    }
    value.round().clamp(0.0, 255.0) as u8
}

/// Replace every pixel its neighbours unanimously disagree with.
///
/// This is the fax defect exactly: a dropped line paints one pixel black on
/// white paper, or one white on black ink. Text strokes are several pixels
/// wide, so a pixel inside a stroke always has a neighbour as dark as itself,
/// and the pass cannot thin a glyph. A photograph's grain fails the same test —
/// its neighbours vary — so this leaves it alone rather than smoothing it.
fn despeckle(image: &mut GrayImage) {
    remove_isolated(image);
    remove_small_ink(image, SMALL_INK);
}

/// The largest ink blob a fax line's drop leaves behind, in pixels.
///
/// A drop is one or two pixels. A full stop at the fixtures' sizes is five to
/// six, and the dot on an `i` is a dozen, so this cannot eat a glyph.
const SMALL_INK: usize = 2;

/// Paint every ink component this small white.
///
/// The fax defect is often one pixel of ink a pixel or two away from a glyph,
/// where Tesseract reads it as punctuation (`;`, `:`). The neighbour rule in
/// [`remove_isolated`] keeps it, because one of its neighbours is the glyph.
/// This pass takes the component instead: a blob of one or two dark pixels that
/// is 4-connected to nothing larger is a drop, not a mark. A diagonal stroke is
/// four-connected at the sizes a 200 dpi page draws text, so a real stroke is
/// not a component of this size.
fn remove_small_ink(image: &mut GrayImage, largest: usize) {
    let (width, height) = image.dimensions();
    let source = image.clone();
    // Each dark pixel is grown only until its component is known to be too
    // large, so a page that is ink all over costs a few reads a pixel and no
    // memory; a small component is painted once per pixel of it, the same way.
    let mut blob: Vec<(u32, u32)> = Vec::with_capacity(largest + 4);
    for y in 0..height {
        for x in 0..width {
            if source.get_pixel(x, y)[0] >= SPECK_DARK {
                continue;
            }
            blob.clear();
            blob.push((x, y));
            let mut next = 0;
            while next < blob.len() && blob.len() <= largest {
                let (px, py) = blob[next];
                next += 1;
                for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                    let nx = px as i64 + dx;
                    let ny = py as i64 + dy;
                    if nx < 0 || ny < 0 || nx >= width as i64 || ny >= height as i64 {
                        continue;
                    }
                    let neighbour = (nx as u32, ny as u32);
                    if source.get_pixel(neighbour.0, neighbour.1)[0] < SPECK_DARK
                        && !blob.contains(&neighbour)
                    {
                        blob.push(neighbour);
                    }
                }
            }
            if blob.len() > largest {
                continue;
            }
            // Only where the page is two-tone around the blob: a fax writes 0
            // and 255, a photograph's grain sits in between, and this pass is
            // not a smoother. A grey neighbour keeps the blob.
            let two_tone = blob.iter().all(|(px, py)| {
                (-1i64..=1).all(|dy| {
                    (-1i64..=1).all(|dx| {
                        let nx = *px as i64 + dx;
                        let ny = *py as i64 + dy;
                        if nx < 0 || ny < 0 || nx >= width as i64 || ny >= height as i64 {
                            return true;
                        }
                        let value = source.get_pixel(nx as u32, ny as u32)[0];
                        !(SPECK_DARK..=SPECK_LIGHT).contains(&value)
                    })
                })
            });
            if !two_tone {
                continue;
            }
            for (px, py) in &blob {
                image.put_pixel(*px, *py, Luma([255]));
            }
        }
    }
}

/// Replace every pixel its neighbours unanimously disagree with.
fn remove_isolated(image: &mut GrayImage) {
    let (width, height) = image.dimensions();
    let source = image.clone();
    for y in 0..height {
        for x in 0..width {
            let value = source.get_pixel(x, y)[0];
            let dark_speck = value < SPECK_DARK;
            let light_speck = value > SPECK_LIGHT;
            if !dark_speck && !light_speck {
                continue;
            }

            let mut neighbours = 0u32;
            let mut sum = 0u32;
            let mut all_light = true;
            let mut all_dark = true;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i64 + dx;
                    let ny = y as i64 + dy;
                    if nx < 0 || ny < 0 || nx >= width as i64 || ny >= height as i64 {
                        continue;
                    }
                    let neighbour = source.get_pixel(nx as u32, ny as u32)[0];
                    neighbours += 1;
                    sum += neighbour as u32;
                    all_light &= neighbour > SPECK_LIGHT;
                    all_dark &= neighbour < SPECK_DARK;
                }
            }
            if neighbours == 0 {
                continue;
            }
            // A dark speck on paper, or a light one inside ink: either way the
            // neighbours agree, and their value replaces it.
            if (dark_speck && all_light) || (light_speck && all_dark) {
                image.put_pixel(x, y, Luma([(sum / neighbours) as u8]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(image: &GrayImage) -> Vec<u8> {
        let mut png = Vec::new();
        image::DynamicImage::ImageLuma8(image.clone())
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .expect("encode a fixture");
        png
    }

    fn decode(png: &[u8]) -> GrayImage {
        image::load_from_memory(png).expect("decoded").to_luma8()
    }

    /// Bars whose lines descend by `slope` degrees: text, without a font.
    fn bars(slope: f64) -> GrayImage {
        let mut image = GrayImage::from_pixel(240, 160, Luma([255]));
        let tangent = slope.to_radians().tan();
        for row in 0..4 {
            let base = 24.0 + row as f64 * 30.0;
            for x in 20..220u32 {
                let y = base + tangent * (x as f64 - 120.0);
                for dy in -1i64..=1 {
                    let py = y.round() as i64 + dy;
                    if (0..160).contains(&py) {
                        image.put_pixel(x, py as u32, Luma([0]));
                    }
                }
            }
        }
        image
    }

    /// The reading is the direction the lines run, not the page's frame: a
    /// page turned either way reads back its own sign, and an upright one
    /// reads zero. The first version binned *vertical* strokes and answered
    /// zero to all of these.
    #[test]
    fn the_estimator_reads_the_direction_the_lines_run() {
        for slope in [0.0, 2.0, -4.0, 6.0, 10.0] {
            let measured = estimate_skew(&bars(slope));
            assert!(
                (measured - slope).abs() <= 0.5,
                "a {slope} degree page read as {measured}"
            );
        }
    }

    /// One decode measures and turns: a page over the threshold comes back flat
    /// on its own grid, and one under it comes back as the bytes it was.
    #[test]
    fn one_decode_measures_and_turns() {
        let turned = prepare_page(&encode(&bars(6.0)), &Limits::default(), false, Some(0.5))
            .expect("the passes");
        assert!(
            (turned.skew - 6.0).abs() <= 0.5,
            "read {} degrees instead of 6",
            turned.skew
        );
        assert!(turned.turned, "a 6 degree page was left as stored");
        let straightened = decode(&turned.png);
        assert_eq!(
            (straightened.width(), straightened.height()),
            (240, 160),
            "the grid changed, so the caller's boxes no longer fit"
        );
        let measured = estimate_skew(&straightened);
        assert!(
            measured.abs() <= 0.5,
            "the returned page is {measured} degrees off flat"
        );

        let bytes = encode(&bars(0.0));
        let straight =
            prepare_page(&bytes, &Limits::default(), false, Some(0.5)).expect("the passes");
        assert!(
            straight.skew.abs() < 0.5,
            "a straight page read {}",
            straight.skew
        );
        assert!(!straight.turned, "a straight page was turned");
        assert_eq!(straight.png, bytes, "a straight page was resampled");

        // A page turned under the caller's threshold is left as it is: the
        // threshold keeps a photograph from being resampled for a reading that
        // is noise, and a page left as it is reads exactly as it did.
        let bytes = encode(&bars(4.0));
        let near = prepare_page(&bytes, &Limits::default(), false, Some(5.0)).expect("the passes");
        assert!(!near.turned, "a page under the threshold was turned");
        assert_eq!(near.png, bytes, "a page under the threshold was resampled");
    }

    /// The 200 dpi fax page turned 1.0 degree, as the fixture's own bilevel
    /// pixels: the C245 defect (8.75 degrees for a 1.0 degree turn) without
    /// Tesseract, the CLI or a PDF. This is the guard the OCR floor cannot be:
    /// it runs in a build with no recogniser, and it names the estimator.
    ///
    /// The page is 1654 x 2339, nearly ten times [`MAX_POINTS`]: that size is
    /// what made a grid step drop pixels and read 8.75 degrees, so a smaller
    /// fixture would still read a wrong angle but would not guard the budget.
    #[test]
    fn a_bilevel_fax_turned_one_degree_is_read_as_one() {
        let png = include_bytes!("../../../test-data/fax_200dpi_g3_skewed.png");
        let prepared = prepare_page(png, &Limits::default(), false, Some(0.5)).expect("the passes");
        assert!(
            (prepared.skew - 1.0).abs() <= 0.5,
            "the 1.0 degree page read as {:.2} degrees",
            prepared.skew
        );
    }

    /// What the pass costs on that page, stage by stage, for the record. Run it
    /// with `cargo test -p pdfextractor-ocr-engine --release --lib -- --ignored
    /// --nocapture`; it is ignored so the gate does not carry a timing. Nine runs,
    /// median: the decode alone, the estimate, the turn, the PNG encode, and the
    /// whole pass a caller with `--ocr-deskew` pays. The turn is timed apart from
    /// the encode because they are the only two stages after the estimate, and the
    /// pass's shape cannot say which one to make cheaper.
    #[test]
    #[ignore = "measures the pass's cost; run with --release --ignored"]
    fn the_estimator_costs_what_it_costs_on_a_fax_page() {
        let png = include_bytes!("../../../test-data/fax_200dpi_g3_skewed.png");
        let limits = Limits::default();
        let mut stage = [[0u128; 9]; 5];
        let mut measured = 0.0;
        for run in &mut stage {
            let started = std::time::Instant::now();
            let bitmap = pdfextractor_image_parser::decode_checked(png, &limits).expect("decode");
            run[0] = started.elapsed().as_micros();
            let gray = bitmap.to_luma8();
            let started = std::time::Instant::now();
            measured = estimate_skew(&gray);
            run[1] = started.elapsed().as_micros();
            let started = std::time::Instant::now();
            let turned = rotate_about_centre(&gray, measured);
            run[2] = started.elapsed().as_micros();
            let started = std::time::Instant::now();
            let mut out = Vec::new();
            image::DynamicImage::ImageLuma8(turned)
                .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
                .expect("encode");
            run[3] = started.elapsed().as_micros();
            let started = std::time::Instant::now();
            let prepared = prepare_page(png, &limits, false, Some(0.5)).expect("the whole pass");
            run[4] = started.elapsed().as_micros();
            assert!(prepared.turned && prepared.skew.abs() > 0.5);
        }
        println!("1654 x 2339 fax page, {measured:.2} degrees, nine runs (median):");
        for (name, index) in [
            ("decode", 0),
            ("estimate", 1),
            ("turn", 2),
            ("encode", 3),
            ("whole pass", 4),
        ] {
            let mut times: Vec<u128> = stage.iter().map(|run| run[index]).collect();
            times.sort_unstable();
            println!("  {name:<11} {:>7.1} ms", times[4] as f64 / 1000.0);
        }
    }

    #[test]
    fn a_blank_page_measures_zero() {
        let blank = GrayImage::from_pixel(100, 100, Luma([255]));
        assert_eq!(estimate_skew(&blank), 0.0, "a blank page guessed a skew");
    }

    #[test]
    fn a_speck_is_removed_and_a_stroke_is_kept() {
        let mut image = GrayImage::from_pixel(40, 40, Luma([255]));
        for x in 5..35 {
            image.put_pixel(x, 20, Luma([0]));
        }
        image.put_pixel(2, 2, Luma([0]));
        image.put_pixel(37, 7, Luma([0]));

        despeckle(&mut image);

        assert_eq!(image.get_pixel(2, 2)[0], 255, "an isolated pixel survived");
        assert_eq!(
            image.get_pixel(37, 7)[0],
            255,
            "a second isolated pixel survived"
        );
        assert_eq!(
            image.get_pixel(20, 20)[0],
            0,
            "the stroke was thinned: a bar is not a speck"
        );
    }

    #[test]
    fn a_light_speck_inside_ink_is_removed() {
        let mut image = GrayImage::from_pixel(40, 40, Luma([0]));
        image.put_pixel(20, 20, Luma([255]));

        despeckle(&mut image);

        assert_eq!(
            image.get_pixel(20, 20)[0],
            0,
            "a white pixel inside black ink survived"
        );
    }

    /// A drop one pixel away from a glyph keeps a dark neighbour, so the
    /// neighbour rule leaves it; the small-ink pass takes it, because the page
    /// around it is two-tone.
    #[test]
    fn a_small_speck_touching_a_glyph_is_removed() {
        let mut image = GrayImage::from_pixel(40, 40, Luma([255]));
        for y in 14..16 {
            for x in 4..20 {
                image.put_pixel(x, y, Luma([0]));
            }
        }
        // One pixel, touching the bar's end diagonally: the drop Tesseract read
        // as a `;` beside the word.
        image.put_pixel(20, 13, Luma([0]));

        despeckle(&mut image);

        assert_eq!(image.get_pixel(20, 13)[0], 255, "the speck survived");
        assert_eq!(image.get_pixel(4, 14)[0], 0, "the bar lost a pixel");
    }

    /// The pass by its definition: label every four-connected ink component, and
    /// paint the small two-tone ones white.
    fn small_ink_by_components(image: &GrayImage, largest: usize) -> GrayImage {
        let (width, height) = image.dimensions();
        let dark = |x: i64, y: i64| {
            x >= 0
                && y >= 0
                && x < width as i64
                && y < height as i64
                && image.get_pixel(x as u32, y as u32)[0] < SPECK_DARK
        };
        let mut out = image.clone();
        let mut seen = std::collections::HashSet::new();
        for y in 0..height as i64 {
            for x in 0..width as i64 {
                if !dark(x, y) || !seen.insert((x, y)) {
                    continue;
                }
                let mut component = vec![(x, y)];
                let mut at = 0;
                while at < component.len() {
                    let (px, py) = component[at];
                    at += 1;
                    for next in [(px - 1, py), (px + 1, py), (px, py - 1), (px, py + 1)] {
                        if dark(next.0, next.1) && seen.insert(next) {
                            component.push(next);
                        }
                    }
                }
                let two_tone = component.iter().all(|&(px, py)| {
                    (-1..=1).all(|dy| {
                        (-1..=1).all(|dx| {
                            let (nx, ny) = (px + dx, py + dy);
                            nx < 0
                                || ny < 0
                                || nx >= width as i64
                                || ny >= height as i64
                                || !(SPECK_DARK..=SPECK_LIGHT)
                                    .contains(&image.get_pixel(nx as u32, ny as u32)[0])
                        })
                    })
                });
                if component.len() <= largest && two_tone {
                    for (px, py) in component {
                        out.put_pixel(px as u32, py as u32, Luma([255]));
                    }
                }
            }
        }
        out
    }

    /// The pass grows a component only until it is known to be too large; what it
    /// paints must be what labelling every component whole would paint.
    #[test]
    fn small_ink_is_what_whole_components_would_give() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        for density in [5u64, 20, 45, 80] {
            let mut image = GrayImage::from_fn(97, 61, |_, _| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                Luma([match state % 100 {
                    n if n < density => 0,
                    99 => 128,
                    _ => 255,
                }])
            });
            let expected = small_ink_by_components(&image, SMALL_INK);
            remove_small_ink(&mut image, SMALL_INK);
            assert_eq!(image, expected, "density {density}");
        }
    }

    /// A full stop is a blob too, and it stays: removing it would change the
    /// words the page says.
    #[test]
    fn a_period_sized_blob_survives() {
        let mut image = GrayImage::from_pixel(40, 40, Luma([255]));
        for y in 20..25 {
            for x in 20..25 {
                image.put_pixel(x, y, Luma([0]));
            }
        }
        let before = image.clone();

        despeckle(&mut image);

        assert_eq!(image, before, "a full stop was read as a speck");
    }

    #[test]
    fn a_grainy_photograph_is_left_alone() {
        // Grain is not a speck: neighbours disagree with each other, so no
        // pixel meets the test and the photograph is not smoothed.
        let mut image = GrayImage::from_pixel(12, 12, Luma([128]));
        for (x, y) in [(3u32, 3u32), (5, 8), (9, 2)] {
            image.put_pixel(x, y, Luma([0]));
            image.put_pixel(x + 1, y, Luma([200]));
        }
        let before = image.clone();

        despeckle(&mut image);

        assert_eq!(image, before, "a grainy patch was altered");
    }

    #[test]
    fn the_page_keeps_its_grid_and_loses_its_specks() {
        let mut image = GrayImage::from_pixel(120, 90, Luma([255]));
        for x in 10..110 {
            image.put_pixel(x, 40, Luma([0]));
        }
        let dark = [(5u32, 5u32), (60, 80), (115, 12)];
        for (x, y) in dark {
            image.put_pixel(x, y, Luma([0]));
        }

        let prepared = prepare_page(&encode(&image), &Limits::default(), true, None)
            .expect("the despeckle pass");
        let decoded = decode(&prepared.png);

        assert_eq!(
            (decoded.width(), decoded.height()),
            (120, 90),
            "the grid changed, so the caller's boxes no longer fit"
        );
        for (x, y) in dark {
            assert_eq!(
                decoded.get_pixel(x, y)[0],
                255,
                "the speck at ({x}, {y}) survived the page pass"
            );
        }
        assert_eq!(decoded.get_pixel(60, 40)[0], 0, "the stroke was lost");
    }
}
