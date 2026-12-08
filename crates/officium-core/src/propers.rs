//! A day's propers for a service's slots: the psalms and lessons the office
//! lectionary appoints, and the collect of the day.

use crate::bible::{self, Chain, Found};
use crate::calendar::{Day, Lesson, Lessons, Observance, Readings, Week, easter};
use crate::service::{Block, Fill, Office, Reading, Slot, holy_day_tag};
use crate::texts;

/// What fills a template's slots on a day. Hymns and the sermon, the
/// user's, are left out.
pub struct Propers {
    pub day: Day,
    /// The translations the lessons are read from.
    pub bibles: Chain,
}

impl Fill for Propers {
    fn fill(&self, slot: &Slot) -> Vec<Block> {
        match slot {
            Slot::Psalms(office) => {
                let a = self.day.appointed();
                let psalms = match office {
                    Office::Morning => a.morning_psalms,
                    Office::Evening => a.evening_psalms,
                };
                psalms.appointed.iter().flat_map(|p| psalm(p)).collect()
            }
            Slot::Lesson(which) => {
                let r = morning_readings(&self.day);
                let (lesson, title) = match which {
                    Reading::First => (r.first, "The First Lesson"),
                    Reading::Second => (r.second, "The Second Lesson"),
                    Reading::Gospel => (r.gospel, "The Third Lesson"),
                };
                lesson
                    .map(|l| lesson_block(&l, title, &self.bibles))
                    .into_iter()
                    .collect()
            }
            Slot::Collect => {
                let c = texts::collect(&collect_id(&self.day))
                    .expect("every day has a collect (texts tests)");
                vec![Block::prayer(&c.text)]
            }
            Slot::Hymn { .. } | Slot::Sermon => Vec::new(),
        }
    }
}

/// The readings for Morning Prayer. On a day with three, all three: the
/// office read once in the day (BCP p. 934).
fn morning_readings(day: &Day) -> Readings {
    match day.appointed().lessons {
        Lessons::ForTheDay(r) => r,
        Lessons::ForEachOffice { morning, .. } => morning,
    }
}

/// A lesson, announced, with its citation and its text from the first
/// translation in `bibles` that has it. A lesson that fell back is labeled
/// with its translation: "Baruch 3:1–8 (RV)".
fn lesson_block(l: &Lesson, title: &str, bibles: &Chain) -> Block {
    let Some(c) = bible::cite(&l.citation) else {
        return Block::Lesson {
            title: title.into(),
            cite: l.citation.clone(),
            announce: String::new(),
            text: Vec::new(),
            acknowledgment: None,
            fums: Vec::new(),
            passed: Vec::new(),
        };
    };
    let announce = format!("A Reading from {}.", c.from);
    let found = c.passage.as_ref().map(|p| bibles.find(p));
    let passed = found
        .as_ref()
        .map(|f| {
            f.passed
                .iter()
                .map(|(b, why)| format!("{b}: {why}"))
                .collect()
        })
        .unwrap_or_default();
    match found {
        Some(Found {
            text: Some((text, bible)),
            fell_back,
            ..
        }) => {
            let cite = text.reference.unwrap_or(c.full);
            Block::Lesson {
                title: title.into(),
                cite: if fell_back {
                    format!("{cite} ({})", bible.abbrev())
                } else {
                    cite
                },
                announce,
                text: text.paragraphs,
                acknowledgment: Some(text.acknowledgment),
                fums: text.fums,
                passed,
            }
        }
        _ => Block::Lesson {
            title: title.into(),
            cite: c.full,
            announce,
            text: Vec::new(),
            acknowledgment: None,
            fums: Vec::new(),
            passed,
        },
    }
}

/// A psalm as the lectionary appoints it: `"146"`, `"[100]"` (which may be
/// left out), `"21:1–7(8–14)"` (the verses in parentheses may be). All of
/// it is printed.
fn psalm(cited: &str) -> Vec<Block> {
    let bare = cited.trim_matches(['[', ']']);
    let (n, verses) = match bare.split_once(':') {
        Some((n, v)) => (n, Some(v)),
        None => (bare, None),
    };
    let Some(p) = n.parse().ok().and_then(texts::psalm) else {
        return Vec::new();
    };
    let Some(verses) = verses else {
        return p.blocks();
    };
    let ranges = verse_ranges(verses);
    let wanted = |v: u32| ranges.iter().any(|r| r.contains(&v));
    let mut blocks = Vec::new();
    for (part, block) in p.parts.iter().zip(p.blocks()) {
        if !part.verses.iter().any(|v| v.n.is_some_and(wanted)) {
            continue;
        }
        if let Block::Psalm {
            title,
            latin,
            people,
            ..
        } = block
        {
            blocks.push(Block::Psalm {
                title,
                latin,
                cite: Some(format!("{n}:{verses}")),
                people,
                verses: part
                    .verses
                    .iter()
                    .filter(|v| v.n.is_some_and(wanted))
                    .cloned()
                    .collect(),
            });
        }
    }
    blocks
}

/// `"1–7(8–14)31–38"`: every range, those in parentheses too.
fn verse_ranges(s: &str) -> Vec<std::ops::RangeInclusive<u32>> {
    s.split(['(', ')', ','])
        .filter_map(|r| {
            let r = r.trim();
            let (a, b) = r.split_once(['–', '-']).unwrap_or((r, r));
            Some(a.trim().parse().ok()?..=b.trim().parse().ok()?)
        })
        .collect()
}

/// The tag of the collect of the day (`texts::collect`): the day's own, or
/// on a weekday the one of the Sunday or feast before it (BCP p. 158).
pub fn collect_id(day: &Day) -> String {
    use crate::service::tags_of;
    let date = day.date;
    let weekday = date.weekday().name().to_lowercase();
    match day.observance {
        Observance::HolyDay { feast, .. } => return holy_day_tag(feast),
        Observance::Temporal(_) => {
            // The day's own tag: `christmas-day`, `good-friday`, ….
            let tags = tags_of(day);
            if let Some(t) = texts::collects()
                .iter()
                .find(|c| tags.contains(&c.id))
                .map(|c| c.id.clone())
            {
                return t;
            }
        }
        Observance::Sunday | Observance::Weekday => {}
    }
    match day.week {
        Week::Advent(n) => format!("advent-{n}"),
        Week::Christmas => {
            let year = if date.month() == 12 {
                date.year()
            } else {
                date.year() - 1
            };
            let christmas = crate::calendar::Date::new(year, 12, 25).expect("a date");
            let sunday = date.sunday_on_or_before();
            match sunday.days_since(christmas) {
                ..=0 => "christmas-day".into(),
                1..=7 => "christmas-1".into(),
                _ => "christmas-2".into(),
            }
        }
        Week::Epiphany => "the-epiphany".into(),
        Week::AfterEpiphany(n) => format!("after-epiphany-{n}"),
        Week::LastEpiphany => "last-epiphany".into(),
        Week::AshWednesday => "ash-wednesday".into(),
        Week::Lent(n) => format!("lent-{n}"),
        Week::HolyWeek => format!("{weekday}-in-holy-week"),
        Week::EasterWeek => format!("{weekday}-in-easter-week"),
        Week::Easter(6) if date.days_since(easter(date.year())) > 39 => "ascension-day".into(),
        Week::Easter(n) => format!("easter-{n}"),
        Week::Pentecost => "pentecost".into(),
        Week::TrinitySunday => "trinity-sunday".into(),
        Week::Proper(n) => format!("proper-{n}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::Date;

    fn day(s: &str) -> Day {
        Day::of(s.parse().unwrap())
    }

    #[test]
    fn collects_of_days() {
        for (date, id) in [
            ("2026-12-25", "christmas-day"),
            ("2026-12-27", "christmas-1"),
            ("2026-12-28", "st-john"),
            ("2026-12-30", "christmas-1"),
            ("2027-01-01", "holy-name"),
            ("2027-01-04", "christmas-2"),
            ("2027-01-07", "the-epiphany"),
            ("2027-01-12", "after-epiphany-1"),
            ("2027-02-11", "ash-wednesday"),
            ("2027-03-22", "monday-in-holy-week"),
            ("2027-03-30", "tuesday-in-easter-week"),
            ("2027-05-07", "ascension-day"),
            ("2027-05-10", "easter-7"),
            ("2027-05-17", "proper-2"),
            ("2027-05-23", "trinity-sunday"),
            ("2026-12-01", "advent-1"),
        ] {
            assert_eq!(collect_id(&day(date)), id, "{date}");
        }
    }

    #[test]
    fn every_day_has_a_collect() {
        let mut date = Date::new(2026, 11, 29).unwrap();
        for _ in 0..366 * 3 {
            let id = collect_id(&Day::of(date));
            assert!(texts::collect(&id).is_some(), "{date}: {id}");
            date = date.add_days(1);
        }
    }

    #[test]
    fn psalms_in_part() {
        let b = psalm("21:1–7(8–14)");
        let Block::Psalm { verses, cite, .. } = &b[0] else {
            panic!()
        };
        assert_eq!(verses.len(), 14);
        assert_eq!(cite.as_deref(), Some("21:1–7(8–14)"));
        // Psalm 119:1–24: three of its parts.
        assert_eq!(psalm("119:1–24").len(), 3);
        assert_eq!(psalm("[100]").len(), 1);
    }
}
