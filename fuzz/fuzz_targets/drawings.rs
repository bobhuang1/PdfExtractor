#![no_main]

//! The two drawing players an office package hands its pictures to: the
//! EMF/WMF player (`crates/metafile`, written here) and the SVG renderer
//! (`crates/svg`, resvg behind this crate's own sizing and href rules). Both
//! take bytes a document carries, so a malformed record or element must come
//! back as an error, never a panic, a hang or an allocation past the canvas.

use libfuzzer_sys::fuzz_target;
use pdfextractor_fuzz::note;

fuzz_target!(|data: &[u8]| {
    note(
        "metafile",
        &pdfextractor_metafile::rasterize(data, pdfextractor_metafile::Options::default()),
    );
    note(
        "svg",
        &pdfextractor_svg::rasterize(data, pdfextractor_svg::Options::default()),
    );
});
