#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analysis;
mod batch;
mod brush;
mod engine;
mod i18n;
mod power;
mod presets;
mod settings;
mod ui;
mod video;

#[cfg(test)]
mod qa;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let saved = settings::load();
    i18n::set_lang(saved.lang.unwrap_or_else(i18n::detect));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 920.0])
            .with_min_inner_size([1080.0, 680.0])
            .with_title(i18n::tr(
                "PaintCraft - malarski silnik stylów",
                "PaintCraft - painterly style engine",
            )),
        ..Default::default()
    };
    eframe::run_native(
        "PaintCraft",
        options,
        Box::new(|cc| Ok(Box::new(ui::PainterApp::new(cc)))),
    )
}
