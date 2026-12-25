#![no_main]

//! E-mail and EPUB: the MIME tree, its transfer encodings and encoded words, and
//! the package, manifest and picture references of a book. Both are written
//! here over untrusted bytes, and both hand what they find to the flow readers.

use libfuzzer_sys::fuzz_target;
use pdfextractor_fuzz::{limits, note};

fuzz_target!(|data: &[u8]| {
    let budget = limits();
    note("eml", &pdfextractor_eml_parser::read(data, &budget));
    note("epub", &pdfextractor_epub_parser::read(data, &budget));
});
