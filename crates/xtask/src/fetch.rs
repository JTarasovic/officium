//! Downloads, through `curl`, cached under `target/witnesses/`: the witnesses
//! are never committed.
//!
//! A refresh keeps a page's saved copy when it can't be fetched again: a site
//! that doesn't answer doesn't lose the pages saved from it, and isn't asked
//! for the rest of its pages in the same run.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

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

/// The sites that didn't answer in this run.
static DOWN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// How many pages kept their saved copies in this run.
static KEPT: AtomicUsize = AtomicUsize::new(0);

pub fn kept() -> usize {
    KEPT.load(Ordering::Relaxed)
}

/// A warning: an annotation in GitHub Actions.
pub fn warn(message: &str) {
    let prefix = if std::env::var_os("GITHUB_ACTIONS").is_some() {
        "::warning::"
    } else {
        "warning: "
    };
    eprintln!("{prefix}{message}");
}

fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split('/').next().unwrap_or(rest)
}

fn is_down(site: &str) -> bool {
    DOWN.lock().unwrap().contains(site)
}

/// After curl failed with `code`: whether the site didn't answer at all
/// (resolving, connecting, timing out, the TLS handshake, an empty or broken
/// reply), rather than refused the one page.
fn site_failed(site: &str, url: &str, code: Option<i32>) {
    if matches!(code, Some(5 | 6 | 7 | 28 | 35 | 52 | 56))
        && DOWN.lock().unwrap().insert(site.to_owned())
    {
        warn(&format!(
            "{site} didn't answer ({url}): its pages keep the copies saved before"
        ));
    }
}

/// When `what`, saved at `path`, couldn't be fetched again: the saved copy,
/// if there is one, stays.
fn keep(path: &Path, what: &str, site: &str) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("{what} couldn't be fetched, and has no saved copy"));
    }
    if !is_down(site) {
        warn(&format!(
            "{what} couldn't be fetched: it keeps the copy saved before"
        ));
    }
    KEPT.fetch_add(1, Ordering::Relaxed);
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

/// Downloads `url` to `path`, through a `.part` file beside it: a copy saved
/// before stays if it fails.
fn get_to(url: &str, path: &Path) -> Result<(), String> {
    offline(url)?;
    let site = host(url);
    if is_down(site) {
        return keep(path, url, site);
    }
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    eprintln!("fetching {url}");
    let out = Command::new("curl")
        .args(CURL)
        .arg("-o")
        .arg(&part)
        .arg(url)
        .status()
        .map_err(|e| format!("running curl: {e}"))?;
    if !out.success() {
        let _ = std::fs::remove_file(&part);
        site_failed(site, url, out.code());
        return keep(path, url, site);
    }
    std::fs::rename(&part, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The file at `url`, kept as `name` in the cache: its path.
pub fn download(url: &str, name: &str) -> Result<PathBuf, String> {
    let path = cache_dir().join(name);
    if refresh() || !path.exists() {
        get_to(url, &path)?;
    }
    Ok(path)
}

const WIKISOURCE: &str = "en.wikisource.org";
const WIKISOURCE_PAGE: &str = "Page:Book_of_common_prayer_(TEC,_1979).pdf/";

/// The wikitext of Wikisource's transcription of the printed pages
/// `pages` (the PDF's page numbers are the book's).
pub fn wikisource(pages: impl IntoIterator<Item = u32>) -> Result<BTreeMap<u32, String>, String> {
    let dir = cache_dir().join("wikisource");
    let saved = |p: u32| std::fs::read_to_string(dir.join(format!("{p}.txt")));
    let mut out = BTreeMap::new();
    let mut missing = Vec::new();
    for p in pages {
        match saved(p) {
            Ok(s) if !refresh() => {
                out.insert(p, s);
            }
            _ => missing.push(p),
        }
    }
    // Pages that couldn't be fetched, and have no saved copy.
    let mut lost = Vec::new();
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
        let pp = format!("Wikisource pp. {}–{}", batch[0], batch[batch.len() - 1]);
        let out_json = if is_down(WIKISOURCE) {
            None
        } else {
            eprintln!("fetching {pp}");
            let out_json = Command::new("curl")
                .args(CURL)
                .arg(&url)
                .output()
                .map_err(|e| format!("running curl: {e}"))?;
            if !out_json.status.success() {
                site_failed(WIKISOURCE, &pp, out_json.status.code());
            }
            Some(out_json).filter(|o| o.status.success())
        };
        let Some(out_json) = out_json else {
            if !is_down(WIKISOURCE) {
                warn(&format!(
                    "{pp} couldn't be fetched: they keep the copies saved before"
                ));
            }
            for &p in batch {
                match saved(p) {
                    Ok(s) => {
                        KEPT.fetch_add(1, Ordering::Relaxed);
                        out.insert(p, s);
                    }
                    Err(_) => lost.push(p),
                }
            }
            continue;
        };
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
    if !lost.is_empty() {
        let pp: Vec<String> = lost.iter().map(u32::to_string).collect();
        return Err(format!(
            "Wikisource pp. {} couldn't be fetched, and have no saved copy",
            pp.join(", ")
        ));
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
