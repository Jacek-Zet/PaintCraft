//! Shared PaintCraft palette and egui visuals.
//!
//! The dark studio theme keeps chrome almost black, cards a step lighter and
//! uses a warm amber accent for selection, so the style catalogue stays legible
//! instead of fading into the background.

use eframe::egui;
use egui::{Color32, Stroke};

pub const BG: Color32 = Color32::from_rgb(20, 19, 23);
pub const PANEL: Color32 = Color32::from_rgb(27, 26, 31);
pub const CARD: Color32 = Color32::from_rgb(36, 35, 41);
pub const CARD_HOVER: Color32 = Color32::from_rgb(48, 46, 54);
pub const CARD_ACTIVE: Color32 = Color32::from_rgb(66, 47, 36);
pub const BORDER: Color32 = Color32::from_rgb(58, 55, 64);
pub const TEXT: Color32 = Color32::from_rgb(234, 229, 221);
pub const MUTED: Color32 = Color32::from_rgb(174, 168, 159);
pub const FAINT: Color32 = Color32::from_rgb(132, 127, 120);
pub const ACCENT: Color32 = Color32::from_rgb(223, 126, 66);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(241, 148, 88);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(255, 231, 208);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(74, 48, 33);

/// Colour that identifies a style category in the catalogue.
pub fn category_color(category: &str) -> Color32 {
    match category {
        "Malarstwo" => Color32::from_rgb(226, 176, 104),
        "Komiks" => Color32::from_rgb(123, 179, 228),
        "Animacja" => Color32::from_rgb(134, 205, 158),
        "Kino" => Color32::from_rgb(231, 141, 126),
        "Własne" => Color32::from_rgb(178, 168, 201),
        _ => MUTED,
    }
}

/// Install the PaintCraft dark theme on the egui context.
pub fn apply(ctx: &egui::Context) {
    // Pin the dark palette even when Windows uses the light system theme.
    ctx.set_theme(egui::ThemePreference::Dark);
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = CARD;
    v.extreme_bg_color = BG;
    v.faint_bg_color = CARD;
    v.code_bg_color = Color32::from_rgb(17, 16, 20);
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.selection.bg_fill = ACCENT_DARK;
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT_TEXT);
    v.hyperlink_color = ACCENT_HOVER;

    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.weak_bg_fill = PANEL;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);

    v.widgets.inactive.bg_fill = CARD;
    v.widgets.inactive.weak_bg_fill = CARD;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);

    v.widgets.hovered.bg_fill = CARD_HOVER;
    v.widgets.hovered.weak_bg_fill = CARD_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    v.widgets.active.bg_fill = CARD_ACTIVE;
    v.widgets.active.weak_bg_fill = CARD_ACTIVE;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_HOVER);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    v.widgets.open.bg_fill = CARD_HOVER;
    v.widgets.open.weak_bg_fill = CARD_HOVER;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);

    ctx.set_visuals(v);
}
