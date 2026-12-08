//! What a template's `when` and `unless` can test: the tags of a day.

use std::collections::BTreeSet;

use crate::calendar::{Day, HolyDay, Observance, Season, Temporal, Week, easter};

/// The tags that hold on a day.
pub type Tags = BTreeSet<String>;

const SEASONS: [&str; 6] = [
    "advent",
    "christmas",
    "epiphany",
    "lent",
    "easter",
    "after-pentecost",
];

/// Tags for parts of seasons and for days the calendar has no name for.
const TIMES: [&str; 5] = [
    "holy-week",
    "easter-week",
    "epiphany-week",
    "baptism-of-christ",
    "ascensiontide",
];

const KINDS: [&str; 5] = [
    "holy-day",
    "feast-of-our-lord",
    "saints-day",
    "principal-feast",
    "major-feast",
];

const WEEKDAYS: [&str; 7] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
];

const TEMPORAL: [Temporal; 11] = [
    Temporal::ChristmasDay,
    Temporal::Epiphany,
    Temporal::AshWednesday,
    Temporal::PalmSunday,
    Temporal::MaundyThursday,
    Temporal::GoodFriday,
    Temporal::HolySaturday,
    Temporal::EasterDay,
    Temporal::AscensionDay,
    Temporal::Pentecost,
    Temporal::TrinitySunday,
];

/// `StPhilipAndStJames` → `st-philip-and-st-james`.
fn kebab(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('-');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

fn temporal_tag(t: Temporal) -> String {
    match t {
        // "epiphany" is the season.
        Temporal::Epiphany => "the-epiphany".into(),
        _ => kebab(&format!("{t:?}")),
    }
}

/// A Holy Day's tag: its name in kebab case (`st-john`, `holy-cross`).
pub fn holy_day_tag(h: HolyDay) -> String {
    kebab(&format!("{h:?}"))
}

/// Whether a template may name the tag.
pub fn is_known(tag: &str) -> bool {
    SEASONS.contains(&tag)
        || TIMES.contains(&tag)
        || KINDS.contains(&tag)
        || WEEKDAYS.contains(&tag)
        || TEMPORAL.iter().any(|&t| temporal_tag(t) == tag)
        || HolyDay::ALL.iter().any(|&h| holy_day_tag(h) == tag)
}

/// Every tag a template may name, for the docs and error messages.
pub fn known() -> Vec<String> {
    let mut all: Vec<String> = [&SEASONS[..], &TIMES, &KINDS, &WEEKDAYS]
        .concat()
        .into_iter()
        .map(str::to_owned)
        .collect();
    all.extend(TEMPORAL.iter().map(|&t| temporal_tag(t)));
    all.extend(HolyDay::ALL.iter().map(|&h| holy_day_tag(h)));
    all
}

/// The tags that hold on `day`.
pub fn of(day: &Day) -> Tags {
    let mut tags = Tags::new();
    let mut add = |t: &str| {
        tags.insert(t.to_owned());
    };
    add(match day.season {
        Season::Advent => "advent",
        Season::Christmas => "christmas",
        Season::Epiphany => "epiphany",
        Season::Lent | Season::HolyWeek => "lent",
        Season::Easter => "easter",
        Season::AfterPentecost => "after-pentecost",
    });
    if day.season == Season::HolyWeek {
        add("holy-week");
    }
    match day.week {
        Week::EasterWeek => add("easter-week"),
        Week::Epiphany => add("epiphany-week"),
        Week::AfterEpiphany(1) if day.date.is_sunday() => add("baptism-of-christ"),
        _ => {}
    }
    let easter = easter(day.date.year());
    let since = day.date.days_since(easter);
    if (39..49).contains(&since) {
        add("ascensiontide");
    }
    add(&day.date.weekday().name().to_lowercase());
    match day.observance {
        Observance::Temporal(t) => {
            add(&temporal_tag(t));
            if t.is_principal_feast() {
                add("principal-feast");
                add("major-feast");
            }
        }
        Observance::HolyDay { feast, .. } => {
            add(&holy_day_tag(feast));
            add("holy-day");
            add("major-feast");
            if feast == HolyDay::AllSaints {
                add("principal-feast");
            }
            if feast.is_feast_of_our_lord() {
                add("feast-of-our-lord");
            } else if !matches!(feast, HolyDay::IndependenceDay | HolyDay::Thanksgiving) {
                add("saints-day");
            }
        }
        Observance::Sunday | Observance::Weekday => {}
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(date: &str) -> Tags {
        of(&Day::of(date.parse().unwrap()))
    }

    fn has(date: &str, want: &[&str]) {
        let t = tags(date);
        for w in want {
            assert!(t.contains(*w), "{date}: {w} not in {t:?}");
            assert!(is_known(w), "{w} isn't known");
        }
    }

    #[test]
    fn tags_of_days() {
        has(
            "2026-12-28",
            &["christmas", "monday", "st-john", "holy-day", "saints-day"],
        );
        has(
            "2027-01-01",
            &["christmas", "holy-name", "feast-of-our-lord"],
        );
        has("2027-01-06", &["epiphany", "the-epiphany", "epiphany-week"]);
        has("2027-01-10", &["epiphany", "baptism-of-christ", "sunday"]);
        has("2027-03-23", &["lent", "holy-week", "tuesday"]);
        has("2027-03-30", &["easter", "easter-week"]);
        has("2027-05-06", &["easter", "ascension-day", "ascensiontide"]);
        has("2027-05-15", &["ascensiontide", "saturday"]);
        has("2027-05-16", &["easter", "pentecost"]);
        has(
            "2027-05-23",
            &["after-pentecost", "trinity-sunday", "principal-feast"],
        );
        has("2026-12-29", &["holy-innocents", "major-feast"]);
        assert!(!tags("2026-12-30").contains("major-feast"));
        has("2026-11-26", &["thanksgiving", "holy-day"]);
        assert!(!tags("2027-05-16").contains("ascensiontide"));
        assert!(!tags("2026-11-26").contains("saints-day"));
    }

    #[test]
    fn every_known_tag_is_unique() {
        let all = known();
        let set: BTreeSet<_> = all.iter().collect();
        assert_eq!(all.len(), set.len());
    }
}
