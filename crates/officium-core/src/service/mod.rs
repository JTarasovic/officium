//! Services as data: a template in KDL (docs/services.md), and the engine
//! that turns it, a day and the user's choices into the blocks the
//! typesetting reads.

mod people;
mod tags;
mod template;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::bible::Paragraph;

pub use tags::{Tags, holy_day_tag, is_known as is_known_tag, known as known_tags, of as tags_of};
pub use template::{Error, Lection, Office, Reading, Role, Slot, Template};

use template::{Cond, Node};

/// A part of a service, ready to typeset: what the office template reads
/// from `service.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
    /// A sentence of Scripture and its citation. `amen`: as for `Text`.
    Sentence {
        text: String,
        cite: String,
        amen: bool,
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
    /// A lesson: `text` is empty when only its citation is printed.
    /// `response`: what the people say after `announce`, in bold.
    /// `acknowledgment`: what's said of its translation, among the
    /// service's acknowledgments; `fums`: its text's FUMS tokens;
    /// `passed`: the translations passed over for it, and why ("CEV: the
    /// key isn't licensed for the CEV").
    Lesson {
        title: String,
        cite: String,
        announce: String,
        #[serde(skip_serializing_if = "Option::is_none", default)]
        response: Option<String>,
        text: Vec<Paragraph>,
        #[serde(skip)]
        acknowledgment: Option<String>,
        #[serde(skip)]
        fums: Vec<String>,
        #[serde(skip)]
        passed: Vec<String>,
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

impl Block {
    /// An officiant's prayer as prose: its lines joined, and a closing
    /// "Amen." the people's.
    pub fn prayer(text: &str) -> Block {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let (text, amen) = match text.strip_suffix(" Amen.") {
            Some(t) => (t.to_owned(), true),
            None => (text, false),
        };
        Block::Text {
            lines: vec![text],
            people: false,
            amen,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Versicle {
    pub who: String,
    pub text: String,
    pub people: bool,
}

/// A verse of a psalm or canticle: the lines before the asterisk, and the
/// indented lines after it. A few canticles, the Te Deum among them, indent
/// lines with no asterisk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
/// added (hymns, the sermon). An empty list leaves the slot out. `chosen`
/// holds the choices met before the slot, as made: the lessons read depend
/// on the choice named `lessons`.
pub trait Fill {
    fn fill(&self, slot: &Slot, chosen: &Choices) -> Vec<Block>;

    /// A person's name (`person`), as the user gave it: none given, the
    /// text prints *N.*
    fn name(&self, _person: &str) -> Named {
        Named::default()
    }
}

/// A person's name as the user gave it, each part blank if not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    /// What the texts say for *N.*: "Mary".
    pub name: String,
    /// For *N.N.*: "Mary Smith". Left blank, the name.
    pub full: String,
}

/// Someone a service is for, met while building it: a name for the user to
/// give. The forms their texts take, if any, are the choice of the same
/// name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub label: String,
    /// Whether the texts print their full name too.
    pub full: bool,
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
    /// The places it met where a hymn may be sung, in order: each one's
    /// name and label.
    pub hymns: Vec<(String, String)>,
    /// The readings it met that the user types in, in order.
    pub readings: Vec<Lection>,
    /// Whether it met a place for the sermon.
    pub sermon: bool,
    /// The people it met, in order.
    pub people: Vec<Person>,
    /// The citations the template chose for readings it met (`cite=`),
    /// read unless the user types others.
    pub cited: BTreeMap<Lection, String>,
    /// What the template's own texts are owed (`source "…"`).
    pub source: Option<String>,
    /// Whether it has texts from the Prayer Book: one officium ships, or
    /// a parish's with the book's psalms, canticles, collects or parts.
    pub book: bool,
}

impl Service {
    /// The office template's data: the service with its day line ("Monday,
    /// December 28, 2026: Saint John") and paper (`letter` or
    /// `half-letter`).
    pub fn data(&self, day: &str, paper: &str) -> serde_json::Value {
        serde_json::json!({
            "paper": paper,
            "title": self.title,
            "day": day,
            "blocks": self.blocks,
            "acknowledgments": self.acknowledgments(),
        })
    }

    /// What the service's texts are owed, each once: the template's own
    /// source, the Prayer Book, and the translations its lessons are read
    /// from; after the last from API.bible, its citation
    /// (`bible::api::CITATION`).
    pub fn acknowledgments(&self) -> Vec<String> {
        let mut out: Vec<String> = self.source.iter().cloned().collect();
        if self.book {
            out.push(BCP.to_owned());
        }
        let mut api = None;
        for b in &self.blocks {
            if let Block::Lesson {
                acknowledgment: Some(a),
                fums,
                ..
            } = b
            {
                if !out.contains(a) {
                    out.push(a.clone());
                }
                if !fums.is_empty() {
                    api = out.iter().position(|o| o == a).max(api);
                }
            }
        }
        if let Some(i) = api {
            out.insert(i + 1, crate::bible::api::CITATION.to_owned());
        }
        out
    }

    /// The FUMS tokens of its lessons' texts: what's reported to API.bible
    /// each time the service is shown or exported (`bible::api::Fums`).
    pub fn fums(&self) -> Vec<String> {
        let mut out = Vec::new();
        for b in &self.blocks {
            if let Block::Lesson { fums, .. } = b {
                out.extend(fums.iter().cloned());
            }
        }
        out
    }

    /// Why its lessons passed over a translation, each reason once.
    pub fn passed(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for b in &self.blocks {
            if let Block::Lesson { passed, .. } = b {
                for p in passed {
                    if !out.contains(p) {
                        out.push(p.clone());
                    }
                }
            }
        }
        out
    }
}

/// `text` in parts, each web address (`https://…`) a part of its own, marked
/// `true`; a full stop or comma after one isn't part of it.
pub fn links(text: &str) -> Vec<(&str, bool)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = [rest.find("https://"), rest.find("http://")]
        .into_iter()
        .flatten()
        .min()
    {
        let end = rest[i..]
            .find(char::is_whitespace)
            .map_or(rest.len(), |e| i + e);
        let url = rest[i..end].trim_end_matches(['.', ',', ';', ':', ')']);
        if i > 0 {
            out.push((&rest[..i], false));
        }
        out.push((url, true));
        rest = &rest[i + url.len()..];
    }
    if !rest.is_empty() {
        out.push((rest, false));
    }
    out
}

/// What every service owes the Prayer Book.
pub const BCP: &str = "The service is from the Book of Common Prayer (1979) of the Episcopal Church, in the public domain.";

/// The user's choices: a choice's name to an option's. `officiant` is
/// always among them (`priest`, `deacon` or `lay`).
pub type Choices = BTreeMap<String, String>;

impl Template {
    /// Every text written in the template, in order, each option's, with
    /// where it is (the option's label or the heading): what's checked
    /// against the book. Rubrics, citations, slots, and the book's psalms and
    /// canticles and the shared parts (each checked on its own) are left out;
    /// and the smaller headings, which the book sets in italics in the
    /// offices, unless `subheadings`.
    pub fn texts(&self, subheadings: bool) -> Vec<(String, String)> {
        self.texts_with_parts(subheadings, &[])
    }

    /// As `texts`, with the shared parts named in `parts` walked as the
    /// service's own text: a part the book prints in this service, checked
    /// with it, as the Holy Communion is with the Eucharist.
    pub fn texts_with_parts(&self, subheadings: bool, parts: &[&str]) -> Vec<(String, String)> {
        self.walk_texts(Walk {
            subheadings,
            rubrics: false,
            parts: false,
            own: parts,
        })
    }

    /// As `texts`, with the smaller headings and the rubrics: what's checked
    /// of a service whose book sets words in its texts in italics, as the
    /// pastoral offices do *N.* and *him*, and so can't leave italics out.
    pub fn texts_and_rubrics(&self) -> Vec<(String, String)> {
        self.texts_and_rubrics_with(&[])
    }

    /// As `texts_and_rubrics`, with the shared parts named in `parts` walked
    /// as the service's own text, as `texts_with_parts` has them.
    pub fn texts_and_rubrics_with(&self, parts: &[&str]) -> Vec<(String, String)> {
        self.walk_texts(Walk {
            subheadings: true,
            rubrics: true,
            parts: false,
            own: parts,
        })
    }

    /// A shared part's texts (`services/parts/`), as `texts` gives a
    /// service's, with its smaller headings and its rubrics: a part's are the
    /// book's own, checked with the rest.
    pub fn part_texts(name: &str) -> Result<Vec<(String, String)>, Error> {
        Self::part_texts_with(name, "")
    }

    /// `part_texts` for a part that names the people of the services that
    /// include it: `people` declares them (`person deceased forms="man
    /// woman"`), and their forms are the book's printed ones.
    pub fn part_texts_with(name: &str, people: &str) -> Result<Vec<(String, String)>, Error> {
        let src = services::part(name).ok_or_else(|| Error {
            line: 1,
            column: 1,
            message: format!("no such part `{name}`"),
        })?;
        // A part of options is read as a choice's.
        let options = src
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with("//"))
            .is_some_and(|l| l.starts_with("option "));
        let wrapper = if options {
            format!("title \"{name}\"\n{people}\nchoose {name} {{\n    include \"{name}\"\n}}\n")
        } else {
            format!("title \"{name}\"\n{people}\ninclude \"{name}\"\n")
        };
        let mut texts = Template::parse(&wrapper)?.walk_texts(Walk {
            subheadings: true,
            rubrics: true,
            parts: true,
            own: &[],
        });
        texts.remove(0);
        Ok(texts)
    }

    fn walk_texts(&self, with: Walk) -> Vec<(String, String)> {
        fn walk(
            nodes: &[Node],
            with: Walk,
            at: &mut String,
            depth: usize,
            out: &mut Vec<(String, String)>,
        ) {
            use template::Block as T;
            for n in nodes {
                match n {
                    Node::Block(b, _) => {
                        if let T::Heading(t) | T::Subheading(t) = b
                            && depth == 0
                        {
                            *at = t.clone();
                        }
                        // As the book prints it: *N.*, and its forms.
                        let mut put =
                            |t: &str| out.push((at.clone(), people::fill(t, &people::AsPrinted)));
                        match b {
                            T::Heading(t) => put(t),
                            T::Subheading(t) if with.subheadings => put(t),
                            T::Rubric(t) if with.rubrics => put(t),
                            T::Text { text, .. } => put(text),
                            T::Sentence { text, .. } => put(text),
                            T::Versicles(lines) => lines.iter().for_each(|(_, t)| put(t)),
                            T::Canticle(c) => {
                                if let Some(t) = &c.title {
                                    put(t);
                                }
                                put(&c.text);
                            }
                            T::Subheading(_)
                            | T::Rubric(_)
                            | T::BookCanticle(_)
                            | T::BookPsalm(_) => {}
                        }
                    }
                    // A choice made again is walked where it was defined; one
                    // defined again with options of its own, as the officiant
                    // is inside a part, is walked too.
                    Node::Choose(c, _) => {
                        if c.again {
                            continue;
                        }
                        let outer = at.clone();
                        for o in c.options.iter().filter(|o| with.parts || !o.part) {
                            *at = format!("{}: {}", c.label, o.label);
                            walk(&o.body, with.inside(o.part), at, depth + 1, out);
                        }
                        *at = outer;
                    }
                    Node::Slot(slot, _, then) => {
                        if let Slot::Reading {
                            response: Some(r), ..
                        } = slot
                        {
                            out.push((at.clone(), r.clone()));
                        }
                        walk(then, with, at, depth, out)
                    }
                    Node::Person(..) => {}
                    Node::Part(p, _) => {
                        if with.own.contains(&p.name.as_str()) {
                            walk(&p.nodes, with, at, depth, out)
                        } else if with.parts {
                            walk(&p.nodes, with.inside(true), at, depth, out)
                        }
                    }
                }
            }
        }
        let mut out = vec![(self.title.clone(), self.title.clone())];
        let mut at = self.title.clone();
        walk(&self.body, with, &mut at, 0, &mut out);
        out
    }

    /// The service for a day with these tags, choices and slots.
    pub fn build(&self, day: &Tags, choices: &Choices, fill: &dyn Fill) -> Service {
        // The officiant's tag holds throughout; the others' once they're met.
        let mut tags = day.clone();
        if let Some(o) = choices.get("officiant") {
            tags.insert(format!("officiant={o}"));
        }
        let mut b = Builder {
            tags,
            choices,
            fill,
            defaults: Choices::new(),
            full: &self.full,
            forms: BTreeMap::new(),
            picked: BTreeMap::new(),
            out: Service {
                title: self.title.clone(),
                blocks: Vec::new(),
                choices: Vec::new(),
                hymns: Vec::new(),
                readings: Vec::new(),
                sermon: false,
                people: Vec::new(),
                cited: BTreeMap::new(),
                source: self.source.clone(),
                book: false,
            },
        };
        b.nodes(&self.body);
        b.out
    }
}

/// What `Template::walk_texts` gives besides the service's own words.
#[derive(Clone, Copy)]
struct Walk<'a> {
    subheadings: bool,
    rubrics: bool,
    /// The shared parts: only the one being checked, not those it
    /// includes, which are checked on their own.
    parts: bool,
    /// The shared parts walked as the service's own text, by name.
    own: &'a [&'a str],
}

impl Walk<'_> {
    /// As walked inside a part, if `part`.
    fn inside(self, part: bool) -> Self {
        Walk {
            parts: self.parts && !part,
            ..self
        }
    }
}

struct Builder<'a> {
    /// The day's tags, and `name=option` for each choice made so far.
    tags: Tags,
    choices: &'a Choices,
    fill: &'a dyn Fill,
    /// The defaults the `include`s of the parts being built set.
    defaults: Choices,
    /// The people whose full names the texts print.
    full: &'a BTreeSet<String>,
    /// Each person met, and the form chosen for them, by its place among
    /// theirs: none for the book's.
    forms: BTreeMap<String, Option<usize>>,
    /// Each choice made, and the option's place among its options.
    picked: BTreeMap<String, usize>,
    out: Service,
}

impl people::People for Builder<'_> {
    fn name(&self, who: &str, full: bool) -> String {
        let n = self.fill.name(who);
        let name = if full && !n.full.trim().is_empty() {
            n.full
        } else {
            n.name
        };
        // On one line, as the window has it.
        name.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn form(&self, who: &str) -> Option<usize> {
        match self.forms.get(who) {
            Some(f) => *f,
            // A choice's: its first option's, as the book prints it, if it
            // wasn't made.
            None => self.picked.get(who).copied().filter(|&i| i > 0),
        }
    }
}

impl Builder<'_> {
    fn nodes(&mut self, nodes: &[Node]) {
        for n in nodes {
            self.node(n);
        }
    }

    fn holds(&self, cond: &Cond) -> bool {
        cond.holds(&self.tags)
    }

    fn node(&mut self, node: &Node) {
        match node {
            Node::Block(b, cond) if self.holds(cond) => {
                if matches!(
                    b,
                    template::Block::BookCanticle(_) | template::Block::BookPsalm(_)
                ) {
                    self.out.book = true;
                }
                let blocks = self.blocks(b);
                self.out.blocks.extend(blocks);
            }
            Node::Slot(s, cond, then) if self.holds(cond) => {
                if *s == Slot::Sermon {
                    self.out.sermon = true;
                }
                if let Slot::Hymn { name, label } = s
                    && !self.out.hymns.iter().any(|(n, _)| n == name)
                {
                    self.out.hymns.push((name.clone(), label.clone()));
                }
                // A reading's citation may be a choice's.
                let resolved;
                let s = match s {
                    Slot::Reading {
                        which,
                        response,
                        cite: Some(c),
                    } => {
                        let c = people::fill(c, self);
                        resolved = Slot::Reading {
                            which: *which,
                            response: response.clone(),
                            cite: (!c.is_empty()).then_some(c),
                        };
                        &resolved
                    }
                    _ => s,
                };
                if let Slot::Reading { which, cite, .. } = s
                    && !self.out.readings.contains(which)
                {
                    self.out.readings.push(*which);
                    if let Some(c) = cite {
                        self.out.cited.insert(*which, c.clone());
                    }
                }
                let chosen: Choices = self
                    .out
                    .choices
                    .iter()
                    .map(|c| (c.name.clone(), c.chosen.clone()))
                    .collect();
                let blocks = self.fill.fill(s, &chosen);
                if !blocks.is_empty() {
                    // The collects and the Psalter are the book's.
                    if matches!(
                        s,
                        Slot::Psalms(_) | Slot::Collect(_) | Slot::NamedCollect(_)
                    ) || blocks.iter().any(|b| matches!(b, Block::Psalm { .. }))
                    {
                        self.out.book = true;
                    }
                    self.out.blocks.extend(blocks);
                    self.nodes(then);
                }
            }
            Node::Choose(c, cond) if self.holds(cond) => {
                let chosen = self.choose(c);
                self.nodes(&chosen.body);
            }
            Node::Person(p, cond) if self.holds(cond) => {
                if !self.out.people.iter().any(|m| m.name == p.name) {
                    self.out.people.push(Person {
                        name: p.name.clone(),
                        label: p.label.clone(),
                        full: self.full.contains(&p.name),
                    });
                }
                if let Some(c) = &p.forms {
                    let chosen = self.choose(c);
                    // The first option is the book's.
                    let i = c.options.iter().position(|o| std::ptr::eq(o, chosen));
                    self.forms
                        .insert(p.name.clone(), i.and_then(|i| i.checked_sub(1)));
                }
            }
            Node::Part(p, cond) if self.holds(cond) => {
                self.out.book = true;
                let outer = self.defaults.clone();
                self.defaults.extend(p.defaults.clone());
                self.nodes(&p.nodes);
                self.defaults = outer;
            }
            _ => {}
        }
    }

    /// Makes a choice: the user's, else its default. Returns the option.
    fn choose<'c>(&mut self, c: &'c template::Choose) -> &'c template::Opt {
        // The option the part's `include` sets, else the first the day
        // calls for, else the first for any day, else the first.
        let default = self
            .defaults
            .get(&c.name)
            .and_then(|d| c.options.iter().find(|o| o.ids.contains(d)))
            .or_else(|| {
                c.options
                    .iter()
                    .find(|o| o.cond.when.is_some() && self.holds(&o.cond))
            })
            .or_else(|| {
                c.options
                    .iter()
                    .find(|o| o.cond.when.is_none() && self.holds(&o.cond))
            })
            .unwrap_or(&c.options[0]);
        let chosen = self
            .choices
            .get(&c.name)
            .and_then(|want| c.options.iter().find(|o| o.ids.contains(want)))
            .unwrap_or(default);
        // The tag is the option the user named, if it's this one: an
        // option may answer to several.
        let id = match self.choices.get(&c.name) {
            Some(want) if chosen.ids.contains(want) => want,
            _ => &chosen.ids[0],
        };
        self.tags.insert(format!("{}={id}", c.name));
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
        if let Some(i) = c.options.iter().position(|o| std::ptr::eq(o, chosen)) {
            self.picked.insert(c.name.clone(), i);
        }
        chosen
    }

    fn blocks(&self, b: &template::Block) -> Vec<Block> {
        use template::Block as T;
        match b {
            T::BookCanticle(n) => crate::texts::canticle(*n)
                .expect("checked when parsed")
                .blocks(),
            T::BookPsalm(cited) => crate::texts::cited_psalm(cited),
            _ => vec![self.block(b)],
        }
    }

    fn block(&self, b: &template::Block) -> Block {
        use template::Block as T;
        // Its people's names and forms.
        let fill = |t: &str| people::fill(t, self);
        match b {
            T::BookCanticle(_) | T::BookPsalm(_) => unreachable!("expanded in blocks()"),
            T::Heading(t) => Block::Heading { text: fill(t) },
            T::Subheading(t) => Block::Subheading { text: fill(t) },
            T::Rubric(t) => Block::Rubric { text: fill(t) },
            T::Text { text, people } => {
                let mut lines: Vec<String> = fill(text).lines().map(str::to_owned).collect();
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
            T::Sentence { text, cite } => {
                // A closing sentence ends with the people's Amen.
                let text = fill(text);
                let (text, amen) = match text.strip_suffix(" Amen.") {
                    Some(t) => (t.to_owned(), true),
                    None => (text, false),
                };
                Block::Sentence {
                    text,
                    cite: cite.clone(),
                    amen,
                }
            }
            T::Versicles(lines) => Block::Versicles {
                lines: lines
                    .iter()
                    .map(|(role, text)| Versicle {
                        who: role.label().to_owned(),
                        text: fill(text),
                        people: role.is_people(),
                    })
                    .collect(),
            },
            T::Canticle(c) => Block::Psalm {
                title: c.title.as_deref().map(fill),
                latin: c.latin.clone(),
                cite: c.cite.clone(),
                people: c.people,
                // A name that unsettles the verses (an asterisk) is left as
                // the book prints it.
                verses: verses(&fill(&c.text))
                    .or_else(|_| verses(&people::fill(&c.text, &people::AsPrinted)))
                    .expect("checked when parsed"),
            },
        }
    }
}

/// The services shipped in the app.
pub mod services {
    /// Daily Morning Prayer: Rite One.
    pub const MORNING_PRAYER_1: &str = include_str!("../../services/morning-prayer-1.kdl");
    /// Daily Morning Prayer: Rite Two.
    pub const MORNING_PRAYER_2: &str = include_str!("../../services/morning-prayer-2.kdl");
    /// Daily Evening Prayer: Rite One.
    pub const EVENING_PRAYER_1: &str = include_str!("../../services/evening-prayer-1.kdl");
    /// Daily Evening Prayer: Rite Two.
    pub const EVENING_PRAYER_2: &str = include_str!("../../services/evening-prayer-2.kdl");
    /// An Order of Service for Noonday.
    pub const NOONDAY: &str = include_str!("../../services/noonday.kdl");
    /// An Order for Compline.
    pub const COMPLINE: &str = include_str!("../../services/compline.kdl");

    /// The Holy Eucharist: Rite One.
    pub const EUCHARIST_1: &str = include_str!("../../services/eucharist-1.kdl");
    /// The Holy Eucharist: Rite Two.
    pub const EUCHARIST_2: &str = include_str!("../../services/eucharist-2.kdl");

    /// The Burial of the Dead: Rite One.
    pub const BURIAL_1: &str = include_str!("../../services/burial-1.kdl");
    /// The Burial of the Dead: Rite Two.
    pub const BURIAL_2: &str = include_str!("../../services/burial-2.kdl");
    /// Holy Baptism.
    pub const BAPTISM: &str = include_str!("../../services/baptism.kdl");
    /// The Celebration and Blessing of a Marriage.
    pub const MARRIAGE: &str = include_str!("../../services/marriage.kdl");
    /// The Blessing of a Civil Marriage.
    pub const CIVIL_MARRIAGE: &str = include_str!("../../services/civil-marriage.kdl");

    /// The parts several services share, by name: `include "<name>"`.
    pub const PARTS: &[(&str, &str)] = &[
        (
            "after-communion-2",
            include_str!("../../services/parts/after-communion-2.kdl"),
        ),
        (
            "burial-prayers-1",
            include_str!("../../services/parts/burial-prayers-1.kdl"),
        ),
        (
            "burial-prayers-2",
            include_str!("../../services/parts/burial-prayers-2.kdl"),
        ),
        (
            "decalogue-1",
            include_str!("../../services/parts/decalogue-1.kdl"),
        ),
        (
            "holy-communion-1",
            include_str!("../../services/parts/holy-communion-1.kdl"),
        ),
        (
            "holy-communion-2",
            include_str!("../../services/parts/holy-communion-2.kdl"),
        ),
        (
            "marriage-collect",
            include_str!("../../services/parts/marriage-collect.kdl"),
        ),
        (
            "marriage-lessons",
            include_str!("../../services/parts/marriage-lessons.kdl"),
        ),
        (
            "marriage-prayers",
            include_str!("../../services/parts/marriage-prayers.kdl"),
        ),
        (
            "penitential-order-1",
            include_str!("../../services/parts/penitential-order-1.kdl"),
        ),
        (
            "penitential-order-2",
            include_str!("../../services/parts/penitential-order-2.kdl"),
        ),
        (
            "prayers-of-the-people",
            include_str!("../../services/parts/prayers-of-the-people.kdl"),
        ),
        (
            "song-of-praise-2",
            include_str!("../../services/parts/song-of-praise-2.kdl"),
        ),
    ];

    /// A shared part's text, by its name.
    pub fn part(name: &str) -> Option<&'static str> {
        PARTS.iter().find(|(n, _)| *n == name).map(|(_, src)| *src)
    }
}

#[cfg(test)]
mod tests;
