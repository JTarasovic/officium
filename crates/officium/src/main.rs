// No console window behind the app on Windows, except in debug builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod instructions;
mod worker;

use std::cell::RefCell;
use std::error::Error;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use officium_core::bible::api::{self, Cache};
use officium_core::calendar::Date;
use officium_core::order::{Hymn, Kind, Order, Which};
use officium_core::parish::{self, Listed, Parish};
use officium_core::service::{Lection, Named};
use officium_core::settings::{Kept, Settings};
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};

use worker::{Format, Job, Msg};

mod ui {
    slint::include_modules!();
}
use ui::AppWindow;

/// The version: a release's tag, which the release workflow passes in, or
/// Cargo's.
const VERSION: &str = match option_env!("OFFICIUM_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

/// The guide to a parish's own services (`docs/services.md`): as it was at a
/// release's tag, so it matches the app; for any other build, as it is on
/// `main`.
fn guide_url(repository: &str, release: Option<&str>) -> String {
    format!(
        "{}/docs/services.md#your-own-services",
        instructions::tree(repository, release)
    )
}

/// The guide to getting an API.bible key, and what its terms allow
/// (`docs/api-bible.md`): as `guide_url` has it.
fn api_guide_url(repository: &str, release: Option<&str>) -> String {
    format!(
        "{}/docs/api-bible.md#getting-a-key",
        instructions::tree(repository, release)
    )
}

/// The licenses of what the app is built from (`cargo xtask notices`), so
/// they go with the program even as a bare executable.
const NOTICES: &str = include_str!("../../../THIRD-PARTY-NOTICES.txt");

/// The officiants, in the order the window lists them.
const OFFICIANTS: [&str; 3] = ["priest", "deacon", "lay"];

/// The lessons' sources, in the order the window lists them: the
/// translations each reads from, in order. `api` is the Bible chosen on
/// API.bible.
fn sources(index: i32) -> Vec<String> {
    let ids: &[&str] = match index {
        0 => &["api", "rv"],
        1 => &["rv"],
        2 => &["asv", "rv"],
        _ => &[],
    };
    ids.iter().map(|s| (*s).to_owned()).collect()
}

/// How many sources the window lists.
const SOURCES: i32 = 4;

fn source_index(ids: &[String]) -> i32 {
    (0..SOURCES).find(|&i| sources(i) == ids).unwrap_or(0)
}

/// What the window calls the sources, the first by the Bible chosen on
/// API.bible: "CEV, then RV".
fn source_labels(bible: &api::Listed) -> ModelRc<SharedString> {
    strings([
        format!("{}, then RV", bible.abbrev),
        "RV".into(),
        "ASV, then RV".into(),
        "Citations only".into(),
    ])
}

fn officiant_index(officiant: &str) -> i32 {
    OFFICIANTS.iter().position(|o| *o == officiant).unwrap_or(2) as i32
}

fn today() -> Date {
    use chrono::Datelike;
    let now = chrono::Local::now().date_naive();
    Date::new(now.year(), now.month() as u8, now.day() as u8).expect("today is a date")
}

/// What the window holds on the UI thread.
struct App {
    order: Order,
    lessons: i32,
    paper: i32,
    page: usize,
    key: Option<String>,
    /// The Bible on API.bible the lessons are read from.
    bible: api::Listed,
    /// The Bibles Settings lists, in its order.
    bibles: Arc<Mutex<Vec<api::Listed>>>,
    settings: Option<Settings>,
    /// The parish's own services, listed after officium's.
    parish: Vec<Listed>,
    worker: Sender<Msg>,
    /// Waits for typing to pause before the preview is redone.
    pause: Timer,
    /// Waits for resizing to pause before the page is drawn again.
    resized: Timer,
    /// The clipboard, kept while the app runs: on Linux, what's copied is
    /// served from it.
    clipboard: Option<arboard::Clipboard>,
}

impl App {
    fn job(&self) -> Job {
        Job {
            order: self.order.clone(),
            paper: self.paper,
            page: self.page,
            lessons: sources(self.lessons),
            key: self.key.clone(),
            bible: self.bible.clone(),
        }
    }

    /// Where the parish's own services are kept, if anywhere.
    fn folder(&self) -> Option<PathBuf> {
        self.settings.as_ref().map(Settings::services_folder)
    }

    /// Every service's name, in the order the window lists them.
    fn service_names(&self) -> Vec<String> {
        Kind::ALL
            .iter()
            .map(|k| k.name().to_owned())
            .chain(self.parish.iter().map(Listed::name))
            .collect()
    }

    /// The index in the window's list of the service ordered.
    fn service_index(&self) -> i32 {
        let i = match &self.order.which {
            Which::Shipped(k) => Kind::ALL.iter().position(|x| x == k),
            Which::Parish(p) => self
                .parish
                .iter()
                .position(|l| l.path == p.path)
                .map(|i| Kind::ALL.len() + i),
        };
        i.unwrap_or(0) as i32
    }

    /// Redoes the preview now, typing not yet in it included.
    fn rebuild(&self) {
        self.pause.stop();
        let _ = self.worker.send(Msg::Build(Box::new(self.job())));
    }
}

type Shared = Rc<RefCell<App>>;

/// The choices kept when the day or the service changes: the rest are the
/// day's and the service's own.
const KEPT: [&str; 2] = ["officiant", "lessons"];

/// Takes the order's choices back to the day's defaults, but for those kept.
fn reset_choices(order: &mut Order) {
    order
        .choices
        .retain(|name, _| KEPT.contains(&name.as_str()));
}

/// Lists the services in the parish's folder again, and every service's
/// name in the window.
fn relist(ui: &AppWindow, app: &mut App) {
    app.parish = app.folder().map(|f| parish::list(&f)).unwrap_or_default();
    ui.set_services(strings(app.service_names()));
    ui.set_service(app.service_index());
}

/// Orders the service at `index` in the window's list, a parish's read
/// from its file afresh. One that can't be read isn't ordered: the window
/// goes back to the service before, and says what's wrong.
fn choose_service(ui: &AppWindow, app: &mut App, index: usize) {
    let which = match index.checked_sub(Kind::ALL.len()) {
        None => Ok(Which::Shipped(Kind::ALL[index])),
        Some(i) => match app.parish.get_mut(i) {
            Some(listed) => {
                listed.read = Parish::read(&listed.path);
                listed.read.clone().map(Which::Parish)
            }
            None => Ok(Which::default()),
        },
    };
    // A title may have changed, or a file been fixed.
    ui.set_services(strings(app.service_names()));
    match which {
        Ok(which) => {
            if which != app.order.which {
                reset_choices(&mut app.order);
                app.page = 0;
            }
            app.order.which = which;
            ui.set_service(app.service_index());
            ui.set_service_error(SharedString::new());
            app.rebuild();
        }
        Err(e) => {
            ui.set_service(app.service_index());
            ui.set_service_error(format!("{e}. Fix it, then choose Reload.").into());
        }
    }
}

/// Puts a date in the window and the order, the day's choices back to its
/// defaults.
fn set_date(ui: &AppWindow, app: &Shared, date: Date) {
    let mut a = app.borrow_mut();
    a.order.date = date;
    reset_choices(&mut a.order);
    a.page = 0;
    ui.set_date_text(date.to_string().into());
    ui.set_year(date.year());
    ui.set_month(date.month().into());
    ui.set_day(date.day().into());
    a.rebuild();
}

fn key_status(kept: Option<Kept>, has_key: bool) -> String {
    match kept {
        Some(Kept::File) => "The key is kept in the settings file: no keychain was found.".into(),
        Some(Kept::Keychain) => "The key is kept in the system's keychain.".into(),
        None if has_key => "A key is kept.".into(),
        None => "No key is kept: the lessons are from the RV.".into(),
    }
}

/// Lists in Settings the Bibles the key is licensed for, asking API.bible
/// off the UI thread, the one chosen among them; with no key, the one chosen
/// alone. With none chosen yet and the CEV not among them, the first is
/// chosen.
fn list_bibles(ui: &AppWindow, a: &App) {
    let current = a.bible.clone();
    show_bibles(ui, vec![current.clone()], &current.id, &a.bibles);
    let Some(key) = a.key.clone() else { return };
    let chosen = a.settings.as_ref().is_some_and(Settings::bible_chosen);
    let (weak, bibles) = (ui.as_weak(), a.bibles.clone());
    std::thread::spawn(move || {
        let listed = api::bibles(api::BASE, &key, &api::Http::new());
        let _ = weak.upgrade_in_event_loop(move |ui| match listed {
            Ok(mut list) => {
                let listed = list.iter().any(|b| b.id == current.id);
                let first = !chosen && !listed && !list.is_empty();
                if !listed && !first {
                    list.insert(0, current.clone());
                }
                show_bibles(&ui, list, &current.id, &bibles);
                if first {
                    ui.invoke_bible_changed(0);
                }
            }
            Err(e) => ui.set_key_status(format!("The key's Bibles couldn't be listed: {e}").into()),
        });
    });
}

/// Puts in About's Copyright section the chosen Bible's notice, asked of
/// API.bible off the UI thread (with no key, none), and the public domain's.
fn show_copyright(ui: &AppWindow, a: &App) {
    ui.set_public_copyright(
        format!(
            "{}\n{}",
            officium_core::bible::Rv::ACKNOWLEDGMENT,
            officium_core::bible::Asv::ACKNOWLEDGMENT
        )
        .into(),
    );
    ui.set_api_copyright("".into());
    ui.set_api_copyright_link("".into());
    let Some(key) = a.key.clone() else { return };
    let bible = a.bible.clone();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let meta = api::ApiBible::with_key(&bible, &key).meta().cloned();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            let (text, link) = match meta {
                Some(m) => (
                    format!("{} ({})\n{}", m.name, m.abbrev, m.notice()),
                    m.link.unwrap_or_default(),
                ),
                None => (
                    format!(
                        "{}\nIts notice couldn't be had from API.bible: it's printed with its text.",
                        bible.label()
                    ),
                    String::new(),
                ),
            };
            ui.set_api_copyright(text.into());
            ui.set_api_copyright_link(link.into());
        });
    });
}

/// Puts `list` in Settings, `current` chosen, and keeps it in `bibles`.
fn show_bibles(
    ui: &AppWindow,
    list: Vec<api::Listed>,
    current: &str,
    bibles: &Mutex<Vec<api::Listed>>,
) {
    ui.set_bibles(strings(list.iter().map(api::Listed::label)));
    ui.set_bible(list.iter().position(|b| b.id == current).unwrap_or(0) as i32);
    if let Ok(mut b) = bibles.lock() {
        *b = list;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;
    let settings = Settings::user();
    let (officiant, lessons, key, device, bible) = match &settings {
        Some(s) => (
            s.officiant(),
            s.lessons(),
            s.api_key().ok().flatten(),
            s.device_id().ok(),
            s.bible(),
        ),
        None => ("lay".into(), sources(1), None, None, api::Listed::cev()),
    };
    let worker = worker::spawn(ui.as_weak(), device);

    let app: Shared = Rc::new(RefCell::new(App {
        order: Order::new(today(), &officiant),
        lessons: source_index(&lessons),
        paper: 0,
        page: 0,
        key,
        bible,
        bibles: Arc::default(),
        parish: Vec::new(),
        settings,
        worker,
        pause: Timer::default(),
        resized: Timer::default(),
        clipboard: None,
    }));
    {
        let a = app.borrow();
        ui.set_officiant(officiant_index(&officiant));
        ui.set_usual_officiant(officiant_index(&officiant));
        ui.set_lessons(a.lessons);
        ui.set_usual_lessons(a.lessons);
        ui.set_has_settings(a.settings.is_some());
        ui.set_has_folder(a.folder().is_some());
        ui.set_starting(strings(parish::starting()));
        ui.set_has_key(a.key.is_some());
        ui.set_key_status(key_status(None, a.key.is_some()).into());
        ui.set_sources(source_labels(&a.bible));
        list_bibles(&ui, &a);
        show_copyright(&ui, &a);
    }
    relist(&ui, &mut app.borrow_mut());
    ui.set_version(VERSION.into());
    ui.set_repository(env!("CARGO_PKG_REPOSITORY").into());
    ui.set_guide(
        guide_url(
            env!("CARGO_PKG_REPOSITORY"),
            option_env!("OFFICIUM_VERSION"),
        )
        .into(),
    );
    ui.set_api_guide(
        api_guide_url(
            env!("CARGO_PKG_REPOSITORY"),
            option_env!("OFFICIUM_VERSION"),
        )
        .into(),
    );
    ui.set_notices(NOTICES.into());
    let date = app.borrow().order.date;
    set_date(&ui, &app, date);

    // The day.
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_date_entered(move |text| {
        let Some(ui) = weak.upgrade() else { return };
        match text.trim().parse::<Date>() {
            Ok(date) => set_date(&ui, &a, date),
            Err(_) => ui.set_status(format!("“{text}” isn't a date: YYYY-MM-DD").into()),
        }
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_date_picked(move |year, month, day| {
        let Some(ui) = weak.upgrade() else { return };
        if let Some(date) = Date::new(year, month as u8, day as u8) {
            set_date(&ui, &a, date);
        }
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_date_step(move |n| {
        let Some(ui) = weak.upgrade() else { return };
        let date = a.borrow().order.date.add_days(n);
        set_date(&ui, &a, date);
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_today(move || {
        let Some(ui) = weak.upgrade() else { return };
        set_date(&ui, &a, today());
    });

    // The choices.
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_service_changed(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        choose_service(&ui, &mut a.borrow_mut(), i.max(0) as usize);
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_new_service(move |index| {
        let Some(ui) = weak.upgrade() else { return };
        let mut a = a.borrow_mut();
        let Some(folder) = a.folder() else { return };
        match parish::start(&folder, index as usize) {
            Ok(path) => {
                relist(&ui, &mut a);
                if let Some(i) = a.parish.iter().position(|l| l.path == path) {
                    choose_service(&ui, &mut a, Kind::ALL.len() + i);
                }
            }
            Err(e) => ui.set_service_error(e.into()),
        }
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_add_service(move || {
        let Some(ui) = weak.upgrade() else { return };
        // Not borrowed while the dialog is open: the event loop runs under it.
        let Some(folder) = a.borrow().folder() else {
            return;
        };
        let Some(from) = rfd::FileDialog::new()
            .add_filter("Service template", &["kdl"])
            .pick_file()
        else {
            return;
        };
        let mut a = a.borrow_mut();
        match parish::add(&folder, &from) {
            Ok(path) => {
                relist(&ui, &mut a);
                if let Some(i) = a.parish.iter().position(|l| l.path == path) {
                    choose_service(&ui, &mut a, Kind::ALL.len() + i);
                }
            }
            Err(e) => ui.set_service_error(e.into()),
        }
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_reload_services(move || {
        let Some(ui) = weak.upgrade() else { return };
        let mut a = a.borrow_mut();
        relist(&ui, &mut a);
        // The service ordered, read again; officium's first if it's gone.
        let i = match &a.order.which {
            Which::Parish(p) => a
                .parish
                .iter()
                .position(|l| l.path == p.path)
                .map_or(0, |i| Kind::ALL.len() + i),
            Which::Shipped(_) => a.service_index() as usize,
        };
        choose_service(&ui, &mut a, i);
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_open_services_folder(move || {
        let Some(ui) = weak.upgrade() else { return };
        let Some(folder) = a.borrow().folder() else {
            return;
        };
        if let Err(e) = std::fs::create_dir_all(&folder)
            .map_err(|e| e.to_string())
            .and_then(|()| open::that_detached(&folder).map_err(|e| e.to_string()))
        {
            ui.set_status(format!("Couldn't open {}: {e}", folder.display()).into());
        }
    });
    let a = app.clone();
    ui.on_officiant_changed(move |i| {
        let mut a = a.borrow_mut();
        let officiant = OFFICIANTS[i.clamp(0, 2) as usize].to_owned();
        a.order.choices.insert("officiant".into(), officiant);
        a.rebuild();
    });
    let a = app.clone();
    ui.on_lessons_changed(move |i| {
        let mut a = a.borrow_mut();
        a.lessons = i;
        a.rebuild();
    });
    let a = app.clone();
    ui.on_choice_changed(move |name, id| {
        let mut a = a.borrow_mut();
        a.order.choices.insert(name.into(), id.into());
        a.rebuild();
    });
    let a = app.clone();
    ui.on_reading_edited(move |name, citation| {
        if let Some(l) = Lection::from_name(&name) {
            a.borrow_mut().order.readings.insert(l, citation.into());
            after_a_pause(&a);
        }
    });
    let a = app.clone();
    ui.on_person_edited(move |person, name, full| {
        a.borrow_mut().order.people.insert(
            person.into(),
            Named {
                name: name.into(),
                full: full.into(),
            },
        );
        after_a_pause(&a);
    });
    let a = app.clone();
    ui.on_hymn_edited(move |name, number, title| {
        a.borrow_mut().order.hymns.insert(
            name.into(),
            Hymn {
                number: number.into(),
                title: title.into(),
            },
        );
        after_a_pause(&a);
    });
    let a = app.clone();
    ui.on_sermon_edited(move |text| {
        a.borrow_mut().order.sermon = text.into();
        after_a_pause(&a);
    });

    // The preview and export.
    let a = app.clone();
    ui.on_paper_changed(move |paper| {
        let mut a = a.borrow_mut();
        a.paper = paper;
        a.page = 0;
        a.rebuild();
    });
    let a = app.clone();
    ui.on_page_changed(move |page| {
        let mut a = a.borrow_mut();
        a.page = page.max(0) as usize;
        let _ = a.worker.send(Msg::Page(a.page));
    });
    let a = app.clone();
    let w = ui.as_weak();
    ui.on_preview_resized(move || {
        let worker = a.borrow().worker.clone();
        let w = w.clone();
        a.borrow().resized.start(
            TimerMode::SingleShot,
            Duration::from_millis(100),
            move || {
                if let Some(ui) = w.upgrade() {
                    send_room(&ui, &worker);
                }
            },
        );
    });
    // The first size isn't a change.
    let w = ui.as_weak();
    let worker = app.borrow().worker.clone();
    Timer::single_shot(Duration::ZERO, move || {
        if let Some(ui) = w.upgrade() {
            send_room(&ui, &worker);
        }
    });
    let a = app.clone();
    ui.on_export_pdf(move || export(&a, Format::Pdf));
    let a = app.clone();
    ui.on_export_docx(move || export(&a, Format::Docx));
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_copy_for_ai(move || {
        let Some(ui) = weak.upgrade() else { return };
        let text = instructions::text(
            VERSION,
            &instructions::tree(
                env!("CARGO_PKG_REPOSITORY"),
                option_env!("OFFICIUM_VERSION"),
            ),
            instructions::check_program().as_deref(),
        );
        let mut a = a.borrow_mut();
        if a.clipboard.is_none() {
            a.clipboard = arboard::Clipboard::new().ok();
        }
        let copied = match &mut a.clipboard {
            Some(c) => c.set_text(text).map_err(|e| e.to_string()),
            None => Err("no clipboard".into()),
        };
        ui.set_status(
            match copied {
                Ok(()) => "Copied the instructions for an AI: paste them into a chat with one, then describe your service.".into(),
                Err(e) => format!("Couldn't copy the instructions: {e}"),
            }
            .into(),
        );
    });
    let weak = ui.as_weak();
    ui.on_open_url(move |url| {
        if let Err(e) = open::that_detached(url.as_str())
            && let Some(ui) = weak.upgrade()
        {
            ui.set_status(format!("Couldn't open {url}: {e}").into());
        }
    });

    // The settings.
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_save_key(move |key| {
        let Some(ui) = weak.upgrade() else { return };
        let mut a = a.borrow_mut();
        let old = a.key.clone();
        let Some(settings) = &a.settings else { return };
        match settings.set_api_key(&key) {
            Ok(kept) => {
                a.key = settings.api_key().ok().flatten();
                // What the old key read goes with it, as when it's removed.
                let cleared = match (&a.key, Cache::user()) {
                    (Some(new), Some(cache)) => cache.new_key(old.as_deref(), new),
                    _ => Ok(()),
                };
                ui.set_has_key(a.key.is_some());
                ui.set_key_status(
                    match cleared {
                        Ok(()) => key_status(Some(kept), a.key.is_some()),
                        Err(e) => format!(
                            "The key is kept, but the passages read with the old one weren't removed: {e}"
                        ),
                    }
                    .into(),
                );
                list_bibles(&ui, &a);
                show_copyright(&ui, &a);
                a.rebuild();
            }
            Err(e) => ui.set_key_status(format!("The key wasn't kept: {e}").into()),
        }
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_remove_key(move || {
        let Some(ui) = weak.upgrade() else { return };
        let mut a = a.borrow_mut();
        let Some(settings) = &a.settings else { return };
        let removed = settings.delete_api_key().and_then(|()| {
            Cache::user()
                .map(|c| c.clear().map_err(|e| e.to_string()))
                .unwrap_or(Ok(()))
        });
        match removed {
            Ok(()) => {
                a.key = None;
                ui.set_has_key(false);
                ui.set_key_status("The key and the passages read with it are removed.".into());
                list_bibles(&ui, &a);
                show_copyright(&ui, &a);
                a.rebuild();
            }
            Err(e) => ui.set_key_status(format!("The key wasn't removed: {e}").into()),
        }
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_usual_officiant_changed(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        let mut a = a.borrow_mut();
        let officiant = OFFICIANTS[i.clamp(0, 2) as usize];
        if let Some(Err(e)) = a.settings.as_ref().map(|s| s.set_officiant(officiant)) {
            ui.set_key_status(format!("The officiant wasn't kept: {e}").into());
        }
        a.order
            .choices
            .insert("officiant".into(), officiant.to_owned());
        ui.set_officiant(i);
        a.rebuild();
    });
    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_usual_lessons_changed(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        let mut a = a.borrow_mut();
        if let Some(Err(e)) = a.settings.as_ref().map(|s| s.set_lessons(&sources(i))) {
            ui.set_key_status(format!("The lessons' source wasn't kept: {e}").into());
        }
        a.lessons = i;
        ui.set_lessons(i);
        a.rebuild();
    });

    let (weak, a) = (ui.as_weak(), app.clone());
    ui.on_bible_changed(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        let mut a = a.borrow_mut();
        let Some(bible) = a
            .bibles
            .lock()
            .ok()
            .and_then(|b| b.get(i as usize).cloned())
        else {
            return;
        };
        if let Some(Err(e)) = a.settings.as_ref().map(|s| s.set_bible(&bible)) {
            ui.set_key_status(format!("The Bible wasn't kept: {e}").into());
        }
        ui.set_sources(source_labels(&bible));
        a.bible = bible;
        show_copyright(&ui, &a);
        a.rebuild();
    });

    #[cfg(windows)]
    windows_icons(&ui);
    ui.run()?;
    Ok(())
}

/// The window's icons on Windows, from the `.ico` that build.rs puts in the
/// exe: its 16 px image in the title bar and its 32 in the taskbar, at the
/// display's scale, and again when the scale changes. Slint would give winit
/// one 64 px image for both, which Windows shrinks to 16 itself, and coarsely.
#[cfg(windows)]
fn windows_icons(ui: &AppWindow) {
    use slint::winit_030::winit::dpi::PhysicalSize;
    use slint::winit_030::winit::platform::windows::{IconExtWindows, WindowExtWindows};
    use slint::winit_030::winit::window::Icon;
    use slint::winit_030::{EventResult, WinitWindowAccessor};

    // winresource's ID for the app's icon.
    const ICON: u16 = 1;
    ui.set_icon_from_exe(true);
    let mut scale = None;
    ui.window().on_winit_window_event(move |window, _| {
        window.with_winit_window(|w| {
            let s = w.scale_factor();
            if scale != Some(s) {
                scale = Some(s);
                let icon = |side: f64| {
                    let px = (side * s).round() as u32;
                    Icon::from_resource(ICON, Some(PhysicalSize::new(px, px))).ok()
                };
                w.set_window_icon(icon(16.0));
                w.set_taskbar_icon(icon(32.0));
            }
        });
        EventResult::Propagate
    });
}

/// Tells the worker the room the page is shown in, in pixels.
fn send_room(ui: &AppWindow, worker: &Sender<Msg>) {
    let scale = ui.window().scale_factor();
    let _ = worker.send(Msg::Room(
        ui.get_preview_width() * scale,
        ui.get_preview_height() * scale,
    ));
}

/// Redoes the preview once typing pauses, with what's there then.
fn after_a_pause(app: &Shared) {
    let weak = Rc::downgrade(app);
    app.borrow().pause.start(
        TimerMode::SingleShot,
        Duration::from_millis(400),
        move || {
            if let Some(a) = weak.upgrade() {
                a.borrow().rebuild();
            }
        },
    );
}

/// Asks where to save the service, and has the worker save it there.
fn export(app: &Shared, format: Format) {
    // Not borrowed while the dialog is open: the event loop runs under it.
    let (slug, date, paper) = {
        let a = app.borrow();
        (a.order.which.slug(), a.order.date, a.paper)
    };
    let (filter, ext) = match format {
        Format::Pdf => ("PDF", "pdf"),
        Format::Docx => ("Word document", "docx"),
    };
    let booklet = if paper == 1 && format == Format::Pdf {
        "-booklet"
    } else {
        ""
    };
    let Some(path) = rfd::FileDialog::new()
        .add_filter(filter, &[ext])
        .set_file_name(format!("{slug}-{date}{booklet}.{ext}"))
        .save_file()
    else {
        return;
    };
    // Typing not yet in the preview goes into the file.
    let a = app.borrow();
    a.rebuild();
    let _ = a.worker.send(Msg::Export(path, format));
}

/// Turns strings into a Slint model.
pub(crate) fn strings(items: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        items
            .into_iter()
            .map(SharedString::from)
            .collect::<Vec<_>>(),
    ))
}

#[cfg(test)]
mod tests {
    use super::{api_guide_url, guide_url};

    #[test]
    fn the_guide_is_the_releases_own_or_mains() {
        let repo = "https://github.com/JTarasovic/officium";
        assert_eq!(
            guide_url(repo, Some("0.5.0")),
            "https://github.com/JTarasovic/officium/blob/v0.5.0/docs/services.md#your-own-services"
        );
        // A build by hand, and one from the source.
        for release in [Some("0.0.0-dev.42"), None] {
            assert_eq!(
                guide_url(repo, release),
                "https://github.com/JTarasovic/officium/blob/main/docs/services.md#your-own-services"
            );
        }
        assert_eq!(
            api_guide_url(repo, Some("0.5.0")),
            "https://github.com/JTarasovic/officium/blob/v0.5.0/docs/api-bible.md#getting-a-key"
        );
    }
}
