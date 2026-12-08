//! The Revised Version with the Apocrypha (NT 1881, OT 1885, Apocrypha
//! 1895), public domain, shipped in the app: `data/bible/README.md`.

use std::sync::OnceLock;

use super::usfm::Book;
use super::{Bible, Passage, Text};

macro_rules! books {
    ($($code:literal)*) => {
        &[$(($code, include_str!(concat!("../../data/bible/rv/", $code, ".usfm")))),*]
    };
}

/// Each book's USFM, by its code.
const BOOKS: &[(&str, &str)] = books!(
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

/// The books, read the first time they're asked for.
static PARSED: [OnceLock<Book>; BOOKS.len()] = [const { OnceLock::new() }; BOOKS.len()];

fn book(code: &str) -> Option<&'static Book> {
    let i = BOOKS.iter().position(|(c, _)| *c == code)?;
    Some(PARSED[i].get_or_init(|| Book::parse(BOOKS[i].1)))
}

/// The Revised Version.
pub struct Rv;

const ACKNOWLEDGMENT: &str =
    "The lessons are from the Revised Version (1881–1895), in the public domain.";

impl Bible for Rv {
    fn abbrev(&self) -> &str {
        "RV"
    }

    fn text(&self, passage: &Passage) -> Result<Text, String> {
        let book = book(passage.book).ok_or_else(|| format!("no {} in the RV", passage.book))?;
        let paragraphs = book
            .text(&passage.spans)
            .ok_or_else(|| "verses not in the RV".to_owned())?;
        Ok(Text {
            paragraphs,
            reference: None,
            acknowledgment: ACKNOWLEDGMENT.into(),
            fums: Vec::new(),
        })
    }
}
