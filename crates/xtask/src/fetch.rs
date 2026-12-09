//! Downloads, through `curl`, cached under `target/witnesses/`: the witnesses
//! are never committed.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const AGENT: &str = "officium-text-check/0.1";

/// Where Vittv's data is read from: the commit `data/bcp/README.md` names.
pub const VITTV: &str = "https://raw.githubusercontent.com/Vittv/bcp/21d1f9e188fe4f123eaad163a314409a17991c9f/src/lib/content/vendor/bcp1979";

pub fn cache_dir() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.join("target/witnesses")
}

/// Whether to ignore the cache and download again.
pub static REFRESH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn refresh() -> bool {
    REFRESH.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether to read the cache alone, never the network: as CI checks, against
/// the witnesses its scheduled run saved.
pub static OFFLINE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn is_offline() -> bool {
    OFFLINE.load(std::sync::atomic::Ordering::Relaxed)
}

fn offline(what: &str) -> Result<(), String> {
    if is_offline() {
        return Err(format!(
            "{what} isn't among the saved witnesses (target/witnesses/), and --offline doesn't \
             fetch: `cargo xtask fetch`, or in CI the Texts workflow's scheduled run \
             (`gh workflow run texts.yml`)"
        ));
    }
    Ok(())
}

/// What curl is told: give up on connecting after 20 s rather than the
/// system's two minutes, and try 3 more times.
const CURL: [&str; 8] = [
    "-sSfL",
    "--connect-timeout",
    "20",
    "--retry",
    "3",
    "--compressed",
    "-A",
    AGENT,
];

/// The body at `url`, kept as `name` in the cache.
pub fn get(url: &str, name: &str) -> Result<String, String> {
    let path = cache_dir().join(name);
    if !refresh()
        && let Ok(s) = std::fs::read_to_string(&path)
    {
        return Ok(s);
    }
    get_to(url, &path)?;
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Downloads `url` to `path`.
fn get_to(url: &str, path: &Path) -> Result<(), String> {
    offline(url)?;
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    eprintln!("fetching {url}");
    let out = Command::new("curl")
        .args(CURL)
        .arg("-o")
        .arg(path)
        .arg(url)
        .status()
        .map_err(|e| format!("running curl: {e}"))?;
    if !out.success() {
        let _ = std::fs::remove_file(path);
        return Err(format!("curl failed for {url}"));
    }
    Ok(())
}

/// The file at `url`, kept as `name` in the cache: its path.
pub fn download(url: &str, name: &str) -> Result<PathBuf, String> {
    let path = cache_dir().join(name);
    if refresh() || !path.exists() {
        get_to(url, &path)?;
    }
    Ok(path)
}

const WIKISOURCE_PAGE: &str = "Page:Book_of_common_prayer_(TEC,_1979).pdf/";

/// The wikitext of Wikisource's transcription of the printed pages
/// `pages` (the PDF's page numbers are the book's).
pub fn wikisource(pages: impl IntoIterator<Item = u32>) -> Result<BTreeMap<u32, String>, String> {
    let dir = cache_dir().join("wikisource");
    let mut out = BTreeMap::new();
    let mut missing = Vec::new();
    for p in pages {
        match std::fs::read_to_string(dir.join(format!("{p}.txt"))) {
            Ok(s) if !refresh() => {
                out.insert(p, s);
            }
            _ => missing.push(p),
        }
    }
    if let (Some(first), Some(last)) = (missing.first(), missing.last()) {
        offline(&format!("Wikisource pp. {first}–{last}"))?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for batch in missing.chunks(50) {
        let titles: Vec<String> = batch
            .iter()
            .map(|p| format!("{WIKISOURCE_PAGE}{p}"))
            .collect();
        let url = format!(
            "https://en.wikisource.org/w/api.php?action=query&prop=revisions&rvprop=content&rvslots=main&format=json&formatversion=2&titles={}",
            encode(&titles.join("|"))
        );
        eprintln!(
            "fetching Wikisource pp. {}–{}",
            batch[0],
            batch[batch.len() - 1]
        );
        let out_json = Command::new("curl")
            .args(CURL)
            .arg(&url)
            .output()
            .map_err(|e| format!("running curl: {e}"))?;
        if !out_json.status.success() {
            return Err(format!("curl failed for {url}"));
        }
        let v: serde_json::Value =
            serde_json::from_slice(&out_json.stdout).map_err(|e| format!("Wikisource: {e}"))?;
        for page in v["query"]["pages"].as_array().into_iter().flatten() {
            let title = page["title"].as_str().unwrap_or_default();
            let n: u32 = title
                .rsplit('/')
                .next()
                .and_then(|n| n.parse().ok())
                .ok_or_else(|| format!("Wikisource: an odd title {title}"))?;
            let text = page["revisions"][0]["slots"]["main"]["content"]
                .as_str()
                .ok_or_else(|| format!("Wikisource: no text for p. {n}"))?;
            std::fs::write(dir.join(format!("{n}.txt")), text).map_err(|e| e.to_string())?;
            out.insert(n, text.to_owned());
        }
    }
    Ok(out)
}

/// A page of bcponline.org, by its path (`Psalter/the_psalter.html`).
pub fn bcponline(path: &str) -> Result<String, String> {
    get(
        &format!("https://www.bcponline.org/{path}"),
        &format!("bcponline/{path}"),
    )
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
