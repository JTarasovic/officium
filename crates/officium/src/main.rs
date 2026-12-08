// No console window behind the app on Windows, except in debug builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

use officium_core::{SAMPLE, Typeset};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let doc = Typeset::compile(SAMPLE)?;
    let pdf = doc.pdf()?;

    let ui = AppWindow::new()?;
    if let Some((pixels, width, height)) = doc.render(0, 2.0) {
        let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&pixels, width, height);
        ui.set_preview(Image::from_rgba8_premultiplied(buffer));
    }

    let weak = ui.as_weak();
    ui.on_export_pdf(move || {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_file_name("morning-prayer.pdf")
            .save_file()
        else {
            return;
        };
        let status = match std::fs::write(&path, &pdf) {
            Ok(()) => format!("Saved {}", path.display()),
            Err(err) => format!("Couldn't save {}: {err}", path.display()),
        };
        if let Some(ui) = weak.upgrade() {
            ui.set_status(status.into());
        }
    });

    ui.run()?;
    Ok(())
}
