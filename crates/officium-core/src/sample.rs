//! Morning Prayer, Rite Two, for a day, with the day's defaults and a lay
//! officiant: the service template filled with the day's propers
//! (`propers`), the lessons from the Revised Version or the translations
//! given. The sample is Saint John's Day 2026.

use serde_json::Value;

use crate::bible::Chain;
use crate::calendar::Date;
use crate::order::{Kind, Order};

/// Morning Prayer for `date`, as the office template's data. `paper` is
/// `"letter"` or `"half-letter"`.
pub fn morning_prayer(date: Date, paper: &str) -> Value {
    morning_prayer_from(date, paper, Chain::default()).0
}

/// Morning Prayer for `date`, its lessons from `bibles`, and the FUMS
/// tokens to report when it's shown or exported.
pub fn morning_prayer_from(date: Date, paper: &str, bibles: Chain) -> (Value, Vec<String>) {
    office_from(Kind::MorningPrayer, date, paper, bibles)
}

/// A service for `date`, its lessons from `bibles`, and the FUMS tokens to
/// report when it's shown or exported.
pub fn office_from(kind: Kind, date: Date, paper: &str, bibles: Chain) -> (Value, Vec<String>) {
    let mut order = Order::new(date, "lay");
    order.kind = kind;
    let service = order.service(bibles);
    (service.data(&order.day_line(), paper), service.fums())
}

/// The sample: Morning Prayer on Saint John's Day, December 28, 2026.
pub fn service(paper: &str) -> Value {
    morning_prayer(Date::new(2026, 12, 28).expect("a date"), paper)
}
