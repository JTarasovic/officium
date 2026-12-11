use std::collections::BTreeSet;
use std::io::{Cursor, Read};

use super::*;
use crate::sample;

/// The parts of a .docx, by name.
fn parts(docx: &[u8]) -> Vec<(String, String)> {
    let mut zip = zip::ZipArchive::new(Cursor::new(docx)).expect("a zip");
    (0..zip.len())
        .map(|i| {
            let mut f = zip.by_index(i).expect("a part");
            let mut s = String::new();
            f.read_to_string(&mut s).expect("UTF-8");
            (f.name().expect("a name").to_string(), s)
        })
        .collect()
}

fn part<'a>(parts: &'a [(String, String)], name: &str) -> &'a str {
    &parts
        .iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .1
}

const W_NS: &str = W;

fn attr(n: roxmltree::Node, name: &str) -> String {
    n.attribute((W_NS, name)).expect("the attribute").to_owned()
}

#[test]
fn every_part_is_well_formed_xml() {
    for paper in ["letter", "half-letter"] {
        let docx = docx(&sample::service(paper)).expect("a document");
        let parts = parts(&docx);
        assert_eq!(parts[0].0, "[Content_Types].xml");
        for (name, xml) in &parts {
            roxmltree::Document::parse(xml).unwrap_or_else(|e| panic!("{paper} {name}: {e}"));
        }
    }
}

#[test]
fn the_page_is_letter_or_half_letter() {
    for (paper, size) in [
        ("letter", ("12240", "15840")),
        ("half-letter", ("7920", "12240")),
    ] {
        let parts = parts(&docx(&sample::service(paper)).unwrap());
        let doc = roxmltree::Document::parse(part(&parts, "word/document.xml")).unwrap();
        let pg = doc
            .descendants()
            .find(|n| n.has_tag_name((W_NS, "pgSz")))
            .expect("a page size");
        assert_eq!((attr(pg, "w").as_str(), attr(pg, "h").as_str()), size);
    }
}

#[test]
fn every_style_used_is_defined_and_nothing_is_formatted_directly() {
    let parts = parts(&docx(&sample::service("letter")).unwrap());
    let styles = roxmltree::Document::parse(part(&parts, "word/styles.xml")).unwrap();
    let defined: BTreeSet<(String, String)> = styles
        .descendants()
        .filter(|n| n.has_tag_name((W_NS, "style")))
        .map(|n| (attr(n, "type"), attr(n, "styleId")))
        .collect();

    for name in ["word/document.xml", "word/footer1.xml"] {
        let doc = roxmltree::Document::parse(part(&parts, name)).unwrap();
        for n in doc.descendants() {
            let used = if n.has_tag_name((W_NS, "pStyle")) {
                ("paragraph", attr(n, "val"))
            } else if n.has_tag_name((W_NS, "rStyle")) {
                ("character", attr(n, "val"))
            } else {
                continue;
            };
            assert!(
                defined.contains(&(used.0.to_owned(), used.1.clone())),
                "{name}: no {} style {}",
                used.0,
                used.1
            );
        }
        // A paragraph has its style and what keeps it with the next; a run
        // its character style. Nothing else, so the styles govern the look.
        for n in doc.descendants().filter(|n| n.is_element()) {
            let parent = n.parent_element().map(|p| p.tag_name().name());
            match parent {
                Some("pPr") => assert!(
                    ["pStyle", "keepNext"].contains(&n.tag_name().name()),
                    "{name}: a paragraph's {}",
                    n.tag_name().name()
                ),
                Some("rPr") => assert!(
                    ["rStyle", "b"].contains(&n.tag_name().name()),
                    "{name}: a run's {}",
                    n.tag_name().name()
                ),
                _ => {}
            }
        }
    }
}

#[test]
fn the_service_is_all_there() {
    let service = sample::service("letter");
    let parts = parts(&docx(&service).unwrap());
    let doc = roxmltree::Document::parse(part(&parts, "word/document.xml")).unwrap();
    let text: String = doc
        .descendants()
        .filter(|n| n.has_tag_name((W_NS, "t")))
        .filter_map(|n| n.text())
        .collect();
    assert!(
        text.starts_with("Daily Morning Prayer: Rite Two"),
        "{text:.80}"
    );
    for ack in service["acknowledgments"].as_array().unwrap() {
        assert!(text.contains(ack.as_str().unwrap()), "{ack}");
    }
    assert!(
        !text.contains("LORD"),
        "the divine name is in small capitals"
    );
    assert!(text.contains("Glory to the Father"));
    assert!(core(service["title"].as_str().unwrap()).contains("<dc:title>Daily"));
}

#[test]
fn the_divine_name_is_lord_in_small_capitals() {
    let mut o = String::new();
    run(
        &mut o,
        "Praise the LORD; the LORD'S name, LORD’S.",
        Some(PEOPLE),
    );
    let xml = format!(r#"<w:p xmlns:w="{W}">{o}</w:p>"#);
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let runs: Vec<(Option<String>, String)> = doc
        .descendants()
        .filter(|n| n.has_tag_name((W_NS, "r")))
        .map(|r| {
            let style = r
                .descendants()
                .find(|n| n.has_tag_name((W_NS, "rStyle")))
                .map(|n| attr(n, "val"));
            let text = r
                .descendants()
                .filter(|n| n.is_text())
                .filter_map(|n| n.text())
                .collect();
            (style, text)
        })
        .collect();
    let people = Some(PEOPLE.to_owned());
    let name = Some(DIVINE_NAME.to_owned());
    assert_eq!(
        runs,
        [
            (people.clone(), "Praise the ".into()),
            (name.clone(), "Lord".into()),
            (people.clone(), "; the ".into()),
            (name.clone(), "Lord's".into()),
            (people.clone(), " name, ".into()),
            (name.clone(), "Lord’s".into()),
            (people, ".".into()),
        ]
    );
}

#[test]
fn text_is_escaped() {
    let mut service = sample::service("letter");
    service["blocks"] = serde_json::json!([
        { "kind": "rubric", "text": "<w:p> & \"quotes\" </w:t>" }
    ]);
    let parts = parts(&docx(&service).unwrap());
    let doc = roxmltree::Document::parse(part(&parts, "word/document.xml")).unwrap();
    assert!(
        doc.descendants()
            .any(|n| n.text() == Some("<w:p> & \"quotes\" </w:t>"))
    );
}

/// A Gospel, announced, with the people's response.
fn a_gospel() -> serde_json::Value {
    let mut service = sample::service("letter");
    service["blocks"] = serde_json::json!([{
        "kind": "lesson",
        "title": "The Gospel",
        "cite": "John 11:35",
        "announce": "The Holy Gospel of our Lord Jesus Christ according to John.",
        "response": "Glory to you, Lord Christ.",
        "text": [{ "form": "prose", "lines": [[{ "verse": "35" }, { "text": "Jesus wept." }]] }]
    }]);
    service
}

#[test]
fn the_peoples_response_after_an_announcement_is_theirs() {
    let parts = parts(&docx(&a_gospel()).unwrap());
    let doc = roxmltree::Document::parse(part(&parts, "word/document.xml")).unwrap();
    let run = doc
        .descendants()
        .filter(|n| n.has_tag_name((W_NS, "r")))
        .find(|r| {
            r.descendants()
                .any(|n| n.text() == Some("Glory to you, Lord Christ."))
        })
        .expect("the response");
    let style = run
        .descendants()
        .find(|n| n.has_tag_name((W_NS, "rStyle")))
        .map(|n| attr(n, "val"));
    assert_eq!(style.as_deref(), Some(PEOPLE));
    crate::Typeset::office(&a_gospel()).expect("and it typesets");
}

/// A lesson as it's returned: a heading in its text, verse numbers as
/// superscripts, the Divine Name in small capitals, in the document and
/// the PDF.
#[test]
fn a_lessons_headings_numbers_and_the_divine_name_are_set() {
    let mut service = a_gospel();
    service["blocks"][0]["text"] = serde_json::json!([
        { "form": "heading", "lines": [[{ "text": "A heading" }]] },
        { "form": "prose", "lines": [[{ "verse": "1" }, { "text": "The " },
            { "name": "Lord" }, { "text": " spoke. " }, { "verse": "2:1" }, { "text": "Again." }]] },
        { "form": "poetry", "lines": [[{ "verse": "3-4" }, { "text": "A line," }], [{ "text": "another." }]] },
    ]);
    let parts = parts(&docx(&service).unwrap());
    let doc = roxmltree::Document::parse(part(&parts, "word/document.xml")).unwrap();
    let styled = |text: &str| {
        let run = doc
            .descendants()
            .filter(|n| n.has_tag_name((W_NS, "r")))
            .find(|r| r.descendants().any(|n| n.text() == Some(text)))
            .unwrap_or_else(|| panic!("{text}"));
        let style = |node: roxmltree::Node, tag| {
            node.descendants()
                .find(|n| n.has_tag_name((W_NS, tag)))
                .map(|n| attr(n, "val"))
        };
        let para = run
            .ancestors()
            .find(|n| n.has_tag_name((W_NS, "p")))
            .unwrap();
        (style(run, "rStyle"), style(para, "pStyle"))
    };
    assert_eq!(styled("A heading").1.as_deref(), Some("LessonHeading"));
    assert_eq!(styled("1").0.as_deref(), Some("LessonVerse"));
    assert_eq!(styled("2:1").0.as_deref(), Some("LessonVerse"));
    assert_eq!(styled("Lord").0.as_deref(), Some("DivineName"));
    assert_eq!(styled("The ").0, None);
    assert_eq!(styled("3-4").1.as_deref(), Some("Poetry"));
    let styles = part(&parts, "word/styles.xml");
    assert!(styles.contains(r#"<w:vertAlign w:val="superscript"/>"#));
    crate::Typeset::office(&service).expect("and it typesets");
}

#[test]
fn an_unknown_paper_is_an_error() {
    let mut service = sample::service("letter");
    service["paper"] = "a4".into();
    assert!(docx(&service).is_err());
}

#[test]
fn the_acknowledgments_keep_with_the_end_of_the_service() {
    let parts = parts(&docx(&sample::service("letter")).unwrap());
    let doc = roxmltree::Document::parse(part(&parts, "word/document.xml")).unwrap();
    let paras: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name((W_NS, "p")))
        .map(|p| {
            let style = p
                .descendants()
                .find(|n| n.has_tag_name((W_NS, "pStyle")))
                .map(|n| attr(n, "val"))
                .unwrap_or_default();
            let keep = p.descendants().any(|n| n.has_tag_name((W_NS, "keepNext")));
            (style, keep)
        })
        .collect();
    let first = paras
        .iter()
        .position(|(s, _)| s == ACKNOWLEDGMENT)
        .expect("an acknowledgment");
    // The paragraph before keeps with it, and each but the last with the next.
    assert!(paras[first - 1].1, "{:?}", paras[first - 1]);
    let (last, rest) = paras[first..].split_last().unwrap();
    assert!(rest.iter().all(|(_, keep)| *keep), "{rest:?}");
    assert!(!last.1);
}

/// A web address in an acknowledgment is a link, in the PDF and the
/// document; the text reads as it did.
#[test]
fn an_acknowledgments_web_address_is_a_link() {
    let mut service = a_gospel();
    let ack = crate::bible::api::CITATION;
    service["acknowledgments"] = serde_json::json!(["Made-Up Version © 2026.", ack]);
    let parts = parts(&docx(&service).unwrap());
    let doc = roxmltree::Document::parse(part(&parts, "word/document.xml")).unwrap();
    let link = doc
        .descendants()
        .find(|n| n.has_tag_name((W_NS, "hyperlink")))
        .expect("a link");
    assert_eq!(
        link.attribute((R, "id")),
        Some("rIdL1"),
        "{}",
        part(&parts, "word/document.xml")
    );
    assert_eq!(
        link.descendants().find_map(|n| n.text()),
        Some("https://api.bible")
    );
    let text: String = doc
        .descendants()
        .filter(|n| n.has_tag_name((W_NS, "t")))
        .filter_map(|n| n.text())
        .collect();
    assert!(text.contains(ack), "{text}");
    let rels = part(&parts, "word/_rels/document.xml.rels");
    roxmltree::Document::parse(rels).unwrap();
    assert!(
        rels.contains(r#"Id="rIdL1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://api.bible" TargetMode="External""#),
        "{rels}"
    );
    let pdf = crate::Typeset::office(&service).unwrap().pdf().unwrap();
    let pdf = String::from_utf8_lossy(&pdf);
    assert!(pdf.contains("https://api.bible"), "the PDF links it");
}
