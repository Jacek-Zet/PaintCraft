//! Studio view: style catalogue, live modifiers and the canvas preview.

use super::{canvas, modifiers, theme, PainterApp};
use crate::i18n::{self, Lang};
use crate::presets::CATEGORIES;
use eframe::egui;
use egui::{Align2, FontId, Sense};

pub(crate) fn show(app: &mut PainterApp, ctx: &egui::Context) {
    egui::SidePanel::left("style-catalog")
        .resizable(true)
        .default_width(330.0)
        .width_range(290.0..=460.0)
        .frame(
            egui::Frame::side_top_panel(&ctx.style())
                .inner_margin(egui::Margin::symmetric(12.0, 10.0)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    catalog(app, ui);
                    ui.add_space(4.0);
                    modifiers::show(app, ui);
                });
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            canvas::show(app, ui);
        });
}

fn ellipsize(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// One catalogue row: category bar, style name, era and a category tag.
/// Drawn manually so the selected and hover states stay readable on the dark
/// background instead of inheriting the dim `SelectableLabel` palette.
fn style_row(
    ui: &mut egui::Ui,
    name: &str,
    era: &str,
    category_label: &str,
    category_key: &str,
    description: &str,
    selected: bool,
) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if selected {
            theme::CARD_ACTIVE
        } else if response.hovered() {
            theme::CARD_HOVER
        } else {
            theme::CARD
        };
        let painter = ui.painter();
        painter.rect_filled(rect, 6.0, fill);
        if selected {
            painter.rect_stroke(rect, 6.0, egui::Stroke::new(1.0_f32, theme::ACCENT));
        }
        let bar = egui::Rect::from_min_size(
            rect.min + egui::vec2(0.0, 6.0),
            egui::vec2(3.0, rect.height() - 12.0),
        );
        painter.rect_filled(bar, 1.5, theme::category_color(category_key));

        let name_color = if selected {
            theme::ACCENT_TEXT
        } else {
            theme::TEXT
        };
        painter.text(
            rect.left_top() + egui::vec2(12.0, 6.0),
            Align2::LEFT_TOP,
            ellipsize(name, 30),
            FontId::proportional(14.0),
            name_color,
        );
        painter.text(
            rect.left_bottom() + egui::vec2(12.0, -6.0),
            Align2::LEFT_BOTTOM,
            ellipsize(era, 26),
            FontId::proportional(10.5),
            theme::MUTED,
        );
        painter.text(
            rect.right_bottom() + egui::vec2(-10.0, -6.0),
            Align2::RIGHT_BOTTOM,
            category_label,
            FontId::proportional(10.5),
            theme::category_color(category_key),
        );
    }
    let clicked = response.clicked();
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if !description.is_empty() {
            response.on_hover_text(description);
        }
    }
    clicked
}

fn catalog(app: &mut PainterApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.heading(i18n::tr("Katalog stylów", "Style catalogue"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(i18n::trf(
                    || format!("{} pozycji", app.styles.len()),
                    || {
                        let noun = if app.styles.len() == 1 {
                            "entry"
                        } else {
                            "entries"
                        };
                        format!("{} {noun}", app.styles.len())
                    },
                ))
                .small()
                .color(theme::MUTED),
            );
        });
    });
    ui.add_space(2.0);

    ui.horizontal_wrapped(|ui| {
        let labels = std::iter::once((i18n::tr("Wszystkie", "All").to_string(), String::new()))
            .chain(CATEGORIES.iter().map(|category| {
                (
                    i18n::category_label(category).into_owned(),
                    category.to_string(),
                )
            }))
            .collect::<Vec<_>>();
        for (index, (label, key)) in labels.iter().enumerate() {
            let selected = app.filter == index;
            let color = if selected {
                theme::ACCENT_TEXT
            } else if index == 0 {
                theme::MUTED
            } else {
                theme::category_color(key)
            };
            if ui
                .selectable_label(selected, egui::RichText::new(label).small().color(color))
                .clicked()
            {
                app.filter = index;
            }
        }
    });
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.search)
                .hint_text(i18n::tr(
                    "Szukaj stylu, epoki, autora…",
                    "Search style, era, artist…",
                ))
                .desired_width(f32::INFINITY),
        );
        if !app.search.is_empty() && ui.small_button("×").clicked() {
            app.search.clear();
        }
    });

    let needle = app.search.to_lowercase();
    let category = if app.filter == 0 {
        None
    } else {
        CATEGORIES.get(app.filter - 1).copied()
    };
    type Row = (usize, String, String, String, String, String, bool);
    let filtered: Vec<Row> = app
        .styles
        .iter()
        .enumerate()
        .filter_map(|(i, style)| {
            let category_ok = category.map(|c| style.category == c).unwrap_or(true);
            if !category_ok {
                return None;
            }
            let view = i18n::preset(style);
            let name = view.name.to_string();
            let category_display = view.category.to_string();
            let era = view.era.to_string();
            let description = view.description.to_string();
            let search_ok = needle.is_empty()
                || name.to_lowercase().contains(&needle)
                || category_display.to_lowercase().contains(&needle)
                || era.to_lowercase().contains(&needle)
                || description.to_lowercase().contains(&needle);
            search_ok.then_some((
                i,
                name,
                category_display,
                style.category.clone(),
                era,
                description,
                app.selected_style.as_deref() == Some(style.name.as_str()),
            ))
        })
        .collect();

    let mut clicked: Option<usize> = None;
    egui::Frame::none()
        .fill(theme::BG)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(5.0, 5.0))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("style-list")
                .max_height(272.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if filtered.is_empty() {
                        ui.label(
                            egui::RichText::new(i18n::tr(
                                "Brak stylów dla tego filtra.",
                                "No styles match this filter.",
                            ))
                            .small()
                            .color(theme::MUTED),
                        );
                    }
                    let mut last_category = "";
                    for (index, name, category_display, category_key, era, description, selected) in
                        &filtered
                    {
                        if category.is_none() && category_key.as_str() != last_category {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                let color = theme::category_color(category_key);
                                let (bar, _) =
                                    ui.allocate_exact_size(egui::vec2(3.0, 12.0), Sense::hover());
                                ui.painter().rect_filled(bar, 1.5, color);
                                ui.label(
                                    egui::RichText::new(category_display.to_uppercase())
                                        .small()
                                        .strong()
                                        .color(color),
                                );
                            });
                            last_category = category_key;
                        }
                        if style_row(
                            ui,
                            name,
                            era,
                            category_display,
                            category_key,
                            description,
                            *selected,
                        ) {
                            clicked = Some(*index);
                        }
                        ui.add_space(2.0);
                    }
                });
        });
    if let Some(index) = clicked {
        app.select_style(index);
    }

    ui.add_space(6.0);
    let dirty = app.preset_dirty();
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(i18n::tr("Importuj JSON", "Import JSON"))
            .clicked()
        {
            app.import_preset_clicked();
        }
        let save_label = if dirty {
            i18n::tr("Zapisz zmiany ●", "Save changes ●")
        } else {
            i18n::tr("Zapisz zmiany", "Save changes")
        };
        let save = egui::Button::new(save_label).fill(if dirty {
            theme::ACCENT_DARK
        } else {
            theme::CARD
        });
        if ui
            .add_enabled(dirty, save)
            .on_hover_text(i18n::tr(
                "Nadpisuje plik JSON aktualnego presetu (Ctrl+S)",
                "Overwrites the current preset JSON file (Ctrl+S)",
            ))
            .clicked()
        {
            app.save_current_preset();
        }
        if ui
            .button(i18n::tr("Zapisz jako nowy…", "Save as new…"))
            .clicked()
        {
            app.open_save_dialog_clicked();
        }
        if ui
            .button(i18n::tr("Odśwież folder", "Refresh folder"))
            .clicked()
        {
            app.refresh_catalog();
        }
    });

    ui.add_space(8.0);
    let view = i18n::preset(&app.current);
    egui::Frame::none()
        .fill(theme::CARD)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .rounding(7.0)
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(view.name.as_ref())
                    .strong()
                    .size(15.0)
                    .color(theme::TEXT),
            );
            ui.label(
                egui::RichText::new(format!("{}  •  {}", view.category, view.era))
                    .small()
                    .color(theme::category_color(&app.current.category)),
            );
            ui.label(
                egui::RichText::new(i18n::tr(
                    "Najedź na styl w katalogu, aby zobaczyć opis.",
                    "Hover a style in the catalogue to see its description.",
                ))
                .small()
                .color(theme::FAINT),
            );
            if app.preset_dirty() {
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(if i18n::lang() == Lang::En {
                        "● unsaved changes — Ctrl+S"
                    } else {
                        "● niezapisane zmiany — Ctrl+S"
                    })
                    .small()
                    .color(theme::ACCENT_HOVER),
                );
            }
        });
}
