//! Palette editor: per-style limited colour set.

use super::theme;
use crate::i18n;
use crate::presets::PaintStyle;
use eframe::egui;

pub(crate) fn show(ui: &mut egui::Ui, style: &mut PaintStyle) {
    if style.palette.is_empty() {
        ui.label(
            egui::RichText::new(i18n::tr(
                "Brak palety — styl korzysta z pełnych kolorów zdjęcia.",
                "No palette — the style uses the full colours of the photo.",
            ))
            .small()
            .color(theme::FAINT),
        );
    } else {
        let mut remove: Option<usize> = None;
        ui.horizontal_wrapped(|ui| {
            for (index, swatch) in style.palette.iter_mut().enumerate() {
                ui.color_edit_button_srgb(swatch).on_hover_text(i18n::tr(
                    "Kliknij, aby zmienić kolor",
                    "Click to change colour",
                ));
                if ui
                    .small_button("×")
                    .on_hover_text(i18n::tr(
                        "Usuń kolor z palety",
                        "Remove colour from palette",
                    ))
                    .clicked()
                {
                    remove = Some(index);
                }
            }
        });
        if let Some(index) = remove {
            style.palette.remove(index);
        }
        ui.add(
            egui::Slider::new(&mut style.palette_strength, 0.0..=1.0)
                .text(i18n::tr("Siła palety", "Palette strength"))
                .max_decimals(2),
        );
    }

    ui.horizontal(|ui| {
        let full = style.palette.len() >= 12;
        if ui
            .add_enabled(
                !full,
                egui::Button::new(i18n::tr("+ Dodaj kolor", "+ Add colour")),
            )
            .clicked()
        {
            style.palette.push([160, 150, 140]);
            if style.palette_strength <= 0.001 {
                style.palette_strength = 0.5;
            }
        }
        if !style.palette.is_empty()
            && ui
                .small_button(i18n::tr("Wyczyść paletę", "Clear palette"))
                .clicked()
        {
            style.palette.clear();
            style.palette_strength = 0.0;
        }
        ui.label(
            egui::RichText::new(format!("{}/12", style.palette.len()))
                .small()
                .color(theme::FAINT),
        );
    });
    ui.label(
        egui::RichText::new(i18n::tr(
            "Paleta przyciąga piksele do najbliższego koloru — im wyższa siła, tym bardziej płaski, autorski zestaw barw.",
            "The palette pulls pixels toward the nearest colour — the higher the strength, the flatter and more authored the colour set.",
        ))
        .small()
        .color(theme::FAINT),
    );
}
