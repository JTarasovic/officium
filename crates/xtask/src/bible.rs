//! `cargo xtask import <rv|asv>`: a translation from eBible, as USFM, into
//! `data/bible/<rv|asv>/`, cut down to the text and its paragraphs: no
//! Strong's numbers, notes, cross references, headings or introductions.

use std::io::Read as _;
use std::path::PathBuf;

use crate::fetch;

/// The translations imported: the Revised Version and the American
/// Standard Version, by their names here.
pub const TRANSLATIONS: &[&str] = &["rv", "asv"];

/// The books that aren't Scripture: front matter, introductions, glossaries.
const NOT_SCRIPTURE: &[&str] = &["FRT", "INT", "BAK", "OTH", "GLO", "CNC", "TDX", "NDX"];

fn data_dir(id: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../officium-core/data/bible")
        .join(id)
}

pub fn import(id: &str, force: bool) -> Result<(), String> {
    let dir = data_dir(id);
    if dir.exists() && !force {
        return Err(format!("{} exists: --force to replace it", dir.display()));
    }
    let name = format!("eng-{id}_usfm.zip");
    let zip = fetch::download(&format!("https://ebible.org/Scriptures/{name}"), &name)?;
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
        if NOT_SCRIPTURE.contains(&code.as_str()) {
            continue;
        }
        std::fs::write(dir.join(format!("{code}.usfm")), text).map_err(|e| e.to_string())?;
        books += 1;
    }
    eprintln!("wrote {books} books to {}", dir.display());
    Ok(())
}

/// The markers kept, each at the start of a line: the book, its chapters
/// and verses, and how the text is set out.
const KEPT: &[&str] = &["id", "h", "c", "v", "p", "m", "nb", "q1", "q2", "b"];

/// Markers kept as one of `KEPT`: an indented paragraph is a paragraph, a
/// line indented a third time a line indented twice.
const RENAMED: &[(&str, &str)] = &[("pi", "p"), ("pi1", "p"), ("q", "q1"), ("q3", "q2")];

/// Character styles whose markers go and whose text stays: words supplied
/// in translation, printed in italics; Selah; a book's name; the name of
/// God ("LORD"); the words of Jesus; transliterated words; small capitals
/// and bold.
const UNWRAPPED: &[&str] = &["add", "it", "bk", "qs", "nd", "wj", "tl", "sc", "bd"];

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
        let (marker, text) = rest.split_once(' ').unwrap_or((rest, ""));
        let marker = RENAMED
            .iter()
            .find(|(from, _)| *from == marker)
            .map_or(marker, |(_, to)| to);
        if KEPT.contains(&marker) {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push('\\');
            out.push_str(marker);
            if !text.is_empty() {
                out.push(' ');
                out.push_str(text);
            }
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

    #[test]
    fn renames_and_unwraps() {
        let src = "\\id PSA\n\\c 23\n\\q1\n\\v 1 The \\nd \\+w LORD|strong=\"H3068\"\\+w*\\nd* \\add is\\add* my shepherd.\n\\q3 \\v 2 He \\wj leadeth\\wj*.\n\\pi1\n\\v 3 Amen.\n\\qc ALEPH.\n";
        assert_eq!(
            clean(src),
            "\\id PSA\n\\c 23\n\\q1\n\\v 1 The LORD is my shepherd.\n\\q2 \\v 2 He leadeth.\n\\p\n\\v 3 Amen.\n"
        );
    }
}
