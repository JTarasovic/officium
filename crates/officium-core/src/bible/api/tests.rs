//! API.bible through a mock: made-up text, never a translation's.

use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::json;

use super::*;
use crate::bible::runs::marked;
use crate::bible::{Chain, Form, Rv, cite};

/// A request: its URL and headers.
type Request = (String, Vec<(String, String)>);

/// API.bible as a test plays it: passages by ID, every request kept.
#[derive(Default)]
struct Mock {
    /// A passage ID asked for, and what's answered: a status, and the ID
    /// and content given.
    passages: HashMap<String, (u16, String, serde_json::Value)>,
    requests: Mutex<Vec<Request>>,
    offline: bool,
    /// The Bible's books; `None`, they aren't answered.
    books: Option<Vec<&'static str>>,
    /// How a Bible's metadata, the key's check, is answered: its metadata,
    /// or with this status.
    check: Option<u16>,
}

impl Mock {
    fn with(mut self, asked: &str, given: &str, content: serde_json::Value) -> Mock {
        self.passages
            .insert(asked.into(), (200, given.into(), content));
        self
    }

    fn failing(mut self, asked: &str, status: u16) -> Mock {
        self.passages
            .insert(asked.into(), (status, asked.into(), json!([])));
        self
    }

    fn books(mut self, books: &[&'static str]) -> Mock {
        self.books = Some(books.to_vec());
        self
    }

    /// The key's check answered with `status`.
    fn checked(mut self, status: u16) -> Mock {
        self.check = Some(status);
        self
    }

    fn offline() -> Mock {
        Mock {
            offline: true,
            ..Mock::default()
        }
    }

    /// What's asked for, by URL: passages and FUMS reports, not the Bible's
    /// books or metadata.
    fn urls(&self) -> Vec<String> {
        let r = self.requests.lock().unwrap();
        r.iter()
            .map(|(u, _)| u.clone())
            .filter(|u| !u.ends_with("/books") && !is_meta(u))
            .collect()
    }

    /// How many times the key was checked.
    fn checks(&self) -> usize {
        let r = self.requests.lock().unwrap();
        r.iter().filter(|(u, _)| is_meta(u)).count()
    }
}

/// Whether `url` asks for a Bible's metadata: `/bibles/{id}`.
fn is_meta(url: &str) -> bool {
    url.strip_prefix(BASE)
        .and_then(|p| p.strip_prefix("/bibles/"))
        .is_some_and(|id| !id.contains(['/', '?']))
}

impl Transport for Mock {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<(u16, String), String> {
        self.requests.lock().unwrap().push((
            url.into(),
            headers
                .iter()
                .map(|(k, v)| ((*k).into(), (*v).into()))
                .collect(),
        ));
        if self.offline {
            return Err("offline".into());
        }
        if url.starts_with(FUMS) {
            return Ok((200, String::new()));
        }
        if is_meta(url) {
            return Ok(match self.check {
                Some(status) => (status, "{}".into()),
                None => (200, meta().to_string()),
            });
        }
        if url.ends_with("/books") {
            return Ok(match &self.books {
                Some(b) => {
                    let data: Vec<_> = b.iter().map(|id| json!({ "id": id })).collect();
                    (200, json!({ "data": data }).to_string())
                }
                None => (404, "{}".into()),
            });
        }
        if url.ends_with("/bibles?language=eng") {
            let body = json!({ "data": [
                { "id": "b", "abbreviation": "MUV", "abbreviationLocal": "MUV",
                    "name": "Made-Up Version", "nameLocal": "Made-Up Version" },
                { "id": "a", "abbreviation": "AMV", "abbreviationLocal": "",
                    "name": "Another Made-Up Version" },
            ]});
            return Ok((200, body.to_string()));
        }
        let asked = url
            .split("/passages/")
            .nth(1)
            .and_then(|r| r.split('?').next())
            .unwrap_or_default();
        let Some((status, given, content)) = self.passages.get(asked) else {
            return Ok((404, "{}".into()));
        };
        let body = json!({
            "data": {
                "id": given,
                "orgId": given,
                "reference": "made up",
                "content": content,
                "verseCount": 1,
                "copyright": "Made-Up Version © 2026. All rights reserved."
            },
            "meta": { "fumsToken": format!("token+{asked}") }
        });
        Ok((*status, body.to_string()))
    }
}

fn para(style: &str, items: serde_json::Value) -> serde_json::Value {
    json!({ "type": "tag", "name": "para", "attrs": { "style": style }, "items": items })
}

fn text(t: &str) -> serde_json::Value {
    json!({ "type": "text", "text": t, "attrs": { "verseId": "X.1.1" } })
}

fn prose(t: &str) -> serde_json::Value {
    para("p", json!([text(t)]))
}

fn bible(mock: &Arc<Mock>, cache: Option<Cache>) -> ApiBible {
    ApiBible::new("made-up", "MUV", "made-up key", mock.clone(), cache)
}

fn passage(c: &str) -> Passage {
    cite(c).unwrap().passage.unwrap()
}

#[test]
fn asks_for_the_passage_with_the_key() {
    let mock = Arc::new(Mock::default().with("JHN.11.35", "JHN.11.35", json!([prose("Made up.")])));
    let t = bible(&mock, None).text(&passage("John 11:35")).unwrap();
    assert_eq!(
        marked(&t.paragraphs),
        [(Form::Prose, vec!["Made up.".to_owned()])]
    );
    assert_eq!(t.reference, None);
    assert_eq!(
        t.acknowledgment,
        "Made-Up Version © 2026. Used by permission of the Made-Up Society."
    );
    assert_eq!(t.fums, ["token+JHN.11.35"]);
    let r = mock.requests.lock().unwrap();
    let (url, headers) = r.iter().find(|(u, _)| u.contains("/passages/")).unwrap();
    assert!(
        url.starts_with("https://rest.api.bible/v1/bibles/made-up/passages/JHN.11.35?"),
        "{url}"
    );
    for opt in [
        "content-type=json",
        "include-notes=false",
        "include-titles=true",
        "include-verse-numbers=true",
        "include-verse-spans=true",
        "use-org-id=true",
    ] {
        assert!(url.contains(opt), "{url}: {opt}");
    }
    assert_eq!(headers, &[("api-key".to_owned(), "made-up key".to_owned())]);
}

/// A verse tag as API.bible gives it: its number as text.
fn verse(sid: &str, number: &str) -> serde_json::Value {
    json!({ "type": "tag", "name": "verse",
        "attrs": { "number": number, "style": "v", "sid": sid },
        "items": [{ "type": "text", "text": number }] })
}

/// The text as it's returned: its headings, its verse numbers (a bridged
/// verse's both, a new chapter's with the chapter), the Divine Name as
/// it's spelled; notes and references left out, spaces collapsed.
#[test]
fn content_is_kept_as_returned() {
    let nd = json!({ "type": "tag", "name": "char", "attrs": { "style": "nd" },
        "items": [text("Lord")] });
    let note = json!({ "type": "tag", "name": "note", "items": [text("a note")] });
    let content = json!([
        para("ms1", json!([text("A Part")])),
        para("s1", json!([text("A  heading")])),
        para("r", json!([text("(A reference)")])),
        para(
            "p",
            json!([verse("X 1:1", "1"), text("One "), note, text(" two,")])
        ),
        para(
            "nb",
            json!([text("carried on. "), verse("X 1:2", "2"), text("Two.")])
        ),
        para(
            "q1",
            json!([verse("X 1:3-4", "3-4"), text("The "), nd, text(" sings,")])
        ),
        para("q2", json!([text("  and   so on.")])),
        para("b", json!([])),
        para("d", json!([text("A psalm's title")])),
        para("q1", json!([verse("X 2:1", "1"), text("Again.")])),
        para("m", json!([text("Prose again.")])),
    ]);
    let mut chapter = None;
    assert_eq!(
        marked(&content::paragraphs(&content, &mut chapter)),
        [
            (Form::Heading, vec!["A Part".to_owned()]),
            (Form::Heading, vec!["A heading".to_owned()]),
            (
                Form::Prose,
                vec!["[1]One two, carried on. [2]Two.".to_owned()]
            ),
            (
                Form::Poetry,
                vec!["[3-4]The {Lord} sings,".to_owned(), "and so on.".to_owned()]
            ),
            (Form::Heading, vec!["A psalm's title".to_owned()]),
            (Form::Poetry, vec!["[2:1]Again.".to_owned()]),
            (Form::Prose, vec!["Prose again.".to_owned()]),
        ]
    );
    // The next passage of the lesson goes on from the chapter it ended in.
    let next = json!([para("p", json!([verse("X 2:5", "5"), text("Five.")]))]);
    assert_eq!(
        marked(&content::paragraphs(&next, &mut chapter)),
        [(Form::Prose, vec!["[5]Five.".to_owned()])]
    );
    let next = json!([para("p", json!([verse("X 3:1", "1"), text("Three.")]))]);
    assert_eq!(
        marked(&content::paragraphs(&next, &mut chapter)),
        [(Form::Prose, vec!["[3:1]Three.".to_owned()])]
    );
}
#[test]
fn a_widened_passage_is_cited_as_given() {
    let mock = Arc::new(Mock::default().with(
        "EST.8.15-EST.8.17",
        "EST.8.14-EST.8.17",
        json!([prose("Made up.")]),
    ));
    let t = bible(&mock, None).text(&passage("Esth 8:15–17")).unwrap();
    assert_eq!(t.reference.as_deref(), Some("Esther 8:14–17"));
}

#[test]
fn separate_verses_are_separate_requests_and_touching_ones_one() {
    let mock = Arc::new(
        Mock::default()
            .with(
                "ISA.62.6-ISA.62.7",
                "ISA.62.6-ISA.62.7",
                json!([prose("One.")]),
            )
            .with(
                "ISA.62.10-ISA.62.12",
                "ISA.62.10-ISA.62.12",
                json!([prose("Two.")]),
            )
            .with(
                "GEN.14.1-GEN.14.24",
                "GEN.14.1-GEN.14.24",
                json!([prose("Three.")]),
            )
            .with(
                "LUK.1.39-LUK.1.56",
                "LUK.1.39-LUK.1.56",
                json!([prose("Four.")]),
            ),
    );
    let b = bible(&mock, None);
    let t = b.text(&passage("Isa 62:6–7, 10–12")).unwrap();
    assert_eq!(t.paragraphs.len(), 2);
    assert_eq!(t.reference, None);
    assert_eq!(t.fums.len(), 2);
    b.text(&passage("Gen 14:(1–7)8–24")).unwrap();
    b.text(&passage("Luke 1:39–48a(48b–56)")).unwrap();
    assert_eq!(mock.urls().len(), 4);
}

#[test]
fn ranges_are_cited_in_the_lectionarys_way() {
    assert_eq!(
        cite_ranges("Isaiah", "ISA", &[((62, 6), (62, 7)), ((62, 10), (62, 12))]),
        "Isaiah 62:6–7, 10–12"
    );
    assert_eq!(
        cite_ranges("John", "JHN", &[((7, 53), (8, 11))]),
        "John 7:53–8:11"
    );
    assert_eq!(
        cite_ranges("Jude", "JUD", &[((1, 17), (1, 25))]),
        "Jude 17–25"
    );
    assert_eq!(range("MAT.1.6b-MAT.1.11"), Some(((1, 6), (1, 11))));
    assert_eq!(range("JHN.11.35"), Some(((11, 35), (11, 35))));
}

fn cite_ranges(name: &str, book: &str, ranges: &[(Verse, Verse)]) -> String {
    super::cite(name, book, ranges)
}

#[test]
fn a_kept_passage_is_read_from_the_cache_for_30_days() {
    let dir = tempfile::tempdir().unwrap();
    let mock = Arc::new(Mock::default().with("JHN.11.35", "JHN.11.35", json!([prose("Made up.")])));
    let b = bible(&mock, Some(Cache::open(dir.path(), &KEY)));
    let first = b.text(&passage("John 11:35")).unwrap();
    let again = b.text(&passage("John 11:35")).unwrap();
    assert_eq!(first, again);
    assert_eq!(mock.urls().len(), 1);

    // Past 30 days, it's asked for again; and a cache opened deletes it.
    let path = dir.path().join("made-up").join("JHN.11.35~2.sealed");
    let old = SystemTime::now() - KEEP - Duration::from_secs(60);
    let age = |p: &Path| {
        std::fs::File::options()
            .write(true)
            .open(p)
            .unwrap()
            .set_modified(old)
            .unwrap()
    };
    age(&path);
    b.text(&passage("John 11:35")).unwrap();
    assert_eq!(mock.urls().len(), 2);
    age(&path);
    Cache::open(dir.path(), &KEY);
    assert!(!path.exists());

    b.text(&passage("John 11:35")).unwrap();
    Cache::open(dir.path(), &KEY).clear().unwrap();
    assert!(!dir.path().join("made-up").exists());
}

const KEY: [u8; 32] = [7; 32];

/// A passage is kept sealed: it reads back under its key, and under another
/// it's a miss, and deleted. Files that aren't sealed passages, an earlier
/// version's JSON, are deleted when the cache is opened.
#[test]
fn a_kept_passage_is_sealed() {
    let dir = tempfile::tempdir().unwrap();
    let mock = Arc::new(Mock::default().with("JHN.11.35", "JHN.11.35", json!([prose("Made up.")])));
    let b = bible(&mock, Some(Cache::open(dir.path(), &KEY)));
    b.text(&passage("John 11:35")).unwrap();
    let path = dir.path().join("made-up").join("JHN.11.35~2.sealed");
    let sealed = std::fs::read(&path).unwrap();
    assert!(
        !String::from_utf8_lossy(&sealed).contains("Made up"),
        "the text isn't kept as it came"
    );
    // Moved to another passage's place, it isn't read there.
    let other = dir.path().join("made-up").join("JHN.11.36~2.sealed");
    std::fs::copy(&path, &other).unwrap();
    assert!(
        Cache::open(dir.path(), &KEY)
            .get("made-up", "JHN.11.36~2")
            .is_none()
    );
    assert!(!other.exists());

    assert!(
        Cache::open(dir.path(), &KEY)
            .get("made-up", "JHN.11.35~2")
            .is_some()
    );
    assert!(
        Cache::open(dir.path(), &[8; 32])
            .get("made-up", "JHN.11.35~2")
            .is_none()
    );
    assert!(!path.exists(), "a passage that can't be opened is deleted");

    let plain = dir.path().join("made-up").join("JHN.11.35.json");
    std::fs::write(&plain, "{}").unwrap();
    Cache::open(dir.path(), &KEY);
    assert!(!plain.exists());
}

/// A keychain in memory, or none.
struct Secret(Option<Mutex<Option<String>>>);

impl Secrets for Secret {
    fn get(&self) -> Result<Option<String>, String> {
        let s = self.0.as_ref().ok_or("no keychain")?;
        Ok(s.lock().unwrap().clone())
    }
    fn set(&self, secret: &str) -> Result<(), String> {
        let s = self.0.as_ref().ok_or("no keychain")?;
        *s.lock().unwrap() = Some(secret.into());
        Ok(())
    }
    fn delete(&self) -> Result<(), String> {
        Ok(())
    }
}

/// The cache's key is made once and kept; with no keychain, passages are
/// kept in memory, and none on disk.
#[test]
fn the_caches_key_is_kept_in_the_keychain_or_theres_no_disk_cache() {
    let keychain = Secret(Some(Mutex::default()));
    let key = cache_key(&keychain).unwrap();
    assert_eq!(cache_key(&keychain), Some(key));
    *keychain.0.as_ref().unwrap().lock().unwrap() = Some("not a key".into());
    assert_ne!(cache_key(&keychain), Some(key), "a new one");

    let dir = tempfile::tempdir().unwrap();
    let mock = Arc::new(Mock::default().with("JHN.11.35", "JHN.11.35", json!([prose("Made up.")])));
    let b = bible(&mock, Some(Cache::with(dir.path(), &keychain)));
    b.text(&passage("John 11:35")).unwrap();
    assert!(
        dir.path()
            .join("made-up")
            .join("JHN.11.35~2.sealed")
            .exists()
    );

    let b = bible(&mock, Some(Cache::with(dir.path(), &Secret(None))));
    assert!(!dir.path().exists(), "what was on disk is deleted");
    b.text(&passage("John 11:35")).unwrap();
    b.text(&passage("John 11:35")).unwrap();
    assert_eq!(mock.urls().len(), 2, "the second from memory");
    assert!(!dir.path().exists());
}

#[test]
fn failures_say_why_and_the_chain_falls_back_to_the_rv() {
    let mock = Arc::new(
        Mock::default()
            .failing("JHN.11.35", 401)
            .failing("JHN.11.36", 403)
            .failing("JHN.11.37", 429),
    );
    let b = bible(&mock, None);
    let why = |c| b.text(&passage(c)).unwrap_err();
    assert_eq!(why("John 11:35"), "API.bible refused the key");
    assert_eq!(why("John 11:36"), "the key isn't licensed for the MUV");
    assert_eq!(why("John 11:37"), "the key's calls for the month are spent");
    assert_eq!(why("John 11:38"), "the MUV has no JHN.11.38");

    let offline = Arc::new(Mock::offline());
    let chain = Chain::new(vec![Arc::new(bible(&offline, None)), Arc::new(Rv)]);
    let found = chain.find(&passage("John 11:35"));
    assert!(found.fell_back);
    assert_eq!(
        found.text.unwrap().0.paragraphs[0].lines[0].words(),
        "Jesus wept."
    );
    assert_eq!(
        found.passed,
        [(
            "MUV".to_owned(),
            "API.bible can't be reached: offline".to_owned()
        )]
    );
}

#[test]
fn fums_tokens_are_reported_in_one_request() {
    let mock = Arc::new(Mock::default());
    let fums = Fums::new("device", mock.clone());
    fums.report(&[]).unwrap();
    assert!(mock.urls().is_empty());
    fums.report(&["a+b/c=".into(), "d".into()]).unwrap();
    let urls = mock.urls();
    assert_eq!(urls.len(), 1);
    let session = &fums.session;
    assert_eq!(session.len(), 32);
    assert_eq!(
        urls[0],
        format!("https://fums.api.bible/f3?t=a%2Bb%2Fc%3D&t=d&dId=device&sId={session}")
    );
    assert_ne!(Fums::new("device", mock.clone()).session, *session);
}

/// API.bible as it answers any passage: made-up text, its verses counted
/// as asked, within a chapter.
struct Anything;

impl Transport for Anything {
    fn get(&self, url: &str, _: &[(&str, &str)]) -> Result<(u16, String), String> {
        if url.ends_with("/books") {
            return Ok((404, "{}".into()));
        }
        if url.ends_with("/bibles/made-up") {
            return Ok((200, meta().to_string()));
        }
        let asked = url
            .split("/passages/")
            .nth(1)
            .unwrap()
            .split('?')
            .next()
            .unwrap();
        let ((_, from), (_, to)) = range(asked).unwrap();
        let body = json!({
            "data": { "id": asked, "copyright": "Made-Up Version © 2026.",
                "content": [prose("Made up.")], "verseCount": to - from + 1 },
            "meta": { "fumsToken": format!("t-{asked}") }
        });
        Ok((200, body.to_string()))
    }
}

/// What API.bible says of the made-up Bible: its notice, and a fuller one,
/// with the rights holder's link, in its `info`.
fn meta() -> serde_json::Value {
    json!({ "data": {
        "id": "made-up", "name": "Made-Up Version", "nameLocal": "Made-Up Version",
        "abbreviation": "MUV", "abbreviationLocal": "MUV",
        "copyright": "Made-Up Version © 2026.",
        "info": "<p>Made-Up Version © 2026. Used by permission of the <a href=\"https://made-up.example/?a=1&amp;b=2\">Made-Up&nbsp;Society</a>.</p>"
    }})
}

/// A Bible on API.bible that answers any passage.
fn anything() -> Arc<ApiBible> {
    Arc::new(ApiBible::new(
        "made-up",
        "MUV",
        "k",
        Arc::new(Anything),
        None,
    ))
}

/// A service read from a Bible on API.bible carries its tokens, and its
/// acknowledgment is the translation's copyright.
#[test]
fn a_service_carries_its_tokens_and_the_copyright() {
    use crate::calendar::{Date, Day};
    use crate::propers::Propers;
    use crate::service::{Choices, Office, Template, services, tags_of};

    let day = Day::of(Date::new(2026, 12, 28).unwrap());
    let template = Template::parse(services::MORNING_PRAYER_2).unwrap();
    let chain = Chain::new(vec![anything(), Arc::new(Rv)]);
    let service = template.build(
        &tags_of(&day),
        &Choices::from([("officiant".to_owned(), "lay".to_owned())]),
        &Propers::new(day, Office::Morning, chain),
    );
    assert_eq!(service.fums().len(), 2, "{:?}", service.fums());
    let acks = service.acknowledgments();
    let notice = "Made-Up Version © 2026. Used by permission of the Made-Up Society.";
    let at = acks.iter().position(|a| a == notice).expect("{acks:?}");
    assert_eq!(acks[at + 1], CITATION, "after the notice");

    // With no text from API.bible, neither.
    let day = Day::of(Date::new(2026, 12, 28).unwrap());
    let service = template.build(
        &tags_of(&day),
        &Choices::from([("officiant".to_owned(), "lay".to_owned())]),
        &Propers::new(day, Office::Morning, Chain::default()),
    );
    let acks = service.acknowledgments();
    assert!(!acks.contains(&CITATION.to_owned()), "{acks:?}");
    assert!(!acks.iter().any(|a| a.contains("Made-Up")), "{acks:?}");
}

/// A Bible's metadata: its notice, read as text, the fuller one where its
/// `info` holds the `copyright` and more; the rights holder's link; kept in
/// the cache.
#[test]
fn a_bibles_notice_is_from_its_metadata() {
    let m = Meta::parse(&meta().to_string()).unwrap();
    assert_eq!(m.copyright, "Made-Up Version © 2026.");
    assert_eq!(
        m.notice(),
        "Made-Up Version © 2026. Used by permission of the Made-Up Society."
    );
    assert_eq!(m.link.as_deref(), Some("https://made-up.example/?a=1&b=2"));
    let short = Meta {
        info: "A translation for everyone.".into(),
        ..m.clone()
    };
    assert_eq!(short.notice(), "Made-Up Version © 2026.");

    let dir = tempfile::tempdir().unwrap();
    let b = ApiBible::new(
        "made-up",
        "MUV",
        "k",
        Arc::new(Anything),
        Some(Cache::open(dir.path(), &KEY)),
    );
    assert_eq!(b.meta(), Some(&m));
    let offline = Arc::new(Mock::offline());
    let b = ApiBible::new(
        "made-up",
        "MUV",
        "k",
        offline.clone(),
        Some(Cache::open(dir.path(), &KEY)),
    );
    assert_eq!(b.meta(), Some(&m), "from the cache");
    assert_eq!(offline.checks(), 1);
    assert!(offline.urls().is_empty());
}

/// A cached passage, read once from API.bible with `mock`, into `dir`.
fn kept(dir: &Path) {
    let mock = Arc::new(Mock::default().with("JHN.11.35", "JHN.11.35", json!([prose("Made up.")])));
    bible(&mock, Some(Cache::open(dir, &KEY)))
        .text(&passage("John 11:35"))
        .unwrap();
    assert!(dir.join("made-up").join("JHN.11.35~2.sealed").exists());
}

/// A key API.bible refuses at the check has everything kept deleted, and
/// nothing more is asked for with it.
#[test]
fn a_refused_key_deletes_whats_kept() {
    let dir = tempfile::tempdir().unwrap();
    kept(dir.path());
    let refused = Arc::new(Mock::default().checked(401));
    let b = bible(&refused, Some(Cache::open(dir.path(), &KEY)));
    assert_eq!(
        b.text(&passage("John 11:35")).unwrap_err(),
        "API.bible refused the key"
    );
    assert!(!dir.path().exists());
    assert!(refused.urls().is_empty(), "{:?}", refused.urls());
    assert_eq!(b.meta(), None);
}

/// A Bible the key may no longer read has its passages deleted, and no
/// other's.
#[test]
fn a_withdrawn_bible_deletes_its_passages() {
    for (status, why) in [
        (403, "the key isn't licensed for the MUV"),
        (404, "the MUV isn't on API.bible"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        kept(dir.path());
        Cache::open(dir.path(), &KEY).put("other", "JHN.11.35~2", "{}");
        let withdrawn = Arc::new(Mock::default().checked(status));
        let b = bible(&withdrawn, Some(Cache::open(dir.path(), &KEY)));
        assert_eq!(b.text(&passage("John 11:35")).unwrap_err(), why);
        assert!(!dir.path().join("made-up").exists());
        assert!(dir.path().join("other").join("JHN.11.35~2.sealed").exists());
    }
}

/// Offline, what's kept is read within 72 hours of the last check that
/// passed; past them, the lesson is the RV's, and says why.
#[test]
fn offline_whats_kept_is_read_for_72_hours() {
    let dir = tempfile::tempdir().unwrap();
    kept(dir.path());
    let offline = Arc::new(Mock::offline());
    let b = bible(&offline, Some(Cache::open(dir.path(), &KEY)));
    assert_eq!(
        b.text(&passage("John 11:35")).unwrap().paragraphs[0].lines[0].words(),
        "Made up."
    );

    let checked = dir.path().join("made-up").join("bible.sealed");
    std::fs::File::options()
        .write(true)
        .open(&checked)
        .unwrap()
        .set_modified(SystemTime::now() - UNCHECKED - Duration::from_secs(60))
        .unwrap();
    let chain = Chain::new(vec![
        Arc::new(bible(&offline, Some(Cache::open(dir.path(), &KEY)))),
        Arc::new(Rv),
    ]);
    let found = chain.find(&passage("John 11:35"));
    assert_eq!(found.text.unwrap().1.abbrev(), "RV");
    assert_eq!(
        found.passed,
        [(
            "MUV".to_owned(),
            "API.bible can't be reached: offline, and the MUV kept here is read only \
             within 72 hours of the key's last check"
                .to_owned()
        )]
    );
    assert!(offline.urls().is_empty(), "nothing but the checks");
    assert!(
        dir.path().join("made-up").exists(),
        "kept, for when it's back"
    );

    // A check that passes again makes it readable again.
    let online = Arc::new(Mock::default());
    let b = bible(&online, Some(Cache::open(dir.path(), &KEY)));
    b.text(&passage("John 11:35")).unwrap();
    assert!(online.urls().is_empty(), "from the cache");
}

/// A passage API.bible refuses deletes what's kept the same way: a key it
/// refuses, everything; a Bible, that Bible's.
#[test]
fn a_refused_passage_deletes_whats_kept() {
    let dir = tempfile::tempdir().unwrap();
    kept(dir.path());
    Cache::open(dir.path(), &KEY).put("other", "JHN.11.35~2", "{}");
    let mock = Arc::new(Mock::default().failing("JHN.11.36", 403));
    let b = bible(&mock, Some(Cache::open(dir.path(), &KEY)));
    b.text(&passage("John 11:36")).unwrap_err();
    assert!(!dir.path().join("made-up").exists());
    assert!(dir.path().join("other").exists());

    let mock = Arc::new(Mock::default().failing("JHN.11.36", 401));
    let b = bible(&mock, Some(Cache::open(dir.path(), &KEY)));
    b.text(&passage("John 11:36")).unwrap_err();
    assert!(!dir.path().exists());
}

/// A new key deletes what the old one read; the same key saved again
/// doesn't.
#[test]
fn a_new_key_deletes_whats_kept() {
    let dir = tempfile::tempdir().unwrap();
    kept(dir.path());
    let cache = Cache::open(dir.path(), &KEY);
    cache.new_key(Some("made-up key"), "made-up key").unwrap();
    assert!(dir.path().join("made-up").exists());
    cache.new_key(Some("made-up key"), "another key").unwrap();
    assert!(!dir.path().exists());
    kept(dir.path());
    cache.new_key(None, "made-up key").unwrap();
    assert!(!dir.path().exists());
}

/// The key is checked once a session where API.bible answers; where it
/// doesn't, again the next time a service is put together.
#[test]
fn the_key_is_checked_once_a_session() {
    let settled: &'static Settled = Box::leak(Box::default());
    let checked = |mock: &Arc<Mock>| {
        let b = ApiBible {
            settled: Some(settled),
            ..bible(mock, None)
        };
        b.text(&passage("John 11:35")).ok();
        b.text(&passage("John 11:35")).ok();
    };
    let offline = Arc::new(Mock::offline());
    checked(&offline);
    checked(&offline);
    assert_eq!(offline.checks(), 2);

    let mock = Arc::new(Mock::default().with("JHN.11.35", "JHN.11.35", json!([prose("Made up.")])));
    checked(&mock);
    checked(&mock);
    assert_eq!(mock.checks(), 1);

    let refused = Arc::new(Mock::default().checked(401));
    let other = |mock: &Arc<Mock>| ApiBible {
        settled: Some(settled),
        ..ApiBible::new("made-up", "MUV", "another key", mock.clone(), None)
    };
    other(&refused).text(&passage("John 11:35")).unwrap_err();
    other(&refused).text(&passage("John 11:35")).unwrap_err();
    assert_eq!(refused.checks(), 1, "the refusal settled too");
}

/// A service whose lessons fell back says why, each reason once.
#[test]
fn a_service_says_why_its_lessons_fell_back() {
    use crate::calendar::Date;
    use crate::order::Order;

    let offline = Arc::new(Mock::offline());
    let chain = Chain::new(vec![Arc::new(bible(&offline, None)), Arc::new(Rv)]);
    let service = Order::new(Date::new(2026, 12, 28).unwrap(), "lay").service(chain);
    assert_eq!(
        service.passed(),
        ["MUV: API.bible can't be reached: offline"]
    );
    assert!(service.fums().is_empty());
}

/// A document prints 100 verses of API.bible's text at most: a lesson that
/// would take it past them is from the RV, and one after it that fits is
/// API.bible's again.
#[test]
fn a_document_prints_100_verses_of_api_bibles_text_at_most() {
    use crate::calendar::{Date, Day};
    use crate::propers::Propers;
    use crate::service::{Block, Lection, Office};

    let propers = Propers::new(
        Day::of(Date::new(2026, 12, 28).unwrap()),
        Office::Morning,
        Chain::new(vec![anything(), Arc::new(Rv)]),
    );
    let cite = |typed| match propers.reading(typed, Lection::First, None) {
        Block::Lesson { cite, passed, .. } => (cite, passed),
        b => panic!("{b:?}"),
    };
    assert_eq!(cite("Gen 1:1-31").0, "Genesis 1:1–31");
    assert_eq!(cite("Gen 2:1-25").0, "Genesis 2:1–25");
    assert_eq!(cite("Gen 3:1-24").0, "Genesis 3:1–24", "80 verses");
    assert_eq!(
        cite("Gen 4:1-26"),
        (
            "Genesis 4:1–26 (RV)".to_owned(),
            vec![
                "MUV: Genesis 4:1–26 would take the document past API.bible's 100 verses"
                    .to_owned()
            ]
        )
    );
    assert_eq!(cite("Gen 5:1-20").0, "Genesis 5:1–20", "100 verses");
    assert_eq!(cite("Gen 6:1").0, "Genesis 6:1 (RV)");
}

#[test]
fn verses_are_counted_as_marked() {
    let v = |id: &str, org: serde_json::Value| json!({ "type": "text", "text": "x", "attrs": { "verseId": id, "verseOrgIds": org } });
    let content = json!([
        para(
            "p",
            json!([v("X.1.1", json!(["X.1.1"])), v("X.1.1", json!(["X.1.1"]))])
        ),
        para("p", json!([v("X.1.2-3", json!(["X.1.2", "X.1.3"]))])),
        para(
            "q1",
            json!([{ "type": "text", "text": "x", "attrs": { "verseId": "X.1.4" } }])
        ),
    ]);
    assert_eq!(content::verses(&content), 4);
    let mock = Arc::new(Mock::default().with("JHN.11.35", "JHN.11.35", json!([prose("Made up.")])));
    let t = bible(&mock, None).text(&passage("John 11:35")).unwrap();
    assert_eq!(t.counted, 1);
}

/// A key lists the English Bibles it's licensed for, by name.
#[test]
fn a_key_lists_its_bibles() {
    let mock = Mock::default();
    let listed = bibles(BASE, "made-up key", &mock).unwrap();
    assert_eq!(
        listed.iter().map(Listed::label).collect::<Vec<_>>(),
        ["Another Made-Up Version (AMV)", "Made-Up Version (MUV)"]
    );
    assert_eq!(listed[1].id, "b");
    let r = mock.requests.lock().unwrap();
    assert_eq!(r[0].0, "https://rest.api.bible/v1/bibles?language=eng");
    assert_eq!(r[0].1, [("api-key".to_owned(), "made-up key".to_owned())]);
    let offline = Mock::offline();
    assert!(bibles(BASE, "k", &offline).is_err());
}

/// A Bible without the Apocrypha isn't asked for Baruch: the lesson is the
/// RV's. Its books are asked for once.
#[test]
fn a_book_the_bible_lacks_is_the_rvs() {
    let mock = Arc::new(Mock::default().books(&["GEN", "JHN"]).with(
        "JHN.11.35",
        "JHN.11.35",
        json!([prose("Made up.")]),
    ));
    let chain = Chain::new(vec![Arc::new(bible(&mock, None)), Arc::new(Rv)]);
    let found = chain.find(&passage("Bar 3:1–2"));
    assert_eq!(found.text.unwrap().1.abbrev(), "RV");
    assert_eq!(
        found.passed,
        [("MUV".to_owned(), "no BAR in the MUV".to_owned())]
    );
    assert!(mock.urls().is_empty(), "{:?}", mock.urls());
    let found = chain.find(&passage("John 11:35"));
    assert_eq!(found.text.unwrap().1.abbrev(), "MUV");
    let r = mock.requests.lock().unwrap();
    assert_eq!(r.iter().filter(|(u, _)| u.ends_with("/books")).count(), 1);
}
