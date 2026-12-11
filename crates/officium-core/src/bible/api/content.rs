//! A passage's `content`, as API.bible gives it in JSON (USJ-like: `para`
//! tags of a USFM style, holding text and `char` tags), as the paragraphs
//! of a lesson: prose a paragraph each, poetry a line each.

use serde_json::Value;

use crate::bible::Paragraph;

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
    /// Headings and the like, left out.
    Skip,
}

fn kind(style: &str) -> Kind {
    match style {
        "b" => Kind::Break,
        "nb" => Kind::Carry,
        s if s.starts_with('q') && !matches!(s, "qa" | "qd") => Kind::Line,
        "m" | "mi" => Kind::Prose,
        s if s.starts_with(['s', 'm', 'd', 'r']) => Kind::Skip,
        "cl" | "cd" => Kind::Skip,
        _ => Kind::Prose,
    }
}

pub(super) fn paragraphs(content: &Value) -> Vec<Paragraph> {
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
        let mut text = String::new();
        collect(para, &mut text);
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            continue;
        }
        match (k, out.last_mut()) {
            (Kind::Line, Some(p)) if p.poetry && !stanza => p.lines.push(text),
            (Kind::Carry, Some(p)) if !p.poetry => {
                let line = p.lines.last_mut().expect("a paragraph has a line");
                line.push(' ');
                line.push_str(&text);
            }
            _ => out.push(Paragraph {
                poetry: k == Kind::Line,
                lines: vec![text],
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

/// The text of a node, notes and verse numbers left out, the Divine Name
/// (`nd`) in capitals: what the typesetting sets in small capitals.
fn collect(node: &Value, out: &mut String) {
    for item in node["items"].as_array().into_iter().flatten() {
        if item["type"] == "text" {
            out.push_str(item["text"].as_str().unwrap_or(""));
            continue;
        }
        match item["name"].as_str() {
            Some("verse" | "note") => {}
            Some("char") if item["attrs"]["style"] == "nd" => {
                let mut name = String::new();
                collect(item, &mut name);
                out.push_str(&name.to_uppercase());
            }
            _ => collect(item, out),
        }
    }
}
