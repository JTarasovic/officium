//! The Holy Days appointed on fixed dates (BCP pp. 16–17), All Saints' Day
//! among them, and where each is kept in a given year (the transfers).

use std::collections::BTreeMap;

use super::date::{Date, Weekday};
use super::{Color, easter};

/// A Holy Day appointed on a fixed date, or on Thanksgiving Day's Thursday.
///
/// Christmas Day and the Epiphany are Principal Feasts of the Christmas
/// cycle, so they belong to the temporal days instead; All Saints' Day,
/// the third Principal Feast on a fixed date, is here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HolyDay {
    HolyName,
    ConfessionOfStPeter,
    ConversionOfStPaul,
    Presentation,
    StMatthias,
    StJoseph,
    Annunciation,
    StMark,
    StPhilipAndStJames,
    Visitation,
    StBarnabas,
    NativityOfStJohnTheBaptist,
    StPeterAndStPaul,
    IndependenceDay,
    StMaryMagdalene,
    StJames,
    Transfiguration,
    StMaryTheVirgin,
    StBartholomew,
    HolyCross,
    StMatthew,
    StMichael,
    StLuke,
    StJamesOfJerusalem,
    StSimonAndStJude,
    AllSaints,
    Thanksgiving,
    StAndrew,
    StThomas,
    StStephen,
    StJohn,
    HolyInnocents,
}

impl HolyDay {
    /// Every one, in the order of the civil year.
    pub const ALL: [HolyDay; 32] = [
        HolyDay::HolyName,
        HolyDay::ConfessionOfStPeter,
        HolyDay::ConversionOfStPaul,
        HolyDay::Presentation,
        HolyDay::StMatthias,
        HolyDay::StJoseph,
        HolyDay::Annunciation,
        HolyDay::StMark,
        HolyDay::StPhilipAndStJames,
        HolyDay::Visitation,
        HolyDay::StBarnabas,
        HolyDay::NativityOfStJohnTheBaptist,
        HolyDay::StPeterAndStPaul,
        HolyDay::IndependenceDay,
        HolyDay::StMaryMagdalene,
        HolyDay::StJames,
        HolyDay::Transfiguration,
        HolyDay::StMaryTheVirgin,
        HolyDay::StBartholomew,
        HolyDay::HolyCross,
        HolyDay::StMatthew,
        HolyDay::StMichael,
        HolyDay::StLuke,
        HolyDay::StJamesOfJerusalem,
        HolyDay::StSimonAndStJude,
        HolyDay::AllSaints,
        HolyDay::Thanksgiving,
        HolyDay::StAndrew,
        HolyDay::StThomas,
        HolyDay::StStephen,
        HolyDay::StJohn,
        HolyDay::HolyInnocents,
    ];

    /// Its title, from "The Titles of the Seasons, Sundays, and Major Holy
    /// Days" (BCP pp. 31–33).
    pub fn name(self) -> &'static str {
        match self {
            HolyDay::HolyName => "The Holy Name of Our Lord Jesus Christ",
            HolyDay::ConfessionOfStPeter => "The Confession of Saint Peter the Apostle",
            HolyDay::ConversionOfStPaul => "The Conversion of Saint Paul the Apostle",
            HolyDay::Presentation => "The Presentation of Our Lord Jesus Christ in the Temple",
            HolyDay::StMatthias => "Saint Matthias the Apostle",
            HolyDay::StJoseph => "Saint Joseph",
            HolyDay::Annunciation => {
                "The Annunciation of Our Lord Jesus Christ to the Blessed Virgin Mary"
            }
            HolyDay::StMark => "Saint Mark the Evangelist",
            HolyDay::StPhilipAndStJames => "Saint Philip and Saint James, Apostles",
            HolyDay::Visitation => "The Visitation of the Blessed Virgin Mary",
            HolyDay::StBarnabas => "Saint Barnabas the Apostle",
            HolyDay::NativityOfStJohnTheBaptist => "The Nativity of Saint John the Baptist",
            HolyDay::StPeterAndStPaul => "Saint Peter and Saint Paul, Apostles",
            HolyDay::IndependenceDay => "Independence Day",
            HolyDay::StMaryMagdalene => "Saint Mary Magdalene",
            HolyDay::StJames => "Saint James the Apostle",
            HolyDay::Transfiguration => "The Transfiguration of Our Lord Jesus Christ",
            HolyDay::StMaryTheVirgin => "Saint Mary the Virgin, Mother of Our Lord Jesus Christ",
            HolyDay::StBartholomew => "Saint Bartholomew the Apostle",
            HolyDay::HolyCross => "Holy Cross Day",
            HolyDay::StMatthew => "Saint Matthew, Apostle and Evangelist",
            HolyDay::StMichael => "Saint Michael and All Angels",
            HolyDay::StLuke => "Saint Luke the Evangelist",
            HolyDay::StJamesOfJerusalem => {
                "Saint James of Jerusalem, Brother of Our Lord Jesus Christ, and Martyr"
            }
            HolyDay::StSimonAndStJude => "Saint Simon and Saint Jude, Apostles",
            HolyDay::AllSaints => "All Saints' Day",
            HolyDay::Thanksgiving => "Thanksgiving Day",
            HolyDay::StAndrew => "Saint Andrew the Apostle",
            HolyDay::StThomas => "Saint Thomas the Apostle",
            HolyDay::StStephen => "Saint Stephen, Deacon and Martyr",
            HolyDay::StJohn => "Saint John, Apostle and Evangelist",
            HolyDay::HolyInnocents => "The Holy Innocents",
        }
    }

    /// Its own date in `year`.
    pub fn date_in(self, year: i32) -> Date {
        let (month, day) = match self {
            HolyDay::HolyName => (1, 1),
            HolyDay::ConfessionOfStPeter => (1, 18),
            HolyDay::ConversionOfStPaul => (1, 25),
            HolyDay::Presentation => (2, 2),
            HolyDay::StMatthias => (2, 24),
            HolyDay::StJoseph => (3, 19),
            HolyDay::Annunciation => (3, 25),
            HolyDay::StMark => (4, 25),
            HolyDay::StPhilipAndStJames => (5, 1),
            HolyDay::Visitation => (5, 31),
            HolyDay::StBarnabas => (6, 11),
            HolyDay::NativityOfStJohnTheBaptist => (6, 24),
            HolyDay::StPeterAndStPaul => (6, 29),
            HolyDay::IndependenceDay => (7, 4),
            HolyDay::StMaryMagdalene => (7, 22),
            HolyDay::StJames => (7, 25),
            HolyDay::Transfiguration => (8, 6),
            HolyDay::StMaryTheVirgin => (8, 15),
            HolyDay::StBartholomew => (8, 24),
            HolyDay::HolyCross => (9, 14),
            HolyDay::StMatthew => (9, 21),
            HolyDay::StMichael => (9, 29),
            HolyDay::StLuke => (10, 18),
            HolyDay::StJamesOfJerusalem => (10, 23),
            HolyDay::StSimonAndStJude => (10, 28),
            HolyDay::AllSaints => (11, 1),
            // The fourth Thursday in November.
            HolyDay::Thanksgiving => {
                let nov1 = Date::ymd(year, 11, 1);
                let to_thursday = (11 - nov1.weekday_number()) % 7;
                return nov1.add_days(to_thursday + 21);
            }
            HolyDay::StAndrew => (11, 30),
            HolyDay::StThomas => (12, 21),
            HolyDay::StStephen => (12, 26),
            HolyDay::StJohn => (12, 27),
            HolyDay::HolyInnocents => (12, 28),
        };
        Date::ymd(year, month, day)
    }

    /// Whether it's kept on a Sunday rather than moved (BCP p. 16): the
    /// Holy Name, the Presentation and the Transfiguration, and All Saints'
    /// Day, a Principal Feast.
    pub(crate) fn takes_sunday(self) -> bool {
        matches!(
            self,
            HolyDay::HolyName
                | HolyDay::Presentation
                | HolyDay::Transfiguration
                | HolyDay::AllSaints
        )
    }

    /// Whether it's a Feast of our Lord (BCP p. 16).
    pub fn is_feast_of_our_lord(self) -> bool {
        matches!(
            self,
            HolyDay::HolyName
                | HolyDay::Presentation
                | HolyDay::Annunciation
                | HolyDay::Visitation
                | HolyDay::NativityOfStJohnTheBaptist
                | HolyDay::Transfiguration
                | HolyDay::HolyCross
        )
    }

    /// The customary color: red for apostles, evangelists and martyrs, and
    /// for Holy Cross Day; white otherwise. Saint John, who was not
    /// martyred, keeps white. Custom, not a rule of the Prayer Book.
    pub fn color(self) -> Color {
        match self {
            HolyDay::StMatthias
            | HolyDay::StMark
            | HolyDay::StPhilipAndStJames
            | HolyDay::StBarnabas
            | HolyDay::StPeterAndStPaul
            | HolyDay::StJames
            | HolyDay::StBartholomew
            | HolyDay::HolyCross
            | HolyDay::StMatthew
            | HolyDay::StLuke
            | HolyDay::StJamesOfJerusalem
            | HolyDay::StSimonAndStJude
            | HolyDay::StAndrew
            | HolyDay::StThomas
            | HolyDay::StStephen
            | HolyDay::HolyInnocents => Color::Red,
            _ => Color::White,
        }
    }
}

impl Date {
    /// Sunday is 0.
    fn weekday_number(self) -> i32 {
        self.days_since(self.sunday_on_or_before())
    }
}

/// A Holy Day as kept: where it falls, and where it was appointed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Kept {
    pub feast: HolyDay,
    pub appointed: Date,
}

/// Where each Holy Day of the civil `year` is kept, by date.
///
/// The rules (BCP pp. 15–17): a Holy Day isn't kept on a Sunday (save the
/// four that take one), on a Principal Feast, on Ash Wednesday, or in Holy
/// Week or Easter Week. One that falls in those two weeks goes to the week
/// after the Second Sunday of Easter; any other goes to the next open day.
/// They're placed in the order of their dates, so a feast moved first takes
/// the day, and the next one moves along: in 2026 Saint John falls on the
/// First Sunday after Christmas, takes December 28, and the Holy Innocents
/// go to the 29th. No transfer crosses into another civil year.
pub(crate) fn kept_in(year: i32) -> BTreeMap<Date, Kept> {
    let easter = easter(year);
    let holy_week = easter.add_days(-7)..=easter.add_days(6);
    let closed = |d: Date| {
        d.is_sunday()
            || holy_week.contains(&d)
            || d == easter.add_days(-46) // Ash Wednesday
            || d == easter.add_days(39) // Ascension Day
            || d == Date::ymd(year, 1, 6)
            || d == Date::ymd(year, 11, 1)
            || d == Date::ymd(year, 12, 25)
    };

    let mut kept = BTreeMap::new();
    for feast in HolyDay::ALL {
        let appointed = feast.date_in(year);
        let mut day = appointed;
        if !feast.takes_sunday() {
            if holy_week.contains(&day) {
                day = easter.add_days(8);
            }
            while closed(day) || kept.contains_key(&day) {
                day = day.add_days(1);
            }
        }
        kept.insert(day, Kept { feast, appointed });
    }
    kept
}

/// The Holy Day whose propers may be used on a Sunday in place of the
/// Sunday's (BCP p. 16): a Holy Day falling on that Sunday, outside the
/// Sundays from the Last after Pentecost to the First after the Epiphany
/// and from the Last after the Epiphany to Trinity Sunday; and All Saints'
/// Day on the Sunday after November 1, unless November 1 was a Sunday.
pub(crate) fn may_replace_sunday(sunday: Date, open: bool) -> Option<HolyDay> {
    debug_assert_eq!(sunday.weekday(), Weekday::Sunday);
    let year = sunday.year();
    if (1..=6).contains(&sunday.days_since(Date::ymd(year, 11, 1))) {
        return Some(HolyDay::AllSaints);
    }
    if !open {
        return None;
    }
    HolyDay::ALL
        .into_iter()
        .find(|f| !f.takes_sunday() && f.date_in(year) == sunday)
}
