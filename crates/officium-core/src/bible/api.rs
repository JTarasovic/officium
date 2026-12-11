//! Bibles from API.bible (`rest.api.bible`), read with the user's key: any
//! the key is licensed for (`bibles`), the CEV to start with. A passage is
//! kept in a cache for 30 days at most, as the terms allow, encrypted, as
//! they want (§12), and each time a lesson is shown or exported its FUMS
//! tokens are reported (`Fums`), as fair use requires.
//!
//! What's kept is read only once the key has been checked against the
//! Bible's metadata, once a launch, or, offline, within 72 hours of the last
//! check that passed. A key API.bible refuses has everything kept deleted; a
//! Bible it no longer lets the key read, that Bible's (§10, §11).
//!
//! Passages are asked for by the standard numbering (`use-org-id`); a
//! translation that prints some verses as one widens a passage to the whole
//! of them, and says so in the `id` it returns, which then becomes the
//! lesson's citation.

mod content;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{ChaCha20Poly1305, KeyInit};
use serde::{Deserialize, Serialize};

use super::{Bible, Passage, Span, Text, Verse};
use crate::settings::{Keychain, Secrets};

/// The Contemporary English Version, Second Edition, with the
/// Deuterocanonicals/Apocrypha (CEVDCO): every book of the Apocrypha the
/// lectionary reads.
pub const CEV: &str = "555fef9a6cb31151-03";

/// Where passages come from.
pub const BASE: &str = "https://rest.api.bible/v1";

/// Where FUMS tokens are reported.
pub const FUMS: &str = "https://fums.api.bible/f3";

/// The most verses of API.bible's text a document may print (the terms,
/// §12): in all, from every Bible on it.
pub const VERSES: u32 = 100;

/// How long a passage is kept: the terms' 30 days.
pub const KEEP: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// How long what's kept is read with no word from API.bible: the 72 hours
/// in which the terms want a withdrawn key's content gone (§10).
pub const UNCHECKED: Duration = Duration::from_secs(72 * 60 * 60);

/// What's asked of every passage: JSON, the text as it's printed, with its
/// headings and verse numbers (a verse printed with others numbered as
/// they are, 15-16), without notes, by the standard numbering.
const OPTIONS: &str = "content-type=json&include-notes=false&include-titles=true\
    &include-chapter-numbers=false&include-verse-numbers=true\
    &include-verse-spans=true&use-org-id=true";

/// The cache's name for a passage asked for with OPTIONS: one kept in
/// an earlier version, without verse numbers or headings, isn't read.
fn kept(id: &str) -> String {
    format!("{id}~2")
}

/// How a request reaches the network: `Http`, or a test's mock.
pub trait Transport: Send + Sync {
    /// GETs `url` with `headers`: the status and the body, or why there's
    /// no answer.
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<(u16, String), String>;
}

/// HTTPS, with a timeout.
pub struct Http(ureq::Agent);

impl Http {
    pub fn new() -> Http {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .http_status_as_error(false)
            .build();
        Http(config.into())
    }
}

impl Default for Http {
    fn default() -> Http {
        Http::new()
    }
}

impl Transport for Http {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<(u16, String), String> {
        let mut req = self.0.get(url);
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let mut res = req.call().map_err(|e| e.to_string())?;
        let status = res.status().as_u16();
        let body = res.body_mut().read_to_string().map_err(|e| e.to_string())?;
        Ok((status, body))
    }
}

/// A Bible on API.bible a key may read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub id: String,
    /// `"CEV"`.
    pub abbrev: String,
    pub name: String,
}

impl Listed {
    /// The CEV with the Apocrypha, read until another is chosen.
    pub fn cev() -> Listed {
        Listed {
            id: CEV.into(),
            abbrev: "CEV".into(),
            name: "Contemporary English Version (with the Apocrypha)".into(),
        }
    }

    /// As a list shows it: "Contemporary English Version (CEV)".
    pub fn label(&self) -> String {
        format!("{} ({})", self.name.trim(), self.abbrev)
    }
}

/// The English Bibles `key` is licensed for, from `base`, by name.
pub fn bibles(base: &str, key: &str, transport: &dyn Transport) -> Result<Vec<Listed>, String> {
    #[derive(Deserialize)]
    struct Response {
        data: Vec<Inner>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Inner {
        id: String,
        abbreviation: String,
        abbreviation_local: Option<String>,
        name: String,
        name_local: Option<String>,
    }
    let body = get(transport, &format!("{base}/bibles?language=eng"), key)?;
    let r: Response = serde_json::from_str(&body)
        .map_err(|e| format!("API.bible's answer can't be read: {e}"))?;
    let local = |l: Option<String>, s: String| l.filter(|l| !l.trim().is_empty()).unwrap_or(s);
    let mut out: Vec<Listed> = r
        .data
        .into_iter()
        .map(|b| Listed {
            id: b.id,
            abbrev: local(b.abbreviation_local, b.abbreviation),
            name: local(b.name_local, b.name),
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name).then(a.abbrev.cmp(&b.abbrev)));
    Ok(out)
}

/// What every document with API.bible's text says after its notice: the
/// citation of API.bible, with a link, that the terms want (§7).
pub const CITATION: &str = "Scripture text provided by API.Bible, https://api.bible";

/// The ID the cache keeps a Bible's metadata under: no passage's.
const META: &str = "bible";

/// What API.bible says of a Bible: its name, and its copyright notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meta {
    pub name: String,
    pub abbrev: String,
    /// Its `copyright`.
    pub copyright: String,
    /// Its `info`, as text: often the rights holder's fuller notice.
    pub info: String,
    /// The first web link in its `info`: the rights holder's, as a rule.
    pub link: Option<String>,
}

impl Meta {
    fn parse(body: &str) -> Result<Meta, String> {
        #[derive(Deserialize)]
        struct Response {
            data: Inner,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Inner {
            name: String,
            name_local: Option<String>,
            abbreviation: String,
            abbreviation_local: Option<String>,
            #[serde(default)]
            copyright: Option<String>,
            #[serde(default)]
            info: Option<String>,
        }
        let r: Response = serde_json::from_str(body)
            .map_err(|e| format!("API.bible's answer can't be read: {e}"))?;
        let local = |l: Option<String>, s: String| l.filter(|l| !l.trim().is_empty()).unwrap_or(s);
        let info = r.data.info.unwrap_or_default();
        Ok(Meta {
            name: local(r.data.name_local, r.data.name),
            abbrev: local(r.data.abbreviation_local, r.data.abbreviation),
            copyright: plain(&r.data.copyright.unwrap_or_default()),
            link: link(&info),
            info: plain(&info),
        })
    }

    /// The notice a document carries: the `copyright`, or the `info` where
    /// it holds that and more (or there's no `copyright`).
    pub fn notice(&self) -> String {
        if self.info.len() > self.copyright.len() && self.info.contains(&self.copyright) {
            self.info.clone()
        } else {
            self.copyright.clone()
        }
    }
}

/// HTML as text: its tags left out, a few entities read, its spaces one.
fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in html.chars() {
        match c {
            '<' => {
                tag = true;
                out.push(' ');
            }
            '>' => tag = false,
            c if !tag => out.push(c),
            _ => {}
        }
    }
    let out = [
        ("&nbsp;", " "),
        ("&copy;", "©"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&amp;", "&"),
    ]
    .iter()
    .fold(out, |s, (e, c)| s.replace(e, c));
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    // A tag's space before a stop isn't the text's.
    [".", ",", ";", ":"]
        .iter()
        .fold(out, |s, p| s.replace(&format!(" {p}"), p))
}

/// The first `http` or `https` link in HTML's `href`s.
fn link(html: &str) -> Option<String> {
    html.split("href=").skip(1).find_map(|rest| {
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let url = rest[1..].split(quote).next()?;
        url.starts_with("http").then(|| url.replace("&amp;", "&"))
    })
}

/// The body of a GET of `url` with `key`, or why there's none.
fn get(transport: &dyn Transport, url: &str, key: &str) -> Result<String, String> {
    let (status, body) = transport
        .get(url, &[("api-key", key)])
        .map_err(|e| format!("API.bible can't be reached: {e}"))?;
    match status {
        200 => Ok(body),
        401 => Err("API.bible refused the key".into()),
        429 => Err("the key's calls for the month are spent".into()),
        s => Err(format!("API.bible answered {s}")),
    }
}

/// What a check of the key against a Bible's metadata found (§10, §11).
#[derive(Clone, Debug)]
enum Check {
    /// The key reads it: what's kept may be read. Its metadata, as now.
    Passed(Option<Meta>),
    /// API.bible couldn't say, and why: what's kept is read only within
    /// `UNCHECKED` of the last check that passed.
    Unanswered(String),
    /// API.bible refused, and why: what was kept is deleted.
    Refused(String),
}

/// The checks that settled something this session, by key and Bible: one a
/// launch, however many services are put together.
type Settled = Mutex<HashMap<(String, String), Check>>;

fn settled() -> &'static Settled {
    static SETTLED: OnceLock<Settled> = OnceLock::new();
    SETTLED.get_or_init(Settled::default)
}

/// A Bible on API.bible.
pub struct ApiBible {
    id: String,
    abbrev: String,
    key: String,
    base: String,
    transport: Arc<dyn Transport>,
    cache: Option<Cache>,
    /// Its books' USFM codes, asked for once; `None` if they couldn't be.
    books: OnceLock<Option<Vec<String>>>,
    /// What API.bible says of it, asked for once.
    meta: OnceLock<Option<Meta>>,
    /// The key checked against it, once.
    check: OnceLock<Check>,
    /// Where a check that settled something is kept for the session: the
    /// app's (`settled`), or none, a test's.
    settled: Option<&'static Settled>,
}

impl ApiBible {
    /// The Bible `id`, labeled `abbrev`, read with `key` over `transport`,
    /// kept in `cache` if there is one.
    pub fn new(
        id: &str,
        abbrev: &str,
        key: &str,
        transport: Arc<dyn Transport>,
        cache: Option<Cache>,
    ) -> ApiBible {
        ApiBible {
            id: id.into(),
            abbrev: abbrev.into(),
            key: key.into(),
            base: BASE.into(),
            transport,
            cache,
            books: OnceLock::new(),
            meta: OnceLock::new(),
            check: OnceLock::new(),
            settled: None,
        }
    }

    /// What API.bible says of it (`/bibles/{id}`): as the key's check found
    /// it, or as kept from the last that passed. `None` if it can't be had.
    pub fn meta(&self) -> Option<&Meta> {
        self.meta
            .get_or_init(|| match self.check() {
                Check::Passed(meta) => meta.clone(),
                Check::Refused(_) => None,
                Check::Unanswered(_) => self
                    .cache
                    .as_ref()
                    .and_then(|c| c.get(&self.id, META))
                    .and_then(|body| Meta::parse(&body).ok()),
            })
            .as_ref()
    }

    /// `bible`, read with `key`, kept in the user's cache, the key checked
    /// against it once a session.
    pub fn with_key(bible: &Listed, key: &str) -> ApiBible {
        ApiBible {
            settled: Some(settled()),
            ..ApiBible::new(
                &bible.id,
                &bible.abbrev,
                key,
                Arc::new(Http::new()),
                Cache::user(),
            )
        }
    }

    /// The key checked against the Bible's metadata: once a session where
    /// API.bible answered; where it didn't, once for this `ApiBible`.
    fn check(&self) -> &Check {
        self.check.get_or_init(|| {
            let at = (self.key.clone(), self.id.clone());
            if let Some(c) = self.settled.and_then(|s| s.lock().ok()?.get(&at).cloned()) {
                return c;
            }
            let check = self.ask();
            if !matches!(check, Check::Unanswered(_))
                && let Some(Ok(mut s)) = self.settled.map(Mutex::lock)
            {
                s.insert(at, check.clone());
            }
            check
        })
    }

    /// Checks the key against the Bible's metadata, and keeps that, its
    /// time the check's; deletes what's kept if API.bible refuses.
    fn ask(&self) -> Check {
        let url = format!("{}/bibles/{}", self.base, self.id);
        let (status, body) = match self.transport.get(&url, &[("api-key", &self.key)]) {
            Ok(answer) => answer,
            Err(e) => return Check::Unanswered(format!("API.bible can't be reached: {e}")),
        };
        match status {
            200 => {
                if let Some(c) = &self.cache {
                    c.put(&self.id, META, &body);
                }
                Check::Passed(Meta::parse(&body).ok())
            }
            401 | 403 | 404 => {
                self.refused(status);
                Check::Refused(match status {
                    401 => "API.bible refused the key".into(),
                    403 => format!("the key isn't licensed for the {}", self.abbrev),
                    _ => format!("the {} isn't on API.bible", self.abbrev),
                })
            }
            429 => Check::Unanswered("the key's calls for the month are spent".into()),
            s => Check::Unanswered(format!("API.bible answered {s}")),
        }
    }

    /// Deletes what's kept when API.bible refuses: a key it refuses (401),
    /// everything; a Bible it does (403, 404), that Bible's.
    fn refused(&self, status: u16) {
        if let Some(c) = &self.cache {
            let _ = match status {
                401 => c.clear(),
                _ => c.forget(&self.id),
            };
        }
    }

    /// Whether what's kept may be read now: a check passed this session,
    /// or, with no answer, within `UNCHECKED`. Why, if not.
    fn readable(&self) -> Result<(), String> {
        match self.check() {
            Check::Passed(_) => Ok(()),
            Check::Refused(why) => Err(why.clone()),
            Check::Unanswered(why) => {
                let at = self.cache.as_ref().and_then(|c| c.kept_at(&self.id, META));
                let age = at.map(|at| SystemTime::now().duration_since(at).unwrap_or_default());
                match age {
                    Some(age) if age <= UNCHECKED => Ok(()),
                    _ => Err(format!(
                        "{why}, and the {} kept here is read only within 72 hours of the key's last check",
                        self.abbrev
                    )),
                }
            }
        }
    }

    /// Whether it has `book`; `true` if that can't be told.
    fn has(&self, book: &str) -> bool {
        let books = self.books.get_or_init(|| {
            #[derive(Deserialize)]
            struct Response {
                data: Vec<Book>,
            }
            #[derive(Deserialize)]
            struct Book {
                id: String,
            }
            let url = format!("{}/bibles/{}/books", self.base, self.id);
            let body = get(self.transport.as_ref(), &url, &self.key).ok()?;
            let r: Response = serde_json::from_str(&body).ok()?;
            Some(r.data.into_iter().map(|b| b.id).collect())
        });
        books.as_ref().is_none_or(|b| b.iter().any(|b| b == book))
    }

    /// A passage's `data`: from the cache, if the key's check allows it, or
    /// from API.bible and then kept.
    fn passage(&self, id: &str) -> Result<Data, String> {
        if let Check::Refused(why) = self.check() {
            return Err(why.clone());
        }
        if let Some(data) = self
            .cache
            .as_ref()
            .and_then(|c| c.get(&self.id, &kept(id)))
            .and_then(|body| Data::parse(&body).ok())
        {
            // Unchecked too long, it isn't asked for again either: API.bible
            // that didn't answer the check won't answer that.
            return self.readable().map(|()| data);
        }
        let book = id.split('.').next().unwrap_or_default();
        if !self.has(book) {
            return Err(format!("no {book} in the {}", self.abbrev));
        }
        let url = format!("{}/bibles/{}/passages/{id}?{OPTIONS}", self.base, self.id);
        let (status, body) = self
            .transport
            .get(&url, &[("api-key", &self.key)])
            .map_err(|e| format!("API.bible can't be reached: {e}"))?;
        if matches!(status, 401 | 403) {
            self.refused(status);
        }
        match status {
            200 => {}
            401 => return Err("API.bible refused the key".into()),
            403 => return Err(format!("the key isn't licensed for the {}", self.abbrev)),
            404 => return Err(format!("the {} has no {id}", self.abbrev)),
            429 => return Err("the key's calls for the month are spent".into()),
            s => return Err(format!("API.bible answered {s}")),
        }
        let data = Data::parse(&body)?;
        if let Some(c) = &self.cache {
            c.put(&self.id, &kept(id), &body);
        }
        Ok(data)
    }
}

impl Bible for ApiBible {
    fn abbrev(&self) -> &str {
        &self.abbrev
    }

    fn licensed(&self) -> bool {
        true
    }

    fn text(&self, passage: &Passage) -> Result<Text, String> {
        let asked = requests(&passage.spans);
        let mut paragraphs = Vec::new();
        let mut given = Vec::new();
        let mut fums = Vec::new();
        let mut copyright = String::new();
        let mut counted = 0;
        let mut chapter = None;
        for &(from, to) in &asked {
            let data = self.passage(&id(passage.book, from, to))?;
            paragraphs.extend(content::paragraphs(&data.content, &mut chapter));
            // As returned: a verse printed with others may widen it. Never
            // fewer than the content marks, however the count is kept.
            counted += data.verses.max(content::verses(&data.content));
            given.push(range(&data.id).unwrap_or((from, to)));
            fums.push(data.fums);
            copyright = data.copyright;
        }
        if paragraphs.is_empty() {
            return Err(format!("no text in the {}", self.abbrev));
        }
        let reference = (given != asked)
            .then(|| super::name(passage.book).map(|n| cite(n, passage.book, &given)))
            .flatten();
        // The Bible's own notice, which may be fuller than the passage's.
        let acknowledgment = self
            .meta()
            .map(Meta::notice)
            .filter(|n| !n.is_empty())
            .unwrap_or(copyright);
        Ok(Text {
            paragraphs,
            reference,
            acknowledgment,
            fums,
            counted,
        })
    }
}

/// A passage response's `data`, and its FUMS token.
struct Data {
    id: String,
    copyright: String,
    /// How many verses it holds, as API.bible counts them.
    verses: u32,
    content: serde_json::Value,
    fums: String,
}

impl Data {
    fn parse(body: &str) -> Result<Data, String> {
        #[derive(Deserialize)]
        struct Response {
            data: Inner,
            meta: Meta,
        }
        #[derive(Deserialize)]
        struct Inner {
            id: String,
            copyright: String,
            #[serde(rename = "verseCount", default)]
            verse_count: u32,
            content: serde_json::Value,
        }
        #[derive(Deserialize)]
        struct Meta {
            #[serde(rename = "fumsToken")]
            fums_token: String,
        }
        let r: Response = serde_json::from_str(body)
            .map_err(|e| format!("API.bible's answer can't be read: {e}"))?;
        Ok(Data {
            id: r.data.id,
            copyright: r.data.copyright,
            verses: r.data.verse_count,
            content: r.data.content,
            fums: r.meta.fums_token,
        })
    }
}

/// The ranges asked for: the spans, those that touch or overlap joined, so
/// a verse is never asked for twice, nor a run in two calls.
fn requests(spans: &[Span]) -> Vec<(Verse, Verse)> {
    let mut out: Vec<(Verse, Verse)> = Vec::new();
    for s in spans {
        match out.last_mut() {
            Some((_, to)) if s.from <= (to.0, to.1 + 1) && s.from >= (to.0, 0) => {
                *to = (*to).max(s.to);
            }
            _ => out.push((s.from, s.to)),
        }
    }
    out
}

/// A passage ID: `ISA.40.1-ISA.40.11`, or `JHN.11.35`.
fn id(book: &str, from: Verse, to: Verse) -> String {
    if from == to {
        format!("{book}.{}.{}", from.0, from.1)
    } else {
        format!("{book}.{}.{}-{book}.{}.{}", from.0, from.1, to.0, to.1)
    }
}

/// The verses of a passage ID, a part of a verse (`MAT.1.6b`) read as the
/// whole verse.
fn range(id: &str) -> Option<(Verse, Verse)> {
    let verse = |s: &str| -> Option<Verse> {
        let mut parts = s.split('.').skip(1);
        let c = parts.next()?.parse().ok()?;
        let v = parts.next()?.trim_end_matches(char::is_alphabetic);
        Some((c, v.parse().ok()?))
    };
    let (a, b) = id.split_once('-').unwrap_or((id, id));
    Some((verse(a)?, verse(b)?))
}

/// A citation of `ranges` in the lectionary's way: `"Esther 8:14–17"`,
/// `"Isaiah 62:6–7, 10–12"`, `"Jude 17–25"`.
fn cite(name: &str, book: &str, ranges: &[(Verse, Verse)]) -> String {
    let one_chapter = super::ONE_CHAPTER.contains(&book);
    let mut out = format!("{name} ");
    let mut chapter = None;
    for (i, &(from, to)) in ranges.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let mut verse = |(c, v): Verse, out: &mut String| {
            if one_chapter || chapter == Some(c) {
                out.push_str(&v.to_string());
            } else {
                out.push_str(&format!("{c}:{v}"));
            }
            chapter = Some(c);
        };
        verse(from, &mut out);
        if to != from {
            out.push('–');
            verse(to, &mut out);
        }
    }
    out
}

/// Passages kept for 30 days at most: on disk, a file each, encrypted under
/// a key kept in the OS's keychain; with no keychain, in memory for the
/// session, since a key kept beside the passages would protect nothing.
/// Older ones are never read, and on disk are deleted when the cache is
/// opened.
pub struct Cache {
    dir: PathBuf,
    kept: Kept,
}

enum Kept {
    /// On disk, sealed with this cipher.
    Disk(Box<ChaCha20Poly1305>),
    /// In memory: a Bible and passage ID to when it was kept, and its body.
    Memory(Mutex<HashMap<(String, String), (SystemTime, String)>>),
}

/// The extension of a kept passage's file. Any other file in the cache,
/// such as an earlier version's plain JSON, is deleted when it's opened.
const SEALED: &str = "sealed";

/// The bytes of the nonce a sealed passage starts with.
const NONCE: usize = 12;

impl Cache {
    /// The cache in `dir`, its passages sealed under `key`, its expired
    /// ones deleted.
    pub fn open(dir: impl Into<PathBuf>, key: &[u8; 32]) -> Cache {
        let cache = Cache {
            dir: dir.into(),
            kept: Kept::Disk(Box::new(ChaCha20Poly1305::new(key.into()))),
        };
        cache.sweep();
        cache
    }

    /// A cache in memory, for `dir`, whose passages from before are
    /// deleted.
    pub fn memory(dir: impl Into<PathBuf>) -> Cache {
        let cache = Cache {
            dir: dir.into(),
            kept: Kept::Memory(Mutex::default()),
        };
        let _ = cache.clear();
        cache
    }

    /// The cache in `dir`, under the key `secrets` keeps, made on first
    /// use; in memory if `secrets` can't keep one.
    pub fn with(dir: impl Into<PathBuf>, secrets: &dyn Secrets) -> Cache {
        match cache_key(secrets) {
            Some(key) => Cache::open(dir, &key),
            None => Cache::memory(dir),
        }
    }

    /// The user's cache: `officium/api.bible` in the OS's cache folder,
    /// under a key in the OS's keychain.
    pub fn user() -> Option<Cache> {
        Some(Cache::with(
            dirs::cache_dir()?.join("officium").join("api.bible"),
            &Keychain::CACHE_KEY,
        ))
    }

    /// Deletes every passage: when the key is taken away, the terms want
    /// its content gone too.
    pub fn clear(&self) -> std::io::Result<()> {
        if let Kept::Memory(m) = &self.kept
            && let Ok(mut m) = m.lock()
        {
            m.clear();
        }
        match std::fs::remove_dir_all(&self.dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// Deletes every passage when `new` is saved in place of `old`: what
    /// was read with one key isn't another's.
    pub fn new_key(&self, old: Option<&str>, new: &str) -> std::io::Result<()> {
        match old {
            Some(old) if old == new => Ok(()),
            _ => self.clear(),
        }
    }

    /// Deletes `bible`'s passages: when the key may no longer read it.
    fn forget(&self, bible: &str) -> std::io::Result<()> {
        if let Kept::Memory(m) = &self.kept
            && let Ok(mut m) = m.lock()
        {
            m.retain(|(b, _), _| b != bible);
        }
        match std::fs::remove_dir_all(self.dir.join(bible)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// When what's kept under `id` was.
    fn kept_at(&self, bible: &str, id: &str) -> Option<SystemTime> {
        match &self.kept {
            Kept::Disk(_) => std::fs::metadata(self.path(bible, id))
                .and_then(|m| m.modified())
                .ok(),
            Kept::Memory(m) => {
                let m = m.lock().ok()?;
                Some(m.get(&(bible.to_owned(), id.to_owned()))?.0)
            }
        }
    }

    fn path(&self, bible: &str, id: &str) -> PathBuf {
        self.dir.join(bible).join(format!("{id}.{SEALED}"))
    }

    /// What's kept under `id`: a passage, or the Bible's metadata (`META`).
    fn get(&self, bible: &str, id: &str) -> Option<String> {
        let cipher = match &self.kept {
            Kept::Disk(cipher) => cipher,
            Kept::Memory(m) => {
                let m = m.lock().ok()?;
                let (kept, body) = m.get(&(bible.to_owned(), id.to_owned()))?;
                let age = SystemTime::now().duration_since(*kept).unwrap_or_default();
                return (age <= KEEP).then(|| body.clone());
            }
        };
        let path = self.path(bible, id);
        if expired(&path) {
            return None;
        }
        let sealed = std::fs::read(&path).ok()?;
        let body = sealed.split_at_checked(NONCE).and_then(|(nonce, msg)| {
            let nonce: [u8; NONCE] = nonce.try_into().ok()?;
            cipher
                .decrypt(
                    &nonce.into(),
                    Payload {
                        msg,
                        aad: &aad(bible, id),
                    },
                )
                .ok()
        });
        match body.and_then(|b| String::from_utf8(b).ok()) {
            Some(body) => Some(body),
            // Sealed under another key, or not sealed at all: as if expired.
            None => {
                let _ = std::fs::remove_file(path);
                None
            }
        }
    }

    /// Keeps a passage; a cache that can't be written to is no cache.
    fn put(&self, bible: &str, id: &str, body: &str) {
        let cipher = match &self.kept {
            Kept::Disk(cipher) => cipher,
            Kept::Memory(m) => {
                if let Ok(mut m) = m.lock() {
                    m.insert(
                        (bible.to_owned(), id.to_owned()),
                        (SystemTime::now(), body.to_owned()),
                    );
                }
                return;
            }
        };
        let mut nonce = [0u8; NONCE];
        getrandom::fill(&mut nonce).expect("the OS gives random bytes");
        let Ok(msg) = cipher.encrypt(
            &nonce.into(),
            Payload {
                msg: body.as_bytes(),
                aad: &aad(bible, id),
            },
        ) else {
            return;
        };
        let path = self.path(bible, id);
        if let Some(dir) = path.parent()
            && std::fs::create_dir_all(dir).is_ok()
        {
            let _ = std::fs::write(path, [&nonce[..], &msg].concat());
        }
    }

    /// Deletes what's expired, and what isn't a sealed passage.
    fn sweep(&self) {
        let Ok(bibles) = std::fs::read_dir(&self.dir) else {
            return;
        };
        for bible in bibles.flatten() {
            let Ok(files) = std::fs::read_dir(bible.path()) else {
                continue;
            };
            for f in files.flatten() {
                let path = f.path();
                if expired(&path) || path.extension().is_none_or(|e| e != SEALED) {
                    let _ = std::fs::remove_file(path);
                }
            }
        }
    }
}

/// What a sealed passage is bound to: its Bible and ID, so one file can't
/// stand in for another.
fn aad(bible: &str, id: &str) -> Vec<u8> {
    format!("{bible}/{id}").into_bytes()
}

/// The cache's key, from `secrets`: made and kept there if there's none,
/// or none that can be read. `None` if it can't be kept.
fn cache_key(secrets: &dyn Secrets) -> Option<[u8; 32]> {
    let kept = secrets.get().ok()?.and_then(|hex| unhex(&hex));
    if kept.is_some() {
        return kept;
    }
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).expect("the OS gives random bytes");
    secrets.set(&hex(&key)).ok()?;
    // Kept only if it reads back: some keychains take a secret and lose it.
    (secrets.get().ok()?.and_then(|h| unhex(&h)) == Some(key)).then_some(key)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<[u8; 32]> {
    let s = s.as_bytes();
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, pair) in s.chunks(2).enumerate() {
        out[i] = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(out)
}

/// Whether a kept passage is past 30 days, or can't be dated.
fn expired(path: &Path) -> bool {
    let modified = std::fs::metadata(path).and_then(|m| m.modified());
    match modified.map(|m| SystemTime::now().duration_since(m)) {
        Ok(Ok(age)) => age > KEEP,
        // Written in the future: a clock moved back.
        Ok(Err(_)) => false,
        Err(_) => true,
    }
}

/// API.bible's fair-use reporting: each lesson's FUMS tokens, sent every
/// time it's shown or exported, from this device, in this session.
pub struct Fums {
    transport: Arc<dyn Transport>,
    device: String,
    session: String,
}

impl Fums {
    /// Reporting for `device`, the ID kept for the device's lifetime
    /// (`Settings::device_id`), in a session of its own.
    pub fn new(device: &str, transport: Arc<dyn Transport>) -> Fums {
        Fums {
            transport,
            device: device.into(),
            session: random_id(),
        }
    }

    /// Reports `tokens`, in one request; none, no request.
    pub fn report(&self, tokens: &[String]) -> Result<(), String> {
        if tokens.is_empty() {
            return Ok(());
        }
        let mut url = format!("{FUMS}?");
        for t in tokens {
            url.push_str(&format!("t={}&", encode(t)));
        }
        url.push_str(&format!(
            "dId={}&sId={}",
            encode(&self.device),
            encode(&self.session)
        ));
        match self.transport.get(&url, &[])? {
            (200..=299, _) => Ok(()),
            (s, _) => Err(format!("FUMS answered {s}")),
        }
    }
}

/// A new random ID: 32 hex digits.
pub fn random_id() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the OS gives random bytes");
    hex(&bytes)
}

/// `s` for a URL's query.
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests;
