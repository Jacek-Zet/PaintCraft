//! Zoomable / pannable canvas preview with original comparison.

use super::{theme, PainterApp};
use crate::i18n;
use eframe::egui;
use egui::{pos2, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};

pub(crate) fn show(app: &mut PainterApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(i18n::tr("Porównanie", "Comparison")).small());
        ui.spacing_mut().slider_width = 190.0;
        ui.add(egui::Slider::new(&mut app.compare_split, 0.0..=1.0).show_value(false));
        if app.compare_split > 0.001 && ui.small_button(i18n::tr("wyłącz", "turn off")).clicked()
        {
            app.compare_split = 0.0;
        }
        ui.separator();
        ui.label(
            egui::RichText::new(format!("Zoom {:.0}%", app.view.zoom * 100.0))
                .small()
                .color(theme::MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(i18n::tr(
                    "kółko myszy = zoom  •  przeciąganie = przesuwanie  •  SPACJA = oryginał",
                    "mouse wheel = zoom  •  drag = pan  •  SPACE = original",
                ))
                .small()
                .color(theme::FAINT),
            );
        });
    });
    ui.add_space(4.0);

    let available = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(available, Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, theme::BG);

    let Some(engine) = app.engine.as_ref() else {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            i18n::tr(
                "Brak obrazu. Wczytaj plik, aby rozpocząć.",
                "No image. Load a file to begin.",
            ),
            FontId::proportional(16.0),
            theme::MUTED,
        );
        return;
    };
    if app.painted_tex.is_none() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            i18n::tr("Przygotowuję podgląd…", "Preparing preview…"),
            FontId::proportional(16.0),
            theme::MUTED,
        );
        return;
    }

    let image_w = engine.surface.width as f32;
    let image_h = engine.surface.height as f32;
    let base_scale =
        ((rect.width() - 36.0).max(48.0) / image_w).min((rect.height() - 36.0).max(48.0) / image_h);
    let scale = base_scale * app.view.zoom;
    let image_rect = Rect::from_center_size(
        rect.center() + app.view.offset,
        Vec2::new(image_w * scale, image_h * scale),
    );
    let split_active = app.compare_split > 0.001;
    let split_x = image_rect.left() + image_rect.width() * app.compare_split;

    // --- interaction -----------------------------------------------------
    if response.drag_started() {
        let near_split = split_active
            && response
                .interact_pointer_pos()
                .map(|p| (p.x - split_x).abs() < 14.0)
                .unwrap_or(false);
        app.view.dragging_split = near_split;
    }
    if response.dragged() {
        if app.view.dragging_split && split_active {
            if let Some(pointer) = response.interact_pointer_pos() {
                app.compare_split = ((pointer.x - image_rect.left()) / image_rect.width().max(1.0))
                    .clamp(0.02, 0.98);
            }
        } else {
            app.view.offset += response.drag_delta();
        }
    }
    if response.drag_stopped() {
        app.view.dragging_split = false;
    }
    if response.double_clicked() {
        app.view.zoom = 1.0;
        app.view.offset = Vec2::ZERO;
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.05 {
            let old_zoom = app.view.zoom;
            let new_zoom = (old_zoom * (1.0 + scroll * 0.0016)).clamp(0.05, 16.0);
            if (new_zoom - old_zoom).abs() > 1e-5 {
                if let Some(pointer) = response.hover_pos() {
                    let anchor = pointer - rect.center();
                    app.view.offset = anchor - (anchor - app.view.offset) * (new_zoom / old_zoom);
                }
                app.view.zoom = new_zoom;
            }
        }
        if let Some(pointer) = response.hover_pos() {
            if split_active && (pointer.x - split_x).abs() < 14.0 {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
        }
    }

    // --- painting --------------------------------------------------------
    painter.rect_filled(image_rect.expand(8.0), 4.0, Color32::from_black_alpha(80));
    let uv_full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let show_original =
        ui.input(|i| i.key_down(egui::Key::Space)) && !ui.ctx().wants_keyboard_input();

    let painted = app.painted_tex.as_ref().unwrap();
    if show_original {
        if let Some(original) = app.original_tex.as_ref() {
            painter.image(original.id(), image_rect, uv_full, Color32::WHITE);
        }
    } else if split_active {
        if let Some(original) = app.original_tex.as_ref() {
            let left = Rect::from_min_max(image_rect.min, pos2(split_x, image_rect.max.y));
            let right = Rect::from_min_max(pos2(split_x, image_rect.min.y), image_rect.max);
            painter.image(
                original.id(),
                left,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(app.compare_split, 1.0)),
                Color32::WHITE,
            );
            painter.image(
                painted.id(),
                right,
                Rect::from_min_max(pos2(app.compare_split, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            let handle_color = if app.view.dragging_split {
                theme::ACCENT_HOVER
            } else {
                Color32::from_rgb(240, 240, 235)
            };
            painter.line_segment(
                [
                    pos2(split_x, image_rect.top()),
                    pos2(split_x, image_rect.bottom()),
                ],
                Stroke::new(1.6_f32, handle_color),
            );
            let knob =
                Rect::from_center_size(pos2(split_x, image_rect.center().y), Vec2::new(12.0, 34.0));
            painter.rect_filled(knob, 5.0, theme::BG);
            painter.rect_stroke(knob, 5.0, Stroke::new(1.0_f32, handle_color));
            painter.text(
                pos2(knob.center().x - 3.0, knob.center().y),
                Align2::CENTER_CENTER,
                "‹ ›",
                FontId::proportional(12.0),
                theme::MUTED,
            );
        }
    } else {
        painter.image(painted.id(), image_rect, uv_full, Color32::WHITE);
    }

    painter.rect_stroke(image_rect, 0.0, Stroke::new(1.0_f32, theme::BORDER));

    // --- overlay badges --------------------------------------------------
    if show_original {
        badge(
            &painter,
            image_rect.left_top() + Vec2::new(10.0, 10.0),
            i18n::tr("ORYGINAŁ", "ORIGINAL"),
        );
    } else if split_active {
        badge(
            &painter,
            image_rect.left_top() + Vec2::new(10.0, 10.0),
            i18n::tr("ORYGINAŁ", "ORIGINAL"),
        );
        badge(
            &painter,
            pos2(split_x + 10.0, image_rect.top() + 10.0),
            i18n::tr("OBRAZ", "PAINTED"),
        );
    }
    if engine.is_finished() && !split_active {
        badge(
            &painter,
            image_rect.left_top() + Vec2::new(10.0, 10.0),
            i18n::tr("GOTOWE", "DONE"),
        );
    }
}

fn badge(painter: &egui::Painter, pos: Pos2, text: &str) {
    let font = FontId::proportional(11.0);
    let galley = painter.layout_no_wrap(text.to_string(), font.clone(), theme::TEXT);
    let rect = Rect::from_min_size(
        pos - Vec2::new(5.0, 3.0),
        galley.size() + Vec2::new(10.0, 6.0),
    );
    painter.rect_filled(rect, 4.0, Color32::from_black_alpha(150));
    painter.galley(rect.min + Vec2::new(5.0, 3.0), galley, Color32::WHITE);
}
