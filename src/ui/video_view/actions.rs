//! Action bar plus clip picking, first-frame tuning and render start.

use super::super::{theme, PainterApp};
use super::PreviewKey;
use crate::i18n;
use crate::video::{self, VideoOptions, VideoPhase};
use eframe::egui;
use egui::Color32;
use std::path::Path;

pub(super) fn show(app: &mut PainterApp, ui: &mut egui::Ui) {
    let ready = app.video.clip.is_some() && app.video.probe.is_some() && !app.video.running;
    let previewed = preview_ready(app);
    let mut tune = false;
    let mut preview = false;
    let mut full = false;
    let mut cancel = false;
    let mut open = None;
    let mut open_dir = None;

    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                ready,
                egui::Button::new(i18n::tr(
                    "Dostosuj na klatce próbnej",
                    "Tune on a sample frame",
                )),
            )
            .on_hover_text(i18n::tr(
                "Wyciąga reprezentatywną klatkę z klipu i otwiera ją w Studiu.",
                "Extracts a representative frame from the clip and opens it in Studio.",
            ))
            .clicked()
        {
            tune = true;
        }
        if ui
            .add_enabled(
                ready,
                egui::Button::new(i18n::tr("Podgląd 5 s", "5 s preview")),
            )
            .clicked()
        {
            preview = true;
        }
        if ui
            .add_enabled(
                ready && previewed,
                egui::Button::new(i18n::tr("Renderuj cały klip", "Render full clip"))
                    .fill(theme::ACCENT_DARK),
            )
            .on_disabled_hover_text(i18n::tr(
                "Najpierw zrób podgląd 5 s dla bieżącego klipu, fps, rozmiaru i stylu.",
                "First make a 5 s preview for the current clip, fps, size and style.",
            ))
            .clicked()
        {
            full = true;
        }
        if app.video.running
            && ui
                .add(
                    egui::Button::new(i18n::tr("Anuluj", "Cancel"))
                        .fill(Color32::from_rgb(120, 48, 42)),
                )
                .clicked()
        {
            cancel = true;
        }
        if !app.video.running {
            if let Some(output) = &app.video.last_output {
                if ui.button(i18n::tr("Otwórz film", "Open movie")).clicked() {
                    open = Some(output.clone());
                }
                if let Some(parent) = output.parent() {
                    if ui
                        .button(i18n::tr("Otwórz folder", "Open folder"))
                        .clicked()
                    {
                        open_dir = Some(parent.to_path_buf());
                    }
                }
            }
        }
    });
    if ready && !previewed {
        ui.label(
            egui::RichText::new(i18n::tr(
                "Pełny render odblokuje się po udanym podglądzie 5 s dla tych ustawień.",
                "The full render unlocks after a successful 5 s preview with these settings.",
            ))
            .small()
            .color(theme::FAINT),
        );
    }
    if tune {
        tune_still(app);
    }
    if preview {
        start(app, true);
    }
    if full {
        start(app, false);
    }
    if cancel {
        if let Some(handle) = app.video.handle.as_ref() {
            handle.cancel();
        }
        app.video.log.push(
            i18n::tr(
                "Zażądano anulowania renderu wideo…",
                "Video render cancellation requested…",
            )
            .to_string(),
        );
    }
    if let Some(path) = open {
        open_file(&path);
    }
    if let Some(path) = open_dir {
        open_folder(&path);
    }
}

pub(super) fn pick_clip(app: &mut PainterApp) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter(
            i18n::tr("Wideo", "Video"),
            &["mp4", "mov", "mkv", "avi", "webm", "m4v"],
        )
        .pick_file()
    else {
        return;
    };
    match video::probe(&path) {
        Ok(probe) => {
            let info = format!(
                "{} · {} · {} · {}",
                video::format_duration(probe.duration),
                probe.size_label(),
                probe.fps_label(),
                if probe.audio {
                    i18n::tr("dźwięk", "audio")
                } else {
                    i18n::tr("bez dźwięku", "no audio")
                }
            );
            app.video.audio = probe.audio;
            app.video.clip = Some(path.clone());
            app.video.probe = Some(probe);
            app.video.last_output = None;
            app.video.last_cancelled = false;
            app.video.preview_for = None;
            app.video.previewing = false;
            app.video.preview_pending = None;
            app.video.log.clear();
            app.video.log.push(i18n::trf(
                || format!("Klip: {}", path.display()),
                || format!("Clip: {}", path.display()),
            ));
            app.video.log.push(info.clone());
            app.set_status(
                i18n::trf(
                    || format!("Wczytano klip: {info}"),
                    || format!("Loaded clip: {info}"),
                ),
                false,
            );
        }
        Err(err) => {
            app.video.clip = Some(path);
            app.video.probe = None;
            app.set_status(err, true);
        }
    }
}

fn tune_still(app: &mut PainterApp) {
    let Some(clip) = app.video.clip.clone() else {
        return;
    };
    let duration = app
        .video
        .probe
        .as_ref()
        .map(|probe| probe.duration)
        .unwrap_or(0.0);
    let side = app.video.max_side.max(64);
    match video::grab_still(&clip, duration, side) {
        Ok(path) => app.open_engine(
            path,
            side,
            i18n::tr(
                "Dostrajam styl na klatce z klipu. Wróć do Wideo, aby uruchomić render.",
                "Tuning the style on a frame from the clip. Return to Video to start the render.",
            )
            .to_string(),
        ),
        Err(err) => app.set_status(err, true),
    }
}

fn preview_key(app: &PainterApp) -> Option<PreviewKey> {
    Some(PreviewKey {
        clip: app.video.clip.clone()?,
        fps: app.video.fps,
        max_side: app.video.max_side,
        style: app.current.clone(),
    })
}

fn preview_ready(app: &PainterApp) -> bool {
    match preview_key(app) {
        Some(key) => app.video.preview_for.as_ref() == Some(&key),
        None => false,
    }
}

fn start(app: &mut PainterApp, preview: bool) {
    if !preview && !preview_ready(app) {
        app.set_status(
            i18n::tr(
                "Najpierw zrób podgląd 5 s dla bieżących ustawień — pełny render jest zablokowany.",
                "First make a 5 s preview for the current settings — the full render is locked.",
            ),
            true,
        );
        return;
    }
    let Some(clip) = app.video.clip.clone() else {
        app.set_status(
            i18n::tr("Najpierw wybierz klip.", "Choose a clip first."),
            true,
        );
        return;
    };
    let Some(probe) = app.video.probe.clone() else {
        app.set_status(
            i18n::tr(
                "Brak informacji o klipie — wybierz go ponownie.",
                "No clip information — choose the clip again.",
            ),
            true,
        );
        return;
    };
    let output = video::output_path(&clip, preview);
    let options = VideoOptions {
        clip,
        output: output.clone(),
        fps: app.video.fps,
        max_side: app.video.max_side,
        preview_secs: preview.then_some(video::PREVIEW_SECS),
        keep_frames: app.video.keep_frames,
        audio: app.video.audio && probe.audio,
    };
    let style = app.current.clone();
    let style_name = style.name.clone();
    if preview {
        app.video.preview_pending = preview_key(app);
        app.video.previewing = true;
    } else {
        app.video.previewing = false;
        app.video.preview_pending = None;
    }
    let label = if preview {
        i18n::tr("podgląd 5 s", "5 s preview")
    } else {
        i18n::tr("cały klip", "full clip")
    };
    app.video.handle = Some(video::start_video(options, style));
    app.running = false;
    app.video.running = true;
    app.video.phase = VideoPhase::Extracting;
    app.video.completed = 0;
    app.video.total = 0;
    app.video.last_output = None;
    app.video.last_cancelled = false;
    app.video.log.clear();
    app.video.log.push(i18n::trf(
        || format!("Start ({label}) · styl {style_name}."),
        || format!("Start ({label}) · style {style_name}."),
    ));
    app.set_status(
        i18n::trf(
            || format!("Wideo: {label} — rozkładam klatki…"),
            || format!("Video: {label} — extracting frames…"),
        ),
        false,
    );
}

fn open_file(path: &Path) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(path)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

fn open_folder(path: &Path) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(path).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}
