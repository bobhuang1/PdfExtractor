//! Putting a right-to-left line back into reading order.
//!
//! A producer sets a right-to-left line as *visual* runs: the glyphs are drawn in
//! the order they are seen, from the line's left edge, so the last word arrives
//! first and each word's letters arrive back to front. What Docling and every
//! downstream writer expects is **logical** order — the order the text is read
//! and typed in, which is what a Unicode string is defined to hold. This module
//! is the reversal, and the reason it is not `chars().rev()` is threefold:
//!
//! * **Glyph clusters.** One glyph can map to more than one character: the
//!   Arabic lam-alef ligature is a single glyph whose `/ToUnicode` entry is
//!   `لا`. Reversing the characters of a line would swap the two, which is a
//!   different word; a cluster is therefore never split. The caller hands over
//!   one string per glyph ([`GlyphRun::clusters`]).
//! * **Combining marks.** A vowel sign such as the Arabic damma is its own glyph
//!   drawn over its base, so a reversal on its own would leave it in front of
//!   the letter it belongs to. A mark is folded into the glyph it follows in the
//!   visual order before the reversal, which then carries the pair as one unit
//!   and leaves the mark after its letter.
//! * **Latin and digit runs.** `PDF` and `2026` inside a right-to-left line are
//!   drawn left to right, so the reversal of the whole line would read `FDP` and
//!   `6202`. Every run of strong left-to-right characters is reversed back after
//!   the line reversal. A space separates two such runs rather than joining
//!   them, because in this paragraph a space takes the paragraph's direction —
//!   which is also what keeps `New York` (`kroY weN` as drawn) whole.
//!
//! Runs are placed by the x of their first glyph, not by the order the stream
//! drew them: a producer may draw a line's punctuation after the words it
//! belongs to, and only the position says where it was meant to sit.
//!
//! This is the single-paragraph case of the Unicode Bidirectional Algorithm
//! (UAX #9) for a line whose paragraph direction is right-to-left: no explicit
//! embeddings, no runs whose direction comes from a rule beyond their own
//! characters, and no line that mixes the two directions evenly. A line whose
//! right-to-left letters do not outnumber its left-to-right ones is left exactly
//! as it was drawn ([`right_to_left`]), because reversing it would rearrange
//! text that was already in reading order.

use std::cmp::Ordering;

/// One drawn run of a line: the device x of its first glyph and its glyph
/// clusters, one string per glyph.
#[derive(Debug, Clone, PartialEq)]
pub struct GlyphRun {
    pub x: f64,
    pub clusters: Vec<String>,
}

impl GlyphRun {
    pub fn new(x: f64, clusters: Vec<String>) -> Self {
        Self { x, clusters }
    }
}

/// Whether `text` reads right to left: at least one strong right-to-left letter,
/// and more of them than strong left-to-right ones.
///
/// A line that only cites a right-to-left word — a Latin sentence naming a
/// Hebrew title, say — is already in reading order as it is drawn, and reversing
/// it would scramble it. Requiring the direction to dominate is what keeps this
/// change to the lines it is for.
pub fn right_to_left(text: &str) -> bool {
    let mut right = 0usize;
    let mut left = 0usize;
    for c in text.chars() {
        match class_of_char(c) {
            Dir::Right => right += 1,
            Dir::Left if c.is_alphabetic() => left += 1,
            _ => {}
        }
    }
    right > 0 && right > left
}

/// The text of `runs` in reading order.
///
/// The runs must read right to left ([`right_to_left`]); nothing here checks it
/// again, because the caller has the drawn line in hand.
pub fn read_order(runs: &[GlyphRun]) -> String {
    // Place the runs where they are seen rather than in stream order.
    let mut ordered: Vec<&GlyphRun> = runs.iter().collect();
    ordered.sort_by(|one, other| one.x.partial_cmp(&other.x).unwrap_or(Ordering::Equal));

    // One unit per glyph, with a combining mark folded into the glyph it follows.
    let mut clusters: Vec<String> = Vec::new();
    for run in ordered {
        for cluster in &run.clusters {
            if cluster.is_empty() {
                continue;
            }
            if starts_with_mark(cluster) && !clusters.is_empty() {
                if let Some(last) = clusters.last_mut() {
                    last.push_str(cluster);
                }
                continue;
            }
            clusters.push(cluster.clone());
        }
    }
    if clusters.is_empty() {
        return String::new();
    }

    // The line is drawn from its right edge, so its units come back to front.
    clusters.reverse();

    // ...which turned every Latin and digit run around; each goes back.
    let directions = resolve(&clusters);
    let mut i = 0usize;
    while i < directions.len() {
        if directions[i] != Dir::Left {
            i += 1;
            continue;
        }
        let start = i;
        while i < directions.len() && directions[i] == Dir::Left {
            i += 1;
        }
        clusters[start..i].reverse();
    }

    collapse(&clusters.concat())
}

/// Collapse whitespace to single spaces and drop the ends.
///
/// A right-to-left line is drawn run by run, and a producer that moves the pen
/// between runs leaves the width of the move behind: two spaces, or the wide gap
/// a `Td` jump earned. Reading order has one space between words, so the joined
/// line is normalised here rather than in the middle of the reversal.
fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() {
            space = !out.is_empty();
        } else {
            if space {
                out.push(' ');
                space = false;
            }
            out.push(c);
        }
    }
    out
}

/// The direction a cluster takes when it is not a space or the line's end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    Left,
    Right,
    Neutral,
}

/// Give every neutral cluster the direction UAX #9's rule N1 gives it: between
/// two left-to-right clusters it takes left-to-right, otherwise the paragraph's
/// own — right to left, in this module. Whitespace always takes the paragraph's
/// direction, so a space neither joins two Latin runs into one nor moves inside
/// a run when it is reversed.
fn resolve(clusters: &[String]) -> Vec<Dir> {
    let mut directions: Vec<Dir> = clusters.iter().map(|c| class_of(c)).collect();
    // The next cluster with a direction of its own, from the line's end: a long
    // run of punctuation would otherwise look past itself once per character.
    let mut after = vec![Dir::Neutral; directions.len()];
    let mut next = Dir::Neutral;
    for i in (0..directions.len()).rev() {
        after[i] = next;
        if directions[i] != Dir::Neutral {
            next = directions[i];
        }
    }
    for i in 0..directions.len() {
        if directions[i] != Dir::Neutral {
            continue;
        }
        // Everything before `i` has been given its direction already.
        let joined = i > 0 && directions[i - 1] == Dir::Left && after[i] == Dir::Left;
        directions[i] = if joined && !clusters[i].chars().all(char::is_whitespace) {
            Dir::Left
        } else {
            Dir::Right
        };
    }
    directions
}

/// The direction of a cluster, from its first character that has one.
fn class_of(cluster: &str) -> Dir {
    cluster
        .chars()
        .map(class_of_char)
        .find(|d| *d != Dir::Neutral)
        .unwrap_or(Dir::Neutral)
}

fn class_of_char(c: char) -> Dir {
    // Digits first: the Arabic-Indic ones live in the Arabic block but are
    // written left to right, exactly as the European ones are.
    if c.is_numeric() {
        return Dir::Left;
    }
    if is_strong_rtl(c) {
        return Dir::Right;
    }
    if c.is_alphanumeric() {
        return Dir::Left;
    }
    Dir::Neutral
}

/// A letter or mark of a script written right to left.
fn is_strong_rtl(c: char) -> bool {
    matches!(
        c as u32,
        0x0590..=0x05FF      // Hebrew
            | 0x0600..=0x06FF // Arabic
            | 0x0700..=0x074F // Syriac
            | 0x0750..=0x077F // Arabic Supplement
            | 0x0780..=0x07BF // Thaana
            | 0x07C0..=0x07FF // NKo
            | 0x0800..=0x083F // Samaritan
            | 0x0840..=0x085F // Mandaic
            | 0x0860..=0x08FF // Syriac Supplement, Arabic Extended-A
            | 0xFB1D..=0xFB4F // Hebrew presentation forms
            | 0xFB50..=0xFDFF // Arabic presentation forms A
            | 0xFE70..=0xFEFF // Arabic presentation forms B
            | 0x10800..=0x10FFF // Phoenician, Kharoshthi, Avestan, ...
            | 0x1E800..=0x1EFFF // Mende Kikakui, Adlam, ...
    )
}

/// Whether the cluster begins with a combining mark: a vowel sign, a pointing,
/// a vowel of the Hebrew text. These are drawn over their base letter and are
/// not clusters of their own.
fn starts_with_mark(cluster: &str) -> bool {
    match cluster.chars().next() {
        Some(c) => matches!(
            c as u32,
            0x0300..=0x036F      // Combining Diacritical Marks
                | 0x0483..=0x0489 // Cyrillic marks
                | 0x0591..=0x05BD // Hebrew points
                | 0x05BF
                | 0x05C1..=0x05C2
                | 0x05C4..=0x05C5
                | 0x05C7
                | 0x0610..=0x061A // Arabic marks
                | 0x064B..=0x065F
                | 0x0670
                | 0x06D6..=0x06DC
                | 0x06DF..=0x06E4
                | 0x06E7..=0x06E8
                | 0x06EA..=0x06ED
                | 0x0711           // Syriac
                | 0x0730..=0x074A
                | 0x07A6..=0x07B0 // Thaana
                | 0x0816..=0x0819 // Samaritan
                | 0x081B..=0x0823
                | 0x0825..=0x0827
                | 0x0829..=0x082D
                | 0x0859..=0x085B // Mandaic
                | 0x08D3..=0x08E1 // Arabic Extended-A
                | 0x08E3..=0x0903
                | 0x20D0..=0x20F0 // Combining marks for symbols
                | 0xFE00..=0xFE0F // Variation selectors
                | 0xFE20..=0xFE2F // Combining half marks
        ),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(x: f64, text: &str) -> GlyphRun {
        GlyphRun::new(x, text.chars().map(|c| c.to_string()).collect())
    }

    fn only(text: &str) -> String {
        read_order(&[run(0.0, text)])
    }

    /// A long run of punctuation is resolved in one pass over the line.
    #[test]
    fn a_long_neutral_run_costs_one_pass() {
        let mut clusters = vec!["\u{05D0}".to_string()];
        clusters.extend(std::iter::repeat_n(")".to_string(), 300_000));
        clusters.push("\u{05D1}".to_string());
        let started = std::time::Instant::now();
        let read = read_order(&[GlyphRun::new(0.0, clusters)]);
        assert_eq!(read.chars().count(), 300_002);
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
    }

    #[test]
    fn a_hebrew_heading_comes_back_in_reading_order() {
        // The heading as LibreOffice draws it, right edge first.
        assert_eq!(only("טסקט ץוליח תקידב"), "בדיקת חילוץ טקסט");
    }

    #[test]
    fn an_arabic_heading_comes_back_in_reading_order() {
        assert_eq!(only("صنلا جارختسا رابتخا"), "اختبار استخراج النص");
    }

    #[test]
    fn a_latin_acronym_and_a_number_read_forwards() {
        // The Arabic fixture's first paragraph as its runs sit on the page: the
        // period, `PDF`, then the words back to front, then `2026` and `أرقام`.
        assert_eq!(only(".PDF راصتخاو 2026 ماقرأ"), "أرقام 2026 واختصار PDF.");
    }

    #[test]
    fn two_latin_words_each_read_forwards() {
        // In a right-to-left paragraph `New York` is seen as `York New`; each
        // word is drawn forwards, and the reversal turns the pair around.
        assert_eq!(only("York New"), "New York");
    }

    #[test]
    fn a_lam_alef_glyph_is_one_unit_and_stays_whole() {
        // `سلام`: the ligature is a single glyph whose text is `لا`. Reversing
        // its characters would read `ملاس`.
        let line = GlyphRun::new(0.0, vec!["م".into(), "لا".into(), "س".into()]);
        assert_eq!(read_order(&[line]), "سلام");
    }

    #[test]
    fn a_combining_mark_stays_with_the_letter_it_follows() {
        // `تُكتب` drawn as `بتكتُ`: the damma is its own glyph, drawn last.
        assert_eq!(only("بتكتُ"), "تُكتب");
    }

    #[test]
    fn a_punctuation_run_drawn_late_lands_where_its_position_says() {
        // The period is drawn after the word it ends but sits at its left edge.
        let runs = [run(100.0, "טסקט"), run(0.0, ".")];
        assert_eq!(read_order(&runs), "טקסט.");
    }

    #[test]
    fn spaces_collapse_to_one() {
        assert_eq!(only("טסקט   ץוליח\t תקידב"), "בדיקת חילוץ טקסט");
    }

    #[test]
    fn a_line_that_only_cites_a_right_to_left_word_is_left_alone() {
        assert!(!right_to_left("the Hebrew word שלום in a sentence"));
        assert!(right_to_left("שלום עולם"));
        assert!(!right_to_left("2026 PDF"));
    }
}
