//! What the app keeps for the user: the API.bible key (and the key its
//! passages are kept encrypted under), in the OS's keychain
//! (Windows' Credential Manager, the macOS Keychain, the Secret Service on
//! Linux) or, where there's none, in the settings file; and, in the
//! settings file, the device ID that FUMS reports carry, the usual
//! officiant, the Bible chosen on API.bible and the translations the
//! lessons are read from.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::bible::api::Listed;

/// The keychain's entries are under this service.
const SERVICE: &str = "officium";

/// Where a secret can be kept: the OS's keychain, or a test's.
pub trait Secrets: Send + Sync {
    /// The secret, `Ok(None)` if there's none, or `Err` if the keychain
    /// can't be used.
    fn get(&self) -> Result<Option<String>, String>;
    fn set(&self, secret: &str) -> Result<(), String>;
    fn delete(&self) -> Result<(), String>;
}

/// An entry in the OS's keychain, through `keyring`, by its account.
pub struct Keychain(&'static str);

impl Keychain {
    /// The API.bible key.
    pub const API_KEY: Keychain = Keychain("api.bible");
    /// The key API.bible's passages are kept encrypted under
    /// (`bible::api::Cache`).
    pub const CACHE_KEY: Keychain = Keychain("api.bible cache");

    fn entry(&self) -> Result<keyring::Entry, String> {
        keyring::Entry::new(SERVICE, self.0).map_err(|e| e.to_string())
    }
}

impl Secrets for Keychain {
    fn get(&self) -> Result<Option<String>, String> {
        match self.entry()?.get_password() {
            Ok(s) => Ok(Some(s)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    fn set(&self, secret: &str) -> Result<(), String> {
        self.entry()?
            .set_password(secret)
            .map_err(|e| e.to_string())
    }

    fn delete(&self) -> Result<(), String> {
        match self.entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// Where the key was kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    Keychain,
    /// The settings file: there's no keychain.
    File,
}

/// The settings file's contents.
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct File {
    #[serde(skip_serializing_if = "Option::is_none")]
    device_id: Option<String>,
    /// Only where there's no keychain.
    #[serde(skip_serializing_if = "Option::is_none")]
    api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    officiant: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lessons: Option<Vec<String>>,
    /// The Bible on API.bible the lessons are read from.
    #[serde(skip_serializing_if = "Option::is_none")]
    bible: Option<Listed>,
}

/// The officiant when none is set.
pub const OFFICIANT: &str = "lay";

/// The translations the lessons are read from when none are set, in order:
/// the Bible chosen on API.bible (with a key), then the RV (`bible::chain`).
pub const LESSONS: [&str; 2] = ["api", "rv"];

/// The user's settings: a file, and the keychain.
pub struct Settings {
    path: PathBuf,
    secrets: Box<dyn Secrets>,
}

impl Settings {
    /// The user's: `officium/settings.json` in the OS's config folder, and
    /// the OS's keychain.
    pub fn user() -> Option<Settings> {
        let path = dirs::config_dir()?.join("officium").join("settings.json");
        Some(Settings::new(path, Box::new(Keychain::API_KEY)))
    }

    pub fn new(path: impl Into<PathBuf>, secrets: Box<dyn Secrets>) -> Settings {
        Settings {
            path: path.into(),
            secrets,
        }
    }

    /// Where the parish's own services are kept: `services`, beside the
    /// settings file (`parish`).
    pub fn services_folder(&self) -> PathBuf {
        self.path.with_file_name("services")
    }

    fn read(&self) -> Result<File, String> {
        match std::fs::read_to_string(&self.path) {
            Ok(s) => serde_json::from_str(&s)
                .map_err(|e| format!("{} can't be read: {e}", self.path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(File::default()),
            Err(e) => Err(format!("{} can't be read: {e}", self.path.display())),
        }
    }

    fn write(&self, file: &File) -> Result<(), String> {
        let fail = |e: std::io::Error| format!("{} can't be written: {e}", self.path.display());
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(fail)?;
        }
        let json = serde_json::to_string_pretty(file).expect("settings serialize");
        std::fs::write(&self.path, json).map_err(fail)?;
        // A key in the file is the user's alone to read.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(0o600))
                .map_err(fail)?;
        }
        Ok(())
    }

    /// The ID FUMS reports carry for this device: made the first time it's
    /// asked for, and kept.
    pub fn device_id(&self) -> Result<String, String> {
        let mut file = self.read()?;
        if let Some(id) = &file.device_id {
            return Ok(id.clone());
        }
        let id = crate::bible::api::random_id();
        file.device_id = Some(id.clone());
        self.write(&file)?;
        Ok(id)
    }

    /// The API.bible key: from the keychain, or the settings file.
    pub fn api_key(&self) -> Result<Option<String>, String> {
        if let Ok(Some(key)) = self.secrets.get() {
            return Ok(Some(key));
        }
        Ok(self.read()?.api_key)
    }

    /// Keeps the API.bible key: in the keychain, or, if there's none, in
    /// the settings file.
    pub fn set_api_key(&self, key: &str) -> Result<Kept, String> {
        let key = key.trim();
        let mut file = self.read()?;
        let kept = match self.secrets.set(key) {
            Ok(()) => {
                file.api_key = None;
                Kept::Keychain
            }
            Err(_) => {
                file.api_key = Some(key.to_owned());
                Kept::File
            }
        };
        self.write(&file)?;
        Ok(kept)
    }

    /// The usual officiant: `priest`, `deacon` or `lay`.
    pub fn officiant(&self) -> String {
        self.read()
            .ok()
            .and_then(|f| f.officiant)
            .unwrap_or_else(|| OFFICIANT.to_owned())
    }

    pub fn set_officiant(&self, officiant: &str) -> Result<(), String> {
        let mut file = self.read()?;
        file.officiant = Some(officiant.to_owned());
        self.write(&file)
    }

    /// The translations the lessons are read from, in order (`bible::chain`).
    /// `cev`, as earlier versions kept the CEV, is `api`.
    pub fn lessons(&self) -> Vec<String> {
        let ids = self
            .read()
            .ok()
            .and_then(|f| f.lessons)
            .unwrap_or_else(|| LESSONS.map(str::to_owned).to_vec());
        ids.into_iter()
            .map(|id| if id == "cev" { "api".into() } else { id })
            .collect()
    }

    /// The Bible on API.bible the lessons are read from: the CEV until
    /// another is chosen.
    pub fn bible(&self) -> Listed {
        self.read()
            .ok()
            .and_then(|f| f.bible)
            .unwrap_or_else(Listed::cev)
    }

    /// Whether a Bible on API.bible was chosen.
    pub fn bible_chosen(&self) -> bool {
        self.read().is_ok_and(|f| f.bible.is_some())
    }

    pub fn set_bible(&self, bible: &Listed) -> Result<(), String> {
        let mut file = self.read()?;
        file.bible = Some(bible.clone());
        self.write(&file)
    }

    pub fn set_lessons(&self, lessons: &[String]) -> Result<(), String> {
        let mut file = self.read()?;
        file.lessons = Some(lessons.to_vec());
        self.write(&file)
    }

    /// Forgets the API.bible key, wherever it was kept. The passages read
    /// with it should go too: `Cache::clear`.
    pub fn delete_api_key(&self) -> Result<(), String> {
        let mut file = self.read()?;
        if file.api_key.take().is_some() {
            self.write(&file)?;
        }
        match self.secrets.delete() {
            // No keychain: the key was in the file.
            Err(_) if self.secrets.get().is_err() => Ok(()),
            r => r,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    /// A keychain in memory, or none.
    struct Memory(Option<Mutex<Option<String>>>);

    impl Secrets for Memory {
        fn get(&self) -> Result<Option<String>, String> {
            let m = self.0.as_ref().ok_or("no keychain")?;
            Ok(m.lock().unwrap().clone())
        }
        fn set(&self, secret: &str) -> Result<(), String> {
            let m = self.0.as_ref().ok_or("no keychain")?;
            *m.lock().unwrap() = Some(secret.into());
            Ok(())
        }
        fn delete(&self) -> Result<(), String> {
            let m = self.0.as_ref().ok_or("no keychain")?;
            *m.lock().unwrap() = None;
            Ok(())
        }
    }

    fn settings(dir: &tempfile::TempDir, keychain: bool) -> Settings {
        Settings::new(
            dir.path().join("officium").join("settings.json"),
            Box::new(Memory(keychain.then(|| Mutex::new(None)))),
        )
    }

    #[test]
    fn the_device_id_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let s = settings(&dir, true);
        let id = s.device_id().unwrap();
        assert_eq!(id.len(), 32);
        assert_eq!(s.device_id().unwrap(), id);
        assert_eq!(settings(&dir, true).device_id().unwrap(), id);
    }

    #[test]
    fn the_key_goes_in_the_keychain() {
        let dir = tempfile::tempdir().unwrap();
        let s = settings(&dir, true);
        assert_eq!(s.api_key().unwrap(), None);
        assert_eq!(s.set_api_key(" made-up key\n").unwrap(), Kept::Keychain);
        assert_eq!(s.api_key().unwrap().as_deref(), Some("made-up key"));
        let file = std::fs::read_to_string(dir.path().join("officium/settings.json")).unwrap();
        assert!(!file.contains("made-up key"), "{file}");
        s.delete_api_key().unwrap();
        assert_eq!(s.api_key().unwrap(), None);
    }

    #[test]
    fn with_no_keychain_the_key_goes_in_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let s = settings(&dir, false);
        let id = s.device_id().unwrap();
        assert_eq!(s.set_api_key("made-up key").unwrap(), Kept::File);
        assert_eq!(s.api_key().unwrap().as_deref(), Some("made-up key"));
        assert_eq!(s.device_id().unwrap(), id);
        s.delete_api_key().unwrap();
        assert_eq!(s.api_key().unwrap(), None);
        assert_eq!(s.device_id().unwrap(), id);
    }

    #[test]
    fn the_officiant_and_the_lessons_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let s = settings(&dir, true);
        assert_eq!(s.officiant(), "lay");
        assert_eq!(s.lessons(), ["api", "rv"]);
        let id = s.device_id().unwrap();
        s.set_officiant("priest").unwrap();
        s.set_lessons(&["rv".to_owned()]).unwrap();
        let s = settings(&dir, true);
        assert_eq!(s.officiant(), "priest");
        assert_eq!(s.lessons(), ["rv"]);
        assert_eq!(s.device_id().unwrap(), id);
    }

    /// The CEV until another Bible is chosen; the CEV as earlier versions
    /// kept it, the Bible chosen.
    #[test]
    fn the_bible_chosen_on_api_bible_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let s = settings(&dir, true);
        assert_eq!(s.bible(), Listed::cev());
        assert!(!s.bible_chosen());
        let nrsv = Listed {
            id: "made-up".into(),
            abbrev: "NRSV".into(),
            name: "Made Up".into(),
        };
        s.set_bible(&nrsv).unwrap();
        assert_eq!(settings(&dir, true).bible(), nrsv);
        assert!(s.bible_chosen());

        std::fs::write(
            dir.path().join("officium/settings.json"),
            r#"{ "lessons": ["cev", "rv"] }"#,
        )
        .unwrap();
        assert_eq!(s.lessons(), ["api", "rv"]);
        assert_eq!(s.bible(), Listed::cev());
    }
}
