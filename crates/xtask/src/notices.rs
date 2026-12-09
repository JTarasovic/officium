//! `cargo xtask notices [--check]`: `THIRD-PARTY-NOTICES.txt`, the licenses
//! of everything the app is built from, which the release archives carry and
//! the About dialog shows.
//!
//! - `packaging/notices.txt`, by hand: what isn't a crate (the texts, the
//!   fonts); an `@include <path>` line brings in a file of the repo.
//! - The crates the app links, on the release targets, with the license
//!   cargo-about picks for each from `about.toml`'s accepted list. It fails on
//!   a crate with none of them.
//! - Their NOTICE files, which Apache-2.0 (4d) says go with the program:
//!   typst-assets' covers the fonts the PDFs embed.
//! - Slint's royalty-free license, which cargo-about doesn't find in its
//!   crates.
//!
//! `--check` fails if the file isn't what it would write, as CI runs it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

const OUT: &str = "THIRD-PARTY-NOTICES.txt";
const HEAD: &str = "packaging/notices.txt";
const SLINT: &str = "LicenseRef-Slint-Royalty-free-2.0";
const RULE: &str =
    "--------------------------------------------------------------------------------";

pub fn run(check: bool) -> Result<(), String> {
    let root = root();
    let text = notices(&root)?;
    let out = root.join(OUT);
    if check {
        let old = fs::read_to_string(&out)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        if old != text {
            return Err(format!(
                "{OUT} is out of date: `cargo xtask notices`, and commit it"
            ));
        }
        println!("{OUT} is up to date");
    } else {
        fs::write(&out, &text).map_err(|e| format!("{OUT}: {e}"))?;
        println!("wrote {OUT} ({} KB)", text.len() / 1024);
    }
    Ok(())
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/xtask is two below the root")
        .to_path_buf()
}

fn notices(root: &Path) -> Result<String, String> {
    let about = cargo_about(root)?;
    let mut out = head(root)?;

    // Each crate's licenses, with the crates whose text is the same.
    let mut covered = BTreeSet::new();
    let mut sections = Vec::new();
    for l in about["licenses"].as_array().into_iter().flatten() {
        let mut users: Vec<String> = l["used_by"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|u| crate_name(&u["crate"]))
            .collect();
        users.sort();
        users.dedup();
        covered.extend(users.iter().cloned());
        sections.push((
            str(&l["id"]).to_string(),
            users,
            str(&l["name"]).to_string(),
            str(&l["text"]).to_string(),
        ));
    }

    // Slint's crates, whose license file cargo-about doesn't read.
    let crates: Vec<&Value> = about["crates"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| &c["package"])
        .collect();
    let slint: Vec<&&Value> = crates
        .iter()
        .filter(|p| str(&p["license"]).contains(SLINT))
        .collect();
    if let Some(first) = slint.first() {
        let file = dir(first).join("LICENSES").join(format!("{SLINT}.md"));
        let text = read(&file)?;
        let users: Vec<String> = slint.iter().map(|p| crate_name(p)).collect();
        covered.extend(users.iter().cloned());
        sections.push((
            SLINT.into(),
            users,
            "Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0".into(),
            text,
        ));
    }

    let missing: Vec<String> = crates
        .iter()
        .map(|p| crate_name(p))
        .filter(|n| !covered.contains(n))
        .collect();
    if !missing.is_empty() {
        return Err(format!("no license text for {}", missing.join(", ")));
    }

    sections.sort();
    out.push_str("\n\n");
    out.push_str(RULE);
    out.push_str(
        "\nTHE CRATES\n\nThe Rust libraries the program is built from, under the license chosen for\n\
         each, grouped by the text of that license.\n",
    );
    for (_, users, name, text) in &sections {
        out.push_str(&format!(
            "\n{RULE}\n{name}\n\n{}\n\n{}\n",
            wrap(users),
            text.replace("\r\n", "\n").trim()
        ));
    }

    // The crates' own NOTICE files.
    let mut files = BTreeMap::new();
    for p in &crates {
        let Ok(entries) = fs::read_dir(dir(p)) else {
            continue;
        };
        let mut names: Vec<String> = entries
            .flatten()
            .filter(|e| e.path().is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| {
                let n = n.to_ascii_uppercase();
                n.starts_with("NOTICE") || n.starts_with("THIRD")
            })
            .collect();
        names.sort();
        for n in names {
            files.insert(format!("{}: {n}", crate_name(p)), read(&dir(p).join(&n))?);
        }
    }
    out.push_str(&format!(
        "\n\n{RULE}\nTHE CRATES' NOTICES\n\nThe notice files that crates carry with their licenses.\n"
    ));
    for (title, text) in files {
        out.push_str(&format!("\n{RULE}\n{title}\n\n{}\n", text.trim()));
    }
    Ok(out)
}

/// The hand-written part, its `@include`s read in.
fn head(root: &Path) -> Result<String, String> {
    let mut out = String::new();
    for line in read(&root.join(HEAD))?.lines() {
        match line.strip_prefix("@include ") {
            Some(path) => out.push_str(read(&root.join(path.trim()))?.trim_end()),
            None => out.push_str(line),
        }
        out.push('\n');
    }
    Ok(out.trim_end().to_string())
}

fn cargo_about(root: &Path) -> Result<Value, String> {
    let json = root.join("target").join("about.json");
    let output = Command::new("cargo")
        .current_dir(root)
        .args([
            "about",
            "generate",
            "--format",
            "json",
            "--locked",
            "--manifest-path",
            "crates/officium/Cargo.toml",
            "-o",
        ])
        .arg(&json)
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("cargo about: {e} (mise installs it: `mise install`)"))?;
    // cargo-about warns on every crate under a LicenseRef, whose text it never
    // reads: Slint's is added above, so drop those lines and keep the rest.
    let quiet = format!("{SLINT} has no license file for crate");
    for line in String::from_utf8_lossy(&output.stderr).lines() {
        if !line.contains(&quiet) {
            eprintln!("{line}");
        }
    }
    if !output.status.success() {
        return Err(
            "cargo about failed: a crate's license isn't in about.toml's accepted list?".into(),
        );
    }
    serde_json::from_str(&read(&json)?).map_err(|e| format!("{}: {e}", json.display()))
}

fn crate_name(p: &Value) -> String {
    format!("{} {}", str(&p["name"]), str(&p["version"]))
}

fn dir(p: &Value) -> PathBuf {
    Path::new(str(&p["manifest_path"]))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

fn str(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

fn read(path: &Path) -> Result<String, String> {
    fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).replace("\r\n", "\n"))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// A list of crates, in lines of at most 80 columns.
fn wrap(items: &[String]) -> String {
    let mut out = String::new();
    let mut col = 0;
    for (i, item) in items.iter().enumerate() {
        let item = if i + 1 < items.len() {
            format!("{item},")
        } else {
            item.clone()
        };
        if col > 0 && col + 1 + item.len() > 80 {
            out.push('\n');
            col = 0;
        } else if col > 0 {
            out.push(' ');
            col += 1;
        }
        col += item.len();
        out.push_str(&item);
    }
    out
}
