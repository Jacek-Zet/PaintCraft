//! Batch output planning: destination folders, path preview, first-image
//! tuning and job creation.

use super::batch_view::OutputMode;
use super::{theme, PainterApp};
use crate::batch::{output_path, start_batch, BatchJob, BatchOptions, KEYFRAME_SUBFOLDER};
use crate::i18n;
use eframe::egui;
use std::path::{Path, PathBuf};

fn safe_subfolder(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').trim();
    if trimmed.is_empty() {
        i18n::tr("Przemalowane", "Repainted").to_string()
    } else {
        trimmed.to_string()
    }
}

fn custom_base(output_dir: &str) -> PathBuf {
    let raw = output_dir.trim();
    if raw.is_empty() {
        PathBuf::from("output")
    } else {
        PathBuf::from(raw)
    }
}

/// Destination base folder for one source: a subfolder next to it or under the
/// custom root; keyframe mode always uses `KEYFRAMES` beside the frames.
fn base_dir(app: &PainterApp, source: &Path) -> PathBuf {
    let parent = source
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    if app.batch.keyframes {
        return parent.join(KEYFRAME_SUBFOLDER);
    }
    match app.batch.save_mode {
        OutputMode::NextToSource => parent.join(safe_subfolder(&app.batch.subfolder)),
        OutputMode::CustomDir => custom_base(&app.batch.output_dir),
    }
}

/// Output-mode controls, keyframe sampling, destination preview and scaling.
pub(crate) fn settings(app: &mut PainterApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.checkbox(
            &mut app.batch.keyframes,
            i18n::tr("Klatki kluczowe (sekwencja filmowa)", "Keyframes (film sequence)"),
        )
        .on_hover_text(i18n::tr(
            "Przerysowuje tylko co N-tą klatkę i zapisuje je w folderze KEYFRAMES obok źródeł.",
            "Repaints only every Nth frame and saves them in a KEYFRAMES folder next to the sources.",
        ));
        ui.label(
            egui::RichText::new(i18n::tr(
                "pomija większość klatek, zostawia kluczowe",
                "skips most frames, keeps the key ones",
            ))
            .small()
            .color(theme::FAINT),
        );
    });

    if app.batch.keyframes {
        keyframe_settings(app, ui);
    } else {
        destination_settings(app, ui);
    }

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(i18n::tr("Skalowanie (maks. bok)", "Scaling (max side)"));
        ui.add(
            egui::Slider::new(&mut app.batch.max_side, 256..=3840)
                .suffix(" px")
                .max_decimals(0),
        );
    });
}

fn destination_settings(app: &mut PainterApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.radio_value(
            &mut app.batch.save_mode,
            OutputMode::NextToSource,
            i18n::tr(
                "Podfolder przy plikach źródłowych",
                "Subfolder next to the source files",
            ),
        );
        ui.radio_value(
            &mut app.batch.save_mode,
            OutputMode::CustomDir,
            i18n::tr("Własny folder", "Custom folder"),
        );
    });

    match app.batch.save_mode {
        OutputMode::NextToSource => {
            ui.horizontal(|ui| {
                ui.label(i18n::tr("Nazwa podfolderu", "Subfolder name"));
                ui.add(egui::TextEdit::singleline(&mut app.batch.subfolder).desired_width(220.0));
                ui.label(
                    egui::RichText::new(i18n::tr(
                        "tworzony automatycznie",
                        "created automatically",
                    ))
                    .small()
                    .color(theme::FAINT),
                );
            });
            if let Some(source) = app.batch.sources.first() {
                let base = base_dir(app, source);
                let preview = output_path(source, &app.current, &base, false);
                ui.label(
                    egui::RichText::new(i18n::trf(
                        || format!("Wynik np.: {}", preview.display()),
                        || format!("Output e.g.: {}", preview.display()),
                    ))
                    .small()
                    .color(theme::MUTED),
                );
            }
        }
        OutputMode::CustomDir => {
            ui.horizontal(|ui| {
                ui.label(i18n::tr("Folder wyjściowy", "Output folder"));
                ui.add(egui::TextEdit::singleline(&mut app.batch.output_dir).desired_width(300.0));
                if ui.button(i18n::tr("Wybierz…", "Choose…")).clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        app.batch.output_dir = dir.display().to_string();
                    }
                }
            });
            if let Some(source) = app.batch.sources.first() {
                let base = custom_base(&app.batch.output_dir);
                let preview = output_path(source, &app.current, &base, false);
                ui.label(
                    egui::RichText::new(i18n::trf(
                        || format!("Wynik np.: {}", preview.display()),
                        || format!("Output e.g.: {}", preview.display()),
                    ))
                    .small()
                    .color(theme::MUTED),
                );
            }
        }
    }
    ui.label(
        egui::RichText::new(i18n::tr(
            "Nazwa pliku wynikowego pozostaje taka sama jak źródła (rozszerzenie .png).",
            "The output file name stays the same as the source (with a .png extension).",
        ))
        .small()
        .color(theme::FAINT),
    );
}

fn keyframe_settings(app: &mut PainterApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(i18n::tr("Co którą klatkę", "Every Nth frame"));
        ui.add(egui::Slider::new(&mut app.batch.keyframe_interval, 1..=30).max_decimals(0));
        let (selected, total) = (app.batch.selected_count(), app.batch.sources.len());
        ui.label(
            egui::RichText::new(i18n::trf(
                || format!("{selected} z {total} klatek"),
                || format!("{selected} of {total} frames"),
            ))
            .small()
            .color(theme::MUTED),
        );
    });
    if let Some(source) = app.batch.sources.first() {
        let base = base_dir(app, source);
        let preview = output_path(source, &app.current, &base, false);
        ui.label(
            egui::RichText::new(i18n::trf(
                || format!("Wynik np.: {}", preview.display()),
                || format!("Output e.g.: {}", preview.display()),
            ))
            .small()
            .color(theme::MUTED),
        );
    }

    let mut parents: Vec<&Path> = Vec::new();
    for source in &app.batch.sources {
        if let Some(parent) = source.parent() {
            if !parents.contains(&parent) {
                parents.push(parent);
            }
        }
    }
    if parents.len() > 1 {
        ui.label(
            egui::RichText::new(i18n::tr(
                "Uwaga: kolejka zawiera pliki z kilku folderów — o wyborze klatek decyduje kolejność listy.",
                "Note: the queue contains files from several folders — list order decides which frames are sampled.",
            ))
            .small()
            .color(theme::ACCENT_HOVER),
        );
    }
    ui.label(
        egui::RichText::new(i18n::trf(
            || {
                format!(
                    "Folder wynikowy: {KEYFRAME_SUBFOLDER} obok klatek źródłowych; nazwy plików bez zmian."
                )
            },
            || {
                format!(
                    "Output folder: {KEYFRAME_SUBFOLDER} next to the source frames; file names unchanged."
                )
            },
        ))
        .small()
        .color(theme::FAINT),
    );
}

/// Load the first sampled source into Studio so the preset can be tuned.
pub(crate) fn tune_first(app: &mut PainterApp) {
    let Some(&index) = app.batch.selected_indices().first() else {
        app.set_status(
            i18n::tr(
                "Najpierw dodaj zdjęcia do kolejki.",
                "Add images to the queue first.",
            ),
            true,
        );
        return;
    };
    let Some(path) = app.batch.sources.get(index).cloned() else {
        app.set_status(
            i18n::tr(
                "Nie można odczytać pierwszej klatki.",
                "Cannot read the first frame.",
            ),
            true,
        );
        return;
    };
    let max_side = app.batch.max_side.max(64);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string());
    let message = if app.batch.keyframes {
        i18n::trf(
            || {
                format!(
                    "Dostrajam styl na pierwszej klatce kluczowej ({name}). Wróć do Batch, aby uruchomić serię."
                )
            },
            || {
                format!(
                    "Tuning the style on the first keyframe ({name}). Return to Batch to run the series."
                )
            },
        )
    } else {
        i18n::trf(
            || {
                format!(
                    "Dostrajam styl na pierwszym zdjęciu ({name}). Wróć do Batch, aby uruchomić serię."
                )
            },
            || {
                format!(
                    "Tuning the style on the first image ({name}). Return to Batch to run the series."
                )
            },
        )
    };
    app.open_engine(path, max_side, message);
}

/// Build one job per queued photo, all using the tuned current style.
pub(crate) fn begin(app: &mut PainterApp) {
    if app.batch.sources.is_empty() {
        app.set_status(
            i18n::tr("Dodaj obrazy do kolejki.", "Add images to the queue first."),
            true,
        );
        return;
    }
    let indices = app.batch.selected_indices();
    let style = app.current.clone();
    let mut jobs = Vec::with_capacity(indices.len());
    let mut first_root: Option<PathBuf> = None;
    for index in indices {
        let source = &app.batch.sources[index];
        let base = base_dir(app, source);
        if first_root.is_none() {
            first_root = Some(base.clone());
        }
        jobs.push(BatchJob {
            source: source.clone(),
            style: style.clone(),
            output: output_path(source, &style, &base, false),
        });
    }
    let total = jobs.len();
    let options = BatchOptions {
        max_side: app.batch.max_side.max(64),
    };
    app.batch.handle = Some(start_batch(jobs, options));
    app.batch.running = true;
    app.batch.total = total;
    app.batch.completed = 0;
    app.batch.saved.clear();
    app.batch.errors.clear();
    app.batch.cancelled = false;
    app.batch.sleep_at = None;
    app.batch.last_root = first_root.clone();
    app.batch.log.clear();
    if app.batch.keyframes {
        app.batch.log.push(i18n::trf(
            || {
                format!(
                    "Klatki kluczowe: co {} ({} z {} klatek).",
                    app.batch.step(),
                    total,
                    app.batch.sources.len()
                )
            },
            || {
                format!(
                    "Keyframes: every {} ({} of {} frames).",
                    app.batch.step(),
                    total,
                    app.batch.sources.len()
                )
            },
        ));
    }
    let style_name = i18n::preset(&style).name.to_string();
    app.batch.log.push(i18n::trf(
        || format!("Uruchomiono {total} renderów stylu {style_name}."),
        || format!("Started {total} renders using {style_name}."),
    ));
    if let Some(root) = &first_root {
        app.batch.log.push(i18n::trf(
            || format!("Folder wynikowy: {}", root.display()),
            || format!("Output folder: {}", root.display()),
        ));
    }
    app.set_status(
        i18n::trf(
            || format!("Partia: {total} renderów w toku."),
            || format!("Batch: {total} renders in progress."),
        ),
        false,
    );
}
