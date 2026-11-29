#![no_main]

//! The flow readers written here: RTF (control words, groups, `\pict` and
//! `\trowd` tables), HTML (tags, entities, tables), Markdown, plain text and
//! CSV. Each is held to the run's budgets, so a refusal is reported, not a panic.

use libfuzzer_sys::fuzz_target;
use pdfextractor_fuzz::{limits, note};
use pdfextractor_text_parser::{csv, html, rtf, text};

fuzz_target!(|data: &[u8]| {
    let budget = limits();
    note("rtf", &rtf::parse_with_limits(data, &budget));
    note("html", &html::parse_with_limits(data, &budget));
    note("markdown", &text::parse_markdown_with_limits(data, &budget));
    note("text", &text::parse_plain_with_limits(data, &budget));
    note("csv", &csv::parse_with_limits(data, b',', &budget));
});
