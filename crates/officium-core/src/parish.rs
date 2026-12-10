//! The services a parish writes: templates of its own in the KDL format
//! (docs/services.md), kept in a services folder beside the settings file
//! (`Settings::services_folder`), each read when it's chosen.

use std::path::{Path, PathBuf};

use crate::service::Template;

/// A service a parish wrote: a template of its own, in its services
/// folder (docs/services.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parish {
    pub path: PathBuf,
    /// The template's `title`.
    pub title: String,
    pub(crate) src: String,
}

impl Parish {
    /// Reads and checks the template at `path`. The error says where in
    /// it the mistake is: "carols.kdl, line 3, column 5: no such tag".
    pub fn read(path: &Path) -> Result<Parish, String> {
        let file = file_name(path);
        let src = std::fs::read_to_string(path).map_err(|e| format!("{file}: {e}"))?;
        let template = Template::parse(&src).map_err(|e| {
            format!(
                "{file}, line {}, column {}: {}",
                e.line, e.column, e.message
            )
        })?;
        Ok(Parish {
            path: path.to_owned(),
            title: template.title,
            src,
        })
    }

    /// The start of a file's name: the template's own, `lessons-and-carols`.
    pub fn slug(&self) -> String {
        self.path
            .file_stem()
            .map_or_else(|| "service".into(), |s| s.to_string_lossy().into_owned())
    }
}

/// A template in the services folder, read or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub path: PathBuf,
    pub read: Result<Parish, String>,
}

impl Listed {
    /// Its name in the window: the template's title, or, when it can't be
    /// read, its file's name, to be fixed.
    pub fn name(&self) -> String {
        match &self.read {
            Ok(p) => p.title.clone(),
            Err(_) => format!("{} (needs fixing)", file_name(&self.path)),
        }
    }
}

/// The templates in `folder` (`*.kdl`), by file name; none if there's no
/// such folder.
pub fn list(folder: &Path) -> Vec<Listed> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("kdl")))
        .collect();
    paths.sort_by_key(|p| file_name(p).to_lowercase());
    paths
        .into_iter()
        .map(|path| Listed {
            read: Parish::read(&path),
            path,
        })
        .collect()
}

/// Copies the template at `from` into `folder`, made if need be. Returns
/// where it's kept. A template of the same file name already there isn't
/// replaced.
pub fn add(folder: &Path, from: &Path) -> Result<PathBuf, String> {
    let name = from
        .file_name()
        .ok_or_else(|| format!("{} isn't a file", from.display()))?;
    let to = folder.join(name);
    if to.exists() {
        return Err(format!(
            "The services folder already has {}: open the folder to replace it.",
            file_name(&to)
        ));
    }
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::copy(from, &to))
        .map_err(|e| format!("{} wasn't added: {e}", file_name(from)))?;
    Ok(to)
}

/// The templates to start from (`services/starting/`): the book's outlines,
/// whose words are the parish's own. Each by the name its copy is given.
pub const STARTING: &[(&str, &str)] = &[
    (
        "order-for-burial",
        include_str!("../services/starting/order-for-burial.kdl"),
    ),
    (
        "order-for-marriage",
        include_str!("../services/starting/order-for-marriage.kdl"),
    ),
];

/// The titles of the templates to start from, in `STARTING`'s order.
pub fn starting() -> Vec<String> {
    STARTING
        .iter()
        .map(|(_, src)| {
            Template::parse(src)
                .expect("a template to start from parses")
                .title
        })
        .collect()
}

/// Writes the template to start from at `index` in `STARTING` into
/// `folder`, made if need be, as `<name>.kdl`. Returns where it's kept. One
/// already there, perhaps written in since, isn't replaced.
pub fn start(folder: &Path, index: usize) -> Result<PathBuf, String> {
    let (name, src) = STARTING
        .get(index)
        .ok_or_else(|| format!("no template to start from at {index}"))?;
    let to = folder.join(format!("{name}.kdl"));
    if to.exists() {
        return Err(format!(
            "The services folder already has {}: choose it to use it, or open the folder to remove it and start again.",
            file_name(&to)
        ));
    }
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(&to, src))
        .map_err(|e| format!("{} wasn't written: {e}", file_name(&to)))?;
    Ok(to)
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bible::Chain;
    use crate::calendar::Date;
    use crate::order::{Order, Which};
    use crate::service::{BCP, Block, Lection};

    /// A made-up service of a parish's own, at evening, with the
    /// day's collect from the book if `collect`.
    fn carols(collect: bool) -> String {
        format!(
            r#"title "A Service of Made-up Carols"
office evening
source "The service is the parish's own, used by permission."

heading "The Bidding"
text "Beloved, let us hear a made-up word."
lesson first
hymn first label="A carol"
{}
"#,
            if collect { "collect" } else { "" }
        )
    }

    fn write(dir: &Path, name: &str, src: &str) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, src).unwrap();
        path
    }

    fn built(parish: Parish) -> crate::service::Service {
        let mut order = Order::new(Date::new(2026, 12, 28).unwrap(), "lay");
        order.which = Which::Parish(parish);
        order.service(Chain::citations_only())
    }

    #[test]
    fn a_parish_service_builds_with_its_own_acknowledgment() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "lessons-and-carols.kdl", &carols(false));
        let parish = Parish::read(&path).unwrap();
        assert_eq!(parish.title, "A Service of Made-up Carols");
        assert_eq!(Which::Parish(parish.clone()).slug(), "lessons-and-carols");

        let s = built(parish);
        assert_eq!(s.title, "A Service of Made-up Carols");
        assert!(s.blocks.iter().any(|b| matches!(
            b,
            Block::Text { lines, .. } if lines == &["Beloved, let us hear a made-up word."]
        )));
        // St John's Day: the evening's first lesson, not the morning's.
        let lesson = s.blocks.iter().find_map(|b| match b {
            Block::Lesson { cite, .. } => Some(cite.as_str()),
            _ => None,
        });
        assert_eq!(lesson, Some("Isaiah 44:1–8"), "{:?}", s.blocks);
        let morning = write(
            dir.path(),
            "morning.kdl",
            &carols(false).replace("office evening\n", ""),
        );
        let s_morning = built(Parish::read(&morning).unwrap());
        assert!(
            !s_morning.blocks.iter().any(|b| matches!(
                b,
                Block::Lesson { cite, .. } if cite == "Isaiah 44:1–8"
            )),
            "Morning unless it says"
        );
        assert_eq!(s.hymns, [("first".to_owned(), "A carol".to_owned())]);
        assert!(!s.sermon, "no place for one");
        // Nothing of the book's, so nothing owed it.
        assert_eq!(
            s.acknowledgments(),
            ["The service is the parish's own, used by permission."]
        );

        // The book's collect is owed the book.
        let path = write(dir.path(), "with-collect.kdl", &carols(true));
        let s = built(Parish::read(&path).unwrap());
        assert_eq!(
            s.acknowledgments(),
            ["The service is the parish's own, used by permission.", BCP]
        );
    }

    #[test]
    fn the_folder_lists_its_templates_and_says_what_needs_fixing() {
        let dir = tempfile::tempdir().unwrap();
        assert!(list(&dir.path().join("none")).is_empty());
        write(dir.path(), "b.kdl", &carols(false));
        write(
            dir.path(),
            "A.KDL",
            "title \"First\"\nrubric \"x\" when=nowhere\n",
        );
        write(dir.path(), "notes.txt", "not a service");

        let listed = list(dir.path());
        let names: Vec<String> = listed.iter().map(Listed::name).collect();
        assert_eq!(
            names,
            ["A.KDL (needs fixing)", "A Service of Made-up Carols"]
        );
        let error = listed[0].read.clone().unwrap_err();
        assert!(
            error.starts_with("A.KDL, line 2, column ") && error.contains("nowhere"),
            "{error}"
        );
    }

    #[test]
    fn adding_copies_a_template_into_the_folder_once() {
        let dir = tempfile::tempdir().unwrap();
        let from = write(dir.path(), "carols.kdl", &carols(false));
        let folder = dir.path().join("officium").join("services");

        let to = add(&folder, &from).unwrap();
        assert_eq!(to, folder.join("carols.kdl"));
        assert_eq!(list(&folder).len(), 1);
        let again = add(&folder, &from).unwrap_err();
        assert!(again.contains("already has carols.kdl"), "{again}");
    }

    #[test]
    fn a_template_to_start_from_is_written_into_the_folder_once_and_builds() {
        assert_eq!(starting(), ["An Order for Burial", "An Order for Marriage"]);
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("services");

        let to = start(&folder, 0).unwrap();
        assert_eq!(to, folder.join("order-for-burial.kdl"));
        let again = start(&folder, 0).unwrap_err();
        assert!(
            again.contains("already has order-for-burial.kdl"),
            "{again}"
        );
        assert!(start(&folder, STARTING.len()).is_err());

        let parish = Parish::read(&to).unwrap();
        let s = built(parish);
        assert_eq!(s.title, "An Order for Burial");
        assert!(s.sermon);
        assert_eq!(s.readings, Lection::ALL);
        assert_eq!(
            s.hymns.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
            ["entrance", "gradual"]
        );
        // Its directions are the book's, but none of the book's texts it
        // owes the book for: the line it gives says so.
        assert_eq!(
            s.acknowledgments(),
            [
                "The order of the service is from the Book of Common Prayer (1979) of the Episcopal Church, in the public domain."
            ]
        );
    }

    #[test]
    fn the_order_for_marriage_builds_with_the_vows_in_either_form() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("services");
        let to = start(&folder, 1).unwrap();
        assert_eq!(to, folder.join("order-for-marriage.kdl"));

        let s = built(Parish::read(&to).unwrap());
        assert_eq!(s.title, "An Order for Marriage");
        assert!(!s.sermon);
        assert_eq!(s.readings, Lection::ALL);
        assert_eq!(
            s.hymns.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
            ["entrance", "recessional"]
        );
        let vows = s
            .choices
            .iter()
            .find(|c| c.name == "vows")
            .expect("the vows are a choice");
        assert_eq!(
            vows.options
                .iter()
                .map(|(id, _)| id.as_str())
                .collect::<Vec<_>>(),
            ["contemporary", "traditional"]
        );
        assert_eq!(
            s.acknowledgments(),
            [
                "The order of the service and the vows are from the Book of Common Prayer (1979) of the Episcopal Church, in the public domain."
            ]
        );
    }

    #[test]
    fn a_template_says_its_office_once() {
        for (src, error) in [
            (
                "title \"T\"\noffice noon\n",
                "`office` is `morning` or `evening`",
            ),
            (
                "title \"T\"\nsource \"a\"\nsource \"b\"\n",
                "a second `source`",
            ),
        ] {
            let e = Template::parse(src).unwrap_err();
            assert_eq!(e.message, error);
        }
    }
}
