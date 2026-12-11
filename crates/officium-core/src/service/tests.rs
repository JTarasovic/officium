use super::*;
use crate::calendar::Day;

/// Fills every slot with a marker block, so tests see where slots went.
struct Marks;

impl Fill for Marks {
    fn fill(&self, slot: &Slot, _: &Choices) -> Vec<Block> {
        vec![Block::Rubric {
            text: format!("[{slot:?}]"),
        }]
    }
}

fn tags(date: &str) -> Tags {
    tags_of(&Day::of(date.parse().unwrap()))
}

fn choices(pairs: &[(&str, &str)]) -> Choices {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn morning_prayer() -> Template {
    Template::parse(services::MORNING_PRAYER_2).expect("parses")
}

fn texts(s: &Service) -> Vec<String> {
    s.blocks
        .iter()
        .map(|b| match b {
            Block::Text { lines, .. } => lines.join("/"),
            Block::Rubric { text } | Block::Heading { text } | Block::Subheading { text } => {
                text.clone()
            }
            Block::Sentence { cite, .. } => cite.clone(),
            Block::Versicles { lines } => lines[0].text.clone(),
            Block::Psalm { title, .. } => title.clone().unwrap_or_default(),
            _ => String::new(),
        })
        .collect()
}

fn chosen(s: &Service, name: &str) -> String {
    s.choices
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("no choice {name}"))
        .chosen
        .clone()
}

#[test]
fn morning_prayer_for_st_john_2026() {
    let t = morning_prayer();
    assert_eq!(t.title, "Daily Morning Prayer: Rite Two");
    let s = t.build(
        &tags("2026-12-28"),
        &choices(&[("officiant", "lay")]),
        &Marks,
    );
    // Christmastide: its sentence, antiphon and the Alleluia; the Venite;
    // a Major Feast's canticles.
    assert_eq!(chosen(&s, "sentence"), "christmas-1");
    assert_eq!(chosen(&s, "canticle-1"), "c16");
    assert_eq!(chosen(&s, "canticle-2"), "c21");
    assert_eq!(chosen(&s, "antiphon"), "christmas");
    assert_eq!(chosen(&s, "invitatory"), "venite");
    assert_eq!(chosen(&s, "confession"), "said");
    assert_eq!(chosen(&s, "officiant"), "deacon");
    let t = texts(&s);
    assert!(
        t.iter()
            .any(|l| l.starts_with("Almighty God have mercy on us,"))
    );
    assert!(!t.iter().any(|l| l.contains("The Priest alone")));
    assert!(t.iter().any(|l| l.ends_with("Amen. Alleluia.")));
    // The antiphon before and after the Venite.
    let antiphon = "Alleluia. To us a child is born: Come let us adore him. Alleluia.";
    let at: Vec<usize> = (0..t.len()).filter(|&i| t[i] == antiphon).collect();
    let venite = t.iter().position(|l| l == "Venite").unwrap();
    assert_eq!(at, [venite - 1, venite + 1]);
    // The slots, in order.
    let slots: Vec<&String> = t.iter().filter(|l| l.starts_with('[')).collect();
    assert_eq!(
        slots,
        [
            "[Hymn { name: \"opening\", label: \"A hymn may be sung\" }]",
            "[Psalms(Morning)]",
            "[Lesson(First)]",
            "[Lesson(Second)]",
            "[Lesson(Third)]",
            "[Sermon]",
            "[Collect(Contemporary)]",
            "[Hymn { name: \"anthem\", label: \"Here may be sung a hymn or anthem\" }]",
            "[Hymn { name: \"closing\", label: \"A hymn may be sung\" }]",
        ]
    );
    // Each choice listed once, the antiphon's and the lessons' ending too.
    let names: Vec<&str> = s.choices.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "sentence",
            "confession",
            "invitation",
            "officiant",
            "antiphon",
            "invitatory",
            "lessons",
            "ending",
            "canticle-1",
            "canticle-2",
            "lords-prayer",
            "suffrages",
            "weekly-collect",
            "mission",
            "general-thanksgiving",
            "chrysostom",
            "closing",
        ]
    );
}

#[test]
fn the_closing_sentence_ends_with_the_peoples_amen() {
    let s = morning_prayer().build(
        &tags("2026-12-28"),
        &choices(&[("officiant", "lay")]),
        &Marks,
    );
    let sentences: Vec<(&str, bool)> = s
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Sentence { text, amen, .. } => Some((text.as_str(), *amen)),
            _ => None,
        })
        .collect();
    let (opening, closing) = (sentences[0], sentences[sentences.len() - 1]);
    assert!(!opening.1, "{opening:?}");
    assert!(closing.1, "{closing:?}");
    assert!(
        closing.0.ends_with("be with us all evermore."),
        "{closing:?}"
    );
}

#[test]
fn the_prayer_book_is_acknowledged() {
    let s = morning_prayer().build(
        &tags("2026-12-28"),
        &choices(&[("officiant", "lay")]),
        &Marks,
    );
    assert_eq!(s.acknowledgments(), [BCP]);
}

#[test]
fn a_priest_absolves() {
    let s = morning_prayer().build(
        &tags("2026-12-28"),
        &choices(&[("officiant", "priest")]),
        &Marks,
    );
    let t = texts(&s);
    let i = t
        .iter()
        .position(|l| l == "The Priest alone stands and says")
        .unwrap();
    assert!(t[i + 1].starts_with("Almighty God have mercy on you,"));
    // The people's Amen, set apart.
    let Block::Text { amen, lines, .. } = &s.blocks[i + 1] else {
        panic!()
    };
    assert!(amen);
    assert!(lines[0].ends_with("eternal life."));
}

#[test]
fn the_seasons_pick_the_defaults() {
    let t = morning_prayer();
    let lay = choices(&[("officiant", "lay")]);
    let pick = |date: &str| {
        let s = t.build(&tags(date), &lay, &Marks);
        (
            chosen(&s, "sentence"),
            chosen(&s, "antiphon"),
            chosen(&s, "invitatory"),
        )
    };
    let own = |a: &str, b: &str, c: &str| (a.to_owned(), b.to_owned(), c.to_owned());
    assert_eq!(pick("2026-12-07"), own("advent-1", "advent", "venite"));
    assert_eq!(pick("2027-01-06"), own("epiphany-1", "epiphany", "venite"));
    assert_eq!(pick("2027-02-17"), own("lent-1", "lent", "venite"));
    assert_eq!(pick("2027-03-23"), own("holy-week-1", "lent", "venite"));
    assert_eq!(pick("2027-03-25").1, "lent"); // the Annunciation, in Lent
    assert_eq!(
        pick("2027-03-29"),
        own("easter-1", "easter", "pascha-nostrum")
    );
    assert_eq!(pick("2027-05-10"), own("easter-1", "ascension", "venite"));
    assert_eq!(pick("2027-05-16"), own("easter-1", "pentecost", "venite"));
    assert_eq!(pick("2027-05-23"), own("trinity", "trinity", "venite"));
    assert_eq!(pick("2027-07-22"), own("saints-1", "saints", "venite"));
    assert_eq!(pick("2027-07-20"), own("any-1", "earth", "venite"));
    // St. Mark, transferred into Easter Week's octave: the season's
    // antiphon; given the saints', it has its Alleluias.
    assert_eq!(pick("2027-04-26").1, "easter");
    let s = t.build(
        &tags("2027-04-26"),
        &choices(&[("antiphon", "saints")]),
        &Marks,
    );
    assert!(texts(&s).contains(
        &"Alleluia. The Lord is glorious in his saints: Come let us adore him. Alleluia.".into()
    ));
    // No Alleluia after the Gloria in Lent.
    let s = t.build(&tags("2027-02-17"), &lay, &Marks);
    assert!(texts(&s).iter().any(|l| l.ends_with("for ever. Amen.")));
}

#[test]
fn the_canticles_suggested_for_the_day() {
    let t = morning_prayer();
    let pick = |date: &str| {
        let s = t.build(&tags(date), &Choices::new(), &Marks);
        (chosen(&s, "canticle-1"), chosen(&s, "canticle-2"))
    };
    let own = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    // BCP p. 144, a week after Pentecost with no Holy Day in it.
    assert_eq!(pick("2027-06-13"), own("c16", "c21")); // Sunday
    assert_eq!(pick("2027-06-14"), own("c9", "c19"));
    assert_eq!(pick("2027-06-15"), own("c13", "c18"));
    assert_eq!(pick("2027-06-16"), own("c11", "c16"));
    assert_eq!(pick("2027-06-17"), own("c8", "c20"));
    assert_eq!(pick("2027-06-18"), own("c10", "c18"));
    assert_eq!(pick("2027-06-19"), own("c12", "c19"));
    // The seasons'.
    assert_eq!(pick("2026-12-06"), own("c11", "c16")); // Advent Sunday
    assert_eq!(pick("2026-12-10"), own("c8", "c19")); // Advent Thursday
    assert_eq!(pick("2027-02-21"), own("c14", "c16")); // Lent Sunday
    assert_eq!(pick("2027-02-26"), own("c14", "c18")); // Lent Friday
    assert_eq!(pick("2027-04-04"), own("c8", "c21")); // Easter Sunday
    // Major Feasts.
    assert_eq!(pick("2027-03-28"), own("c16", "c21")); // Easter Day
    assert_eq!(pick("2026-12-29"), own("c16", "c21")); // Holy Innocents
}

fn morning_prayer_rite_one() -> Template {
    Template::parse(services::MORNING_PRAYER_1).expect("parses")
}

#[test]
fn morning_prayer_rite_one_for_st_john_2026() {
    let t = morning_prayer_rite_one();
    assert_eq!(t.title, "Daily Morning Prayer: Rite One");
    let s = t.build(
        &tags("2026-12-28"),
        &choices(&[("officiant", "priest")]),
        &Marks,
    );
    assert_eq!(chosen(&s, "sentence"), "christmas-1");
    assert_eq!(chosen(&s, "antiphon"), "christmas");
    assert_eq!(chosen(&s, "creed"), "traditional");
    let t = texts(&s);
    assert!(
        t.iter()
            .any(|l| l.starts_with("The Almighty and merciful Lord grant you absolution"))
    );
    let antiphon = "Alleluia. Unto us a child is born: O come, let us adore him. Alleluia.";
    assert_eq!(t.iter().filter(|l| *l == antiphon).count(), 2);
    // The traditional collect of the day.
    assert!(t.iter().any(|l| l == "[Collect(Traditional)]"));
}

#[test]
fn the_canticles_suggested_for_the_day_in_rite_one() {
    let t = morning_prayer_rite_one();
    let pick = |date: &str| {
        let s = t.build(&tags(date), &Choices::new(), &Marks);
        (chosen(&s, "canticle-1"), chosen(&s, "canticle-2"))
    };
    let own = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    // BCP p. 144, of each pair the Rite One canticle: a week after
    // Pentecost with no Holy Day in it.
    assert_eq!(pick("2027-06-13"), own("c4", "c7")); // Sunday
    assert_eq!(pick("2027-06-14"), own("c9", "c19"));
    assert_eq!(pick("2027-06-15"), own("c2", "c18"));
    assert_eq!(pick("2027-06-16"), own("c11", "c4"));
    assert_eq!(pick("2027-06-17"), own("c8", "c6"));
    assert_eq!(pick("2027-06-18"), own("c10", "c18"));
    assert_eq!(pick("2027-06-19"), own("c1", "c19"));
    // The seasons'.
    assert_eq!(pick("2026-12-06"), own("c11", "c4")); // Advent Sunday
    assert_eq!(pick("2026-12-10"), own("c8", "c19")); // Advent Thursday
    assert_eq!(pick("2027-02-21"), own("c14", "c4")); // Lent Sunday
    assert_eq!(pick("2027-02-26"), own("c14", "c18")); // Lent Friday
    assert_eq!(pick("2027-04-04"), own("c8", "c7")); // Easter Sunday
    assert_eq!(pick("2027-01-03"), own("c4", "c7")); // Christmas Sunday
    // Major Feasts.
    assert_eq!(pick("2027-03-28"), own("c4", "c7")); // Easter Day
    assert_eq!(pick("2026-12-29"), own("c4", "c7")); // Holy Innocents
}

#[test]
fn a_slot_brings_what_follows_it_only_when_filled() {
    struct Lessons;
    impl Fill for Lessons {
        fn fill(&self, slot: &Slot, _: &Choices) -> Vec<Block> {
            match slot {
                Slot::Lesson(Reading::First) => vec![Block::Rubric { text: "L1".into() }],
                _ => Vec::new(),
            }
        }
    }
    let t = Template::parse(
        "title \"T\"
lesson first { text \"after 1\"; }
lesson second { text \"after 2\"; }
",
    )
    .unwrap();
    let s = t.build(&tags("2027-01-18"), &Choices::new(), &Lessons);
    assert_eq!(texts(&s), ["L1", "after 1"]);
}

#[test]
fn the_book_canticles_and_psalms() {
    let t = Template::parse(
        "title \"T\"
canticle 9
psalm 95
canticle 1
",
    )
    .unwrap();
    let s = t.build(&tags("2027-01-18"), &Choices::new(), &Marks);
    let titles = texts(&s);
    assert_eq!(titles[..2], ["The First Song of Isaiah", "Psalm 95"]);
    // The Benedicite in its sections, under its title.
    assert_eq!(titles[2], "A Song of Creation");
    assert!(titles[3].starts_with("I "), "{titles:?}");
    assert!(
        error(
            "title \"T\"
canticle 22
"
        )
        .message
        .contains("no canticle 22")
    );
    assert!(
        error(
            "title \"T\"
psalm 151
"
        )
        .message
        .contains("no psalm 151")
    );
}

#[test]
fn the_user_changes_a_choice() {
    let s = morning_prayer().build(
        &tags("2026-12-28"),
        &choices(&[
            ("officiant", "lay"),
            ("invitatory", "jubilate"),
            ("confession", "omitted"),
            ("antiphon", "none"),
        ]),
        &Marks,
    );
    let t = texts(&s);
    assert!(t.contains(&"Jubilate".to_owned()));
    assert!(!t.contains(&"Venite".to_owned()));
    assert!(!t.contains(&"Confession of Sin".to_owned()));
    let c = s.choices.iter().find(|c| c.name == "invitatory").unwrap();
    assert_eq!(
        (c.default.as_str(), c.chosen.as_str()),
        ("venite", "jubilate")
    );
    // Choices not met (the absolution, with the Confession left out) aren't listed.
    assert!(!s.choices.iter().any(|c| c.name == "officiant"));
    // An unknown option falls back to the default.
    let s = morning_prayer().build(
        &tags("2026-12-28"),
        &choices(&[("invitatory", "magnificat")]),
        &Marks,
    );
    assert_eq!(chosen(&s, "invitatory"), "venite");
}

#[test]
fn canticle_verses() {
    let v = verses(
        "Alleluia.\nChrist our Passover has been sacrificed for us; *\n    therefore let us keep the feast,\nNot with the old leaven, *\n    but with sincerity. Alleluia.\n\nFor he is our God,\nand we are his people. *\n    Oh, that today\n    you would hearken!\nAlleluia.\n",
    )
    .unwrap();
    let f = |i: usize| (v[i].first.clone(), v[i].second.clone(), v[i].stanza);
    assert_eq!(v.len(), 4);
    assert_eq!(
        f(0),
        (
            vec![
                "Alleluia.".into(),
                "Christ our Passover has been sacrificed for us;".into()
            ],
            vec!["therefore let us keep the feast,".into()],
            false
        )
    );
    assert!(!f(1).2);
    assert_eq!(f(2).0, ["For he is our God,", "and we are his people."]);
    assert_eq!(f(2).1, ["Oh, that today", "you would hearken!"]);
    assert!(f(2).2);
    assert_eq!(f(3), (vec!["Alleluia.".into()], vec![], false));
    assert!(verses("  indented first\n").is_err());
    assert!(verses("\n\n").is_err());
}

fn error(src: &str) -> Error {
    Template::parse(src).expect_err("an error")
}

#[test]
fn mistakes_are_reported_where_they_are() {
    let e = error("title \"T\"\nheading \"A\"\n  rubrik \"“B”\"\n");
    assert_eq!((e.line, e.column), (3, 3));
    assert!(e.message.contains("`rubrik`"), "{e}");

    let e = error("title \"T\"\ntext \"x\" when=advnt\n");
    assert_eq!(e.line, 2);
    assert!(e.message.contains("`advnt`"), "{e}");

    let e = error("title \"T\"\nchoose a { option x; option x; }\n");
    assert!(e.message.contains("second option `x`"), "{e}");

    let e = error("title \"T\"\nchoose a\n");
    assert!(e.message.contains("none came before"), "{e}");

    let e = error("title \"T\"\nversicles { bishop \"x\"; }\n");
    assert!(e.message.contains("`bishop`"), "{e}");

    let e = error("title \"T\"\ncanticle \"   oops *\"\n");
    assert!(e.message.contains("indented line"), "{e}");

    let e = error("title \"T\"\nsentence \"x\"\n");
    assert!(e.message.contains("`cite`"), "{e}");

    let e = error("heading \"A\"\n");
    assert!(e.message.contains("no title"), "{e}");

    let e = error("title \"T\"\ntext \"unterminated\n");
    assert_eq!(e.line, 2, "{e}");
}

#[test]
fn conditions_combine() {
    let t = Template::parse(
        "title \"T\"\ntext \"a\" when=\"advent lent+friday\"\ntext \"b\" unless=lent\ntext \"c\" when=easter unless=easter-week\n",
    )
    .unwrap();
    let got = |date: &str| texts(&t.build(&tags(date), &Choices::new(), &Marks)).join(",");
    assert_eq!(got("2026-12-07"), "a,b");
    assert_eq!(got("2027-02-19"), "a"); // a Friday in Lent
    assert_eq!(got("2027-02-18"), "");
    assert_eq!(got("2027-03-29"), "b"); // Easter Week
    assert_eq!(got("2027-04-05"), "b,c");
}

#[test]
fn blocks_serialize_for_the_typst_template() {
    let v = serde_json::to_value(Block::Text {
        lines: vec!["a".into()],
        people: true,
        amen: false,
    })
    .unwrap();
    assert_eq!(
        v,
        serde_json::json!({"kind": "text", "lines": ["a"], "people": true, "amen": false})
    );
}

#[test]
fn the_docs_list_every_tag() {
    let docs = include_str!("../../../../docs/services.md");
    for tag in known_tags() {
        assert!(
            docs.contains(&format!("`{tag}`")),
            "docs/services.md lacks `{tag}`"
        );
    }
}

#[test]
fn the_docs_examples_parse() {
    // The examples, with their elisions filled, as a whole template.
    let docs = include_str!("../../../../docs/services.md");
    let mut src = String::from("title \"T\"\n");
    for block in docs.split("```kdl\n").skip(1) {
        let block = block.split("```").next().unwrap();
        if block.starts_with("title") {
            continue;
        }
        src.push_str(&block.replace("{ … }", "{ text \"x\" }"));
    }
    Template::parse(&src).unwrap_or_else(|e| panic!("{e}\n{src}"));
}

fn evening_prayer() -> Template {
    Template::parse(services::EVENING_PRAYER_2).expect("parses")
}

#[test]
fn evening_prayer_for_st_john_2026() {
    let t = evening_prayer();
    assert_eq!(t.title, "Daily Evening Prayer: Rite Two");
    let s = t.build(
        &tags("2026-12-28"),
        &choices(&[("officiant", "priest")]),
        &Marks,
    );
    // Christmastide's sentence from Morning Prayer's; O Gracious Light; a
    // Major Feast's canticles.
    assert_eq!(chosen(&s, "sentence"), "christmas-1");
    assert_eq!(chosen(&s, "light"), "phos-hilaron");
    assert_eq!(chosen(&s, "lessons"), "once");
    assert_eq!(chosen(&s, "canticle-1"), "c15");
    assert_eq!(chosen(&s, "canticle-2"), "c17");
    assert_eq!(chosen(&s, "weekly-collect"), "peace");
    assert_eq!(chosen(&s, "mission"), "father-of-all");
    let t = texts(&s);
    assert!(t.iter().any(|l| l == "O God, make speed to save us."));
    assert!(t.iter().any(|l| l == "O Gracious Light"));
    assert!(
        t.iter()
            .any(|l| l.starts_with("Almighty God have mercy on you,"))
    );
    let slots: Vec<&String> = t.iter().filter(|l| l.starts_with('[')).collect();
    assert_eq!(
        slots,
        [
            "[Hymn { name: \"opening\", label: \"A hymn may be sung\" }]",
            "[Psalms(Evening)]",
            "[Lesson(First)]",
            "[Lesson(Second)]",
            "[Lesson(Third)]",
            "[Sermon]",
            "[Collect(Contemporary)]",
            "[Hymn { name: \"anthem\", label: \"Here may be sung a hymn or anthem\" }]",
            "[Hymn { name: \"closing\", label: \"A hymn may be sung\" }]",
        ]
    );
    // Its own sentences after Pentecost; a hymn in place of O Gracious Light.
    let s = evening_prayer().build(&tags("2027-07-20"), &choices(&[("light", "hymn")]), &Marks);
    assert_eq!(chosen(&s, "sentence"), "evening-1");
    assert!(
        texts(&s).contains(&"[Hymn { name: \"light\", label: \"A hymn is sung\" }]".to_owned())
    );
}

#[test]
fn the_canticles_suggested_for_the_evening() {
    let t = evening_prayer();
    let pick = |date: &str| {
        let s = t.build(&tags(date), &Choices::new(), &Marks);
        (chosen(&s, "canticle-1"), chosen(&s, "canticle-2"))
    };
    let own = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    // BCP p. 145, a week after Pentecost with no Holy Day in it.
    assert_eq!(pick("2027-06-13"), own("c15", "c17")); // Sunday
    assert_eq!(pick("2027-06-14"), own("c8", "c17"));
    assert_eq!(pick("2027-06-15"), own("c10", "c15"));
    assert_eq!(pick("2027-06-16"), own("c12", "c17"));
    assert_eq!(pick("2027-06-17"), own("c11", "c15"));
    assert_eq!(pick("2027-06-18"), own("c13", "c17"));
    assert_eq!(pick("2027-06-19"), own("c9", "c15"));
    // A Monday in Lent; a Major Feast.
    assert_eq!(pick("2027-02-22"), own("c14", "c17"));
    assert_eq!(pick("2026-12-29"), own("c15", "c17")); // Holy Innocents
}

fn evening_prayer_rite_one() -> Template {
    Template::parse(services::EVENING_PRAYER_1).expect("parses")
}

#[test]
fn evening_prayer_rite_one_for_st_john_2026() {
    let t = evening_prayer_rite_one();
    assert_eq!(t.title, "Daily Evening Prayer: Rite One");
    let s = t.build(
        &tags("2026-12-28"),
        &choices(&[("officiant", "lay")]),
        &Marks,
    );
    // Christmastide's sentence from Morning Prayer's; O Gracious Light; a
    // Major Feast's canticles, the Rite One Magnificat and Nunc dimittis.
    assert_eq!(chosen(&s, "sentence"), "christmas-1");
    assert_eq!(chosen(&s, "light"), "phos-hilaron");
    assert_eq!(chosen(&s, "canticle-1"), "c3");
    assert_eq!(chosen(&s, "canticle-2"), "c5");
    assert_eq!(chosen(&s, "creed"), "traditional");
    let t = texts(&s);
    assert!(t.iter().any(|l| l == "O God, make speed to save us."));
    assert!(
        t.iter()
            .any(|l| l.starts_with("The Almighty and merciful Lord grant us absolution"))
    );
    assert!(s.blocks.iter().any(|b| matches!(
        b,
        Block::Versicles { lines } if lines.iter().any(|l| l.text == "And with thy spirit.")
    )));
    // The traditional collect of the day.
    assert!(t.iter().any(|l| l == "[Collect(Traditional)]"));
    // Its own sentences after Pentecost.
    let s = defaults_on(&evening_prayer_rite_one(), "2027-07-20");
    assert_eq!(chosen(&s, "sentence"), "evening-1");
}

/// The service on a day, every choice its default.
fn defaults_on(t: &Template, date: &str) -> Service {
    t.build(&tags(date), &Choices::new(), &Marks)
}

#[test]
fn the_canticles_suggested_for_the_evening_in_rite_one() {
    let t = evening_prayer_rite_one();
    let pick = |date: &str| {
        let s = defaults_on(&t, date);
        (chosen(&s, "canticle-1"), chosen(&s, "canticle-2"))
    };
    let own = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    // BCP p. 145, of each pair the Rite One canticle: a week after
    // Pentecost with no Holy Day in it.
    assert_eq!(pick("2027-06-13"), own("c3", "c5")); // Sunday
    assert_eq!(pick("2027-06-14"), own("c8", "c5"));
    assert_eq!(pick("2027-06-15"), own("c10", "c3"));
    assert_eq!(pick("2027-06-16"), own("c1", "c5"));
    assert_eq!(pick("2027-06-17"), own("c11", "c3"));
    assert_eq!(pick("2027-06-18"), own("c2", "c5"));
    assert_eq!(pick("2027-06-19"), own("c9", "c3"));
    // A Monday in Lent; a Major Feast.
    assert_eq!(pick("2027-02-22"), own("c14", "c5"));
    assert_eq!(pick("2026-12-29"), own("c3", "c5")); // Holy Innocents
}

#[test]
fn noonday() {
    let t = Template::parse(services::NOONDAY).expect("parses");
    assert_eq!(t.title, "An Order of Service for Noonday");
    let s = t.build(&tags("2027-06-15"), &Choices::new(), &Marks);
    // The book's three psalms, its first reading and collect.
    for psalm in ["psalm-119", "psalm-121", "psalm-126"] {
        assert_eq!(chosen(&s, psalm), "said");
    }
    assert_eq!(chosen(&s, "reading"), "romans");
    assert_eq!(chosen(&s, "noonday-collect"), "holy-spirit");
    let t = texts(&s);
    let psalms: Vec<&String> = t.iter().filter(|l| l.starts_with("Psalm ")).collect();
    assert_eq!(psalms, ["Psalm 119: Nun", "Psalm 121", "Psalm 126"]);
    assert!(t.iter().any(|l| l.ends_with("Amen. Alleluia.")));
    assert!(t.iter().any(|l| l == "Romans 5:5"));
    let slots: Vec<&String> = t.iter().filter(|l| l.starts_with('[')).collect();
    assert_eq!(
        slots,
        ["[Hymn { name: \"opening\", label: \"A suitable hymn may be sung\" }]"]
    );
    // Psalm 119's section alone, its verses only; the Collect of the Day.
    let s = Template::parse(services::NOONDAY).unwrap().build(
        &tags("2027-03-02"),
        &choices(&[
            ("psalm-121", "none"),
            ("psalm-126", "none"),
            ("noonday-collect", "of-the-day"),
        ]),
        &Marks,
    );
    let psalms: Vec<_> = s
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Psalm {
                title: Some(t),
                cite,
                verses,
                ..
            } if t.starts_with("Psalm") => Some((t.as_str(), cite.as_deref(), verses.len())),
            _ => None,
        })
        .collect();
    assert_eq!(psalms, [("Psalm 119: Nun", Some("119:105–112"), 8)]);
    let t = texts(&s);
    assert!(!t.iter().any(|l| l.ends_with("Alleluia.")), "not in Lent");
    assert!(t.iter().any(|l| l == "[Collect(Contemporary)]"));
}

#[test]
fn compline() {
    let t = Template::parse(services::COMPLINE).expect("parses");
    assert_eq!(t.title, "An Order for Compline");
    // A Tuesday after Pentecost: the first collect, the antiphon without
    // its Alleluias.
    let s = t.build(&tags("2027-06-15"), &Choices::new(), &Marks);
    for psalm in ["psalm-4", "psalm-31", "psalm-91", "psalm-134"] {
        assert_eq!(chosen(&s, psalm), "said");
    }
    assert_eq!(chosen(&s, "confession"), "said");
    assert_eq!(chosen(&s, "reading"), "jeremiah");
    assert_eq!(chosen(&s, "compline-collect"), "light");
    assert_eq!(chosen(&s, "prayer"), "keep-watch");
    let said = texts(&s);
    let psalms: Vec<&String> = said.iter().filter(|l| l.starts_with("Psalm ")).collect();
    assert_eq!(psalms, ["Psalm 4", "Psalm 31", "Psalm 91", "Psalm 134"]);
    assert!(said.iter().any(|l| l == "The Song of Simeon"));
    let antiphons = |texts: &[String]| {
        texts
            .iter()
            .filter(|l| l.starts_with("Guide us waking"))
            .map(|l| l.ends_with("Alleluia, alleluia, alleluia."))
            .collect::<Vec<_>>()
    };
    assert_eq!(antiphons(&said), [false, false]);
    let slots: Vec<&String> = said.iter().filter(|l| l.starts_with('[')).collect();
    assert_eq!(
        slots,
        ["[Hymn { name: \"evening\", label: \"A hymn suitable for the evening may be sung\" }]"]
    );
    // A Saturday in Eastertide: the collect for Saturdays, the Alleluias.
    let s = t.build(&tags("2027-04-10"), &Choices::new(), &Marks);
    assert_eq!(chosen(&s, "compline-collect"), "saturdays");
    assert_eq!(antiphons(&texts(&s)), [true, true]);
    // Psalm 31's first six verses alone.
    let s = t.build(
        &tags("2027-06-15"),
        &choices(&[
            ("psalm-4", "none"),
            ("psalm-91", "none"),
            ("psalm-134", "none"),
        ]),
        &Marks,
    );
    let psalms: Vec<_> = s
        .blocks
        .iter()
        .filter_map(|b| match b {
            Block::Psalm {
                title: Some(t),
                cite,
                verses,
                ..
            } if t.starts_with("Psalm") => Some((t.as_str(), cite.as_deref(), verses.len())),
            _ => None,
        })
        .collect();
    assert_eq!(psalms, [("Psalm 31", Some("31:1–6"), 6)]);
}

fn eucharist() -> Template {
    Template::parse(services::EUCHARIST_2).expect("parses")
}

#[test]
fn the_eucharist_rite_two_on_a_sunday() {
    let t = eucharist();
    assert_eq!(t.title, "The Holy Eucharist: Rite Two");
    // A Sunday after Pentecost, a priest celebrating.
    let s = t.build(
        &tags("2027-06-13"),
        &choices(&[("officiant", "priest")]),
        &Marks,
    );
    assert_eq!(chosen(&s, "acclamation"), "blessed");
    assert_eq!(chosen(&s, "song"), "gloria");
    assert_eq!(chosen(&s, "creed"), "said");
    assert_eq!(chosen(&s, "confession"), "said");
    assert_eq!(chosen(&s, "prayer"), "a");
    assert_eq!(chosen(&s, "preface"), "lords-day-1");
    assert_eq!(chosen(&s, "fraction"), "alleluia");
    assert_eq!(chosen(&s, "dismissal"), "forth");
    let said = texts(&s);
    for heading in [
        "The Word of God",
        "The Holy Communion",
        "The Great Thanksgiving",
    ] {
        assert!(said.iter().any(|l| l == heading), "{heading}");
    }
    assert!(
        said.iter()
            .any(|l| l.starts_with("For you are the source of light"))
    );
    let slots: Vec<&str> = said
        .iter()
        .filter(|l| l.starts_with('['))
        .map(|l| l.split([' ', ']']).next().unwrap())
        .collect();
    assert_eq!(
        slots,
        [
            "[Hymn",
            "[Collect(Contemporary)",
            "[Reading",
            "[Reading",
            "[Reading",
            "[Hymn",
            "[Reading",
            "[Sermon",
            "[Hymn",
            "[Hymn",
            "[Hymn"
        ]
    );
    let readings: Vec<Lection> = s.readings.clone();
    assert_eq!(readings, Lection::ALL);
    // Prayer C has no preface; a weekday no Creed and the Kyrie.
    let s = t.build(
        &tags("2027-06-15"),
        &choices(&[("officiant", "priest"), ("prayer", "c")]),
        &Marks,
    );
    assert!(!s.choices.iter().any(|c| c.name == "preface"));
    assert_eq!(chosen(&s, "creed"), "omitted");
    assert_eq!(chosen(&s, "song"), "kyrie");
}

#[test]
fn the_proper_preface_and_the_song_of_praise_by_the_day() {
    let t = eucharist();
    let pick = |date: &str| {
        let s = t.build(&tags(date), &choices(&[("officiant", "priest")]), &Marks);
        (chosen(&s, "preface"), chosen(&s, "song"))
    };
    let own = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    for (date, preface, song) in [
        ("2026-11-29", "advent", "kyrie"),       // Advent Sunday
        ("2026-11-30", "apostles", "gloria"),    // Saint Andrew, in Advent
        ("2026-12-21", "apostles", "gloria"),    // Saint Thomas
        ("2026-12-25", "incarnation", "gloria"), // Christmas Day
        ("2026-12-28", "incarnation", "gloria"), // Saint John
        ("2027-01-01", "incarnation", "gloria"), // the Holy Name
        ("2027-01-06", "epiphany", "gloria"),    // the Epiphany
        ("2027-01-12", "epiphany", "kyrie"),     // a weekday after it
        ("2027-01-18", "apostles", "gloria"),    // the Confession of Saint Peter
        ("2027-02-02", "epiphany", "gloria"),    // the Presentation
        ("2027-02-10", "lent-1", "kyrie"),       // Ash Wednesday
        ("2027-02-24", "apostles", "gloria"),    // Saint Matthias, in Lent
        ("2027-03-19", "epiphany", "gloria"),    // Saint Joseph, in Lent
        ("2027-03-21", "holy-week", "kyrie"),    // Palm Sunday
        ("2027-03-28", "easter", "gloria"),      // Easter Day
        ("2027-04-13", "easter", "kyrie"),       // a weekday of Easter
        ("2027-05-06", "ascension", "gloria"),   // Ascension Day
        ("2027-05-16", "pentecost", "gloria"),   // the Day of Pentecost
        ("2027-05-23", "trinity", "gloria"),     // Trinity Sunday
        ("2027-06-13", "lords-day-1", "gloria"), // a Sunday after Pentecost
        ("2027-06-15", "none", "kyrie"),         // a weekday after Pentecost
        ("2027-08-06", "epiphany", "gloria"),    // the Transfiguration
        ("2027-09-14", "holy-week", "gloria"),   // Holy Cross Day
        ("2027-10-18", "all-saints", "gloria"),  // Saint Luke
        ("2026-11-01", "all-saints", "gloria"),  // All Saints' Day
        ("2026-11-26", "trinity", "gloria"),     // Thanksgiving Day
    ] {
        assert_eq!(pick(date), own(preface, song), "{date}");
    }
}

#[test]
fn the_eucharist_rite_two_by_season() {
    let t = eucharist();
    let pick = |date: &str| {
        let s = t.build(&tags(date), &choices(&[("officiant", "priest")]), &Marks);
        let said = texts(&s);
        let dismissal = said
            .iter()
            .find(|l| l.starts_with("Let us go forth"))
            .cloned()
            .unwrap();
        (chosen(&s, "acclamation"), chosen(&s, "fraction"), dismissal)
    };
    let (acclamation, fraction, dismissal) = pick("2027-03-07");
    assert_eq!(
        (acclamation.as_str(), fraction.as_str()),
        ("lent", "passover")
    );
    assert_eq!(dismissal, "Let us go forth in the name of Christ.");
    let (acclamation, fraction, dismissal) = pick("2027-04-11");
    assert_eq!(
        (acclamation.as_str(), fraction.as_str()),
        ("easter", "alleluia")
    );
    assert!(dismissal.ends_with("Alleluia, alleluia."));
}

#[test]
fn a_deacon_gives_communion_from_the_reserved_sacrament() {
    let t = eucharist();
    let s = t.build(
        &tags("2027-06-13"),
        &choices(&[("officiant", "deacon")]),
        &Marks,
    );
    assert_eq!(chosen(&s, "communion"), "reserved");
    let said = texts(&s);
    let has = |l: &str| said.iter().any(|s| s == l);
    // The Confession, absolved in the deacon's words (p. 353), the Peace.
    assert!(has("Confession of Sin"));
    assert!(
        said.iter()
            .any(|l| l.starts_with("Almighty God have mercy on us"))
    );
    assert!(
        !said
            .iter()
            .any(|l| l.starts_with("Almighty God have mercy on you"))
    );
    assert!(has("The Peace"));
    // No Great Thanksgiving, no breaking of the Bread, no blessing (p. 408).
    assert!(has("The Holy Communion"));
    assert!(has(
        "Let us pray in the words our Savior Christ has taught us."
    ));
    assert!(has("The Gifts of God for the People of God."));
    assert!(!has("The Great Thanksgiving"));
    assert!(!has("The Breaking of the Bread"));
    assert!(!said.iter().any(|l| l.contains("Lift up your hearts")));
    assert!(!said.iter().any(|l| l.contains("may bless the people")));
    assert_eq!(
        said.last().unwrap(),
        "Let us go forth in the name of Christ."
    );
    assert_eq!(
        s.hymns.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        [
            "opening",
            "sequence",
            "offertory",
            "placing",
            "communion",
            "closing"
        ]
    );
}

#[test]
fn without_communion_the_service_ends_after_the_prayers() {
    let t = eucharist();
    for (officiant, more) in [("deacon", &[("communion", "none")][..]), ("lay", &[][..])] {
        let mut chosen_ = vec![("officiant", officiant)];
        chosen_.extend_from_slice(more);
        let s = t.build(&tags("2027-06-13"), &choices(&chosen_), &Marks);
        let said = texts(&s);
        assert!(
            !said.iter().any(|l| l == "The Holy Communion"),
            "{officiant}"
        );
        // A Confession is then the Penitential Order's (p. 406).
        assert!(
            !said.iter().any(|l| l == "Confession of Sin"),
            "{officiant}"
        );
        assert_eq!(chosen(&s, "conclusion"), "lords-prayer");
        assert_eq!(chosen(&s, "close"), "grace");
        assert_eq!(said.last().unwrap(), "2 Corinthians 13:14");
        chosen_.push(("close", "peace"));
        let s = t.build(&tags("2027-06-13"), &choices(&chosen_), &Marks);
        assert_eq!(
            texts(&s).last().unwrap(),
            "The peace of the Lord be always with you."
        );
        chosen_.push(("conclusion", "end"));
        let s = t.build(&tags("2027-06-13"), &choices(&chosen_), &Marks);
        // The Prayers' concluding collect.
        assert!(
            texts(&s)
                .last()
                .unwrap()
                .starts_with("Lord, hear the prayers")
        );
    }
}

#[test]
fn the_texts_checked_meet_a_repeated_choice_once() {
    let t = Template::parse(
        r#"title "T"
heading "One"
choose outer label="Outer" {
    option a label="A" {
        choose inner label="Inner" {
            option x label="X" {
                text "Inside."
            }
        }
    }
    option b label="B" {
        choose inner
    }
}
heading "Two"
subheading "Small"
text "After."
"#,
    )
    .expect("parses");
    let texts = |subheadings| -> Vec<(String, String)> { t.texts(subheadings) };
    let own = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert_eq!(
        texts(false),
        [
            own("T", "T"),
            own("One", "One"),
            own("Inner: X", "Inside."),
            own("Two", "Two"),
            own("Small", "After."),
        ]
    );
    assert!(texts(true).contains(&own("Small", "Small")));
}

#[test]
fn the_prayers_of_the_people_are_form_i_and_its_collect_by_default() {
    let s = eucharist().build(
        &tags("2027-06-13"),
        &choices(&[("officiant", "priest")]),
        &Marks,
    );
    assert_eq!(chosen(&s, "prayers"), "form-1");
    assert_eq!(chosen(&s, "concluding-collect"), "1");
    let said = texts(&s);
    let at = |l: &str| said.iter().position(|s| s.starts_with(l)).unwrap();
    // Between the book's intercessions and the Confession.
    assert!(at("The departed (with commemoration") < at("Form I"));
    assert!(at("With all our heart") < at("Lord, hear the prayers of thy people"));
    assert!(at("Lord, hear the prayers of thy people") < at("Confession of Sin"));
    assert!(!said.iter().any(|l| l == "Form II"));
}

#[test]
fn every_form_ends_with_the_collect_chosen_once() {
    let t = eucharist();
    let build = |pairs: &[(&str, &str)]| {
        let mut all = vec![("officiant", "priest")];
        all.extend_from_slice(pairs);
        t.build(&tags("2027-06-13"), &choices(&all), &Marks)
    };
    for form in ["form-1", "form-2", "form-3", "form-4"] {
        let s = build(&[("prayers", form), ("concluding-collect", "8")]);
        let said = texts(&s);
        assert!(
            said.iter()
                .any(|l| l.starts_with("Almighty God, by your Holy Spirit")),
            "{form}"
        );
        // The collect is one choice, listed once, whichever form uses it.
        let listed = s.choices.iter().filter(|c| c.name == "concluding-collect");
        assert_eq!(listed.count(), 1, "{form}");
    }
    // The celebrant's own collect is left for the celebrant to say.
    let s = build(&[("prayers", "form-3"), ("concluding-collect", "own")]);
    assert_eq!(
        texts(&s)
            .iter()
            .skip_while(|l| !l.starts_with("Let us pray for our own needs"))
            .nth(4)
            .map(String::as_str),
        Some("Confession of Sin")
    );
}

#[test]
fn forms_v_and_vi_end_with_their_own() {
    let t = eucharist();
    let build = |officiant: &str, pairs: &[(&str, &str)]| {
        let mut all = vec![("officiant", officiant)];
        all.extend_from_slice(pairs);
        texts(&t.build(&tags("2027-06-13"), &choices(&all), &Marks))
    };
    let has = |said: &[String], l: &str| said.iter().any(|s| s.starts_with(l));
    // Form V: its Doxology, or a collect.
    let said = build("priest", &[("prayers", "form-5")]);
    assert!(has(&said, "For yours is the majesty"));
    assert!(!has(&said, "Lord, hear the prayers"));
    let said = build(
        "priest",
        &[("prayers", "form-5"), ("form-5-end", "collect")],
    );
    assert!(!has(&said, "For yours is the majesty"));
    assert!(has(&said, "Lord, hear the prayers"));
    // Form VI: an absolution, in a deacon's words without a priest.
    let said = build("priest", &[("prayers", "form-6")]);
    assert!(has(&said, "Have mercy upon us, most merciful Father;"));
    assert!(has(&said, "Almighty God have mercy on you"));
    let said = build("deacon", &[("prayers", "form-6")]);
    let form = said.iter().position(|l| l == "Form VI").unwrap();
    assert!(
        said[form..]
            .iter()
            .take_while(|l| *l != "Confession of Sin")
            .any(|l| l.starts_with("Almighty God have mercy on us"))
    );
}

#[test]
fn a_shared_part_is_read_where_it_is_included() {
    let t = Template::parse(
        "title \"T\"\nchoose p label=\"P\" {\n    option own label=\"Own\" { text \"Ours.\" }\n    include \"prayers-of-the-people\"\n}\n",
    )
    .expect("parses");
    let s = t.build(
        &tags("2027-06-13"),
        &choices(&[("prayers", "form-1")]),
        &Marks,
    );
    let p = s.choices.iter().find(|c| c.name == "p").unwrap();
    // The service's own option first, then the part's.
    let ids: Vec<&str> = p.options.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids[..3], ["own", "form-1", "form-2"]);
    assert_eq!(texts(&s), ["Ours."]);
    // A service's texts leave a part out: it's checked on its own.
    assert_eq!(t.texts(false).len(), 2);
    let part = Template::part_texts("prayers-of-the-people").unwrap();
    assert!(part.iter().any(|(_, t)| t == "Deacon or other leader"));
    assert!(part.iter().any(|(_, t)| t == "Form VI"));

    let e = error("title \"T\"\ninclude \"nothing\"\n");
    assert!(e.message.contains("no such part `nothing`"), "{e}");
    let e = error("title \"T\"\ninclude \"prayers-of-the-people\"\n");
    assert!(
        e.message.contains("in the part `prayers-of-the-people`"),
        "{e}"
    );
    let e = error("title \"T\"\nchoose p {\n    include \"prayers-of-the-people\" when=lent\n}\n");
    assert!(e.message.contains("has no `when`"), "{e}");
    // Elsewhere, a part may apply on some days only.
    let t = Template::parse("title \"T\"\ninclude \"penitential-order-2\" when=lent\n").unwrap();
    let said =
        |date: &str| texts(&t.build(&tags(date), &choices(&[("officiant", "priest")]), &Marks));
    assert!(
        said("2027-03-07")
            .iter()
            .any(|l| l.starts_with("Let us confess"))
    );
    assert!(said("2027-06-13").is_empty());
}

#[test]
fn an_include_can_set_the_default_of_a_choice_in_its_part() {
    let priest = choices(&[("officiant", "priest"), ("prayer", "a")]);
    let build = |src: &str, chosen: &Choices| {
        Template::parse(src)
            .unwrap()
            .build(&tags("2027-06-13"), chosen, &Marks)
    };
    // A Sunday after Pentecost has the Lord's Day's preface, unless the
    // include sets another, as an office does its own.
    let s = build("title \"T\"\ninclude \"holy-communion-2\"\n", &priest);
    assert_eq!(chosen(&s, "preface"), "lords-day-1");
    let src = "title \"T\"\ninclude \"holy-communion-2\" preface=baptism\n";
    let s = build(src, &priest);
    let preface = s.choices.iter().find(|c| c.name == "preface").unwrap();
    assert_eq!(
        (preface.default.as_str(), preface.chosen.as_str()),
        ("baptism", "baptism")
    );
    assert!(
        texts(&s)
            .iter()
            .any(|l| l.starts_with("Because in Jesus Christ our Lord you have received us"))
    );
    // The user's choice still stands.
    let mut marriage = priest.clone();
    marriage.insert("preface".into(), "marriage".into());
    assert_eq!(chosen(&build(src, &marriage), "preface"), "marriage");

    let e = error("title \"T\"\ninclude \"holy-communion-2\" preface=nothing\n");
    assert!(
        e.message
            .contains("choice `preface` has no option `nothing`"),
        "{e}"
    );
    assert_eq!(e.line, 2);
    let e = error("title \"T\"\ninclude \"holy-communion-2\" nothing=a\n");
    assert!(e.message.contains("has no choice `nothing`"), "{e}");
    let e = error("title \"T\"\ninclude \"holy-communion-2\" preface=#true\n");
    assert!(
        e.message.contains("takes the name of one of its options"),
        "{e}"
    );
    let e =
        error("title \"T\"\nchoose p {\n    include \"prayers-of-the-people\" prayers=form-1\n}\n");
    assert!(e.message.contains("has no `prayers`"), "{e}");
}

#[test]
fn a_part_the_book_prints_in_a_service_is_checked_with_it() {
    let t = Template::parse(services::EUCHARIST_2).unwrap();
    let has = |texts: Vec<(String, String)>| {
        texts
            .iter()
            .any(|(_, t)| t.starts_with("It is right, and a good and joyful thing"))
    };
    assert!(!has(t.texts(true)));
    assert!(has(t.texts_with_parts(true, &["holy-communion-2"])));
}

#[test]
fn a_condition_can_name_a_choice_made_before() {
    let t = Template::parse(
        "title \"T\"\ntext \"p\" when=\"officiant=priest\"\nchoose a { option x; option y z; }\ntext \"y\" when=\"a=y\"\ntext \"z\" when=\"a=z\"\ntext \"not x\" unless=\"a=x\"\n",
    )
    .unwrap();
    let got = |pairs: &[(&str, &str)]| {
        texts(&t.build(&tags("2027-06-13"), &choices(pairs), &Marks)).join(",")
    };
    assert_eq!(got(&[("officiant", "priest")]), "p");
    assert_eq!(got(&[("officiant", "lay"), ("a", "y")]), "y,not x");
    // An option answering to several names: the one the user named.
    assert_eq!(got(&[("officiant", "lay"), ("a", "z")]), "z,not x");

    let e = error("title \"T\"\ntext \"t\" when=\"a=x\"\nchoose a { option x; }\n");
    assert!(e.message.contains("no choice `a` before this"), "{e}");
    let e = error("title \"T\"\nchoose a { option x; }\ntext \"t\" when=\"a=w\"\n");
    assert!(e.message.contains("`a` has no option `w`"), "{e}");
    let e = error("title \"T\"\ntext \"t\" when=\"officiant=bishop\"\n");
    assert!(e.message.contains("no option `bishop`"), "{e}");
}

#[test]
fn the_penitential_order_begins_the_eucharist_in_lent() {
    let t = eucharist();
    let build = |date: &str, officiant: &str, pairs: &[(&str, &str)]| {
        let mut all = vec![("officiant", officiant)];
        all.extend_from_slice(pairs);
        t.build(&tags(date), &choices(&all), &Marks)
    };
    let listed = |s: &Service, name: &str| s.choices.iter().any(|c| c.name == name);
    // The Fourth Sunday in Lent.
    let s = build("2027-03-07", "priest", &[]);
    assert_eq!(chosen(&s, "beginning"), "penitential");
    assert_eq!(chosen(&s, "acclamation"), "lent");
    assert_eq!(chosen(&s, "decalogue"), "omitted");
    assert_eq!(chosen(&s, "penitential-sentence"), "mark");
    // Said here, the Confession isn't said again after the Prayers.
    assert_eq!(chosen(&s, "confession"), "omitted");
    // The Collect for Purity is left out: the Kyrie follows.
    assert!(!listed(&s, "purity"));
    let said = texts(&s);
    let at = |l: &str| said.iter().position(|s| s.starts_with(l)).unwrap();
    assert_eq!(said[0], "A Penitential Order");
    assert!(at("[Hymn") < at("Bless the Lord who forgives"));
    assert!(at("Bless the Lord who forgives") < at("Mark 12:29"));
    assert!(at("Mark 12:29") < at("Let us confess"));
    assert!(at("Let us confess") < at("Almighty God have mercy on you"));
    assert!(at("Almighty God have mercy on you") < at("The Word of God"));
    assert!(at("The Word of God") < at("Lord, have mercy."));
    assert!(!said.iter().any(|l| l == "Confession of Sin"));
    assert!(!said.iter().any(|l| l.starts_with("Hear the commandments")));

    // The Decalogue, another sentence, and a deacon's words.
    let s = build(
        "2027-03-07",
        "deacon",
        &[("decalogue", "said"), ("penitential-sentence", "hebrews")],
    );
    let said = texts(&s);
    let at = |l: &str| said.iter().position(|s| s.starts_with(l)).unwrap();
    assert!(at("Hear the commandments") < at("Hebrews 4:14"));
    assert!(at("You shall not covet") < at("Let us confess"));
    assert!(
        said.iter()
            .any(|l| l.starts_with("Almighty God have mercy on us"))
    );

    // Outside Lent, the usual entrance, and the Confession after the Prayers.
    let s = build("2027-06-13", "priest", &[]);
    assert_eq!(chosen(&s, "beginning"), "word");
    assert_eq!(chosen(&s, "confession"), "said");
    assert!(listed(&s, "purity"));
    assert!(!listed(&s, "decalogue"));
    assert_eq!(texts(&s)[0], "The Word of God");
    // Either, by choice.
    let s = build("2027-06-13", "priest", &[("beginning", "penitential")]);
    assert_eq!(chosen(&s, "confession"), "omitted");
    let s = build("2027-03-07", "priest", &[("beginning", "word")]);
    assert_eq!(chosen(&s, "confession"), "said");
    assert!(listed(&s, "purity"));
}

#[test]
fn form_vi_has_its_own_confession() {
    let t = eucharist();
    let build = |pairs: &[(&str, &str)]| {
        let mut all = vec![("officiant", "priest")];
        all.extend_from_slice(pairs);
        t.build(&tags("2027-06-13"), &choices(&all), &Marks)
    };
    let s = build(&[("prayers", "form-6")]);
    assert_eq!(chosen(&s, "confession"), "omitted");
    // Said again only if the user says so.
    let s = build(&[("prayers", "form-6"), ("confession", "said")]);
    assert!(texts(&s).iter().any(|l| l == "Confession of Sin"));
}

fn eucharist_1() -> Template {
    Template::parse(services::EUCHARIST_1).expect("parses")
}

#[test]
fn the_eucharist_rite_one_on_a_sunday() {
    let t = eucharist_1();
    assert_eq!(t.title, "The Holy Eucharist: Rite One");
    // A Sunday after Pentecost, a priest celebrating.
    let s = t.build(
        &tags("2027-06-13"),
        &choices(&[("officiant", "priest")]),
        &Marks,
    );
    for (name, option) in [
        ("beginning", "word"),
        ("acclamation", "blessed"),
        ("law", "summary"),
        ("kyrie", "lord"),
        ("song", "gloria"),
        ("creed", "traditional"),
        ("prayers", "rite-one"),
        ("confession", "said"),
        ("invitation", "ye"),
        ("confession-form", "almighty"),
        ("comfortable-words", "none"),
        ("prayer", "i"),
        ("preface", "lords-day-1"),
        ("benedictus", "added"),
        ("fraction", "alleluia"),
        ("agnus-dei", "said"),
        ("humble-access", "said"),
        ("blessing", "peace"),
        ("dismissal", "forth"),
    ] {
        assert_eq!(chosen(&s, name), option, "{name}");
    }
    let said = texts(&s);
    let at = |l: &str| {
        said.iter()
            .position(|s| s.starts_with(l))
            .unwrap_or_else(|| panic!("no `{l}`"))
    };
    assert!(at("Almighty God, unto whom") < at("Hear what our Lord Jesus Christ saith:"));
    assert!(at("Hear what our Lord") < at("Lord, have mercy upon us."));
    // The Gloria and the Creed, verses without a title, between.
    assert!(at("Lord, have mercy upon us.") < at("The Nicene Creed"));
    assert!(at("The Nicene Creed") < at("Let us pray for the whole state"));
    assert!(at("Ye who do truly") < at("Almighty God, our heavenly Father"));
    assert!(at("The peace of the Lord be always with you.") < at("The Holy Communion"));
    assert!(at("It is very meet") < at("Creator of the light"));
    assert!(at("AMEN.") < at("And now, as our Savior Christ hath taught us"));
    assert!(at("We do not presume") < at("The Gifts of God"));
    assert!(at("The peace of God, which passeth") < at("Let us go forth"));
    let slots: Vec<&str> = said
        .iter()
        .filter(|l| l.starts_with('['))
        .map(|l| l.split([' ', ']']).next().unwrap())
        .collect();
    assert_eq!(
        slots,
        [
            "[Hymn",
            "[Collect(Traditional)",
            "[Reading",
            "[Reading",
            "[Reading",
            "[Hymn",
            "[Reading",
            "[Sermon",
            "[Hymn",
            "[Hymn",
            "[Hymn"
        ]
    );
    assert_eq!(s.readings, Lection::ALL);

    // A weekday: no Creed, no Gloria, no preface; Prayer II, and the Ten
    // Commandments in place of the Summary of the Law.
    let s = t.build(
        &tags("2027-06-15"),
        &choices(&[
            ("officiant", "priest"),
            ("prayer", "ii"),
            ("law", "decalogue"),
        ]),
        &Marks,
    );
    assert_eq!(chosen(&s, "creed"), "omitted");
    assert_eq!(chosen(&s, "song"), "none");
    assert_eq!(chosen(&s, "preface"), "none");
    let said = texts(&s);
    assert!(said.iter().any(|l| l == "God spake these words, and said:"));
    assert!(!said.iter().any(|l| l.starts_with("Hear what our Lord")));
    assert!(
        said.iter()
            .any(|l| l.starts_with("All glory be to thee, O Lord our God"))
    );
}

#[test]
fn the_penitential_order_begins_rite_one_in_lent() {
    let t = eucharist_1();
    let build = |officiant: &str, pairs: &[(&str, &str)]| {
        let mut all = vec![("officiant", officiant)];
        all.extend_from_slice(pairs);
        t.build(&tags("2027-03-07"), &choices(&all), &Marks)
    };
    let listed = |s: &Service, name: &str| s.choices.iter().any(|c| c.name == name);
    let s = build("priest", &[]);
    assert_eq!(chosen(&s, "beginning"), "penitential");
    assert_eq!(chosen(&s, "acclamation"), "lent");
    assert_eq!(chosen(&s, "penitential-sentence"), "matthew");
    assert_eq!(chosen(&s, "confession"), "omitted");
    assert!(!listed(&s, "law"));
    assert_eq!(chosen(&s, "song"), "none", "no Gloria on a Sunday in Lent");
    let said = texts(&s);
    let at = |l: &str| {
        said.iter()
            .position(|s| s.starts_with(l))
            .unwrap_or_else(|| panic!("no `{l}`"))
    };
    assert_eq!(said[0], "A Penitential Order");
    assert!(at("Bless the Lord who forgiveth") < at("Matthew 22:37"));
    assert!(at("Let us humbly confess") < at("The Almighty and merciful Lord grant you"));
    assert!(at("The Almighty and merciful Lord") < at("The Word of God"));
    assert!(at("The Word of God") < at("Lord, have mercy upon us."));
    assert!(
        !said
            .iter()
            .any(|l| l.starts_with("Almighty God, unto whom"))
    );
    assert!(!said.iter().any(|l| l == "Confession of Sin"));

    // The Decalogue, the other confession, in a deacon's words.
    let s = build(
        "deacon",
        &[("decalogue", "said"), ("penitential-confession", "erred")],
    );
    let said = texts(&s);
    let at = |l: &str| {
        said.iter()
            .position(|s| s.starts_with(l))
            .unwrap_or_else(|| panic!("no `{l}`"))
    };
    assert!(at("God spake these words") < at("Thou shalt not covet."));
    assert!(at("Thou shalt not covet.") < at("Matthew 22:37"));
    assert!(
        said.iter()
            .any(|l| l.starts_with("Almighty and most merciful Father"))
    );
    assert!(
        said.iter()
            .any(|l| l.starts_with("The Almighty and merciful Lord grant us"))
    );
}

#[test]
fn a_deacon_leads_rite_one_without_communion_or_from_the_reserved_sacrament() {
    let t = eucharist_1();
    let build = |pairs: &[(&str, &str)]| {
        let mut all = vec![("officiant", "deacon")];
        all.extend_from_slice(pairs);
        texts(&t.build(&tags("2027-06-13"), &choices(&all), &Marks))
    };
    let said = build(&[]);
    // From the reserved Sacrament, by default: the absolution in a
    // deacon's words.
    assert!(
        said.iter()
            .any(|l| l.contains("have mercy upon us, pardon and deliver us"))
    );
    assert!(
        said.iter()
            .any(|l| l == "The Gifts of God for the People of God.")
    );
    assert!(!said.iter().any(|l| l.starts_with("It is very meet")));
    let said = build(&[("communion", "none")]);
    assert!(
        said.iter()
            .any(|l| l == "And now, as our Savior Christ hath taught us, we are bold to say,")
    );
    assert!(
        !said
            .iter()
            .any(|l| l == "The Gifts of God for the People of God.")
    );
}

/// Gives the people their names, as the user would.
struct Names(&'static [(&'static str, &'static str, &'static str)]);

impl Fill for Names {
    fn fill(&self, slot: &Slot, chosen: &Choices) -> Vec<Block> {
        Marks.fill(slot, chosen)
    }

    fn name(&self, person: &str) -> Named {
        self.0
            .iter()
            .find(|(p, ..)| *p == person)
            .map(|(_, name, full)| Named {
                name: (*name).into(),
                full: (*full).into(),
            })
            .unwrap_or_default()
    }
}

const BURIAL: &str = r#"title "T"
person deceased label="The one who died" forms="man woman"
person couple
text "Grant that your servant {deceased}, {deceased N.N.}, our {deceased: brother|sister = brother (sister)}, may rest; receive {deceased: him|her}. Amen."
versicles {
    officiant "{couple}, {couple N.N.}."
    people "Amen."
}
text "For her." when="deceased=woman"
"#;

#[test]
fn a_person_is_named_and_their_forms_chosen() {
    let t = Template::parse(BURIAL).unwrap();
    let build = |chosen: &[(&str, &str)], names| {
        t.build(&tags("2027-06-13"), &choices(chosen), &Names(names))
    };

    // As the book prints it: N., and its forms.
    let s = build(&[], &[]);
    assert_eq!(
        texts(&s),
        [
            "Grant that your servant N., N.N., our brother (sister), may rest; receive him.",
            "N., N.N."
        ]
    );
    assert_eq!(chosen(&s, "deceased"), "printed");
    let forms = s.choices.iter().find(|c| c.name == "deceased").unwrap();
    let labels: Vec<&str> = forms.options.iter().map(|(_, l)| l.as_str()).collect();
    assert_eq!(labels, ["As the book prints it", "A man", "A woman"]);
    // The window's rows: who has a full name to give.
    let people: Vec<(&str, &str, bool)> = s
        .people
        .iter()
        .map(|p| (p.name.as_str(), p.label.as_str(), p.full))
        .collect();
    assert_eq!(
        people,
        [
            ("deceased", "The one who died", true),
            ("couple", "couple", true)
        ]
    );

    // Named, and a woman: her forms, and what's only for her.
    let s = build(
        &[("deceased", "woman")],
        &[("deceased", " Mary\n", ""), ("couple", "Ann", "Ann Lee")],
    );
    assert_eq!(
        texts(&s),
        [
            "Grant that your servant Mary, Mary, our sister, may rest; receive her.",
            "Ann, Ann Lee.",
            "For her."
        ]
    );
    let s = build(&[("deceased", "man")], &[]);
    assert!(texts(&s)[0].contains("our brother, may rest; receive him"));

    // What's checked against the book is what it prints.
    let checked: Vec<String> = t.texts(false).into_iter().map(|(_, t)| t).collect();
    assert!(
        checked.contains(
            &"Grant that your servant N., N.N., our brother (sister), may rest; receive him. Amen."
                .to_owned()
        )
    );
}

#[test]
fn a_person_is_declared_before_their_texts() {
    for (src, wrong) in [
        ("text \"{who}\"", "no `person who` before this"),
        ("person who\ntext \"{who: him|her}\"", "`who` has no forms"),
        (
            "person who forms=\"man woman\"\ntext \"{who: him}\"",
            "takes 2 forms, one for each of theirs, not 1",
        ),
        ("person who forms=\"man\"", "two or more, or none"),
        ("person who forms=\"man boy\"", "no such form `boy`"),
        ("person who forms=\"man man\"", "names `man` twice"),
        ("person who\nperson who", "a second person `who`"),
        (
            "choose who { option a; }\nperson who",
            "a choice's name already",
        ),
        ("person who\ntext \"{who\"", "no `}` after it"),
    ] {
        let e = error(&format!("title \"T\"\n{src}\n"));
        assert!(e.message.contains(wrong), "{src}: {e}");
    }
}

#[test]
fn a_choice_gives_a_text_its_forms_and_a_reading_its_citation() {
    let t = Template::parse(
        "title \"T\"\nchoose c { option a; option b; option none; }\ntext \"To {c: the ground|the deep|its place}.\"\nreading first cite=\"{c: Isaiah 40:1-11|John 1:1-5|}\"\n",
    )
    .unwrap();
    let build = |c: &str| t.build(&tags("2027-06-13"), &choices(&[("c", c)]), &Marks);
    let s = build("a");
    assert_eq!(texts(&s)[0], "To the ground.");
    assert_eq!(s.cited[&Lection::First], "Isaiah 40:1-11");
    let s = build("b");
    assert_eq!(texts(&s)[0], "To the deep.");
    assert_eq!(s.cited[&Lection::First], "John 1:1-5");
    // An empty form: no citation, but the user may type one.
    let s = build("none");
    assert!(s.cited.is_empty());
    assert_eq!(s.readings, [Lection::First]);
    // What's checked is the first option's.
    assert!(t.texts(false).iter().any(|(_, t)| t == "To the ground."));

    for (src, wrong) in [
        (
            "text \"{c: x|y}\"",
            "`c` has 3 options: a form for each, not 2",
        ),
        (
            "reading first cite=\"Nothing 1:1\"",
            "can't read `Nothing 1:1`",
        ),
        (
            "reading first cite=\"{c: Isaiah 1:1|Nothing 1:1|}\"",
            "can't read `Nothing 1:1`",
        ),
        (
            "reading first cite=\"Isaiah {c: 1|2|3}:1\"",
            "`cite` is a citation, or a choice's",
        ),
    ] {
        let e = error(&format!(
            "title \"T\"\nchoose c {{ option a; option b; option none; }}\n{src}\n"
        ));
        assert!(e.message.contains(wrong), "{src}: {e}");
    }
}

#[test]
fn web_addresses_are_parts_of_their_own() {
    assert_eq!(
        links("Scripture text provided by API.Bible, https://api.bible."),
        [
            ("Scripture text provided by API.Bible, ", false),
            ("https://api.bible", true),
            (".", false)
        ]
    );
    assert_eq!(
        links("http://a.example and https://b.example/x?y=1"),
        [
            ("http://a.example", true),
            (" and ", false),
            ("https://b.example/x?y=1", true)
        ]
    );
    assert_eq!(links("none"), [("none", false)]);
}
