//! Left-hand batch queue panel: add files/folders and remove entries.

use super::batch_view::OutputMode;
use super::{theme, PainterApp};
use crate::i18n;
use eframe::egui;
use std::cmp::Ordering;
use std::path::{Path, PathBuf};

fn is_image(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "bmp" | "tif" | "tiff" | "webp")
    )
}

fn push_unique(dest: &mut Vec<PathBuf>, incoming: Vec<PathBuf>) {
    for path in incoming {
        if !dest.iter().any(|p| p == &path) {
            dest.push(path);
        }
    }
}

/// Split a file name into digit and non-digit runs.
fn natural_chunks(name: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut prev_digit = None;
    for (i, ch) in name.char_indices() {
        let digit = ch.is_ascii_digit();
        if let Some(prev) = prev_digit {
            if prev != digit {
                out.push(&name[start..i]);
                start = i;
            }
        }
        prev_digit = Some(digit);
    }
    if start < name.len() {
        out.push(&name[start..]);
    }
    out
}

/// Natural file order, so `frame_2` precedes `frame_10`. Frame sampling
/// depends on this order, and lexicographic sorting gets it wrong.
fn natural_cmp(a: &Path, b: &Path) -> Ordering {
    let a_name = a
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let b_name = b
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let a_parts = natural_chunks(&a_name);
    let b_parts = natural_chunks(&b_name);
    for (x, y) in a_parts.iter().zip(b_parts.iter()) {
        let order = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(nx), Ok(ny)) => nx.cmp(&ny),
            _ => x.cmp(y),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    a_parts
        .len()
        .cmp(&b_parts.len())
        .then_with(|| a_name.cmp(&b_name))
}

pub(crate) fn panel(app: &mut PainterApp, ctx: &egui::Context) {
    egui::SidePanel::left("batch-queue")
        .resizable(true)
        .default_width(340.0)
        .width_range(280.0..=520.0)
        .show(ctx, |ui| {
            ui.heading(i18n::tr("Kolejka obrazów", "Image queue"));
            let header = if app.batch.keyframes {
                i18n::trf(
                    || {
                        format!(
                            "{} plików · klatki kluczowe: {} (co {})",
                            app.batch.sources.len(),
                            app.batch.selected_count(),
                            app.batch.step()
                        )
                    },
                    || {
                        format!(
                            "{} files · keyframes: {} (every {})",
                            app.batch.sources.len(),
                            app.batch.selected_count(),
                            app.batch.step()
                        )
                    },
                )
            } else {
                i18n::trf(
                    || format!("{} plików", app.batch.sources.len()),
                    || {
                        let noun = if app.batch.sources.len() == 1 {
                            "file"
                        } else {
                            "files"
                        };
                        format!("{} {noun}", app.batch.sources.len())
                    },
                )
            };
            ui.label(egui::RichText::new(header).small().color(theme::MUTED));
            if app.batch.keyframes {
                ui.label(
                    egui::RichText::new(i18n::tr(
                        "◆ klatki kluczowe — tylko one zostaną przerysowane.",
                        "◆ keyframes — only these will be repainted.",
                    ))
                    .small()
                    .color(theme::FAINT),
                );
            }
            let hint = if app.batch.keyframes {
                i18n::tr(
                    "Wyniki trafią do folderu KEYFRAMES obok klatek źródłowych — z tymi samymi nazwami plików.",
                    "Results go to a KEYFRAMES folder next to the source frames — with the same file names.",
                )
            } else {
                i18n::tr(
                    "Po dodaniu folderu wyniki trafią do podfolderu obok zdjęć — z tymi samymi nazwami plików.",
                    "When you add a folder, results go to a subfolder next to the photos — with the same file names.",
                )
            };
            ui.label(egui::RichText::new(hint).small().color(theme::FAINT));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(i18n::tr("Dodaj obrazy…", "Add images…")).clicked() {
                    if let Some(mut paths) = rfd::FileDialog::new()
                        .add_filter(
                            i18n::tr("Obrazy", "Images"),
                            &["png", "jpg", "jpeg", "bmp", "tif", "tiff", "webp"],
                        )
                        .pick_files()
                    {
                        paths.sort_by(|a, b| natural_cmp(a, b));
                        push_unique(&mut app.batch.sources, paths);
                    }
                }
                if ui.button(i18n::tr("Dodaj folder…", "Add folder…")).clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        let mut found = Vec::new();
                        if let Ok(entries) = std::fs::read_dir(&dir) {
                            for entry in entries.flatten() {
                                let path = entry.path();
                                if path.is_file() && is_image(&path) {
                                    found.push(path);
                                }
                            }
                        }
                        found.sort_by(|a, b| natural_cmp(a, b));
                        push_unique(&mut app.batch.sources, found);
                        // A folder was chosen explicitly: put the results into
                        // a new subfolder next to the photos by default.
                        app.batch.save_mode = OutputMode::NextToSource;
                        if app.batch.subfolder.trim().is_empty() {
                            app.batch.subfolder =
                                i18n::tr("Przemalowane", "Repainted").to_string();
                        }
                    }
                }
                if ui.button(i18n::tr("Wyczyść", "Clear")).clicked() {
                    app.batch.sources.clear();
                }
            });
            ui.add_space(6.0);
            ui.separator();

            let mut remove: Option<usize> = None;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.batch.sources.is_empty() {
                        ui.label(
                            egui::RichText::new(i18n::tr(
                                "Kolejka jest pusta. Dodaj obrazy lub cały folder.",
                                "The queue is empty. Add images or an entire folder.",
                            ))
                            .small()
                            .color(theme::FAINT),
                        );
                    }
                    for (index, path) in app.batch.sources.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let name = path
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| path.display().to_string());
                            let keyframe = app.batch.is_keyframe(index);
                            let (marker, color) = if !app.batch.keyframes {
                                ("", theme::TEXT)
                            } else if keyframe {
                                ("◆ ", theme::TEXT)
                            } else {
                                ("· ", theme::FAINT)
                            };
                            ui.label(
                                egui::RichText::new(format!("{marker}{name}"))
                                    .small()
                                    .color(color),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("×").clicked() {
                                        remove = Some(index);
                                    }
                                },
                            );
                        });
                    }
                });
            if let Some(index) = remove {
                app.batch.sources.remove(index);
            }
        });
}
