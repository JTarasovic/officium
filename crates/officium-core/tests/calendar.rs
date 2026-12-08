//! The calendar against fixtures written from the rules (BCP pp. 15–18,
//! 934–935), for every edge case 2026–2035 in the spike on #1, and checked
//! against lectionarypage.net and the printed lectionary pages.

use officium_core::calendar::{
    Appointed, Color, Date, Day, HolyDay, LectionaryYear, Lessons, Observance, Season, Week,
};

fn day(date: &str) -> Day {
    Day::of(date.parse().unwrap())
}

/// Where a Holy Day is kept: `(date, title, transferred)`.
type Fixture = (&'static str, &'static str, bool);

fn check(fixtures: &[Fixture]) {
    for &(date, title, transferred) in fixtures {
        let day = day(date);
        assert_eq!(day.title(), title, "{date}");
        assert_eq!(day.is_transferred(), transferred, "{date}: transferred");
    }
}

#[test]
fn christmastide_2026() {
    // Saint John falls on the First Sunday after Christmas, so the break's
    // first two mornings are Saint John and the Holy Innocents.
    check(&[
        ("2026-12-24", "Christmas Eve", false),
        (
            "2026-12-25",
            "The Nativity of Our Lord Jesus Christ: Christmas Day",
            false,
        ),
        ("2026-12-26", "Saint Stephen, Deacon and Martyr", false),
        ("2026-12-27", "The First Sunday after Christmas Day", false),
        ("2026-12-28", "Saint John, Apostle and Evangelist", true),
        ("2026-12-29", "The Holy Innocents", true),
        ("2026-12-30", "The Sixth Day of Christmas", false),
        ("2026-12-31", "The Seventh Day of Christmas", false),
        (
            "2027-01-01",
            "The Holy Name of Our Lord Jesus Christ",
            false,
        ),
        ("2027-01-02", "The Ninth Day of Christmas", false),
        ("2027-01-03", "The Second Sunday after Christmas Day", false),
        ("2027-01-05", "The Twelfth Day of Christmas", false),
        (
            "2027-01-06",
            "The Epiphany, or the Manifestation of Christ to the Gentiles",
            false,
        ),
        ("2027-01-07", "Thursday after the Epiphany", false),
        (
            "2027-01-10",
            "The First Sunday after the Epiphany: The Baptism of Our Lord Jesus Christ",
            false,
        ),
    ]);

    let john = day("2026-12-28");
    assert_eq!(
        john.observance,
        Observance::HolyDay {
            feast: HolyDay::StJohn,
            appointed: "2026-12-27".parse().unwrap()
        }
    );
    assert_eq!(john.season, Season::Christmas);
    assert_eq!(john.year, LectionaryYear::One);
    assert_eq!(john.color(), Color::White);
    assert_eq!(day("2026-12-29").color(), Color::Red);
    assert_eq!(day("2026-12-27").observance, Observance::Sunday);
    assert_eq!(day("2026-12-27").may_keep, None);
}

#[test]
fn christmastide_2026_readings() {
    // BCP p. 996: Saint John.
    let a = day("2026-12-28").appointed();
    assert_eq!(a.morning_psalms.appointed, ["97", "98"]);
    assert_eq!(a.evening_psalms.appointed, ["145"]);
    let Lessons::ForEachOffice { morning, evening } = &a.lessons else {
        panic!("a Holy Day's lessons are by office")
    };
    assert_eq!(cite(&morning.first), "Prov 8:22–30");
    assert_eq!(cite(&morning.second), "John 13:20–35");
    assert_eq!(cite(&evening.first), "Isa 44:1–8");
    assert_eq!(cite(&evening.second), "1 John 5:1–12");

    // BCP p. 996: the Holy Innocents, kept a day late.
    let a = day("2026-12-29").appointed();
    assert_eq!(a.morning_psalms.appointed, ["2", "26"]);
    let Lessons::ForEachOffice { morning, .. } = &a.lessons else {
        panic!()
    };
    assert_eq!(cite(&morning.first), "Isa 49:13–23");
    assert_eq!(cite(&morning.second), "Matt 18:1–14");

    // BCP p. 940, where the tables had John 6:35–41.
    let a = day("2027-01-02").appointed();
    let Lessons::ForTheDay(r) = &a.lessons else {
        panic!()
    };
    assert_eq!(cite(&r.gospel), "John 6:35–42, 48–51");
}

fn cite(lesson: &Option<officium_core::calendar::Lesson>) -> &str {
    &lesson.as_ref().expect("a lesson").citation
}

#[test]
fn holy_week_and_easter_week_send_feasts_after_the_second_sunday_of_easter() {
    check(&[
        // The Annunciation on Maundy Thursday.
        ("2027-03-25", "Maundy Thursday", false),
        (
            "2027-04-05",
            "The Annunciation of Our Lord Jesus Christ to the Blessed Virgin Mary",
            true,
        ),
        (
            "2032-04-05",
            "The Annunciation of Our Lord Jesus Christ to the Blessed Virgin Mary",
            true,
        ),
        // On Palm Sunday.
        (
            "2029-03-25",
            "The Sunday of the Passion: Palm Sunday",
            false,
        ),
        (
            "2029-04-09",
            "The Annunciation of Our Lord Jesus Christ to the Blessed Virgin Mary",
            true,
        ),
        // Saint Mark in Easter Week.
        ("2030-04-25", "Thursday in Easter Week", false),
        ("2030-04-29", "Saint Mark the Evangelist", true),
        // Two in one year, in the order of their dates: Saint Joseph on the
        // Monday in Holy Week, the Annunciation on Easter Day.
        ("2035-03-19", "Monday in Holy Week", false),
        (
            "2035-03-25",
            "The Sunday of the Resurrection, or Easter Day",
            false,
        ),
        ("2035-04-02", "Saint Joseph", true),
        (
            "2035-04-03",
            "The Annunciation of Our Lord Jesus Christ to the Blessed Virgin Mary",
            true,
        ),
    ]);
}

#[test]
fn feasts_that_take_a_sunday() {
    check(&[
        (
            "2034-01-01",
            "The Holy Name of Our Lord Jesus Christ",
            false,
        ),
        (
            "2031-02-02",
            "The Presentation of Our Lord Jesus Christ in the Temple",
            false,
        ),
        (
            "2028-08-06",
            "The Transfiguration of Our Lord Jesus Christ",
            false,
        ),
        (
            "2034-08-06",
            "The Transfiguration of Our Lord Jesus Christ",
            false,
        ),
        (
            "2030-01-06",
            "The Epiphany, or the Manifestation of Christ to the Gentiles",
            false,
        ),
        ("2026-11-01", "All Saints' Day", false),
        (
            "2033-12-25",
            "The Nativity of Our Lord Jesus Christ: Christmas Day",
            false,
        ),
    ]);
    // Christmas on a Sunday leaves the season no Sunday after Christmas:
    // the next is the Holy Name, and none falls January 2 to 5.
    let mut date: Date = "2033-12-25".parse().unwrap();
    while date < "2034-01-06".parse().unwrap() {
        assert_ne!(Day::of(date).observance, Observance::Sunday, "{date}");
        date = date.add_days(1);
    }
}

#[test]
fn a_feast_on_a_sunday_of_advent_lent_or_easter_moves_to_the_next_open_day() {
    check(&[
        ("2031-11-30", "The First Sunday of Advent", false),
        ("2031-12-01", "Saint Andrew the Apostle", true),
        ("2031-12-21", "The Fourth Sunday of Advent", false),
        ("2031-12-22", "Saint Thomas the Apostle", true),
        ("2028-03-19", "The Third Sunday in Lent", false),
        ("2028-03-20", "Saint Joseph", true),
        ("2034-03-20", "Saint Joseph", true),
        ("2027-04-25", "The Fifth Sunday of Easter", false),
        ("2027-04-26", "Saint Mark the Evangelist", true),
        ("2032-04-26", "Saint Mark the Evangelist", true),
        ("2033-05-01", "The Third Sunday of Easter", false),
        ("2033-05-02", "Saint Philip and Saint James, Apostles", true),
        (
            "2026-05-31",
            "The First Sunday after Pentecost: Trinity Sunday",
            false,
        ),
        (
            "2026-06-01",
            "The Visitation of the Blessed Virgin Mary",
            true,
        ),
        (
            "2028-06-11",
            "The First Sunday after Pentecost: Trinity Sunday",
            false,
        ),
        ("2028-06-12", "Saint Barnabas the Apostle", true),
    ]);
    // And those Sundays may not keep it instead.
    for date in ["2031-11-30", "2028-03-19", "2027-04-25", "2026-05-31"] {
        assert_eq!(day(date).may_keep, None, "{date}");
    }
}

#[test]
fn the_christmas_cascade() {
    check(&[
        // Saint Stephen on the First Sunday after Christmas.
        ("2027-12-26", "The First Sunday after Christmas Day", false),
        ("2027-12-27", "Saint Stephen, Deacon and Martyr", true),
        ("2027-12-28", "Saint John, Apostle and Evangelist", true),
        ("2027-12-29", "The Holy Innocents", true),
        ("2027-12-30", "The Sixth Day of Christmas", false),
        ("2032-12-27", "Saint Stephen, Deacon and Martyr", true),
        ("2032-12-29", "The Holy Innocents", true),
        // The Holy Innocents on it.
        ("2031-12-27", "Saint John, Apostle and Evangelist", false),
        ("2031-12-28", "The First Sunday after Christmas Day", false),
        ("2031-12-29", "The Holy Innocents", true),
    ]);
}

#[test]
fn a_feast_on_an_ordinary_sunday_moves_to_monday_and_may_be_kept_on_the_sunday() {
    let cases = [
        (
            "2026-10-18",
            "The Twenty-First Sunday after Pentecost",
            HolyDay::StLuke,
        ),
        (
            "2027-07-04",
            "The Seventh Sunday after Pentecost",
            HolyDay::IndependenceDay,
        ),
        (
            "2027-07-25",
            "The Tenth Sunday after Pentecost",
            HolyDay::StJames,
        ),
        (
            "2026-01-18",
            "The Second Sunday after the Epiphany",
            HolyDay::ConfessionOfStPeter,
        ),
    ];
    for (sunday, title, feast) in cases {
        let sunday = day(sunday);
        assert_eq!(sunday.title(), title);
        assert_eq!(sunday.may_keep, Some(feast), "{}", sunday.date);
        let monday = Day::of(sunday.date.add_days(1));
        assert_eq!(monday.title(), feast.name());
        assert!(monday.is_transferred());
    }
}

#[test]
fn all_saints_sunday() {
    assert_eq!(day("2031-11-01").title(), "All Saints' Day");
    assert_eq!(day("2031-11-02").may_keep, Some(HolyDay::AllSaints));
    assert_eq!(day("2025-11-02").may_keep, Some(HolyDay::AllSaints));
    // Kept on a Sunday, it isn't offered again the next.
    assert_eq!(day("2026-11-08").may_keep, None);
}

#[test]
fn ash_wednesday_comes_before_any_fixed_feast() {
    // No case in 2026–2035: find one.
    let year = (1900..2300)
        .find(|&y| {
            Day::of(Date::new(y, 2, 24).unwrap()).title()
                == "The First Day of Lent, or Ash Wednesday"
        })
        .expect("a year with Ash Wednesday on February 24");
    let thursday = Day::of(Date::new(year, 2, 25).unwrap());
    assert_eq!(thursday.title(), "Saint Matthias the Apostle", "{year}");
    assert!(thursday.is_transferred());
    // Saint Matthias stays on February 24 in a leap year.
    assert_eq!(day("2028-02-24").title(), "Saint Matthias the Apostle");
}

#[test]
fn christmas_eve_on_the_fourth_sunday_of_advent() {
    for date in ["2028-12-24", "2034-12-24"] {
        let d = day(date);
        assert_eq!(d.title(), "The Fourth Sunday of Advent");
        // The Sunday's morning (BCP p. 938), Christmas Eve's evening.
        let a = d.appointed();
        assert_eq!(a.morning_psalms.appointed, ["24", "29"]);
        assert_eq!(a.evening_psalms.appointed, ["89:1–29"]);
        let Lessons::ForEachOffice { evening, .. } = &a.lessons else {
            panic!("{date}")
        };
        assert_eq!(cite(&evening.first), "Isa 59:15b–21");
    }
}

#[test]
fn the_second_sunday_after_christmas_falls_january_2_to_5() {
    assert_eq!(
        day("2028-01-02").title(),
        "The Second Sunday after Christmas Day"
    );
    // In 2029 the Sunday is January 7, the First after the Epiphany.
    assert_eq!(
        day("2029-01-07").title(),
        "The First Sunday after the Epiphany: The Baptism of Our Lord Jesus Christ"
    );
}

#[test]
fn the_length_of_the_season_after_the_epiphany() {
    // Shortest: four weeks, then the Last.
    assert_eq!(day("2035-01-28").week, Week::AfterEpiphany(4));
    assert_eq!(day("2035-02-04").week, Week::LastEpiphany);
    assert_eq!(day("2035-02-06").week, Week::LastEpiphany);
    assert_eq!(day("2035-02-08").week, Week::AshWednesday);
    // Longest in the decade: seven weeks, then the Last.
    assert_eq!(day("2030-02-24").week, Week::AfterEpiphany(7));
    assert_eq!(
        day("2030-03-03").title(),
        "The Last Sunday after the Epiphany"
    );
}

#[test]
fn the_weekdays_after_pentecost_and_trinity_sunday() {
    // The Proper closest to the Sunday's date (BCP p. 934).
    assert_eq!(day("2030-06-10").week, Week::Proper(5));
    assert_eq!(day("2030-06-17").week, Week::Proper(6));
    assert_eq!(day("2035-05-14").week, Week::Proper(1));
    assert_eq!(day("2035-05-21").week, Week::Proper(2));
    assert_eq!(
        day("2030-06-10").title(),
        "Monday after the Day of Pentecost"
    );
    assert_eq!(day("2030-06-17").title(), "Monday after Trinity Sunday");
}

#[test]
fn year_one_and_two_turn_at_advent() {
    assert_eq!(day("2026-11-28").year, LectionaryYear::Two);
    assert_eq!(day("2026-11-29").year, LectionaryYear::One);
    assert_eq!(day("2027-11-27").year, LectionaryYear::One);
    assert_eq!(day("2027-11-28").year, LectionaryYear::Two);
}

#[test]
fn the_eve_of_a_holy_day() {
    // The Eve of All Saints on a Saturday (BCP p. 1000).
    let a: Appointed = day("2026-10-31").appointed();
    assert_eq!(a.evening_psalms.appointed, ["34"]);
    // A Saturday note: Psalms 23 and 27 on the evening of December 29.
    let a = day("2029-12-29").appointed();
    assert_eq!(a.evening_psalms.appointed, ["23", "27"]);
}

#[test]
fn psalms_with_an_alternative() {
    // "[83] or 146, 147" on the Thursday of the fifth week after the
    // Epiphany (BCP p. 946).
    let d = day("2030-02-14");
    assert_eq!(d.week, Week::AfterEpiphany(5));
    let a = d.appointed_in(LectionaryYear::One);
    assert_eq!(a.morning_psalms.appointed, ["[83]"]);
    assert_eq!(a.morning_psalms.or, ["146", "147"]);
    assert!(a.evening_psalms.or.is_empty());
}
