//! `cargo xtask import <psalter|canticles|collects|collects-traditional> [--force]`: the one-off
//! import of Vittv's text into `data/bcp/`.
//!
//! `cargo xtask import <rv|asv> [--force]`: eBible's Revised Version or
//! American Standard Version into `data/bible/<rv|asv>/`.
//!
//! `cargo xtask check [psalter|canticles|collects] [--refresh|--offline]`:
//! our texts against Wikisource and bcponline, cached under
//! `target/witnesses/`; `--offline` reads the cache alone.
//!
//! `cargo xtask fetch`: every witness page, afresh, into the cache.
//!
//! `cargo xtask notices [--check]`: `THIRD-PARTY-NOTICES.txt`.
//!
//! `cargo xtask icons`: the app's icons, from `packaging/icons/`'s SVGs.

mod bible;
mod check;
mod fetch;
mod icons;
mod import;
mod markup;
mod notices;
mod tokens;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |f: &str| args.iter().any(|a| a == f);
    if flag("--refresh") {
        fetch::REFRESH.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if flag("--offline") {
        fetch::OFFLINE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let rest: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|a| !a.starts_with("--"))
        .collect();
    let result = match rest.as_slice() {
        ["import", id] if bible::TRANSLATIONS.contains(id) => bible::import(id, flag("--force")),
        ["import", what] => import::run(what, flag("--force")),
        ["fetch"] => {
            fetch::REFRESH.store(true, std::sync::atomic::Ordering::Relaxed);
            check::fetch()
        }
        ["notices"] => notices::run(flag("--check")),
        ["icons"] => icons::run(),
        ["check"] => check::run(None),
        ["check", what] => check::run(Some(what)),
        _ => Err("usage: cargo xtask import <psalter|canticles|collects|collects-traditional|rv|asv> [--force]\n       cargo xtask check [psalter|canticles|collects] [--refresh|--offline]
       cargo xtask fetch
       cargo xtask notices [--check]
       cargo xtask icons".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    /// A version bump writes its section of the changelog, which the release
    /// publishes as its notes.
    #[test]
    fn changelog_has_this_version() {
        let version = env!("CARGO_PKG_VERSION");
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../CHANGELOG.md");
        let changelog = std::fs::read_to_string(path).unwrap();
        let heading = format!("## {version} (");
        assert!(
            changelog.lines().any(|l| l.starts_with(&heading)),
            "CHANGELOG.md has no section for {version}: `mise run changelog {version}`"
        );
    }
}
