//! A service as the user asks for it: a day, their choices, the hymns and
//! the sermon; and what it comes to.

use std::collections::BTreeMap;

use crate::bible::Chain;
use crate::calendar::{Date, Day};
use crate::propers::Propers;
use crate::service::{Block, Choices, Fill, Office, Service, Slot, Template, services, tags_of};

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
}

impl Kind {
    /// Every one, in the order the window lists them.
    pub const ALL: [Kind; 6] = [
        Kind::MorningPrayer,
        Kind::MorningPrayerRiteOne,
        Kind::Noonday,
        Kind::EveningPrayer,
        Kind::EveningPrayerRiteOne,
        Kind::Compline,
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
        }
    }

    /// The office whose lessons it reads. Noonday and Compline read none
    /// of the lectionary's.
    fn office(self) -> Office {
        match self {
            Kind::MorningPrayer | Kind::MorningPrayerRiteOne | Kind::Noonday | Kind::Compline => {
                Office::Morning
            }
            Kind::EveningPrayer | Kind::EveningPrayerRiteOne => Office::Evening,
        }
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
    pub kind: Kind,
    pub date: Date,
    /// A choice's name to an option's; `officiant` among them. A choice left
    /// out takes the day's default.
    pub choices: Choices,
    /// A hymn place's name (`opening`, `anthem`, `closing`) to its hymn.
    pub hymns: BTreeMap<String, Hymn>,
    /// The sermon, notices, or nothing: paragraphs split by blank lines.
    pub sermon: String,
}

impl Order {
    /// The day's Morning Prayer with `officiant` officiating and nothing
    /// added.
    pub fn new(date: Date, officiant: &str) -> Order {
        Order {
            kind: Kind::default(),
            date,
            choices: Choices::from([("officiant".to_owned(), officiant.to_owned())]),
            hymns: BTreeMap::new(),
            sermon: String::new(),
        }
    }

    /// The service, its lessons from `bibles`.
    pub fn service(&self, bibles: Chain) -> Service {
        let day = Day::of(self.date);
        let template = Template::parse(self.kind.template()).expect("the template parses");
        template.build(
            &tags_of(&day),
            &self.choices,
            &Filled {
                propers: Propers {
                    day,
                    office: self.kind.office(),
                    bibles,
                },
                order: self,
            },
        )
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
            _ => self.propers.fill(slot, chosen),
        }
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
        order.kind = Kind::Noonday;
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
        order.kind = Kind::MorningPrayerRiteOne;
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

    #[test]
    fn evening_prayer_rite_one_reads_the_traditional_collect() {
        let mut order = st_john();
        order.kind = Kind::EveningPrayerRiteOne;
        let s = order.service(Chain::citations_only());
        assert_eq!(s.title, "Daily Evening Prayer: Rite One");
        assert!(s.blocks.iter().any(|b| matches!(
            b,
            Block::Text { lines, .. } if lines[0].starts_with("Shed upon thy Church, we beseech thee, O Lord,")
        )));
        // Evening Prayer's lessons, as in Rite Two.
        order.kind = Kind::EveningPrayer;
        let rite_two = order.service(Chain::citations_only());
        assert_eq!(lesson_titles(&s), lesson_titles(&rite_two));
        assert!(!lesson_titles(&s).is_empty());
    }

    #[test]
    fn evening_prayer_reads_the_evening_lessons() {
        let mut order = Order::new(Date::new(2027, 1, 12).unwrap(), "lay");
        order.kind = Kind::EveningPrayer;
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
        order.kind = Kind::MorningPrayer;
        let s = order.service(Chain::citations_only());
        assert_eq!(
            lesson_titles(&s),
            [
                ("The First Lesson", "Isaiah 40:25–31"),
                ("The Second Lesson", "Ephesians 1:15–23")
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
