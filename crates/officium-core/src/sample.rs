//! Morning Prayer, Rite Two, for a day, with the day's defaults and a lay
//! officiant: the service template filled with the day's propers
//! (`propers`), the lessons from the Revised Version or the translations
//! given. The sample is Saint John's Day 2026.

use serde_json::Value;

use crate::bible::Chain;
use crate::calendar::Date;
use crate::order::{Kind, Order};
use crate::service::{Lection, Named};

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
/// report when it's shown or exported. The offices have a lay officiant; the
/// Eucharist a priest, and readings typed in as a parish might (not a day's);
/// the Burial a priest, for a woman, named, with the Eucharist; Marriage,
/// and the Blessing of a Civil Marriage, a priest, the couple named, with the
/// Eucharist; Holy Baptism a priest, for
/// an infant girl, named, with the Eucharist and readings at Baptism (p.
/// 928).
pub fn office_from(kind: Kind, date: Date, paper: &str, bibles: Chain) -> (Value, Vec<String>) {
    let eucharist = matches!(kind, Kind::EucharistRiteTwo | Kind::EucharistRiteOne);
    let burial = matches!(kind, Kind::BurialRiteTwo | Kind::BurialRiteOne);
    let marriage = matches!(kind, Kind::Marriage | Kind::CivilMarriage);
    let baptism = kind == Kind::Baptism;
    let priest = eucharist || burial || marriage || baptism;
    let mut order = Order::new(date, if priest { "priest" } else { "lay" });
    order.which = kind.into();
    if burial {
        order.people.insert(
            "deceased".into(),
            Named {
                name: "Margaret".into(),
                full: String::new(),
            },
        );
        for (choice, option) in [("deceased", "woman"), ("eucharist", "with")] {
            order.choices.insert(choice.into(), option.into());
        }
    }
    if marriage {
        for (who, name, full) in [
            ("man", "John", "John Smith"),
            ("woman", "Mary", "Mary Jones"),
        ] {
            order.people.insert(
                who.into(),
                Named {
                    name: name.into(),
                    full: full.into(),
                },
            );
        }
        order.choices.insert("eucharist".into(), "with".into());
    }
    if baptism {
        order.people.insert(
            "candidates".into(),
            Named {
                name: "Emma".into(),
                full: String::new(),
            },
        );
        for (choice, option) in [
            ("candidates", "woman"),
            ("presented", "infants"),
            ("eucharist", "with"),
        ] {
            order.choices.insert(choice.into(), option.into());
        }
        order.readings = [
            (Lection::First, "Ezekiel 36:24-28"),
            (Lection::Psalm, "Psalm 23"),
            (Lection::Second, "Romans 6:3-5"),
            (Lection::Gospel, "Mark 1:9-11"),
        ]
        .map(|(l, s)| (l, s.to_owned()))
        .into();
    }
    if eucharist {
        order.readings = [
            (Lection::First, "Isaiah 55:1-11"),
            (Lection::Psalm, "Psalm 23"),
            (Lection::Second, "Romans 8:31-39"),
            (Lection::Gospel, "John 15:1-11"),
        ]
        .map(|(l, s)| (l, s.to_owned()))
        .into();
    }
    let service = order.service(bibles);
    (service.data(&order.day_line(), paper), service.fums())
}

/// The sample: Morning Prayer on Saint John's Day, December 28, 2026.
pub fn service(paper: &str) -> Value {
    morning_prayer(Date::new(2026, 12, 28).expect("a date"), paper)
}
