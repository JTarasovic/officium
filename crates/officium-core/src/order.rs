//! A service as the user asks for it: a day, their choices, the hymns and
//! the sermon; and what it comes to.

use std::collections::BTreeMap;

use crate::bible::Chain;
use crate::calendar::{Date, Day};
use crate::propers::Propers;
use crate::service::{Block, Choices, Fill, Service, Slot, Template, services, tags_of};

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
    /// The day's service with `officiant` officiating and nothing added.
    pub fn new(date: Date, officiant: &str) -> Order {
        Order {
            date,
            choices: Choices::from([("officiant".to_owned(), officiant.to_owned())]),
            hymns: BTreeMap::new(),
            sermon: String::new(),
        }
    }

    /// Morning Prayer, Rite Two, its lessons from `bibles`.
    pub fn morning_prayer(&self, bibles: Chain) -> Service {
        let day = Day::of(self.date);
        let template = Template::parse(services::MORNING_PRAYER_2).expect("the template parses");
        template.build(
            &tags_of(&day),
            &self.choices,
            &Filled {
                propers: Propers { day, bibles },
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
    fn fill(&self, slot: &Slot) -> Vec<Block> {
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
            _ => self.propers.fill(slot),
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
        let s = st_john().morning_prayer(Chain::citations_only());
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
        let s = order.morning_prayer(Chain::citations_only());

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

    #[test]
    fn nothing_added_adds_nothing() {
        let s = st_john().morning_prayer(Chain::citations_only());
        assert!(
            !s.blocks
                .iter()
                .any(|b| matches!(b, Block::Hymn { .. } | Block::Sermon { .. }))
        );
    }
}
