//! The Daily Office Lectionary (BCP pp. 934–1001), from the tables in
//! `data/lectionary` (see the README there).

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

use super::{Date, Day, HolyDay, LectionaryYear, Observance, Temporal, Week, Weekday};

/// A lesson, and the one the lectionary allows in its place, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lesson {
    /// As the lectionary gives it: `"Isa 62:6–7, 10–12"`.
    pub citation: String,
    pub or: Option<String>,
}

/// Up to three readings: the first from the Old Testament or the Apocrypha,
/// the second from the New Testament, the third from a Gospel (save on Holy
/// Saturday, whose third is Romans 8:1–11).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Readings {
    pub first: Option<Lesson>,
    pub second: Option<Lesson>,
    pub gospel: Option<Lesson>,
}

/// The lessons of a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lessons {
    /// Three readings for the day: two in the morning and one in the
    /// evening, or all three at one office. The Gospel is suggested for the
    /// evening in Year One and the morning in Year Two (BCP p. 934).
    ForTheDay(Readings),
    /// Readings appointed to each office.
    ForEachOffice {
        morning: Readings,
        evening: Readings,
    },
}

/// The psalms appointed for an office, as the lectionary gives them:
/// `"110:1–5(6–7)"`, where the verses in parentheses may be left out, and
/// `"[100]"`, a psalm that may be. Any of a day's psalms may be said at
/// either office (BCP p. 935).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Psalms {
    pub appointed: Vec<String>,
    /// Psalms that may be said in place of all of `appointed`: "\[59, 60\]
    /// or 118". Those reading the whole Psalter keep to `appointed`.
    pub or: Vec<String>,
}

impl Psalms {
    /// The tables' form: an `"or"` between the two choices.
    fn from_table(psalms: &[String]) -> Psalms {
        match psalms.iter().position(|p| p == "or") {
            Some(i) => Psalms {
                appointed: psalms[..i].to_vec(),
                or: psalms[i + 1..].to_vec(),
            },
            None => Psalms {
                appointed: psalms.to_vec(),
                or: Vec::new(),
            },
        }
    }
}

/// The psalms and lessons appointed for a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Appointed {
    pub morning_psalms: Psalms,
    pub evening_psalms: Psalms,
    pub lessons: Lessons,
}

const CHRISTMAS: &str = "Christmas Day and Following";
const EPIPHANY: &str = "The Epiphany and Following";
/// The week the tables give Trinity Sunday and its eve: none.
const TRINITY: &str = "";

pub(crate) fn appointed(day: &Day, year: LectionaryYear) -> Appointed {
    let tables = &*TABLES;
    let rows = match year {
        LectionaryYear::One => &tables.year_one,
        LectionaryYear::Two => &tables.year_two,
    };
    let row = |week: &str, day: &str| -> &Row {
        rows.get(&(week.to_owned(), day.to_owned()))
            .unwrap_or_else(|| panic!("the lectionary has no {day} in {week:?}"))
    };
    let date = day.date;
    let wd = date.weekday().name();
    let dated = month_day(date);

    let main = match day.observance {
        Observance::Temporal(Temporal::ChristmasDay) => row(CHRISTMAS, "Dec 25"),
        Observance::Temporal(Temporal::Epiphany) => row(EPIPHANY, "Jan 6"),
        Observance::HolyDay {
            feast: HolyDay::HolyName,
            ..
        } => row(CHRISTMAS, "Jan 1"),
        Observance::HolyDay {
            feast: HolyDay::IndependenceDay,
            ..
        } => &tables.civil["Jul 4"],
        Observance::HolyDay {
            feast: HolyDay::Thanksgiving,
            ..
        } => &tables.civil["Thanksgiving"],
        Observance::HolyDay { appointed, .. } => &tables.holy_days[&month_day(appointed)],
        Observance::Temporal(_) | Observance::Sunday | Observance::Weekday => match day.week {
            Week::Advent(_) if dated == "Dec 24" && !date.is_sunday() => {
                row("Week of 4 Advent", "Dec 24")
            }
            Week::Advent(n) => row(&format!("Week of {n} Advent"), wd),
            Week::Christmas if date.is_sunday() && date.month() == 12 => {
                row(CHRISTMAS, "The First Sunday after Christmas")
            }
            Week::Christmas if date.is_sunday() => {
                row(CHRISTMAS, "The Second Sunday after Christmas")
            }
            Week::Christmas => row(CHRISTMAS, &dated),
            Week::Epiphany => row(EPIPHANY, &dated),
            Week::AfterEpiphany(n) => row(&format!("Week of {n} Epiphany"), wd),
            Week::LastEpiphany => row("Week of Last Epiphany", wd),
            Week::AshWednesday => row("Ash Wednesday and Following", wd),
            Week::Lent(n) => row(&format!("Week of {n} Lent"), wd),
            Week::HolyWeek => row("Holy Week", wd),
            Week::EasterWeek => row("Easter Week", wd),
            Week::Easter(n) => row(&format!("Week of {n} Easter"), wd),
            Week::Pentecost => row("Pentecost", "Sunday"),
            Week::TrinitySunday => row(TRINITY, "Sunday"),
            Week::Proper(n) => row(&format!("Proper {n}"), wd),
        },
    };
    let mut appointed = main.appointed();

    // The Saturday notes: the evening before a Sunday has psalms of its own.
    if date.weekday() == Weekday::Saturday {
        for note in &main.notes {
            if let Some(psalms) = saturday_psalms(note) {
                appointed.evening_psalms = Psalms {
                    appointed: psalms,
                    or: Vec::new(),
                };
            }
        }
    }

    // The eves, whose readings replace the evening's.
    let tomorrow = Day::of(date.add_days(1));
    let eve = match (day.observance, day.week) {
        // An eve that falls on a Sunday, which keeps its morning.
        (Observance::Sunday, Week::Advent(4)) if dated == "Dec 24" => {
            Some(row("Week of 4 Advent", "Dec 24"))
        }
        (Observance::Sunday, Week::Christmas) if dated == "Dec 31" || dated == "Jan 5" => {
            Some(row(CHRISTMAS, &dated))
        }
        (Observance::Weekday, Week::Epiphany) if date.weekday() == Weekday::Saturday => {
            Some(row(EPIPHANY, "Saturday"))
        }
        (Observance::Weekday, _) if tomorrow.week == Week::TrinitySunday => {
            Some(row(TRINITY, "Saturday"))
        }
        // The eve of a Holy Day kept on its own date. Which evening an
        // eve takes when its feast is transferred is an open question (#1).
        (Observance::Weekday | Observance::Sunday, _) => match tomorrow.observance {
            Observance::HolyDay { feast, appointed }
                if appointed == tomorrow.date
                    && (day.observance == Observance::Weekday || feast.takes_sunday()) =>
            {
                tables.holy_days.get(&dated)
            }
            _ => None,
        },
        _ => None,
    };
    if let Some(eve) = eve {
        let (psalms, readings) = eve.evening();
        let morning = match appointed.lessons {
            Lessons::ForTheDay(r) => r,
            Lessons::ForEachOffice { morning, .. } => morning,
        };
        appointed.evening_psalms = psalms;
        appointed.lessons = Lessons::ForEachOffice {
            morning,
            evening: readings,
        };
    }
    appointed
}

/// `Dec 29`, as the tables key their dated days.
fn month_day(date: Date) -> String {
    format!("{} {}", &date.month_name()[..3], date.day())
}

/// The psalms of a note such as "If today is Saturday, use Psalms 23 and 27
/// at Evening Prayer."
fn saturday_psalms(note: &str) -> Option<Vec<String>> {
    let rest = note.strip_prefix("If today is Saturday, use Psalm")?;
    Some(
        rest.split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// A row of the tables, as Reuben Lillie's JSON gives it.
#[derive(Deserialize)]
struct Row {
    week: Option<String>,
    day: Option<String>,
    title: Option<String>,
    psalms: RowPsalms,
    lessons: RowLessons,
    #[serde(default)]
    notes: Vec<String>,
}

#[derive(Deserialize)]
struct RowPsalms {
    #[serde(default)]
    morning: Vec<String>,
    #[serde(default)]
    evening: Vec<String>,
}

/// Either readings for each office, or (flattened) for the day.
#[derive(Deserialize)]
struct RowLessons {
    morning: Option<RowReadings>,
    evening: Option<RowReadings>,
    #[serde(flatten)]
    day: RowReadings,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct RowReadings {
    first: Option<String>,
    alt_first: Option<String>,
    second: Option<String>,
    alt_second: Option<String>,
    gospel: Option<String>,
    alt_gospel: Option<String>,
    third: Option<String>,
}

impl RowReadings {
    fn readings(&self) -> Readings {
        let lesson = |citation: &Option<String>, or: &Option<String>| {
            citation.clone().map(|citation| Lesson {
                citation,
                or: or.clone(),
            })
        };
        Readings {
            first: lesson(&self.first, &self.alt_first),
            second: lesson(&self.second, &self.alt_second),
            gospel: lesson(&self.gospel, &self.alt_gospel).or_else(|| lesson(&self.third, &None)),
        }
    }
}

impl Row {
    fn appointed(&self) -> Appointed {
        let l = &self.lessons;
        let lessons = if l.morning.is_some() || l.evening.is_some() {
            Lessons::ForEachOffice {
                morning: l
                    .morning
                    .as_ref()
                    .map(RowReadings::readings)
                    .unwrap_or_default(),
                evening: l
                    .evening
                    .as_ref()
                    .map(RowReadings::readings)
                    .unwrap_or_default(),
            }
        } else {
            Lessons::ForTheDay(l.day.readings())
        };
        Appointed {
            morning_psalms: Psalms::from_table(&self.psalms.morning),
            evening_psalms: Psalms::from_table(&self.psalms.evening),
            lessons,
        }
    }

    /// The evening of an eve: its evening readings, or (for the Eve of the
    /// First Sunday after the Epiphany) the only readings it has.
    fn evening(&self) -> (Psalms, Readings) {
        let readings = match &self.lessons.evening {
            Some(r) => r.readings(),
            None => self.lessons.day.readings(),
        };
        (Psalms::from_table(&self.psalms.evening), readings)
    }
}

struct Tables {
    /// By week and day: the day is a weekday (`Monday`), a date (`Dec 29`)
    /// or, for the two Sundays after Christmas, the Sunday's title.
    year_one: HashMap<(String, String), Row>,
    year_two: HashMap<(String, String), Row>,
    /// By date (`Dec 26`), the eves among them.
    holy_days: HashMap<String, Row>,
    /// Independence Day (`Jul 4`) and `Thanksgiving`.
    civil: HashMap<String, Row>,
}

static TABLES: LazyLock<Tables> = LazyLock::new(|| Tables {
    year_one: by_week(include_str!("../../data/lectionary/year-one.json")),
    year_two: by_week(include_str!("../../data/lectionary/year-two.json")),
    holy_days: by_day(include_str!("../../data/lectionary/holy-days.json")),
    civil: by_day(include_str!("../../data/lectionary/civil-holy-days.json")),
});

fn rows(json: &str) -> Vec<Row> {
    serde_json::from_str(json).expect("the lectionary data parses")
}

fn by_week(json: &str) -> HashMap<(String, String), Row> {
    let mut map = HashMap::new();
    for row in rows(json) {
        let week = row.week.clone().unwrap_or_default();
        let mut day = row.day.clone().expect("every row has a day");
        if week == CHRISTMAS && day == "Sunday" {
            day = row
                .title
                .clone()
                .expect("a Sunday after Christmas has a title");
        }
        let key = (week, day);
        assert!(!map.contains_key(&key), "two rows for {key:?}");
        map.insert(key, row);
    }
    map
}

fn by_day(json: &str) -> HashMap<String, Row> {
    rows(json)
        .into_iter()
        .map(|row| (row.day.clone().expect("every holy day has a date"), row))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_note_is_a_saturday_note() {
        let tables = &*TABLES;
        for row in tables.year_one.values().chain(tables.year_two.values()) {
            for note in &row.notes {
                assert!(
                    saturday_psalms(note).is_some_and(|p| !p.is_empty()),
                    "{note}"
                );
            }
        }
    }

    #[test]
    fn every_day_of_a_century_has_its_psalms_and_lessons() {
        let mut date = Date::ymd(2000, 1, 1);
        while date.year() < 2100 {
            let day = Day::of(date);
            for year in [LectionaryYear::One, LectionaryYear::Two] {
                let a = day.appointed_in(year);
                assert!(
                    !a.morning_psalms.appointed.is_empty(),
                    "{date}: morning psalms"
                );
                assert!(
                    !a.evening_psalms.appointed.is_empty(),
                    "{date}: evening psalms"
                );
                let (morning, evening) = match &a.lessons {
                    Lessons::ForTheDay(r) => (r, r),
                    Lessons::ForEachOffice { morning, evening } => (morning, evening),
                };
                assert!(
                    morning.first.is_some() || morning.gospel.is_some(),
                    "{date}: morning"
                );
                assert!(
                    evening.first.is_some() || evening.gospel.is_some(),
                    "{date}: evening"
                );
            }
            date = date.add_days(1);
        }
    }
}
