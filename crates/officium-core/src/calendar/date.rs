//! A civil date in the Gregorian calendar, with the little arithmetic the
//! church year needs.

use std::fmt;
use std::str::FromStr;

/// A day in the Gregorian calendar.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// Days since 1970-01-01.
    days: i32,
}

/// A day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Weekday {
    const ALL: [Weekday; 7] = [
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ];

    /// Its English name, as the lectionary writes it.
    pub fn name(self) -> &'static str {
        match self {
            Weekday::Sunday => "Sunday",
            Weekday::Monday => "Monday",
            Weekday::Tuesday => "Tuesday",
            Weekday::Wednesday => "Wednesday",
            Weekday::Thursday => "Thursday",
            Weekday::Friday => "Friday",
            Weekday::Saturday => "Saturday",
        }
    }
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl Date {
    /// The date, if it exists.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Date> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Date {
            days: days_from_civil(year, month, day),
        })
    }

    /// A date the caller knows exists.
    pub(crate) fn ymd(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).expect("a valid date")
    }

    pub fn year(self) -> i32 {
        civil_from_days(self.days).0
    }

    pub fn month(self) -> u8 {
        civil_from_days(self.days).1
    }

    pub fn day(self) -> u8 {
        civil_from_days(self.days).2
    }

    /// The month's English name.
    pub fn month_name(self) -> &'static str {
        MONTHS[usize::from(self.month() - 1)]
    }

    pub fn weekday(self) -> Weekday {
        // 1970-01-01 was a Thursday.
        Weekday::ALL[(self.days + 4).rem_euclid(7) as usize]
    }

    pub fn is_sunday(self) -> bool {
        self.weekday() == Weekday::Sunday
    }

    /// The date `n` days later (earlier, for a negative `n`).
    pub fn add_days(self, n: i32) -> Date {
        Date {
            days: self.days + n,
        }
    }

    /// The days from `earlier` to this date.
    pub fn days_since(self, earlier: Date) -> i32 {
        self.days - earlier.days
    }

    /// This date if it's a Sunday, or the Sunday before it.
    pub fn sunday_on_or_before(self) -> Date {
        self.add_days(-((self.days + 4).rem_euclid(7)))
    }

    /// This date if it's a Sunday, or the Sunday after it.
    pub fn sunday_on_or_after(self) -> Date {
        self.add_days(-1).sunday_on_or_before().add_days(7)
    }
}

impl fmt::Display for Date {
    /// ISO 8601: `2026-12-28`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (y, m, d) = civil_from_days(self.days);
        write!(f, "{y:04}-{m:02}-{d:02}")
    }
}

impl fmt::Debug for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// A date that isn't `YYYY-MM-DD` or doesn't exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseDateError;

impl fmt::Display for ParseDateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a date in the form YYYY-MM-DD")
    }
}

impl std::error::Error for ParseDateError {}

impl FromStr for Date {
    type Err = ParseDateError;

    fn from_str(s: &str) -> Result<Date, ParseDateError> {
        let mut parts = s.splitn(3, '-');
        let mut next = || parts.next().ok_or(ParseDateError);
        let year = next()?.parse().map_err(|_| ParseDateError)?;
        let month = next()?.parse().map_err(|_| ParseDateError)?;
        let day = next()?.parse().map_err(|_| ParseDateError)?;
        Date::new(year, month, day).ok_or(ParseDateError)
    }
}

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

// Howard Hinnant's algorithms, http://howardhinnant.github.io/date_algorithms.html

fn days_from_civil(year: i32, month: u8, day: u8) -> i32 {
    let (m, d) = (i32::from(month), i32::from(day));
    let y = if m <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i32) -> (i32, u8, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i32::from(m <= 2);
    // Both are in range by construction.
    (y, m as u8, d as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        for days in -800_000..800_000 {
            let date = Date { days };
            let (y, m, d) = civil_from_days(days);
            assert_eq!(Date::new(y, m, d), Some(date));
        }
    }

    #[test]
    fn weekdays_and_sundays() {
        let d = Date::ymd(2026, 12, 28);
        assert_eq!(d.weekday(), Weekday::Monday);
        assert_eq!(d.sunday_on_or_before(), Date::ymd(2026, 12, 27));
        assert_eq!(d.sunday_on_or_after(), Date::ymd(2027, 1, 3));
        let sunday = Date::ymd(2026, 12, 27);
        assert_eq!(sunday.sunday_on_or_before(), sunday);
        assert_eq!(sunday.sunday_on_or_after(), sunday);
    }

    #[test]
    fn parses_and_prints() {
        assert_eq!("2026-12-28".parse(), Ok(Date::ymd(2026, 12, 28)));
        assert_eq!(Date::ymd(2026, 12, 28).to_string(), "2026-12-28");
        assert_eq!("2027-02-29".parse::<Date>(), Err(ParseDateError));
        assert_eq!("2028-02-29".parse(), Ok(Date::ymd(2028, 2, 29)));
        assert_eq!("2026-12".parse::<Date>(), Err(ParseDateError));
    }
}
