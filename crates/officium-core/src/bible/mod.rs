//! The Bible: the books as the office lectionary cites them, their names
//! and how a reader announces them; the translations a lesson's text comes
//! from, the Revised Version and the American Standard Version bundled and
//! API.bible's with a key; and the chain that falls from one to the next.

pub mod api;
mod bundled;
mod passage;
mod runs;
mod usfm;

use std::sync::Arc;

pub use bundled::{Asv, Rv};
pub use passage::{Passage, Span, Verse};
pub use runs::{Form, Line, Paragraph, Run};

/// A book: its USFM code, the lectionary's abbreviations, its name, and
/// the words after "A Reading from".
struct Book {
    code: &'static str,
    abbrevs: &'static [&'static str],
    name: &'static str,
    from: &'static str,
}

const fn b(
    code: &'static str,
    abbrevs: &'static [&'static str],
    name: &'static str,
    from: &'static str,
) -> Book {
    Book {
        code,
        abbrevs,
        name,
        from,
    }
}

/// The books of one chapter, whose verses are cited alone: "Jude 17–25".
const ONE_CHAPTER: &[&str] = &["OBA", "PHM", "2JN", "3JN", "JUD"];

const BOOKS: &[Book] = &[
    b("GEN", &["Gen"], "Genesis", "the Book of Genesis"),
    b("EXO", &["Exod"], "Exodus", "the Book of Exodus"),
    b("LEV", &["Lev"], "Leviticus", "the Book of Leviticus"),
    b("NUM", &["Num"], "Numbers", "the Book of Numbers"),
    b("DEU", &["Deut"], "Deuteronomy", "the Book of Deuteronomy"),
    b("JOS", &["Josh"], "Joshua", "the Book of Joshua"),
    b("JDG", &["Judg"], "Judges", "the Book of Judges"),
    b("RUT", &["Ruth"], "Ruth", "the Book of Ruth"),
    b("1SA", &["1 Sam"], "1 Samuel", "the First Book of Samuel"),
    b("2SA", &["2 Sam"], "2 Samuel", "the Second Book of Samuel"),
    b(
        "1KI",
        &["1 Kgs", "1 Kings"],
        "1 Kings",
        "the First Book of the Kings",
    ),
    b(
        "2KI",
        &["2 Kgs", "2 Kings"],
        "2 Kings",
        "the Second Book of the Kings",
    ),
    b(
        "1CH",
        &["1 Chr"],
        "1 Chronicles",
        "the First Book of the Chronicles",
    ),
    b(
        "2CH",
        &["2 Chr"],
        "2 Chronicles",
        "the Second Book of the Chronicles",
    ),
    b("EZR", &["Ezra"], "Ezra", "the Book of Ezra"),
    b("NEH", &["Neh"], "Nehemiah", "the Book of Nehemiah"),
    b("EST", &["Esth"], "Esther", "the Book of Esther"),
    b("JOB", &["Job"], "Job", "the Book of Job"),
    b("PRO", &["Prov"], "Proverbs", "the Book of Proverbs"),
    b(
        "ECC",
        &["Eccles"],
        "Ecclesiastes",
        "the Book of Ecclesiastes",
    ),
    b("SNG", &["Song"], "Song of Songs", "the Song of Songs"),
    b("ISA", &["Isa"], "Isaiah", "the Book of Isaiah"),
    b("JER", &["Jer"], "Jeremiah", "the Book of Jeremiah"),
    b("LAM", &["Lam"], "Lamentations", "the Book of Lamentations"),
    b("EZK", &["Ezek"], "Ezekiel", "the Book of Ezekiel"),
    b("DAN", &["Dan"], "Daniel", "the Book of Daniel"),
    b("HOS", &["Hos"], "Hosea", "the Book of Hosea"),
    b("JOL", &["Joel"], "Joel", "the Book of Joel"),
    b("AMO", &["Amos"], "Amos", "the Book of Amos"),
    b("OBA", &["Obad"], "Obadiah", "the Book of Obadiah"),
    b("JON", &["Jonah"], "Jonah", "the Book of Jonah"),
    b("MIC", &["Mic"], "Micah", "the Book of Micah"),
    b("NAM", &["Nah"], "Nahum", "the Book of Nahum"),
    b("HAB", &["Hab"], "Habakkuk", "the Book of Habakkuk"),
    b("ZEP", &["Zeph"], "Zephaniah", "the Book of Zephaniah"),
    b("HAG", &["Hag"], "Haggai", "the Book of Haggai"),
    b("ZEC", &["Zech"], "Zechariah", "the Book of Zechariah"),
    b("MAL", &["Mal"], "Malachi", "the Book of Malachi"),
    // The Apocrypha the lectionary and the pastoral offices read.
    b("TOB", &["Tob"], "Tobit", "the Book of Tobit"),
    b("JDT", &["Jdt"], "Judith", "the Book of Judith"),
    b("WIS", &["Wis"], "Wisdom", "the Wisdom of Solomon"),
    b("SIR", &["Sir"], "Ecclesiasticus", "Ecclesiasticus"),
    b("BAR", &["Bar", "Baruch"], "Baruch", "the Book of Baruch"),
    b(
        "1MA",
        &["1 Macc"],
        "1 Maccabees",
        "the First Book of the Maccabees",
    ),
    b("2ES", &["2 Esd"], "2 Esdras", "the Second Book of Esdras"),
    // The New Testament.
    b(
        "MAT",
        &["Matt"],
        "Matthew",
        "the Gospel according to Matthew",
    ),
    b("MRK", &["Mark"], "Mark", "the Gospel according to Mark"),
    b("LUK", &["Luke"], "Luke", "the Gospel according to Luke"),
    b("JHN", &["John"], "John", "the Gospel according to John"),
    b("ACT", &["Acts"], "Acts", "the Acts of the Apostles"),
    b(
        "ROM",
        &["Rom"],
        "Romans",
        "the Letter of Paul to the Romans",
    ),
    b(
        "1CO",
        &["1 Cor"],
        "1 Corinthians",
        "the First Letter of Paul to the Corinthians",
    ),
    b(
        "2CO",
        &["2 Cor"],
        "2 Corinthians",
        "the Second Letter of Paul to the Corinthians",
    ),
    b(
        "GAL",
        &["Gal"],
        "Galatians",
        "the Letter of Paul to the Galatians",
    ),
    b(
        "EPH",
        &["Eph"],
        "Ephesians",
        "the Letter of Paul to the Ephesians",
    ),
    b(
        "PHP",
        &["Phil"],
        "Philippians",
        "the Letter of Paul to the Philippians",
    ),
    b(
        "COL",
        &["Col"],
        "Colossians",
        "the Letter of Paul to the Colossians",
    ),
    b(
        "1TH",
        &["1 Thess"],
        "1 Thessalonians",
        "the First Letter of Paul to the Thessalonians",
    ),
    b(
        "2TH",
        &["2 Thess"],
        "2 Thessalonians",
        "the Second Letter of Paul to the Thessalonians",
    ),
    b(
        "1TI",
        &["1 Tim"],
        "1 Timothy",
        "the First Letter of Paul to Timothy",
    ),
    b(
        "2TI",
        &["2 Tim"],
        "2 Timothy",
        "the Second Letter of Paul to Timothy",
    ),
    b("TIT", &["Titus"], "Titus", "the Letter of Paul to Titus"),
    b(
        "PHM",
        &["Phlm"],
        "Philemon",
        "the Letter of Paul to Philemon",
    ),
    b("HEB", &["Heb"], "Hebrews", "the Letter to the Hebrews"),
    b("JAS", &["Jas", "James"], "James", "the Letter of James"),
    b("1PE", &["1 Pet"], "1 Peter", "the First Letter of Peter"),
    b("2PE", &["2 Pet"], "2 Peter", "the Second Letter of Peter"),
    b("1JN", &["1 John"], "1 John", "the First Letter of John"),
    b("2JN", &["2 John"], "2 John", "the Second Letter of John"),
    b("3JN", &["3 John"], "3 John", "the Third Letter of John"),
    b("JUD", &["Jude"], "Jude", "the Letter of Jude"),
    b("REV", &["Rev"], "Revelation", "the Revelation to John"),
];

/// A book's name, by its USFM code: `"Isaiah"`.
fn name(code: &str) -> Option<&'static str> {
    BOOKS.iter().find(|b| b.code == code).map(|b| b.name)
}

/// A lesson as the lectionary cites it, read out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Citation {
    /// `"Isaiah 25:1–9"`.
    pub full: String,
    /// `"the Book of Isaiah"`.
    pub from: String,
    /// Its verses, or `None` if they can't be read.
    pub passage: Option<Passage>,
}

/// Reads a lectionary citation (`"Isa 25:1–9"`), or `None` for a book it
/// doesn't know.
pub fn cite(lectionary: &str) -> Option<Citation> {
    let s = lectionary.trim();
    BOOKS.iter().find_map(|b| {
        b.abbrevs.iter().find_map(|a| {
            let rest = s.strip_prefix(a)?;
            // The abbreviation is the whole first word: "John" isn't "Jonah".
            if !rest.starts_with([' ', '(']) {
                return None;
            }
            Some(citation(b, rest))
        })
    })
}

/// Other names a user may give a book, beside its own and the
/// lectionary's abbreviations.
const ALSO: &[(&str, &str)] = &[
    ("SNG", "Song of Solomon"),
    ("WIS", "Wisdom of Solomon"),
    ("SIR", "Sirach"),
    ("REV", "Revelations"),
];

/// Reads a citation as a user types it: the book by its name or the
/// lectionary's abbreviation, in any case, with or without a full stop,
/// a numbered book's number in figures, Roman or words ("isaiah 40:1-11",
/// "1 Cor. 13:1–13", "Second Kings 2:1-12"); or `None` for a book it
/// doesn't know.
pub fn cite_typed(typed: &str) -> Option<Citation> {
    let s = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut s = s.to_lowercase();
    for (word, n) in [
        ("first ", "1 "),
        ("second ", "2 "),
        ("third ", "3 "),
        ("1st ", "1 "),
        ("2nd ", "2 "),
        ("3rd ", "3 "),
        ("iii ", "3 "),
        ("ii ", "2 "),
        ("i ", "1 "),
    ] {
        if let Some(rest) = s.strip_prefix(word) {
            s = format!("{n}{rest}");
            break;
        }
    }
    let names = |b: &'static Book| {
        let also = ALSO
            .iter()
            .filter(move |(c, _)| *c == b.code)
            .map(|(_, n)| *n);
        b.abbrevs.iter().copied().chain([b.name]).chain(also)
    };
    let (book, rest) = BOOKS
        .iter()
        .flat_map(|b| names(b).map(move |n| (b, n)))
        .filter_map(|(b, n)| {
            let rest = s.strip_prefix(&n.to_lowercase())?;
            let rest = rest.strip_prefix('.').unwrap_or(rest);
            // The name is the whole of the first words: "John" isn't "Jonah".
            (rest.is_empty() || rest.starts_with([' ', '(']) || rest.starts_with(char::is_numeric))
                .then_some((b, rest))
        })
        // The longest: "Song of Solomon", not "Song".
        .min_by_key(|(_, rest)| rest.len())?;
    let rest = format!(" {}", rest.trim().replace('-', "–"));
    Some(citation(book, &rest))
}

/// A citation of `b`, `rest` its chapters and verses as cited.
fn citation(b: &Book, rest: &str) -> Citation {
    Citation {
        full: format!("{}{rest}", b.name),
        from: b.from.to_owned(),
        passage: passage::spans(rest, ONE_CHAPTER.contains(&b.code)).map(|spans| Passage {
            book: b.code,
            spans,
        }),
    }
}

impl Citation {
    /// The evangelist a Gospel is according to: `"Luke"`.
    pub fn evangelist(&self) -> Option<&str> {
        self.from.strip_prefix("the Gospel according to ")
    }
}

/// A translation a lesson's text can come from.
pub trait Bible: Send + Sync {
    /// What a lesson that fell back to it is labeled with: `"RV"`.
    fn abbrev(&self) -> &str;
    /// The text of `passage`, or why there's none.
    fn text(&self, passage: &Passage) -> Result<Text, String>;
    /// Whether its text is under license: API.bible's, which its terms
    /// keep out of email, say.
    fn licensed(&self) -> bool {
        false
    }
}

/// A lesson's text, as a translation gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub paragraphs: Vec<Paragraph>,
    /// The verses it gives, if not those asked for: a translation that
    /// prints some verses as one widens a lesson to the whole of them.
    pub reference: Option<String>,
    /// What the acknowledgments say of its translation.
    pub acknowledgment: String,
    /// What's reported to API.bible's fair-use system when the text is
    /// shown or exported: its FUMS tokens.
    pub fums: Vec<String>,
    /// The verses it gives that count toward the most a document may print
    /// of API.bible's text (`api::VERSES`); none from a translation in the
    /// public domain.
    pub counted: u32,
}

/// The translations a lesson is looked for in, in order. Its citation alone
/// is always last, so a lesson is never blank.
#[derive(Clone)]
pub struct Chain(Vec<Arc<dyn Bible>>);

/// A lesson, read from the first translation in the chain that has it.
pub struct Found {
    /// The text, and the translation it's from; `None`: the citation alone.
    pub text: Option<(Text, Arc<dyn Bible>)>,
    /// Whether it isn't from the first translation in the chain.
    pub fell_back: bool,
    /// The translations passed over, and why.
    pub passed: Vec<(String, String)>,
}

impl Chain {
    pub fn new(bibles: Vec<Arc<dyn Bible>>) -> Chain {
        Chain(bibles)
    }

    /// The citations alone.
    pub fn citations_only() -> Chain {
        Chain(Vec::new())
    }

    pub fn find(&self, passage: &Passage) -> Found {
        self.find_within(passage, |_| Ok(()))
    }

    /// `find`, passing over a text `fits` refuses, for the reason it gives.
    pub fn find_within(
        &self,
        passage: &Passage,
        fits: impl Fn(&Text) -> Result<(), String>,
    ) -> Found {
        let mut passed = Vec::new();
        for (i, bible) in self.0.iter().enumerate() {
            match bible.text(passage).and_then(|t| fits(&t).map(|()| t)) {
                Ok(text) => {
                    return Found {
                        text: Some((text, bible.clone())),
                        fell_back: i > 0,
                        passed,
                    };
                }
                Err(why) => passed.push((bible.abbrev().to_owned(), why)),
            }
        }
        Found {
            text: None,
            fell_back: !self.0.is_empty(),
            passed,
        }
    }
}

/// The translations named in `ids`, in order: `api`, the Bible chosen on
/// API.bible (`bible`), read with `key` (left out with none), `rv` and
/// `asv`; any other name is left out. `cev`, as settings saved before any
/// Bible could be chosen have it, is `api`.
pub fn chain(ids: &[String], key: Option<&str>, bible: &api::Listed) -> Chain {
    Chain(
        ids.iter()
            .filter_map(|id| -> Option<Arc<dyn Bible>> {
                match (id.as_str(), key) {
                    ("api" | "cev", Some(key)) => {
                        Some(Arc::new(api::ApiBible::with_key(bible, key)))
                    }
                    ("rv", _) => Some(Arc::new(Rv)),
                    ("asv", _) => Some(Arc::new(Asv)),
                    _ => None,
                }
            })
            .collect(),
    )
}

impl Chain {
    /// The translations' labels, in order.
    pub fn abbrevs(&self) -> Vec<String> {
        self.0.iter().map(|b| b.abbrev().to_owned()).collect()
    }

    /// The labels of those under license, in order.
    pub fn licensed(&self) -> Vec<String> {
        self.0
            .iter()
            .filter(|b| b.licensed())
            .map(|b| b.abbrev().to_owned())
            .collect()
    }
}

/// The Revised Version, then the citation.
impl Default for Chain {
    fn default() -> Chain {
        Chain(vec![Arc::new(Rv)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chain_by_name() {
        let cev = api::Listed::cev();
        let ids = ["api", "rv", "kjv", "asv"].map(str::to_owned);
        assert_eq!(
            chain(&ids, None, &cev).abbrevs(),
            ["RV", "ASV"],
            "no key, no CEV"
        );
        assert_eq!(chain(&ids[1..2], Some("k"), &cev).abbrevs(), ["RV"]);
        assert_eq!(chain(&ids, Some("k"), &cev).licensed(), ["CEV"]);
        assert!(chain(&ids, None, &cev).licensed().is_empty());
        assert!(chain(&[], None, &cev).abbrevs().is_empty());
        let nrsv = api::Listed {
            id: "made-up".into(),
            abbrev: "NRSV".into(),
            name: "Made Up".into(),
        };
        assert_eq!(
            chain(&ids, Some("k"), &nrsv).abbrevs(),
            ["NRSV", "RV", "ASV"]
        );
        let saved = ["cev", "rv"].map(str::to_owned);
        assert_eq!(chain(&saved, Some("k"), &nrsv).abbrevs(), ["NRSV", "RV"]);
    }

    #[test]
    fn citations() {
        let c = cite("Isa 25:1–9").unwrap();
        assert_eq!(c.full, "Isaiah 25:1–9");
        assert_eq!(c.from, "the Book of Isaiah");
        assert_eq!(cite("1 John 1:1–9").unwrap().full, "1 John 1:1–9");
        assert_eq!(
            cite("John 7:53–8:11").unwrap().from,
            "the Gospel according to John"
        );
        assert_eq!(cite("Jonah 3:1–4:11").unwrap().full, "Jonah 3:1–4:11");
        assert_eq!(cite("Tob 8:5–8").unwrap().from, "the Book of Tobit");
        assert!(cite("Jasher 1:1").is_none());
        assert_eq!(cite_typed("Tobit 8:5-8").unwrap().full, "Tobit 8:5–8");
    }

    #[test]
    fn citations_as_typed() {
        let full = |s| cite_typed(s).map(|c| c.full);
        assert_eq!(full("isaiah 40:1-11").as_deref(), Some("Isaiah 40:1–11"));
        assert_eq!(full("  Isa.  40:1–11 ").as_deref(), Some("Isaiah 40:1–11"));
        assert_eq!(
            full("1 Cor. 13:1-13").as_deref(),
            Some("1 Corinthians 13:1–13")
        );
        assert_eq!(
            full("Second Kings 2:1-12").as_deref(),
            Some("2 Kings 2:1–12")
        );
        assert_eq!(full("II Kings 2:1-12").as_deref(), Some("2 Kings 2:1–12"));
        assert_eq!(full("1 John 4:7-21").as_deref(), Some("1 John 4:7–21"));
        assert_eq!(full("Jonah 3:1-5").as_deref(), Some("Jonah 3:1–5"));
        assert_eq!(
            full("Song of Solomon 2:8-13").as_deref(),
            Some("Song of Songs 2:8–13")
        );
        assert_eq!(
            full("Sirach 10:12-18").as_deref(),
            Some("Ecclesiasticus 10:12–18")
        );
        assert_eq!(
            full("Luke (1:1-4); 3:1-14").as_deref(),
            Some("Luke (1:1–4); 3:1–14")
        );
        assert_eq!(
            full("Philippians 2:5-11").as_deref(),
            Some("Philippians 2:5–11")
        );
        assert_eq!(full("Philemon 1-21").as_deref(), Some("Philemon 1–21"));
        assert!(cite_typed("Hezekiah 1:1").is_none());
        assert!(cite_typed("Johnny 1:1").is_none());
        let p = cite_typed("john 3:16-21").unwrap();
        assert_eq!(p.evangelist(), Some("John"));
        assert_eq!(p.passage.unwrap().book, "JHN");
        assert_eq!(cite_typed("1 John 1:1").unwrap().evangelist(), None);
        assert_eq!(
            cite_typed("Phlm 1-21").unwrap().passage.unwrap().book,
            "PHM"
        );
    }

    #[test]
    fn passages() {
        let p = |s| cite(s).unwrap().passage.unwrap();
        assert_eq!(p("Isa 25:1–9").book, "ISA");
        assert_eq!(
            p("Jude 17–25").spans,
            [Span {
                from: (1, 17),
                to: (1, 25),
                optional: false
            }]
        );
        assert_eq!(cite("Isa 25").unwrap().passage, None);
    }

    #[test]
    fn the_rv() {
        let p = cite("John 11:35").unwrap().passage.unwrap();
        let found = Chain::default().find(&p);
        let (text, bible) = found.text.unwrap();
        assert_eq!(text.paragraphs[0].lines[0].marked(), "[35]Jesus wept.");
        assert_eq!(bible.abbrev(), "RV");
        assert!(!found.fell_back);
        let p = cite("Bar 3:1–2").unwrap().passage.unwrap();
        let text = Chain::default().find(&p).text.unwrap().0;
        assert!(
            text.paragraphs[0].lines[0]
                .words()
                .starts_with("O Lord Almighty, thou God of Israel,"),
            "{text:?}"
        );
    }

    /// The ASV has no Apocrypha: those lessons fall back to the RV.
    #[test]
    fn the_asv() {
        let chain = Chain::new(vec![Arc::new(Asv), Arc::new(Rv)]);
        let p = cite("John 1:1").unwrap().passage.unwrap();
        let found = chain.find(&p);
        let (text, bible) = found.text.unwrap();
        assert_eq!(bible.abbrev(), "ASV");
        assert!(!found.fell_back);
        assert!(
            text.paragraphs[0].lines[0]
                .words()
                .starts_with("In the beginning was the Word"),
            "{text:?}"
        );
        let p = cite("Bar 3:1–2").unwrap().passage.unwrap();
        let found = chain.find(&p);
        assert!(found.fell_back);
        assert_eq!(found.text.unwrap().1.abbrev(), "RV");
        assert_eq!(
            found.passed,
            [("ASV".to_owned(), "no BAR in the ASV".to_owned())]
        );
    }

    /// A translation with no text: one with no key, or offline.
    struct Absent;
    impl Bible for Absent {
        fn abbrev(&self) -> &str {
            "ABS"
        }
        fn text(&self, _: &Passage) -> Result<Text, String> {
            Err("no key".into())
        }
    }

    #[test]
    fn falls_back() {
        let p = cite("John 11:35").unwrap().passage.unwrap();
        let chain = Chain::new(vec![Arc::new(Absent), Arc::new(Rv)]);
        let found = chain.find(&p);
        assert!(found.fell_back);
        assert_eq!(found.text.unwrap().1.abbrev(), "RV");
        assert_eq!(found.passed, [("ABS".to_owned(), "no key".to_owned())]);
        let found = Chain::citations_only().find(&p);
        assert!(found.text.is_none() && !found.fell_back);
        let found = Chain::new(vec![Arc::new(Absent)]).find(&p);
        assert!(found.text.is_none() && found.fell_back);
    }

    /// Every lesson of the office lectionary, in both years and on the Holy
    /// Days, can be read; the RV has it, and the ASV has it unless it's from
    /// the Apocrypha.
    #[test]
    fn every_lesson_in_the_lectionary_is_known() {
        const APOCRYPHA: &[&str] = &["JDT", "WIS", "SIR", "BAR", "1MA", "2ES"];
        use crate::calendar::{Date, Day, Lessons, Readings};
        let mut wrong = std::collections::BTreeSet::new();
        let mut date = Date::new(2026, 11, 29).unwrap();
        let end = date.add_days(366 * 2);
        while date < end {
            let day = Day::of(date);
            let a = day.appointed();
            let all: Vec<&Readings> = match &a.lessons {
                Lessons::ForTheDay(r) => vec![r],
                Lessons::ForEachOffice { morning, evening } => vec![morning, evening],
            };
            for r in all {
                for l in [&r.first, &r.second, &r.gospel].into_iter().flatten() {
                    for c in std::iter::once(&l.citation).chain(&l.or) {
                        let Some(passage) = cite(c).and_then(|c| c.passage) else {
                            wrong.insert(format!("{c}: can't be read"));
                            continue;
                        };
                        if let Err(e) = Rv.text(&passage) {
                            wrong.insert(format!("{c}: {e}"));
                        }
                        let apocrypha = APOCRYPHA.contains(&passage.book);
                        match Asv.text(&passage) {
                            Err(e) if !apocrypha => wrong.insert(format!("{c}: {e}")),
                            Ok(_) if apocrypha => wrong.insert(format!("{c}: in the ASV")),
                            _ => false,
                        };
                    }
                }
            }
            date = date.add_days(1);
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
