//! Services as data: a template in KDL (docs/services.md), and the engine
//! that turns it, a day and the user's choices into the blocks the
//! typesetting reads.

mod tags;
mod template;

use std::collections::BTreeMap;

use serde::Serialize;

pub use tags::{Tags, holy_day_tag, is_known as is_known_tag, known as known_tags, of as tags_of};
pub use template::{Error, Office, Reading, Role, Slot, Template};

use template::{Cond, Node};

/// A part of a service, ready to typeset: what the office template reads
/// from `service.json`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Block {
    Heading {
        text: String,
    },
    Subheading {
        text: String,
    },
    Rubric {
        text: String,
    },
    /// Lines as printed; a single line is a paragraph. `amen`: the text is
    /// followed by the people's "Amen."
    Text {
        lines: Vec<String>,
        people: bool,
        amen: bool,
    },
    Sentence {
        text: String,
        cite: String,
    },
    Versicles {
        lines: Vec<Versicle>,
    },
    /// A psalm or a canticle.
    Psalm {
        title: Option<String>,
        latin: Option<String>,
        cite: Option<String>,
        people: bool,
        verses: Vec<Verse>,
    },
    Lesson {
        title: String,
        announce: String,
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        acknowledgment: Option<String>,
    },
    Hymn {
        label: String,
        number: String,
        title: String,
    },
    Sermon {
        text: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Versicle {
    pub who: String,
    pub text: String,
    pub people: bool,
}

/// A verse of a psalm or canticle: the lines before the asterisk, and the
/// indented lines after it. A few canticles, the Te Deum among them, indent
/// lines with no asterisk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Verse {
    pub n: Option<u32>,
    pub first: Vec<String>,
    pub asterisk: bool,
    pub second: Vec<String>,
    /// Space before it, as between the BCP's groups of verses.
    pub stanza: bool,
}

/// A canticle's text as written in a template: a line ending in `*` ends a
/// verse's first half, indented lines are its second half, and a blank line
/// starts a new group.
pub(crate) fn verses(text: &str) -> Result<Vec<Verse>, String> {
    parse_verses(text, false)
}

/// A psalm's text as printed: as for a canticle, and each verse begins with
/// its number.
pub(crate) fn numbered_verses(text: &str) -> Result<Vec<Verse>, String> {
    parse_verses(text, true)
}

fn parse_verses(text: &str, numbered: bool) -> Result<Vec<Verse>, String> {
    let mut out: Vec<Verse> = Vec::new();
    let mut cur = Verse::default();
    let mut stanza = false;
    let flush = |out: &mut Vec<Verse>, cur: &mut Verse| {
        if !cur.first.is_empty() {
            out.push(std::mem::take(cur));
        }
    };
    for line in text.lines() {
        if line.trim().is_empty() {
            flush(&mut out, &mut cur);
            stanza = !out.is_empty();
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            if cur.first.is_empty() {
                return Err(format!(
                    "an indented line with no line before it: `{}`",
                    line.trim()
                ));
            }
            cur.second.push(line.trim().to_owned());
            continue;
        }
        let mut line = line.trim_end();
        let number = numbered
            .then(|| {
                let (n, rest) = line.split_once(' ')?;
                Some((n.parse::<u32>().ok()?, rest))
            })
            .flatten();
        let ended = cur.asterisk || !cur.second.is_empty();
        if let Some((n, rest)) = number {
            flush(&mut out, &mut cur);
            cur.n = Some(n);
            line = rest.trim_start();
        } else if numbered && (ended || cur.first.is_empty()) {
            return Err(format!("a verse without its number: `{line}`"));
        } else if ended {
            flush(&mut out, &mut cur);
        }
        if cur.first.is_empty() {
            cur.stanza = std::mem::take(&mut stanza);
        }
        if let Some(first) = line.strip_suffix('*') {
            cur.first.push(first.trim_end().to_owned());
            cur.asterisk = true;
        } else {
            cur.first.push(line.to_owned());
        }
    }
    flush(&mut out, &mut cur);
    if out.is_empty() {
        return Err("no verses".into());
    }
    Ok(out)
}

/// What fills a template's slots: the day's propers, and what the user
/// added (hymns, the sermon). An empty list leaves the slot out.
pub trait Fill {
    fn fill(&self, slot: &Slot) -> Vec<Block>;
}

/// A choice met while building a service, for the user to change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub name: String,
    pub label: String,
    /// Each option's name and label.
    pub options: Vec<(String, String)>,
    /// The option the day gives.
    pub default: String,
    /// The option used.
    pub chosen: String,
}

/// A service built for a day.
#[derive(Clone, Debug, PartialEq)]
pub struct Service {
    pub title: String,
    pub blocks: Vec<Block>,
    /// The choices it met, in order, each once.
    pub choices: Vec<Choice>,
}

impl Service {
    /// The office template's data: the service with its day line ("Monday,
    /// December 28, 2026: Saint John") and paper (`letter` or
    /// `half-letter`).
    pub fn data(&self, day: &str, paper: &str) -> serde_json::Value {
        serde_json::json!({
            "paper": paper,
            "red-rubrics": false,
            "title": self.title,
            "day": day,
            "blocks": self.blocks,
        })
    }
}

/// The user's choices: a choice's name to an option's. `officiant` is
/// always among them (`priest`, `deacon` or `lay`).
pub type Choices = BTreeMap<String, String>;

impl Template {
    /// The service for a day with these tags, choices and slots.
    pub fn build(&self, day: &Tags, choices: &Choices, fill: &dyn Fill) -> Service {
        let mut b = Builder {
            day,
            choices,
            fill,
            out: Service {
                title: self.title.clone(),
                blocks: Vec::new(),
                choices: Vec::new(),
            },
        };
        b.nodes(&self.body);
        b.out
    }
}

struct Builder<'a> {
    day: &'a Tags,
    choices: &'a Choices,
    fill: &'a dyn Fill,
    out: Service,
}

impl Builder<'_> {
    fn nodes(&mut self, nodes: &[Node]) {
        for n in nodes {
            self.node(n);
        }
    }

    fn holds(&self, cond: &Cond) -> bool {
        cond.holds(self.day)
    }

    fn node(&mut self, node: &Node) {
        match node {
            Node::Block(b, cond) if self.holds(cond) => {
                let block = self.block(b);
                self.out.blocks.push(block);
            }
            Node::Slot(s, cond) if self.holds(cond) => {
                let blocks = self.fill.fill(s);
                self.out.blocks.extend(blocks);
            }
            Node::Choose(c, cond) if self.holds(cond) => {
                let default = c
                    .options
                    .iter()
                    .find(|o| self.holds(&o.cond))
                    .unwrap_or(&c.options[0]);
                let chosen = self
                    .choices
                    .get(&c.name)
                    .and_then(|want| c.options.iter().find(|o| o.ids.contains(want)))
                    .unwrap_or(default);
                if !self.out.choices.iter().any(|m| m.name == c.name) {
                    self.out.choices.push(Choice {
                        name: c.name.clone(),
                        label: c.label.clone(),
                        options: c
                            .options
                            .iter()
                            .map(|o| (o.ids[0].clone(), o.label.clone()))
                            .collect(),
                        default: default.ids[0].clone(),
                        chosen: chosen.ids[0].clone(),
                    });
                }
                self.nodes(&chosen.body);
            }
            _ => {}
        }
    }

    fn block(&self, b: &template::Block) -> Block {
        use template::Block as T;
        match b {
            T::Heading(t) => Block::Heading { text: t.clone() },
            T::Subheading(t) => Block::Subheading { text: t.clone() },
            T::Rubric(t) => Block::Rubric { text: t.clone() },
            T::Text { text, people } => {
                let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
                // An officiant's prayer ends with the people's Amen.
                let mut amen = false;
                if !people
                    && let Some(last) = lines.last_mut()
                    && let Some(rest) = last.strip_suffix(" Amen.")
                {
                    *last = rest.to_owned();
                    amen = true;
                }
                Block::Text {
                    lines,
                    people: *people,
                    amen,
                }
            }
            T::Sentence { text, cite } => Block::Sentence {
                text: text.clone(),
                cite: cite.clone(),
            },
            T::Versicles(lines) => Block::Versicles {
                lines: lines
                    .iter()
                    .map(|(role, text)| Versicle {
                        who: role.label().to_owned(),
                        text: text.clone(),
                        people: role.is_people(),
                    })
                    .collect(),
            },
            T::Canticle(c) => Block::Psalm {
                title: c.title.clone(),
                latin: c.latin.clone(),
                cite: c.cite.clone(),
                people: c.people,
                verses: verses(&c.text).expect("checked when parsed"),
            },
        }
    }
}

/// The services shipped in the app.
pub mod services {
    /// Daily Morning Prayer: Rite Two.
    pub const MORNING_PRAYER_2: &str = include_str!("../../services/morning-prayer-2.kdl");
}

#[cfg(test)]
mod tests;
