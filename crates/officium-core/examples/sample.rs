//! Writes the sample office as PDFs, PNG previews and Word documents, with
//! timings:
//! `cargo run --release -p officium-core --example sample -- <out-dir>`

use std::time::Instant;

use officium_core::{Typeset, docx, sample};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::path::PathBuf::from(std::env::args().nth(1).ok_or("usage: sample <out-dir>")?);
    std::fs::create_dir_all(&out)?;

    for paper in ["letter", "half-letter"] {
        let t = Instant::now();
        let doc = Typeset::office(&sample::service(paper))?;
        let layout = t.elapsed();
        let t = Instant::now();
        std::fs::write(out.join(format!("{paper}.pdf")), doc.pdf()?)?;
        let pdf = t.elapsed();
        let t = Instant::now();
        for i in 0..doc.page_count() {
            std::fs::write(
                out.join(format!("{paper}-{}.png", i + 1)),
                doc.png(i, 1.5).unwrap(),
            )?;
        }
        let png = t.elapsed();
        let t = Instant::now();
        std::fs::write(
            out.join(format!("{paper}.docx")),
            docx(&sample::service(paper))?,
        )?;
        let word = t.elapsed();
        println!(
            "{paper}: {} pages; layout {layout:?}, PDF {pdf:?}, PNGs {png:?}, DOCX {word:?}",
            doc.page_count()
        );

        if paper == "half-letter" {
            let t = Instant::now();
            let booklet = doc.booklet();
            std::fs::write(out.join("booklet.pdf"), booklet.pdf()?)?;
            for i in 0..booklet.page_count() {
                std::fs::write(
                    out.join(format!("booklet-{}.png", i + 1)),
                    booklet.png(i, 1.0).unwrap(),
                )?;
            }
            println!(
                "booklet: {} sheet sides; {:?}",
                booklet.page_count(),
                t.elapsed()
            );
        }
    }
    // A long office: the sample's blocks six times over, as a stand-in for a
    // full service with its lessons; the preview redraws this on each change.
    let mut long = sample::service("half-letter");
    let blocks = long["blocks"].as_array().unwrap().clone();
    long["blocks"] = blocks
        .iter()
        .cycle()
        .take(blocks.len() * 6)
        .cloned()
        .collect();
    let t = Instant::now();
    let doc = Typeset::office(&long)?;
    let layout = t.elapsed();
    let t = Instant::now();
    for i in 0..doc.page_count() {
        doc.render(i, 1.5).unwrap();
    }
    println!(
        "long: {} pages; layout {layout:?}, render all {:?}",
        doc.page_count(),
        t.elapsed()
    );
    let t = Instant::now();
    let pdf = doc.booklet().pdf()?;
    println!(
        "long booklet PDF: {} KB in {:?}",
        pdf.len() / 1024,
        t.elapsed()
    );
    Ok(())
}
