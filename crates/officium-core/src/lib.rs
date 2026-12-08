//! The calendar, the services and their typesetting, for officium.
//!
//! For now: typesetting a Typst document with fonts embedded in the binary.

use std::sync::LazyLock;

use typst::diag::{FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;

/// The fonts shipped in the binary, loaded once.
static FONTS: LazyLock<(LazyHash<FontBook>, Vec<Font>)> = LazyLock::new(|| {
    let fonts: Vec<Font> = typst_assets::fonts()
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .collect();
    (LazyHash::new(FontBook::from_fonts(&fonts)), fonts)
});

static LIBRARY: LazyLock<LazyHash<Library>> = LazyLock::new(|| LazyHash::new(Library::default()));

/// A Typst world holding one source file and nothing else: no files, no
/// packages, no system fonts, no network.
struct Doc {
    main: Source,
}

impl Doc {
    fn new(text: impl Into<String>) -> Self {
        let path = VirtualPath::new("/main.typ").expect("a valid path");
        let id = FileId::new(RootedPath::new(VirtualRoot::Project, path));
        Self {
            main: Source::new(id, text.into()),
        }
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

    fn file(&self, _id: FileId) -> FileResult<Bytes> {
        Err(FileError::AccessDenied)
    }

    fn font(&self, index: usize) -> Option<Font> {
        FONTS.1.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

/// A typesetting failure: Typst's own messages.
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

/// A laid-out document, ready for PDF or preview.
pub struct Typeset(PagedDocument);

impl Typeset {
    /// Lays out Typst markup.
    pub fn compile(markup: &str) -> Result<Self, Error> {
        typst::compile::<PagedDocument>(&Doc::new(markup))
            .output
            .map(Self)
            .map_err(messages)
    }

    pub fn page_count(&self) -> usize {
        self.0.pages().len()
    }

    /// The whole document as PDF.
    pub fn pdf(&self) -> Result<Vec<u8>, Error> {
        typst_pdf::pdf(&self.0, &typst_pdf::PdfOptions::default()).map_err(messages)
    }

    /// One page as RGBA pixels (premultiplied alpha), with its width and height.
    pub fn render(&self, page: usize, pixel_per_pt: f32) -> Option<(Vec<u8>, u32, u32)> {
        let page = self.0.pages().get(page)?;
        let opts = typst_render::RenderOptions {
            pixel_per_pt: (pixel_per_pt as f64).into(),
            ..Default::default()
        };
        let pixmap = typst_render::render(page, &opts);
        Some((pixmap.data().to_vec(), pixmap.width(), pixmap.height()))
    }
}

/// A sample page, until the services exist.
pub const SAMPLE: &str = r#"
#set page(paper: "us-letter", margin: 1in)
#set text(font: "Libertinus Serif", size: 12pt)
#set par(justify: true)

#align(center, text(18pt)[Daily Morning Prayer: Rite Two])

#v(1em)
_The Officiant begins the service with one or more of these sentences of
Scripture._

Grace to you and peace from God our Father and the Lord Jesus Christ.
#h(1fr) _Philippians 1:2_

#v(1em)
Officiant#h(1em) Lord, open our lips.

*People#h(1em) And our mouth shall proclaim your praise.*
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_typesets_to_pdf_and_pixels() {
        let doc = Typeset::compile(SAMPLE).expect("the sample compiles");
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
}
