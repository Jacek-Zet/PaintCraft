//! Application actions: loading, saving, playback control, style selection,
//! preset import/export and texture upload.

use super::PainterApp;
use crate::engine::{PainterEngine, DEFAULT_MAX_SIDE};
use crate::i18n::{self, Lang};
use crate::presets;
use crate::settings;
use eframe::egui;
use egui::{ColorImage, TextureOptions};
use std::path::PathBuf;

impl PainterApp {
    pub(crate) fn set_language(&mut self, lang: Lang) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;
        i18n::set_lang(lang);
        settings::save(&settings::Settings { lang: Some(lang) });
        self.set_status(
            i18n::tr("Język interfejsu: polski.", "Interface language: English."),
            false,
        );
    }

    pub(crate) fn load_image_path(&mut self, path: PathBuf) {
        match PainterEngine::from_file(&path, self.current.clone(), DEFAULT_MAX_SIDE) {
            Ok(engine) => {
                self.engine = Some(engine);
                self.running = true;
                self.original_tex = None;
                self.painted_tex = None;
                self.tex_version = u64::MAX;
                self.view.zoom = 1.0;
                self.view.offset = egui::Vec2::ZERO;
                self.compare_split = 0.0;
                self.last_image_path = Some(path.clone());
                self.set_status(
                    i18n::trf(
                        || format!("Wczytano: {}", path.display()),
                        || format!("Loaded: {}", path.display()),
                    ),
                    false,
                );
            }
            Err(err) => self.set_status(err, true),
        }
    }

    pub(crate) fn save_result(&mut self) {
        // Never write a half-finished canvas: if the user hits Save early the
        // remaining strokes are rendered synchronously first. Otherwise the
        // file could contain only the soft ground layer, which reads as a
        // blurred / pixelated image.
        let rendered = if let Some(engine) = self.engine.as_mut() {
            if engine.is_finished() {
                false
            } else {
                engine.render_fully();
                true
            }
        } else {
            false
        };
        if rendered {
            self.running = false;
            self.tex_version = u64::MAX;
            self.set_status(
                i18n::tr(
                    "Dokończono malowanie przed zapisem.",
                    "Finished painting before saving.",
                ),
                false,
            );
        }
        let Some(engine) = self.engine.as_ref() else {
            self.set_status(
                i18n::tr("Brak obrazu do zapisania.", "There is no image to save."),
                true,
            );
            return;
        };
        let stem = self
            .last_image_path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "paintcraft".to_string());
        let default_name = format!("{}_{}.png", stem, engine.style.slug());
        let file = rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter("PNG", &["png"])
            .add_filter("JPEG", &["jpg", "jpeg"])
            .save_file();
        if let Some(mut path) = file {
            if path.extension().is_none() {
                path.set_extension("png");
            }
            match engine.save_result(&path) {
                Ok(()) => {
                    self.last_saved = Some(path.clone());
                    self.set_status(
                        i18n::trf(
                            || format!("Zapisano: {}", path.display()),
                            || format!("Saved: {}", path.display()),
                        ),
                        false,
                    );
                }
                Err(err) => self.set_status(err, true),
            }
        }
    }

    pub(crate) fn toggle_run(&mut self) {
        let Some(engine) = self.engine.as_mut() else {
            return;
        };
        if engine.is_finished() {
            engine.reset();
            self.running = true;
            self.tex_version = u64::MAX;
            self.set_status(
                i18n::tr(
                    "Maluję od nowa — etap: Underpainting.",
                    "Painting again — stage: Underpainting.",
                ),
                false,
            );
        } else {
            self.running = !self.running;
            let message = if self.running {
                i18n::tr("Malowanie wznowione.", "Painting resumed.")
            } else {
                i18n::tr("Malowanie wstrzymane.", "Painting paused.")
            };
            self.set_status(message, false);
        }
    }

    pub(crate) fn reset_canvas(&mut self) {
        if let Some(engine) = self.engine.as_mut() {
            engine.reset();
            self.running = true;
            self.tex_version = u64::MAX;
            self.set_status(
                i18n::tr(
                    "Płótno zresetowane — maluję od nowa.",
                    "Canvas reset — painting from scratch.",
                ),
                false,
            );
        }
    }

    pub(crate) fn select_style(&mut self, index: usize) {
        let Some(style) = self.styles.get(index).cloned() else {
            return;
        };
        self.current = style.clone();
        self.selected_style = Some(style.name.clone());
        if let Some(engine) = self.engine.as_mut() {
            engine.apply_style(style);
            engine.reset();
            self.running = true;
            self.tex_version = u64::MAX;
        }
        self.set_status(
            i18n::trf(
                || format!("Styl: {} ({})", self.current.name, self.current.category),
                || {
                    let view = i18n::preset(&self.current);
                    format!("Style: {} ({})", view.name, view.category)
                },
            ),
            false,
        );
    }

    /// Called after any live modifier edit.
    pub(crate) fn on_style_changed(&mut self) {
        self.current.clamp_all();
        if let Some(engine) = self.engine.as_mut() {
            engine.apply_style(self.current.clone());
            if engine.is_finished() {
                engine.reset();
                self.running = true;
                self.tex_version = u64::MAX;
            }
        }
    }

    pub(crate) fn refresh_catalog(&mut self) {
        let (styles, errors) = presets::load_catalog();
        let keep = self.selected_style.clone();
        self.styles = styles;
        if let Some(name) = keep {
            if self.styles.iter().any(|s| s.name == name) {
                self.selected_style = Some(name);
            }
        }
        if let Some(err) = errors.first() {
            self.set_status(
                i18n::trf(
                    || format!("Odświeżono z błędem: {err}"),
                    || format!("Refreshed with an error: {err}"),
                ),
                true,
            );
        } else {
            self.set_status(
                i18n::trf(
                    || format!("Odświeżono katalog: {} stylów.", self.styles.len()),
                    || format!("Catalogue refreshed: {} styles.", self.styles.len()),
                ),
                false,
            );
        }
    }

    pub(crate) fn import_preset(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(i18n::tr("Preset JSON", "JSON preset"), &["json"])
            .pick_file()
        else {
            return;
        };
        match presets::import_preset_file(&path) {
            Ok((style, saved)) => {
                self.refresh_catalog();
                self.selected_style = Some(style.name.clone());
                self.set_status(
                    i18n::trf(
                        || format!("Zaimportowano preset: {}", saved.display()),
                        || format!("Imported preset: {}", saved.display()),
                    ),
                    false,
                );
            }
            Err(err) => self.set_status(err, true),
        }
    }

    pub(crate) fn open_save_dialog(&mut self) {
        self.new_preset_name = self.current.name.clone();
        self.save_preset_dialog = true;
    }

    /// True when the live edits differ from the preset currently loaded from
    /// disk. Used to highlight the "save changes" button.
    pub(crate) fn preset_dirty(&self) -> bool {
        let Some(name) = self.selected_style.as_ref() else {
            return true;
        };
        match self.styles.iter().find(|style| &style.name == name) {
            Some(saved) => *saved != self.current,
            None => true,
        }
    }

    /// Overwrite the JSON file of the currently selected preset with the live
    /// slider values. Saving under a different name still belongs to the
    /// "save as new" dialog, which never clobbers other presets.
    pub(crate) fn save_current_preset(&mut self) {
        let mut style = self.current.clone();
        style.clamp_all();
        match presets::save_preset_overwrite(&style) {
            Ok(path) => {
                self.current = style;
                self.selected_style = Some(self.current.name.clone());
                self.refresh_catalog();
                self.set_status(
                    i18n::trf(
                        || format!("Zapisano zmiany presetu: {}", path.display()),
                        || format!("Preset changes saved: {}", path.display()),
                    ),
                    false,
                );
            }
            Err(err) => self.set_status(err, true),
        }
    }

    pub(crate) fn confirm_save_preset(&mut self) {
        let mut style = self.current.clone();
        style.name = self.new_preset_name.trim().to_string();
        if style.name.is_empty() {
            self.set_status(
                i18n::tr(
                    "Nazwa presetu nie może być pusta.",
                    "The preset name cannot be empty.",
                ),
                true,
            );
            return;
        }
        match presets::save_new_preset(&style) {
            Ok(path) => {
                self.current = style.clone();
                self.selected_style = Some(style.name.clone());
                self.save_preset_dialog = false;
                self.refresh_catalog();
                self.set_status(
                    i18n::trf(
                        || format!("Zapisano preset: {}", path.display()),
                        || format!("Preset saved: {}", path.display()),
                    ),
                    false,
                );
            }
            Err(err) => self.set_status(err, true),
        }
    }

    pub(crate) fn ensure_textures(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let Some(engine) = self.engine.as_ref() else {
            return;
        };
        if self.original_tex.is_none() {
            let (w, h) = engine.source.dimensions();
            let image = ColorImage::from_rgb([w as usize, h as usize], engine.source.as_raw());
            self.original_tex =
                Some(ctx.load_texture("original-image", image, TextureOptions::LINEAR));
        }

        let revision = engine.revision;
        let needs_update = self.painted_tex.is_none() || revision != self.tex_version;
        let throttle =
            self.running && self.painted_tex.is_some() && now - self.last_tex_update < 0.08;
        if needs_update && !throttle {
            let rgb = engine.canvas_image();
            let (w, h) = rgb.dimensions();
            let image = ColorImage::from_rgb([w as usize, h as usize], rgb.as_raw());
            match self.painted_tex.as_mut() {
                Some(texture) => texture.set(image, TextureOptions::LINEAR),
                None => {
                    self.painted_tex =
                        Some(ctx.load_texture("painted-canvas", image, TextureOptions::LINEAR));
                }
            }
            self.tex_version = revision;
            self.last_tex_update = now;
        }
    }

    pub(crate) fn import_preset_clicked(&mut self) {
        self.import_preset();
    }

    pub(crate) fn open_save_dialog_clicked(&mut self) {
        self.open_save_dialog();
    }
}
