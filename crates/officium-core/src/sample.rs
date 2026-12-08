//! A sample of Morning Prayer, Rite Two, for Saint John's Day 2026, built
//! from the service template with sample propers: four verses of Psalm 146
//! (BCP 1979, public domain) for the psalms, and a placeholder for the
//! lesson, with no Bible translation's text, until the psalter (#10) and the
//! lessons (#13) fill them.

use serde_json::Value;

use crate::calendar::Day;
use crate::service::{Block, Choices, Fill, Reading, Slot, Template, Verse, services, tags_of};

struct SampleFill;

impl Fill for SampleFill {
    fn fill(&self, slot: &Slot) -> Vec<Block> {
        match slot {
            Slot::Psalms(_) => vec![Block::Psalm {
                title: Some("Psalm 146".into()),
                latin: Some("Lauda, anima mea".into()),
                cite: None,
                people: false,
                verses: [
                    (
                        "Hallelujah! Praise the LORD, O my soul!",
                        "I will praise the LORD as long as I live; I will sing praises to my God while I have my being.",
                    ),
                    (
                        "Put not your trust in rulers, nor in any child of earth,",
                        "for there is no help in them.",
                    ),
                    (
                        "When they breathe their last, they return to earth,",
                        "and in that day their thoughts perish.",
                    ),
                    (
                        "Happy are they who have the God of Jacob for their help!",
                        "whose hope is in the LORD their God;",
                    ),
                ]
                .into_iter()
                .zip(1..)
                .map(|((a, b), n)| Verse {
                    n: Some(n),
                    first: vec![a.into()],
                    second: vec![b.into()],
                    stanza: false,
                })
                .collect(),
            }],
            Slot::Lesson(Reading::First) => vec![Block::Lesson {
                title: "The First Lesson".into(),
                announce: "A Reading from the First Letter of John.".into(),
                text: "[The lesson, 1 John 1:1\u{2013}9, is printed here: from the translation chosen in the settings, or its citation alone.]".into(),
                acknowledgment: None,
            }],
            _ => Vec::new(),
        }
    }
}

/// The opening of Morning Prayer through the first lesson, as the office
/// template's data. `paper` is `"letter"` or `"half-letter"`.
pub fn service(paper: &str) -> Value {
    let day = Day::of("2026-12-28".parse().expect("a date"));
    let template = Template::parse(services::MORNING_PRAYER_2).expect("the template parses");
    let choices = Choices::from([("officiant".to_owned(), "lay".to_owned())]);
    let service = template.build(&tags_of(&day), &choices, &SampleFill);
    let date = day.date;
    service.data(
        &format!(
            "{}, {} {}, {}: {}",
            date.weekday().name(),
            date.month_name(),
            date.day(),
            date.year(),
            day.title()
        ),
        paper,
    )
}
