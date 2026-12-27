//! The words in a legacy document's shapes and text boxes.
//!
//! They are a subdocument of their own in the character stream, a story for each box,
//! and `PlcftxbxTxt` says where each story starts and which shape shows it. A story is
//! the document's text, reported where its shape is anchored, and is painted in the
//! shape as well: it is written as the `w:txbxContent` the VML renderer reads.

use std::collections::HashMap;
use std::fmt::Write;

use crate::office_art::escape;
use crate::word::{
    le16, le32, CharacterFacts, ChpxRun, DocItem, PapxRun, StyleFacts, CELL_MARK, FIELD_BEGIN,
    FIELD_END, FIELD_SEPARATOR, FILLER, LINE_BREAK, PARAGRAPH, TAB,
};

/// Most characters of a story that are painted.
const MAX_PAINTED: usize = 20_000;

/// A box's words: as blocks of the document, and as the markup they are painted from.
#[derive(Debug, Clone, Default)]
pub(crate) struct TextBox {
    pub(crate) items: Vec<DocItem>,
    pub(crate) markup: String,
}

/// Where each story is in the text boxes' subdocument, and the shape it belongs to.
///
/// `PlcftxbxTxt` holds one more position than it has 22-byte `FTXBXS` records, and
/// the last record is a dummy that ends the last story.
pub(crate) fn stories(plc: &[u8], length: u32) -> Vec<(u32, std::ops::Range<usize>)> {
    let count = plc.len().saturating_sub(4) / 26;
    let mut found = Vec::new();
    let mut end_of_last = 0u32;
    for index in 0..count {
        let record = (count + 1) * 4 + index * 22;
        let (Some(start), Some(end), Some(shape)) = (
            le32(plc, index * 4),
            le32(plc, index * 4 + 4),
            le32(plc, record + 14),
        ) else {
            break;
        };
        // Stories stand one after another, so no character is read twice.
        if start < end_of_last || end <= start || end > length {
            continue;
        }
        end_of_last = end;
        // `fReusable`: a box that was deleted.
        if le16(plc, record + 8) != Some(0) || shape == 0 {
            continue;
        }
        found.push((shape, start as usize..end as usize));
    }
    found
}

/// The names in the font table (`SttbfFfn`), by the number a run gives.
pub(crate) fn fonts(table: &[u8]) -> Vec<String> {
    let count = usize::from(le16(table, 0).unwrap_or(0));
    let mut names = Vec::new();
    let mut at = 4;
    for _ in 0..count {
        let Some(&length) = table.get(at) else {
            break;
        };
        let entry = table
            .get(at + 1..at + 1 + usize::from(length))
            .unwrap_or_default();
        let units = entry.get(39..).unwrap_or_default().as_chunks::<2>().0;
        let name = units.iter().map(|pair| u16::from_le_bytes(*pair));
        let name: Vec<u16> = name.take_while(|unit| *unit != 0).collect();
        names.push(String::from_utf16_lossy(&name));
        at += 1 + usize::from(length);
    }
    names
}

/// What a story is painted with.
pub(crate) struct Look<'a> {
    pub(crate) papx: &'a [PapxRun],
    pub(crate) chpx: &'a [ChpxRun],
    pub(crate) styles: &'a [StyleFacts],
    pub(crate) fonts: &'a [String],
}

/// A story as the `w:txbxContent` that paints it. `facts` and `characters` are the
/// paragraph and character run each of its characters is in.
pub(crate) fn markup(chars: &[char], facts: &[u32], characters: &[u32], look: &Look) -> String {
    let mut out = String::from("<w:txbxContent>");
    let chars = &chars[..chars.len().min(MAX_PAINTED)];
    let mut start = 0;
    for (index, c) in chars.iter().enumerate() {
        let ends = matches!(*c, PARAGRAPH | CELL_MARK);
        if !ends && index + 1 < chars.len() {
            continue;
        }
        // The story's own last mark is a paragraph with nothing in it.
        if ends && start == index && index + 1 == chars.len() && index > 0 {
            break;
        }
        let run = facts.get(index).copied().unwrap_or(u32::MAX);
        let own = look.papx.get(run as usize).map(|run| run.facts);
        let own = own.unwrap_or_default();
        let style = look.styles.get(usize::from(own.istd));
        let set = style.map(|style| style.paragraph).unwrap_or_default();
        let align = match own.align.or(set.align) {
            Some(1) => "center",
            Some(2) => "right",
            _ => "left",
        };
        let before = own.before.or(set.before).unwrap_or(0);
        let after = own.after.or(set.after).unwrap_or(0);
        let line = own.line.or(set.line).unwrap_or(240);
        let _ = write!(
            out,
            "<w:p><w:pPr><w:jc w:val=\"{align}\"/><w:spacing w:before=\"{before}\" \
             w:after=\"{after}\" w:line=\"{line}\"/></w:pPr>"
        );
        let from = style.map(|style| style.character).unwrap_or_default();
        let words = start..if ends { index } else { index + 1 };
        write_runs(
            &chars[words.clone()],
            characters,
            words.start,
            from,
            look,
            &mut out,
        );
        out.push_str("</w:p>");
        start = index + 1;
    }
    out.push_str("</w:txbxContent>");
    out
}

fn write_runs(
    chars: &[char],
    characters: &[u32],
    first: usize,
    style: CharacterFacts,
    look: &Look,
    out: &mut String,
) {
    // Whether each open field is still at its instruction, which is not shown.
    let mut fields: Vec<bool> = Vec::new();
    let mut open: Option<u32> = None;
    let mut words = String::new();
    let mut close = |run: Option<u32>, words: &mut String| {
        if words.is_empty() {
            return;
        }
        let own = run.and_then(|run| look.chpx.get(run as usize));
        let own = own.map(|run| run.facts).unwrap_or_default();
        out.push_str("<w:r><w:rPr>");
        let font = own
            .font
            .or(style.font)
            .and_then(|font| look.fonts.get(usize::from(font)));
        if let Some(font) = font {
            let _ = write!(out, "<w:rFonts w:ascii=\"{}\"/>", escape(font));
        }
        if shown(own.bold_state, style.bold_state) {
            out.push_str("<w:b/>");
        }
        if shown(own.italic_state, style.italic_state) {
            out.push_str("<w:i/>");
        }
        if let Some([r, g, b]) = own.color.or(style.color) {
            let _ = write!(out, "<w:color w:val=\"{r:02x}{g:02x}{b:02x}\"/>");
        }
        if let Some(size) = own.size.or(style.size) {
            let _ = write!(out, "<w:sz w:val=\"{}\"/>", size * 2.0);
        }
        out.push_str("</w:rPr>");
        for (index, line) in words.split(LINE_BREAK).enumerate() {
            if index > 0 {
                out.push_str("<w:br/>");
            }
            let _ = write!(out, "<w:t>{}</w:t>", escape(line));
        }
        out.push_str("</w:r>");
        words.clear();
    };
    for (index, &c) in chars.iter().enumerate() {
        match c {
            FIELD_BEGIN => fields.push(true),
            FIELD_SEPARATOR => {
                if let Some(instruction) = fields.last_mut() {
                    *instruction = false;
                }
            }
            FIELD_END => {
                fields.pop();
            }
            _ if fields.contains(&true) || c == FILLER => {}
            _ => {
                let run = characters.get(first + index).copied();
                if run != open {
                    close(open, &mut words);
                    open = run;
                }
                match c {
                    TAB => words.push_str("    "),
                    LINE_BREAK => words.push(c),
                    '\u{001E}' => words.push('\u{2011}'),
                    c if c < ' ' => {}
                    c => words.push(c),
                }
            }
        }
    }
    close(open, &mut words);
}

/// Whether a run is bold or italic, from what it and its style say.
fn shown(own: Option<u8>, style: Option<u8>) -> bool {
    let style = style == Some(1);
    match own {
        Some(0) => false,
        Some(1) => true,
        Some(0x81) => !style,
        _ => style,
    }
}

/// The stories of a document, by the shape that shows each.
pub(crate) type TextBoxes = HashMap<u32, TextBox>;

#[cfg(test)]
mod tests {
    use super::*;

    fn plc(positions: &[u32], shapes: &[(u16, u32)]) -> Vec<u8> {
        let mut out: Vec<u8> = positions.iter().flat_map(|cp| cp.to_le_bytes()).collect();
        for (reusable, shape) in shapes {
            let mut record = [0u8; 22];
            record[8..10].copy_from_slice(&reusable.to_le_bytes());
            record[14..18].copy_from_slice(&shape.to_le_bytes());
            out.extend(record);
        }
        out
    }

    #[test]
    fn a_story_belongs_to_its_shape() {
        let table = plc(&[0, 5, 9, 12], &[(0, 1_025), (1, 1_026), (0, 0)]);
        assert_eq!(stories(&table, 12), [(1_025, 0..5)]);
        // A position past the subdocument, or before the last story's end, is false.
        let table = plc(&[0, 9, 4, 40], &[(0, 7), (0, 8), (0, 9)]);
        assert_eq!(stories(&table, 12), [(7, 0..9)]);
        assert!(stories(&[1, 2, 3], 12).is_empty());
    }

    #[test]
    fn a_font_is_known_by_its_number() {
        let mut table = vec![2, 0, 0, 0];
        for name in ["Arial", "Georgia"] {
            let mut entry = vec![0u8; 39];
            entry.extend(name.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
            table.push(entry.len() as u8);
            table.extend(entry);
        }
        assert_eq!(fonts(&table), ["Arial", "Georgia"]);
        assert_eq!(
            fonts(&table[..60]).len(),
            2,
            "a cut table still counts right"
        );
        assert!(fonts(&[]).is_empty());
    }

    #[test]
    fn a_run_can_reverse_its_style() {
        let on = Some(1);
        assert!(shown(Some(0x81), None) && !shown(Some(0x81), on));
        assert!(shown(Some(0x80), on) && shown(None, on));
        assert!(!shown(Some(0), on) && !shown(None, None));
    }

    #[test]
    fn a_story_is_written_as_word_writes_one() {
        let chars: Vec<char> = "a<b\r\u{13}PAGE\u{14}7\u{15}\u{b}x\r\r".chars().collect();
        let look = Look {
            papx: &[],
            chpx: &[],
            styles: &[],
            fonts: &[],
        };
        let markup = markup(&chars, &[], &[], &look);
        assert_eq!(markup.matches("<w:p>").count(), 2, "{markup}");
        assert!(markup.contains("<w:t>a&lt;b</w:t>"), "{markup}");
        assert!(
            markup.contains("<w:t>7</w:t><w:br/><w:t>x</w:t>"),
            "{markup}"
        );
        assert!(!markup.contains("PAGE"));
    }
}
