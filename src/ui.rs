//! GUI application root: shared state, startup and the per-frame update loop.
//! Feature code lives in sibling modules (studio, canvas, modifiers, actions,
//! toolbar, batch_view).

mod actions;
mod batch_options;
mod batch_output;
mod batch_queue;
mod batch_view;
mod canvas;
mod modifiers;
mod palette;
mod studio;
mod theme;
mod toolbar;
mod video_view;

use crate::engine::{PainterEngine, DEFAULT_MAX_SIDE};
use crate::i18n::{self, Lang};
use crate::presets::{self, PaintStyle};
use crate::settings;
use eframe::egui;
use egui::{TextureHandle, Vec2};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tab {
    Studio,
    Batch,
    Video,
}

#[derive(Default)]
pub(crate) struct CanvasView {
    pub zoom: f32,
    pub offset: Vec2,
    pub dragging_split: bool,
}

pub struct PainterApp {
    pub(crate) engine: Option<PainterEngine>,
    pub(crate) running: bool,
    pub(crate) tab: Tab,
    pub(crate) styles: Vec<PaintStyle>,
    pub(crate) filter: usize,
    pub(crate) search: String,
    pub(crate) current: PaintStyle,
    pub(crate) selected_style: Option<String>,
    pub(crate) painted_tex: Option<TextureHandle>,
    pub(crate) original_tex: Option<TextureHandle>,
    pub(crate) tex_version: u64,
    pub(crate) last_tex_update: f64,
    pub(crate) view: CanvasView,
    pub(crate) compare_split: f32,
    pub(crate) status: String,
    pub(crate) status_error: bool,
    pub(crate) save_preset_dialog: bool,
    pub(crate) new_preset_name: String,
    pub(crate) last_image_path: Option<PathBuf>,
    pub(crate) last_saved: Option<PathBuf>,
    pub(crate) batch: batch_view::BatchState,
    pub(crate) video: video_view::VideoState,
    pub(crate) lang: Lang,
    pub(crate) about_open: bool,
}

impl PainterApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let saved = settings::load();
        let lang = saved.lang.unwrap_or_else(i18n::detect);
        i18n::set_lang(lang);
        theme::apply(ctx);
        ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(8.0, 6.0);
            style.spacing.button_padding = egui::vec2(10.0, 5.0);
            style
                .text_styles
                .insert(egui::TextStyle::Heading, egui::FontId::proportional(22.0));
        });

        let (styles, errors) = presets::load_catalog();
        // The detail-oriented style is the default on first launch; fall back
        // gracefully when the user removed its JSON file.
        let current = styles
            .iter()
            .find(|s| s.name == "Realizm malarski")
            .or_else(|| styles.iter().find(|s| s.name == "Impresjonizm"))
            .or_else(|| styles.first())
            .cloned()
            .unwrap_or_default();
        let selected_style = Some(current.name.clone());
        let engine = PainterEngine::new(
            crate::engine::default_test_image(1200, 750),
            current.clone(),
            DEFAULT_MAX_SIDE,
        );
        let mut status = i18n::trf(
            || {
                format!(
                    "Obraz testowy — maluję stylem {}. Możesz wczytać własną grafikę.",
                    current.name
                )
            },
            || {
                format!(
                    "Test image — painting in {}. You can load your own image.",
                    i18n::preset(&current).name
                )
            },
        );
        if let Some(err) = errors.first() {
            status = format!("{status}  |  {err}");
        }

        Self {
            engine: Some(engine),
            running: true,
            tab: Tab::Studio,
            styles,
            filter: 0,
            search: String::new(),
            current,
            selected_style,
            painted_tex: None,
            original_tex: None,
            tex_version: u64::MAX,
            last_tex_update: 0.0,
            view: CanvasView {
                zoom: 1.0,
                offset: Vec2::ZERO,
                dragging_split: false,
            },
            compare_split: 0.0,
            status,
            status_error: false,
            save_preset_dialog: false,
            new_preset_name: String::new(),
            last_image_path: None,
            last_saved: None,
            batch: batch_view::BatchState::default(),
            video: video_view::VideoState::default(),
            lang,
            about_open: false,
        }
    }

    /// Load an image or an extracted video frame into Studio and start painting.
    pub(crate) fn open_engine(&mut self, path: PathBuf, max_side: u32, message: String) {
        match PainterEngine::from_file(&path, self.current.clone(), max_side) {
            Ok(engine) => {
                self.engine = Some(engine);
                self.running = true;
                self.original_tex = None;
                self.painted_tex = None;
                self.tex_version = u64::MAX;
                self.view.zoom = 1.0;
                self.view.offset = egui::Vec2::ZERO;
                self.compare_split = 0.0;
                self.last_image_path = Some(path);
                self.tab = Tab::Studio;
                self.set_status(message, false);
            }
            Err(err) => self.set_status(err, true),
        }
    }

    pub(crate) fn set_status(&mut self, message: impl Into<String>, error: bool) {
        self.status = message.into();
        self.status_error = error;
    }
}

impl eframe::App for PainterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(path) = dropped.into_iter().next() {
            self.load_image_path(path);
        }

        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            self.save_current_preset();
        }

        if self.running {
            if let Some(engine) = self.engine.as_mut() {
                if engine.is_finished() {
                    self.running = false;
                } else {
                    engine.step();
                }
            }
        }

        self.ensure_textures(ctx);
        batch_view::poll(self);
        video_view::poll(self);
        self.top_bar(ctx);
        match self.tab {
            Tab::Studio => studio::show(self, ctx),
            Tab::Batch => batch_view::show(self, ctx),
            Tab::Video => video_view::show(self, ctx),
        }
        self.bottom_bar(ctx);
        self.preset_dialog(ctx);
        self.about_dialog(ctx);

        if self.running || self.batch.running || self.video.running {
            ctx.request_repaint();
        } else if self.batch.sleep_at.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }
}
