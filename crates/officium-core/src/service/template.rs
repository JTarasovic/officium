//! A service template: the KDL format (docs/services.md), parsed and checked.

use std::collections::{BTreeMap, BTreeSet};

use kdl::{KdlDocument, KdlNode, KdlValue};

use super::people::{self, Piece};
use super::tags;
use crate::texts::Language;

/// A parsed template: the service's title and its parts, in order.
#[derive(Clone, Debug)]
pub struct Template {
    pub title: String,
    /// The office whose psalms and lessons are the day's (`office evening`):
    /// Morning unless it says.
    pub office: Office,
    /// What its own texts are owed (`source "…"`): a parish's copyright or
    /// permission line, printed among the acknowledgments.
    pub source: Option<String>,
    pub(super) body: Vec<Node>,
    /// The people whose full names its texts print (`{name N.N.}`).
    pub(super) full: BTreeSet<String>,
}

/// A mistake in a template, at a line and column (both from 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

impl std::error::Error for Error {}

/// When a part applies: any one of `when`'s alternatives holds (each a set
/// of tags that must all hold; no `when` holds always), and none of
/// `unless`'s. A tag is the day's, or a choice made before: `name=option`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Cond {
    pub(super) when: Option<Vec<Vec<String>>>,
    pub(super) unless: Vec<Vec<String>>,
}

impl Cond {
    pub(super) fn holds(&self, tags: &tags::Tags) -> bool {
        let all = |alt: &Vec<String>| alt.iter().all(|t| tags.contains(t.as_str()));
        self.when.as_ref().is_none_or(|w| w.iter().any(all)) && !self.unless.iter().any(all)
    }
}

#[derive(Clone, Debug)]
pub(super) enum Node {
    Block(Block, Cond),
    Choose(Choose, Cond),
    /// A slot, and what follows it only when it's filled.
    Slot(Slot, Cond, Vec<Node>),
    /// A part shared by several services (`services/parts/`).
    Part(Part, Cond),
    /// Someone the service is for.
    Person(Person, Cond),
}

/// Someone the service is for (`person`): a name for the user to give,
/// and the forms its texts take from them, if any.
#[derive(Clone, Debug)]
pub(super) struct Person {
    pub(super) name: String,
    pub(super) label: String,
    /// The choice of forms: as the book prints them, then each of theirs.
    pub(super) forms: Option<Choose>,
}

/// A shared part, where it's included.
#[derive(Clone, Debug)]
pub(super) struct Part {
    pub(super) name: String,
    pub(super) nodes: Vec<Node>,
    /// The defaults the `include` sets for the part's choices: a choice's
    /// name to an option's.
    pub(super) defaults: BTreeMap<String, String>,
}

/// Text written in the template itself.
#[derive(Clone, Debug)]
pub(super) enum Block {
    Heading(String),
    Subheading(String),
    Rubric(String),
    Text {
        text: String,
        people: bool,
    },
    Sentence {
        text: String,
        cite: String,
    },
    Versicles(Vec<(Role, String)>),
    Canticle(Canticle),
    /// A canticle of the Prayer Book's, by its number (`texts`).
    BookCanticle(u32),
    /// A psalm of the Prayer Book's Psalter, as cited: `"121"`, or
    /// `"119:105–112"` for some of its verses.
    BookPsalm(String),
}

#[derive(Clone, Debug)]
pub(super) struct Canticle {
    pub title: Option<String>,
    pub latin: Option<String>,
    pub cite: Option<String>,
    pub people: bool,
    pub text: String,
}

/// Who says a versicle or a response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Officiant,
    People,
    Reader,
    Priest,
    Deacon,
    Celebrant,
    Versicle,
    Response,
    /// Holy Baptism's: who answer for themselves and who present them, the
    /// examination's question and answer, and who leads the petitions.
    Candidate,
    Sponsor,
    Question,
    Answer,
    Leader,
}

impl Block {
    /// The texts written in it, where people may be named.
    fn texts(&self) -> Vec<&str> {
        match self {
            Block::Heading(t) | Block::Subheading(t) | Block::Rubric(t) => vec![t],
            Block::Text { text, .. } | Block::Sentence { text, .. } => vec![text],
            Block::Versicles(lines) => lines.iter().map(|(_, t)| t.as_str()).collect(),
            Block::Canticle(c) => c
                .title
                .iter()
                .map(String::as_str)
                .chain([c.text.as_str()])
                .collect(),
            Block::BookCanticle(_) | Block::BookPsalm(_) => Vec::new(),
        }
    }
}

impl Role {
    const ALL: [(&'static str, Role); 13] = [
        ("officiant", Role::Officiant),
        ("people", Role::People),
        ("reader", Role::Reader),
        ("priest", Role::Priest),
        ("deacon", Role::Deacon),
        ("celebrant", Role::Celebrant),
        ("v", Role::Versicle),
        ("r", Role::Response),
        ("candidate", Role::Candidate),
        ("sponsor", Role::Sponsor),
        ("question", Role::Question),
        ("answer", Role::Answer),
        ("leader", Role::Leader),
    ];

    /// The label printed beside the line.
    pub fn label(self) -> &'static str {
        match self {
            Role::Officiant => "Officiant",
            Role::People => "People",
            Role::Reader => "Reader",
            Role::Priest => "Priest",
            Role::Deacon => "Deacon",
            Role::Celebrant => "Celebrant",
            Role::Versicle => "V.",
            Role::Response => "R.",
            Role::Candidate => "Candidate",
            Role::Sponsor => "Sponsor",
            Role::Question => "Question",
            Role::Answer => "Answer",
            Role::Leader => "Leader",
        }
    }

    /// Whether the people say it.
    pub fn is_people(self) -> bool {
        matches!(self, Role::People | Role::Response)
    }
}

/// One of several forms, chosen per service.
#[derive(Clone, Debug)]
pub(super) struct Choose {
    pub name: String,
    pub label: String,
    pub options: Vec<Opt>,
    /// The same choice again, as defined before.
    pub again: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Opt {
    /// The names the option answers to: the first is its own.
    pub ids: Vec<String>,
    pub label: String,
    /// When it's the default.
    pub cond: Cond,
    pub body: Vec<Node>,
    /// Whether it comes from a shared part (`services/parts/`).
    pub part: bool,
}

/// A place filled from the day or by the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    /// The psalms appointed for the office.
    Psalms(Office),
    /// A lesson appointed for the day, by its place at the office.
    Lesson(Reading),
    /// The collect of the day, in the language of the service.
    Collect(Language),
    /// A collect the service names rather than the day's, one for Various
    /// Occasions: `collect at-baptism`.
    NamedCollect(String),
    /// A hymn, if one is chosen at this point: its name is the point's.
    Hymn { name: String, label: String },
    /// The sermon, if there is one.
    Sermon,
    /// A reading the user typed in: at the Eucharist, the First Reading,
    /// the Psalm, the Second Reading or the Gospel. `response`: what the
    /// people say after its announcement ("Glory to you, Lord Christ.").
    Reading {
        which: Lection,
        response: Option<String>,
        /// The citation the template chose (`cite=`), read unless the user
        /// types another.
        cite: Option<String>,
    },
}

/// A reading of the Eucharist's, which the user types in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lection {
    First,
    Psalm,
    Second,
    Gospel,
}

impl Lection {
    pub const ALL: [Lection; 4] = [
        Lection::First,
        Lection::Psalm,
        Lection::Second,
        Lection::Gospel,
    ];

    /// Its name in a template: `reading first`.
    pub fn name(self) -> &'static str {
        match self {
            Lection::First => "first",
            Lection::Psalm => "psalm",
            Lection::Second => "second",
            Lection::Gospel => "gospel",
        }
    }

    /// Its title, printed and in the window: "The First Reading".
    pub fn title(self) -> &'static str {
        match self {
            Lection::First => "The First Reading",
            Lection::Psalm => "The Psalm",
            Lection::Second => "The Second Reading",
            Lection::Gospel => "The Gospel",
        }
    }

    pub fn from_name(name: &str) -> Option<Lection> {
        Lection::ALL.into_iter().find(|l| l.name() == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Office {
    Morning,
    Evening,
}

/// A lesson by its place among those read at the office: on a day with
/// three, the third is the Gospel (save on Holy Saturday).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    First,
    Second,
    Third,
}

impl Template {
    /// Parses a template, checking every node, tag and choice in it.
    pub fn parse(src: &str) -> Result<Template, Error> {
        let doc = KdlDocument::parse_v2(src).map_err(|e| {
            let d = e.diagnostics.first();
            let at = d.map_or(0, |d| d.span.offset());
            let message = d
                .and_then(|d| d.message.clone().or(d.help.clone()))
                .unwrap_or_else(|| "not valid KDL".into());
            at_offset(src, at, message)
        })?;
        let mut p = Parser {
            src,
            chooses: BTreeMap::new(),
            parts: Vec::new(),
            people: BTreeMap::new(),
            full: BTreeSet::new(),
        };
        let (mut title, mut office, mut source) = (None, None, None);
        let mut body = Vec::new();
        for node in doc.nodes() {
            let name = node.name().value();
            let once = match name {
                "title" => &mut title,
                "office" => &mut office,
                "source" => &mut source,
                _ => {
                    p.push_node(node, &mut body)?;
                    continue;
                }
            };
            if once.is_some() {
                return Err(p.err(node, format!("a second `{name}`")));
            }
            p.no_children(node)?;
            p.props(node, &[])?;
            *once = Some(p.one_arg(node)?);
            if name == "office" && !matches!(office.as_deref(), Some("morning" | "evening")) {
                return Err(p.err(node, "`office` is `morning` or `evening`"));
            }
        }
        let title = title.ok_or_else(|| at_offset(src, 0, "no title".into()))?;
        Ok(Template {
            title,
            office: match office.as_deref() {
                Some("evening") => Office::Evening,
                _ => Office::Morning,
            },
            source,
            body,
            full: p.full,
        })
    }
}

fn at_offset(src: &str, offset: usize, message: String) -> Error {
    Error::at(src, offset, message)
}

impl Error {
    /// The mistake at a byte offset into `src`.
    pub(crate) fn at(src: &str, offset: usize, message: String) -> Error {
        // Offsets are in bytes; clamp to a character boundary.
        let mut offset = offset.min(src.len());
        while !src.is_char_boundary(offset) {
            offset -= 1;
        }
        let before = &src[..offset];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
        Error {
            line,
            column,
            message,
        }
    }
}

struct Parser<'a> {
    src: &'a str,
    /// Each choice defined so far, for a later `choose <name>` that repeats it.
    chooses: BTreeMap<String, Choose>,
    /// The shared parts being read, the innermost last: `src` is its text.
    parts: Vec<String>,
    /// Each person so far, and how many forms their texts take.
    people: BTreeMap<String, usize>,
    /// The people whose full names are printed.
    full: BTreeSet<String>,
}

impl Parser<'_> {
    fn err(&self, node: &KdlNode, message: impl Into<String>) -> Error {
        at_offset(self.src, node.span().offset(), self.in_part(message.into()))
    }

    /// A message about the part being read, if any, says which.
    fn in_part(&self, message: String) -> String {
        match self.parts.last() {
            Some(p) => format!("in the part `{p}` (services/parts/{p}.kdl): {message}"),
            None => message,
        }
    }

    /// `include "<name>"`: reads the shared part's nodes, each with `each`,
    /// where the `include` is. Returns its name, when it applies (in a
    /// `choose`, where its options have their own, always) and the defaults
    /// it sets for the part's choices (`preface=baptism`).
    fn include(
        &mut self,
        node: &KdlNode,
        in_choose: bool,
        each: &mut dyn FnMut(&mut Self, &KdlNode) -> Result<(), Error>,
    ) -> Result<(String, Cond, BTreeMap<String, String>), Error> {
        self.no_children(node)?;
        let mut props = BTreeMap::new();
        let mut defaults = BTreeMap::new();
        for e in node.entries() {
            let Some(key) = e.name() else { continue };
            let key = key.value();
            if in_choose {
                return Err(self.err(
                    node,
                    format!("`include` in a `choose` has no `{key}`: its options have their own"),
                ));
            }
            if key == "when" || key == "unless" {
                props.insert(key.to_owned(), e.value().clone());
                continue;
            }
            let option = e.value().as_string().ok_or_else(|| {
                self.err(
                    node,
                    format!("`{key}=…` takes the name of one of its options"),
                )
            })?;
            defaults.insert(key.to_owned(), option.to_owned());
        }
        let cond = self.cond(node, &props)?;
        let name = self.one_arg(node)?;
        let src = super::services::part(&name)
            .ok_or_else(|| self.err(node, format!("no such part `{name}`")))?;
        if self.parts.contains(&name) {
            return Err(self.err(node, format!("the part `{name}` includes itself")));
        }
        self.parts.push(name.clone());
        let before: Vec<String> = self.chooses.keys().cloned().collect();
        let doc = KdlDocument::parse_v2(src).map_err(|e| {
            let d = e.diagnostics.first();
            let message = d
                .and_then(|d| d.message.clone().or(d.help.clone()))
                .unwrap_or_else(|| "not valid KDL".into());
            at_offset(src, d.map_or(0, |d| d.span.offset()), self.in_part(message))
        });
        let outer = std::mem::replace(&mut self.src, src);
        let read = doc.and_then(|doc| doc.nodes().iter().try_for_each(|n| each(self, n)));
        self.src = outer;
        self.parts.pop();
        read?;
        // A default is for a choice the part makes, not one made before it.
        for (choice, option) in &defaults {
            let c = self
                .chooses
                .get(choice)
                .filter(|_| !before.contains(choice))
                .ok_or_else(|| {
                    self.err(node, format!("the part `{name}` has no choice `{choice}`"))
                })?;
            if !c.options.iter().any(|o| o.ids.contains(option)) {
                return Err(self.err(
                    node,
                    format!("the part `{name}`'s choice `{choice}` has no option `{option}`"),
                ));
            }
        }
        Ok((name, cond, defaults))
    }

    /// A node of a body, or a shared part's, read into `out`.
    fn push_node(&mut self, node: &KdlNode, out: &mut Vec<Node>) -> Result<(), Error> {
        if node.name().value() != "include" {
            out.push(self.node(node)?);
            return Ok(());
        }
        let mut nodes = Vec::new();
        let (name, cond, defaults) =
            self.include(node, false, &mut |p, n| p.push_node(n, &mut nodes))?;
        out.push(Node::Part(
            Part {
                name,
                nodes,
                defaults,
            },
            cond,
        ));
        Ok(())
    }

    fn args<'n>(&self, node: &'n KdlNode) -> Vec<&'n KdlValue> {
        node.entries()
            .iter()
            .filter(|e| e.name().is_none())
            .map(|e| e.value())
            .collect()
    }

    fn string_args(&self, node: &KdlNode) -> Result<Vec<String>, Error> {
        self.args(node)
            .into_iter()
            .map(|v| {
                v.as_string()
                    .map(str::to_owned)
                    .ok_or_else(|| self.err(node, format!("`{}` takes text", node.name().value())))
            })
            .collect()
    }

    fn one_arg(&self, node: &KdlNode) -> Result<String, Error> {
        let mut args = self.string_args(node)?;
        if args.len() != 1 {
            return Err(self.err(
                node,
                format!("`{}` takes one argument", node.name().value()),
            ));
        }
        Ok(args.remove(0))
    }

    fn no_args(&self, node: &KdlNode) -> Result<(), Error> {
        if self.args(node).is_empty() {
            Ok(())
        } else {
            Err(self.err(node, format!("`{}` takes no argument", node.name().value())))
        }
    }

    fn no_children(&self, node: &KdlNode) -> Result<(), Error> {
        match node.children() {
            Some(c) if !c.nodes().is_empty() => {
                Err(self.err(node, format!("`{}` has no children", node.name().value())))
            }
            _ => Ok(()),
        }
    }

    /// Checks the node's properties against `allowed` (and `when` and
    /// `unless`, always allowed), and returns them.
    fn props(&self, node: &KdlNode, allowed: &[&str]) -> Result<BTreeMap<String, KdlValue>, Error> {
        let mut out = BTreeMap::new();
        for e in node.entries() {
            let Some(name) = e.name() else { continue };
            let name = name.value();
            if !allowed.contains(&name) && name != "when" && name != "unless" {
                return Err(self.err(
                    node,
                    format!("`{}` has no property `{name}`", node.name().value()),
                ));
            }
            out.insert(name.to_owned(), e.value().clone());
        }
        Ok(out)
    }

    fn text_prop(
        &self,
        node: &KdlNode,
        props: &BTreeMap<String, KdlValue>,
        name: &str,
    ) -> Result<Option<String>, Error> {
        props
            .get(name)
            .map(|v| {
                v.as_string()
                    .map(str::to_owned)
                    .ok_or_else(|| self.err(node, format!("`{name}` takes text")))
            })
            .transpose()
    }

    fn cond(&self, node: &KdlNode, props: &BTreeMap<String, KdlValue>) -> Result<Cond, Error> {
        let parse = |name: &str| -> Result<Option<Vec<Vec<String>>>, Error> {
            let Some(s) = self.text_prop(node, props, name)? else {
                return Ok(None);
            };
            let mut alts = Vec::new();
            for alt in s.split_whitespace() {
                let mut all = Vec::new();
                for t in alt.split('+') {
                    if let Some((choice, option)) = t.split_once('=') {
                        self.choice_tag(node, choice, option)?;
                    } else if !tags::is_known(t) {
                        return Err(self.err(node, format!("no such tag `{t}` (docs/services.md)")));
                    }
                    all.push(t.to_owned());
                }
                alts.push(all);
            }
            if alts.is_empty() {
                return Err(self.err(node, format!("`{name}` names no tag")));
            }
            Ok(Some(alts))
        };
        Ok(Cond {
            when: parse("when")?,
            unless: parse("unless")?.unwrap_or_default(),
        })
    }

    /// A tag `choice=option` names a choice defined before it, or the
    /// officiant, and one of its options.
    fn choice_tag(&self, node: &KdlNode, choice: &str, option: &str) -> Result<(), Error> {
        let known = match self.chooses.get(choice) {
            Some(c) => c
                .options
                .iter()
                .any(|o| o.ids.iter().any(|id| id == option)),
            None if choice == "officiant" => ["priest", "deacon", "lay"].contains(&option),
            None => {
                return Err(self.err(
                    node,
                    format!("`{choice}={option}`: no choice `{choice}` before this"),
                ));
            }
        };
        if !known {
            return Err(self.err(
                node,
                format!("`{choice}={option}`: `{choice}` has no option `{option}`"),
            ));
        }
        Ok(())
    }

    fn body(&mut self, node: &KdlNode) -> Result<Vec<Node>, Error> {
        let mut out = Vec::new();
        for n in node.children().map(|c| c.nodes()).unwrap_or_default() {
            self.push_node(n, &mut out)?;
        }
        Ok(out)
    }

    fn node(&mut self, node: &KdlNode) -> Result<Node, Error> {
        let name = node.name().value();
        let text_block =
            |p: &Self, allowed: &[&str]| -> Result<(String, BTreeMap<String, KdlValue>), Error> {
                p.no_children(node)?;
                let props = p.props(node, allowed)?;
                Ok((p.one_arg(node)?, props))
            };
        let (block, props) = match name {
            "heading" => {
                let (t, props) = text_block(self, &[])?;
                (Block::Heading(t), props)
            }
            "subheading" => {
                let (t, props) = text_block(self, &[])?;
                (Block::Subheading(t), props)
            }
            "rubric" => {
                let (t, props) = text_block(self, &[])?;
                (Block::Rubric(t), props)
            }
            "text" | "people" => {
                let (text, props) = text_block(self, &[])?;
                let people = name == "people";
                (Block::Text { text, people }, props)
            }
            "sentence" => {
                let (text, props) = text_block(self, &["cite"])?;
                let cite = self
                    .text_prop(node, &props, "cite")?
                    .ok_or_else(|| self.err(node, "`sentence` needs `cite`"))?;
                (Block::Sentence { text, cite }, props)
            }
            "versicles" => {
                self.no_args(node)?;
                let props = self.props(node, &[])?;
                let mut lines = Vec::new();
                for child in node.children().map(|c| c.nodes()).unwrap_or_default() {
                    let who = child.name().value();
                    let role = Role::ALL
                        .iter()
                        .find(|(n, _)| *n == who)
                        .map(|(_, r)| *r)
                        .ok_or_else(|| self.err(child, format!("no such speaker `{who}`")))?;
                    self.no_children(child)?;
                    self.props(child, &[])?;
                    lines.push((role, self.one_arg(child)?));
                }
                if lines.is_empty() {
                    return Err(self.err(node, "`versicles` has no lines"));
                }
                (Block::Versicles(lines), props)
            }
            "canticle" | "psalm" if self.args(node).first().is_some_and(|v| v.is_integer()) => {
                self.no_children(node)?;
                let props = self.props(node, &[])?;
                let args = self.args(node);
                let n = args[0]
                    .as_integer()
                    .and_then(|n| u32::try_from(n).ok())
                    .filter(|_| args.len() == 1)
                    .ok_or_else(|| self.err(node, format!("`{name} <number>` takes one number")))?;
                let block = if name == "canticle" {
                    crate::texts::canticle(n)
                        .ok_or_else(|| self.err(node, format!("no canticle {n}")))?;
                    Block::BookCanticle(n)
                } else {
                    crate::texts::psalm(n)
                        .ok_or_else(|| self.err(node, format!("no psalm {n}")))?;
                    Block::BookPsalm(n.to_string())
                };
                (block, props)
            }
            // Some of a psalm's verses: `psalm "119:105–112"`.
            "psalm" => {
                self.no_children(node)?;
                let props = self.props(node, &[])?;
                let cited = self.one_arg(node)?;
                if crate::texts::cited_psalm(&cited).is_empty() {
                    return Err(self.err(node, format!("no psalm {cited}")));
                }
                (Block::BookPsalm(cited), props)
            }
            "canticle" => {
                self.no_children(node)?;
                let props = self.props(node, &["latin", "cite", "people"])?;
                let mut args = self.string_args(node)?;
                let text = args
                    .pop()
                    .ok_or_else(|| self.err(node, "`canticle` needs its text"))?;
                if args.len() > 1 {
                    return Err(self.err(node, "`canticle` takes a title and its text"));
                }
                let people = match props.get("people") {
                    None => false,
                    Some(v) => v
                        .as_bool()
                        .ok_or_else(|| self.err(node, "`people` is #true or #false"))?,
                };
                super::verses(&text).map_err(|m| self.err(node, m))?;
                let c = Canticle {
                    title: args.pop(),
                    latin: self.text_prop(node, &props, "latin")?,
                    cite: self.text_prop(node, &props, "cite")?,
                    people,
                    text,
                };
                (Block::Canticle(c), props)
            }
            "choose" => return self.choose(node),
            "person" => return self.person(node),
            "psalms" | "lesson" | "collect" | "hymn" | "sermon" | "reading" => {
                return self.slot(node);
            }
            _ => return Err(self.err(node, format!("no such part `{name}` (docs/services.md)"))),
        };
        for text in block.texts() {
            self.people_in(node, text)?;
        }
        Ok(Node::Block(block, self.cond(node, &props)?))
    }

    /// `person <name> label="…" forms="…"`.
    fn person(&mut self, node: &KdlNode) -> Result<Node, Error> {
        self.no_children(node)?;
        let props = self.props(node, &["label", "forms"])?;
        let cond = self.cond(node, &props)?;
        let name = self.one_arg(node)?;
        if self.people.contains_key(&name) {
            return Err(self.err(node, format!("a second person `{name}`")));
        }
        if self.chooses.contains_key(&name) {
            return Err(self.err(node, format!("`{name}` is a choice's name already")));
        }
        let label = self
            .text_prop(node, &props, "label")?
            .unwrap_or_else(|| name.clone());
        let mut forms: Vec<(&str, &str)> = Vec::new();
        for f in self
            .text_prop(node, &props, "forms")?
            .unwrap_or_default()
            .split_whitespace()
        {
            let form = people::FORMS
                .iter()
                .find(|(id, _)| *id == f)
                .ok_or_else(|| {
                    self.err(
                        node,
                        format!("no such form `{f}`: `man`, `woman` or `several`"),
                    )
                })?;
            if forms.contains(form) {
                return Err(self.err(node, format!("`forms` names `{f}` twice")));
            }
            forms.push(*form);
        }
        if forms.len() == 1 {
            return Err(self.err(node, "`forms` names two or more, or none"));
        }
        let choice = (!forms.is_empty()).then(|| Choose {
            name: name.clone(),
            label: label.clone(),
            options: [people::PRINTED]
                .iter()
                .chain(&forms)
                .map(|(id, label)| Opt {
                    ids: vec![(*id).to_owned()],
                    label: (*label).to_owned(),
                    cond: Cond::default(),
                    body: Vec::new(),
                    part: false,
                })
                .collect(),
            again: false,
        });
        if let Some(c) = &choice {
            self.chooses.insert(name.clone(), c.clone());
        }
        self.people.insert(name.clone(), forms.len());
        Ok(Node::Person(
            Person {
                name,
                label,
                forms: choice,
            },
            cond,
        ))
    }

    /// Checks the people a text names: each declared before, with a form
    /// for each of theirs.
    fn people_in(&mut self, node: &KdlNode, text: &str) -> Result<(), Error> {
        for piece in people::pieces(text).map_err(|m| self.err(node, m))? {
            let (who, forms) = match piece {
                Piece::Text(_) => continue,
                Piece::Name { who, mark } => {
                    if mark == "N.N." {
                        self.full.insert(who.to_owned());
                    }
                    (who, None)
                }
                Piece::Forms { who, forms, .. } => (who, Some(forms.len())),
            };
            // A choice's forms, one for each of its options.
            if let (Some(n), None, Some(c)) = (forms, self.people.get(who), self.chooses.get(who)) {
                if n != c.options.len() {
                    return Err(self.err(
                        node,
                        format!(
                            "`{who}` has {} options: a form for each, not {n}",
                            c.options.len()
                        ),
                    ));
                }
                continue;
            }
            let Some(&theirs) = self.people.get(who) else {
                return Err(self.err(node, format!("`{who}`: no `person {who}` before this")));
            };
            match forms {
                Some(_) if theirs == 0 => {
                    return Err(self.err(
                        node,
                        format!("`{who}` has no forms: `person {who} forms=\"…\"`"),
                    ));
                }
                Some(n) if n != theirs => {
                    return Err(self.err(
                        node,
                        format!("`{who}` takes {theirs} forms, one for each of theirs, not {n}"),
                    ));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn slot(&mut self, node: &KdlNode) -> Result<Node, Error> {
        let name = node.name().value();
        let allowed: &[&str] = match name {
            "hymn" => &["label"],
            "reading" => &["response", "cite"],
            _ => &[],
        };
        let props = self.props(node, allowed)?;
        let cond = self.cond(node, &props)?;
        let slot = match name {
            "psalms" => match self.one_arg(node)?.as_str() {
                "morning" => Slot::Psalms(Office::Morning),
                "evening" => Slot::Psalms(Office::Evening),
                _ => return Err(self.err(node, "`psalms` is `morning` or `evening`")),
            },
            "lesson" => match self.one_arg(node)?.as_str() {
                "first" => Slot::Lesson(Reading::First),
                "second" => Slot::Lesson(Reading::Second),
                "third" => Slot::Lesson(Reading::Third),
                _ => return Err(self.err(node, "`lesson` is `first`, `second` or `third`")),
            },
            "collect" => match self.string_args(node)?.as_slice() {
                [] => Slot::Collect(Language::Contemporary),
                [l] if l == "contemporary" => Slot::Collect(Language::Contemporary),
                [l] if l == "traditional" => Slot::Collect(Language::Traditional),
                [id] if crate::texts::collect(id).is_some() => Slot::NamedCollect(id.clone()),
                _ => {
                    return Err(self.err(
                        node,
                        "`collect` is `contemporary` (the default), `traditional`, or a collect's name (`at-baptism`)",
                    ));
                }
            },
            "sermon" => {
                self.no_args(node)?;
                Slot::Sermon
            }
            "reading" => {
                let Some(which) = Lection::from_name(&self.one_arg(node)?) else {
                    return Err(
                        self.err(node, "`reading` is `first`, `psalm`, `second` or `gospel`")
                    );
                };
                let cite = self.text_prop(node, &props, "cite")?;
                if let Some(c) = &cite {
                    // Or one for each option of a choice: `{choice: a|b|}`,
                    // none for an empty one.
                    self.people_in(node, c)?;
                    let cites = match people::pieces(c).map_err(|m| self.err(node, m))?.as_slice() {
                        [Piece::Text(""), Piece::Forms { forms, .. }, Piece::Text("")] => {
                            forms.iter().map(|f| (*f).to_owned()).collect()
                        }
                        [Piece::Text(c)] => vec![(*c).to_owned()],
                        _ => {
                            return Err(self.err(
                                node,
                                "`cite` is a citation, or a choice's: `{choice: one|other}`",
                            ));
                        }
                    };
                    for c in cites.iter().filter(|c| !c.is_empty()) {
                        let read = match which {
                            Lection::Psalm => crate::texts::typed_psalms(c).is_some(),
                            _ => crate::bible::cite_typed(c).is_some_and(|c| c.passage.is_some()),
                        };
                        if !read {
                            return Err(self.err(node, format!("`cite`: can't read `{c}`")));
                        }
                    }
                }
                Slot::Reading {
                    which,
                    response: self.text_prop(node, &props, "response")?,
                    cite,
                }
            }
            _ => {
                let name = self.one_arg(node)?;
                let label = self
                    .text_prop(node, &props, "label")?
                    .unwrap_or(name.clone());
                Slot::Hymn { name, label }
            }
        };
        Ok(Node::Slot(slot, cond, self.body(node)?))
    }

    fn choose(&mut self, node: &KdlNode) -> Result<Node, Error> {
        let props = self.props(node, &["label"])?;
        let cond = self.cond(node, &props)?;
        let name = self.one_arg(node)?;
        let children = node.children().map(|c| c.nodes()).unwrap_or_default();
        if children.is_empty() {
            // The same choice again, as made where it was defined.
            if props.contains_key("label") {
                return Err(self.err(node, "a repeated `choose` takes no label"));
            }
            let mut c = self.chooses.get(&name).cloned().ok_or_else(|| {
                self.err(
                    node,
                    format!("`choose {name}` has no options, and none came before"),
                )
            })?;
            c.again = true;
            return Ok(Node::Choose(c, cond));
        }
        let label = self
            .text_prop(node, &props, "label")?
            .unwrap_or_else(|| name.clone());
        let mut options = Vec::new();
        let mut seen = Vec::new();
        for child in children {
            self.option(child, false, &mut options, &mut seen)?;
        }
        if options.is_empty() {
            return Err(self.err(node, format!("`choose {name}` has no options")));
        }
        let c = Choose {
            name: name.clone(),
            label,
            options,
            again: false,
        };
        self.chooses.entry(name).or_insert_with(|| c.clone());
        Ok(Node::Choose(c, cond))
    }

    /// An `option` of a `choose`, or a shared part's options.
    fn option(
        &mut self,
        child: &KdlNode,
        part: bool,
        options: &mut Vec<Opt>,
        seen: &mut Vec<String>,
    ) -> Result<(), Error> {
        match child.name().value() {
            "option" => {}
            "include" => {
                self.include(child, true, &mut |p, n| p.option(n, true, options, seen))?;
                return Ok(());
            }
            _ => return Err(self.err(child, "a `choose` holds only `option`s")),
        }
        let props = self.props(child, &["label"])?;
        let ids = self.string_args(child)?;
        if ids.is_empty() {
            return Err(self.err(child, "an `option` needs a name"));
        }
        for id in &ids {
            if seen.contains(id) {
                return Err(self.err(child, format!("a second option `{id}`")));
            }
            seen.push(id.clone());
        }
        let label = self
            .text_prop(child, &props, "label")?
            .unwrap_or_else(|| ids[0].clone());
        options.push(Opt {
            cond: self.cond(child, &props)?,
            body: self.body(child)?,
            ids,
            label,
            part,
        });
        Ok(())
    }
}
