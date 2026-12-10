//! Checks a parish's own services (docs/services.md) as officium reads them,
//! for whoever writes one without the app open, an AI among them
//! (docs/agent-instructions.md):
//!
//! `officium-check [--date YYYY-MM-DD] <file.kdl or folder>...`
//!
//! Each template is read, then built for the day (today, unless `--date`
//! says), a priest officiating, with its choices as the day gives them. A
//! mistake is printed as the app reports it, with its line and column; a
//! template that builds is printed with what it holds: its choices, the
//! people it names, the places for hymns, readings and the sermon, and
//! what it's owed. The exit status is 1 if any template has a mistake, 2 if
//! the arguments are wrong.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use officium_core::bible::Chain;
use officium_core::calendar::Date;
use officium_core::order::{Order, Which};
use officium_core::parish::{self, Parish};
use officium_core::service::Service;

const USAGE: &str = "usage: officium-check [--date YYYY-MM-DD] <file.kdl or folder>...";

fn main() -> ExitCode {
    let mut date = None;
    let mut paths = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!(
                    "{USAGE}\n\nChecks a parish's own services as officium reads them (docs/services.md)."
                );
                return ExitCode::SUCCESS;
            }
            "--date" => match args.next().map(|d| d.parse::<Date>()) {
                Some(Ok(d)) => date = Some(d),
                _ => {
                    eprintln!("--date takes a date, as 2027-02-10\n{USAGE}");
                    return ExitCode::from(2);
                }
            },
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    if paths.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let date = date.unwrap_or_else(today);

    let mut wrong = false;
    for path in &paths {
        let read: Vec<(PathBuf, Result<Parish, String>)> = if path.is_dir() {
            let listed = parish::list(path);
            if listed.is_empty() {
                eprintln!("{}: no templates (*.kdl) in it", path.display());
                wrong = true;
            }
            listed.into_iter().map(|l| (l.path, l.read)).collect()
        } else {
            vec![(path.clone(), Parish::read(path))]
        };
        for (path, read) in read {
            match read {
                Ok(p) => println!("{}", report(&path, &build(p, date))),
                Err(e) => {
                    println!("{e}");
                    wrong = true;
                }
            }
        }
    }
    if wrong {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn today() -> Date {
    use chrono::Datelike;
    let now = chrono::Local::now().date_naive();
    Date::new(now.year(), now.month() as u8, now.day() as u8).expect("today is a date")
}

fn build(parish: Parish, date: Date) -> Service {
    let mut order = Order::new(date, "priest");
    order.which = Which::Parish(parish);
    order.service(Chain::citations_only())
}

/// What a template that builds holds, a line each.
fn report(path: &Path, s: &Service) -> String {
    let file = path.file_name().map_or_else(
        || path.display().to_string(),
        |f| f.to_string_lossy().into_owned(),
    );
    let mut out = vec![format!("{file}: ok: {}", s.title)];
    for c in &s.choices {
        let options: Vec<&str> = c.options.iter().map(|(id, _)| id.as_str()).collect();
        out.push(format!(
            "  choice {} ({}): {}; the day gives {}",
            c.name,
            c.label,
            options.join(", "),
            c.default
        ));
    }
    for p in &s.people {
        out.push(format!("  person {} ({})", p.name, p.label));
    }
    for (name, label) in &s.hymns {
        out.push(format!("  hymn {name} ({label})"));
    }
    for r in &s.readings {
        out.push(format!("  reading {}", r.name()));
    }
    if s.sermon {
        out.push("  sermon".into());
    }
    for a in s.acknowledgments() {
        out.push(format!("  owed: {a}"));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_reports_what_it_holds_or_where_its_mistake_is() {
        let dir = std::env::temp_dir().join(format!("officium-check-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let good = dir.join("made-up.kdl");
        std::fs::write(
            &good,
            "title \"A Made-up Service\"\nsource \"The parish's own.\"\nchoose ending label=\"The ending\" {\n    option short\n    option long\n}\nhymn opening label=\"At the opening\"\nreading first\nsermon\n",
        )
        .unwrap();
        let s = build(
            Parish::read(&good).unwrap(),
            Date::new(2027, 2, 10).unwrap(),
        );
        assert_eq!(
            report(&good, &s),
            "made-up.kdl: ok: A Made-up Service\n  choice ending (The ending): short, long; the day gives short\n  hymn opening (At the opening)\n  reading first\n  sermon\n  owed: The parish's own."
        );

        let bad = dir.join("bad.kdl");
        std::fs::write(&bad, "title \"Bad\"\nrubric \"x\" when=lenten\n").unwrap();
        let e = Parish::read(&bad).unwrap_err();
        assert!(e.starts_with("bad.kdl, line 2, column"), "{e}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
