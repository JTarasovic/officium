//! The work done off the UI thread: building the service (which may read
//! lessons from API.bible), typesetting it, drawing the page shown, saving
//! it, and reporting to API.bible's FUMS what was shown and saved.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use officium_core::bible::api::{Fums, Http, Listed};
use officium_core::bible::{self, Chain};
use officium_core::order::Order;
use officium_core::service::{Lection, Service};
use officium_core::{Typeset, docx};
use slint::{Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel, Weak};

use crate::strings;
use crate::ui::{AppWindow, ChoiceRow, HymnRow, PersonRow, ReadingRow};

/// The pixels per point a page is drawn at until the room it's shown in is known.
const SCALE: f32 = 2.0;

/// The room a page is shown in, in pixels: it's drawn to fit it, so the
/// window shows it pixel for pixel rather than shrinking it, which blurs
/// and roughens the text.
type Room = Option<(f32, f32)>;

/// What the window asks for, given in full so the latest stands alone.
#[derive(Clone)]
pub struct Job {
    pub order: Order,
    /// 0: US Letter; 1: the half-letter booklet.
    pub paper: i32,
    pub page: usize,
    /// The translations the lessons are read from, in order.
    pub lessons: Vec<String>,
    pub key: Option<String>,
    /// The Bible on API.bible chosen, read as `api` in `lessons`.
    pub bible: Listed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Docx,
}

pub enum Msg {
    Build(Box<Job>),
    Page(usize),
    /// The room the page is shown in, in pixels.
    Room(f32, f32),
    Export(PathBuf, Format),
}

/// The translations the lessons are read from, the key, and the Bible chosen
/// on API.bible.
type Sources = (Vec<String>, Option<String>, Listed);

/// The service last built.
struct Built {
    data: serde_json::Value,
    doc: Typeset,
    fums: Vec<String>,
    /// The translations under license its lessons may be from.
    licensed: Vec<String>,
}

/// Starts the worker, which reports to `ui`; `device` is the ID FUMS
/// reports carry (none: nothing is reported).
pub fn spawn(ui: Weak<AppWindow>, device: Option<String>) -> Sender<Msg> {
    let (tx, rx) = channel();
    std::thread::spawn(move || run(rx, ui, device));
    tx
}

fn run(rx: Receiver<Msg>, ui: Weak<AppWindow>, device: Option<String>) {
    let fums = device.map(|d| Arc::new(Fums::new(&d, Arc::new(Http::new()))));
    // The chain last made, and the translations and key it was made from.
    let mut chain: Option<(Sources, Chain)> = None;
    let mut built: Option<Built> = None;
    let mut shown: Vec<String> = Vec::new();
    let mut room: Room = None;
    // The page last asked for.
    let mut current = 0;

    while let Ok(first) = rx.recv() {
        // Of what's waiting, only the latest build matters; pages and
        // exports follow it, in order.
        let mut msgs = vec![first];
        msgs.extend(rx.try_iter());
        let last_build = msgs.iter().rposition(|m| matches!(m, Msg::Build(_)));
        let mut page = None;
        let mut redraw = false;
        for (i, msg) in msgs.into_iter().enumerate() {
            match msg {
                Msg::Build(job) if Some(i) == last_build => {
                    busy(&ui, true);
                    let wanted = (job.lessons.clone(), job.key.clone(), job.bible.clone());
                    let bibles = match &chain {
                        Some((w, c)) if *w == wanted => c.clone(),
                        _ => {
                            let c = bible::chain(&job.lessons, job.key.as_deref(), &job.bible);
                            chain = Some((wanted, c.clone()));
                            c
                        }
                    };
                    let licensed = bibles.licensed();
                    let service = job.order.service(bibles);
                    // The translations under license its text is from, if any.
                    let from = if service.fums().is_empty() {
                        String::new()
                    } else {
                        licensed.join(" and ")
                    };
                    let _ = ui.upgrade_in_event_loop(move |ui| ui.set_licensed(from.into()));
                    let result = build(&job, &service, licensed);
                    let status = match &result {
                        Ok(_) => lessons_note(&job, &service),
                        Err(e) => format!("Couldn't typeset: {e}"),
                    };
                    current = job.page;
                    redraw = false;
                    let rendered = result.ok().map(|b| {
                        let image = draw(&b.doc, job.page, room);
                        let count = b.doc.page_count();
                        built = Some(b);
                        (image, count)
                    });
                    // What's shown is reported once, not on each keystroke.
                    if let (Some(f), Some(b)) = (&fums, &built)
                        && b.fums != shown
                    {
                        shown = b.fums.clone();
                        report(f, shown.clone());
                    }
                    show(&ui, &job, &service, rendered, status);
                }
                Msg::Build(_) => {}
                Msg::Page(p) => page = Some(p),
                Msg::Room(w, h) => {
                    room = Some((w, h)).filter(|&(w, h)| w >= 1.0 && h >= 1.0);
                    redraw = true;
                }
                Msg::Export(path, format) => {
                    if let Some(p) = page.take() {
                        current = p;
                        draw_page(&ui, built.as_ref(), p, room);
                    }
                    let status = match &built {
                        Some(b) => match save(b, &path, format) {
                            Ok(()) => {
                                if let Some(f) = &fums {
                                    report(f, b.fums.clone());
                                }
                                saved(&path, &b.fums, &b.licensed)
                            }
                            Err(e) => format!("Couldn't save {}: {e}", path.display()),
                        },
                        None => "There's nothing to save yet.".into(),
                    };
                    set_status(&ui, status);
                }
            }
        }
        if let Some(p) = page {
            current = p;
            draw_page(&ui, built.as_ref(), p, room);
        } else if redraw {
            draw_page(&ui, built.as_ref(), current, room);
        }
    }
}

fn build(
    job: &Job,
    service: &Service,
    licensed: Vec<String>,
) -> Result<Built, officium_core::Error> {
    let paper = if job.paper == 1 {
        "half-letter"
    } else {
        "letter"
    };
    let data = service.data(&job.order.day_line(), paper);
    let doc = Typeset::office(&data)?;
    let doc = if job.paper == 1 { doc.booklet() } else { doc };
    Ok(Built {
        data,
        doc,
        fums: service.fums(),
        licensed,
    })
}

/// What the status line says of a document saved to `path`: with API.bible's
/// text (it has FUMS tokens), from the `licensed` translations, that it can't
/// be sent by email (the terms, §9.9).
fn saved(path: &std::path::Path, fums: &[String], licensed: &[String]) -> String {
    let saved = format!("Saved {}.", path.display());
    if fums.is_empty() {
        return saved;
    }
    let text = match licensed {
        [] => "API.bible".to_owned(),
        l => l.join(" and "),
    };
    format!(
        "{saved} This service has {text} text, which API.bible's terms don't allow in email. \
        For a copy to email, choose RV lessons."
    )
}

/// Says where the lessons came from, if not from the first translation
/// asked for.
fn lessons_note(job: &Job, service: &Service) -> String {
    let mut notes = Vec::new();
    if job.lessons.first().is_some_and(|l| l == "api") && job.key.is_none() {
        notes.push("No API.bible key is kept, so the lessons are from the RV.".to_owned());
    }
    let passed = service.passed();
    if !passed.is_empty() {
        notes.push(format!("Some lessons fell back: {}.", passed.join("; ")));
    }
    let unread: Vec<String> = job
        .order
        .unread()
        .into_iter()
        .filter(|(l, _)| service.readings.contains(l))
        .map(|(_, typed)| format!("“{typed}”"))
        .collect();
    if !unread.is_empty() {
        notes.push(format!(
            "Only the citation is printed for {}: officium can't read {}.",
            unread.join(", "),
            if unread.len() == 1 { "it" } else { "them" }
        ));
    }
    notes.join(" ")
}

fn save(b: &Built, path: &PathBuf, format: Format) -> Result<(), String> {
    let bytes = match format {
        Format::Pdf => b.doc.pdf(),
        Format::Docx => docx(&b.data),
    }
    .map_err(|e| e.to_string())?;
    std::fs::write(path, bytes).map_err(|e| e.to_string())
}

/// Reports to FUMS on a thread of its own: a slow network doesn't hold up
/// the preview.
fn report(fums: &Arc<Fums>, tokens: Vec<String>) {
    if tokens.is_empty() {
        return;
    }
    let fums = fums.clone();
    std::thread::spawn(move || {
        let _ = fums.report(&tokens);
    });
}

type Pixels = Option<(SharedPixelBuffer<Rgba8Pixel>, usize)>;

/// A page as pixels, to fit `room`, and the page drawn (the last, if there
/// are fewer).
fn draw(doc: &Typeset, page: usize, room: Room) -> Pixels {
    let page = page.min(doc.page_count().saturating_sub(1));
    let scale = room
        .zip(doc.page_size(page))
        .map(|((w, h), (pw, ph))| (w / pw as f32).min(h / ph as f32).clamp(0.1, 8.0))
        .unwrap_or(SCALE);
    let (pixels, width, height) = doc.render(page, scale)?;
    Some((
        SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&pixels, width, height),
        page,
    ))
}

fn draw_page(ui: &Weak<AppWindow>, built: Option<&Built>, page: usize, room: Room) {
    let Some(b) = built else { return };
    let Some((pixels, page)) = draw(&b.doc, page, room) else {
        return;
    };
    let _ = ui.upgrade_in_event_loop(move |ui| {
        ui.set_preview(slint::Image::from_rgba8_premultiplied(pixels));
        ui.set_page(page as i32);
    });
}

fn busy(ui: &Weak<AppWindow>, busy: bool) {
    let _ = ui.upgrade_in_event_loop(move |ui| ui.set_busy(busy));
}

fn set_status(ui: &Weak<AppWindow>, status: String) {
    let _ = ui.upgrade_in_event_loop(move |ui| ui.set_status(status.into()));
}

/// What a place for a hymn is called in the window: the rubric printed
/// there says only that a hymn may be sung.
fn hymn_place(name: &str, label: &str) -> String {
    match name {
        "opening" => "At the beginning".into(),
        "light" => "In place of O Gracious Light".into(),
        "anthem" => "After the Collects: a hymn or anthem".into(),
        "closing" => "At the end".into(),
        _ => label.into(),
    }
}

/// Puts a built service in the window: the preview, the day, its people,
/// choices and hymn places. Rows already shown are left alone, so typing in them
/// isn't interrupted.
fn show(
    ui: &Weak<AppWindow>,
    job: &Job,
    service: &Service,
    rendered: Option<(Pixels, usize)>,
    status: String,
) {
    let observance = job
        .order
        .day_line()
        .split_once(": ")
        .map(|(_, o)| o.to_owned())
        .unwrap_or_default();
    let choice = |c: &officium_core::service::Choice| {
        let (ids, labels): (Vec<_>, Vec<_>) = c.options.iter().cloned().unzip();
        let index = ids.iter().position(|i| *i == c.chosen).unwrap_or(0);
        (c.name.clone(), c.label.clone(), labels, ids, index as i32)
    };
    // A person's forms are shown with their name, not among the choices.
    let is_person = |name: &str| service.people.iter().any(|p| p.name == name);
    let choices: Vec<_> = service
        .choices
        .iter()
        .filter(|c| c.name != "officiant" && !is_person(&c.name))
        .map(choice)
        .collect();
    let people: Vec<_> = service
        .people
        .iter()
        .map(|p| {
            let forms = service
                .choices
                .iter()
                .find(|c| c.name == p.name)
                .map(choice)
                .map(|(_, _, labels, ids, index)| (labels, ids, index))
                .unwrap_or_default();
            (p.clone(), forms)
        })
        .collect();
    let hymns: Vec<(String, String)> = service
        .hymns
        .iter()
        .map(|(name, label)| (name.clone(), hymn_place(name, label)))
        .collect();
    // A reading the template chose is read unless another is typed.
    let readings: Vec<(Lection, String)> = service
        .readings
        .iter()
        .map(|l| {
            let placeholder = match (service.cited.get(l), l) {
                (Some(c), _) => format!("{c}, as chosen: type another to read it instead"),
                (None, Lection::Psalm) => "Psalm 23, or 119:1–8".into(),
                (None, _) => "Isaiah 40:1–11".into(),
            };
            (*l, placeholder)
        })
        .collect();
    let sermon = service.sermon;
    let order = job.order.clone();
    let _ = ui.upgrade_in_event_loop(move |ui| {
        ui.set_busy(false);
        ui.set_observance(observance.into());
        ui.set_status(status.into());
        ui.set_has_sermon(sermon);
        if let Some((pixels, count)) = rendered {
            if let Some((pixels, page)) = pixels {
                ui.set_preview(slint::Image::from_rgba8_premultiplied(pixels));
                ui.set_page(page as i32);
            }
            ui.set_pages(count as i32);
        }

        let current = ui.get_choices();
        let same = current.row_count() == choices.len()
            && current.iter().zip(&choices).all(|(r, c)| {
                r.name == c.0.as_str()
                    && r.index == c.4
                    && r.ids.iter().map(String::from).eq(c.3.iter().cloned())
            });
        if !same {
            let rows: Vec<ChoiceRow> = choices
                .into_iter()
                .map(|(name, label, labels, ids, index)| ChoiceRow {
                    name: name.into(),
                    label: label.into(),
                    labels: strings(labels),
                    ids: strings(ids),
                    index,
                })
                .collect();
            ui.set_choices(ModelRc::new(VecModel::from(rows)));
        }

        let current = ui.get_people();
        let same = current.row_count() == people.len()
            && current
                .iter()
                .zip(&people)
                .all(|(r, (p, (_, ids, index)))| {
                    r.name == p.name.as_str()
                        && r.has_full == p.full
                        && r.index == *index
                        && r.ids.iter().map(String::from).eq(ids.iter().cloned())
                });
        if !same {
            let rows: Vec<PersonRow> = people
                .into_iter()
                .map(|(p, (labels, ids, index))| {
                    let named = order.people.get(&p.name).cloned().unwrap_or_default();
                    PersonRow {
                        name: p.name.into(),
                        label: p.label.into(),
                        given: named.name.into(),
                        full: named.full.into(),
                        has_full: p.full,
                        labels: strings(labels),
                        ids: strings(ids),
                        index,
                    }
                })
                .collect();
            ui.set_people(ModelRc::new(VecModel::from(rows)));
        }

        let current = ui.get_readings();
        let same = current.row_count() == readings.len()
            && current
                .iter()
                .zip(&readings)
                .all(|(r, (l, p))| r.name == l.name() && r.placeholder == p.as_str());
        if !same {
            let rows: Vec<ReadingRow> = readings
                .iter()
                .map(|(l, placeholder)| ReadingRow {
                    name: l.name().into(),
                    label: l.title().into(),
                    citation: order.readings.get(l).cloned().unwrap_or_default().into(),
                    placeholder: placeholder.into(),
                })
                .collect();
            ui.set_readings(ModelRc::new(VecModel::from(rows)));
        }

        let current = ui.get_hymns();
        let same = current.row_count() == hymns.len()
            && current
                .iter()
                .zip(&hymns)
                .all(|(r, (n, _))| r.name == n.as_str());
        if !same {
            let rows: Vec<HymnRow> = hymns
                .into_iter()
                .map(|(name, label)| {
                    let h = order.hymns.get(&name).cloned().unwrap_or_default();
                    HymnRow {
                        name: name.into(),
                        label: label.into(),
                        number: h.number.into(),
                        title: h.title.into(),
                    }
                })
                .collect();
            ui.set_hymns(ModelRc::new(VecModel::from(rows)));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_with_api_bibles_text_isnt_for_email() {
        let path = std::path::Path::new("service.pdf");
        assert_eq!(saved(path, &[], &["CEV".into()]), "Saved service.pdf.");
        assert_eq!(
            saved(path, &["t".into()], &["CEV".into()]),
            "Saved service.pdf. This service has CEV text, which API.bible's terms \
            don't allow in email. For a copy to email, choose RV lessons."
        );
    }
}
