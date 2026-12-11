//! A day's propers for a service's slots: the psalms and lessons the office
//! lectionary appoints, and the collect of the day.

use std::cell::Cell;

use crate::bible::{self, Chain, Citation, Found, api};
use crate::calendar::{Day, LectionaryYear, Lesson, Lessons, Observance, Readings, Week, easter};
use crate::service::{Block, Choices, Fill, Lection, Office, Reading, Slot, holy_day_tag};
use crate::texts;

/// What fills a template's slots on a day, at an office. Hymns and the
/// sermon, the user's, are left out. One fills one document: it counts the
/// verses of API.bible's text its lessons print.
pub struct Propers {
    pub day: Day,
    /// The office whose lessons are read.
    pub office: Office,
    /// The translations the lessons are read from.
    pub bibles: Chain,
    /// The verses of API.bible's text printed so far (`api::VERSES`).
    counted: Cell<u32>,
}

impl Propers {
    pub fn new(day: Day, office: Office, bibles: Chain) -> Propers {
        Propers {
            day,
            office,
            bibles,
            counted: Cell::new(0),
        }
    }

    /// A lesson, announced, with its citation and its text from the first
    /// translation in `bibles` that has it. A lesson that fell back is
    /// labeled with its translation: "Baruch 3:1–8 (RV)".
    fn lesson(&self, l: &Lesson, title: &str) -> Block {
        self.cited(bible::cite(&l.citation), &l.citation, title)
    }

    /// A reading the user typed in, as `lesson` has it. The Gospel's
    /// announcement is the Eucharist's ("The Holy Gospel of our Lord Jesus
    /// Christ according to Luke."), and `response` the people's after it.
    pub fn reading(&self, typed: &str, which: Lection, response: Option<&str>) -> Block {
        let c = bible::cite_typed(typed);
        let evangelist = c
            .as_ref()
            .and_then(|c| c.evangelist())
            .filter(|_| which == Lection::Gospel)
            .map(str::to_owned);
        let mut block = self.cited(c, typed.trim(), which.title());
        if let (
            Block::Lesson {
                announce,
                response: r,
                ..
            },
            Some(e),
        ) = (&mut block, evangelist)
        {
            *announce = format!("The Holy Gospel of our Lord Jesus Christ according to {e}.");
            *r = response.map(str::to_owned);
        }
        block
    }

    /// A reading's block, from its citation read (`None` if it couldn't
    /// be), and the citation as given. A text that would take the document
    /// past API.bible's verses is passed over for the next translation.
    fn cited(&self, c: Option<Citation>, given: &str, title: &str) -> Block {
        let Some(c) = c else {
            return Block::Lesson {
                title: title.into(),
                cite: given.to_owned(),
                announce: String::new(),
                response: None,
                text: Vec::new(),
                acknowledgment: None,
                fums: Vec::new(),
                passed: Vec::new(),
            };
        };
        let announce = format!("A Reading from {}.", c.from);
        let found = c.passage.as_ref().map(|p| {
            self.bibles.find_within(p, |t| {
                if t.counted > 0 && self.counted.get() + t.counted > api::VERSES {
                    Err(format!(
                        "{} would take the document past API.bible's {} verses",
                        c.full,
                        api::VERSES
                    ))
                } else {
                    Ok(())
                }
            })
        });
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
                self.counted.set(self.counted.get() + text.counted);
                let cite = text.reference.unwrap_or(c.full);
                Block::Lesson {
                    title: title.into(),
                    cite: if fell_back {
                        format!("{cite} ({})", bible.abbrev())
                    } else {
                        cite
                    },
                    announce,
                    response: None,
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
                response: None,
                text: Vec::new(),
                acknowledgment: None,
                fums: Vec::new(),
                passed,
            },
        }
    }
}

/// How a day's three lessons are divided between the offices (BCP p. 934):
/// the choice named `lessons`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Division {
    /// The office is read once in the day: all three.
    Once,
    /// Read twice: two in the morning, one in the evening.
    Twice,
    /// Read twice, with two lessons at each: the other year's Old Testament
    /// reading first in the evening.
    TwoEach,
}

impl Division {
    /// The division the choice names; `once` when none is made.
    pub fn of(chosen: &Choices) -> Division {
        match chosen.get("lessons").map(String::as_str) {
            Some("twice") => Division::Twice,
            Some("two-each") => Division::TwoEach,
            _ => Division::Once,
        }
    }
}

impl Fill for Propers {
    fn fill(&self, slot: &Slot, chosen: &Choices) -> Vec<Block> {
        match slot {
            Slot::Psalms(office) => {
                let a = self.day.appointed();
                let psalms = match office {
                    Office::Morning => a.morning_psalms,
                    Office::Evening => a.evening_psalms,
                };
                psalms
                    .appointed
                    .iter()
                    .flat_map(|p| texts::cited_psalm(p))
                    .collect()
            }
            Slot::Lesson(which) => {
                let read = lessons(&self.day, self.office, Division::of(chosen));
                let (i, title) = match which {
                    Reading::First => (0, "The First Lesson"),
                    Reading::Second => (1, "The Second Lesson"),
                    Reading::Third => (2, "The Third Lesson"),
                };
                let title = if read.len() == 1 { "The Lesson" } else { title };
                read.get(i)
                    .map(|l| self.lesson(l, title))
                    .into_iter()
                    .collect()
            }
            Slot::Collect(language) => {
                let c = texts::collect_in(&collect_id(&self.day), *language)
                    .expect("every day has a collect (texts tests)");
                vec![Block::prayer(&c.text)]
            }
            Slot::NamedCollect(id) => {
                let c = texts::collect(id).expect("checked when parsed");
                vec![Block::prayer(&c.text)]
            }
            Slot::Hymn { .. } | Slot::Sermon | Slot::Reading { .. } => Vec::new(),
        }
    }
}

/// The lessons read at `office`, in order (BCP p. 934). At an office read
/// once in the day, all of a day's three. At offices read twice, the Old
/// Testament in the morning, and the Gospel in the evening in Year One and
/// in the morning in Year Two. Lessons appointed to each office (Holy Days,
/// eves) are read there.
pub fn lessons(day: &Day, office: Office, division: Division) -> Vec<Lesson> {
    let appointed = day.appointed().lessons;
    let for_the_day = matches!(appointed, Lessons::ForTheDay(_));
    let Readings {
        first,
        second,
        gospel,
    } = match (appointed, office) {
        (Lessons::ForTheDay(r), _) => r,
        (Lessons::ForEachOffice { morning, .. }, Office::Morning) => morning,
        (Lessons::ForEachOffice { evening, .. }, Office::Evening) => evening,
    };
    // A day's three: an eve keeps the day's in the morning, its own in the
    // evening.
    let three = first.is_some()
        && second.is_some()
        && gospel.is_some()
        && (for_the_day || office == Office::Morning);
    if division == Division::Once || !three {
        return [first, second, gospel].into_iter().flatten().collect();
    }
    let (in_the_morning, in_the_evening) = match day.year {
        LectionaryYear::One => (second, gospel),
        LectionaryYear::Two => (gospel, second),
    };
    match office {
        Office::Morning => [first, in_the_morning].into_iter().flatten().collect(),
        Office::Evening => {
            let other = match division {
                Division::TwoEach => other_years_first(day),
                _ => None,
            };
            [other, in_the_evening].into_iter().flatten().collect()
        }
    }
}

/// The Old Testament reading the other year of the lectionary appoints for
/// the day: "If two Readings are desired at both Offices, the Old Testament
/// Reading for the alternate year is used as the first Reading at Evening
/// Prayer" (BCP p. 934).
fn other_years_first(day: &Day) -> Option<Lesson> {
    let other = match day.year {
        LectionaryYear::One => LectionaryYear::Two,
        LectionaryYear::Two => LectionaryYear::One,
    };
    match day.appointed_in(other).lessons {
        Lessons::ForTheDay(r) | Lessons::ForEachOffice { morning: r, .. } => r.first,
    }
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

    fn cites(date: &str, office: Office, division: Division) -> Vec<String> {
        lessons(&day(date), office, division)
            .into_iter()
            .map(|l| l.citation)
            .collect()
    }

    #[test]
    fn the_lessons_divided_between_the_offices() {
        use Division::{Once, Twice, TwoEach};
        use Office::{Evening, Morning};
        let three = ["Isa 40:25–31", "Eph 1:15–23", "Mark 1:14–28"];
        // Read once in the day: all three, morning or evening.
        assert_eq!(cites("2027-01-12", Morning, Once), three);
        assert_eq!(cites("2027-01-12", Evening, Once), three);
        // Read twice, in Year One: the Gospel in the evening.
        assert_eq!(cites("2027-01-12", Morning, Twice), three[..2]);
        assert_eq!(cites("2027-01-12", Evening, Twice), ["Mark 1:14–28"]);
        assert_eq!(cites("2027-01-12", Morning, TwoEach), three[..2]);
        // With two at each, Year Two's Old Testament reading first.
        assert_eq!(
            cites("2027-01-12", Evening, TwoEach),
            ["Gen 3:1–24", "Mark 1:14–28"]
        );
        // Year Two: the Gospel in the morning.
        assert_eq!(
            cites("2027-12-07", Morning, Twice),
            ["Amos 7:10–17", "Matt 22:34–46"]
        );
        assert_eq!(cites("2027-12-07", Evening, Twice), ["Rev 1:9–16"]);
        // The eve of the Presentation: the day's in the morning, divided,
        // and the eve's own in the evening.
        assert_eq!(
            cites("2027-02-01", Morning, Twice),
            ["Isa 51:17–23", "Gal 4:1–11"]
        );
        let eve = ["1 Sam 1:20–28a", "Rom 8:14–21"];
        assert_eq!(cites("2027-02-01", Evening, Once), eve);
        assert_eq!(cites("2027-02-01", Evening, TwoEach), eve);
        // A Holy Day: each office's own, however divided.
        for division in [Once, Twice, TwoEach] {
            assert_eq!(cites("2026-12-28", Morning, division).len(), 2);
            assert_eq!(cites("2026-12-28", Evening, division).len(), 2);
        }
    }
}
