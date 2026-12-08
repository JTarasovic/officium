//! The church year of the Book of Common Prayer (1979): the seasons and
//! Sundays, the Holy Days and their transfers (BCP pp. 15–33), and the
//! psalms and lessons of the Daily Office Lectionary (pp. 934–1001).
//!
//! ```
//! use officium_core::calendar::{Date, Day, HolyDay, Observance};
//!
//! // Saint John falls on the First Sunday after Christmas in 2026.
//! let day = Day::of(Date::new(2026, 12, 28).unwrap());
//! assert_eq!(day.title(), "Saint John, Apostle and Evangelist");
//! assert!(matches!(day.observance, Observance::HolyDay { feast: HolyDay::StJohn, .. }));
//! assert!(day.is_transferred());
//! ```

mod date;
mod holy_days;
mod lectionary;

pub use date::{Date, ParseDateError, Weekday};
pub use holy_days::HolyDay;
pub use lectionary::{Appointed, Lesson, Lessons, Psalms, Readings};

/// A season of the church year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Season {
    /// The First Sunday of Advent to Christmas Eve.
    Advent,
    /// Christmas Day to January 5.
    Christmas,
    /// The Epiphany to the day before Ash Wednesday.
    Epiphany,
    /// Ash Wednesday to the Saturday before Palm Sunday.
    Lent,
    /// Palm Sunday to Holy Saturday.
    HolyWeek,
    /// Easter Day to the Day of Pentecost.
    Easter,
    /// The day after Pentecost to the Saturday before Advent.
    AfterPentecost,
}

/// A liturgical color. The Prayer Book appoints none: these are the
/// Episcopal Church's customary ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    Blue,
    Purple,
    White,
    Green,
    Red,
    /// Good Friday and Holy Saturday, where many churches use none.
    Black,
}

/// Year One or Year Two of the office lectionary. Year One begins on the
/// First Sunday of Advent before an odd-numbered year (BCP p. 934).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LectionaryYear {
    One,
    Two,
}

/// A week of the church year, as the office lectionary names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Week {
    /// The weeks of Advent, 1 to 4.
    Advent(u8),
    /// Christmas Day to January 5, appointed by date.
    Christmas,
    /// The Epiphany to the Saturday before the First Sunday after the
    /// Epiphany, appointed by date.
    Epiphany,
    /// The weeks after the Epiphany, from 1.
    AfterEpiphany(u8),
    /// The Last Sunday after the Epiphany, and the Monday and Tuesday after it.
    LastEpiphany,
    /// Ash Wednesday and the three days after it.
    AshWednesday,
    /// The weeks of Lent, 1 to 5.
    Lent(u8),
    HolyWeek,
    EasterWeek,
    /// The weeks of Easter, 2 to 7.
    Easter(u8),
    /// The Day of Pentecost.
    Pentecost,
    /// Trinity Sunday.
    TrinitySunday,
    /// The numbered Propers of the season after Pentecost, 1 to 29. The
    /// weekdays after Pentecost and after Trinity Sunday take the Proper
    /// closest to that Sunday's date (BCP p. 934).
    Proper(u8),
}

/// A day of the temporal cycle with a name and propers of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Temporal {
    ChristmasDay,
    Epiphany,
    AshWednesday,
    PalmSunday,
    MaundyThursday,
    GoodFriday,
    HolySaturday,
    EasterDay,
    AscensionDay,
    Pentecost,
    TrinitySunday,
}

impl Temporal {
    /// Its title (BCP pp. 31–32).
    pub fn name(self) -> &'static str {
        match self {
            Temporal::ChristmasDay => "The Nativity of Our Lord Jesus Christ: Christmas Day",
            Temporal::Epiphany => "The Epiphany, or the Manifestation of Christ to the Gentiles",
            Temporal::AshWednesday => "The First Day of Lent, or Ash Wednesday",
            Temporal::PalmSunday => "The Sunday of the Passion: Palm Sunday",
            Temporal::MaundyThursday => "Maundy Thursday",
            Temporal::GoodFriday => "Good Friday",
            Temporal::HolySaturday => "Holy Saturday",
            Temporal::EasterDay => "The Sunday of the Resurrection, or Easter Day",
            Temporal::AscensionDay => "Ascension Day",
            Temporal::Pentecost => "The Day of Pentecost: Whitsunday",
            Temporal::TrinitySunday => "The First Sunday after Pentecost: Trinity Sunday",
        }
    }

    /// Whether it's a Principal Feast (BCP p. 15).
    pub fn is_principal_feast(self) -> bool {
        matches!(
            self,
            Temporal::ChristmasDay
                | Temporal::Epiphany
                | Temporal::EasterDay
                | Temporal::AscensionDay
                | Temporal::Pentecost
                | Temporal::TrinitySunday
        )
    }
}

/// What a day keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observance {
    /// A named day of the temporal cycle: a Principal Feast, Ash Wednesday,
    /// or a day of Holy Week.
    Temporal(Temporal),
    /// A Holy Day, kept on its own date or transferred from `appointed`.
    HolyDay { feast: HolyDay, appointed: Date },
    /// A Sunday, named by its week.
    Sunday,
    /// Any other day.
    Weekday,
}

/// A day of the church year: what it keeps, and its propers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Day {
    pub date: Date,
    pub season: Season,
    pub week: Week,
    pub year: LectionaryYear,
    pub observance: Observance,
    /// A Holy Day whose propers may be used in place of this Sunday's: one
    /// that fell on it and was moved to a weekday, where the rules allow,
    /// or All Saints' Day on the Sunday after November 1 (BCP pp. 15–16).
    pub may_keep: Option<HolyDay>,
}

impl Day {
    /// The day for `date`.
    pub fn of(date: Date) -> Day {
        let cy = ChurchYear::containing(date);
        let week = cy.week(date);
        let observance = if let Some(t) = cy.temporal(date) {
            Observance::Temporal(t)
        } else if let Some(k) = holy_days::kept_in(date.year()).get(&date) {
            Observance::HolyDay {
                feast: k.feast,
                appointed: k.appointed,
            }
        } else if date.is_sunday() {
            Observance::Sunday
        } else {
            Observance::Weekday
        };
        let may_keep = match observance {
            Observance::Sunday => {
                let open = matches!(week, Week::AfterEpiphany(n) if n >= 2)
                    || (matches!(week, Week::Proper(_)) && date != cy.next_advent1.add_days(-7));
                holy_days::may_replace_sunday(date, open)
            }
            _ => None,
        };
        Day {
            date,
            season: cy.season(date),
            week,
            year: if (cy.advent1.year() + 1) % 2 == 1 {
                LectionaryYear::One
            } else {
                LectionaryYear::Two
            },
            observance,
            may_keep,
        }
    }

    /// Whether a Holy Day is kept here from another date.
    pub fn is_transferred(&self) -> bool {
        matches!(self.observance, Observance::HolyDay { appointed, .. } if appointed != self.date)
    }

    /// The day's title: the Prayer Book's name for a Sunday or Holy Day,
    /// and a description for any other day ("Tuesday in Holy Week",
    /// "The Sixth Day of Christmas").
    pub fn title(&self) -> String {
        let cy = ChurchYear::containing(self.date);
        match self.observance {
            Observance::Temporal(t) => t.name().to_owned(),
            Observance::HolyDay { feast, .. } => feast.name().to_owned(),
            Observance::Sunday => cy.sunday_name(self.date, self.week),
            Observance::Weekday => cy.weekday_name(self.date, self.week),
        }
    }

    /// The customary color.
    pub fn color(&self) -> Color {
        match self.observance {
            Observance::Temporal(t) => match t {
                Temporal::AshWednesday => Color::Purple,
                Temporal::PalmSunday | Temporal::MaundyThursday | Temporal::Pentecost => Color::Red,
                Temporal::GoodFriday | Temporal::HolySaturday => Color::Black,
                _ => Color::White,
            },
            Observance::HolyDay { feast, .. } => feast.color(),
            Observance::Sunday | Observance::Weekday => match self.week {
                Week::Advent(_) => Color::Blue,
                Week::Christmas | Week::Epiphany => Color::White,
                Week::AfterEpiphany(1) | Week::LastEpiphany if self.date.is_sunday() => {
                    Color::White
                }
                Week::AfterEpiphany(_) | Week::LastEpiphany => Color::Green,
                Week::AshWednesday | Week::Lent(_) => Color::Purple,
                Week::HolyWeek => Color::Red,
                Week::EasterWeek | Week::Easter(_) | Week::TrinitySunday => Color::White,
                Week::Pentecost => Color::Red,
                Week::Proper(_) => Color::Green,
            },
        }
    }

    /// The psalms and lessons appointed in the office lectionary.
    pub fn appointed(&self) -> Appointed {
        self.appointed_in(self.year)
    }

    /// The psalms and lessons appointed in the given year of the office
    /// lectionary: the other year's give a second Old Testament reading for
    /// Evening Prayer (BCP p. 934).
    pub fn appointed_in(&self, year: LectionaryYear) -> Appointed {
        lectionary::appointed(self, year)
    }
}

/// The date of Easter Day in `year`: the first Sunday after the full moon
/// on or after March 21 (BCP pp. 880–885), by the Gregorian computus.
pub fn easter(year: i32) -> Date {
    // The anonymous Gregorian algorithm (Meeus, Astronomical Algorithms).
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    // In range by construction: March 22 to April 25.
    Date::ymd(year, month as u8, day as u8)
}

/// The First Sunday of Advent in `year`: the fourth Sunday before Christmas Day.
fn advent1(year: i32) -> Date {
    Date::ymd(year, 12, 24).sunday_on_or_before().add_days(-21)
}

const ORDINALS: [&str; 29] = [
    "First",
    "Second",
    "Third",
    "Fourth",
    "Fifth",
    "Sixth",
    "Seventh",
    "Eighth",
    "Ninth",
    "Tenth",
    "Eleventh",
    "Twelfth",
    "Thirteenth",
    "Fourteenth",
    "Fifteenth",
    "Sixteenth",
    "Seventeenth",
    "Eighteenth",
    "Nineteenth",
    "Twentieth",
    "Twenty-First",
    "Twenty-Second",
    "Twenty-Third",
    "Twenty-Fourth",
    "Twenty-Fifth",
    "Twenty-Sixth",
    "Twenty-Seventh",
    "Twenty-Eighth",
    "Twenty-Ninth",
];

fn ordinal(n: impl Into<i32>) -> &'static str {
    ORDINALS[(n.into() - 1) as usize]
}

/// The movable days of one church year, from the First Sunday of Advent.
struct ChurchYear {
    advent1: Date,
    christmas: Date,
    epiphany: Date,
    /// The First Sunday after the Epiphany.
    baptism: Date,
    last_epiphany: Date,
    ash_wednesday: Date,
    lent1: Date,
    palm_sunday: Date,
    easter: Date,
    pentecost: Date,
    trinity: Date,
    next_advent1: Date,
}

impl ChurchYear {
    fn containing(date: Date) -> ChurchYear {
        let year = date.year();
        if date >= advent1(year) {
            ChurchYear::from(year)
        } else {
            ChurchYear::from(year - 1)
        }
    }

    /// The church year beginning in Advent of `year`.
    fn from(year: i32) -> ChurchYear {
        let easter = easter(year + 1);
        let ash_wednesday = easter.add_days(-46);
        let epiphany = Date::ymd(year + 1, 1, 6);
        ChurchYear {
            advent1: advent1(year),
            christmas: Date::ymd(year, 12, 25),
            epiphany,
            baptism: epiphany.add_days(1).sunday_on_or_after(),
            last_epiphany: ash_wednesday.sunday_on_or_before(),
            ash_wednesday,
            lent1: easter.add_days(-42),
            palm_sunday: easter.add_days(-7),
            easter,
            pentecost: easter.add_days(49),
            trinity: easter.add_days(56),
            next_advent1: advent1(year + 1),
        }
    }

    fn season(&self, d: Date) -> Season {
        if d < self.christmas {
            Season::Advent
        } else if d < self.epiphany {
            Season::Christmas
        } else if d < self.ash_wednesday {
            Season::Epiphany
        } else if d < self.palm_sunday {
            Season::Lent
        } else if d < self.easter {
            Season::HolyWeek
        } else if d <= self.pentecost {
            Season::Easter
        } else {
            Season::AfterPentecost
        }
    }

    fn week(&self, d: Date) -> Week {
        let sunday = d.sunday_on_or_before();
        let nth = |start: Date| (sunday.days_since(start) / 7 + 1) as u8;
        if d < self.christmas {
            Week::Advent(nth(self.advent1))
        } else if d < self.epiphany {
            Week::Christmas
        } else if d < self.baptism {
            Week::Epiphany
        } else if d < self.ash_wednesday {
            if sunday == self.last_epiphany {
                Week::LastEpiphany
            } else {
                Week::AfterEpiphany(nth(self.baptism))
            }
        } else if d < self.lent1 {
            Week::AshWednesday
        } else if d < self.palm_sunday {
            Week::Lent(nth(self.lent1))
        } else if d < self.easter {
            Week::HolyWeek
        } else if d < self.easter.add_days(7) {
            Week::EasterWeek
        } else if d < self.pentecost {
            Week::Easter(nth(self.easter))
        } else if d == self.pentecost {
            Week::Pentecost
        } else if d < self.trinity {
            Week::Proper(self.closest_proper(self.pentecost))
        } else if d == self.trinity {
            Week::TrinitySunday
        } else if d < self.trinity.add_days(7) {
            Week::Proper(self.closest_proper(self.trinity))
        } else {
            Week::Proper(self.closest_proper(sunday))
        }
    }

    /// The Proper whose Sunday is closest to `d`: Proper 1 is the Sunday
    /// closest to May 11, and each after it a week later.
    fn closest_proper(&self, d: Date) -> u8 {
        let from_may11 = d.days_since(Date::ymd(self.easter.year(), 5, 11));
        ((from_may11 + 3).div_euclid(7) + 1) as u8
    }

    fn temporal(&self, d: Date) -> Option<Temporal> {
        let from_easter = d.days_since(self.easter);
        Some(match from_easter {
            -7 => Temporal::PalmSunday,
            -3 => Temporal::MaundyThursday,
            -2 => Temporal::GoodFriday,
            -1 => Temporal::HolySaturday,
            0 => Temporal::EasterDay,
            39 => Temporal::AscensionDay,
            49 => Temporal::Pentecost,
            56 => Temporal::TrinitySunday,
            _ if d == self.christmas => Temporal::ChristmasDay,
            _ if d == self.epiphany => Temporal::Epiphany,
            _ if d == self.ash_wednesday => Temporal::AshWednesday,
            _ => return None,
        })
    }

    /// A Sunday's name from its week, whatever it keeps.
    fn sunday_name(&self, d: Date, week: Week) -> String {
        match week {
            Week::Advent(n) => format!("The {} Sunday of Advent", ordinal(n)),
            Week::Christmas if d.month() == 12 => "The First Sunday after Christmas Day".into(),
            Week::Christmas => "The Second Sunday after Christmas Day".into(),
            Week::AfterEpiphany(1) => {
                "The First Sunday after the Epiphany: The Baptism of Our Lord Jesus Christ".into()
            }
            Week::AfterEpiphany(n) => format!("The {} Sunday after the Epiphany", ordinal(n)),
            Week::LastEpiphany => "The Last Sunday after the Epiphany".into(),
            Week::Lent(n) => format!("The {} Sunday in Lent", ordinal(n)),
            Week::Easter(7) => {
                "The Seventh Sunday of Easter: The Sunday after Ascension Day".into()
            }
            Week::Easter(n) => format!("The {} Sunday of Easter", ordinal(n)),
            Week::Proper(_) if d == self.next_advent1.add_days(-7) => {
                "The Last Sunday after Pentecost".into()
            }
            Week::Proper(_) => format!(
                "The {} Sunday after Pentecost",
                ordinal(d.days_since(self.pentecost) / 7)
            ),
            // Named days and the Epiphany itself, which are never `Observance::Sunday`.
            _ => self
                .temporal(d)
                .map_or_else(|| self.weekday_name(d, week), |t| t.name().to_owned()),
        }
    }

    fn weekday_name(&self, d: Date, week: Week) -> String {
        let wd = d.weekday().name();
        match week {
            Week::Advent(_) if d.month() == 12 && d.day() == 24 => "Christmas Eve".into(),
            Week::Advent(n) => format!("{wd} in the {} Week of Advent", ordinal(n)),
            Week::Christmas => format!(
                "The {} Day of Christmas",
                ordinal(d.days_since(self.christmas) + 1)
            ),
            Week::Epiphany => format!("{wd} after the Epiphany"),
            Week::AfterEpiphany(n) => format!("{wd} in the {} Week after the Epiphany", ordinal(n)),
            Week::LastEpiphany => format!("{wd} in the Last Week after the Epiphany"),
            Week::AshWednesday => format!("{wd} after Ash Wednesday"),
            Week::Lent(n) => format!("{wd} in the {} Week of Lent", ordinal(n)),
            Week::HolyWeek => format!("{wd} in Holy Week"),
            Week::EasterWeek => format!("{wd} in Easter Week"),
            Week::Easter(n) => format!("{wd} in the {} Week of Easter", ordinal(n)),
            Week::Pentecost | Week::TrinitySunday | Week::Proper(_) => {
                let sunday = d.sunday_on_or_before();
                let after = if sunday == self.pentecost {
                    "the Day of Pentecost".to_owned()
                } else if sunday == self.trinity {
                    "Trinity Sunday".to_owned()
                } else {
                    let name = self.sunday_name(sunday, self.week(sunday));
                    name.replacen("The ", "the ", 1)
                };
                format!("{wd} after {after}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Date {
        s.parse().unwrap()
    }

    #[test]
    fn easter_on_known_dates() {
        let table = [
            (2026, "2026-04-05"),
            (2027, "2027-03-28"),
            (2028, "2028-04-16"),
            (2029, "2029-04-01"),
            (2030, "2030-04-21"),
            (2031, "2031-04-13"),
            (2032, "2032-03-28"),
            (2033, "2033-04-17"),
            (2034, "2034-04-09"),
            (2035, "2035-03-25"),
            (2038, "2038-04-25"),
            (2285, "2285-03-22"),
        ];
        for (year, date) in table {
            assert_eq!(easter(year), d(date), "{year}");
        }
    }

    #[test]
    fn advent_begins_on_the_sunday_nearest_saint_andrew() {
        assert_eq!(advent1(2026), d("2026-11-29"));
        assert_eq!(advent1(2027), d("2027-11-28"));
        assert_eq!(advent1(2028), d("2028-12-03"));
        assert_eq!(advent1(2033), d("2033-11-27"));
    }

    #[test]
    fn year_one_begins_in_advent_2026() {
        assert_eq!(Day::of(d("2026-11-28")).year, LectionaryYear::Two);
        assert_eq!(Day::of(d("2026-11-29")).year, LectionaryYear::One);
        assert_eq!(Day::of(d("2027-11-28")).year, LectionaryYear::Two);
    }
}
