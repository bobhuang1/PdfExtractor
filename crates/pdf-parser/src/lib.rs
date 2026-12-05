//! PDF parser - implementing from spec as per project plan.
//! Following hybrid approach: implement domain logic ourselves.

pub mod bidi;
pub mod content;
pub mod crypt;
pub mod encoding;
pub mod filters;
pub mod images;
pub mod lexer;
pub mod objects;
pub mod parser;
pub mod standard14;

pub use content::{ContentParser, TextSpan};
pub use images::PageImage;
pub use parser::{ExtractedPage, OutlineEntry, PageCheckbox, PageLink, PdfDocument, PlacedImage};

#[derive(Debug, Default)]
pub struct PdfParser {}

impl PdfParser {
    pub fn new() -> Self {
        Self {}
    }
}
