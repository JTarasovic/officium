//! Compares our texts, word by word and line by line, with Wikisource's and
//! bcponline's transcriptions of the printed book, and fails on any
//! difference not settled in `data/bcp/differences.kdl`.

use std::collections::BTreeSet;

use kdl::KdlDocument;
use officium_core::texts::{self, Language, Part};
use similar::{Algorithm, DiffOp, capture_diff_slices};

use crate::fetch;
use crate::import::data_dir;
use crate::markup::{self, ITALIC, Line, ROMAN};
use crate::tokens::{BREAK, Stream, Tok, join, words};

/// A text of ours and where the witnesses print it.
struct Corpus {
    name: &'static str,
    ours: Stream,
    /// Whether line breaks count: not in prose.
    breaks: bool,
    /// Whether the witnesses name who says a line ("Officiant", "V."), which
    /// our texts don't.
    speakers: bool,
    /// Whether what's in italics counts: not among the collects, where it's
    /// directions and the proper prefaces.
    italics: bool,
    /// Whether the witnesses number the texts, as ours don't: on lines of
    /// their own, the collects at the Prayers of the People; before them, An
    /// Order for Burial's directions ("1. The body is received").
    numbered: bool,
    wikisource: std::ops::RangeInclusive<u32>,
    bcponline: &'static [&'static str],
    /// Where in the witnesses' pages the text is: from the line with the
    /// first words to the end of the paragraph with the second, for each
    /// stretch of it.
    spans: Vec<(String, String)>,
}

fn verses(s: &mut Stream, at: &dyn Fn(Option<u32>) -> String, part: &Part) {
    for v in &part.verses {
        let at = at(v.n);
        if let Some(n) = v.n {
            s.push(&n.to_string(), &at);
        }
        for (i, l) in v.first.iter().enumerate() {
            s.push(l, &at);
            if i + 1 == v.first.len() && v.asterisk {
                s.push("*", &at);
            }
            s.brk(&at);
        }
        for l in &v.second {
            s.push(l, &at);
            s.brk(&at);
        }
    }
}

fn psalter() -> Corpus {
    let mut s = Stream::default();
    for p in texts::psalter() {
        let at = |v: Option<u32>| match v {
            Some(v) => format!("Psalm {}:{v}", p.n),
            None => format!("Psalm {}", p.n),
        };
        let single = p.parts.len() == 1 && p.parts[0].title.is_none();
        s.push(&p.n.to_string(), &at(None));
        if single && let Some(l) = &p.parts[0].latin {
            s.push(l, &at(None));
        }
        s.brk(&at(None));
        for (i, part) in p.parts.iter().enumerate() {
            if !single {
                let title = part.title.as_deref().unwrap_or("");
                if i > 0 && title.starts_with("Part ") {
                    s.push(&format!("Psalm {}:", p.n), &at(None));
                }
                s.push(title, &at(None));
                if let Some(l) = &part.latin {
                    s.push(l, &at(None));
                }
                s.brk(&at(None));
            }
            verses(&mut s, &at, part);
        }
    }
    let last = texts::psalter().last().unwrap();
    let last = last.parts.last().unwrap().verses.last().unwrap();
    Corpus {
        name: "psalter",
        ours: s,
        breaks: true,
        speakers: false,
        italics: true,
        numbered: false,
        wikisource: 585..=808,
        bcponline: &["Psalter/the_psalter.html"],
        spans: vec![(
            texts::psalter()[0].parts[0]
                .latin
                .clone()
                .unwrap_or_default(),
            last.first[0].clone(),
        )],
    }
}

fn canticles(
    range: std::ops::RangeInclusive<u32>,
    wikisource: std::ops::RangeInclusive<u32>,
    bcponline: &'static [&'static str],
) -> Corpus {
    let mut s = Stream::default();
    let all: Vec<_> = texts::canticles()
        .iter()
        .filter(|c| range.contains(&c.n))
        .collect();
    for c in &all {
        let at = |_: Option<u32>| format!("Canticle {}", c.n);
        let at = &at;
        s.push(&c.n.to_string(), &at(None));
        s.push(&c.title, &at(None));
        if let Some(l) = &c.latin {
            s.push(l, &at(None));
        }
        s.brk(&at(None));
        for t in [&c.cite, &c.rubric].into_iter().flatten() {
            s.push(t, &at(None));
            s.brk(&at(None));
        }
        for part in &c.sections {
            if let Some(t) = &part.title {
                s.push(t, &at(None));
                s.brk(&at(None));
            }
            verses(&mut s, at, part);
        }
    }
    let last = all.last().unwrap().sections.last().unwrap();
    let last = last.verses.last().unwrap();
    Corpus {
        name: if *range.start() == 1 {
            "canticles 1–7"
        } else {
            "canticles 8–21"
        },
        ours: s,
        breaks: true,
        speakers: false,
        italics: true,
        numbered: false,
        wikisource,
        bcponline,
        spans: vec![(all[0].title.clone(), last.first[0].clone())],
    }
}

/// The collects of the church year and the Holy Days, in a language.
fn collects(language: Language) -> Corpus {
    let all = texts::collects_in(language);
    let mut s = Stream::default();
    for c in all {
        s.push(&c.title, &c.title);
        s.push(&c.text, &c.title);
        for alt in &c.alternatives {
            s.push(alt, &c.title);
        }
    }
    let (name, wikisource, bcponline): (_, _, &[&str]) = match language {
        Language::Contemporary => (
            "collects",
            211..=254,
            &[
                "Collects/seasonsc.html",
                "Collects/holydaysc.html",
                "Collects/variousc.html",
            ],
        ),
        Language::Traditional => (
            "collects, traditional",
            159..=210,
            &["Collects/seasonst.html", "Collects/holydayst.html"],
        ),
    };
    Corpus {
        name,
        ours: s,
        breaks: false,
        speakers: false,
        italics: false,
        numbered: false,
        wikisource,
        bcponline,
        spans: [
            (all[0].title.as_str(), "the relief of all who are in need"),
            // Of those for Various Occasions, the one a service names.
            ("At Baptism", "holiness all our days"),
        ]
        .into_iter()
        .take(match language {
            Language::Contemporary => 2,
            Language::Traditional => 1,
        })
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect(),
    }
}

/// A service's own text, as its template has it, every option's.
fn service(
    name: &'static str,
    template: &str,
    wikisource: std::ops::RangeInclusive<u32>,
    bcponline: &'static [&'static str],
    spans: &[(&str, &str)],
) -> Corpus {
    let t = officium_core::service::Template::parse(template).expect("the template parses");
    service_as_printed(name, &t.texts(false), wikisource, bcponline, spans, &[])
}

/// A service's texts (as `Template::texts` gives them) in the book's order:
/// those at `last` (an option's "Label: Option", each beginning so), which
/// the book prints after the service, follow the rest in that order.
fn service_as_printed(
    name: &'static str,
    texts: &[(String, String)],
    wikisource: std::ops::RangeInclusive<u32>,
    bcponline: &'static [&'static str],
    spans: &[(&str, &str)],
    last: &[&str],
) -> Corpus {
    Corpus {
        name,
        ours: in_order(texts, last),
        breaks: false,
        speakers: true,
        italics: false,
        numbered: false,
        wikisource,
        bcponline,
        spans: spans
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect(),
    }
}

/// Texts in the book's order: those at `last` (each "Label: Option", as
/// `texts` has them, beginning so) follow the rest, in that order.
fn in_order(texts: &[(String, String)], last: &[&str]) -> Stream {
    let group = |at: &str| last.iter().position(|l| at.starts_with(l));
    let mut s = Stream::default();
    for (at, text) in texts.iter().filter(|(at, _)| group(at).is_none()) {
        s.push(text, at);
    }
    for i in 0..last.len() {
        for (at, text) in texts.iter().filter(|(at, _)| group(at) == Some(i)) {
            s.push(text, at);
        }
    }
    s
}

/// The Prayers of the People, Forms I–VI, and the Collect at the Prayers
/// (`services/parts/`), their rubrics with them: the people's responses are
/// in italics, as the rubrics are.
fn prayers_of_the_people() -> Corpus {
    let texts = officium_core::service::Template::part_texts("prayers-of-the-people")
        .expect("the part parses");
    Corpus {
        name: "prayers of the people",
        ours: in_order(
            &texts,
            // Form VI's absolution, which the book prints with the
            // Confession (p. 360), last.
            &["The concluding Collect:", "officiant:"],
        ),
        breaks: false,
        speakers: false,
        italics: true,
        numbered: true,
        wikisource: 383..=395,
        bcponline: &["HE/pop.html"],
        // Without the directions for the collect, which the choice gives.
        spans: vec![
            ("Form I".into(), "a suitable Collect.".into()),
            (
                "Lord, hear the prayers".into(),
                "and reigns for ever and ever".into(),
            ),
        ],
    }
}

/// The Decalogue, traditional (`services/parts/`), as printed (pp. 317–318).
fn decalogue_1() -> Corpus {
    let texts =
        officium_core::service::Template::part_texts("decalogue-1").expect("the part parses");
    Corpus {
        name: "decalogue, traditional",
        ours: in_order(&texts, &[]),
        breaks: false,
        speakers: false,
        italics: true,
        numbered: false,
        wikisource: 317..=318,
        bcponline: &["HE/decaloguet.html"],
        spans: vec![(
            "God spake these words".into(),
            "write all these thy laws".into(),
        )],
    }
}

/// A Penitential Order, Rite One (`services/parts/`), its rubrics with it:
/// from the rubric that offers the Decalogue (a part of its own, checked
/// there), after the opening acclamation, which the Eucharist's check has,
/// to the absolution.
fn penitential_order_1() -> Corpus {
    let texts = officium_core::service::Template::part_texts("penitential-order-1")
        .expect("the part parses");
    Corpus {
        name: "penitential order, rite one",
        // A deacon's absolution, which the book doesn't print, last.
        ours: in_order(&texts, &["officiant:"]),
        breaks: false,
        speakers: false,
        italics: true,
        numbered: false,
        wikisource: 319..=321,
        bcponline: &["HE/penord1.html"],
        spans: vec![(
            "The Decalogue, page 317".into(),
            "consolation of his Holy Spirit".into(),
        )],
    }
}

/// A Penitential Order, Rite Two (`services/parts/`), its rubrics with it:
/// the Decalogue (p. 350), then from the rubric that offers it, after the
/// opening acclamation, which the Eucharist's check has, to the absolution.
fn penitential_order_2() -> Corpus {
    let texts = officium_core::service::Template::part_texts("penitential-order-2")
        .expect("the part parses");
    Corpus {
        name: "penitential order, rite two",
        // A deacon's absolution, which the book doesn't print, last.
        ours: in_order(&texts, &["officiant:"]),
        breaks: false,
        speakers: false,
        italics: true,
        numbered: false,
        wikisource: 350..=353,
        bcponline: &["HE/decaloguec.html", "HE/penord2.html"],
        spans: vec![
            (
                "Hear the commandments".into(),
                "belongs to your neighbor".into(),
            ),
            ("The Decalogue may be said".into(), "in eternal life".into()),
        ],
    }
}

/// Morning Prayer: to the canticles after the lessons, and from the Creed.
fn morning_prayer() -> Corpus {
    service(
        "morning prayer",
        officium_core::service::services::MORNING_PRAYER_2,
        75..=102,
        &["DailyOffice/mp2.html"],
        &[
            ("Daily Morning Prayer", "read after the second Canticle"),
            ("The Apostles' Creed", "for ever and ever. Amen. Ephesians"),
        ],
    )
}

/// Morning Prayer, Rite One: to the canticles after the lessons, and from
/// the Creed.
fn morning_prayer_1() -> Corpus {
    service(
        "morning prayer, rite one",
        officium_core::service::services::MORNING_PRAYER_1,
        37..=60,
        &["DailyOffice/mp1.html"],
        &[
            ("Daily Morning Prayer", "read after the second Canticle"),
            // Wikisource's heading curls its apostrophe; its anchor doesn't.
            ("Creed", "for ever and ever. Amen. Ephesians"),
        ],
    )
}

/// Evening Prayer: Morning Prayer's sentences for the seasons and days,
/// which it may begin with; then its own text to the canticles after the
/// lessons, and from the Creed.
fn evening_prayer() -> Corpus {
    service(
        "evening prayer",
        officium_core::service::services::EVENING_PRAYER_2,
        75..=126,
        &["DailyOffice/mp2.html", "DailyOffice/ep2.html"],
        &[
            ("Watch, for you", "known his deeds among the peoples"),
            ("Daily Evening Prayer", "after the second Canticle"),
            ("The Apostles' Creed", "for ever and ever. Amen. Ephesians"),
        ],
    )
}

/// Evening Prayer, Rite One: Morning Prayer's sentences for the seasons and
/// days, which it may begin with; then its own text to the canticles after
/// the lessons, and from the Creed.
fn evening_prayer_1() -> Corpus {
    service(
        "evening prayer, rite one",
        officium_core::service::services::EVENING_PRAYER_1,
        37..=73,
        &["DailyOffice/mp1.html", "DailyOffice/ep1.html"],
        &[
            ("Watch ye, for ye know", "what things he hath done"),
            ("Daily Evening Prayer", "after the second Canticle"),
            // Wikisource's heading curls its apostrophe; its anchor doesn't.
            ("Creed", "for ever and ever. Amen. Ephesians"),
        ],
    )
}

/// Noonday: to its psalms, which are the Psalter's (checked there), and
/// from the Gloria after them.
fn noonday() -> Corpus {
    service(
        "noonday",
        officium_core::service::services::NOONDAY,
        103..=107,
        &["DailyOffice/noonday.html"],
        &[
            (
                "An Order of Service",
                "selection from Psalms 120 through 133",
            ),
            (
                "At the end of the Psalms",
                "The service concludes as follows",
            ),
            ("Let us bless the Lord", "Thanks be to God"),
        ],
    )
}

/// Compline: to its psalms, which are the Psalter's (checked there); from
/// the Gloria after them to the antiphon; then from the antiphon repeated
/// after the Song of Simeon (a canticle, checked there).
fn compline() -> Corpus {
    service(
        "compline",
        officium_core::service::services::COMPLINE,
        127..=135,
        &["DailyOffice/compline.html"],
        &[
            ("An Order for Compline", "selections may be substituted"),
            ("At the end of the Psalms", "In Easter Season, add"),
            ("All repeat the Antiphon", "bless us and keep us"),
        ],
    )
}

/// The Holy Eucharist, Rite Two: to the dismissal; Eucharistic Prayers B, C
/// and D, without the bidding to the Lord's Prayer the book prints again
/// after each; the Offertory Sentences and the Proper Prefaces.
fn eucharist_2() -> Corpus {
    service_as_printed(
        "eucharist, rite two",
        &eucharist_texts(
            officium_core::service::services::EUCHARIST_2,
            &["song-of-praise-2", "holy-communion-2", "after-communion-2"],
        ),
        355..=382,
        &[
            "HE/he2.html",
            "HE/he2-altgt.html",
            "HE/offsenthe2.html",
            "HE/pphe2.html",
        ],
        &[
            ("The Holy Eucharist", "The People respond"),
            ("Eucharistic Prayer B", "for ever. AMEN"),
            ("Eucharistic Prayer C", "from generation to generation"),
            ("Eucharistic Prayer D", "Holy Spirit, for ever and ever"),
            ("Offer to God a sacrifice", "a dwelling place eternal"),
        ],
        &[
            "Eucharistic Prayer: B",
            "Eucharistic Prayer: C",
            "Eucharistic Prayer: D",
            "Offertory sentence:",
            "Proper Preface:",
            "officiant: deacon",
            "Holy Communion:",
            "After the Prayers of the People:",
            "To end:",
        ],
    )
}

/// A Eucharist's texts, with its smaller headings and its Holy Communion
/// (a shared part, the book's text here), but for the headings when the
/// Penitential Order begins the service: its title, short, and the Word of
/// God's again, after it.
fn eucharist_texts(template: &str, communion: &[&str]) -> Vec<(String, String)> {
    let t = officium_core::service::Template::parse(template).expect("the template parses");
    let unchecked = [
        "The service begins with: A Penitential Order",
        "The Word of God",
    ];
    t.texts_with_parts(true, communion)
        .into_iter()
        .filter(|(at, _)| !unchecked.contains(&at.as_str()))
        .collect()
}

/// The Holy Eucharist, Rite One: to the dismissal; Eucharistic Prayer II,
/// without the bidding to the Lord's Prayer the book prints again after it;
/// the Offertory Sentences and the Proper Prefaces.
fn eucharist_1() -> Corpus {
    service_as_printed(
        "eucharist, rite one",
        &eucharist_texts(
            officium_core::service::services::EUCHARIST_1,
            &["holy-communion-1"],
        ),
        323..=349,
        &[
            "HE/he1.html",
            "HE/he1-altgt.html",
            "HE/offsenthe1.html",
            "HE/pphe1.html",
        ],
        &[
            ("The Holy Eucharist", "The People respond"),
            ("Eucharistic Prayer II", "world without end. AMEN"),
            ("Offer to God a sacrifice", "a dwelling place eternal"),
        ],
        &[
            "Eucharistic Prayer: II",
            "Offertory sentence:",
            "Proper Preface:",
            "officiant: deacon",
            "Holy Communion:",
            "After the Prayers of the People:",
            "To end:",
        ],
    )
}

/// The Burial of the Dead, Rite Two, its rubrics with it, as the book's
/// italics are both its rubrics and words of the text (*N.*, *him*): to the
/// Committal's dismissals. The Peace and the Holy Communion at the Eucharist
/// are the Eucharist's, checked with it; Christ our Passover is Morning
/// Prayer's.
fn burial_1() -> Corpus {
    let t = officium_core::service::Template::parse(officium_core::service::services::BURIAL_1)
        .expect("the template parses");
    let peace = [
        "The Peace",
        "All stand. The Celebrant says to the people",
        "The peace of the Lord be always with you.",
        "And with thy spirit.",
        "Then the Ministers and People may greet one another in the name of the Lord.",
    ];
    // The book doesn't print the Creed, nor the Lord's Prayer but at the
    // Committal; it prints the saint's name in brackets, in one prayer.
    let mut committal = false;
    let texts: Vec<_> = t
        .texts_and_rubrics()
        .into_iter()
        .skip(1)
        .filter(|(at, text)| !(at == "The Peace" && peace.contains(&text.as_str())))
        .filter(|(at, _)| !at.ends_with("Pascha nostrum") && !at.ends_with(": A saint named"))
        .filter(|(at, text)| !(at == "The Apostles’ Creed: Said" && text.starts_with("I believe")))
        .filter(|(at, text)| {
            committal |= at.starts_with("The Committal");
            committal || !text.starts_with("Our Father")
        })
        .collect();
    Corpus {
        name: "burial, rite one",
        // The Consecration of a Grave, said before the Committal, which
        // the book prints after it.
        ours: in_order(&texts, &["The Consecration of a Grave:"]),
        breaks: false,
        speakers: true,
        italics: true,
        numbered: false,
        wikisource: 469..=487,
        bcponline: &["PastoralOffices/BurialI.html"],
        // Without the book's lists of the readings, which are choices.
        spans: [
            ("All stand while one or more", "concludes the Readings"),
            ("Psalm 42", "both alike"),
            ("Psalm 23", "death of his saints"),
            ("The Gospel", "Glory be to thee, O Lord"),
            (
                "At the end of the Gospel",
                "may come to thy heavenly kingdom",
            ),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .to_vec(),
    }
}

fn burial_2() -> Corpus {
    let t = officium_core::service::Template::parse(officium_core::service::services::BURIAL_2)
        .expect("the template parses");
    let peace = [
        "The Peace",
        "All stand. The Celebrant says to the people",
        "The peace of the Lord be always with you.",
        "And also with you.",
        "Then the Ministers and People may greet one another in the name of the Lord.",
    ];
    // The Lord's Prayer is printed at the Committal, said after the Creed
    // too, without a Communion.
    let mut committal = false;
    let texts: Vec<_> = t
        .texts_and_rubrics()
        .into_iter()
        .skip(1)
        .filter(|(at, text)| !(at == "The Peace" && peace.contains(&text.as_str())))
        .filter(|(at, _)| !at.ends_with("Pascha nostrum"))
        .filter(|(at, _)| {
            committal |= at.starts_with("The Committal");
            committal || !at.starts_with("The Lord’s Prayer:")
        })
        .collect();
    Corpus {
        name: "burial, rite two",
        // The Consecration of a Grave, said before the Committal, which
        // the book prints after it.
        ours: in_order(&texts, &["The Consecration of a Grave:"]),
        breaks: false,
        speakers: true,
        italics: true,
        numbered: false,
        wikisource: 491..=503,
        bcponline: &["PastoralOffices/BurialII.html"],
        // Without the book's lists of the readings, which are choices.
        spans: [
            ("All stand while one or more", "The Liturgy of the Word"),
            ("The Gospel", "Glory to you, Lord Christ"),
            (
                "At the end of the Gospel",
                "may come to your heavenly kingdom",
            ),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .to_vec(),
    }
}

/// The Additional Prayers of the Burial of the Dead, Rite One
/// (`services/parts/`).
fn burial_prayers_1() -> Corpus {
    // Two name the one who died, as the service does.
    let texts = officium_core::service::Template::part_texts_with(
        "burial-prayers-1",
        "person deceased forms=\"man woman\"",
    )
    .expect("the part parses");
    Corpus {
        name: "burial, rite one: additional prayers",
        ours: in_order(&texts, &[]),
        breaks: false,
        speakers: false,
        italics: true,
        numbered: false,
        wikisource: 487..=489,
        bcponline: &["PastoralOffices/BurialI.html"],
        spans: vec![(
            "we yield unto thee most high".into(),
            "they may know the consolation".into(),
        )],
    }
}

/// The Additional Prayers of the Burial of the Dead, Rite Two
/// (`services/parts/`).
fn burial_prayers_2() -> Corpus {
    let texts =
        officium_core::service::Template::part_texts("burial-prayers-2").expect("the part parses");
    Corpus {
        name: "burial, rite two: additional prayers",
        ours: in_order(&texts, &[]),
        breaks: false,
        speakers: false,
        italics: true,
        numbered: false,
        wikisource: 503..=505,
        bcponline: &["PastoralOffices/BurialII.html"],
        spans: vec![(
            "Almighty God, with whom still live".into(),
            "the consolation of your".into(),
        )],
    }
}

/// An Order for Burial (`services/starting/`): its directions, which the
/// book numbers. The Creed, the Lord's Prayer and the Peace are the Burial
/// of the Dead's, checked with it; the direction for the Communion, which
/// comes before the commendation, the book prints last.
fn order_for_burial() -> Corpus {
    let (_, src) = officium_core::parish::STARTING
        .iter()
        .find(|(name, _)| *name == "order-for-burial")
        .expect("the template is there");
    let t = officium_core::service::Template::parse(src).expect("the template parses");
    let peace = [
        "The Peace",
        "All stand. The Celebrant says to the people",
        "The peace of the Lord be always with you.",
        "And also with you.",
        "Then the Ministers and People may greet one another in the name of the Lord.",
    ];
    let texts: Vec<_> = t
        .texts_and_rubrics()
        .into_iter()
        .skip(1)
        .filter(|(at, text)| !(at == "The Peace" && peace.contains(&text.as_str())))
        .filter(|(at, _)| {
            !at.starts_with("The Apostles’ Creed:") && !at.starts_with("The Lord’s Prayer:")
        })
        // The heading, and the people's response to the Gospel, are Rite
        // Two's.
        .filter(|(_, text)| text != "The Commendation" && text != "Glory to you, Lord Christ.")
        .collect();
    Corpus {
        name: "an order for burial",
        ours: in_order(&texts, &["The Peace"]),
        breaks: false,
        speakers: false,
        italics: true,
        numbered: true,
        wikisource: 506..=506,
        bcponline: &["PastoralOffices/burialorder.html"],
        spans: vec![(
            "The body is received".into(),
            "eucharistic prayers may be used".into(),
        )],
    }
}

/// Holy Baptism, its rubrics with it, as the book's italics are both its
/// rubrics and words of the text (*N.*, *these persons*). The Holy Communion
/// at the Eucharist is the Eucharist's, checked with it.
fn baptism() -> Corpus {
    let t = officium_core::service::Template::parse(officium_core::service::services::BAPTISM)
        .expect("the template parses");
    // The Sermon is printed once, after the Gospel: "Or the Sermon may be
    // preached after the Peace", where it's a choice.
    let mut sermon = false;
    let texts: Vec<_> = t
        .texts_and_rubrics()
        .into_iter()
        .skip(1)
        .filter(|(_, text)| {
            let again = sermon && text == "The Sermon";
            sermon |= text == "The Sermon";
            !again
        })
        .collect();
    Corpus {
        name: "baptism",
        ours: in_order(&texts, &[]),
        breaks: false,
        speakers: true,
        italics: true,
        numbered: false,
        wikisource: 299..=311,
        bcponline: &["Baptism/holybaptism.html"],
        // Without what's for a bishop: the presentation for Confirmation,
        // Reception or Reaffirmation, the Consecration of the Chrism, and
        // what follows the Baptism then.
        spans: [
            // To the line after the examination's last answer.
            (
                "A hymn, psalm, or anthem may be sung",
                "When there are others to be presented",
            ),
            ("After all have been presented", "be all honor and"),
            ("The Baptism", "And also with you"),
            ("At the Eucharist", "fullness of God"),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .to_vec(),
    }
}

/// The Celebration and Blessing of a Marriage, its rubrics with it, as the
/// book's italics are both its rubrics and words of the text (*N.*, *this
/// ring*). The Holy Communion at the Eucharist is the Eucharist's, checked
/// with it.
fn marriage() -> Corpus {
    let t = officium_core::service::Template::parse(officium_core::service::services::MARRIAGE)
        .expect("the template parses");
    // The presentation is the Additional Directions' (p. 437), where the
    // service points to them: read against the scan. Its Collect, Lessons
    // and Prayers are shared parts, the book's text here.
    let texts: Vec<_> = t
        .texts_and_rubrics_with(&["marriage-collect", "marriage-lessons", "marriage-prayers"])
        .into_iter()
        .skip(1)
        .filter(|(at, text)| {
            !at.starts_with("A presentation or giving in marriage")
                && !(at == "The Declaration of Consent" && text == "I do.")
        })
        .collect();
    Corpus {
        name: "marriage",
        ours: in_order(&texts, &[]),
        breaks: false,
        speakers: true,
        italics: true,
        numbered: false,
        wikisource: 423..=432,
        bcponline: &["PastoralOffices/marriage.html"],
        // Without the book's lists of the readings, which are choices.
        spans: [
            ("At the time appointed", "always concludes"),
            (
                "When a passage from the Gospel",
                "Glory to you, Lord Christ",
            ),
            (
                "After the Gospel, the Reader says",
                "As the wedding party leaves the church",
            ),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .to_vec(),
    }
}

/// The Blessing of a Civil Marriage: its own words, after the Gospel. Its
/// beginning is the Eucharist's, Rite Two, and its Collect, Lessons and
/// Prayers the Marriage service's, checked with them.
fn civil_marriage() -> Corpus {
    let t =
        officium_core::service::Template::parse(officium_core::service::services::CIVIL_MARRIAGE)
            .expect("the template parses");
    let texts: Vec<_> = t
        .texts_and_rubrics()
        .into_iter()
        .skip_while(|(_, text)| !text.starts_with("After the Gospel (and homily)"))
        .collect();
    Corpus {
        name: "blessing of a civil marriage",
        ours: in_order(&texts, &[]),
        breaks: false,
        speakers: true,
        italics: true,
        numbered: false,
        wikisource: 433..=434,
        bcponline: &["PastoralOffices/civilmarriage.html"],
        spans: vec![(
            "After the Gospel (and homily)".into(),
            "The Congregation responds".into(),
        )],
    }
}

/// An Order for Marriage (`services/starting/`): its directions, which the
/// book numbers, and the vows, which it prints once for either to say: the
/// man's are checked. The Peace and the Holy Communion are Rite Two's.
fn order_for_marriage() -> Corpus {
    let (_, src) = officium_core::parish::STARTING
        .iter()
        .find(|(name, _)| *name == "order-for-marriage")
        .expect("the template is there");
    let t = officium_core::service::Template::parse(src).expect("the template parses");
    let peace = [
        "The Peace",
        "The peace of the Lord be always with you.",
        "And also with you.",
    ];
    let texts: Vec<_> = t
        .texts_and_rubrics()
        .into_iter()
        .skip(1)
        .filter(|(at, text)| !(at == "The Peace" && peace.contains(&text.as_str())))
        .filter(|(at, text)| !(at.starts_with("The vows:") && text.contains("husband")))
        // The people's response to the Gospel is Rite Two's.
        .filter(|(_, text)| text != "Glory to you, Lord Christ.")
        .collect();
    Corpus {
        name: "an order for marriage",
        ours: in_order(&texts, &[]),
        breaks: false,
        speakers: false,
        italics: true,
        numbered: true,
        wikisource: 435..=436,
        bcponline: &["PastoralOffices/an_order_for_marriage.html"],
        spans: vec![(
            "The laws of the State".into(),
            "according to the Order on page 401".into(),
        )],
    }
}

/// The Psalter's headings, which aren't the psalms' text: "Book Two",
/// "Second Day: Morning Prayer".
fn furniture(l: &Line) -> bool {
    let t = l.text.replace([ITALIC, ROMAN], "");
    let t = t.trim();
    let book = ["One", "Two", "Three", "Four", "Five"].map(|n| format!("Book {n}"));
    book.iter().any(|b| b == t)
        || t.ends_with("Day: Morning Prayer")
        || t.ends_with("Day: Evening Prayer")
}

/// A number alone on its line: a text's number in a list of them.
fn numbering(l: &Line) -> bool {
    let t = l.text.replace([ITALIC, ROMAN], "");
    let t = t.trim();
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}

/// The line without the number before its words: "1. The body".
fn unnumbered(mut l: Line) -> Line {
    // After the italics the line begins with, as bcponline's numbered
    // rubrics do (p. 435).
    let t = l.text.trim_start();
    let marks = t.len() - t.trim_start_matches([ITALIC, ROMAN]).len();
    let (marks, t) = t.split_at(marks);
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    if digits > 0
        && let Some(rest) = t[digits..].strip_prefix('.')
        && rest.starts_with(char::is_whitespace)
    {
        l.text = format!("{marks}{}", rest.trim_start());
    }
    l
}

/// The lines without the names of who says them: a line of its own
/// ("Officiant", the suffrages' "A"), or before the words ("V.").
fn without_speakers(lines: Vec<Line>) -> Vec<Line> {
    const ALONE: [&str; 6] = [
        "Officiant",
        "People",
        "Reader",
        "Officiant and People",
        "A",
        "B",
    ];
    // Set in italics before the words, where the italics count.
    const BEFORE: [&str; 10] = [
        "Officiant",
        "People",
        "Reader",
        "Celebrant",
        "Deacon",
        "Sponsor",
        "Candidate",
        "Question",
        "Answer",
        "Leader",
    ];
    lines
        .into_iter()
        .filter(|l| {
            let t = l.text.replace([ITALIC, ROMAN, markup::INDENT], "");
            !ALONE.contains(&t.trim()) && !BEFORE.contains(&t.trim())
        })
        .map(|mut l| {
            if let Some(rest) = l.text.trim_start().strip_prefix(ITALIC)
                && let Some((who, words)) = rest.split_once(ROMAN)
                && BEFORE.contains(&who.trim())
            {
                l.text = words.to_owned();
            }
            let t = l.text.trim_start();
            for p in ["V.", "R."] {
                if let Some(rest) = t.strip_prefix(p) {
                    l.text = rest.to_owned();
                    break;
                }
            }
            l
        })
        .collect()
}

fn plain(l: &Line) -> Vec<String> {
    words(&l.text.replace([ITALIC, ROMAN], ""))
}

/// The lines from the one with `start` to the end of the paragraph with
/// `end`, and the index of the line after them.
fn crop(lines: &[Line], start: &str, end: &str) -> Result<(Vec<Line>, usize), String> {
    let has = |l: &Line, w: &[String]| plain(l).windows(w.len()).any(|x| x == w);
    let (start, end) = (words(start), words(end));
    let i = lines
        .iter()
        .position(|l| has(l, &start))
        .ok_or_else(|| format!("no `{}`", join_owned(&start)))?;
    let j = lines[i..]
        .iter()
        .position(|l| has(l, &end))
        .ok_or_else(|| format!("no `{}`", join_owned(&end)))?
        + i;
    // The paragraph ends at a blank line or with its page.
    let k = lines[j..]
        .iter()
        .position(|l| l.text.is_empty() || l.page != lines[j].page)
        .map_or(lines.len(), |k| k + j);
    Ok((lines[i..k].to_vec(), k))
}

fn join_owned(w: &[String]) -> String {
    join(&w.iter().map(String::as_str).collect::<Vec<_>>())
}

/// A place where a witness reads otherwise.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Difference {
    witness: String,
    at: String,
    ours: String,
    theirs: String,
}

fn toks(s: &[Tok]) -> Vec<&str> {
    s.iter().map(|t| t.s.as_str()).collect()
}

fn compare(corpus: &Corpus, witness: &str, theirs: &Stream) -> Vec<(Difference, String)> {
    let a: Vec<&str> = corpus.ours.toks.iter().map(|t| t.s.as_str()).collect();
    let b: Vec<&str> = theirs.toks.iter().map(|t| t.s.as_str()).collect();
    let ops = capture_diff_slices(Algorithm::Myers, &a, &b);
    // Runs of changes, as (ours, theirs) ranges.
    let mut runs: Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> = Vec::new();
    let mut open = false;
    for op in ops {
        let (o, t) = (op.old_range(), op.new_range());
        if matches!(op, DiffOp::Equal { .. }) {
            open = false;
            continue;
        }
        match runs.last_mut() {
            Some(r) if open => {
                r.0.end = o.end;
                r.1.end = t.end;
            }
            _ => runs.push((o, t)),
        }
        open = true;
    }
    runs.into_iter()
        .map(|(o, t)| {
            let ours = &corpus.ours.toks;
            let at = ours
                .get(o.start)
                .filter(|_| !o.is_empty())
                .or_else(|| ours.get(o.start.saturating_sub(1)))
                .map(|t| t.at.clone())
                .unwrap_or_default();
            let page = theirs
                .toks
                .get(t.start)
                .or_else(|| theirs.toks.get(t.start.saturating_sub(1)))
                .map(|t| t.at.clone())
                .unwrap_or_default();
            let before = join(&toks(&ours[o.start.saturating_sub(4)..o.start]));
            let after = join(&toks(&ours[o.end..(o.end + 4).min(ours.len())]));
            let d = Difference {
                witness: witness.into(),
                at,
                ours: join(&toks(&ours[o.clone()])),
                theirs: join(&toks(&theirs.toks[t])),
            };
            let shown = format!(
                "{} ({witness}{}{page}): …{before} [{} → {}] {after}…",
                d.at,
                if page.is_empty() { "" } else { ", " },
                d.ours,
                d.theirs
            );
            (d, shown)
        })
        .collect()
}

fn known() -> Result<Vec<Difference>, String> {
    let path = data_dir().join("differences.kdl");
    let src = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let doc = KdlDocument::parse_v2(&src).map_err(|e| format!("differences.kdl: {e}"))?;
    let mut out = Vec::new();
    for n in doc.nodes() {
        let arg = |i: usize| {
            n.entries()
                .iter()
                .filter(|e| e.name().is_none())
                .nth(i)
                .and_then(|e| e.value().as_string())
                .map(str::to_owned)
        };
        let prop = |k: &str| n.get(k).and_then(|v| v.as_string()).map(str::to_owned);
        let bad = || format!("differences.kdl: `{n}`");
        if n.name().value() != "difference" || prop("why").is_none_or(|w| w.trim().is_empty()) {
            return Err(bad());
        }
        out.push(Difference {
            witness: arg(0).ok_or_else(bad)?,
            at: arg(1).ok_or_else(bad)?,
            ours: prop("ours").ok_or_else(bad)?,
            theirs: prop("theirs").ok_or_else(bad)?,
        });
    }
    Ok(out)
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn corpora() -> [Corpus; 26] {
    [
        psalter(),
        canticles(1..=7, 47..=53, &["DailyOffice/mp1.html"]),
        canticles(8..=21, 85..=96, &["DailyOffice/mp2.html"]),
        collects(Language::Contemporary),
        collects(Language::Traditional),
        morning_prayer_1(),
        morning_prayer(),
        noonday(),
        evening_prayer_1(),
        evening_prayer(),
        compline(),
        decalogue_1(),
        penitential_order_1(),
        eucharist_1(),
        penitential_order_2(),
        eucharist_2(),
        prayers_of_the_people(),
        burial_1(),
        burial_2(),
        burial_prayers_1(),
        burial_prayers_2(),
        order_for_burial(),
        marriage(),
        civil_marriage(),
        order_for_marriage(),
        baptism(),
    ]
}

/// The witnesses' pages for texts still to be written: the directions
/// around Holy Baptism and Marriage, and Baptism's other forms (Conditional
/// and Emergency Baptism). They're fetched with the rest, so that each text's pull
/// request is checked offline as the others are. A text's pages come off
/// these lists when its corpus lists them.
const COMING_WIKISOURCE: [std::ops::RangeInclusive<u32>; 4] =
    [298..=298, 312..=314, 422..=422, 437..=438];
const COMING_BCPONLINE: &[&str] = &[
    "Baptism/concernbaptism.html",
    "Baptism/adddirectbaptism.html",
    "PastoralOffices/concernmarriage.html",
    "PastoralOffices/adddirectmarriage.html",
    "PastoralOffices/concernburial1.html",
    "PastoralOffices/concernburial2.html",
];

/// Fetches every witness page the check reads, and those of the texts to
/// come, each once, afresh: what the Texts workflow's scheduled run saves for
/// the offline checks. A page that can't be fetched keeps its saved copy; it
/// fails only for a page with none, after fetching the rest.
pub fn fetch() -> Result<(), String> {
    let corpora = corpora();
    let pages: BTreeSet<u32> = corpora
        .iter()
        .map(|c| c.wikisource.clone())
        .chain(COMING_WIKISOURCE)
        .flatten()
        .collect();
    let paths: BTreeSet<&str> = corpora
        .iter()
        .flat_map(|c| c.bcponline.iter().copied())
        .chain(COMING_BCPONLINE.iter().copied())
        .collect();
    let mut lost = Vec::new();
    if let Err(e) = fetch::wikisource(pages.iter().copied()) {
        lost.push(e);
    }
    for path in &paths {
        if let Err(e) = fetch::bcponline(path) {
            lost.push(e);
        }
    }
    let kept = match fetch::kept() {
        0 => String::new(),
        n => format!(" ({n} kept the copies saved before)"),
    };
    eprintln!(
        "fetched Wikisource's {} pages and bcponline's {}{kept}",
        pages.len(),
        paths.len()
    );
    if lost.is_empty() {
        Ok(())
    } else {
        Err(lost.join("\n"))
    }
}

pub fn run(only: Option<&str>) -> Result<(), String> {
    let known = known()?;
    let corpora = corpora();
    let mut found: Vec<(Difference, String)> = Vec::new();
    let mut skipped = Vec::new();
    for c in corpora
        .iter()
        .filter(|c| only.is_none_or(|o| c.name.starts_with(o)))
    {
        let pages = || -> Result<(Vec<Line>, Vec<Line>), String> {
            let ws = fetch::wikisource(c.wikisource.clone())?;
            let ws = ws
                .iter()
                .flat_map(|(p, t)| markup::wikitext(*p, t))
                .collect();
            let mut bo = Vec::new();
            for page in c.bcponline {
                bo.extend(markup::html(&fetch::bcponline(page)?));
                bo.push(Line {
                    text: String::new(),
                    page: None,
                });
            }
            Ok((ws, bo))
        };
        let (ws, bo) = match pages() {
            Ok(p) => p,
            // A text whose pages aren't saved yet, as when it's new: the
            // scheduled run that saves them checks it.
            Err(e) if fetch::is_offline() => {
                fetch::warn(&format!("{} isn't checked: {e}", c.name));
                skipped.push(c.name);
                continue;
            }
            Err(e) => return Err(e),
        };
        for (witness, lines) in [("wikisource", ws), ("bcponline", bo)] {
            // Each stretch after the one before.
            let mut cropped = Vec::new();
            let mut from = 0;
            for (start, end) in &c.spans {
                let (stretch, next) = crop(&lines[from..], start, end)
                    .map_err(|e| format!("{} in {witness}: {e}", c.name))?;
                cropped.extend(stretch);
                from += next;
            }
            let lines = cropped;
            let mut lines: Vec<Line> = lines
                .into_iter()
                .filter(|l| !furniture(l) && !(c.numbered && numbering(l)))
                .map(|l| if c.numbered { unnumbered(l) } else { l })
                .collect();
            if c.speakers {
                lines = without_speakers(lines);
            }
            let theirs = Stream::lines(&lines, c.breaks, c.italics);
            let mut ours = Stream::default();
            ours.toks = c
                .ours
                .toks
                .iter()
                .filter(|t| c.breaks || t.s != BREAK)
                .cloned()
                .collect();
            if ours.toks.last().is_some_and(|t| t.s == BREAK) {
                ours.toks.pop();
            }
            let corpus = Corpus {
                ours,
                spans: Vec::new(),
                bcponline: &[],
                wikisource: 0..=0,
                ..*c
            };
            let diffs = compare(&corpus, witness, &theirs);
            eprintln!(
                "{}: {} tokens, {witness} {}: {} differences",
                c.name,
                corpus.ours.toks.len(),
                theirs.toks.len(),
                diffs.len()
            );
            found.extend(diffs);
        }
    }
    let seen: BTreeSet<&Difference> = found.iter().map(|(d, _)| d).collect();
    let mut failed = false;
    for (d, shown) in &found {
        if !known.contains(d) {
            failed = true;
            println!("{shown}");
            println!(
                "difference {} {} ours={} theirs={} why=\"\"\n",
                quote(&d.witness),
                quote(&d.at),
                quote(&d.ours),
                quote(&d.theirs)
            );
        }
    }
    // A difference no longer found may be one of a text not checked.
    if only.is_none() && skipped.is_empty() {
        for d in known.iter().filter(|d| !seen.contains(d)) {
            failed = true;
            println!(
                "no longer found: {} at {}: [{} → {}]",
                d.witness, d.at, d.ours, d.theirs
            );
        }
    }
    if failed {
        Err("differences not settled in data/bcp/differences.kdl".into())
    } else {
        eprintln!("every difference is settled");
        Ok(())
    }
}
