//! Typesets Morning Prayer, Rite Two, for each day from FROM to TO, as
//! Letter PDFs with a PNG of each page:
//! `cargo run --release -p officium-core --example morning_prayer -- 2026-12-28 2027-01-01 <out-dir>`
//!
//! With `--rite-one`, Morning Prayer, Rite One; with `--evening`, Evening
//! Prayer (Rite One with `--rite-one` too); with `--noonday`, Noonday; with
//! `--compline`, Compline; with `--eucharist`, the Holy Eucharist, Rite Two
//! (Rite One with `--rite-one` too), a priest celebrating, with readings
//! typed in; with `--burial`, the Burial of the Dead, Rite Two (Rite One with
//! `--rite-one`), for a woman, with the Eucharist; with `--marriage`, the
//! Celebration and Blessing of a Marriage, with the Eucharist; with
//! `--civil-marriage`, the Blessing of a Civil Marriage, with the Eucharist;
//! with `--baptism`, Holy Baptism, of an infant, with the Eucharist.
//!
//! With an API.bible key kept (`--example api-key`), the lessons are the
//! Bible's chosen in the app's settings (the CEV to start with), and their FUMS tokens are reported for each PDF written.

use std::sync::Arc;

use officium_core::bible::api::{ApiBible, Fums, Http};
use officium_core::bible::{Chain, Rv};
use officium_core::calendar::Date;
use officium_core::order::Kind;
use officium_core::settings::Settings;
use officium_core::{Typeset, sample};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |f: &str| args.iter().any(|a| a == f);
    let kind = if flag("--baptism") {
        Kind::Baptism
    } else if flag("--marriage") {
        Kind::Marriage
    } else if flag("--civil-marriage") {
        Kind::CivilMarriage
    } else if flag("--burial") && flag("--rite-one") {
        Kind::BurialRiteOne
    } else if flag("--burial") {
        Kind::BurialRiteTwo
    } else if flag("--eucharist") && flag("--rite-one") {
        Kind::EucharistRiteOne
    } else if flag("--evening") && flag("--rite-one") {
        Kind::EveningPrayerRiteOne
    } else if flag("--rite-one") {
        Kind::MorningPrayerRiteOne
    } else if flag("--evening") {
        Kind::EveningPrayer
    } else if flag("--noonday") {
        Kind::Noonday
    } else if flag("--compline") {
        Kind::Compline
    } else if flag("--eucharist") {
        Kind::EucharistRiteTwo
    } else {
        Kind::MorningPrayer
    };
    let args: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let [from, to, out] = &args[..] else {
        return Err(
            "usage: morning_prayer FROM TO OUT-DIR [--rite-one] [--evening | --noonday | --compline | --eucharist | --burial | --marriage | --baptism]".into(),
        );
    };
    let (from, to): (Date, Date) = (from.parse()?, to.parse()?);
    let out = std::path::PathBuf::from(out);
    std::fs::create_dir_all(&out)?;

    let settings = Settings::user().ok_or("no config folder")?;
    let (bibles, fums) = match settings.api_key()? {
        Some(key) => {
            let bible = settings.bible();
            println!("lessons: the {}, then the RV", bible.abbrev);
            let fums = Fums::new(&settings.device_id()?, Arc::new(Http::new()));
            let chain = Chain::new(vec![
                Arc::new(ApiBible::with_key(&bible, &key)),
                Arc::new(Rv),
            ]);
            (chain, Some(fums))
        }
        None => (Chain::default(), None),
    };

    let mut date = from;
    while date <= to {
        let (service, tokens) = sample::office_from(kind, date, "letter", bibles.clone());
        let doc = Typeset::office(&service)?;
        std::fs::write(out.join(format!("{date}.pdf")), doc.pdf()?)?;
        if let Some(f) = &fums
            && let Err(e) = f.report(&tokens)
        {
            println!("{date}: FUMS not reported: {e}");
        }
        for i in 0..doc.page_count() {
            std::fs::write(
                out.join(format!("{date}-{}.png", i + 1)),
                doc.png(i, 1.0).ok_or("a page")?,
            )?;
        }
        println!("{date}: {} pages", doc.page_count());
        date = date.add_days(1);
    }
    Ok(())
}
