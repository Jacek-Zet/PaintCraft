//! Top toolbar, preset-save dialog, About window and bottom status bar.

use super::{theme, PainterApp, Tab};
use crate::i18n::{self, Lang};
use eframe::egui;
use egui::{Color32, Vec2};

impl PainterApp {
    pub(crate) fn top_bar(&mut self, ctx: &egui::Context) {
        let mut load = false;
        let mut save = false;
        let mut toggle = false;
        let mut reset = false;
        let mut fit = false;
        let mut new_lang: Option<Lang> = None;

        egui::TopBottomPanel::top("app-header")
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(14.0, 8.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("PaintCraft").color(theme::ACCENT_TEXT));
                    ui.label(
                        egui::RichText::new(i18n::tr(
                            "malarski silnik stylów",
                            "painterly style engine",
                        ))
                        .small()
                        .color(theme::MUTED),
                    );
                    ui.separator();
                    ui.selectable_value(
                        &mut self.tab,
                        Tab::Studio,
                        i18n::tr("Studio — pojedynczy obraz", "Studio — single image"),
                    );
                    ui.selectable_value(
                        &mut self.tab,
                        Tab::Batch,
                        i18n::tr("Batch — przetwarzanie wsadowe", "Batch — folder processing"),
                    );
                    ui.selectable_value(
                        &mut self.tab,
                        Tab::Video,
                        i18n::tr("Wideo — klip", "Video — clip"),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.selectable_label(self.lang == Lang::Pl, "PL").clicked() {
                            new_lang = Some(Lang::Pl);
                        }
                        if ui.selectable_label(self.lang == Lang::En, "EN").clicked() {
                            new_lang = Some(Lang::En);
                        }
                        ui.separator();
                        if ui.button(i18n::tr("O programie", "About")).clicked() {
                            self.about_open = true;
                        }
                        ui.separator();
                        if let Some(engine) = self.engine.as_ref() {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} × {} px",
                                    engine.surface.width, engine.surface.height
                                ))
                                .small()
                                .color(theme::MUTED),
                            );
                        }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button(i18n::tr("Wczytaj obraz", "Load image")).clicked() {
                        load = true;
                    }
                    if ui.button(i18n::tr("Zapisz wynik", "Save result")).clicked() {
                        save = true;
                    }
                    ui.separator();
                    let start_label = match self.engine.as_ref() {
                        Some(engine) if engine.is_finished() => {
                            i18n::tr("Maluj od nowa", "Paint again")
                        }
                        Some(_) if self.running => i18n::tr("Pauza", "Pause"),
                        _ => i18n::tr("Start", "Start"),
                    };
                    if ui
                        .add(egui::Button::new(start_label).fill(theme::ACCENT_DARK))
                        .clicked()
                    {
                        toggle = true;
                    }
                    if ui
                        .button(i18n::tr("Resetuj płótno", "Reset canvas"))
                        .clicked()
                    {
                        reset = true;
                    }
                    if ui.button(i18n::tr("Dopasuj widok", "Fit view")).clicked() {
                        fit = true;
                    }
                    ui.separator();
                    if let Some(engine) = self.engine.as_ref() {
                        let stage = engine.stage;
                        ui.label(
                            egui::RichText::new(if stage.index() >= 4 {
                                format!("{}: {}", i18n::tr("Etap", "Stage"), stage.label())
                            } else {
                                format!(
                                    "{}: {} ({}/4)",
                                    i18n::tr("Etap", "Stage"),
                                    stage.label(),
                                    stage.index() + 1
                                )
                            })
                            .small(),
                        );
                        ui.add(
                            egui::ProgressBar::new(engine.overall_progress())
                                .desired_width(170.0)
                                .show_percentage(),
                        );
                    }
                });
            });

        if let Some(lang) = new_lang {
            self.set_language(lang);
        }
        if load {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(
                    i18n::tr("Obrazy", "Images"),
                    &["png", "jpg", "jpeg", "bmp", "tif", "tiff", "webp"],
                )
                .pick_file()
            {
                self.load_image_path(path);
            }
        }
        if save {
            self.save_result();
        }
        if toggle {
            self.toggle_run();
        }
        if reset {
            self.reset_canvas();
        }
        if fit {
            self.view.zoom = 1.0;
            self.view.offset = Vec2::ZERO;
        }
    }

    pub(crate) fn preset_dialog(&mut self, ctx: &egui::Context) {
        if !self.save_preset_dialog {
            return;
        }
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        egui::Window::new(i18n::tr("Zapisz jako nowy preset", "Save as a new preset"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(i18n::tr("Nazwa presetu:", "Preset name:"));
                ui.add(egui::TextEdit::singleline(&mut self.new_preset_name).desired_width(320.0));
                ui.label(
                    egui::RichText::new(format!(
                        "{}: {}   •   {}: presets/{}.json",
                        i18n::tr("Kategoria", "Category"),
                        i18n::category_label(&self.current.category),
                        i18n::tr("Format", "Format"),
                        self.current.slug()
                    ))
                    .small()
                    .color(theme::MUTED),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(i18n::tr("Zapisz", "Save")).fill(theme::ACCENT_DARK))
                        .clicked()
                    {
                        confirm = true;
                    }
                    if ui.button(i18n::tr("Anuluj", "Cancel")).clicked() {
                        cancel = true;
                    }
                });
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    confirm = true;
                }
            });
        if confirm {
            self.confirm_save_preset();
        }
        if cancel || !open {
            self.save_preset_dialog = false;
        }
    }

    pub(crate) fn about_dialog(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }
        let mut open = true;
        egui::Window::new(i18n::tr("O programie PaintCraft", "About PaintCraft"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.heading(egui::RichText::new("PaintCraft").color(theme::ACCENT_TEXT));
                ui.label(format!(
                    "{} {}",
                    i18n::tr("Wersja", "Version"),
                    env!("CARGO_PKG_VERSION")
                ));
                ui.add_space(4.0);
                ui.label("Copyright © 2026 VIDEOGRAF - Sławomir Zasadzki");
                ui.label(i18n::tr(
                    "Licencja: MIT OR Apache-2.0",
                    "Licence: MIT OR Apache-2.0",
                ));
                ui.add_space(6.0);
                ui.label(i18n::tr(
                    "Lokalny silnik stylów malarskich dla zdjęć i wideo.",
                    "A local painterly style engine for photos and video.",
                ));
                ui.label(
                    egui::RichText::new(i18n::tr(
                        "Styl i nazwy inspirowane historią sztuki. Program nie jest powiązany z wymienionymi twórcami ani studiami.",
                        "Styles and names are inspired by art history. This project is not affiliated with the artists or studios mentioned.",
                    ))
                    .small()
                    .color(theme::MUTED),
                );
                ui.label(
                    egui::RichText::new(i18n::tr(
                        "Wideo wymaga zewnętrznego FFmpeg. FFmpeg nie jest dołączony do programu.",
                        "Video requires an external FFmpeg build. FFmpeg is not bundled with this program.",
                    ))
                    .small()
                    .color(theme::MUTED),
                );
            });
        if !open {
            self.about_open = false;
        }
    }

    pub(crate) fn bottom_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("app-status")
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin::symmetric(14.0, 5.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let color = if self.status_error {
                        Color32::from_rgb(232, 120, 96)
                    } else {
                        theme::TEXT
                    };
                    ui.add(
                        egui::Label::new(egui::RichText::new(&self.status).color(color)).truncate(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(path) = &self.last_saved {
                            ui.label(
                                egui::RichText::new(i18n::trf(
                                    || format!("Ostatni zapis: {}", path.display()),
                                    || format!("Last saved: {}", path.display()),
                                ))
                                .small()
                                .color(theme::MUTED),
                            );
                        }
                    });
                });
            });
    }
}
