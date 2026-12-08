//! Morning Prayer, Rite Two, for a day: the service template filled with
//! the day's propers (`propers`), the lessons from the Revised Version or
//! the translations given. The sample is Saint John's Day 2026.

use serde_json::Value;

use crate::bible::Chain;
use crate::calendar::{Date, Day};
use crate::propers::Propers;
use crate::service::{Choices, Template, services, tags_of};

/// Morning Prayer for `date`, as the office template's data, with the
/// day's defaults and a lay officiant. `paper` is `"letter"` or
/// `"half-letter"`.
pub fn morning_prayer(date: Date, paper: &str) -> Value {
    morning_prayer_from(date, paper, Chain::default()).0
}

/// Morning Prayer for `date`, its lessons from `bibles`, and the FUMS
/// tokens to report when it's shown or exported.
pub fn morning_prayer_from(date: Date, paper: &str, bibles: Chain) -> (Value, Vec<String>) {
    let day = Day::of(date);
    let template = Template::parse(services::MORNING_PRAYER_2).expect("the template parses");
    let choices = Choices::from([("officiant".to_owned(), "lay".to_owned())]);
    let service = template.build(
        &tags_of(&day),
        &choices,
        &Propers {
            day: day.clone(),
            bibles,
        },
    );
    let data = service.data(
        &format!(
            "{}, {} {}, {}: {}",
            date.weekday().name(),
            date.month_name(),
            date.day(),
            date.year(),
            day.title()
        ),
        paper,
    );
    (data, service.fums())
}

/// The sample: Morning Prayer on Saint John's Day, December 28, 2026.
pub fn service(paper: &str) -> Value {
    morning_prayer(Date::new(2026, 12, 28).expect("a date"), paper)
}
