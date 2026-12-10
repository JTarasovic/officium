//! The Prayer Book's texts that services draw on: the Psalter, the
//! canticles and the collects, in KDL (`data/bcp/`, where their sources and
//! corrections are recorded).

use std::sync::LazyLock;

use kdl::{KdlDocument, KdlNode, KdlValue};

use crate::service::{Block, Error, Verse};

pub const PSALTER: &str = include_str!("../data/bcp/psalter.kdl");
pub const CANTICLES: &str = include_str!("../data/bcp/canticles.kdl");
pub const COLLECTS: &str = include_str!("../data/bcp/collects.kdl");
pub const COLLECTS_TRADITIONAL: &str = include_str!("../data/bcp/collects-traditional.kdl");

/// The language of a service and its collects: Rite Two's, or Rite One's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Contemporary,
    Traditional,
}

/// A psalm, whole or in its printed parts (Psalm 119's twenty-two, Psalm
/// 18's two).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Psalm {
    pub n: u32,
    pub parts: Vec<Part>,
}

/// A run of verses under an optional heading: a part of a psalm, or a section
/// of a canticle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub title: Option<String>,
    pub latin: Option<String>,
    pub verses: Vec<Verse>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canticle {
    pub n: u32,
    pub title: String,
    pub latin: Option<String>,
    pub cite: Option<String>,
    /// The direction printed before it.
    pub rubric: Option<String>,
    pub sections: Vec<Part>,
}

/// A collect, under its day's tag (`advent-1`, `st-john`), or another name
/// for those that belong to no day (`of-a-martyr`, `for-peace`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collect {
    pub id: String,
    pub title: String,
    pub text: String,
    /// The collects printed after it, "or this".
    pub alternatives: Vec<String>,
}

impl Psalm {
    /// The psalm to typeset: a block for each part, under its heading.
    pub fn blocks(&self) -> Vec<Block> {
        self.parts
            .iter()
            .map(|part| Block::Psalm {
                title: Some(match &part.title {
                    Some(t) => format!("Psalm {}: {t}", self.n),
                    None => format!("Psalm {}", self.n),
                }),
                latin: part.latin.clone(),
                cite: None,
                people: false,
                verses: part.verses.clone(),
            })
            .collect()
    }
}

impl Canticle {
    /// The canticle to typeset: its title, with each section under its own.
    pub fn blocks(&self) -> Vec<Block> {
        let head = |verses: Vec<Verse>| Block::Psalm {
            title: Some(self.title.clone()),
            latin: self.latin.clone(),
            cite: self.cite.clone(),
            people: false,
            verses,
        };
        match &self.sections[..] {
            [only] if only.title.is_none() => vec![head(only.verses.clone())],
            sections => std::iter::once(head(Vec::new()))
                .chain(sections.iter().map(|s| Block::Psalm {
                    title: s.title.clone(),
                    latin: None,
                    cite: None,
                    people: false,
                    verses: s.verses.clone(),
                }))
                .collect(),
        }
    }
}

pub fn psalter() -> &'static [Psalm] {
    static P: LazyLock<Vec<Psalm>> =
        LazyLock::new(|| parse_psalter(PSALTER).unwrap_or_else(|e| panic!("psalter.kdl:{e}")));
    &P
}

pub fn canticles() -> &'static [Canticle] {
    static C: LazyLock<Vec<Canticle>> = LazyLock::new(|| {
        parse_canticles(CANTICLES).unwrap_or_else(|e| panic!("canticles.kdl:{e}"))
    });
    &C
}

/// The contemporary collects (pp. 211–246).
pub fn collects() -> &'static [Collect] {
    static C: LazyLock<Vec<Collect>> =
        LazyLock::new(|| parse_collects(COLLECTS).unwrap_or_else(|e| panic!("collects.kdl:{e}")));
    &C
}

/// The collects in a language: the traditional are pp. 159–210, under the
/// same names as the contemporary.
pub fn collects_in(language: Language) -> &'static [Collect] {
    static T: LazyLock<Vec<Collect>> = LazyLock::new(|| {
        parse_collects(COLLECTS_TRADITIONAL)
            .unwrap_or_else(|e| panic!("collects-traditional.kdl:{e}"))
    });
    match language {
        Language::Contemporary => collects(),
        Language::Traditional => &T,
    }
}

pub fn psalm(n: u32) -> Option<&'static Psalm> {
    psalter().iter().find(|p| p.n == n)
}

pub fn canticle(n: u32) -> Option<&'static Canticle> {
    canticles().iter().find(|c| c.n == n)
}

pub fn collect(id: &str) -> Option<&'static Collect> {
    collect_in(id, Language::Contemporary)
}

pub fn collect_in(id: &str, language: Language) -> Option<&'static Collect> {
    collects_in(language).iter().find(|c| c.id == id)
}

/// `psalm <n> [latin=] """text"""`, or `psalm <n> { part [title] [latin=] """text""" }`.
pub fn parse_psalter(src: &str) -> Result<Vec<Psalm>, Error> {
    let r = Reader::new(src)?;
    let mut out = Vec::new();
    for node in r.doc.nodes() {
        r.named(node, "psalm")?;
        let mut args = r.args(node);
        let n = r.number(node, args.next())?;
        let parts = match node.children() {
            None => vec![r.part(node, args, true)?],
            Some(_) => {
                r.props(node, &[])?;
                r.no_more(node, args)?;
                r.children(node)
                    .map(|c| {
                        r.named(c, "part")?;
                        r.part(c, r.args(c), true)
                    })
                    .collect::<Result<_, _>>()?
            }
        };
        out.push(Psalm { n, parts });
    }
    Ok(out)
}

/// `canticle <n> "Title" [latin=] [cite=] """text"""`, or with children
/// `rubric "…"` and `section [title] """text"""`.
pub fn parse_canticles(src: &str) -> Result<Vec<Canticle>, Error> {
    let r = Reader::new(src)?;
    let mut out = Vec::new();
    for node in r.doc.nodes() {
        r.named(node, "canticle")?;
        let mut args = r.args(node);
        let n = r.number(node, args.next())?;
        let title = r.string(node, args.next(), "its title")?;
        let props = r.props(node, &["latin", "cite"])?;
        let (latin, cite) = (props[0].clone(), props[1].clone());
        let mut rubric = None;
        let sections = match node.children() {
            None => {
                let text = r.string(node, args.next(), "its text")?;
                r.no_more(node, args)?;
                vec![Part {
                    title: None,
                    latin: None,
                    verses: r.verses(node, &text, false)?,
                }]
            }
            Some(_) => {
                r.no_more(node, args)?;
                let mut sections = Vec::new();
                for c in r.children(node) {
                    match c.name().value() {
                        "rubric" if sections.is_empty() && rubric.is_none() => {
                            let mut a = r.args(c);
                            rubric = Some(r.string(c, a.next(), "its text")?);
                            r.no_more(c, a)?;
                        }
                        "section" => sections.push(r.part(c, r.args(c), false)?),
                        other => return Err(r.err(c, format!("no `{other}` here"))),
                    }
                }
                sections
            }
        };
        out.push(Canticle {
            n,
            title,
            latin,
            cite,
            rubric,
            sections,
        });
    }
    Ok(out)
}

/// `collect <id> "Title" """text"""`, with children `or """text"""` for the
/// collects printed after it, "or this".
pub fn parse_collects(src: &str) -> Result<Vec<Collect>, Error> {
    let r = Reader::new(src)?;
    let mut out: Vec<Collect> = Vec::new();
    for node in r.doc.nodes() {
        r.named(node, "collect")?;
        r.props(node, &[])?;
        let mut args = r.args(node);
        let id = r.string(node, args.next(), "its name")?;
        if out.iter().any(|c| c.id == id) {
            return Err(r.err(node, format!("a second collect `{id}`")));
        }
        let title = r.string(node, args.next(), "its title")?;
        let text = r.string(node, args.next(), "its text")?;
        r.no_more(node, args)?;
        let prose = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut alternatives = Vec::new();
        for c in r.children(node) {
            r.named(c, "or")?;
            let mut a = r.args(c);
            alternatives.push(prose(&r.string(c, a.next(), "its text")?));
            r.no_more(c, a)?;
        }
        out.push(Collect {
            id,
            title,
            text: prose(&text),
            alternatives,
        });
    }
    Ok(out)
}

struct Reader<'a> {
    src: &'a str,
    doc: KdlDocument,
}

impl<'a> Reader<'a> {
    fn new(src: &'a str) -> Result<Self, Error> {
        let doc = KdlDocument::parse_v2(src).map_err(|e| {
            let d = e.diagnostics.first();
            let message = d
                .and_then(|d| d.message.clone().or(d.help.clone()))
                .unwrap_or_else(|| "not valid KDL".into());
            Error::at(src, d.map_or(0, |d| d.span.offset()), message)
        })?;
        Ok(Self { src, doc })
    }

    fn err(&self, node: &KdlNode, message: impl Into<String>) -> Error {
        Error::at(self.src, node.span().offset(), message.into())
    }

    fn named(&self, node: &KdlNode, name: &str) -> Result<(), Error> {
        match node.name().value() {
            n if n == name => Ok(()),
            n => Err(self.err(node, format!("expected `{name}`, not `{n}`"))),
        }
    }

    fn args<'n>(&self, node: &'n KdlNode) -> impl Iterator<Item = &'n KdlValue> + use<'n> {
        node.entries()
            .iter()
            .filter(|e| e.name().is_none())
            .map(|e| e.value())
    }

    fn children<'n>(&self, node: &'n KdlNode) -> impl Iterator<Item = &'n KdlNode> + use<'n> {
        node.children().into_iter().flat_map(|d| d.nodes())
    }

    fn no_more<'n>(
        &self,
        node: &KdlNode,
        mut args: impl Iterator<Item = &'n KdlValue>,
    ) -> Result<(), Error> {
        match args.next() {
            None => Ok(()),
            Some(v) => Err(self.err(node, format!("an extra value {v}"))),
        }
    }

    fn number(&self, node: &KdlNode, v: Option<&KdlValue>) -> Result<u32, Error> {
        v.and_then(|v| v.as_integer())
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| self.err(node, "expected its number"))
    }

    fn string(&self, node: &KdlNode, v: Option<&KdlValue>, what: &str) -> Result<String, Error> {
        v.and_then(|v| v.as_string())
            .map(str::to_owned)
            .ok_or_else(|| self.err(node, format!("expected {what}, a string")))
    }

    /// The node's properties, all strings, in the order of `allowed`.
    fn props(&self, node: &KdlNode, allowed: &[&str]) -> Result<Vec<Option<String>>, Error> {
        let mut out = vec![None; allowed.len()];
        for e in node.entries() {
            let Some(name) = e.name() else { continue };
            let i = allowed
                .iter()
                .position(|a| *a == name.value())
                .ok_or_else(|| self.err(node, format!("no property `{}` here", name.value())))?;
            out[i] = Some(self.string(node, Some(e.value()), name.value())?);
        }
        Ok(out)
    }

    /// `[title] [latin=] """text"""`.
    fn part<'n>(
        &self,
        node: &'n KdlNode,
        args: impl Iterator<Item = &'n KdlValue>,
        numbered: bool,
    ) -> Result<Part, Error> {
        let latin = self.props(node, &["latin"])?.remove(0);
        let mut args: Vec<_> = args.collect();
        let text = self.string(node, args.pop(), "its text")?;
        let title = match args.as_slice() {
            [] => None,
            [t] => Some(self.string(node, Some(t), "its title")?),
            _ => return Err(self.err(node, "a title and the text, no more")),
        };
        if node.children().is_some() {
            return Err(self.err(node, "no children here"));
        }
        Ok(Part {
            title,
            latin,
            verses: self.verses(node, &text, numbered)?,
        })
    }

    fn verses(&self, node: &KdlNode, text: &str, numbered: bool) -> Result<Vec<Verse>, Error> {
        let v = if numbered {
            crate::service::numbered_verses(text)
        } else {
            crate::service::verses(text)
        };
        v.map_err(|m| self.err(node, m))
    }
}

/// A psalm as the lectionary appoints it: `"146"`, `"[100]"` (which may be
/// left out), `"21:1–7(8–14)"` (the verses in parentheses may be). All of
/// it is printed.
pub fn cited_psalm(cited: &str) -> Vec<Block> {
    let bare = cited.trim_matches(['[', ']']);
    let (n, verses) = match bare.split_once(':') {
        Some((n, v)) => (n, Some(v)),
        None => (bare, None),
    };
    let Some(p) = n.parse().ok().and_then(psalm) else {
        return Vec::new();
    };
    let Some(verses) = verses else {
        return p.blocks();
    };
    let ranges = verse_ranges(verses);
    let wanted = |v: u32| ranges.iter().any(|r| r.contains(&v));
    let mut blocks = Vec::new();
    for (part, block) in p.parts.iter().zip(p.blocks()) {
        if !part.verses.iter().any(|v| v.n.is_some_and(wanted)) {
            continue;
        }
        if let Block::Psalm {
            title,
            latin,
            people,
            ..
        } = block
        {
            blocks.push(Block::Psalm {
                title,
                latin,
                cite: Some(format!("{n}:{verses}")),
                people,
                verses: part
                    .verses
                    .iter()
                    .filter(|v| v.n.is_some_and(wanted))
                    .cloned()
                    .collect(),
            });
        }
    }
    blocks
}

/// `"1–7(8–14)31–38"`: every range, those in parentheses too.
fn verse_ranges(s: &str) -> Vec<std::ops::RangeInclusive<u32>> {
    // A half verse ("37b") is the whole verse: the Psalter's are whole.
    let n = |s: &str| s.trim().trim_end_matches(['a', 'b']).parse().ok();
    s.split(['(', ')', ','])
        .filter_map(|r| {
            let r = r.trim();
            let (a, b) = r.split_once(['–', '-']).unwrap_or((r, r));
            Some(n(a)?..=n(b)?)
        })
        .collect()
}

/// The psalms a user typed, each as `cited_psalm` takes it: "Psalm 23",
/// "Ps. 119:1-8", "Psalms 42; 43", "42 and 43", "Psalm 22:1-11 (12-21)";
/// or `None` if any of them can't be read.
pub fn typed_psalms(typed: &str) -> Option<Vec<String>> {
    let lower = typed.trim().to_lowercase();
    let rest = ["psalms", "psalm", "pss", "ps"]
        .iter()
        .find_map(|p| lower.strip_prefix(p))
        .unwrap_or(&lower);
    let rest = rest.strip_prefix('.').unwrap_or(rest);
    let mut out = Vec::new();
    for part in rest.split(';').flat_map(|p| p.split(" and ")) {
        let part: String = part.split_whitespace().collect();
        // With no verses, a comma lists psalms: "42, 43".
        let psalms: Vec<&str> = if part.contains(':') {
            vec![part.as_str()]
        } else {
            part.split(',').collect()
        };
        for p in psalms {
            let p = p.replace('-', "–");
            let (n, verses) = match p.split_once(':') {
                Some((n, v)) => (n, Some(v)),
                None => (p.as_str(), None),
            };
            n.parse().ok().and_then(psalm)?;
            if verses.is_some_and(|v| verse_ranges(v).is_empty()) {
                return None;
            }
            out.push(p.clone());
        }
    }
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn psalms_in_part() {
        let b = cited_psalm("21:1–7(8–14)");
        let Block::Psalm { verses, cite, .. } = &b[0] else {
            panic!()
        };
        assert_eq!(verses.len(), 14);
        assert_eq!(cite.as_deref(), Some("21:1–7(8–14)"));
        // Psalm 119:1–24: three of its parts.
        assert_eq!(cited_psalm("119:1–24").len(), 3);
        assert_eq!(cited_psalm("[100]").len(), 1);
        // A half verse is the whole verse.
        let Block::Psalm { verses, .. } = &cited_psalm("104:25–35,37b")[0] else {
            panic!()
        };
        assert_eq!(verses.len(), 12);
    }

    #[test]
    fn psalms_as_typed() {
        let typed = |s| typed_psalms(s);
        assert_eq!(typed("Psalm 23"), Some(vec!["23".into()]));
        assert_eq!(typed(" ps. 119:1-8 "), Some(vec!["119:1–8".into()]));
        assert_eq!(typed("Psalms 42; 43"), Some(vec!["42".into(), "43".into()]));
        assert_eq!(typed("42, 43"), Some(vec!["42".into(), "43".into()]));
        assert_eq!(
            typed("Psalm 42 and 43"),
            Some(vec!["42".into(), "43".into()])
        );
        assert_eq!(
            typed("Psalm 22:1-11 (12-21)"),
            Some(vec!["22:1–11(12–21)".into()])
        );
        assert_eq!(
            typed("Psalm 104:25-35, 37b"),
            Some(vec!["104:25–35,37b".into()])
        );
        assert_eq!(typed("Psalm 151"), None);
        assert_eq!(typed("Psalm twenty-three"), None);
        assert_eq!(typed("Psalm 23:x"), None);
        assert_eq!(typed(""), None);
    }

    #[test]
    fn the_texts_parse() {
        assert_eq!(psalter().len(), 150);
        assert_eq!(canticles().len(), 21);
        assert!(!collects().is_empty());
    }

    #[test]
    fn psalms_and_verses_are_numbered_in_order() {
        for (i, p) in psalter().iter().enumerate() {
            assert_eq!(p.n as usize, i + 1);
            let ns: Vec<u32> = p
                .parts
                .iter()
                .flat_map(|part| &part.verses)
                .map(|v| v.n.expect("numbered"))
                .collect();
            let expected: Vec<u32> = (1..=ns.len() as u32).collect();
            assert_eq!(ns, expected, "Psalm {}", p.n);
        }
        for (i, c) in canticles().iter().enumerate() {
            assert_eq!(c.n as usize, i + 1);
        }
    }

    #[test]
    fn every_verse_has_both_halves() {
        for p in psalter() {
            for v in p.parts.iter().flat_map(|part| &part.verses) {
                assert!(
                    !v.first.is_empty() && !v.second.is_empty(),
                    "Psalm {}:{}",
                    p.n,
                    v.n.unwrap()
                );
            }
        }
    }

    #[test]
    fn every_day_with_a_collect_has_one() {
        use crate::calendar::HolyDay;
        use crate::service::holy_day_tag;
        let mut ids: Vec<String> = HolyDay::ALL.iter().map(|h| holy_day_tag(*h)).collect();
        for (week, n) in [
            ("advent", 1..=4),
            ("christmas", 1..=2),
            ("after-epiphany", 1..=8),
            ("lent", 1..=5),
            ("easter", 2..=7),
            ("proper", 1..=29),
        ] {
            ids.extend(n.map(|n| format!("{week}-{n}")));
        }
        for d in ["monday", "tuesday", "wednesday"] {
            ids.push(format!("{d}-in-holy-week"));
        }
        for d in [
            "monday",
            "tuesday",
            "wednesday",
            "thursday",
            "friday",
            "saturday",
        ] {
            ids.push(format!("{d}-in-easter-week"));
        }
        ids.extend(
            [
                "christmas-day",
                "the-epiphany",
                "last-epiphany",
                "ash-wednesday",
                "palm-sunday",
                "maundy-thursday",
                "good-friday",
                "holy-saturday",
                "easter-day",
                "ascension-day",
                "pentecost",
                "trinity-sunday",
            ]
            .map(String::from),
        );
        for language in [Language::Contemporary, Language::Traditional] {
            let missing: Vec<&String> = ids
                .iter()
                .filter(|id| collect_in(id, language).is_none())
                .collect();
            assert!(
                missing.is_empty(),
                "{language:?}: no collect for {missing:?}"
            );
            // And those for Various Occasions a service names.
            let occasions = ["at-baptism"];
            assert_eq!(
                collects_in(language)
                    .iter()
                    .filter(|c| !occasions.contains(&c.id.as_str()))
                    .count(),
                ids.len(),
                "{language:?}: a collect for no day"
            );
            let christmas = collect_in("christmas-day", language).unwrap();
            assert_eq!(christmas.alternatives.len(), 2, "{language:?}");
        }
    }

    #[test]
    fn a_psalm_in_parts() {
        let src = r#"
psalm 1 latin="Beatus vir" """
    1 Happy are they *
        nor lingered,
        nor sat!
    2 Their delight,
    and more, *
        day and night.
    """
psalm 2 {
    part "Aleph" latin="Beati immaculati" """
        1 Happy *
            are they.
        """
    part "Beth" """
        2 How *
            shall.
        """
}
"#;
        let p = parse_psalter(src).unwrap();
        assert_eq!(p[0].parts[0].latin.as_deref(), Some("Beatus vir"));
        let v = &p[0].parts[0].verses;
        assert_eq!(v[0].second, ["nor lingered,", "nor sat!"]);
        assert_eq!(v[1].first, ["Their delight,", "and more,"]);
        assert_eq!(p[1].parts[1].title.as_deref(), Some("Beth"));
        assert_eq!(p[1].parts[1].verses[0].n, Some(2));

        let e = parse_psalter("psalm 1 \"\"\"\n    Happy *\n        are they.\n    \"\"\"")
            .unwrap_err();
        assert!(e.message.contains("without its number"), "{e}");
    }
}
