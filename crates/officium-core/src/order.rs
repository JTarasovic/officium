//! A service as the user asks for it: a day, their choices, the hymns, the
//! sermon and the people it's for; and what it comes to.

use std::collections::BTreeMap;

use crate::bible::Chain;
use crate::calendar::{Date, Day};
use crate::parish::Parish;
use crate::propers::{Propers, typed_reading};
use crate::service::{
    Block, Choices, Fill, Lection, Named, Service, Slot, Template, services, tags_of,
};
use crate::{bible, texts};

/// The services officium ships.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    MorningPrayer,
    MorningPrayerRiteOne,
    EveningPrayer,
    EveningPrayerRiteOne,
    Noonday,
    Compline,
    EucharistRiteTwo,
    EucharistRiteOne,
    Baptism,
    BurialRiteTwo,
    BurialRiteOne,
    Marriage,
    CivilMarriage,
}

impl Kind {
    /// Every one, in the order the window lists them.
    pub const ALL: [Kind; 13] = [
        Kind::MorningPrayer,
        Kind::MorningPrayerRiteOne,
        Kind::Noonday,
        Kind::EveningPrayer,
        Kind::EveningPrayerRiteOne,
        Kind::Compline,
        Kind::EucharistRiteTwo,
        Kind::EucharistRiteOne,
        Kind::Baptism,
        Kind::BurialRiteTwo,
        Kind::BurialRiteOne,
        Kind::Marriage,
        Kind::CivilMarriage,
    ];

    /// Its name in the window: "Morning Prayer, Rite Two".
    pub fn name(self) -> &'static str {
        match self {
            Kind::MorningPrayer => "Morning Prayer, Rite Two",
            Kind::MorningPrayerRiteOne => "Morning Prayer, Rite One",
            Kind::EveningPrayer => "Evening Prayer, Rite Two",
            Kind::EveningPrayerRiteOne => "Evening Prayer, Rite One",
            Kind::Noonday => "Noonday",
            Kind::Compline => "Compline",
            Kind::EucharistRiteTwo => "Holy Eucharist, Rite Two",
            Kind::EucharistRiteOne => "Holy Eucharist, Rite One",
            Kind::Baptism => "Holy Baptism",
            Kind::BurialRiteTwo => "Burial, Rite Two",
            Kind::BurialRiteOne => "Burial, Rite One",
            Kind::Marriage => "Marriage",
            Kind::CivilMarriage => "Blessing of a Civil Marriage",
        }
    }

    /// The start of a file's name: `morning-prayer`.
    pub fn slug(self) -> &'static str {
        match self {
            Kind::MorningPrayer => "morning-prayer",
            Kind::MorningPrayerRiteOne => "morning-prayer-rite-one",
            Kind::EveningPrayer => "evening-prayer",
            Kind::EveningPrayerRiteOne => "evening-prayer-rite-one",
            Kind::Noonday => "noonday",
            Kind::Compline => "compline",
            Kind::EucharistRiteTwo => "eucharist",
            Kind::EucharistRiteOne => "eucharist-rite-one",
            Kind::Baptism => "baptism",
            Kind::BurialRiteTwo => "burial",
            Kind::BurialRiteOne => "burial-rite-one",
            Kind::Marriage => "marriage",
            Kind::CivilMarriage => "civil-marriage",
        }
    }

    fn template(self) -> &'static str {
        match self {
            Kind::MorningPrayer => services::MORNING_PRAYER_2,
            Kind::MorningPrayerRiteOne => services::MORNING_PRAYER_1,
            Kind::EveningPrayer => services::EVENING_PRAYER_2,
            Kind::EveningPrayerRiteOne => services::EVENING_PRAYER_1,
            Kind::Noonday => services::NOONDAY,
            Kind::Compline => services::COMPLINE,
            Kind::EucharistRiteTwo => services::EUCHARIST_2,
            Kind::EucharistRiteOne => services::EUCHARIST_1,
            Kind::Baptism => services::BAPTISM,
            Kind::BurialRiteTwo => services::BURIAL_2,
            Kind::BurialRiteOne => services::BURIAL_1,
            Kind::Marriage => services::MARRIAGE,
            Kind::CivilMarriage => services::CIVIL_MARRIAGE,
        }
    }
}

/// Which service: one officium ships, or a parish's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Which {
    Shipped(Kind),
    Parish(Parish),
}

impl Default for Which {
    fn default() -> Which {
        Which::Shipped(Kind::default())
    }
}

impl From<Kind> for Which {
    fn from(kind: Kind) -> Which {
        Which::Shipped(kind)
    }
}

impl Which {
    /// The start of a file's name: `morning-prayer`.
    pub fn slug(&self) -> String {
        match self {
            Which::Shipped(k) => k.slug().to_owned(),
            Which::Parish(p) => p.slug(),
        }
    }

    fn template(&self) -> Template {
        match self {
            Which::Shipped(k) => Template::parse(k.template()),
            Which::Parish(p) => Template::parse(&p.src),
        }
        .expect("the template parses: a parish's was checked when it was read")
    }
}

/// A hymn chosen for a place in the service: its number and title, both
/// as the user gives them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hymn {
    pub number: String,
    pub title: String,
}

/// What the user asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub which: Which,
    pub date: Date,
    /// A choice's name to an option's; `officiant` among them. A choice left
    /// out takes the day's default.
    pub choices: Choices,
    /// A hymn place's name (`opening`, `anthem`, `closing`) to its hymn.
    pub hymns: BTreeMap<String, Hymn>,
    /// The sermon, notices, or nothing: paragraphs split by blank lines.
    pub sermon: String,
    /// The Eucharist's readings, cited as the user typed them.
    pub readings: BTreeMap<Lection, String>,
    /// The people the service is for, by the template's name for each
    /// (`deceased`): their names as the user gave them.
    pub people: BTreeMap<String, Named>,
}

impl Order {
    /// The day's Morning Prayer with `officiant` officiating and nothing
    /// added.
    pub fn new(date: Date, officiant: &str) -> Order {
        Order {
            which: Which::default(),
            date,
            choices: Choices::from([("officiant".to_owned(), officiant.to_owned())]),
            hymns: BTreeMap::new(),
            sermon: String::new(),
            readings: BTreeMap::new(),
            people: BTreeMap::new(),
        }
    }

    /// The readings typed in that can't be read, but for their citations:
    /// an unknown book, verses that can't be made out, a psalm the Psalter
    /// hasn't.
    pub fn unread(&self) -> Vec<(Lection, String)> {
        self.readings
            .iter()
            .map(|(l, typed)| (*l, typed.trim()))
            .filter(|(l, typed)| {
                !typed.is_empty()
                    && match l {
                        Lection::Psalm => texts::typed_psalms(typed).is_none(),
                        _ => bible::cite_typed(typed).is_none_or(|c| c.passage.is_none()),
                    }
            })
            .map(|(l, typed)| (l, typed.to_owned()))
            .collect()
    }

    /// The service, its lessons from `bibles`.
    pub fn service(&self, bibles: Chain) -> Service {
        let day = Day::of(self.date);
        let template = self.which.template();
        let mut service = template.build(
            &tags_of(&day),
            &self.choices,
            &Filled {
                propers: Propers {
                    day,
                    office: template.office,
                    bibles,
                },
                order: self,
            },
        );
        // Every text of a service officium ships is the book's.
        if let Which::Shipped(_) = self.which {
            service.book = true;
        }
        service
    }

    /// The line under the service's title: "Monday, December 28, 2026:
    /// Saint John, Apostle and Evangelist".
    pub fn day_line(&self) -> String {
        day_line(self.date)
    }
}

/// The line under a service's title for `date`.
pub fn day_line(date: Date) -> String {
    format!(
        "{}, {} {}, {}: {}",
        date.weekday().name(),
        date.month_name(),
        date.day(),
        date.year(),
        Day::of(date).title()
    )
}

/// The day's propers, and what the user added.
struct Filled<'a> {
    propers: Propers,
    order: &'a Order,
}

impl Fill for Filled<'_> {
    fn fill(&self, slot: &Slot, chosen: &Choices) -> Vec<Block> {
        match slot {
            Slot::Hymn { name, label } => self
                .order
                .hymns
                .get(name)
                .filter(|h| !h.number.trim().is_empty() || !h.title.trim().is_empty())
                .map(|h| Block::Hymn {
                    label: label.clone(),
                    number: h.number.trim().to_owned(),
                    title: h.title.trim().to_owned(),
                })
                .into_iter()
                .collect(),
            Slot::Sermon => {
                let text = self.order.sermon.trim().replace("\r\n", "\n");
                if text.is_empty() {
                    Vec::new()
                } else {
                    vec![Block::Sermon { text }]
                }
            }
            Slot::Reading {
                which,
                response,
                cite,
            } => {
                // As the user typed it, else as the template chose.
                let typed = match self.order.readings.get(which).map_or("", |s| s.trim()) {
                    "" => cite.as_deref().unwrap_or(""),
                    typed => typed,
                };
                if typed.is_empty() {
                    return Vec::new();
                }
                if *which == Lection::Psalm
                    && let Some(psalms) = texts::typed_psalms(typed)
                {
                    return psalms.iter().flat_map(|p| texts::cited_psalm(p)).collect();
                }
                vec![typed_reading(
                    typed,
                    *which,
                    response.as_deref(),
                    &self.propers.bibles,
                )]
            }
            _ => self.propers.fill(slot, chosen),
        }
    }

    fn name(&self, person: &str) -> Named {
        self.order.people.get(person).cloned().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st_john() -> Order {
        Order::new(Date::new(2026, 12, 28).unwrap(), "lay")
    }

    #[test]
    fn the_hymn_places_and_the_day_line() {
        let s = st_john().service(Chain::citations_only());
        let names: Vec<&str> = s.hymns.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["opening", "anthem", "closing"]);
        assert!(
            st_john()
                .day_line()
                .starts_with("Monday, December 28, 2026: Saint John"),
            "{}",
            st_john().day_line()
        );
    }

    #[test]
    fn hymns_and_the_sermon_go_where_they_are_sung_and_preached() {
        let mut order = st_john();
        order.hymns.insert(
            "opening".into(),
            Hymn {
                number: " 7 ".into(),
                title: "A made-up hymn".into(),
            },
        );
        order.hymns.insert("closing".into(), Hymn::default());
        order.sermon = "First.\r\n\r\nSecond.\n".into();
        let s = order.service(Chain::citations_only());

        let hymns: Vec<_> = s
            .blocks
            .iter()
            .filter_map(|b| match b {
                Block::Hymn { number, title, .. } => Some((number.as_str(), title.as_str())),
                _ => None,
            })
            .collect();
        assert_eq!(hymns, [("7", "A made-up hymn")], "a blank hymn is left out");
        assert!(matches!(s.blocks.first(), Some(Block::Hymn { .. })));

        let sermon = s
            .blocks
            .iter()
            .position(|b| matches!(b, Block::Sermon { text } if text == "First.\n\nSecond."));
        let creed = s
            .blocks
            .iter()
            .position(|b| matches!(b, Block::Heading { text } if text.contains("Creed")));
        assert!(sermon.is_some() && sermon < creed, "{sermon:?} {creed:?}");
    }

    fn lesson_titles(s: &Service) -> Vec<(&str, &str)> {
        s.blocks
            .iter()
            .filter_map(|b| match b {
                Block::Lesson { title, cite, .. } => Some((title.as_str(), cite.as_str())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn noonday_reads_no_lessons_and_may_take_the_collect_of_the_day() {
        let mut order = Order::new(Date::new(2026, 12, 28).unwrap(), "lay");
        order.which = Kind::Noonday.into();
        let s = order.service(Chain::citations_only());
        assert_eq!(s.title, "An Order of Service for Noonday");
        assert!(lesson_titles(&s).is_empty());
        let prayers = |s: &Service| {
            s.blocks
                .iter()
                .filter_map(|b| match b {
                    Block::Text {
                        lines, amen: true, ..
                    } => Some(lines.join(" ")),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert!(prayers(&s)[0].starts_with("Heavenly Father, send your Holy Spirit"));
        // St John's collect.
        order
            .choices
            .insert("noonday-collect".into(), "of-the-day".into());
        let s = order.service(Chain::citations_only());
        assert!(prayers(&s)[0].starts_with("Shed upon your Church, O Lord,"));
    }

    #[test]
    fn morning_prayer_rite_one_reads_the_traditional_collect() {
        let mut order = st_john();
        order.which = Kind::MorningPrayerRiteOne.into();
        let s = order.service(Chain::citations_only());
        assert_eq!(s.title, "Daily Morning Prayer: Rite One");
        assert!(s.blocks.iter().any(|b| matches!(
            b,
            Block::Text { lines, .. } if lines[0].starts_with("Shed upon thy Church, we beseech thee, O Lord,")
        )));
        // Morning Prayer's lessons, as in Rite Two.
        let rite_two = st_john().service(Chain::citations_only());
        assert_eq!(lesson_titles(&s), lesson_titles(&rite_two));
    }

    fn burial(choices: &[(&str, &str)], officiant: &str) -> Service {
        burial_in(Kind::BurialRiteTwo, choices, officiant)
    }

    fn burial_in(kind: Kind, choices: &[(&str, &str)], officiant: &str) -> Service {
        let mut order = st_john();
        order.which = kind.into();
        order.choices.insert("officiant".into(), officiant.into());
        for (c, o) in choices {
            order.choices.insert((*c).into(), (*o).into());
        }
        order.people.insert(
            "deceased".into(),
            Named {
                name: "Margaret".into(),
                full: String::new(),
            },
        );
        order.service(Chain::citations_only())
    }

    fn chosen(s: &Service, name: &str) -> String {
        s.choices
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.chosen.clone())
            .unwrap_or_else(|| panic!("no choice {name}"))
    }

    fn lines(s: &Service) -> Vec<String> {
        s.blocks
            .iter()
            .filter_map(|b| match b {
                Block::Text { lines, .. } => Some(lines.join(" ")),
                Block::Rubric { text } | Block::Heading { text } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_burial_names_the_one_who_died_and_reads_the_books_lessons() {
        let s = burial(&[("deceased", "woman"), ("collect", "mercies")], "priest");
        assert_eq!(s.title, "The Burial of the Dead: Rite Two");
        assert_eq!(s.people[0].name, "deceased");
        let text = lines(&s).join("\n");
        assert!(
            text.contains("your servant Margaret, and grant her an entrance"),
            "{text}"
        );
        assert!(
            text.contains("we commend your servant Margaret. Acknowledge"),
            "{text}"
        );
        // The book's first of each list, unless typed: the Gospel concludes.
        assert_eq!(s.cited[&Lection::First], "Isaiah 25:6-9");
        assert_eq!(s.cited[&Lection::Gospel], "John 5:24-27");
        assert_eq!(
            lesson_titles(&s),
            [
                ("The First Reading", "Isaiah 25:6–9"),
                ("The Second Reading", "Romans 8:14–19, 34–35, 37–39"),
                ("The Gospel", "John 5:24–27")
            ]
        );
        // Without the Eucharist by default, and no Holy Communion.
        assert_eq!(chosen(&s, "eucharist"), "without");
        assert!(!text.contains("The Holy Communion"));

        // At a child's burial, the readings the book recommends.
        let s = burial(&[("collect", "child")], "priest");
        assert_eq!(s.cited[&Lection::First], "Lamentations 3:22-26, 31-33");
        assert_eq!(s.cited[&Lection::Gospel], "John 6:37-40");
        assert_eq!(chosen(&s, "psalm-2"), "psalm-23");

        // With the Eucharist: the preface of the Commemoration of the Dead,
        // the Burial's postcommunion prayer, and a Gospel.
        let s = burial(
            &[("eucharist", "with"), ("prayer", "a"), ("gospel", "none")],
            "priest",
        );
        assert_eq!(chosen(&s, "preface"), "dead");
        assert_eq!(chosen(&s, "gospel"), "none", "the user's choice stands");
        let text = lines(&s).join("\n");
        assert!(text.contains("The Holy Communion"));
        assert!(text.contains("Almighty God, we thank you that in your great love"));
        let s = burial(&[("eucharist", "with")], "priest");
        assert_eq!(chosen(&s, "gospel"), "john-5");

        // A deacon or lay reader presides without the Communion.
        let s = burial(&[("eucharist", "with")], "lay");
        assert!(s.choices.iter().all(|c| c.name != "eucharist"));
        assert!(!lines(&s).join("\n").contains("The Holy Communion"));
    }

    #[test]
    fn the_burial_in_rite_one_prints_its_psalms_and_names_a_saint() {
        let rite_one = |c: &[(&str, &str)]| burial_in(Kind::BurialRiteOne, c, "priest");
        let s = rite_one(&[("deceased", "woman"), ("psalm-1", "psalm-121")]);
        assert_eq!(s.title, "The Burial of the Dead: Rite One");
        let text = lines(&s).join("\n");
        assert!(
            text.contains("on behalf of thy servant Margaret, and grant her an entrance"),
            "{text}"
        );
        assert!(
            text.contains("with all thy saints, to receive the crown of life"),
            "{text}"
        );
        assert!(!text.contains("with blessed"), "{text}");
        // The psalm as the book prints it, not the Psalter's.
        let psalm = |s: &Service, starts: &str| {
            s.blocks.iter().find_map(|b| match b {
                Block::Psalm {
                    title,
                    latin,
                    verses,
                    ..
                } if format!("{verses:?}").contains(starts) => Some((title.clone(), latin.clone())),
                _ => None,
            })
        };
        assert_eq!(
            psalm(&s, "I will lift up mine eyes unto the hills"),
            Some((Some("Psalm 121".into()), Some("Levavi oculos".into())))
        );
        // Without the Eucharist, the Lord's Prayer before the prayers.
        assert!(psalm(&s, "Our Father, who art in heaven").is_some());

        // At a child's burial, Psalm 23 after the New Testament.
        let s = rite_one(&[("collect", "child")]);
        assert_eq!(chosen(&s, "psalm-2"), "psalm-23");
        assert_eq!(s.cited[&Lection::Gospel], "John 6:37-40");

        // With the Eucharist: Rite One's Holy Communion and the preface of
        // the dead, and no Lord's Prayer before the prayers.
        let s = rite_one(&[("eucharist", "with"), ("saint", "named")]);
        assert_eq!(chosen(&s, "preface"), "dead");
        assert!(s.people.iter().any(|p| p.name == "saint"));
        let text = lines(&s).join("\n");
        assert!(
            text.contains("with blessed N. and all thy saints"),
            "{text}"
        );
        assert!(text.contains("Almighty God, we thank thee that in thy great love"));
        // The Communion's own, not a second before the prayers.
        let ours = |s: &Service| {
            format!("{:?}", s.blocks)
                .matches("Our Father, who art in heaven")
                .count()
        };
        assert_eq!(ours(&s), 1);
    }

    fn marriage(choices: &[(&str, &str)], officiant: &str) -> Service {
        married(Kind::Marriage, choices, officiant)
    }

    fn married(kind: Kind, choices: &[(&str, &str)], officiant: &str) -> Service {
        let mut order = st_john();
        order.which = kind.into();
        order.choices.insert("officiant".into(), officiant.into());
        for (c, o) in choices {
            order.choices.insert((*c).into(), (*o).into());
        }
        for (who, name, full) in [("man", "John", "John Smith"), ("woman", "Mary", "")] {
            order.people.insert(
                who.into(),
                Named {
                    name: name.into(),
                    full: full.into(),
                },
            );
        }
        order.service(Chain::citations_only())
    }

    #[test]
    fn a_marriage_names_the_couple_and_gives_the_rings() {
        let s = marriage(&[], "priest");
        assert_eq!(s.title, "The Celebration and Blessing of a Marriage");
        let text = lines(&s).join("\n");
        // The full names declared, then the Christian names.
        assert!(
            text.contains("Into this holy union John Smith and Mary now come"),
            "{text}"
        );
        assert!(text.contains("Mary, will you have this man to be your husband"));
        assert!(text.contains("I, John, take you, Mary, to be my wife"));
        assert!(text.contains("I, Mary, take you, John, to be my husband"));
        // One ring, blessed, given to the woman.
        assert!(text.contains("Bless, O Lord, this ring to be a sign of the vows"));
        assert!(text.contains("Mary, I give you this ring"));
        assert!(!text.contains("John, I give you this ring"));
        assert!(text.contains("the giving and receiving of a ring, I pronounce"));
        assert!(!text.contains("Who gives"));
        assert!(text.contains("The Blessing of the Marriage"));
        assert_eq!(s.cited[&Lection::First], "Genesis 1:26-28");
        assert_eq!(s.cited[&Lection::Second], "1 Corinthians 13:1-13");
        assert_eq!(s.cited[&Lection::Gospel], "Matthew 5:1-10");
        assert!(text.contains("When Communion is not to follow"));

        // A ring each, in the Name of God, and a giving in marriage.
        let s = marriage(
            &[
                ("rings", "two"),
                ("name-of-god", "god"),
                ("presentation", "gives"),
            ],
            "priest",
        );
        let text = lines(&s).join("\n");
        assert!(text.contains("Bless, O Lord, these rings to be signs of the vows"));
        assert!(text.contains("John, I give you this ring as a symbol of my vow, and with all that I am, and all that I have, I honor you, in the Name of God."));
        assert!(text.contains("the giving and receiving of rings, I pronounce"));
        assert!(text.contains("Who gives this woman to be married to this man?\nI do."));

        // At the Eucharist: Marriage's preface and postcommunion prayer.
        let s = marriage(&[("eucharist", "with")], "priest");
        assert_eq!(chosen(&s, "preface"), "marriage");
        let text = lines(&s).join("\n");
        assert!(text.contains(
            "Grant that by your Holy Spirit, John and Mary, now joined in Holy Matrimony"
        ));
        assert!(!text.contains("When Communion is not to follow"));
        // The Lord's Prayer said at the Communion, not at the Prayers too.
        let ours = |s: &Service| {
            format!("{:?}", s.blocks)
                .matches("Our Father, who art in heaven")
                .count()
        };
        assert_eq!(ours(&s), 1);
        assert_eq!(ours(&marriage(&[], "priest")), 1);

        // A deacon marries without the nuptial blessing, the rings'
        // blessing or the Eucharist.
        let s = marriage(&[("eucharist", "with")], "deacon");
        assert!(s.choices.iter().all(|c| c.name != "eucharist"));
        let text = lines(&s).join("\n");
        assert!(!text.contains("The Blessing of the Marriage"), "{text}");
        assert!(!text.contains("Bless, O Lord"));
        assert!(!text.contains("The Holy Communion"));
    }

    #[test]
    fn a_civil_marriage_is_blessed_within_the_eucharist_word_and_continues_with_the_prayers() {
        let s = married(Kind::CivilMarriage, &[], "priest");
        assert_eq!(s.title, "The Blessing of a Civil Marriage");
        let text = lines(&s).join("\n");
        // The Eucharist's beginning, with the Marriage service's Collect and
        // Lessons, and always a Gospel.
        assert_eq!(chosen(&s, "acclamation"), "blessed");
        assert_eq!(chosen(&s, "song"), "gloria");
        assert!(text.contains("Almighty God, to you all hearts are open"));
        assert!(
            text.contains("O gracious and everliving God, you have created us male and female")
        );
        assert_eq!(s.cited[&Lection::First], "Genesis 1:26-28");
        assert_eq!(s.cited[&Lection::Gospel], "Matthew 5:1-10");
        let gospel = s.choices.iter().find(|c| c.name == "gospel").unwrap();
        assert!(gospel.options.iter().all(|(id, _)| id != "none"));
        assert!(s.sermon);
        // The promises, the husband's first.
        assert!(text.contains("John and Mary, you have come here today to seek the blessing"));
        assert!(text.contains("John, you have taken Mary to be your wife. Do you promise"));
        assert!(text.contains("Mary, you have taken John to be your husband. Do you promise"));
        assert!(text.contains("Bless, O Lord, this ring to be a sign of the vows"));
        assert!(text.contains("Those whom God has joined together let no one put asunder."));
        // Not the Marriage service's own vows, rings or declaration.
        assert!(!text.contains("I, John, take you, Mary"));
        assert!(!text.contains("I give you this ring"));
        assert!(!text.contains("I pronounce that they are husband and wife"));
        // Then the Marriage service's Prayers, to its end.
        assert!(text.contains("Eternal God, creator and preserver of all life"));
        assert!(text.contains("The Blessing of the Marriage"));
        assert!(text.contains("When Communion is not to follow"));

        let s = married(
            Kind::CivilMarriage,
            &[("eucharist", "with"), ("rings", "two")],
            "priest",
        );
        assert_eq!(chosen(&s, "preface"), "marriage");
        let text = lines(&s).join("\n");
        assert!(text.contains("Bless, O Lord, these rings to be signs of the vows"));
        assert!(text.contains(
            "Grant that by your Holy Spirit, John and Mary, now joined in Holy Matrimony"
        ));

        let s = married(
            Kind::CivilMarriage,
            &[("ring-blessing", "omitted")],
            "priest",
        );
        assert!(!lines(&s).join("\n").contains("Bless, O Lord"));
    }

    fn baptism(date: Date, choices: &[(&str, &str)], officiant: &str) -> Service {
        let mut order = Order::new(date, officiant);
        order.which = Kind::Baptism.into();
        for (c, o) in choices {
            order.choices.insert((*c).into(), (*o).into());
        }
        order.people.insert(
            "candidates".into(),
            Named {
                name: "Emma".into(),
                full: String::new(),
            },
        );
        order.service(Chain::citations_only())
    }

    #[test]
    fn a_baptism_presents_and_baptizes_the_candidates() {
        // Saint John's Day, a feast: its collect.
        let st_john = Date::new(2026, 12, 28).unwrap();
        // As the book prints it: several, adults and infants, with the
        // Eucharist and the preface of Baptism.
        let s = baptism(st_john, &[], "priest");
        assert_eq!(s.title, "Holy Baptism");
        assert_eq!(chosen(&s, "collect"), "day");
        assert_eq!(chosen(&s, "preface"), "baptism");
        let text = lines(&s).join("\n");
        let all = format!("{:?}", s.blocks);
        assert!(text.contains("The Candidate(s) for Holy Baptism will now be presented."));
        assert!(all.contains("Adults and Older Children"), "{all}");
        assert!(all.contains("Infants and Younger Children"));
        assert!(all.contains("I present Emma to receive the Sacrament of Baptism."));
        assert!(text.contains("support these persons in their life in Christ"));
        assert!(text.contains("Let us join with those who are committing themselves to Christ"));
        assert!(all.contains("Deliver them, O Lord"));
        assert!(text.contains("upon these your servants the forgiveness of sin"));
        assert!(text.contains("Emma, I baptize you in the Name of the Father"));
        assert!(!text.contains("If there is no celebration of the Eucharist"));
        // The Eucharist to its end.
        assert!(all.contains("Eternal God, heavenly Father"));
        assert!(all.contains("Let us go forth in the name of Christ."));
        // The Sermon after the Gospel.
        let at = |text: &str, what: &str| text.find(what).unwrap_or_else(|| panic!("no {what}"));
        assert!(at(&all, "The Sermon") < at(&all, "Presentation and Examination"));

        // One infant, a girl, on a weekday: the collect At Baptism; the
        // Sermon after the Peace.
        let weekday = Date::new(2027, 1, 13).unwrap();
        let s = baptism(
            weekday,
            &[
                ("candidates", "woman"),
                ("presented", "infants"),
                ("sermon-at", "peace"),
            ],
            "priest",
        );
        assert_eq!(chosen(&s, "collect"), "baptism");
        let text = lines(&s).join("\n");
        let all = format!("{:?}", s.blocks);
        assert!(text.contains("Almighty God, by our baptism into the death and resurrection"));
        assert!(text.contains("The Candidate for Holy Baptism will now be presented."));
        assert!(!all.contains("Adults and Older Children"));
        assert!(!all.contains("Do you desire to be baptized?"));
        assert!(text.contains("Will you be responsible for seeing that the child you present"));
        assert!(text.contains("support this person in her life in Christ"));
        assert!(text.contains("Let us join with her who is committing herself to Christ"));
        assert!(text.contains("pray for this person who is to receive the Sacrament"));
        assert!(all.contains("Open her heart to your grace and truth."));
        assert!(all.contains("Bring her to the fullness of your peace and glory."));
        assert!(
            text.contains("upon this your servant the forgiveness of sin, and have raised her")
        );
        assert!(text.contains("Emma, you are sealed by the Holy Spirit in Baptism"));
        assert!(at(&all, "The Sermon") > at(&all, "We receive you into the household of God"));

        // The day of Pentecost, a Principal Feast: its own preface.
        let s = baptism(Date::new(2027, 5, 16).unwrap(), &[], "priest");
        assert_eq!(chosen(&s, "preface"), "pentecost");

        // A deacon: no prayer over the candidates, no sealing, no Eucharist,
        // but the ending without it, its Lord's Prayer once.
        let s = baptism(weekday, &[("eucharist", "with")], "deacon");
        assert!(s.choices.iter().all(|c| c.name != "eucharist"));
        let text = lines(&s).join("\n");
        assert!(text.contains("Emma, I baptize you"));
        assert!(
            !text.contains("Heavenly Father, we thank you that by water"),
            "{text}"
        );
        assert!(!text.contains("you are sealed"));
        assert!(text.contains("If there is no celebration of the Eucharist"));
        assert!(!text.contains("The Holy Communion"));
        assert_eq!(
            format!("{:?}", s.blocks)
                .matches("Our Father, who art in heaven")
                .count(),
            1
        );
    }

    #[test]
    fn the_committal_commits_the_body_where_it_rests() {
        let s = burial(
            &[("ending", "committal"), ("resting-place", "deep")],
            "priest",
        );
        let text = lines(&s).join("\n");
        // As the book prints it, no form chosen: "brother", "his".
        assert!(
            text.contains("our brother Margaret, and we commit his body to the deep;"),
            "{text}"
        );
        // No Commendation, nor the anthems as the body is borne out.
        assert!(!text.contains("The Commendation"));
        let s = burial(&[], "priest");
        assert_eq!(chosen(&s, "committal"), "omitted");
        assert!(lines(&s).iter().any(|l| l == "The Commendation"));
    }

    #[test]
    fn a_priest_may_consecrate_the_grave_and_other_prayers_may_be_added() {
        let committal = [
            ("ending", "committal"),
            ("deceased", "woman"),
            ("consecration", "used"),
            ("committal-prayers", "bereaved"),
            ("concluding", "king-of-saints"),
        ];
        let s = burial(&committal, "priest");
        let text = lines(&s).join("\n");
        // Before the Committal, the body yet to be buried.
        let consecration = text
            .find("grant that she whose body is to be buried here")
            .unwrap_or_else(|| panic!("{text}"));
        assert!(consecration < text.find("The Committal").unwrap());
        assert!(text.contains("Grant, O Lord, to all who are bereaved"));
        // The Prayers' "some other prayer".
        assert!(text.contains("O God, the King of saints, we praise"));
        assert!(!text.contains("Lord Jesus Christ, we commend to you"));

        // A deacon doesn't consecrate; no other prayers unless chosen.
        let s = burial(&committal[..2], "deacon");
        let text = lines(&s).join("\n");
        assert!(!text.contains("The Consecration of a Grave"));
        assert_eq!(chosen(&s, "committal-prayers"), "none");
    }

    #[test]
    fn rite_one_may_consecrate_the_grave_and_add_a_prayer_at_the_committal() {
        let committal = [
            ("ending", "committal"),
            ("deceased", "woman"),
            ("consecration", "used"),
            ("committal-prayers", "into-thy-hands"),
        ];
        let s = burial_in(Kind::BurialRiteOne, &committal, "priest");
        let text = lines(&s).join("\n");
        let consecration = text
            .find("grant that she whose body is to be buried here")
            .unwrap_or_else(|| panic!("{text}"));
        assert!(consecration < text.find("The Committal").unwrap());
        // After "O God of the spirits of all flesh", in her forms.
        let spirits = text.find("the God of the spirits of all flesh").unwrap();
        let added = text
            .find("we commend thy servant Margaret, our dear sister")
            .unwrap_or_else(|| panic!("{text}"));
        assert!(spirits < added);
        assert!(text.contains("that she may be precious in thy sight. Wash her,"));

        let s = burial_in(Kind::BurialRiteOne, &committal[..2], "deacon");
        let text = lines(&s).join("\n");
        assert!(!text.contains("The Consecration of a Grave"));
        assert_eq!(chosen(&s, "committal-prayers"), "none");
    }

    #[test]
    fn rite_one_without_a_communion_may_say_an_additional_prayer_for_the_intercession() {
        let knit = "Almighty God, who hast knit together thine elect";
        let do_live = "Almighty God, with whom do live the spirits";
        let rite_one = |c: &[(&str, &str)], officiant| {
            lines(&burial_in(Kind::BurialRiteOne, c, officiant)).join("\n")
        };

        let text = rite_one(&[("prayers", "do-live")], "deacon");
        assert!(text.contains(do_live) && !text.contains(knit), "{text}");
        assert!(!text.contains("The People respond to every petition"));
        let text = rite_one(&[], "deacon");
        assert!(text.contains(knit) && !text.contains(do_live));

        // With a Communion, the intercession serves for the Prayers of the
        // People, whatever was chosen without one.
        let s = burial_in(
            Kind::BurialRiteOne,
            &[("eucharist", "with"), ("prayers", "do-live")],
            "priest",
        );
        let text = lines(&s).join("\n");
        assert!(text.contains(knit) && !text.contains(do_live));
        assert!(!s.choices.iter().any(|c| c.name == "prayers"));
    }

    #[test]
    fn the_eucharist_rite_one_reads_the_traditional_collect_and_the_readings_typed() {
        let mut order = st_john();
        order.which = Kind::EucharistRiteOne.into();
        order.choices.insert("officiant".into(), "priest".into());
        order.readings = BTreeMap::from([(Lection::Gospel, "John 21:19-24".into())]);
        let s = order.service(Chain::citations_only());
        assert_eq!(s.title, "The Holy Eucharist: Rite One");
        assert_eq!(s.readings, Lection::ALL);
        assert!(s.blocks.iter().any(|b| matches!(
            b,
            Block::Text { lines, .. } if lines[0].starts_with("Shed upon thy Church, we beseech thee, O Lord,")
        )));
        assert!(s.blocks.iter().any(|b| matches!(
            b,
            Block::Lesson { response: Some(r), .. } if r == "Glory be to thee, O Lord."
        )));
    }

    #[test]
    fn evening_prayer_rite_one_reads_the_traditional_collect() {
        let mut order = st_john();
        order.which = Kind::EveningPrayerRiteOne.into();
        let s = order.service(Chain::citations_only());
        assert_eq!(s.title, "Daily Evening Prayer: Rite One");
        assert!(s.blocks.iter().any(|b| matches!(
            b,
            Block::Text { lines, .. } if lines[0].starts_with("Shed upon thy Church, we beseech thee, O Lord,")
        )));
        // Evening Prayer's lessons, as in Rite Two.
        order.which = Kind::EveningPrayer.into();
        let rite_two = order.service(Chain::citations_only());
        assert_eq!(lesson_titles(&s), lesson_titles(&rite_two));
        assert!(!lesson_titles(&s).is_empty());
    }

    #[test]
    fn evening_prayer_reads_the_evening_lessons() {
        let mut order = Order::new(Date::new(2027, 1, 12).unwrap(), "lay");
        order.which = Kind::EveningPrayer.into();
        let s = order.service(Chain::citations_only());
        assert_eq!(s.title, "Daily Evening Prayer: Rite Two");
        assert_eq!(lesson_titles(&s).len(), 3);
        // Read twice in the day: one lesson in the evening of Year One, the
        // Gospel, and the canticle after it.
        order.choices.insert("lessons".into(), "twice".into());
        let s = order.service(Chain::citations_only());
        assert_eq!(lesson_titles(&s), [("The Lesson", "Mark 1:14–28")]);
        let lesson = s
            .blocks
            .iter()
            .position(|b| matches!(b, Block::Lesson { .. }))
            .unwrap();
        assert!(s.blocks[lesson..].iter().any(|b| matches!(
            b,
            Block::Psalm { title: Some(t), .. } if t == "The Second Song of Isaiah"
        )));
        // Morning Prayer takes the same choice: two lessons.
        order.which = Kind::MorningPrayer.into();
        let s = order.service(Chain::citations_only());
        assert_eq!(
            lesson_titles(&s),
            [
                ("The First Lesson", "Isaiah 40:25–31"),
                ("The Second Lesson", "Ephesians 1:15–23")
            ]
        );
    }

    /// A service of the readings alone, for `order`'s day and readings.
    fn readings(order: &Order) -> Service {
        let template = Template::parse(
            r#"
title "The Readings"
reading first {
    versicles {
        reader "The Word of the Lord."
        people "Thanks be to God."
    }
}
reading psalm
reading second
reading gospel response="Glory to you, Lord Christ." {
    versicles {
        deacon "The Gospel of the Lord."
        people "Praise to you, Lord Christ."
    }
}
"#,
        )
        .unwrap();
        let day = Day::of(order.date);
        template.build(
            &tags_of(&day),
            &order.choices,
            &Filled {
                propers: Propers {
                    day,
                    office: crate::service::Office::Morning,
                    bibles: Chain::default(),
                },
                order,
            },
        )
    }

    #[test]
    fn the_readings_as_typed() {
        let mut order = st_john();
        let s = readings(&order);
        assert_eq!(s.readings, Lection::ALL, "every reading met, in order");
        assert!(s.blocks.is_empty(), "nothing typed, nothing printed");

        order.readings = BTreeMap::from([
            (Lection::First, "isaiah 40:1-2".into()),
            (Lection::Psalm, "Psalm 117".into()),
            (Lection::Second, " ".into()),
            (Lection::Gospel, "John 11:35".into()),
        ]);
        let s = readings(&order);
        assert_eq!(
            lesson_titles(&s),
            [
                ("The First Reading", "Isaiah 40:1–2"),
                ("The Gospel", "John 11:35")
            ]
        );
        let Block::Lesson {
            announce,
            response,
            text,
            ..
        } = &s.blocks[0]
        else {
            panic!("{:?}", s.blocks[0])
        };
        assert_eq!(announce, "A Reading from the Book of Isaiah.");
        assert_eq!(response, &None);
        assert!(!text.is_empty(), "from the RV");
        // The people's response follows the First Reading, then the psalm.
        assert!(matches!(&s.blocks[1], Block::Versicles { .. }));
        assert!(matches!(&s.blocks[2], Block::Psalm { title: Some(t), .. } if t == "Psalm 117"));
        let Block::Lesson {
            announce,
            response,
            text,
            ..
        } = &s.blocks[3]
        else {
            panic!("{:?}", s.blocks[3])
        };
        assert_eq!(
            announce,
            "The Holy Gospel of our Lord Jesus Christ according to John."
        );
        assert_eq!(response.as_deref(), Some("Glory to you, Lord Christ."));
        assert_eq!(text[0].lines, ["Jesus wept."]);
        assert!(order.unread().is_empty());
    }

    #[test]
    fn a_reading_that_cant_be_read_prints_as_typed() {
        let mut order = st_john();
        order.readings = BTreeMap::from([
            (Lection::First, "Hezekiah 1:1-5".into()),
            (Lection::Psalm, "Psalm 151".into()),
            (Lection::Gospel, "Mark 1".into()),
        ]);
        let s = readings(&order);
        assert_eq!(
            lesson_titles(&s),
            [
                ("The First Reading", "Hezekiah 1:1-5"),
                ("The Psalm", "Psalm 151"),
                ("The Gospel", "Mark 1")
            ]
        );
        assert!(s.blocks.iter().all(|b| match b {
            Block::Lesson { text, .. } => text.is_empty(),
            _ => true,
        }));
        assert_eq!(
            order.unread(),
            [
                (Lection::First, "Hezekiah 1:1-5".to_owned()),
                (Lection::Psalm, "Psalm 151".to_owned()),
                (Lection::Gospel, "Mark 1".to_owned())
            ]
        );
    }

    #[test]
    fn nothing_added_adds_nothing() {
        let s = st_john().service(Chain::citations_only());
        assert!(
            !s.blocks
                .iter()
                .any(|b| matches!(b, Block::Hymn { .. } | Block::Sermon { .. }))
        );
    }
}
