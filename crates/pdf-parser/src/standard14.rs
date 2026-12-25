//! The standard 14's advance widths (PDF 1.7, annex D).
//!
//! A font that declares no `/Widths` is read against an average glyph width,
//! so a span's box ends after a guess instead of at its glyphs. The fourteen
//! faces the reader is required to supply do not need that guess: their
//! metrics are fixed by the spec, and every PDF producer that names one of
//! them sets it at those widths.
//!
//! The tables here are the URW base-35 clones (`NimbusRoman`, `NimbusSans`) —
//! metric-compatible with Adobe's Times and Helvetica, to the unit — plus
//! Courier, which is 600 for every glyph. Only the printable ASCII range is
//! tabulated: a code outside it says the text is not what the standard 14
//! describe, and `line_width` returns `None` rather than mix a measured width
//! with an average.
//!
//! A face is found from `/BaseFont`, with the subset prefix dropped and the
//! style read off the name (`NimbusRomNo9L-Medi` is bold, `Arial-BoldItalicMT`
//! is both): the resource name (`/F1`) says nothing about the face, and the
//! descriptor's flags are missing in most documents that need this.

/// Advances for one face, for the codes 32..=126, in 1/1000 em.
type Face = [u16; 95];

/// Times Roman.
const TIMES_ROMAN: Face = [
    250, 333, 408, 500, 500, 833, 778, 333, 333, 333, 500, 564, 250, 333, 250, 278, 500, 500, 500,
    500, 500, 500, 500, 500, 500, 500, 278, 278, 564, 564, 564, 444, 921, 722, 667, 667, 722, 611,
    556, 722, 722, 333, 389, 722, 611, 889, 722, 722, 556, 722, 667, 556, 611, 722, 722, 944, 722,
    722, 611, 333, 278, 333, 469, 500, 333, 444, 500, 444, 500, 444, 333, 500, 500, 278, 278, 500,
    278, 778, 500, 500, 500, 500, 333, 389, 278, 500, 500, 722, 500, 500, 444, 480, 200, 480, 541,
];

/// Times Bold.
const TIMES_BOLD: Face = [
    250, 333, 555, 500, 500, 1000, 833, 333, 333, 333, 500, 570, 250, 333, 250, 278, 500, 500, 500,
    500, 500, 500, 500, 500, 500, 500, 333, 333, 570, 570, 570, 500, 930, 722, 667, 722, 722, 667,
    611, 778, 778, 389, 500, 778, 667, 944, 722, 778, 611, 778, 722, 556, 667, 722, 722, 1000, 722,
    722, 667, 333, 278, 333, 581, 500, 333, 500, 556, 444, 556, 444, 333, 500, 556, 278, 333, 556,
    278, 833, 556, 500, 556, 556, 444, 389, 333, 556, 500, 722, 500, 500, 444, 394, 220, 394, 520,
];

/// Times Italic.
const TIMES_ITALIC: Face = [
    250, 333, 420, 500, 500, 833, 778, 333, 333, 333, 500, 675, 250, 333, 250, 278, 500, 500, 500,
    500, 500, 500, 500, 500, 500, 500, 333, 333, 675, 675, 675, 500, 920, 611, 611, 667, 722, 611,
    611, 722, 722, 333, 444, 667, 556, 833, 667, 722, 611, 722, 611, 500, 556, 722, 611, 833, 611,
    556, 556, 389, 278, 389, 422, 500, 333, 500, 500, 444, 500, 444, 278, 500, 500, 278, 278, 444,
    278, 722, 500, 500, 500, 500, 389, 389, 278, 500, 444, 667, 444, 444, 389, 400, 275, 400, 541,
];

/// Times Bold Italic.
const TIMES_BOLD_ITALIC: Face = [
    250, 389, 555, 500, 500, 833, 778, 333, 333, 333, 500, 570, 250, 333, 250, 278, 500, 500, 500,
    500, 500, 500, 500, 500, 500, 500, 333, 333, 570, 570, 570, 500, 832, 667, 667, 667, 722, 667,
    667, 722, 778, 389, 500, 667, 611, 889, 722, 722, 611, 722, 667, 556, 611, 722, 667, 889, 667,
    611, 611, 333, 278, 333, 570, 500, 333, 500, 500, 444, 500, 444, 333, 500, 556, 278, 278, 500,
    278, 778, 556, 500, 500, 500, 389, 389, 278, 556, 444, 667, 500, 444, 389, 348, 220, 348, 570,
];

/// Helvetica.
const HELVETICA: Face = [
    278, 278, 355, 556, 556, 889, 667, 222, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 222, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

/// Helvetica Bold.
const HELVETICA_BOLD: Face = [
    278, 333, 474, 556, 556, 889, 722, 278, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 278, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556,
    278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

/// Helvetica Italic.
const HELVETICA_ITALIC: Face = [
    278, 278, 355, 556, 556, 889, 667, 222, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 222, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

/// Helvetica Bold Italic.
const HELVETICA_BOLD_ITALIC: Face = [
    278, 333, 474, 556, 556, 889, 722, 278, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 278, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556,
    278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

/// Courier.
const COURIER: Face = [
    600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600,
    600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600,
    600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600,
    600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600,
    600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600, 600,
];
/// The advances a `/BaseFont` name denotes, if the face is one of the standard
/// 14.
///
/// The name may carry a subset prefix (`ABCDEF+Times-Roman`), so only the part
/// after the `+` is read. A face outside the fourteen — and a narrow or
/// slab variant, whose advances differ — returns `None`.
fn face(base_font: &str) -> Option<&'static Face> {
    let name = base_font
        .rsplit('+')
        .next()
        .unwrap_or(base_font)
        .to_ascii_lowercase();
    // A condensed or extended cut of Helvetica has its own advances.
    if name.contains("narrow") || name.contains("condensed") {
        return None;
    }
    let bold = name.contains("bold")
        || name.contains("medi")
        || name.contains("-bd")
        || name.contains(",bd");
    let italic = name.contains("italic") || name.contains("oblique") || name.contains("ital");
    if name.contains("courier") || name.contains("mono") || name.contains("cousine") {
        return Some(&COURIER);
    }
    if name.contains("times")
        || name.contains("nimbusrom")
        || name.contains("tinos")
        || name.contains("serif")
    {
        return Some(match (bold, italic) {
            (false, false) => &TIMES_ROMAN,
            (true, false) => &TIMES_BOLD,
            (false, true) => &TIMES_ITALIC,
            (true, true) => &TIMES_BOLD_ITALIC,
        });
    }
    if name.contains("helvetica")
        || name.contains("arial")
        || name.contains("nimbussans")
        || name.contains("arimo")
        || name.contains("sans")
    {
        return Some(match (bold, italic) {
            (false, false) => &HELVETICA,
            (true, false) => &HELVETICA_BOLD,
            (false, true) => &HELVETICA_ITALIC,
            (true, true) => &HELVETICA_BOLD_ITALIC,
        });
    }
    None
}

/// The width of `text` set in `base_font` at `size`, in points.
///
/// `None` when the face is not one of the standard 14 or the text holds a
/// character outside printable ASCII: the caller then stays with its own
/// guess, and the box is honest about being one.
pub fn line_width(base_font: &str, text: &str, size: f64) -> Option<f64> {
    let advances = face(base_font)?;
    let mut em = 0.0;
    for ch in text.chars() {
        let code = ch as u32;
        if !(32..=126).contains(&code) {
            return None;
        }
        em += f64::from(advances[(code - 32) as usize]) / 1000.0;
    }
    Some(em * size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standard_14_advances_are_their_own() {
        // Adobe's table: Times-Roman's A is 722, Helvetica's 667, and every
        // Courier glyph 600.
        assert_eq!(line_width("Times-Roman", "A", 1000.0), Some(722.0));
        assert_eq!(line_width("Helvetica", "A", 1000.0), Some(667.0));
        assert_eq!(line_width("Courier", "MMMM", 1000.0), Some(2400.0));
        assert_eq!(line_width("Helvetica", " ", 1000.0), Some(278.0));
    }

    #[test]
    fn the_face_is_read_off_the_base_font_name() {
        // A subset prefix is not part of the name, and the style is in it.
        assert_eq!(line_width("ABCDEF+Times-Roman", "A", 1000.0), Some(722.0));
        assert_eq!(
            line_width("NimbusRomNo9L-Medi", "A", 1000.0),
            line_width("Times-Bold", "A", 1000.0)
        );
        assert_eq!(
            line_width("Arial-BoldItalicMT", "A", 1000.0),
            line_width("Helvetica-BoldOblique", "A", 1000.0)
        );
        // Faces that are not one of the fourteen, and cuts with their own metrics.
        assert_eq!(line_width("CMR10", "A", 1000.0), None);
        assert_eq!(line_width("Symbol", "A", 1000.0), None);
        assert_eq!(line_width("Helvetica-Narrow", "A", 1000.0), None);
        // Outside printable ASCII the table has nothing to say.
        assert_eq!(line_width("Times-Roman", "\u{03B1}", 1000.0), None);
    }
}
