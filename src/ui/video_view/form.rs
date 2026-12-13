//! Clip card, quality settings and the honest temporal-coherence warning.

use super::super::{batch_options, theme, PainterApp};
use super::actions;
use crate::i18n;
use crate::video;
use eframe::egui;

pub(super) fn clip_card(app: &mut PainterApp, ui: &mut egui::Ui) {
    let mut choose = false;
    egui::Frame::none()
        .fill(theme::CARD)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(i18n::tr("Klip źródłowy", "Source clip")).strong(),
                );
                if ui
                    .add_enabled(
                        !app.video.running,
                        egui::Button::new(i18n::tr("Wybierz klip…", "Choose clip…")),
                    )
                    .clicked()
                {
                    choose = true;
                }
            });
            if let Some(clip) = &app.video.clip {
                ui.label(
                    egui::RichText::new(clip.display().to_string())
                        .small()
                        .color(theme::TEXT),
                );
            } else {
                ui.label(
                    egui::RichText::new(i18n::tr(
                        "Nie wybrano klipu. Obsługiwane: MP4, MOV, MKV, AVI, WEBM.",
                        "No clip selected. Supported: MP4, MOV, MKV, AVI, WEBM.",
                    ))
                    .small()
                    .color(theme::FAINT),
                );
            }
            if let Some(probe) = &app.video.probe {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    info_chip(ui, i18n::tr("Czas", "Duration"), video::format_duration(probe.duration));
                    info_chip(ui, i18n::tr("Obraz", "Image"), probe.size_label());
                    info_chip(ui, i18n::tr("Źródło", "Source"), probe.fps_label());
                    info_chip(
                        ui,
                        i18n::tr("Dźwięk", "Audio"),
                        if probe.audio {
                            i18n::tr("tak", "yes")
                        } else {
                            i18n::tr("brak", "none")
                        }
                        .to_string(),
                    );
                });
                let preview = probe.frames_estimate(app.video.fps, Some(video::PREVIEW_SECS));
                let full = probe.frames_estimate(app.video.fps, None);
                ui.label(
                    egui::RichText::new(i18n::trf(
                        || {
                            format!(
                                "Szacunkowo: {preview} klatek w podglądzie 5 s · {full} klatek w całym klipie."
                            )
                        },
                        || {
                            format!(
                                "Estimated: {preview} frames in the 5 s preview · {full} frames in the full clip."
                            )
                        },
                    ))
                    .small()
                    .color(theme::MUTED),
                );
            }
        });
    if choose {
        actions::pick_clip(app);
    }
}

fn info_chip(ui: &mut egui::Ui, label: &str, value: String) {
    ui.label(
        egui::RichText::new(format!("{label}: {value}"))
            .small()
            .color(theme::MUTED),
    );
}

pub(super) fn settings(app: &mut PainterApp, ui: &mut egui::Ui) {
    egui::Frame::none()
        .fill(theme::PANEL)
        .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.add_enabled_ui(!app.video.running, |ui| {
                ui.label(egui::RichText::new(i18n::tr("Styl partii", "Batch style")).strong());
                batch_options::style_combo(app, ui, "video-style");

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(i18n::tr("Klatki wynikowe", "Output frames"));
                    egui::ComboBox::from_id_salt("video-fps")
                        .selected_text(format!("{} fps", app.video.fps))
                        .width(110.0)
                        .show_ui(ui, |ui| {
                            for fps in [12, 15, 24, 30] {
                                ui.selectable_value(&mut app.video.fps, fps, format!("{fps} fps"));
                            }
                        });
                    ui.label(i18n::tr("Maks. bok", "Max side"));
                    egui::ComboBox::from_id_salt("video-side")
                        .selected_text(format!("{} px", app.video.max_side))
                        .width(110.0)
                        .show_ui(ui, |ui| {
                            for side in [640, 960, 1280, 1920] {
                                ui.selectable_value(
                                    &mut app.video.max_side,
                                    side,
                                    format!("{side} px"),
                                );
                            }
                        });
                });

                let has_audio = app
                    .video
                    .probe
                    .as_ref()
                    .map(|probe| probe.audio)
                    .unwrap_or(false);
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled(
                        has_audio,
                        egui::Checkbox::new(
                            &mut app.video.audio,
                            i18n::tr("Zachowaj dźwięk", "Keep audio"),
                        ),
                    );
                    ui.checkbox(
                        &mut app.video.keep_frames,
                        i18n::tr("Zostaw klatki do wglądu", "Keep frames for review"),
                    );
                });
                if app.video.keep_frames {
                    if let Some(clip) = &app.video.clip {
                        ui.label(
                            egui::RichText::new(i18n::trf(
                                || {
                                    format!(
                                        "Klatki: {} (folder jest czyszczony przed nowym renderem)",
                                        video::frames_root(clip).display()
                                    )
                                },
                                || {
                                    format!(
                                        "Frames: {} (the folder is cleared before a new render)",
                                        video::frames_root(clip).display()
                                    )
                                },
                            ))
                            .small()
                            .color(theme::FAINT),
                        );
                    }
                }
                if let Some(clip) = &app.video.clip {
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(i18n::trf(
                            || format!("Podgląd: {}", video::output_path(clip, true).display()),
                            || format!("Preview: {}", video::output_path(clip, true).display()),
                        ))
                        .small()
                        .color(theme::MUTED),
                    );
                    ui.label(
                        egui::RichText::new(i18n::trf(
                            || format!("Cały klip: {}", video::output_path(clip, false).display()),
                            || format!("Full clip: {}", video::output_path(clip, false).display()),
                        ))
                        .small()
                        .color(theme::MUTED),
                    );
                }
            });
        });
}

pub(super) fn warning(ui: &mut egui::Ui) {
    egui::Frame::none()
        .fill(theme::ACCENT_DARK)
        .stroke(egui::Stroke::new(1.0_f32, theme::ACCENT))
        .rounding(8.0)
        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.set_max_width(ui.available_width());
            ui.add(
                egui::Label::new(
                    egui::RichText::new(i18n::tr(
                        "Uwaga: szybki ruch i drobny detal powodują „wrzenie” pociągnięć. Zacznij od podglądu 5 s. Najstabilniejsze są style graficzne: komiks, pixel art, noir, flat.",
                        "Note: fast motion and fine detail make strokes “boil”. Start with the 5 s preview. Graphic styles are the most stable: comic, pixel art, noir, flat.",
                    ))
                    .small()
                    .color(theme::ACCENT_TEXT),
                )
                .wrap(),
            );
        });
}
