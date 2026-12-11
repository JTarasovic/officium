//! The service as a Word document, from the same data the office template
//! reads. Its look is in paragraph and character styles, so a change made
//! to a style in Word carries through the whole service; paragraphs carry
//! only their style and what keeps them together on a page.

use std::fmt::Write as _;
use std::io::{Cursor, Write as _};

use serde::Deserialize;
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

use crate::Error;
use crate::bible::{Form, Line, Paragraph, Run};
use crate::service::{Block, Verse, Versicle};

/// The office template's data, as far as the document uses it.
#[derive(Deserialize)]
struct Data {
    paper: String,
    title: String,
    #[serde(default)]
    day: String,
    blocks: Vec<Block>,
    #[serde(default)]
    acknowledgments: Vec<String>,
}

/// A service, given as the office template's JSON data, as a .docx: on
/// Letter, or on half-letter pages for Word to print as a booklet.
pub fn docx(service: &serde_json::Value) -> Result<Vec<u8>, Error> {
    let data = Data::deserialize(service).map_err(|e| Error(vec![e.to_string()]))?;
    let page = match data.paper.as_str() {
        "letter" => Page::LETTER,
        "half-letter" => Page::HALF_LETTER,
        other => return Err(Error(vec![format!("unknown paper: {other}")])),
    };

    let mut doc = Body::default();
    doc.title(&data);
    // The last block keeps with the acknowledgments, so they never stand
    // alone on a page.
    let acks = data.acknowledgments.len();
    let last = data.blocks.len().saturating_sub(1);
    for (i, b) in data.blocks.iter().enumerate() {
        doc.keep = acks > 0 && i == last;
        doc.block(b);
    }
    doc.keep = false;
    for (i, a) in data.acknowledgments.iter().enumerate() {
        let mut links = std::mem::take(&mut doc.links);
        doc.p(ACKNOWLEDGMENT, i + 1 < acks, |o| linked(o, a, &mut links));
        doc.links = links;
    }

    let parts: [(&str, String); 8] = [
        ("[Content_Types].xml", CONTENT_TYPES.to_owned()),
        ("_rels/.rels", ROOT_RELS.to_owned()),
        ("docProps/core.xml", core(&data.title)),
        ("word/_rels/document.xml.rels", document_rels(&doc.links)),
        ("word/document.xml", document(&doc.xml, &page)),
        ("word/styles.xml", styles(&page)),
        ("word/settings.xml", SETTINGS.to_owned()),
        ("word/footer1.xml", FOOTER.to_owned()),
    ];
    let zip_error = |e: zip::result::ZipError| Error(vec![e.to_string()]);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, xml) in parts {
        zip.start_file(name, options).map_err(zip_error)?;
        zip.write_all(xml.as_bytes())
            .map_err(|e| Error(vec![e.to_string()]))?;
    }
    Ok(zip.finish().map_err(zip_error)?.into_inner())
}

/// A page and the type set on it, in twips (a twentieth of a point).
struct Page {
    width: u32,
    height: u32,
    margin_x: u32,
    margin_y: u32,
    footer: u32,
    /// The text's size, in half-points.
    size: u32,
    /// The speaker's column, in ems: wide enough for "Officiant".
    speaker: f32,
}

impl Page {
    const LETTER: Page = Page {
        width: 12240,
        height: 15840,
        margin_x: 1440,
        margin_y: 1440,
        footer: 720,
        size: 24,
        speaker: 5.2,
    };
    const HALF_LETTER: Page = Page {
        width: 7920,
        height: 12240,
        margin_x: 792,
        margin_y: 864,
        footer: 432,
        size: 21,
        speaker: 4.2,
    };

    /// Ems in twips.
    fn em(&self, ems: f32) -> u32 {
        (ems * self.size as f32 * 10.0).round() as u32
    }
}

// The styles, by id. Word's own (Title, Heading 1, ...) keep their ids and
// names, so they show in the navigation pane and the style gallery.
const TITLE: &str = "Title";
const SUBTITLE: &str = "Subtitle";
const HEADING: &str = "Heading1";
const SUBHEADING: &str = "Heading2";
const RUBRIC: &str = "Rubric";
const PRAYER: &str = "Prayer";
const LINES: &str = "Lines";
const SENTENCE: &str = "Sentence";
const SENTENCE_CITATION: &str = "SentenceCitation";
const VERSICLE: &str = "Versicle";
const SUFFRAGE: &str = "Suffrage";
const PSALM_TITLE: &str = "PsalmTitle";
const LESSON_TITLE: &str = "LessonTitle";
const ANNOUNCEMENT: &str = "Announcement";
const LESSON: &str = "Lesson";
const LESSON_HEADING: &str = "LessonHeading";
const POETRY: &str = "Poetry";
const HYMN: &str = "Hymn";
const SERMON: &str = "Sermon";
const ACKNOWLEDGMENT: &str = "Acknowledgment";

// Character styles.
const PEOPLE: &str = "People";
const SPEAKER: &str = "Speaker";
const CITATION: &str = "Citation";
const LATIN: &str = "Latin";
const VERSE_NUMBER: &str = "VerseNumber";
const LESSON_VERSE: &str = "LessonVerse";
const DIVINE_NAME: &str = "DivineName";
const INLINE_RUBRIC: &str = "InlineRubric";
const HYMN_NUMBER: &str = "HymnNumber";
const HYPERLINK: &str = "Hyperlink";

/// A psalm's styles (numbered verses) or a canticle's: the lines of a
/// verse's first half, the same for a verse that starts a group, and the
/// indented lines of its second half.
struct Verses {
    verse: (&'static str, &'static str),
    stanza: (&'static str, &'static str),
    indent: (&'static str, &'static str),
}

const PSALM: Verses = Verses {
    verse: ("PsalmVerse", "Psalm Verse"),
    stanza: ("PsalmStanza", "Psalm Stanza"),
    indent: ("PsalmIndent", "Psalm Indent"),
};
const CANTICLE: Verses = Verses {
    verse: ("CanticleVerse", "Canticle Verse"),
    stanza: ("CanticleStanza", "Canticle Stanza"),
    indent: ("CanticleIndent", "Canticle Indent"),
};

/// The document's body, as WordprocessingML.
#[derive(Default)]
struct Body {
    xml: String,
    /// Keeps every paragraph on the page with the next.
    keep: bool,
    /// The web links in it, in order: the first is `rIdL1`.
    links: Vec<String>,
}

impl Body {
    /// A paragraph in `style`: `keep` keeps it on the page with the next.
    fn p(&mut self, style: &str, keep: bool, runs: impl FnOnce(&mut String)) {
        let o = &mut self.xml;
        let _ = write!(o, r#"<w:p><w:pPr><w:pStyle w:val="{style}"/>"#);
        if keep || self.keep {
            o.push_str("<w:keepNext/>");
        }
        o.push_str("</w:pPr>");
        runs(o);
        o.push_str("</w:p>");
    }

    fn title(&mut self, data: &Data) {
        self.p(TITLE, true, |o| run(o, &data.title, None));
        if !data.day.is_empty() {
            self.p(SUBTITLE, true, |o| run(o, &data.day, None));
        }
    }

    fn block(&mut self, b: &Block) {
        match b {
            Block::Heading { text } => self.p(HEADING, false, |o| run(o, text, None)),
            Block::Subheading { text } => self.p(SUBHEADING, false, |o| run(o, text, None)),
            Block::Rubric { text } => self.p(RUBRIC, false, |o| run(o, text, None)),
            Block::Text {
                lines,
                people,
                amen,
            } => {
                let style = if lines.len() == 1 { PRAYER } else { LINES };
                let who = people.then_some(PEOPLE);
                let last = lines.len().saturating_sub(1);
                for (i, l) in lines.iter().enumerate() {
                    self.p(style, false, |o| {
                        run(o, l, who);
                        if i == last && *amen {
                            run(o, " ", who);
                            run(o, "Amen.", Some(PEOPLE));
                        }
                    });
                }
            }
            Block::Sentence { text, cite, amen } => {
                self.p(SENTENCE, false, |o| {
                    run(o, text, None);
                    if *amen {
                        run(o, " ", None);
                        run(o, "Amen.", Some(PEOPLE));
                    }
                });
                self.p(SENTENCE_CITATION, false, |o| run(o, cite, None));
            }
            Block::Versicles { lines } => self.versicles(lines),
            Block::Psalm {
                title,
                latin,
                cite,
                people,
                verses,
            } => {
                if let Some(t) = title {
                    self.p(PSALM_TITLE, false, |o| {
                        run(o, t, None);
                        if let Some(l) = latin {
                            run(o, "\u{2003}", None);
                            run(o, l, Some(LATIN));
                        }
                        if let Some(c) = cite {
                            run(o, "\u{2003}", None);
                            run(o, c, Some(CITATION));
                        }
                    });
                }
                self.verses(verses, *people);
            }
            Block::Lesson {
                title,
                cite,
                announce,
                response,
                text,
                ..
            } => {
                self.p(LESSON_TITLE, false, |o| {
                    run(o, title, None);
                    if !cite.is_empty() {
                        run(o, "\u{2003}", None);
                        run(o, cite, Some(CITATION));
                    }
                });
                if !announce.is_empty() {
                    let keep = !text.is_empty() || response.is_some();
                    self.p(ANNOUNCEMENT, keep, |o| run(o, announce, None));
                }
                if let Some(r) = response {
                    self.p(ANNOUNCEMENT, !text.is_empty(), |o| run(o, r, Some(PEOPLE)));
                }
                self.lesson(text);
            }
            Block::Hymn {
                label,
                number,
                title,
            } => self.p(HYMN, false, |o| {
                run(o, label, Some(INLINE_RUBRIC));
                run(o, "\u{2003}", None);
                run(o, &format!("Hymn {number}"), Some(HYMN_NUMBER));
                run(o, "\u{2002}", None);
                run(o, title, None);
            }),
            Block::Sermon { text } => {
                for para in text.split("\n\n").map(str::trim).filter(|p| !p.is_empty()) {
                    self.p(SERMON, false, |o| {
                        for (i, line) in para.lines().enumerate() {
                            if i > 0 {
                                o.push_str("<w:r><w:br/></w:r>");
                            }
                            run(o, line, None);
                        }
                    });
                }
            }
        }
    }

    /// Versicles and responses, kept together: the speaker, a tab, the
    /// line. V. and R. take a narrower column than "Officiant".
    fn versicles(&mut self, lines: &[Versicle]) {
        let style = if lines.iter().all(|v| v.who.chars().count() <= 2) {
            SUFFRAGE
        } else {
            VERSICLE
        };
        let last = lines.len().saturating_sub(1);
        for (i, v) in lines.iter().enumerate() {
            self.p(style, i < last, |o| {
                run(o, &v.who, Some(SPEAKER));
                tab(o);
                run(o, &v.text, v.people.then_some(PEOPLE));
            });
        }
    }

    /// A psalm's or canticle's verses, a paragraph to each printed line. A
    /// verse of up to four lines keeps together, as in the PDF.
    fn verses(&mut self, verses: &[Verse], people: bool) {
        let numbered = verses.iter().any(|v| v.n.is_some());
        let styles = if numbered { &PSALM } else { &CANTICLE };
        let who = people.then_some(PEOPLE);
        for v in verses {
            let count = v.first.len() + v.second.len();
            let keep = |i: usize| count <= 4 && i + 1 < count;
            let first = if v.stanza {
                styles.stanza.0
            } else {
                styles.verse.0
            };
            let last_first = v.first.len().saturating_sub(1);
            for (i, l) in v.first.iter().enumerate() {
                self.p(first, keep(i), |o| {
                    if numbered {
                        tab(o);
                        if let (0, Some(n)) = (i, v.n) {
                            run(o, &n.to_string(), Some(VERSE_NUMBER));
                        }
                        tab(o);
                    }
                    run(o, l, who);
                    if i == last_first && v.asterisk {
                        run(o, "\u{a0}*", who);
                    }
                });
            }
            for (i, l) in v.second.iter().enumerate() {
                self.p(styles.indent.0, keep(v.first.len() + i), |o| run(o, l, who));
            }
        }
    }

    fn lesson(&mut self, text: &[Paragraph]) {
        for p in text {
            match p.form {
                Form::Poetry => {
                    for l in &p.lines {
                        self.p(POETRY, false, |o| runs(o, l));
                    }
                }
                Form::Prose | Form::Heading => {
                    let (style, keep) = match p.form {
                        Form::Heading => (LESSON_HEADING, true),
                        _ => (LESSON, false),
                    };
                    self.p(style, keep, |o| {
                        for (i, l) in p.lines.iter().enumerate() {
                            if i > 0 {
                                plain(o, " ", None);
                            }
                            runs(o, l);
                        }
                    });
                }
            }
        }
    }
}

/// A lesson's line: its words, the Divine Name in small capitals, verse
/// numbers as small superscripts.
fn runs(o: &mut String, line: &Line) {
    for r in &line.0 {
        match r {
            Run::Text(t) => run(o, t, None),
            Run::Name(t) => plain(o, t, Some(DIVINE_NAME)),
            Run::Verse(v) => plain(o, v, Some(LESSON_VERSE)),
        }
    }
}

/// Text whose web addresses are links: each kept in `links`.
fn linked(o: &mut String, text: &str, links: &mut Vec<String>) {
    for (part, url) in crate::service::links(text) {
        if !url {
            run(o, part, None);
            continue;
        }
        links.push(part.to_owned());
        let _ = write!(
            o,
            r#"<w:hyperlink r:id="rIdL{}" w:history="1"><w:r><w:rPr><w:rStyle w:val="{HYPERLINK}"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:hyperlink>"#,
            links.len(),
            escape(part)
        );
    }
}

fn tab(o: &mut String) {
    o.push_str("<w:r><w:tab/></w:r>");
}

/// Text in a character style, or none. The divine name, LORD in the data,
/// is set as the BCP prints it: "Lord" in small capitals.
fn run(o: &mut String, text: &str, style: Option<&str>) {
    let mut rest = text;
    while let Some(i) = rest.find("LORD") {
        plain(o, &rest[..i], style);
        let after = &rest[i + 4..];
        let suffix = ["'S", "’S"]
            .into_iter()
            .find(|s| after.starts_with(s))
            .unwrap_or("");
        // Bold too, in the people's part: a run takes one character style.
        let bold = if style == Some(PEOPLE) { "<w:b/>" } else { "" };
        let _ = write!(
            o,
            r#"<w:r><w:rPr><w:rStyle w:val="{DIVINE_NAME}"/>{bold}</w:rPr><w:t>Lord{}</w:t></w:r>"#,
            escape(&suffix.to_lowercase())
        );
        rest = &after[suffix.len()..];
    }
    plain(o, rest, style);
}

fn plain(o: &mut String, text: &str, style: Option<&str>) {
    if text.is_empty() {
        return;
    }
    o.push_str("<w:r>");
    if let Some(s) = style {
        let _ = write!(o, r#"<w:rPr><w:rStyle w:val="{s}"/></w:rPr>"#);
    }
    let _ = write!(
        o,
        r#"<w:t xml:space="preserve">{}</w:t></w:r>"#,
        escape(text)
    );
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // Control characters other than tab and newline aren't allowed
            // in XML at all.
            c if c.is_control() && c != '\t' && c != '\n' => {}
            c => out.push(c),
        }
    }
    out
}

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;

fn document(body: &str, page: &Page) -> String {
    format!(
        r#"{XML}<w:document xmlns:w="{W}" xmlns:r="{R}"><w:body>{body}<w:sectPr><w:footerReference w:type="default" r:id="rId3"/><w:pgSz w:w="{w}" w:h="{h}"/><w:pgMar w:top="{y}" w:right="{x}" w:bottom="{y}" w:left="{x}" w:header="{f}" w:footer="{f}" w:gutter="0"/></w:sectPr></w:body></w:document>"#,
        w = page.width,
        h = page.height,
        x = page.margin_x,
        y = page.margin_y,
        f = page.footer,
    )
}

fn core(title: &str) -> String {
    format!(
        r#"{XML}<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>{}</dc:title><dc:language>en-US</dc:language></cp:coreProperties>"#,
        escape(title)
    )
}

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/><Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/><Override PartName="/word/footer1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/></Types>"#;

const ROOT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/></Relationships>"#;

/// The document's relationships: its styles, settings and footer, and its
/// web links (`rIdL1`…).
fn document_rels(links: &[String]) -> String {
    let mut o = format!(
        r#"{XML}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{R}/styles" Target="styles.xml"/><Relationship Id="rId2" Type="{R}/settings" Target="settings.xml"/><Relationship Id="rId3" Type="{R}/footer" Target="footer1.xml"/>"#
    );
    for (i, url) in links.iter().enumerate() {
        let _ = write!(
            o,
            r#"<Relationship Id="rIdL{}" Type="{R}/hyperlink" Target="{}" TargetMode="External"/>"#,
            i + 1,
            escape(url)
        );
    }
    o.push_str("</Relationships>");
    o
}

// Compatibility mode 15: Word 2013 and later, so Word doesn't open it in
// compatibility mode.
const SETTINGS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:settings xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:defaultTabStop w:val="720"/><w:characterSpacingControl w:val="doNotCompress"/><w:compat><w:compatSetting w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="15"/></w:compat></w:settings>"#;

const FOOTER: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:ftr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:p><w:pPr><w:pStyle w:val="Footer"/></w:pPr><w:fldSimple w:instr=" PAGE "><w:r><w:t>1</w:t></w:r></w:fldSimple></w:p></w:ftr>"#;

/// A style's paragraph properties, written in the order the schema wants.
#[derive(Clone, Default)]
struct Para {
    keep_next: bool,
    keep_lines: bool,
    /// Each tab stop's kind (`left`, `right`) and position.
    tabs: Vec<(&'static str, u32)>,
    before: Option<u32>,
    after: Option<u32>,
    /// The left indent and how far the first line hangs out of it (a
    /// negative hang indents the first line instead).
    indent: Option<(u32, i32)>,
    /// No space between paragraphs of the same style.
    contextual: bool,
    align: Option<&'static str>,
    outline: Option<u8>,
}

/// A style's run properties.
#[derive(Clone, Default)]
struct Chars {
    bold: bool,
    italic: bool,
    small_caps: bool,
    underline: bool,
    superscript: bool,
    color: Option<&'static str>,
    /// In half-points.
    size: Option<u32>,
}

struct Style {
    id: &'static str,
    name: &'static str,
    character: bool,
    based_on: Option<&'static str>,
    para: Para,
    chars: Chars,
}

impl Style {
    fn para(id: &'static str, name: &'static str, para: Para, chars: Chars) -> Self {
        Style {
            id,
            name,
            character: false,
            based_on: Some("Normal"),
            para,
            chars,
        }
    }

    fn chars(id: &'static str, name: &'static str, chars: Chars) -> Self {
        Style {
            id,
            name,
            character: true,
            based_on: None,
            para: Para::default(),
            chars,
        }
    }

    fn based_on(mut self, id: &'static str) -> Self {
        self.based_on = Some(id);
        self
    }

    fn write(&self, o: &mut String) {
        let kind = if self.character {
            "character"
        } else {
            "paragraph"
        };
        let default = if self.id == "Normal" {
            r#" w:default="1""#
        } else {
            ""
        };
        let _ = write!(
            o,
            r#"<w:style w:type="{kind}"{default} w:styleId="{}"><w:name w:val="{}"/>"#,
            self.id, self.name
        );
        if let Some(b) = self.based_on {
            let _ = write!(o, r#"<w:basedOn w:val="{b}"/>"#);
        }
        o.push_str("<w:qFormat/>");
        if !self.character {
            self.para.write(o);
        }
        self.chars.write(o);
        o.push_str("</w:style>");
    }
}

impl Para {
    fn write(&self, o: &mut String) {
        o.push_str("<w:pPr>");
        if self.keep_next {
            o.push_str("<w:keepNext/>");
        }
        if self.keep_lines {
            o.push_str("<w:keepLines/>");
        }
        if !self.tabs.is_empty() {
            o.push_str("<w:tabs>");
            for (kind, pos) in &self.tabs {
                let _ = write!(o, r#"<w:tab w:val="{kind}" w:pos="{pos}"/>"#);
            }
            o.push_str("</w:tabs>");
        }
        if self.before.is_some() || self.after.is_some() {
            o.push_str("<w:spacing");
            if let Some(b) = self.before {
                let _ = write!(o, r#" w:before="{b}""#);
            }
            if let Some(a) = self.after {
                let _ = write!(o, r#" w:after="{a}""#);
            }
            o.push_str("/>");
        }
        if let Some((left, hang)) = self.indent {
            let first = if hang >= 0 {
                format!(r#"w:hanging="{hang}""#)
            } else {
                format!(r#"w:firstLine="{}""#, -hang)
            };
            let _ = write!(o, r#"<w:ind w:left="{left}" {first}/>"#);
        }
        if self.contextual {
            o.push_str("<w:contextualSpacing/>");
        }
        if let Some(a) = self.align {
            let _ = write!(o, r#"<w:jc w:val="{a}"/>"#);
        }
        if let Some(l) = self.outline {
            let _ = write!(o, r#"<w:outlineLvl w:val="{l}"/>"#);
        }
        o.push_str("</w:pPr>");
    }
}

impl Chars {
    fn write(&self, o: &mut String) {
        o.push_str("<w:rPr>");
        if self.bold {
            o.push_str("<w:b/>");
        }
        if self.italic {
            o.push_str("<w:i/>");
        }
        if self.small_caps {
            o.push_str("<w:smallCaps/>");
        }
        if let Some(c) = self.color {
            let _ = write!(o, r#"<w:color w:val="{c}"/>"#);
        }
        if let Some(s) = self.size {
            let _ = write!(o, r#"<w:sz w:val="{s}"/><w:szCs w:val="{s}"/>"#);
        }
        // After the size: the schema's order.
        if self.underline {
            o.push_str(r#"<w:u w:val="single"/>"#);
        }
        if self.superscript {
            o.push_str(r#"<w:vertAlign w:val="superscript"/>"#);
        }
        o.push_str("</w:rPr>");
    }
}

/// The styles, sized for the page: the PDF's spacing, in the space before
/// each paragraph.
fn styles(page: &Page) -> String {
    let em = |x: f32| page.em(x);
    let size = |x: f32| (page.size as f32 * x).round() as u32;
    // Rubrics in red, as in the PDF.
    let rubric = "9B1C1C";
    let speaker = em(page.speaker);
    let suffrage = em(1.6);
    // A psalm's verse number sits right-aligned in a column before the
    // text; a line hangs 2em past where it starts.
    let number = em(1.6);
    let text = em(1.8);

    let p = Para::default;
    let c = Chars::default;
    let before = |x: f32| Para {
        before: Some(em(x)),
        ..p()
    };
    let keep = |x: f32| Para {
        keep_next: true,
        ..before(x)
    };

    let verses = |s: &Verses, start: u32, tabs: Vec<(&'static str, u32)>| {
        let hang = 2 * em(1.0);
        let verse = Para {
            keep_lines: true,
            tabs,
            before: Some(em(0.45)),
            indent: Some((start + hang, (start + hang) as i32)),
            contextual: true,
            ..p()
        };
        let indent = Para {
            before: Some(0),
            indent: Some((start + hang, 0)),
            ..p()
        };
        [
            Style::para(s.verse.0, s.verse.1, verse, c()),
            Style::para(s.stanza.0, s.stanza.1, before(0.9), c()).based_on(s.verse.0),
            Style::para(s.indent.0, s.indent.1, indent, c()).based_on(s.verse.0),
        ]
    };

    let mut all = vec![
        Style {
            based_on: None,
            ..Style::para("Normal", "Normal", before(0.85), c())
        },
        Style::para(
            TITLE,
            "Title",
            Para {
                keep_next: true,
                before: Some(0),
                align: Some("center"),
                ..p()
            },
            Chars {
                size: Some(size(1.6)),
                ..c()
            },
        ),
        Style::para(
            SUBTITLE,
            "Subtitle",
            Para {
                align: Some("center"),
                ..keep(1.2)
            },
            Chars {
                italic: true,
                ..c()
            },
        ),
        Style::para(
            HEADING,
            "heading 1",
            Para {
                align: Some("center"),
                outline: Some(0),
                ..keep(1.6)
            },
            Chars {
                small_caps: true,
                size: Some(size(1.15)),
                ..c()
            },
        ),
        Style::para(
            SUBHEADING,
            "heading 2",
            Para {
                outline: Some(1),
                ..keep(1.4)
            },
            Chars { bold: true, ..c() },
        ),
        Style::para(
            RUBRIC,
            "Rubric",
            keep(0.85),
            Chars {
                italic: true,
                color: Some(rubric),
                ..c()
            },
        ),
        Style::para(PRAYER, "Prayer", p(), c()),
        Style::para(
            LINES,
            "Lines",
            Para {
                indent: Some((em(1.5), em(1.5) as i32)),
                contextual: true,
                ..p()
            },
            c(),
        ),
        Style::para(
            SENTENCE,
            "Sentence",
            Para {
                keep_next: true,
                ..p()
            },
            c(),
        ),
        Style::para(
            SENTENCE_CITATION,
            "Sentence Citation",
            Para {
                align: Some("right"),
                ..before(0.0)
            },
            Chars {
                italic: true,
                ..c()
            },
        ),
        Style::para(
            VERSICLE,
            "Versicle",
            Para {
                tabs: vec![("left", speaker)],
                indent: Some((speaker, speaker as i32)),
                ..before(0.55)
            },
            c(),
        ),
        Style::para(
            SUFFRAGE,
            "Suffrage",
            Para {
                tabs: vec![("left", suffrage)],
                indent: Some((suffrage, suffrage as i32)),
                ..before(0.55)
            },
            c(),
        )
        .based_on(VERSICLE),
        Style::para(
            PSALM_TITLE,
            "Psalm Title",
            keep(1.4),
            Chars { bold: true, ..c() },
        ),
        Style::para(
            LESSON_TITLE,
            "Lesson Title",
            keep(1.4),
            Chars { bold: true, ..c() },
        ),
        Style::para(ANNOUNCEMENT, "Announcement", p(), c()),
        Style::para(
            LESSON,
            "Lesson",
            Para {
                indent: Some((0, -(em(1.2) as i32))),
                align: Some("both"),
                ..p()
            },
            c(),
        ),
        Style::para(
            LESSON_HEADING,
            "Lesson Heading",
            keep(0.9),
            Chars {
                italic: true,
                size: Some(size(0.9)),
                ..c()
            },
        ),
        Style::para(
            POETRY,
            "Poetry",
            Para {
                indent: Some((em(2.0), em(2.0) as i32)),
                contextual: true,
                ..before(0.6)
            },
            c(),
        ),
        Style::para(HYMN, "Hymn", before(1.2), c()),
        Style::para(
            SERMON,
            "Sermon",
            Para {
                indent: Some((0, -(em(1.2) as i32))),
                align: Some("both"),
                ..p()
            },
            c(),
        ),
        Style::para(
            ACKNOWLEDGMENT,
            "Acknowledgment",
            Para {
                contextual: true,
                ..before(1.4)
            },
            Chars {
                italic: true,
                size: Some(size(0.8)),
                ..c()
            },
        ),
        Style::para(
            "Footer",
            "footer",
            Para {
                align: Some("center"),
                ..before(0.0)
            },
            Chars {
                size: Some(size(0.85)),
                ..c()
            },
        ),
        Style::chars(PEOPLE, "People", Chars { bold: true, ..c() }),
        Style::chars(
            SPEAKER,
            "Speaker",
            Chars {
                italic: true,
                ..c()
            },
        ),
        Style::chars(
            CITATION,
            "Citation",
            Chars {
                italic: true,
                ..c()
            },
        ),
        Style::chars(
            LATIN,
            "Latin",
            Chars {
                italic: true,
                ..c()
            },
        ),
        Style::chars(
            VERSE_NUMBER,
            "Verse Number",
            Chars {
                size: Some(size(0.8)),
                ..c()
            },
        ),
        Style::chars(
            LESSON_VERSE,
            "Lesson Verse Number",
            Chars {
                superscript: true,
                ..c()
            },
        ),
        Style::chars(
            DIVINE_NAME,
            "Divine Name",
            Chars {
                small_caps: true,
                ..c()
            },
        ),
        Style::chars(
            INLINE_RUBRIC,
            "Inline Rubric",
            Chars {
                italic: true,
                color: Some(rubric),
                ..c()
            },
        ),
        Style::chars(HYMN_NUMBER, "Hymn Number", Chars { bold: true, ..c() }),
        Style::chars(
            HYPERLINK,
            "Hyperlink",
            Chars {
                underline: true,
                ..c()
            },
        ),
    ];
    all.extend(verses(
        &PSALM,
        text,
        vec![("right", number), ("left", text)],
    ));
    all.extend(verses(&CANTICLE, 0, Vec::new()));

    let mut o = format!(
        r#"{XML}<w:styles xmlns:w="{W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="{FONT}" w:hAnsi="{FONT}" w:eastAsia="{FONT}" w:cs="{FONT}"/><w:sz w:val="{s}"/><w:szCs w:val="{s}"/><w:lang w:val="en-US"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="0" w:line="240" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>"#,
        s = page.size
    );
    for s in &all {
        s.write(&mut o);
    }
    o.push_str("</w:styles>");
    o
}

/// The face: one every copy of Word has, and that LibreOffice matches
/// metric for metric (Liberation Serif). The user can change it in Normal.
const FONT: &str = "Times New Roman";

#[cfg(test)]
mod tests;
