//! Text as tokens for comparing: words, each mark of punctuation, the
//! asterisk, and `¶` for a line break. Quotes, dashes and spaces are
//! normalized, so only what a reader would see differs.

use crate::markup::{ITALIC, Line, ROMAN};

pub const BREAK: &str = "¶";

/// A token and where it came from: one of our texts' places (`Psalm 2:7`),
/// or a witness's printed page.
#[derive(Clone, Debug)]
pub struct Tok {
    pub s: String,
    pub at: String,
}

/// Normalizes the characters that print alike.
pub fn normalize(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '‘' | '’' | 'ʼ' | '`' => '\'',
            '“' | '”' => '"',
            '–' | '\u{2011}' | '\u{2010}' => '-',
            '\u{a0}' | '\u{2009}' | '\u{200a}' | crate::markup::INDENT => ' ',
            c => c,
        })
        .collect()
}

/// The words and marks of a line.
pub fn words(s: &str) -> Vec<String> {
    words_at(s).into_iter().map(|(_, w)| w).collect()
}

/// The words and marks of a line, each with its byte offset in `s`.
pub fn words_at(s: &str) -> Vec<(usize, String)> {
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let norm: Vec<char> = chars
        .iter()
        .map(|(_, c)| normalize(&c.to_string()).chars().next().unwrap_or(' '))
        .collect();
    let mut out = Vec::new();
    let mut word: Option<(usize, String)> = None;
    let wordy = |c: char| c.is_alphanumeric();
    let mut i = 0;
    while i < norm.len() {
        let c = norm[i];
        let joins = (c == '\'' || c == '-')
            && i > 0
            && wordy(norm[i - 1])
            && norm.get(i + 1).is_some_and(|n| wordy(*n));
        if wordy(c) || joins {
            word.get_or_insert_with(|| (chars[i].0, String::new()))
                .1
                .push(c);
            i += 1;
            continue;
        }
        out.extend(word.take());
        if c == '-' && norm.get(i + 1) == Some(&'-') {
            out.push((chars[i].0, "—".to_owned()));
            i += 2;
            continue;
        }
        if !c.is_whitespace() {
            out.push((chars[i].0, c.to_string()));
        }
        i += 1;
    }
    out.extend(word);
    out
}

/// Builds a stream of tokens.
#[derive(Default)]
pub struct Stream {
    pub toks: Vec<Tok>,
}

impl Stream {
    pub fn push(&mut self, text: &str, at: &str) {
        for w in words(text) {
            self.toks.push(Tok {
                s: w,
                at: at.to_owned(),
            });
        }
    }

    /// A line break, unless the stream is empty or just had one.
    pub fn brk(&mut self, at: &str) {
        if self.toks.last().is_some_and(|t| t.s != BREAK) {
            self.toks.push(Tok {
                s: BREAK.into(),
                at: at.to_owned(),
            });
        }
    }

    /// A witness's lines. `breaks`: keep line breaks. `italics`: keep what's
    /// in italics; otherwise only an italic "Amen." is kept.
    pub fn lines(lines: &[Line], breaks: bool, italics: bool) -> Stream {
        let mut s = Stream::default();
        for l in lines {
            let at = l.page.map(|p| format!("p. {p}")).unwrap_or_default();
            let text = if italics {
                l.text.replace([ITALIC, ROMAN], "")
            } else {
                roman(&l.text)
            };
            s.push(&text, &at);
            if breaks {
                s.brk(&at);
            }
        }
        if s.toks.last().is_some_and(|t| t.s == BREAK) {
            s.toks.pop();
        }
        s
    }
}

/// The text without its italics, but for "Amen.", which is the people's.
fn roman(s: &str) -> String {
    let mut out = String::new();
    let mut italic = String::new();
    let mut in_italic = false;
    for c in s.chars() {
        match c {
            ITALIC => in_italic = true,
            ROMAN => {
                in_italic = false;
                // Wikisource italicizes "Amen" alone, at times.
                match italic.trim() {
                    "Amen." => out.push_str(" Amen."),
                    "Amen" => out.push_str(" Amen"),
                    // The Eucharistic Prayers' great Amen.
                    "AMEN." => out.push_str(" AMEN."),
                    "AMEN" => out.push_str(" AMEN"),
                    _ => {}
                }
                italic.clear();
            }
            c if in_italic => italic.push(c),
            c => out.push(c),
        }
    }
    out
}

/// Joins tokens for reading.
pub fn join(toks: &[&str]) -> String {
    let mut out = String::new();
    for t in toks {
        let tight = matches!(*t, "," | "." | ";" | ":" | "!" | "?" | ")" | "'");
        if !out.is_empty() && !tight && !out.ends_with('(') {
            out.push(' ');
        }
        out.push_str(t);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_marks() {
        assert_eq!(
            words("“Let us break their yoke,” they say; *"),
            [
                "\"", "Let", "us", "break", "their", "yoke", ",", "\"", "they", "say", ";", "*"
            ]
        );
        assert_eq!(
            words("loving‑kindness of God's -- it"),
            ["loving-kindness", "of", "God's", "—", "it"]
        );
    }

    #[test]
    fn italics_left_out_but_amen() {
        assert_eq!(
            roman("for ever. \u{2}Amen.\u{3} \u{2}Preface\u{3}"),
            "for ever.  Amen. "
        );
        assert_eq!(roman("for ever. \u{2}AMEN.\u{3}"), "for ever.  AMEN.");
    }
}
