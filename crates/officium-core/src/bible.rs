//! The books of the Bible as the office lectionary cites them: their names,
//! and how a reader announces them.

/// A book: the lectionary's abbreviations, its name, and the words after
/// "A Reading from".
struct Book {
    abbrevs: &'static [&'static str],
    name: &'static str,
    from: &'static str,
}

const fn b(abbrevs: &'static [&'static str], name: &'static str, from: &'static str) -> Book {
    Book {
        abbrevs,
        name,
        from,
    }
}

const BOOKS: &[Book] = &[
    b(&["Gen"], "Genesis", "the Book of Genesis"),
    b(&["Exod"], "Exodus", "the Book of Exodus"),
    b(&["Lev"], "Leviticus", "the Book of Leviticus"),
    b(&["Num"], "Numbers", "the Book of Numbers"),
    b(&["Deut"], "Deuteronomy", "the Book of Deuteronomy"),
    b(&["Josh"], "Joshua", "the Book of Joshua"),
    b(&["Judg"], "Judges", "the Book of Judges"),
    b(&["Ruth"], "Ruth", "the Book of Ruth"),
    b(&["1 Sam"], "1 Samuel", "the First Book of Samuel"),
    b(&["2 Sam"], "2 Samuel", "the Second Book of Samuel"),
    b(
        &["1 Kgs", "1 Kings"],
        "1 Kings",
        "the First Book of the Kings",
    ),
    b(
        &["2 Kgs", "2 Kings"],
        "2 Kings",
        "the Second Book of the Kings",
    ),
    b(
        &["1 Chr"],
        "1 Chronicles",
        "the First Book of the Chronicles",
    ),
    b(
        &["2 Chr"],
        "2 Chronicles",
        "the Second Book of the Chronicles",
    ),
    b(&["Ezra"], "Ezra", "the Book of Ezra"),
    b(&["Neh"], "Nehemiah", "the Book of Nehemiah"),
    b(&["Esth"], "Esther", "the Book of Esther"),
    b(&["Job"], "Job", "the Book of Job"),
    b(&["Prov"], "Proverbs", "the Book of Proverbs"),
    b(&["Eccles"], "Ecclesiastes", "the Book of Ecclesiastes"),
    b(&["Song"], "Song of Songs", "the Song of Songs"),
    b(&["Isa"], "Isaiah", "the Book of Isaiah"),
    b(&["Jer"], "Jeremiah", "the Book of Jeremiah"),
    b(&["Lam"], "Lamentations", "the Book of Lamentations"),
    b(&["Ezek"], "Ezekiel", "the Book of Ezekiel"),
    b(&["Dan"], "Daniel", "the Book of Daniel"),
    b(&["Hos"], "Hosea", "the Book of Hosea"),
    b(&["Joel"], "Joel", "the Book of Joel"),
    b(&["Amos"], "Amos", "the Book of Amos"),
    b(&["Obad"], "Obadiah", "the Book of Obadiah"),
    b(&["Jonah"], "Jonah", "the Book of Jonah"),
    b(&["Mic"], "Micah", "the Book of Micah"),
    b(&["Nah"], "Nahum", "the Book of Nahum"),
    b(&["Hab"], "Habakkuk", "the Book of Habakkuk"),
    b(&["Zeph"], "Zephaniah", "the Book of Zephaniah"),
    b(&["Hag"], "Haggai", "the Book of Haggai"),
    b(&["Zech"], "Zechariah", "the Book of Zechariah"),
    b(&["Mal"], "Malachi", "the Book of Malachi"),
    // The Apocrypha the lectionary reads.
    b(&["Jdt"], "Judith", "the Book of Judith"),
    b(&["Wis"], "Wisdom", "the Wisdom of Solomon"),
    b(&["Sir"], "Ecclesiasticus", "Ecclesiasticus"),
    b(&["Bar", "Baruch"], "Baruch", "the Book of Baruch"),
    b(
        &["1 Macc"],
        "1 Maccabees",
        "the First Book of the Maccabees",
    ),
    b(&["2 Esd"], "2 Esdras", "the Second Book of Esdras"),
    // The New Testament.
    b(&["Matt"], "Matthew", "the Gospel according to Matthew"),
    b(&["Mark"], "Mark", "the Gospel according to Mark"),
    b(&["Luke"], "Luke", "the Gospel according to Luke"),
    b(&["John"], "John", "the Gospel according to John"),
    b(&["Acts"], "Acts", "the Acts of the Apostles"),
    b(&["Rom"], "Romans", "the Letter of Paul to the Romans"),
    b(
        &["1 Cor"],
        "1 Corinthians",
        "the First Letter of Paul to the Corinthians",
    ),
    b(
        &["2 Cor"],
        "2 Corinthians",
        "the Second Letter of Paul to the Corinthians",
    ),
    b(&["Gal"], "Galatians", "the Letter of Paul to the Galatians"),
    b(&["Eph"], "Ephesians", "the Letter of Paul to the Ephesians"),
    b(
        &["Phil"],
        "Philippians",
        "the Letter of Paul to the Philippians",
    ),
    b(
        &["Col"],
        "Colossians",
        "the Letter of Paul to the Colossians",
    ),
    b(
        &["1 Thess"],
        "1 Thessalonians",
        "the First Letter of Paul to the Thessalonians",
    ),
    b(
        &["2 Thess"],
        "2 Thessalonians",
        "the Second Letter of Paul to the Thessalonians",
    ),
    b(
        &["1 Tim"],
        "1 Timothy",
        "the First Letter of Paul to Timothy",
    ),
    b(
        &["2 Tim"],
        "2 Timothy",
        "the Second Letter of Paul to Timothy",
    ),
    b(&["Titus"], "Titus", "the Letter of Paul to Titus"),
    b(&["Phlm"], "Philemon", "the Letter of Paul to Philemon"),
    b(&["Heb"], "Hebrews", "the Letter to the Hebrews"),
    b(&["Jas", "James"], "James", "the Letter of James"),
    b(&["1 Pet"], "1 Peter", "the First Letter of Peter"),
    b(&["2 Pet"], "2 Peter", "the Second Letter of Peter"),
    b(&["1 John"], "1 John", "the First Letter of John"),
    b(&["2 John"], "2 John", "the Second Letter of John"),
    b(&["3 John"], "3 John", "the Third Letter of John"),
    b(&["Jude"], "Jude", "the Letter of Jude"),
    b(&["Rev"], "Revelation", "the Revelation to John"),
];

/// A lesson as the lectionary cites it, read out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Citation {
    /// `"Isaiah 25:1–9"`.
    pub full: String,
    /// `"the Book of Isaiah"`.
    pub from: String,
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
            Some(Citation {
                full: format!("{}{rest}", b.name),
                from: b.from.to_owned(),
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(cite("Tobit 1:1").is_none());
    }

    #[test]
    fn every_lesson_in_the_lectionary_is_known() {
        use crate::calendar::{Date, Day, Lessons, Readings};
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
                        assert!(cite(c).is_some(), "{date}: {c}");
                    }
                }
            }
            date = date.add_days(1);
        }
    }
}
