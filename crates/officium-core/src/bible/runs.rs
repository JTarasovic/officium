//! A lesson's text as it's printed: paragraphs of lines, each line runs of
//! words, the Divine Name and verse numbers, so the typesetting can set
//! each as it should be without the text being changed.

use serde::{Deserialize, Serialize};

/// A paragraph of a lesson: prose, one line; poetry, a line each; or a
/// heading in the text, one line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paragraph {
    pub form: Form,
    pub lines: Vec<Line>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Prose,
    Poetry,
    Heading,
}

/// A line, in runs: `{"text": …}`, `{"name": …}` or `{"verse": …}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Line(pub Vec<Run>);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Run {
    /// Words, as given.
    Text(String),
    /// The Divine Name, as given ("Lord"): set in small capitals.
    Name(String),
    /// A verse's number: `3`, `15-16` for verses printed as one, or `8:1`
    /// where a lesson goes on into a new chapter. Set as a small
    /// superscript.
    Verse(String),
}

impl Line {
    /// Adds `text`, as words or the Divine Name (`name`), its spaces
    /// collapsed to one: none at the line's start, and none after a verse
    /// number, which is set against its verse.
    pub fn push(&mut self, text: &str, name: bool) {
        for c in text.chars() {
            let last = self.0.last_mut();
            // A space is the words', never the Divine Name's or a number's.
            if c.is_whitespace() {
                match last {
                    Some(Run::Text(t)) if !t.ends_with(' ') => t.push(' '),
                    Some(Run::Name(_)) => self.0.push(Run::Text(" ".into())),
                    _ => {}
                }
                continue;
            }
            match (last, name) {
                (Some(Run::Text(t)), false) | (Some(Run::Name(t)), true) => t.push(c),
                _ => self.0.push(if name {
                    Run::Name(c.into())
                } else {
                    Run::Text(c.into())
                }),
            }
        }
    }

    /// Adds a verse number, after a space if the line has words.
    pub fn verse(&mut self, number: &str) {
        self.push(" ", false);
        self.0.push(Run::Verse(number.trim().to_owned()));
    }

    /// Adds `other`'s runs, after a space.
    pub fn append(&mut self, other: Line) {
        self.push(" ", false);
        for r in other.0 {
            match r {
                Run::Text(t) => self.push(&t, false),
                Run::Name(t) => self.push(&t, true),
                Run::Verse(v) => self.0.push(Run::Verse(v)),
            }
        }
    }

    /// Without the space it may end with.
    pub fn trim_end(&mut self) {
        if let Some(Run::Text(t)) = self.0.last_mut() {
            t.truncate(t.trim_end().len());
            if t.is_empty() {
                self.0.pop();
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Its words, without the verse numbers.
    pub fn words(&self) -> String {
        self.0
            .iter()
            .filter_map(|r| match r {
                Run::Text(t) | Run::Name(t) => Some(t.as_str()),
                Run::Verse(_) => None,
            })
            .collect()
    }

    /// As a test writes it: a verse number in brackets, `[3]`, the Divine
    /// Name in braces, `{Lord}`.
    #[cfg(test)]
    pub fn marked(&self) -> String {
        self.0
            .iter()
            .map(|r| match r {
                Run::Text(t) => t.clone(),
                Run::Name(t) => format!("{{{t}}}"),
                Run::Verse(v) => format!("[{v}]"),
            })
            .collect()
    }
}

/// Paragraphs as a test writes them: each a form and its lines, marked.
#[cfg(test)]
pub fn marked(paragraphs: &[Paragraph]) -> Vec<(Form, Vec<String>)> {
    paragraphs
        .iter()
        .map(|p| (p.form, p.lines.iter().map(Line::marked).collect()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaces_are_collapsed_and_runs_joined() {
        let mut l = Line::default();
        l.push("  The ", false);
        l.push("Lord", true);
        l.push("  said, ", false);
        l.verse("2");
        l.push(" Hear.  ", false);
        l.trim_end();
        assert_eq!(l.marked(), "The {Lord} said, [2]Hear.");
        assert_eq!(l.words(), "The Lord said, Hear.");
        let mut first = Line::default();
        first.verse("1");
        first.push("One.", false);
        first.append(l);
        assert_eq!(first.marked(), "[1]One. The {Lord} said, [2]Hear.");
        assert_eq!(
            serde_json::to_string(&first.0[..2]).unwrap(),
            r#"[{"verse":"1"},{"text":"One. The "}]"#
        );
    }
}
