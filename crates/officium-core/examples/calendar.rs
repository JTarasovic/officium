//! Prints the church year between two dates, with the office's psalms and
//! lessons: `cargo run -p officium-core --example calendar -- 2026-12-24 2027-01-13`.
//!
//! With `--tsv`, one line a day (date, title, transferred, may keep), for
//! checking against other calendars.

use officium_core::calendar::{Date, Day, Lessons, Psalms, Readings};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tsv = args.iter().any(|a| a == "--tsv");
    let dates: Vec<Date> = args
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(|a| a.parse().unwrap_or_else(|e| panic!("{a}: {e}")))
        .collect();
    let (from, to) = match dates[..] {
        [from] => (from, from),
        [from, to] => (from, to),
        _ => panic!("usage: calendar FROM [TO] [--tsv]"),
    };

    let mut date = from;
    while date <= to {
        let day = Day::of(date);
        if tsv {
            println!(
                "{date}\t{}\t{}\t{}",
                day.title(),
                if day.is_transferred() {
                    "transferred"
                } else {
                    ""
                },
                day.may_keep.map_or("", |f| f.name()),
            );
        } else {
            print(&day);
        }
        date = date.add_days(1);
    }
}

fn print(day: &Day) {
    let transferred = if day.is_transferred() {
        " (transferred)"
    } else {
        ""
    };
    println!(
        "{} {}: {}{transferred}",
        day.date.weekday().name(),
        day.date,
        day.title()
    );
    println!(
        "  {:?}, {:?}, {:?}, Year {:?}",
        day.season,
        day.week,
        day.color(),
        day.year
    );
    if let Some(feast) = day.may_keep {
        println!("  or: {}", feast.name());
    }
    let a = day.appointed();
    println!(
        "  Psalms: {} | {}",
        psalms(&a.morning_psalms),
        psalms(&a.evening_psalms)
    );
    match &a.lessons {
        Lessons::ForTheDay(r) => println!("  Lessons: {}", readings(r)),
        Lessons::ForEachOffice { morning, evening } => {
            println!("  Morning: {}", readings(morning));
            println!("  Evening: {}", readings(evening));
        }
    }
}

fn psalms(p: &Psalms) -> String {
    let appointed = p.appointed.join(", ");
    if p.or.is_empty() {
        appointed
    } else {
        format!("{appointed} or {}", p.or.join(", "))
    }
}

fn readings(r: &Readings) -> String {
    [&r.first, &r.second, &r.gospel]
        .into_iter()
        .flatten()
        .map(|l| match &l.or {
            Some(or) => format!("{} or {or}", l.citation),
            None => l.citation.clone(),
        })
        .collect::<Vec<_>>()
        .join("; ")
}
