//! A lesson's verses, from the lectionary's citation: `"Isa 62:6–7, 10–12"`,
//! `"John 7:53–8:11"`, `"Gen 14:(1–7)8–24"`, `"Luke (1:1–4); 3:1–14"`.

/// A verse: its chapter and number.
pub type Verse = (u32, u32);

/// The verses of a lesson, in a book.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    /// The book's USFM code: `"ISA"`.
    pub book: &'static str,
    pub spans: Vec<Span>,
}

/// A run of verses, both ends included. Part of a verse ("4b", "33a") is
/// read as the whole verse: a translation's verses can't be cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub from: Verse,
    pub to: Verse,
    /// In parentheses: verses that may be left out. They're read.
    pub optional: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Num(u32),
    /// The part of a verse: `a` or `b`.
    Part,
    Colon,
    Dash,
    /// `,` or `;`: the chapter carries over either way.
    Sep,
    Open,
    Close,
}

fn tokens(s: &str) -> Option<Vec<Token>> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(match c {
            '0'..='9' => {
                let mut n = c.to_digit(10)?;
                while let Some(d) = chars.peek().and_then(|d| d.to_digit(10)) {
                    n = n * 10 + d;
                    chars.next();
                }
                Token::Num(n)
            }
            'a' | 'b' => Token::Part,
            ':' => Token::Colon,
            '–' | '-' => Token::Dash,
            ',' | ';' => Token::Sep,
            '(' => Token::Open,
            ')' => Token::Close,
            c if c.is_whitespace() => continue,
            _ => return None,
        });
    }
    Some(out)
}

/// The spans of `spec`, the citation after its book: `"25:1–9"`, or
/// `"17–25"` in a book of one chapter. `None` if it can't be read.
pub(super) fn spans(spec: &str, one_chapter: bool) -> Option<Vec<Span>> {
    let tokens = tokens(spec)?;
    let mut t = tokens.iter().copied().peekable();
    let mut chapter = one_chapter.then_some(1);
    let mut optional = false;
    let mut out = Vec::new();
    while let Some(&tok) = t.peek() {
        match tok {
            Token::Open => optional = true,
            Token::Close => optional = false,
            Token::Sep => {}
            Token::Num(n) => {
                // A chapter for the verses in parentheses after it:
                // "14:(1–7)8–24".
                let mut ahead = t.clone();
                ahead.next();
                if ahead.next() == Some(Token::Colon) && ahead.peek() == Some(&Token::Open) {
                    chapter = Some(n);
                    t = ahead;
                    continue;
                }
                let from = verse(&mut t, &mut chapter)?;
                let to = if t.next_if_eq(&Token::Dash).is_some() {
                    verse(&mut t, &mut chapter)?
                } else {
                    from
                };
                if to < from {
                    return None;
                }
                out.push(Span { from, to, optional });
                continue;
            }
            _ => return None,
        }
        t.next();
    }
    (!out.is_empty() && !optional).then_some(out)
}

/// A verse, `N` or `C:N`, and its part, if any. A chapter becomes the
/// current one.
fn verse(
    t: &mut std::iter::Peekable<impl Iterator<Item = Token>>,
    chapter: &mut Option<u32>,
) -> Option<Verse> {
    let Some(Token::Num(n)) = t.next() else {
        return None;
    };
    let v = if t.next_if_eq(&Token::Colon).is_some() {
        let Some(Token::Num(v)) = t.next() else {
            return None;
        };
        *chapter = Some(n);
        (n, v)
    } else {
        ((*chapter)?, n)
    };
    t.next_if_eq(&Token::Part);
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(from: Verse, to: Verse) -> Span {
        Span {
            from,
            to,
            optional: false,
        }
    }

    fn o(from: Verse, to: Verse) -> Span {
        Span {
            from,
            to,
            optional: true,
        }
    }

    #[test]
    fn reads_the_lectionary_forms() {
        let cases: &[(&str, bool, Vec<Span>)] = &[
            ("25:1–9", false, vec![s((25, 1), (25, 9))]),
            ("7:53–8:11", false, vec![s((7, 53), (8, 11))]),
            (
                "11:16–17, 24–29",
                false,
                vec![s((11, 16), (11, 17)), s((11, 24), (11, 29))],
            ),
            ("3:4b–11", false, vec![s((3, 4), (3, 11))]),
            ("22:15-22", false, vec![s((22, 15), (22, 22))]),
            (
                "9:1–15(16–25)",
                false,
                vec![s((9, 1), (9, 15)), o((9, 16), (9, 25))],
            ),
            (
                "14:(1–7)8–24",
                false,
                vec![o((14, 1), (14, 7)), s((14, 8), (14, 24))],
            ),
            ("17–25", true, vec![s((1, 17), (1, 25))]),
            (
                "4:1–5; 5:2–4",
                false,
                vec![s((4, 1), (4, 5)), s((5, 2), (5, 4))],
            ),
            (
                "5:22–6:4, 10–21",
                false,
                vec![s((5, 22), (6, 4)), s((6, 10), (6, 21))],
            ),
            (
                "(1:1–4); 3:1–14",
                false,
                vec![o((1, 1), (1, 4)), s((3, 1), (3, 14))],
            ),
            (
                "(3:18–4:1)2–18",
                false,
                vec![o((3, 18), (4, 1)), s((4, 2), (4, 18))],
            ),
            (
                "1:39–48a(48b–56)",
                false,
                vec![s((1, 39), (1, 48)), o((1, 48), (1, 56))],
            ),
            (
                "5:1–6:1,7",
                false,
                vec![s((5, 1), (6, 1)), s((6, 7), (6, 7))],
            ),
            (
                "29:1;\u{a0}31:1–23",
                false,
                vec![s((29, 1), (29, 1)), s((31, 1), (31, 23))],
            ),
            (
                "1:1-5,13–2:8",
                false,
                vec![s((1, 1), (1, 5)), s((1, 13), (2, 8))],
            ),
        ];
        for (spec, one, want) in cases {
            assert_eq!(spans(spec, *one).as_ref(), Some(want), "{spec}");
        }
    }

    #[test]
    fn refuses_what_it_cant_read() {
        for spec in ["", "25", "25:9–1", "25:1–9 or 10", "(25:1–9"] {
            assert_eq!(spans(spec, false), None, "{spec}");
        }
    }
}
