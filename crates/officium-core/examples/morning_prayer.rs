//! Typesets Morning Prayer, Rite Two, for each day from FROM to TO, as
//! Letter PDFs with a PNG of each page:
//! `cargo run --release -p officium-core --example morning_prayer -- 2026-12-28 2027-01-01 <out-dir>`

use officium_core::calendar::Date;
use officium_core::{Typeset, sample};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [from, to, out] = &args[..] else {
        return Err("usage: morning_prayer FROM TO OUT-DIR".into());
    };
    let (from, to): (Date, Date) = (from.parse()?, to.parse()?);
    let out = std::path::PathBuf::from(out);
    std::fs::create_dir_all(&out)?;
    let mut date = from;
    while date <= to {
        let doc = Typeset::office(&sample::morning_prayer(date, "letter"))?;
        std::fs::write(out.join(format!("{date}.pdf")), doc.pdf()?)?;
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
