// No console window behind the app on Windows, except in debug builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

use officium_core::{Typeset, sample};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

slint::include_modules!();

/// The document for a paper choice: 0 for US Letter, 1 for the booklet.
fn typeset(paper: i32) -> Result<Typeset, officium_core::Error> {
    if paper == 1 {
        Ok(Typeset::office(&sample::service("half-letter"))?.booklet())
    } else {
        Typeset::office(&sample::service("letter"))
    }
}

fn show(ui: &AppWindow, doc: &Typeset) {
    if let Some((pixels, width, height)) = doc.render(0, 2.0) {
        let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&pixels, width, height);
        ui.set_preview(Image::from_rgba8_premultiplied(buffer));
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;
    show(&ui, &typeset(0)?);

    let weak = ui.as_weak();
    ui.on_paper_changed(move |paper| {
        let Some(ui) = weak.upgrade() else { return };
        match typeset(paper) {
            Ok(doc) => show(&ui, &doc),
            Err(err) => ui.set_status(format!("Couldn't typeset: {err}").into()),
        }
    });

    let weak = ui.as_weak();
    ui.on_export_pdf(move || {
        let Some(ui) = weak.upgrade() else { return };
        let name = if ui.get_paper() == 1 {
            "morning-prayer-booklet.pdf"
        } else {
            "morning-prayer.pdf"
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_file_name(name)
            .save_file()
        else {
            return;
        };
        let result = typeset(ui.get_paper())
            .and_then(|doc| doc.pdf())
            .map_err(|err| err.to_string())
            .and_then(|pdf| std::fs::write(&path, pdf).map_err(|err| err.to_string()));
        ui.set_status(
            match result {
                Ok(()) => format!("Saved {}", path.display()),
                Err(err) => format!("Couldn't save {}: {err}", path.display()),
            }
            .into(),
        );
    });

    ui.run()?;
    Ok(())
}
