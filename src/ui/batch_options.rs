//! Central batch panel: style choice, first-image tuning, controls and log.

use super::{batch_output, theme, PainterApp};
use crate::i18n;
use eframe::egui;
use egui::Color32;
use std::path::Path;
use std::time::Instant;

pub(crate) fn panel(app: &mut PainterApp, ui: &mut egui::Ui) {
    ui.heading(i18n::tr("Przetwarzanie wsadowe", "Batch processing"));
    let intro = if app.batch.keyframes {
        i18n::tr(
            "Cała seria klatek dostaje jeden styl. Najpierw dostrój go na pierwszej klatce kluczowej.",
            "The whole frame sequence gets one style. Tune it on the first keyframe first.",
        )
    } else {
        i18n::tr(
            "Cała seria dostaje jeden styl. Najpierw dostrój go na pierwszym zdjęciu.",
            "The whole series gets one style. Tune it on the first image first.",
        )
    };
    ui.label(egui::RichText::new(intro).small().color(theme::MUTED));
    ui.add_space(8.0);

    batch_output::settings(app, ui);
    ui.add_space(6.0);
    ui.separator();

    ui.label(egui::RichText::new(i18n::tr("Styl partii", "Batch style")).strong());
    style_combo(app, ui, "batch-style");

    let ready = !app.batch.sources.is_empty() && !app.batch.running;
    let tune_label = if app.batch.keyframes {
        i18n::tr("Dostosuj na 1. klatce", "Tune on 1st frame")
    } else {
        i18n::tr("Dostosuj na 1. zdjęciu", "Tune on 1st image")
    };
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(ready, egui::Button::new(tune_label))
            .on_hover_text(i18n::tr(
                "Otwiera pierwszy plik serii w Studiu. Zmiany stylu działają na całą partię.",
                "Opens the first file of the series in Studio. Style changes apply to the whole batch.",
            ))
            .clicked()
        {
            batch_output::tune_first(app);
        }
        ui.label(
            egui::RichText::new(i18n::tr(
                "tuning w Studiu → wróć tutaj i uruchom serię",
                "tune in Studio → come back and run the batch",
            ))
            .small()
            .color(theme::FAINT),
        );
    });

    ui.add_space(6.0);
    let style_name = i18n::preset(&app.current).name.to_string();
    let summary = if app.batch.keyframes {
        i18n::trf(
            || {
                format!(
                    "{} klatek · styl: {} · klatki kluczowe: {} z {} (co {})",
                    app.batch.sources.len(),
                    style_name,
                    app.batch.selected_count(),
                    app.batch.sources.len(),
                    app.batch.step()
                )
            },
            || {
                format!(
                    "{} frames · style: {} · keyframes: {} of {} (every {})",
                    app.batch.sources.len(),
                    style_name,
                    app.batch.selected_count(),
                    app.batch.sources.len(),
                    app.batch.step()
                )
            },
        )
    } else {
        i18n::trf(
            || format!("{} zdjęć · styl: {}", app.batch.sources.len(), style_name),
            || {
                let noun = if app.batch.sources.len() == 1 {
                    "image"
                } else {
                    "images"
                };
                format!(
                    "{} {} · style: {}",
                    app.batch.sources.len(),
                    noun,
                    style_name
                )
            },
        )
    };
    ui.label(egui::RichText::new(summary).small().color(theme::MUTED));

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                ready,
                egui::Button::new(i18n::tr("Rozpocznij partię", "Start batch"))
                    .fill(theme::ACCENT_DARK),
            )
            .clicked()
        {
            batch_output::begin(app);
        }
        if app.batch.running
            && ui
                .add(
                    egui::Button::new(i18n::tr("Anuluj", "Cancel"))
                        .fill(Color32::from_rgb(120, 48, 42)),
                )
                .clicked()
        {
            if let Some(handle) = app.batch.handle.as_ref() {
                handle.cancel();
            }
            app.batch
                .log
                .push(i18n::tr("Zażądano anulowania…", "Cancellation requested…").to_string());
        }
        if !app.batch.saved.is_empty()
            && ui
                .button(i18n::tr("Otwórz folder wyników", "Open results folder"))
                .clicked()
        {
            let root = app.batch.last_root.clone().or_else(|| {
                app.batch
                    .saved
                    .first()
                    .and_then(|p| p.parent())
                    .map(Path::to_path_buf)
            });
            if let Some(dir) = root {
                let _ = std::process::Command::new("explorer").arg(dir).spawn();
            }
        }
    });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui
            .checkbox(
                &mut app.batch.sleep_after,
                i18n::tr(
                    "Uśpij komputer po zakończeniu partii",
                    "Sleep the computer after the batch",
                ),
            )
            .changed()
            && !app.batch.sleep_after
        {
            app.batch.sleep_at = None;
        }
        ui.label(
            egui::RichText::new(i18n::tr(
                "5 s na anulowanie; nie działa po anulowanej partii",
                "5 s to cancel; ignored after a cancelled batch",
            ))
            .small()
            .color(theme::FAINT),
        );
    });
    if let Some(at) = app.batch.sleep_at {
        let left = at
            .saturating_duration_since(Instant::now())
            .as_secs_f32()
            .ceil()
            .max(0.0) as u64;
        ui.label(
            egui::RichText::new(i18n::trf(
                || format!("Komputer uśnie za {left} s — odznacz opcję, aby anulować."),
                || format!("The computer will sleep in {left} s — uncheck the option to cancel."),
            ))
            .small()
            .color(theme::ACCENT_HOVER),
        );
    }

    if app.batch.total > 0 {
        let frac = app.batch.completed as f32 / app.batch.total as f32;
        ui.add_space(8.0);
        ui.add(
            egui::ProgressBar::new(frac.clamp(0.0, 1.0))
                .desired_width(f32::INFINITY)
                .show_percentage(),
        );
        let cancelled = app.batch.cancelled;
        ui.label(
            egui::RichText::new(i18n::trf(
                || {
                    format!(
                        "{} / {} renderów{}",
                        app.batch.completed,
                        app.batch.total,
                        if cancelled { "  •  anulowano" } else { "" }
                    )
                },
                || {
                    format!(
                        "{} / {} renders{}",
                        app.batch.completed,
                        app.batch.total,
                        if cancelled { "  •  cancelled" } else { "" }
                    )
                },
            ))
            .small()
            .color(theme::MUTED),
        );
    }

    ui.add_space(6.0);
    ui.separator();
    ui.label(
        egui::RichText::new(i18n::tr("Dziennik", "Log"))
            .small()
            .strong(),
    );
    egui::ScrollArea::vertical()
        .id_salt("batch-log")
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for line in &app.batch.log {
                let color = if line.starts_with("BŁĄD") || line.starts_with("ERROR") {
                    Color32::from_rgb(232, 120, 96)
                } else {
                    theme::TEXT
                };
                ui.label(egui::RichText::new(line).small().color(color));
            }
        });
}

/// Style picker shared by the batch and video tabs. Picking a style updates
/// `app.current`, so both tabs always render with the tuned preset.
pub(crate) fn style_combo(app: &mut PainterApp, ui: &mut egui::Ui, id: &str) {
    let names: Vec<String> = app
        .styles
        .iter()
        .map(|style| {
            let view = i18n::preset(style);
            format!("{}  ·  {}", view.name, view.category)
        })
        .collect();
    let current = app
        .styles
        .iter()
        .position(|style| style.name == app.current.name);
    let selected = current
        .and_then(|index| names.get(index).cloned())
        .unwrap_or_else(|| i18n::preset(&app.current).name.to_string());
    let mut picked = current;
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt(id)
            .selected_text(selected)
            .width(320.0)
            .show_ui(ui, |ui| {
                for (index, label) in names.iter().enumerate() {
                    if ui.selectable_label(current == Some(index), label).clicked() {
                        picked = Some(index);
                    }
                }
            });
    });
    if let Some(index) = picked {
        if current != Some(index) {
            app.select_style(index);
        }
    }
}
