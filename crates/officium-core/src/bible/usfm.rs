//! A book in the USFM the importer writes (`cargo xtask import rv`): `\c`,
//! `\v`, and the markers that set the text out: `\p` and `\m` a paragraph,
//! `\q1` and `\q2` a line of poetry, `\b` a break between stanzas.

use super::passage::{Span, Verse};
use super::runs::{Form, Line, Paragraph};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Break {
    Paragraph,
    Line,
    Stanza,
}

#[derive(Debug)]
enum Piece {
    Break(Break),
    Text(String),
}

#[derive(Debug)]
struct VerseText {
    /// The verses it holds: one, or a few printed as one (`\v 15-16`).
    from: Verse,
    to: Verse,
    /// Whether it starts in poetry.
    poetry: bool,
    pieces: Vec<Piece>,
}

/// A book's verses, in order.
#[derive(Debug)]
pub struct Book {
    verses: Vec<VerseText>,
}

impl Book {
    pub fn parse(usfm: &str) -> Book {
        let mut verses: Vec<VerseText> = Vec::new();
        let mut chapter = 0;
        let mut poetry = false;
        // Breaks before the first verse after them.
        let mut pending: Vec<Piece> = Vec::new();
        for line in usfm.lines() {
            let (marker, text) = match line.strip_prefix('\\') {
                Some(l) => l.split_once(' ').unwrap_or((l, "")),
                None => ("", line),
            };
            let brk = match marker {
                "c" => {
                    chapter = text.trim().parse().unwrap_or(chapter);
                    continue;
                }
                "p" | "m" => {
                    poetry = false;
                    Some(Break::Paragraph)
                }
                "q1" | "q2" => {
                    poetry = true;
                    Some(Break::Line)
                }
                "b" => Some(Break::Stanza),
                _ => None,
            };
            if let Some(b) = brk {
                pending.push(Piece::Break(b));
            }
            let (pieces, text) = if marker == "v" {
                let (n, text) = text.split_once(' ').unwrap_or((text, ""));
                let (a, b) = n.split_once('-').unwrap_or((n, n));
                let (Ok(a), Ok(b)) = (a.parse(), b.parse()) else {
                    continue;
                };
                verses.push(VerseText {
                    from: (chapter, a),
                    to: (chapter, b),
                    poetry,
                    pieces: Vec::new(),
                });
                (&mut verses.last_mut().unwrap().pieces, text)
            } else if matches!(marker, "" | "p" | "m" | "q1" | "q2" | "b" | "nb") {
                match verses.last_mut() {
                    Some(v) if !text.is_empty() => (&mut v.pieces, text),
                    _ => continue,
                }
            } else {
                continue;
            };
            pieces.append(&mut pending);
            let text = text.trim();
            if !text.is_empty() {
                pieces.push(Piece::Text(text.to_owned()));
            }
        }
        Book { verses }
    }

    /// Where `v` is: the index of the verse that holds it.
    fn find(&self, v: Verse) -> Option<usize> {
        self.verses.iter().position(|t| t.from <= v && v <= t.to)
    }

    /// Where a span ending at `v` ends: at `v`, or at the end of its
    /// chapter, where the lectionary numbers more verses than the
    /// translation (3 John 1–15: the RV's 3 John ends at 14).
    fn find_end(&self, v: Verse) -> Option<usize> {
        self.find(v).or_else(|| {
            let last = self.verses.iter().rposition(|t| t.from.0 == v.0)?;
            (self.verses[last].to.1 < v.1).then_some(last)
        })
    }

    /// The text of `spans`, in order, each verse once; a gap between them
    /// starts a new paragraph. `None` if a verse isn't in the book.
    pub fn text(&self, spans: &[Span]) -> Option<Vec<Paragraph>> {
        let mut indices: Vec<usize> = Vec::new();
        for s in spans {
            let (a, b) = (self.find(s.from)?, self.find_end(s.to)?);
            for i in a..=b {
                if !indices.contains(&i) {
                    indices.push(i);
                }
            }
        }
        let mut out = Text::default();
        let mut prev: Option<usize> = None;
        for i in indices {
            let verse = &self.verses[i];
            if prev.is_none_or(|p| p + 1 != i) {
                out.open(verse.poetry);
            }
            // Its number, before its first words: with its chapter where
            // the lesson goes on into a new one.
            let (from, to) = (verse.from, verse.to);
            let mut number = Some(match (prev.map(|p| self.verses[p].to.0), from == to) {
                (Some(c), true) if c != from.0 => format!("{}:{}", from.0, from.1),
                (Some(c), false) if c != from.0 => format!("{}:{}-{}", from.0, from.1, to.1),
                (_, true) => from.1.to_string(),
                (_, false) => format!("{}-{}", from.1, to.1),
            });
            prev = Some(i);
            for piece in &verse.pieces {
                match piece {
                    Piece::Break(Break::Paragraph) => out.open(false),
                    Piece::Break(Break::Line) => out.line(),
                    Piece::Break(Break::Stanza) => out.open(true),
                    Piece::Text(t) => {
                        if let Some(n) = number.take() {
                            out.line_mut(verse.poetry).verse(&n);
                        }
                        out.line_mut(verse.poetry).push(t, false);
                    }
                }
            }
        }
        Some(out.done())
    }
}

/// A lesson's paragraphs as they're made.
#[derive(Default)]
struct Text {
    paragraphs: Vec<Paragraph>,
}

fn form(poetry: bool) -> Form {
    if poetry { Form::Poetry } else { Form::Prose }
}

impl Text {
    /// Starts a paragraph, unless the last one has nothing in it yet.
    fn open(&mut self, poetry: bool) {
        match self.paragraphs.last_mut() {
            Some(p) if p.lines.iter().all(Line::is_empty) => p.form = form(poetry),
            _ => self.paragraphs.push(Paragraph {
                form: form(poetry),
                lines: vec![Line::default()],
            }),
        }
    }

    /// Starts a line of poetry: in the paragraph of poetry, or a new one.
    fn line(&mut self) {
        match self.paragraphs.last_mut() {
            Some(p) if p.form == Form::Poetry => {
                if p.lines.last().is_some_and(|l| !l.is_empty()) {
                    p.lines.push(Line::default());
                }
            }
            _ => self.open(true),
        }
    }

    /// The line being made, after a space if it has words.
    fn line_mut(&mut self, poetry: bool) -> &mut Line {
        if self.paragraphs.is_empty() {
            self.open(poetry);
        }
        let p = self.paragraphs.last_mut().unwrap();
        let line = p.lines.last_mut().unwrap();
        line.push(" ", false);
        line
    }

    fn done(mut self) -> Vec<Paragraph> {
        for p in &mut self.paragraphs {
            p.lines.iter_mut().for_each(Line::trim_end);
            p.lines.retain(|l| !l.is_empty());
        }
        self.paragraphs.retain(|p| !p.lines.is_empty());
        self.paragraphs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::runs::marked;

    const BOOK: &str = "\\id TST
\\h Test
\\c 1
\\p
\\v 1 One.
\\v 2 Two,
and more.
\\p
\\v 3 Three.
\\q1
\\v 4 Four,
\\q1 four again.
\\q1
\\v 5-6 Five and six.
\\b
\\q1
\\v 7 Seven.
\\c 2
\\p
\\v 1 Two one.
";

    fn span(from: Verse, to: Verse) -> Span {
        Span {
            from,
            to,
            optional: false,
        }
    }

    fn prose(s: &str) -> (Form, Vec<String>) {
        (Form::Prose, vec![s.into()])
    }

    fn poetry(lines: &[&str]) -> (Form, Vec<String>) {
        (Form::Poetry, lines.iter().map(|&l| l.into()).collect())
    }

    fn text(b: &Book, spans: &[Span]) -> Option<Vec<(Form, Vec<String>)>> {
        b.text(spans).map(|p| marked(&p))
    }

    /// Verse numbers before each verse's words: a bridged verse's both, and
    /// a new chapter's with the chapter.
    #[test]
    fn paragraphs_and_poetry() {
        let b = Book::parse(BOOK);
        assert_eq!(
            text(&b, &[span((1, 1), (2, 1))]).unwrap(),
            vec![
                prose("[1]One. [2]Two, and more."),
                prose("[3]Three."),
                poetry(&["[4]Four,", "four again.", "[5-6]Five and six."]),
                poetry(&["[7]Seven."]),
                prose("[2:1]Two one."),
            ]
        );
    }

    #[test]
    fn a_gap_starts_a_paragraph() {
        let b = Book::parse(BOOK);
        assert_eq!(
            text(&b, &[span((1, 1), (1, 1)), span((1, 3), (1, 3))]).unwrap(),
            vec![prose("[1]One."), prose("[3]Three.")]
        );
        // Mid-poem, a lesson starts with poetry; a verse read twice is
        // printed once; part of a bridged verse is all of it.
        assert_eq!(
            text(&b, &[span((1, 4), (1, 5)), span((1, 4), (1, 6))]).unwrap(),
            vec![poetry(&["[4]Four,", "four again.", "[5-6]Five and six."])]
        );
        // A span past the end of its chapter ends with the chapter.
        assert_eq!(
            text(&b, &[span((1, 7), (1, 9))]).unwrap(),
            vec![poetry(&["[7]Seven."])]
        );
        // A gap into the next chapter: the chapter too.
        assert_eq!(
            text(&b, &[span((1, 3), (1, 3)), span((2, 1), (2, 1))]).unwrap(),
            vec![prose("[3]Three."), prose("[2:1]Two one.")]
        );
        assert_eq!(b.text(&[span((1, 8), (1, 9))]), None);
        assert_eq!(b.text(&[span((3, 1), (3, 2))]), None);
    }
}
