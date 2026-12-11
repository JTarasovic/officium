//! A passage's `content`, as API.bible gives it in JSON (USJ-like: `para`
//! tags of a USFM style, holding text, `verse` and `char` tags), as the
//! paragraphs of a lesson: prose a paragraph each, poetry a line each,
//! headings as given. The text is kept as it's returned (the terms, §4.1):
//! its verse numbers, its headings, the Divine Name as it's spelled; only
//! its spaces are collapsed, for the layout.

use serde_json::Value;

use crate::bible::{Form, Line, Paragraph};

/// What a paragraph's USFM style makes of it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Prose,
    /// Prose that carries on the paragraph before it: `nb`.
    Carry,
    /// A line of poetry: `q1`, `q2`, `qm`…
    Line,
    /// A break between stanzas: `b`.
    Break,
    /// A heading in the text: `s1`, `ms`, `d`…
    Heading,
    /// Titles, references and the like, left out.
    Skip,
}

fn kind(style: &str) -> Kind {
    let level = style.trim_end_matches(|c: char| c.is_ascii_digit());
    match style {
        "b" => Kind::Break,
        "nb" => Kind::Carry,
        s if s.starts_with('q') && !matches!(s, "qa" | "qd") => Kind::Line,
        "m" | "mi" => Kind::Prose,
        _ if matches!(level, "s" | "ms" | "d") => Kind::Heading,
        s if s.starts_with(['s', 'm', 'd', 'r']) => Kind::Skip,
        "cl" | "cd" => Kind::Skip,
        _ => Kind::Prose,
    }
}

/// The paragraphs of `content`. `chapter`: the chapter of the verse before,
/// carried from one passage of a lesson to the next, so a verse in a new
/// one is numbered with it.
pub(super) fn paragraphs(content: &Value, chapter: &mut Option<u32>) -> Vec<Paragraph> {
    let mut out: Vec<Paragraph> = Vec::new();
    // Whether the next line of poetry starts a stanza.
    let mut stanza = true;
    for para in content.as_array().into_iter().flatten() {
        if para["name"] != "para" {
            continue;
        }
        let k = kind(para["attrs"]["style"].as_str().unwrap_or("p"));
        if k == Kind::Break {
            stanza = true;
            continue;
        }
        if k == Kind::Skip {
            continue;
        }
        let mut line = Line::default();
        collect(para, &mut line, chapter);
        line.trim_end();
        if line.is_empty() {
            continue;
        }
        match (k, out.last_mut()) {
            (Kind::Line, Some(p)) if p.form == Form::Poetry && !stanza => p.lines.push(line),
            (Kind::Carry, Some(p)) if p.form == Form::Prose => {
                let last = p.lines.last_mut().expect("a paragraph has a line");
                last.append(line);
            }
            _ => out.push(Paragraph {
                form: match k {
                    Kind::Line => Form::Poetry,
                    Kind::Heading => Form::Heading,
                    _ => Form::Prose,
                },
                lines: vec![line],
            }),
        }
        stanza = k != Kind::Line;
    }
    out
}

/// How many verses `content` holds: those its text is marked with, a verse
/// printed with others (`verseOrgIds`) counted as each of them.
pub(super) fn verses(content: &Value) -> u32 {
    fn mark<'a>(node: &'a Value, ids: &mut std::collections::BTreeSet<&'a str>) {
        let attrs = &node["attrs"];
        match attrs["verseOrgIds"].as_array() {
            Some(org) => ids.extend(org.iter().filter_map(Value::as_str)),
            None => ids.extend(attrs["verseId"].as_str()),
        }
        for item in node["items"].as_array().into_iter().flatten() {
            mark(item, ids);
        }
    }
    let mut ids = std::collections::BTreeSet::new();
    for para in content.as_array().into_iter().flatten() {
        mark(para, &mut ids);
    }
    ids.len() as u32
}

/// A node's text, in runs: its words, its verse numbers, the Divine Name
/// (`nd`); notes left out.
fn collect(node: &Value, line: &mut Line, chapter: &mut Option<u32>) {
    for item in node["items"].as_array().into_iter().flatten() {
        if item["type"] == "text" {
            line.push(item["text"].as_str().unwrap_or(""), false);
            continue;
        }
        match item["name"].as_str() {
            Some("note") => {}
            Some("verse") => {
                let mut number = String::new();
                words(item, &mut number);
                if number.trim().is_empty() {
                    number = item["attrs"]["number"].as_str().unwrap_or("").into();
                }
                let number = number.trim();
                if number.is_empty() {
                    continue;
                }
                // "JHN 8:1": the chapter, for a verse in a new one.
                let at = item["attrs"]["sid"]
                    .as_str()
                    .and_then(|s| s.split_once(' '))
                    .and_then(|(_, cv)| cv.split_once(':'))
                    .and_then(|(c, _)| c.parse().ok());
                match (*chapter, at) {
                    (Some(was), Some(c)) if was != c => line.verse(&format!("{c}:{number}")),
                    _ => line.verse(number),
                }
                if at.is_some() {
                    *chapter = at;
                }
            }
            Some("char") if item["attrs"]["style"] == "nd" => {
                let mut name = String::new();
                words(item, &mut name);
                line.push(&name, true);
            }
            _ => collect(item, line, chapter),
        }
    }
}

/// A node's words, notes left out.
fn words(node: &Value, out: &mut String) {
    for item in node["items"].as_array().into_iter().flatten() {
        if item["type"] == "text" {
            out.push_str(item["text"].as_str().unwrap_or(""));
        } else if item["name"] != "note" {
            words(item, out);
        }
    }
}
