//! The witnesses' markup to lines of plain text: Wikisource's wikitext and
//! bcponline's HTML. Italic runs are kept between `ITALIC` and `ROMAN`, so a
//! check can leave out what the book prints as directions; a blank line is
//! the space between paragraphs or stanzas.

pub const ITALIC: char = '\u{2}';
pub const ROMAN: char = '\u{3}';
/// Begins a line bcponline indents: a verse's second half.
pub const INDENT: char = '\u{4}';

/// A line of a witness, and the printed page it's on, if known.
#[derive(Clone, Debug)]
pub struct Line {
    pub text: String,
    pub page: Option<u32>,
}

/// One Wikisource page's wikitext.
pub fn wikitext(page: u32, src: &str) -> Vec<Line> {
    let mut s = remove_between(src, "<noinclude>", "</noinclude>");
    s = remove_between(&s, "<ref>", "</ref>");
    s = remove_between(&s, "<!--", "-->");
    s = templates(&s);
    s = tables(&s);
    // Bold italic, then bold, then italic, which ends with its line.
    s = s.replace("'''''", "''").replace("'''", "");
    let mut marked = String::new();
    for line in s.lines() {
        let mut open = false;
        let mut rest = line;
        while let Some(i) = rest.find("''") {
            marked.push_str(&rest[..i]);
            marked.push(if open { ROMAN } else { ITALIC });
            open = !open;
            rest = &rest[i + 2..];
        }
        marked.push_str(rest);
        if open {
            marked.push(ROMAN);
        }
        marked.push('\n');
    }
    // In a poem, each line is a line; elsewhere a single newline is a space,
    // a blank line a new paragraph, and `<br>` a line break. Wikitext
    // indents with leading colons.
    let mut text = String::new();
    for (i, part) in marked.split("<poem>").enumerate() {
        let (poem, prose) = match part.split_once("</poem>") {
            Some((p, r)) if i > 0 => (p, r),
            _ => ("", part),
        };
        for l in poem.lines() {
            text.push_str(l.trim_start().trim_start_matches(':'));
            text.push('\n');
        }
        if !poem.is_empty() {
            text.push('\n');
        }
        for (j, para) in prose.split("\n\n").enumerate() {
            if j > 0 {
                text.push_str("\n\n");
            }
            let joined: Vec<&str> = para
                .lines()
                .map(|l| l.trim_start().trim_start_matches(':'))
                .collect();
            text.push_str(&br_to_newline(&joined.join(" ")));
        }
        text.push('\n');
    }
    lines(&strip_tags(&text), Some(page))
}

/// Wikitext's tables, as the versicles are set (a speaker's cell, then the
/// line's): each row a paragraph, its cells run together.
fn tables(s: &str) -> String {
    let mut out = String::new();
    for line in s.lines() {
        let t = line.trim_start();
        if t.starts_with("{|") || t.starts_with("|-") || t.starts_with("|}") {
            out.push('\n');
        } else if let Some(row) = t.strip_prefix('|') {
            // A cell's attributes, if any, end at its first single |.
            let cells: Vec<&str> = row
                .split("||")
                .map(|cell| cell.split_once('|').map_or(cell, |(_, text)| text))
                .collect();
            out.push_str(&cells.join(" "));
            out.push_str("\n\n");
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// bcponline's HTML, with its page footers giving the printed pages.
pub fn html(src: &str) -> Vec<Line> {
    // Newlines in HTML are spaces.
    let src = src.replace(['\r', '\n', '\t'], " ");
    let mut s = remove_between(&src, "<head>", "</head>");
    s = remove_between(&s, "<!--", "-->");
    s = remove_between(&s, "<p class=\"topmenu\"", "</p>");
    // Rubrics are set in italics in the book, and in a class here, as is
    // who says a versicle.
    while let Some(i) = s.find("<p class=\"rubric\" ") {
        let j = s[i..].find('>').map_or(s.len(), |j| i + j);
        s.replace_range(i..j, "<p class=\"rubric\"");
    }
    s = wrap_between(&s, "<p class=\"rubric\">", "</p>", "<p><em>", "</em></p>");
    // Holy Baptism's speakers are in classes of their own.
    for class in ["vrpeople", "rubric", "padrubric", "qanda", "padqanda"] {
        s = wrap_between(
            &s,
            &format!("<td class=\"{class}\">"),
            "</td>",
            "<td><em>",
            "</em></td>",
        );
    }
    s = wrap_between(&s, "<span class=\"pslatin\">", "</span>", "<em>", "</em>");
    // A line break followed by a deep indent is the printed column's wrap.
    let mut t = String::new();
    let mut rest = s.as_str();
    while let Some(i) = find_br(rest) {
        t.push_str(&rest[..i.0]);
        rest = &rest[i.1..];
        let after = rest.trim_start_matches(char::is_whitespace);
        let nbsp = after
            .as_bytes()
            .chunks(6)
            .take_while(|c| *c == b"&nbsp;")
            .count();
        // A wrap is followed by text; a heading's next line by its markup.
        let wraps = !after[nbsp * 6..].starts_with('<');
        match nbsp {
            8.. if wraps => t.push(' '),
            2.. => {
                t.push('\n');
                t.push(INDENT);
            }
            _ => t.push('\n'),
        }
    }
    t.push_str(rest);
    let mut out = String::new();
    let mut rest = t.as_str();
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find('>') else { break };
        let tag = &rest[i + 1..i + j];
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let closing = tag.starts_with('/');
        match name.as_str() {
            "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "table" | "hr" => {
                out.push_str("\n\n")
            }
            "tr" | "li" => out.push('\n'),
            "td" if closing => out.push(' '),
            "em" | "i" => out.push(if closing { ROMAN } else { ITALIC }),
            _ => {}
        }
        // Mark the page footers, to number the lines above them.
        if (tag.contains("class=\"rightfoot\"") || tag.contains("class=\"leftfoot\"")) && !closing {
            out.push_str("\n\u{1}");
        }
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    let mut all = lines(&decode(&out), None);
    // Footers: "<em>Psalm 1</em> 585"; the lines since the last one are on that page.
    let mut start = 0;
    let mut i = 0;
    while i < all.len() {
        if let Some(f) = all[i].text.strip_prefix('\u{1}') {
            // The number outside the italics: the title may have one too.
            let page = without_italics(f)
                .split(|c: char| !c.is_ascii_digit())
                .find(|w| !w.is_empty())
                .and_then(|w| w.parse().ok());
            for l in &mut all[start..i] {
                l.page = page;
            }
            all.remove(i);
            start = i;
        } else {
            i += 1;
        }
    }
    // One blank line between paragraphs, none at the ends.
    let mut out: Vec<Line> = Vec::new();
    for l in all {
        if !l.text.is_empty() || out.last().is_some_and(|p| !p.text.is_empty()) {
            out.push(l);
        }
    }
    if out.last().is_some_and(|l| l.text.is_empty()) {
        out.pop();
    }
    out
}

/// The text with its italic runs left out.
pub fn without_italics(s: &str) -> String {
    let mut out = String::new();
    let mut italic = false;
    for c in s.chars() {
        match c {
            ITALIC => italic = true,
            ROMAN => italic = false,
            c if !italic => out.push(c),
            _ => {}
        }
    }
    out
}

fn find_br(s: &str) -> Option<(usize, usize)> {
    let i = s.find("<br")?;
    let j = s[i..].find('>')?;
    Some((i, i + j + 1))
}

fn br_to_newline(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some((i, j)) = find_br(rest) {
        out.push_str(&rest[..i]);
        out.push('\n');
        rest = &rest[j..];
    }
    out.push_str(rest);
    out
}

/// Text split into trimmed lines with single spaces, entities decoded; runs
/// of blank lines kept as one.
fn lines(s: &str, page: Option<u32>) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    // Italics running over a line break: closed and reopened, so each line
    // stands alone.
    let mut italic = false;
    for l in decode(s).lines() {
        let mut text = String::new();
        if italic {
            text.push(ITALIC);
        }
        for c in l.chars() {
            match c {
                ITALIC if italic => continue,
                ROMAN if !italic => continue,
                ITALIC => italic = true,
                ROMAN => italic = false,
                _ => {}
            }
            text.push(c);
        }
        if italic {
            text.push(ROMAN);
        }
        // A space just inside the italics ("I present<em> N.</em>") is
        // moved out of them, not lost.
        let text = text
            .replace(&format!("{ITALIC}{ROMAN}"), "")
            .replace(ITALIC, &format!(" {ITALIC}"))
            .replace(ROMAN, &format!("{ROMAN} "));
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = text
            .replace(&format!("{ITALIC} "), &ITALIC.to_string())
            .replace(&format!(" {ROMAN}"), &ROMAN.to_string())
            .replace(&format!("{INDENT} "), &INDENT.to_string());
        let blank = text
            .chars()
            .all(|c| c == ITALIC || c == ROMAN || c == INDENT || c == ' ');
        if blank {
            if out.last().is_some_and(|l| !l.text.is_empty()) {
                out.push(Line {
                    text: String::new(),
                    page,
                });
            }
            continue;
        }
        out.push(Line { text, page });
    }
    out
}

fn strip_tags(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        match rest[i..].find('>') {
            Some(j) if rest[i + 1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/') => {
                rest = &rest[i + j + 1..]
            }
            _ => {
                out.push('<');
                rest = &rest[i + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn decode(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let Some(j) = tail.find(';').filter(|j| *j < 10) else {
            out.push('&');
            rest = &tail[1..];
            continue;
        };
        let name = &tail[1..j];
        let c = match name {
            "nbsp" => Some(' '),
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "mdash" => Some('—'),
            "ndash" => Some('–'),
            "rsquo" => Some('’'),
            "lsquo" => Some('‘'),
            "rdquo" => Some('”'),
            "ldquo" => Some('“'),
            "aelig" => Some('æ'),
            "AElig" => Some('Æ'),
            _ => name
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &tail[j + 1..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn remove_between(s: &str, open: &str, close: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find(open) {
        out.push_str(&rest[..i]);
        match rest[i..].find(close) {
            Some(j) => rest = &rest[i + j + close.len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Replaces `open`…`close` with `new_open`…`new_close`, keeping what's between.
fn wrap_between(s: &str, open: &str, close: &str, new_open: &str, new_close: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find(open) {
        out.push_str(&rest[..i]);
        let inner = &rest[i + open.len()..];
        match inner.find(close) {
            Some(j) => {
                out.push_str(new_open);
                out.push_str(&inner[..j]);
                out.push_str(new_close);
                rest = &inner[j + close.len()..];
            }
            None => {
                out.push_str(&rest[i..]);
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Expands templates, innermost first.
fn templates(s: &str) -> String {
    let mut s = s.to_owned();
    // Closings before `from` have no opening: left as they are.
    let mut from = 0;
    while let Some(close) = s[from..].find("}}").map(|c| c + from) {
        let Some(open) = s[..close].rfind("{{") else {
            from = close + 2;
            continue;
        };
        let inner = &s[open + 2..close];
        let mut parts = inner.split('|').map(str::trim);
        let name = parts.next().unwrap_or("").to_ascii_lowercase();
        let args: Vec<&str> = parts.filter(|a| !a.contains('=')).collect();
        let replacement = match name.as_str() {
            "sc" | "smallcaps" | "small-caps" | "small caps" => args.join(" ").to_uppercase(),
            "pline" => format!("{} ", args.first().unwrap_or(&"")),
            "em" | "gap" | "dhr" | "nop" | "hr" | "rule" | "clear" | "-" | "nbsp" => " ".to_owned(),
            // A table cell's style.
            "ts" => String::new(),
            n if n.starts_with('#') => String::new(),
            _ => args.last().map(|a| a.to_string()).unwrap_or_default(),
        };
        s.replace_range(open..close + 2, &replacement);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(lines: Vec<Line>) -> Vec<String> {
        lines.into_iter().map(|l| l.text).collect()
    }

    #[test]
    fn wikitext_lines() {
        let src = "<noinclude>head</noinclude>{{font-size|18.0pt|2}}{{em}}{{font-size-x|10.0pt|''Quare fremuerunt gentes?''}}\n\n{{pline|7|l}}Let me announce the decree of the {{sc|Lord}}: *<br>\n{{em}}he said to me,<br>\n:this day&#8209;have I.\n<noinclude>{{dhr}}foot</noinclude>";
        assert_eq!(
            texts(wikitext(586, src)),
            [
                "2 \u{2}Quare fremuerunt gentes?\u{3}",
                "",
                "7 Let me announce the decree of the LORD: *",
                "he said to me,",
                "this day\u{2011}have I.",
            ]
        );
    }

    #[test]
    fn table_cells_without_their_styles() {
        let src = "{|\n|-\n|{{ts|vtp}}|{{font-size-x|10.0pt|''People''}}{{em}}||And also with you.\n|-\n|width=50%|Kyrie eleison.\n|}";
        assert_eq!(
            texts(wikitext(357, src)),
            [
                "\u{2}People\u{3} And also with you.",
                "",
                "Kyrie eleison.",
                ""
            ]
        );
    }

    #[test]
    fn html_lines() {
        let src = "<p class=\"topmenu\">x</p><td>Happy are they of<br/>\n\t&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;the wicked, *<br/>\n&nbsp;&nbsp;&nbsp;&nbsp;nor the L<span style=\"font-size: small\">ORD</span>.</td><p class=\"rightfoot\"><em>Psalm 1</em>&nbsp;585</p><p>Next</p>";
        let l = html(src);
        assert_eq!(
            texts(l.clone()),
            [
                "Happy are they of the wicked, *",
                "\u{4}nor the LORD.",
                "",
                "Next"
            ]
        );
        assert_eq!(l[0].page, Some(585));
        assert_eq!(l[3].page, None);
    }
}
