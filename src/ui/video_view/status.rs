//! Phase/progress card and the scrolling video log.

use super::super::{theme, PainterApp};
use crate::i18n;
use crate::video::VideoPhase;
use eframe::egui;
use egui::Color32;

pub(super) fn progress(app: &PainterApp, ui: &mut egui::Ui) {
    if app.video.phase == VideoPhase::Idle && !app.video.running {
        return;
    }
    egui::Frame::none()
        .fill(theme::CARD)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(app.video.phase.label())
                        .strong()
                        .color(theme::TEXT),
                );
                if app.video.running
                    && matches!(
                        app.video.phase,
                        VideoPhase::Extracting | VideoPhase::Encoding
                    )
                {
                    ui.add(egui::Spinner::new());
                }
            });
            if app.video.phase == VideoPhase::Painting && app.video.total > 0 {
                let fraction = app.video.completed as f32 / app.video.total as f32;
                ui.add(
                    egui::ProgressBar::new(fraction.clamp(0.0, 1.0))
                        .desired_width(f32::INFINITY)
                        .show_percentage(),
                );
                ui.label(
                    egui::RichText::new(i18n::trf(
                        || format!("{} / {} klatek", app.video.completed, app.video.total),
                        || format!("{} / {} frames", app.video.completed, app.video.total),
                    ))
                    .small()
                    .color(theme::MUTED),
                );
            }
            if app.video.phase == VideoPhase::Done && !app.video.last_cancelled {
                if let Some(output) = &app.video.last_output {
                    ui.label(
                        egui::RichText::new(i18n::trf(
                            || format!("Plik: {}", output.display()),
                            || format!("File: {}", output.display()),
                        ))
                        .small()
                        .color(theme::MUTED),
                    );
                }
            }
        });
}

pub(super) fn log(app: &PainterApp, ui: &mut egui::Ui) {
    if app.video.log.is_empty() {
        return;
    }
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(i18n::tr("Dziennik", "Log"))
            .small()
            .strong(),
    );
    egui::ScrollArea::vertical()
        .id_salt("video-log")
        .max_height(170.0)
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for line in &app.video.log {
                let color = if line.starts_with("BŁĄD") || line.starts_with("ERROR") {
                    Color32::from_rgb(232, 120, 96)
                } else {
                    theme::TEXT
                };
                ui.label(egui::RichText::new(line).small().color(color));
            }
        });
}
