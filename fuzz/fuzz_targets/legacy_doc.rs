#![no_main]

//! The built-in legacy Word reader: the OLE compound file (`cfb.rs`: sector
//! chains, the DIFAT, the mini stream) and the Word binary inside it (`word.rs`:
//! the Fib and the piece table), both hand-written over untrusted bytes.

use libfuzzer_sys::fuzz_target;
use pdfextractor_fuzz::{limits, note};

fuzz_target!(|data: &[u8]| {
    note(
        "doc",
        &pdfextractor_doc_parser::DocDocument::parse_bytes_with_limits(data, limits()),
    );
});
