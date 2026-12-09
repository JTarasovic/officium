//! The one-off import of Vittv's JSON into `data/bcp/*.kdl`: Vittv's words,
//! laid out in the printed lines bcponline keeps (the asterisks, the second
//! halves, the stanzas, the Latin titles and the parts of psalms). Once
//! imported, the KDL files are the text, corrected by hand: this is kept to
//! show where the text came from.

use std::fmt::Write as _;
use std::path::PathBuf;

use similar::{Algorithm, DiffOp, capture_diff_slices};

use crate::fetch;
use crate::markup::{self, INDENT, ITALIC, ROMAN};
use crate::tokens::{BREAK, words, words_at};

pub fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../officium-core/data/bcp")
}

pub fn run(what: &str, force: bool) -> Result<(), String> {
    let (name, text) = match what {
        "psalter" => ("psalter.kdl", psalter()?),
        "canticles" => ("canticles.kdl", canticles()?),
        "collects" => ("collects.kdl", collects(false)?),
        "collects-traditional" => ("collects-traditional.kdl", collects(true)?),
        _ => {
            return Err(format!(
                "import what? psalter, canticles, collects or collects-traditional, not `{what}`"
            ));
        }
    };
    let path = data_dir().join(name);
    if path.exists() && !force {
        return Err(format!(
            "{} exists, and has been corrected by hand since its import: --force to replace it",
            path.display()
        ));
    }
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    eprintln!("wrote {}", path.display());
    Ok(())
}

fn vittv(file: &str) -> Result<serde_json::Value, String> {
    let s = fetch::get(
        &format!("{}/{file}", fetch::VITTV),
        &format!("vittv/{file}"),
    )?;
    serde_json::from_str(&s).map_err(|e| format!("{file}: {e}"))
}

/// Vittv's `text` broken into the lines of `layout` (a witness's lines, ""
/// for the space between stanzas): one line out for each line in. The
/// asterisks and breaks are carried over where the words align.
fn lay_out(text: &str, layout: &[String]) -> Result<Vec<String>, String> {
    let ours = words_at(text);
    let a: Vec<&str> = ours.iter().map(|(_, w)| w.as_str()).collect();
    let mut theirs: Vec<String> = Vec::new();
    for l in layout {
        theirs.extend(words(l));
        theirs.push(BREAK.into());
    }
    let b: Vec<&str> = theirs.iter().map(String::as_str).collect();
    // Before which of our words each mark goes.
    let mut marks: Vec<(usize, &str)> = Vec::new();
    for op in capture_diff_slices(Algorithm::Myers, &a, &b) {
        let (at, len, new) = match op {
            DiffOp::Insert {
                old_index,
                new_index,
                new_len,
            } => (old_index, 0, &b[new_index..new_index + new_len]),
            DiffOp::Replace {
                old_index,
                old_len,
                new_index,
                new_len,
            } => (old_index, old_len, &b[new_index..new_index + new_len]),
            _ => continue,
        };
        let mut seen = 0;
        for t in new {
            match *t {
                BREAK | "*" => marks.push((at + seen.min(len), t)),
                _ => seen += 1,
            }
        }
    }
    let offset = |i: usize| ours.get(i).map_or(text.len(), |(o, _)| *o);
    let mut out = Vec::new();
    let mut line = String::new();
    let mut pos = 0;
    for (i, m) in marks {
        line.push_str(&text[pos..offset(i)]);
        pos = offset(i);
        if m == "*" {
            line = format!("{} *", line.trim_end());
        } else {
            out.push(line.split_whitespace().collect::<Vec<_>>().join(" "));
            line.clear();
        }
    }
    line.push_str(&text[pos..]);
    if !line.trim().is_empty() {
        out.push(line.split_whitespace().collect::<Vec<_>>().join(" "));
    }
    if out.len() != layout.len() {
        return Err(format!(
            "{} lines, laid out as {}:\n  {}\nagainst\n  {}",
            layout.len(),
            out.len(),
            layout.join("\n  "),
            out.join("\n  ")
        ));
    }
    Ok(out)
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// A text block: `"""`, the lines indented by `indent`, and `"""`.
fn block(lines: &[String], indent: usize) -> String {
    let pad = " ".repeat(indent);
    let mut out = String::from("\"\"\"\n");
    for l in lines {
        if l.is_empty() {
            out.push('\n');
        } else {
            let _ = writeln!(out, "{pad}{}", l.replace('\\', "\\\\"));
        }
    }
    let _ = write!(out, "{pad}\"\"\"");
    out
}

// The Psalter.

struct WPsalm {
    n: u32,
    parts: Vec<WPart>,
}

struct WPart {
    title: Option<String>,
    latin: Option<String>,
    verses: Vec<(u32, Vec<String>)>,
}

/// bcponline's Psalter, row by row: a psalm's number and Latin title, a
/// part's heading, or a verse.
fn bcponline_psalter() -> Result<Vec<WPsalm>, String> {
    let html = fetch::bcponline("Psalter/the_psalter.html")?;
    let mut out: Vec<WPsalm> = Vec::new();
    for row in html.split("<tr").skip(1) {
        let row = row.split("</tr>").next().unwrap_or("");
        let cells: Vec<&str> = row
            .split("<td")
            .skip(1)
            .map(|c| c.split("</td>").next().unwrap_or(""))
            .collect();
        let Some(content) = cells.last() else {
            continue;
        };
        let inner = content.split_once('>').map_or("", |(_, r)| r);
        let text = |s: &str| -> String {
            markup::html(s)
                .into_iter()
                .map(|l| l.text)
                .collect::<Vec<_>>()
                .join(" ")
        };
        let latin = || -> Option<String> {
            let (_, r) = inner.split_once("class=\"pslatin\">")?;
            let l = text(r.split("</span>").next()?);
            Some(l.trim().to_owned()).filter(|l| !l.is_empty())
        };
        if content.contains("class=\"psnum\"") {
            // The psalms are in order; the page's own numbers have slips.
            let n = out.len() as u32 + 1;
            out.push(WPsalm {
                n,
                parts: vec![WPart {
                    title: None,
                    latin: latin(),
                    verses: Vec::new(),
                }],
            });
        } else if content.contains("class=\"pslatin\"") || content.contains("<strong>") {
            let Some(p) = out.last_mut() else { continue };
            // The heading, up to the Latin: a `</strong>` may be missing.
            let title = inner
                .split_once("<strong>")
                .map(|(_, r)| text(r.split(['<']).next().unwrap_or("")))
                .unwrap_or_default();
            let title = title.replace(&format!("Psalm {}:", p.n), "");
            if title.trim().starts_with("Book ") {
                continue;
            }
            let part = WPart {
                title: Some(title.trim().to_owned()),
                latin: latin(),
                verses: Vec::new(),
            };
            let first = &p.parts[0];
            if p.parts.len() == 1 && first.verses.is_empty() && first.latin.is_none() {
                p.parts[0] = part;
            } else {
                p.parts.push(part);
            }
        } else if let Some(n) = cells
            .first()
            .and_then(|c| c.split_once('>'))
            .and_then(|(_, n)| n.trim().parse::<u32>().ok())
        {
            let p = out.last_mut().ok_or("a verse before any psalm")?;
            let lines = markup::html(inner)
                .into_iter()
                .map(|l| l.text.replace(INDENT, "").trim().to_owned())
                .filter(|l| !l.is_empty())
                .collect();
            p.parts.last_mut().unwrap().verses.push((n, lines));
        }
    }
    Ok(out)
}

fn psalter() -> Result<String, String> {
    let v = vittv("psalter.min.json")?;
    let layout = bcponline_psalter()?;
    if layout.len() != 150 {
        return Err(format!("bcponline has {} psalms", layout.len()));
    }
    let mut out =
        String::from("// The Psalter (BCP pp. 585–808). Its source and corrections: README.md.\n");
    let mut problems = Vec::new();
    for w in &layout {
        let verses: Vec<(u32, String)> = v[w.n.to_string()]["parts"]
            .as_array()
            .ok_or_else(|| format!("Vittv has no Psalm {}", w.n))?
            .iter()
            .flat_map(|p| p["verses"].as_object().into_iter().flatten())
            .map(|(n, t)| {
                (
                    n.parse().unwrap_or(0),
                    without_headings(t.as_str().unwrap_or("")),
                )
            })
            .collect();
        let count: usize = w.parts.iter().map(|p| p.verses.len()).sum();
        if count != verses.len() {
            problems.push(format!(
                "Psalm {}: {} verses in Vittv, {count} in bcponline",
                w.n,
                verses.len()
            ));
            continue;
        }
        let single = w.parts.len() == 1 && w.parts[0].title.is_none();
        let indent = if single { 4 } else { 8 };
        let mut parts = Vec::new();
        for part in &w.parts {
            let mut lines = Vec::new();
            for (n, layout) in &part.verses {
                let (_, text) = verses
                    .iter()
                    .find(|(m, _)| m == n)
                    .ok_or_else(|| format!("Vittv has no Psalm {}:{n}", w.n))?;
                let laid = lay_out(text, layout).unwrap_or_else(|e| {
                    problems.push(format!("Psalm {}:{n}: {e}", w.n));
                    vec![text.clone()]
                });
                let mut second = false;
                for (i, l) in laid.into_iter().enumerate() {
                    lines.push(match (i, second) {
                        (0, _) => format!("{n} {l}"),
                        (_, true) => format!("    {l}"),
                        _ => l.clone(),
                    });
                    second |= l.ends_with('*');
                }
            }
            let mut head = String::new();
            if let Some(t) = &part.title {
                let _ = write!(head, " {}", quote(t));
            }
            if let Some(l) = &part.latin {
                let _ = write!(head, " latin={}", quote(l));
            }
            parts.push((head, block(&lines, indent)));
        }
        if single {
            let (head, body) = &parts[0];
            let _ = writeln!(out, "\npsalm {}{head} {body}", w.n);
        } else {
            let _ = writeln!(out, "\npsalm {} {{", w.n);
            for (head, body) in parts {
                let _ = writeln!(out, "    part{head} {body}");
            }
            out.push_str("}\n");
        }
    }
    report(problems)?;
    Ok(out)
}

/// A verse without the E-text's headings after it: `*Second Day: Morning
/// Prayer*`, `<Book Two>`, the end-of-file line.
fn without_headings(text: &str) -> String {
    let mut t = text.trim();
    if let Some(i) = t.find("---") {
        t = t[..i].trim_end();
    }
    loop {
        if t.ends_with('>')
            && let Some(i) = t.rfind('<')
        {
            t = t[..i].trim_end();
        } else if t.ends_with("Prayer*")
            && let Some(i) = t[..t.len() - 1].rfind('*')
            && t[i..].contains("Day:")
        {
            t = t[..i].trim_end();
        } else {
            return t.to_owned();
        }
    }
}

fn report(problems: Vec<String>) -> Result<(), String> {
    if problems.is_empty() {
        return Ok(());
    }
    for p in &problems {
        eprintln!("{p}\n");
    }
    Err(format!("{} problems", problems.len()))
}

// The canticles.

struct WCanticle {
    n: u32,
    title: String,
    latin: Option<String>,
    cite: Option<String>,
    rubric: Option<String>,
    /// Each section's title, and its lines ("" between stanzas; a second
    /// half begins with INDENT).
    sections: Vec<(Option<String>, Vec<String>)>,
}

fn italic_only(s: &str) -> Option<String> {
    let t = s.trim();
    let inner = t.strip_prefix(ITALIC)?.strip_suffix(ROMAN)?;
    (!inner.contains(ITALIC)).then(|| inner.trim().to_owned())
}

/// Canticles `range` from one of bcponline's offices, each headed by its
/// number and `title(n)`, the last ending with the words `end`.
fn bcponline_canticles(
    page: &str,
    range: std::ops::RangeInclusive<u32>,
    title: &dyn Fn(u32) -> String,
    end: &[String],
) -> Result<Vec<WCanticle>, String> {
    let lines = markup::html(&fetch::bcponline(page)?);
    let mut out: Vec<WCanticle> = Vec::new();
    let mut next = *range.start();
    // Whether the lines since the heading are still the heading's.
    let mut heading = false;
    for l in lines {
        let t = l.text.trim().to_owned();
        let header = t
            .split_once(' ')
            .filter(|(n, _)| n.parse() == Ok(next) && range.contains(&next))
            .filter(|(_, rest)| {
                let first: Vec<String> = words(&title(next)).into_iter().take(3).collect();
                words(&rest.replace([ITALIC, ROMAN], "")).starts_with(&first)
            });
        if let Some((_, rest)) = header {
            // The title, then in italics the Latin and the citation.
            let (title, italics) = rest.split_once(ITALIC).unwrap_or((rest, ""));
            let mut runs = italics
                .split([ITALIC, ROMAN])
                .map(str::trim)
                .filter(|r| !r.is_empty())
                .map(str::to_owned);
            out.push(WCanticle {
                n: next,
                title: title.trim().to_owned(),
                latin: runs.next(),
                cite: runs.next(),
                rubric: None,
                sections: vec![(None, Vec::new())],
            });
            next += 1;
            heading = true;
            continue;
        }
        let Some(c) = out.last_mut() else { continue };
        if t.is_empty() {
            heading = false;
            let lines = &mut c.sections.last_mut().unwrap().1;
            if lines.last().is_some_and(|l| !l.is_empty()) {
                lines.push(String::new());
            }
            continue;
        }
        if let Some(i) = italic_only(&t.replace(INDENT, "")) {
            let i = i.replace([ITALIC, ROMAN], "");
            if heading && c.cite.is_none() {
                c.cite = Some(i);
            } else if i.len() > 40 && c.sections.len() == 1 && c.sections[0].1.is_empty() {
                c.rubric = Some(match c.rubric.take() {
                    Some(r) => format!("{r} {i}"),
                    None => i,
                });
            } else if i.len() <= 40 {
                let s = &mut c.sections;
                if s.len() == 1 && s[0].0.is_none() && s[0].1.is_empty() {
                    s[0].0 = Some(i);
                } else {
                    s.push((Some(i), Vec::new()));
                }
            } else {
                // A direction after the canticles: the end of them.
                if c.n == *range.end() {
                    break;
                }
            }
            continue;
        }
        heading = false;
        let last = c.n == *range.end() && words(&t).ends_with(end);
        c.sections.last_mut().unwrap().1.push(t);
        if last {
            break;
        }
    }
    for c in &mut out {
        for (_, lines) in &mut c.sections {
            while lines.last().is_some_and(|l| l.is_empty()) {
                lines.pop();
            }
        }
    }
    Ok(out)
}

fn canticles() -> Result<String, String> {
    let v = vittv("canticles.min.json")?;
    // The last words of a canticle.
    let end = |n: u32| -> Vec<String> {
        let last = v[n.to_string()]["sections"]
            .as_array()
            .and_then(|s| s.last())
            .and_then(|s| s["verses"].as_array())
            .and_then(|v| v.last())
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let w = words(last);
        w[w.len().saturating_sub(3)..].to_vec()
    };
    let title = |n: u32| v[n.to_string()]["title"].as_str().unwrap_or("").to_owned();
    let mut layout = bcponline_canticles("DailyOffice/mp1.html", 1..=7, &title, &end(7))?;
    layout.extend(bcponline_canticles(
        "DailyOffice/mp2.html",
        8..=21,
        &title,
        &end(21),
    )?);
    if layout.len() != 21 {
        return Err(format!("bcponline has {} canticles", layout.len()));
    }
    let mut out = String::from(
        "// The canticles (BCP pp. 47–53, 85–96). Their source and corrections: README.md.\n",
    );
    let mut problems = Vec::new();
    for w in &layout {
        if std::env::var_os("XTASK_DEBUG").is_some() {
            eprintln!(
                "{} {:?} {:?} {:?} {:?}",
                w.n, w.title, w.latin, w.cite, w.rubric
            );
            for (t, l) in &w.sections {
                eprintln!("  {t:?}: {} lines, first {:?}", l.len(), l.first());
            }
        }
        let c = &v[w.n.to_string()];
        let sections: Vec<String> = c["sections"]
            .as_array()
            .ok_or_else(|| format!("Vittv has no canticle {}", w.n))?
            .iter()
            .map(|s| {
                s["verses"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        if sections.len() != w.sections.len() {
            problems.push(format!(
                "Canticle {}: {} sections in Vittv, {} in bcponline",
                w.n,
                sections.len(),
                w.sections.len()
            ));
            continue;
        }
        let single = w.sections.len() == 1 && w.sections[0].0.is_none() && w.rubric.is_none();
        let indent = if single { 4 } else { 8 };
        let mut bodies = Vec::new();
        for (text, (title, layout)) in sections.iter().zip(&w.sections) {
            let plain: Vec<String> = layout.iter().map(|l| l.replace(INDENT, "")).collect();
            let laid = match lay_out(text, &plain) {
                Ok(l) => l,
                Err(e) => {
                    problems.push(format!("Canticle {}: {e}", w.n));
                    continue;
                }
            };
            let lines: Vec<String> = laid
                .into_iter()
                .zip(layout)
                .map(|(l, w)| {
                    if w.starts_with(INDENT) {
                        format!("    {l}")
                    } else {
                        l
                    }
                })
                .collect();
            bodies.push((title.clone(), block(&lines, indent)));
        }
        let mut head = format!("canticle {} {}", w.n, quote(&w.title));
        if let Some(l) = &w.latin {
            let _ = write!(head, " latin={}", quote(l));
        }
        if let Some(c) = &w.cite {
            let _ = write!(head, " cite={}", quote(c));
        }
        if single {
            let _ = writeln!(out, "\n{head} {}", bodies[0].1);
        } else {
            let _ = writeln!(out, "\n{head} {{");
            if let Some(r) = &w.rubric {
                let _ = writeln!(out, "    rubric {}", quote(r));
            }
            for (title, body) in bodies {
                let t = title.map(|t| format!(" {}", quote(&t))).unwrap_or_default();
                let _ = writeln!(out, "    section{t} {body}");
            }
            out.push_str("}\n");
        }
    }
    report(problems)?;
    Ok(out)
}

// The collects.

/// Our names for the collects of the church year and the Holy Days, by
/// Vittv's titles.
fn collect_id(title: &str) -> Option<String> {
    let t = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let ordinal = |w: &str| {
        [
            "First", "Second", "Third", "Fourth", "Fifth", "Sixth", "Seventh", "Eighth",
        ]
        .iter()
        .position(|o| *o == w)
        .map(|i| i + 1)
    };
    let (first, rest) = t.split_once(' ')?;
    if let Some(n) = ordinal(first) {
        let week = match rest.split(':').next()? {
            "Sunday of Advent" => "advent",
            "Sunday after Christmas Day" => "christmas",
            "Sunday after the Epiphany" => "after-epiphany",
            "Sunday in Lent" => "lent",
            "Sunday of Easter" => "easter",
            "Sunday after Pentecost" => return Some("trinity-sunday".into()),
            _ => return None,
        };
        return Some(format!("{week}-{n}"));
    }
    if let Some(n) = t.strip_prefix("Proper ") {
        return Some(format!("proper-{n}"));
    }
    let id = match t.as_str() {
        "The Nativity of Our Lord: Christmas Day" => "christmas-day",
        "The Holy Name" => "holy-name",
        "The Epiphany" => "the-epiphany",
        "Last Sunday after the Epiphany" => "last-epiphany",
        "Ash Wednesday" => "ash-wednesday",
        "Sunday of the Passion: Palm Sunday" => "palm-sunday",
        "Maundy Thursday" => "maundy-thursday",
        "Good Friday" => "good-friday",
        "Holy Saturday" => "holy-saturday",
        "Easter Day" => "easter-day",
        "Ascension Day" => "ascension-day",
        "The Day of Pentecost: Whitsunday" => "pentecost",
        "Saint Andrew" => "st-andrew",
        "Saint Thomas" => "st-thomas",
        "Saint Stephen" => "st-stephen",
        "Saint John" => "st-john",
        "The Holy Innocents" => "holy-innocents",
        "Confession of Saint Peter" => "confession-of-st-peter",
        "Conversion of Saint Paul" => "conversion-of-st-paul",
        "The Presentation" => "presentation",
        "Saint Matthias" => "st-matthias",
        "Saint Joseph" => "st-joseph",
        "The Annunciation" => "annunciation",
        "Saint Mark" => "st-mark",
        "Saint Philip and Saint James" => "st-philip-and-st-james",
        "The Visitation" => "visitation",
        "Saint Barnabas" => "st-barnabas",
        "The Nativity of Saint John the Baptist" => "nativity-of-st-john-the-baptist",
        "Saint Peter and Saint Paul" => "st-peter-and-st-paul",
        "Independence Day" => "independence-day",
        "Saint Mary Magdalene" => "st-mary-magdalene",
        "Saint James" => "st-james",
        "The Transfiguration" => "transfiguration",
        "Saint Mary the Virgin" => "st-mary-the-virgin",
        "Saint Bartholomew" => "st-bartholomew",
        "Holy Cross Day" => "holy-cross",
        "Saint Matthew" => "st-matthew",
        "Saint Michael and All Angels" => "st-michael",
        "Saint Luke" => "st-luke",
        "Saint James of Jerusalem" => "st-james-of-jerusalem",
        "Saint Simon and Saint Jude" => "st-simon-and-st-jude",
        "All Saint's Day" | "All Saints' Day" => "all-saints",
        "Thanksgiving Day" => "thanksgiving",
        _ => {
            // "Monday in Holy Week", "Saturday in Easter Week".
            let (day, week) = t.split_once(" in ")?;
            return matches!(week, "Holy Week" | "Easter Week").then(|| {
                format!("{}-in-{}", day, week)
                    .to_lowercase()
                    .replace(' ', "-")
            });
        }
    };
    Some(id.into())
}

/// Text wrapped at 76 columns, indented.
fn wrap(text: &str, indent: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for w in text.split_whitespace() {
        if !line.is_empty() && indent + line.len() + 1 + w.len() > 76 {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// The collects of the church year and the Holy Days: the contemporary
/// (pp. 211–246), or the traditional (pp. 159–210).
fn collects(traditional: bool) -> Result<String, String> {
    let v = vittv("collects.min.json")?;
    let (language, pages) = if traditional {
        ("traditional", "159–210")
    } else {
        ("contemporary", "211–246")
    };
    let mut out = format!(
        "// The collects of the church year and the Holy Days, {language}\n// (BCP pp. {pages}). Their source and corrections: README.md.\n",
    );
    let mut problems = Vec::new();
    for section in ["church-year", "holy-days"] {
        for c in v[language][section].as_array().into_iter().flatten() {
            let title = c["title"].as_str().unwrap_or("");
            let Some(id) = collect_id(title) else {
                problems.push(format!("no name for the collect `{title}`"));
                continue;
            };
            let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
            let text = c["text"].as_str().unwrap_or("");
            let _ = writeln!(
                out,
                "\ncollect {id} {} {}",
                quote(&title),
                block(&wrap(text, 4), 4)
            );
        }
    }
    report(problems)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laying_out() {
        let layout = [
            "Surely, it is God who saves me; *".to_owned(),
            "I will trust in him.".to_owned(),
            String::new(),
            "Glory to the Father: *".to_owned(),
            "as it was. Amen.".to_owned(),
        ];
        assert_eq!(
            lay_out(
                "Surely, it is God that saves me; I will trust in him. Glory to the Father: as it was. Amen.",
                &layout
            )
            .unwrap(),
            [
                "Surely, it is God that saves me; *",
                "I will trust in him.",
                "",
                "Glory to the Father: *",
                "as it was. Amen."
            ]
        );
    }

    #[test]
    fn collect_names() {
        assert_eq!(
            collect_id("First Sunday of Advent").as_deref(),
            Some("advent-1")
        );
        assert_eq!(
            collect_id("First Sunday after the Epiphany:  The Baptism of our Lord").as_deref(),
            Some("after-epiphany-1")
        );
        assert_eq!(collect_id("Proper 29").as_deref(), Some("proper-29"));
        assert_eq!(
            collect_id("Monday in Holy Week").as_deref(),
            Some("monday-in-holy-week")
        );
        assert_eq!(
            collect_id("First Sunday after Pentecost:  Trinity Sunday").as_deref(),
            Some("trinity-sunday")
        );
    }
}
