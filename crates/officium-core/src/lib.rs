//! The calendar, the services and their typesetting, for officium.
//!
//! For now: the calendar and the office lectionary, and typesetting with
//! Typst, fonts and templates embedded in the binary, or as a Word
//! document.

pub mod bible;
mod booklet;
pub mod calendar;
mod docx;
pub mod order;
pub mod parish;
pub mod propers;
pub mod sample;
pub mod service;
pub mod settings;
pub mod texts;

use std::sync::LazyLock;

use typst::diag::{FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;

pub use docx::docx;

/// The template for the daily office.
const OFFICE_TEMPLATE: &str = include_str!("../templates/office.typ");

/// The fonts shipped in the binary, loaded once.
static FONTS: LazyLock<(LazyHash<FontBook>, Vec<Font>)> = LazyLock::new(|| {
    let fonts: Vec<Font> = typst_assets::fonts()
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .collect();
    (LazyHash::new(FontBook::from_fonts(&fonts)), fonts)
});

static LIBRARY: LazyLock<LazyHash<Library>> = LazyLock::new(|| LazyHash::new(Library::default()));

fn file_id(path: &str) -> FileId {
    let path = VirtualPath::new(path).expect("a valid path");
    FileId::new(RootedPath::new(VirtualRoot::Project, path))
}

/// A Typst world holding a main source and the data files given to it, and
/// nothing else: no disk, no packages, no system fonts, no network.
struct Doc {
    main: Source,
    files: Vec<(FileId, Bytes)>,
}

impl Doc {
    fn new(text: impl Into<String>) -> Self {
        Self {
            main: Source::new(file_id("/main.typ"), text.into()),
            files: Vec::new(),
        }
    }

    fn with_file(mut self, path: &str, data: Vec<u8>) -> Self {
        self.files.push((file_id(path), Bytes::new(data)));
        self
    }
}

impl World for Doc {
    fn library(&self) -> &LazyHash<Library> {
        &LIBRARY
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &FONTS.0
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files
            .iter()
            .find(|(fid, _)| *fid == id)
            .map(|(_, data)| data.clone())
            .ok_or(FileError::AccessDenied)
    }

    fn font(&self, index: usize) -> Option<Font> {
        FONTS.1.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

/// A typesetting failure: its messages, Typst's own for a PDF.
#[derive(Debug)]
pub struct Error(pub Vec<String>);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.join("; "))
    }
}

impl std::error::Error for Error {}

fn messages(diags: impl IntoIterator<Item = SourceDiagnostic>) -> Error {
    Error(diags.into_iter().map(|d| d.message.to_string()).collect())
}

fn compile(world: &Doc) -> Result<PagedDocument, Error> {
    typst::compile::<PagedDocument>(world)
        .output
        .map_err(messages)
}

/// A laid-out document, ready for PDF or preview.
pub struct Typeset {
    doc: PagedDocument,
    /// Whether the PDF carries accessibility tags. Off for the booklet: its
    /// pages are reordered, and the tags would run across them out of order.
    tagged: bool,
}

impl Typeset {
    /// Lays out Typst markup.
    pub fn compile(markup: &str) -> Result<Self, Error> {
        compile(&Doc::new(markup)).map(Self::new)
    }

    /// Lays out a service, given as the office template's JSON data.
    pub fn office(service: &serde_json::Value) -> Result<Self, Error> {
        let data = serde_json::to_vec(service).expect("JSON values serialize");
        compile(&Doc::new(OFFICE_TEMPLATE).with_file("/service.json", data)).map(Self::new)
    }

    fn new(doc: PagedDocument) -> Self {
        Self { doc, tagged: true }
    }

    /// The pages imposed for a folded booklet: two to a landscape Letter
    /// sheet side, in saddle-stitch order, padded with blanks to a multiple
    /// of four. Expects half-letter pages.
    pub fn booklet(&self) -> Self {
        Self {
            doc: booklet::impose(&self.doc),
            tagged: false,
        }
    }

    pub fn page_count(&self) -> usize {
        self.doc.pages().len()
    }

    /// The whole document as PDF.
    pub fn pdf(&self) -> Result<Vec<u8>, Error> {
        let options = typst_pdf::PdfOptions {
            tagged: self.tagged,
            ..Default::default()
        };
        typst_pdf::pdf(&self.doc, &options).map_err(messages)
    }

    /// A page's width and height, in points.
    pub fn page_size(&self, page: usize) -> Option<(f64, f64)> {
        let size = self.doc.pages().get(page)?.frame.size();
        Some((size.x.to_pt(), size.y.to_pt()))
    }

    /// One page as RGBA pixels (premultiplied alpha), with its width and height.
    pub fn render(&self, page: usize, pixel_per_pt: f32) -> Option<(Vec<u8>, u32, u32)> {
        let page = self.doc.pages().get(page)?;
        let opts = typst_render::RenderOptions {
            pixel_per_pt: (pixel_per_pt as f64).into(),
            ..Default::default()
        };
        let pixmap = typst_render::render(page, &opts);
        Some((pixmap.data().to_vec(), pixmap.width(), pixmap.height()))
    }

    /// One page as PNG.
    pub fn png(&self, page: usize, pixel_per_pt: f32) -> Option<Vec<u8>> {
        let page = self.doc.pages().get(page)?;
        let opts = typst_render::RenderOptions {
            pixel_per_pt: (pixel_per_pt as f64).into(),
            ..Default::default()
        };
        typst_render::render(page, &opts).encode_png().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_typesets_to_pdf_and_pixels() {
        let doc = Typeset::compile("#set page(paper: \"us-letter\")\nHello").expect("compiles");
        assert_eq!(doc.page_count(), 1);

        let pdf = doc.pdf().expect("PDF export");
        assert!(pdf.starts_with(b"%PDF-"));

        let (pixels, width, height) = doc.render(0, 1.0).expect("page 0");
        assert_eq!((width, height), (612, 792)); // US Letter in points
        assert_eq!(pixels.len(), (width * height * 4) as usize);
    }

    #[test]
    fn errors_come_back_as_messages() {
        let err = Typeset::compile("#unknown-function()")
            .err()
            .expect("an error");
        assert!(err.to_string().contains("unknown"), "{err}");
    }

    #[test]
    fn the_office_typesets_on_letter_and_half_letter() {
        let letter = Typeset::office(&sample::service("letter")).expect("letter");
        let half = Typeset::office(&sample::service("half-letter")).expect("half-letter");
        assert_eq!(
            letter.render(0, 1.0).map(|(_, w, h)| (w, h)),
            Some((612, 792))
        );
        assert_eq!(
            half.render(0, 1.0).map(|(_, w, h)| (w, h)),
            Some((396, 612))
        );
        assert!(half.pdf().expect("PDF").starts_with(b"%PDF-"));

        let booklet = half.booklet();
        assert_eq!(booklet.page_count(), half.page_count().div_ceil(4) * 2);
        assert_eq!(
            booklet.render(0, 1.0).map(|(_, w, h)| (w, h)),
            Some((792, 612))
        );
        assert!(booklet.pdf().expect("PDF").starts_with(b"%PDF-"));
    }

    #[test]
    fn a_booklet_of_many_pages_exports() {
        // Tagged PDF fails when paragraphs cross pages that the booklet
        // reorders; the booklet is exported untagged.
        let mut service = sample::service("half-letter");
        let blocks = service["blocks"].as_array().unwrap().clone();
        service["blocks"] = blocks
            .iter()
            .cycle()
            .take(blocks.len() * 6)
            .cloned()
            .collect();
        let doc = Typeset::office(&service).expect("compiles");
        assert!(doc.page_count() > 4, "{}", doc.page_count());
        assert!(doc.booklet().pdf().expect("PDF").starts_with(b"%PDF-"));
    }

    #[test]
    fn markup_in_the_data_prints_literally() {
        let mut service = sample::service("letter");
        service["blocks"] = serde_json::json!([
            { "kind": "rubric", "text": "#panic(\"no\") *not bold* _not italic_ $x$ @ref" }
        ]);
        Typeset::office(&service).expect("data is text, not markup");
    }
}
