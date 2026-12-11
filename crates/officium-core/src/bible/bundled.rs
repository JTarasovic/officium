//! The translations shipped in the app, public domain, from eBible
//! (`data/bible/README.md`): the Revised Version with the Apocrypha (NT
//! 1881, OT 1885, Apocrypha 1895) and the American Standard Version (1901),
//! which has no Apocrypha.

use std::sync::OnceLock;

use super::usfm::Book;
use super::{Bible, Passage, Text};

macro_rules! books {
    ($dir:literal: $($code:literal)*) => {
        &[$(($code, include_str!(concat!("../../data/bible/", $dir, "/", $code, ".usfm")))),*]
    };
}

/// A translation's books: each book's USFM, by its code, parsed the first
/// time it's asked for.
struct Shelf {
    abbrev: &'static str,
    books: &'static [(&'static str, &'static str)],
    parsed: &'static [OnceLock<Book>],
    acknowledgment: &'static str,
}

impl Shelf {
    fn book(&self, code: &str) -> Option<&'static Book> {
        let i = self.books.iter().position(|(c, _)| *c == code)?;
        Some(self.parsed[i].get_or_init(|| Book::parse(self.books[i].1)))
    }

    fn text(&self, passage: &Passage) -> Result<Text, String> {
        let abbrev = self.abbrev;
        let book = self
            .book(passage.book)
            .ok_or_else(|| format!("no {} in the {abbrev}", passage.book))?;
        let paragraphs = book
            .text(&passage.spans)
            .ok_or_else(|| format!("verses not in the {abbrev}"))?;
        Ok(Text {
            paragraphs,
            reference: None,
            acknowledgment: self.acknowledgment.into(),
            counted: 0,
            fums: Vec::new(),
        })
    }
}

const RV_BOOKS: &[(&str, &str)] = books!("rv":
    "GEN" "EXO" "LEV" "NUM" "DEU" "JOS" "JDG" "RUT" "1SA" "2SA" "1KI" "2KI"
    "1CH" "2CH" "EZR" "NEH" "EST" "JOB" "PSA" "PRO" "ECC" "SNG" "ISA" "JER"
    "LAM" "EZK" "DAN" "HOS" "JOL" "AMO" "OBA" "JON" "MIC" "NAM" "HAB" "ZEP"
    "HAG" "ZEC" "MAL"
    "TOB" "JDT" "ESG" "WIS" "SIR" "BAR" "S3Y" "SUS" "BEL" "1MA" "2MA" "1ES"
    "MAN" "2ES"
    "MAT" "MRK" "LUK" "JHN" "ACT" "ROM" "1CO" "2CO" "GAL" "EPH" "PHP" "COL"
    "1TH" "2TH" "1TI" "2TI" "TIT" "PHM" "HEB" "JAS" "1PE" "2PE" "1JN" "2JN"
    "3JN" "JUD" "REV"
);

static RV_PARSED: [OnceLock<Book>; RV_BOOKS.len()] = [const { OnceLock::new() }; RV_BOOKS.len()];

static RV: Shelf = Shelf {
    abbrev: "RV",
    books: RV_BOOKS,
    parsed: &RV_PARSED,
    acknowledgment: Rv::ACKNOWLEDGMENT,
};

const ASV_BOOKS: &[(&str, &str)] = books!("asv":
    "GEN" "EXO" "LEV" "NUM" "DEU" "JOS" "JDG" "RUT" "1SA" "2SA" "1KI" "2KI"
    "1CH" "2CH" "EZR" "NEH" "EST" "JOB" "PSA" "PRO" "ECC" "SNG" "ISA" "JER"
    "LAM" "EZK" "DAN" "HOS" "JOL" "AMO" "OBA" "JON" "MIC" "NAM" "HAB" "ZEP"
    "HAG" "ZEC" "MAL"
    "MAT" "MRK" "LUK" "JHN" "ACT" "ROM" "1CO" "2CO" "GAL" "EPH" "PHP" "COL"
    "1TH" "2TH" "1TI" "2TI" "TIT" "PHM" "HEB" "JAS" "1PE" "2PE" "1JN" "2JN"
    "3JN" "JUD" "REV"
);

static ASV_PARSED: [OnceLock<Book>; ASV_BOOKS.len()] = [const { OnceLock::new() }; ASV_BOOKS.len()];

static ASV: Shelf = Shelf {
    abbrev: "ASV",
    books: ASV_BOOKS,
    parsed: &ASV_PARSED,
    acknowledgment: Asv::ACKNOWLEDGMENT,
};

/// The Revised Version.
pub struct Rv;

impl Rv {
    /// What a document with its text acknowledges.
    pub const ACKNOWLEDGMENT: &str =
        "The lessons are from the Revised Version (1881–1895), in the public domain.";
}

impl Bible for Rv {
    fn abbrev(&self) -> &str {
        RV.abbrev
    }

    fn text(&self, passage: &Passage) -> Result<Text, String> {
        RV.text(passage)
    }
}

/// The American Standard Version: the Old and New Testaments, no Apocrypha.
pub struct Asv;

impl Asv {
    /// What a document with its text acknowledges.
    pub const ACKNOWLEDGMENT: &str =
        "The lessons are from the American Standard Version (1901), in the public domain.";
}

impl Bible for Asv {
    fn abbrev(&self) -> &str {
        ASV.abbrev
    }

    fn text(&self, passage: &Passage) -> Result<Text, String> {
        ASV.text(passage)
    }
}
