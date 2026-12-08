//! `cargo xtask import rv`: eBible's Revised Version, as USFM, into
//! `data/bible/rv/`, cut down to the text and its paragraphs: no Strong's
//! numbers, notes, cross references, headings or introductions.

use std::io::Read as _;
use std::path::PathBuf;

use crate::fetch;

const RV: &str = "https://ebible.org/Scriptures/eng-rv_usfm.zip";

pub fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../officium-core/data/bible/rv")
}

pub fn import(force: bool) -> Result<(), String> {
    let dir = data_dir();
    if dir.exists() && !force {
        return Err(format!("{} exists: --force to replace it", dir.display()));
    }
    let zip = fetch::download(RV, "eng-rv_usfm.zip")?;
    let file = std::fs::File::open(&zip).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut books = 0;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().map_err(|e| e.to_string())?.into_owned();
        if !name.ends_with(".usfm") {
            continue;
        }
        let mut src = String::new();
        entry
            .read_to_string(&mut src)
            .map_err(|e| format!("{name}: {e}"))?;
        let text = clean(&src);
        let code = text
            .lines()
            .find_map(|l| l.strip_prefix("\\id "))
            .and_then(|l| l.split_whitespace().next())
            .ok_or_else(|| format!("{name}: no \\id"))?
            .to_owned();
        std::fs::write(dir.join(format!("{code}.usfm")), text).map_err(|e| e.to_string())?;
        books += 1;
    }
    eprintln!("wrote {books} books to {}", dir.display());
    Ok(())
}

/// The markers kept, each at the start of a line: the book, its chapters
/// and verses, and how the text is set out.
const KEPT: &[&str] = &["id", "h", "c", "v", "p", "m", "nb", "q1", "q2", "b"];

/// Character styles whose markers go and whose text stays: words supplied
/// in translation, which the RV prints in italics; Selah; a book's name.
const UNWRAPPED: &[&str] = &["add", "it", "bk", "qs"];

/// The text, cut down to `KEPT`.
fn clean(src: &str) -> String {
    let src = src.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut out = String::new();
    for line in inline(&src).lines() {
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        let Some(rest) = line.strip_prefix('\\') else {
            if !line.is_empty() {
                // Text that runs on from the line before.
                out.push(' ');
                out.push_str(&line);
            }
            continue;
        };
        let marker = rest.split(' ').next().unwrap_or_default();
        if KEPT.contains(&marker) {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&line);
        }
    }
    out.push('\n');
    out
}

/// Notes and cross references taken out; Strong's numbers and the
/// `UNWRAPPED` styles taken off their words.
fn inline(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(i) = rest.find('\\') {
        out.push_str(&rest[..i]);
        rest = &rest[i + 1..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '+'))
            .unwrap_or(rest.len());
        let (name, after) = rest.split_at(end);
        let closing = after.starts_with('*');
        let name = name.trim_start_matches('+');
        match name {
            // A note or a cross reference: to its end.
            "f" | "x" if !closing => {
                let close = format!("\\{name}*");
                let j = after.find(&close).map_or(after.len(), |j| j + close.len());
                rest = &after[j..];
            }
            // A word: its text, up to its attributes.
            "w" if !closing => {
                let after = after.strip_prefix(' ').unwrap_or(after);
                let j = ["\\w*", "\\+w*"]
                    .iter()
                    .filter_map(|c| after.find(c))
                    .min()
                    .unwrap_or(after.len());
                let word = &after[..j];
                out.push_str(word.split('|').next().unwrap_or_default());
                rest = &after[j..];
                rest = rest
                    .strip_prefix("\\w*")
                    .or_else(|| rest.strip_prefix("\\+w*"))
                    .unwrap_or(rest);
            }
            n if UNWRAPPED.contains(&n) => {
                rest = if closing {
                    &after[1..]
                } else {
                    after.strip_prefix(' ').unwrap_or(after)
                };
            }
            _ => {
                out.push('\\');
                out.push_str(&rest[..end]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans() {
        let src = "\\id ISA\n\\h Isaiah\n\\toc1 THE BOOK\n\\mt1 ISAIAH.\n\\c 1  \n\\p\n\\v 1 \\w The|strong=\"H5921\"\\w* \\w ox|strong=\"H7794\"\\w*’s crib: \\add but \\add*\\w Israel|strong=\"H3478\"\\w*\\f + \\fr 1:1 \\ft Or, \\fqa this\\f*.  \n\\q1\n\\v 2 Hear. \\qs \\+w Selah|strong=\"H5542\"\\+w*\\qs*\n\\d A Psalm.\n";
        assert_eq!(
            clean(src),
            "\\id ISA\n\\h Isaiah\n\\c 1\n\\p\n\\v 1 The ox’s crib: but Israel.\n\\q1\n\\v 2 Hear. Selah\n"
        );
    }
}
