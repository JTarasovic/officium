//! The instructions an AI follows to write a parish's own service
//! (`docs/agent-instructions.md`), with the whole format guide
//! (`docs/services.md`) after them: what **Copy instructions for an AI**
//! (in the New… menu and the About box) puts on the clipboard, for a chat
//! assistant or a coding agent.

use std::path::Path;

const INSTRUCTIONS: &str = include_str!("../../../docs/agent-instructions.md");
const GUIDE: &str = include_str!("../../../docs/services.md");

/// Where the repository's files are, as they were at a release's tag, so
/// they match the app; for any other build, as they are on `main`.
pub fn tree(repository: &str, release: Option<&str>) -> String {
    let at = match release {
        Some(v) if !v.contains('-') => format!("v{v}"),
        _ => "main".into(),
    };
    format!("{repository}/blob/{at}")
}

/// The instructions for officium `version`, the guide's links to the
/// repository's files at `tree`, and how to run `check`, the checking
/// program beside the app, if it's there.
pub fn text(version: &str, tree: &str, check: Option<&Path>) -> String {
    let check = match check {
        Some(p) => format!(
            "run `\"{}\" <file.kdl>`. It reads the file as officium does and prints each mistake, with its line and column, or what the service holds when there's none.",
            p.display()
        ),
        None => "run `officium-check <file.kdl>`, the program that comes with officium, beside it. It reads the file as officium does and prints each mistake, with its line and column, or what the service holds when there's none.".into(),
    };
    // A checkout on Windows may have the files' lines end in CRLF.
    let instructions = INSTRUCTIONS
        .replace("\r\n", "\n")
        .replace("{{version}}", version)
        .replace("{{check}}", &check);
    let guide = GUIDE
        .replace("\r\n", "\n")
        .replace("](../", &format!("]({tree}/"));
    format!("{instructions}\n---\n\n{guide}")
}

/// The checking program, if it's beside the running app.
pub fn check_program() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let check = exe.with_file_name(format!("officium-check{}", std::env::consts::EXE_SUFFIX));
    check.is_file().then_some(check)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_instructions_carry_the_version_the_check_and_the_guide() {
        let at = tree("https://github.com/JTarasovic/officium", Some("0.6.0"));
        assert_eq!(at, "https://github.com/JTarasovic/officium/blob/v0.6.0");
        let t = text(
            "0.6.0",
            &at,
            Some(Path::new("/opt/officium/officium-check")),
        );
        assert!(t.starts_with("# Writing a service for officium"));
        assert!(t.contains("officium 0.6.0, a desktop app"));
        assert!(t.contains("run `\"/opt/officium/officium-check\" <file.kdl>`"));
        assert!(!t.contains("{{"), "a placeholder left: {t}");
        // The guide, whole, its links to the repository's files absolute.
        assert!(t.contains("# Writing a service\n"));
        assert!(t.contains("## Your own services"));
        assert!(t.contains("(https://github.com/JTarasovic/officium/blob/v0.6.0/crates/officium-core/services/starting/)"));
        assert!(!t.contains("](../"));

        // Without the program beside it, a development build.
        let at = tree(
            "https://github.com/JTarasovic/officium",
            Some("0.0.0-dev.3"),
        );
        assert!(at.ends_with("/blob/main"));
        let t = text("0.0.0-dev.3", &at, None);
        assert!(t.contains("run `officium-check <file.kdl>`, the program"));
    }
}
