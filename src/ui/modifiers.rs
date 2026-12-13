//! Live style modifiers shown in collapsing sections.

use super::{theme, PainterApp};
use crate::i18n;
use crate::presets::{BrushShape, SurfaceType, CATEGORIES};
use eframe::egui;
use egui::Color32;

fn f32_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    label: &str,
) {
    ui.add(egui::Slider::new(value, range).text(label).max_decimals(2));
}

pub(crate) fn show(app: &mut PainterApp, ui: &mut egui::Ui) {
    let mut before = app.current.clone();
    let style_catalog = app.styles.clone();
    let style = &mut app.current;

    egui::CollapsingHeader::new(i18n::tr("Metadane stylu", "Style metadata"))
        .default_open(false)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(i18n::tr("Nazwa", "Name"));
                ui.add(egui::TextEdit::singleline(&mut style.name));
            });
            egui::ComboBox::from_id_salt("style-category")
                .selected_text(i18n::category_label(&style.category).into_owned())
                .show_ui(ui, |ui| {
                    for category in CATEGORIES {
                        ui.selectable_value(
                            &mut style.category,
                            category.to_string(),
                            i18n::category_label(category).into_owned(),
                        );
                    }
                });
            ui.horizontal(|ui| {
                ui.label(i18n::tr("Ruch / era", "Movement / era"));
                ui.add(egui::TextEdit::singleline(&mut style.era_or_movement));
            });
            ui.label(i18n::tr("Opis", "Description"));
            ui.add(
                egui::TextEdit::multiline(&mut style.description)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
            ui.label(
                egui::RichText::new(i18n::tr(
                    "Zmiana nazwy + zapis utworzy nowy plik presetu (stary pozostanie).",
                    "Renaming and saving creates a new preset file (the old one stays).",
                ))
                .small()
                .color(theme::FAINT),
            );
        });

    egui::CollapsingHeader::new(i18n::tr("Kolor i światło", "Colour and light"))
        .default_open(true)
        .show(ui, |ui| {
            f32_slider(
                ui,
                &mut style.contrast,
                -1.0..=1.0,
                i18n::tr("Kontrast", "Contrast"),
            );
            f32_slider(
                ui,
                &mut style.saturation,
                0.0..=2.0,
                i18n::tr("Nasycenie", "Saturation"),
            );
            ui.add(
                egui::Slider::new(&mut style.posterize_levels, 0..=16)
                    .text(i18n::tr("Posteryzacja (0 = wył.)", "Posterize (0 = off)")),
            );
            ui.horizontal(|ui| {
                ui.label(i18n::tr("Ton cieni", "Shadow tint"));
                ui.color_edit_button_srgb(&mut style.shadow_tint);
                ui.label(i18n::tr("Ton świateł", "Highlight tint"));
                ui.color_edit_button_srgb(&mut style.highlight_tint);
            });
            ui.horizontal(|ui| {
                ui.label(i18n::tr("Zabarwienie", "Colour cast"));
                ui.color_edit_button_srgb(&mut style.tint_color);
                ui.label(
                    egui::RichText::new(i18n::tr("globalny filtr barwny", "global colour filter"))
                        .small()
                        .color(theme::FAINT),
                );
            });
            f32_slider(
                ui,
                &mut style.tint_strength,
                0.0..=1.0,
                i18n::tr("Siła zabarwienia", "Cast strength"),
            );
        });

    egui::CollapsingHeader::new(i18n::tr("Paleta kolorów", "Colour palette"))
        .default_open(true)
        .show(ui, |ui| {
            super::palette::show(ui, style);
        });

    egui::CollapsingHeader::new(i18n::tr("Mechanika pędzla", "Brush mechanics"))
        .default_open(true)
        .show(ui, |ui| {
            egui::ComboBox::from_id_salt("brush-shape")
                .selected_text(style.brush_shape.label())
                .show_ui(ui, |ui| {
                    for shape in BrushShape::all() {
                        ui.selectable_value(&mut style.brush_shape, shape.clone(), shape.label());
                    }
                });
            f32_slider(
                ui,
                &mut style.min_brush_size,
                1.0..=120.0,
                i18n::tr("Minimalny rozmiar", "Minimum size"),
            );
            f32_slider(
                ui,
                &mut style.max_brush_size,
                2.0..=180.0,
                i18n::tr("Maksymalny rozmiar", "Maximum size"),
            );
            f32_slider(
                ui,
                &mut style.stroke_length,
                2.0..=160.0,
                i18n::tr("Długość pociągnięcia", "Stroke length"),
            );
            f32_slider(
                ui,
                &mut style.curvature,
                0.0..=1.0,
                i18n::tr("Krzywizna", "Curvature"),
            );
            f32_slider(
                ui,
                &mut style.flow_alignment,
                0.0..=1.0,
                i18n::tr("Zgodność z polem wektorowym", "Flow-field alignment"),
            );
            f32_slider(
                ui,
                &mut style.opacity,
                0.05..=1.0,
                i18n::tr("Krycie", "Opacity"),
            );
            f32_slider(
                ui,
                &mut style.wet_mix,
                0.0..=1.0,
                i18n::tr("Mieszanie na mokro", "Wet mixing"),
            );
        });

    egui::CollapsingHeader::new(i18n::tr("Wariacje koloru", "Colour variation"))
        .default_open(false)
        .show(ui, |ui| {
            f32_slider(
                ui,
                &mut style.color_jitter_hue,
                0.0..=0.5,
                i18n::tr("Jitter odcienia", "Hue jitter"),
            );
            f32_slider(
                ui,
                &mut style.color_jitter_val,
                0.0..=0.5,
                i18n::tr("Jitter jasności", "Value jitter"),
            );
        });

    egui::CollapsingHeader::new(i18n::tr("Kontur i tusz", "Contour and ink"))
        .default_open(false)
        .show(ui, |ui| {
            ui.checkbox(
                &mut style.ink_edges,
                i18n::tr("Rysuj kontur tuszem", "Draw ink contour"),
            );
            f32_slider(
                ui,
                &mut style.ink_threshold,
                0.02..=1.0,
                i18n::tr("Próg krawędzi", "Edge threshold"),
            );
            f32_slider(
                ui,
                &mut style.ink_thickness,
                0.5..=6.0,
                i18n::tr("Grubość tuszu", "Ink thickness"),
            );
            ui.horizontal(|ui| {
                ui.label(i18n::tr("Kolor tuszu", "Ink colour"));
                ui.color_edit_button_srgb(&mut style.ink_color);
            });
        });

    egui::CollapsingHeader::new(i18n::tr("Faktura i finisz", "Texture and finish"))
        .default_open(false)
        .show(ui, |ui| {
            f32_slider(
                ui,
                &mut style.impasto_strength,
                0.0..=1.0,
                i18n::tr("Impasto 3D", "3D impasto"),
            );
            egui::ComboBox::from_id_salt("surface-type")
                .selected_text(style.canvas_texture.label())
                .show_ui(ui, |ui| {
                    for surface in SurfaceType::all() {
                        ui.selectable_value(
                            &mut style.canvas_texture,
                            surface.clone(),
                            surface.label(),
                        );
                    }
                });
            f32_slider(
                ui,
                &mut style.texture_strength,
                0.0..=1.0,
                i18n::tr("Siła faktury", "Texture strength"),
            );
            ui.horizontal(|ui| {
                ui.label(i18n::tr("Pikselizacja", "Pixelation"));
                ui.add(
                    egui::Slider::new(&mut style.pixel_size, 0..=24)
                        .suffix(" px")
                        .max_decimals(0),
                )
                .on_hover_text(i18n::tr(
                    "0 wyłącza; większa wartość daje grubsze piksele.",
                    "0 disables it; higher values give coarser pixels.",
                ));
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(i18n::tr("Emulacja filmowa", "Film emulation"))
                    .small()
                    .strong(),
            );
            f32_slider(
                ui,
                &mut style.halation,
                0.0..=1.0,
                i18n::tr("Halacja świateł", "Highlight halation"),
            );
            f32_slider(
                ui,
                &mut style.grain,
                0.0..=1.0,
                i18n::tr("Ziarno taśmy", "Film grain"),
            );
            f32_slider(
                ui,
                &mut style.vignette,
                0.0..=1.0,
                i18n::tr("Winieta", "Vignette"),
            );
            f32_slider(
                ui,
                &mut style.scratches,
                0.0..=1.0,
                i18n::tr("Rysy i pył", "Scratches and dust"),
            );
        });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if ui
            .button(i18n::tr(
                "Przywróć wartości presetu",
                "Restore preset values",
            ))
            .clicked()
        {
            let lookup = app
                .selected_style
                .clone()
                .unwrap_or_else(|| app.current.name.clone());
            if let Some(original) = style_catalog.iter().find(|s| s.name == lookup).cloned() {
                app.current = original;
            }
        }
        let dirty = app.preset_dirty();
        if ui
            .add_enabled(
                dirty,
                egui::Button::new(i18n::tr("Zapisz zmiany", "Save changes"))
                    .fill(theme::ACCENT_DARK),
            )
            .clicked()
        {
            app.save_current_preset();
            // Saving must not look like a live style edit and restart the
            // render; the design already matches the saved file now.
            before = app.current.clone();
        }
        let color = if app.running {
            Color32::from_rgb(120, 200, 140)
        } else {
            theme::FAINT
        };
        ui.label(
            egui::RichText::new(if app.running {
                i18n::tr("render w toku", "rendering")
            } else {
                i18n::tr("render wstrzymany", "render paused")
            })
            .small()
            .color(color),
        );
    });

    if app.current != before {
        app.on_style_changed();
    }
}
