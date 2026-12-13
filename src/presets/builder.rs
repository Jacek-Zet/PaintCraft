//! Compact constructor shared by every built-in style.
//!
//! Twenty-five positional parameters are easy to mix up, so they are grouped
//! into five named tuples: colour grade, brush mechanics, jitter, ink and
//! surface finish. The preset tables therefore stay short and readable.

use super::schema::{BrushShape, PaintStyle, SurfaceType};

/// Apply a limited palette to a finished preset.
pub(super) fn with_palette(
    mut style: PaintStyle,
    palette: &[[u8; 3]],
    strength: f32,
) -> PaintStyle {
    style.palette = palette.to_vec();
    style.palette_strength = strength.clamp(0.0, 1.0);
    style
}

#[allow(clippy::too_many_arguments)]
pub(super) fn style(
    name: &str,
    category: &str,
    era: &str,
    description: &str,
    grade: (f32, f32, u8, [u8; 3], [u8; 3]),
    brush: (BrushShape, f32, f32, f32, f32, f32, f32, f32),
    jitter: (f32, f32),
    ink: (bool, f32, f32, [u8; 3]),
    finish: (f32, SurfaceType, f32),
) -> PaintStyle {
    let (contrast, saturation, posterize_levels, shadow_tint, highlight_tint) = grade;
    let (
        brush_shape,
        min_brush_size,
        max_brush_size,
        stroke_length,
        curvature,
        flow_alignment,
        opacity,
        wet_mix,
    ) = brush;
    let (color_jitter_hue, color_jitter_val) = jitter;
    let (ink_edges, ink_threshold, ink_thickness, ink_color) = ink;
    let (impasto_strength, canvas_texture, texture_strength) = finish;

    PaintStyle {
        name: name.to_string(),
        category: category.to_string(),
        era_or_movement: era.to_string(),
        description: description.to_string(),
        contrast,
        saturation,
        posterize_levels,
        shadow_tint,
        highlight_tint,
        tint_color: [255, 255, 255],
        tint_strength: 0.0,
        palette: Vec::new(),
        palette_strength: 0.0,
        brush_shape,
        min_brush_size,
        max_brush_size,
        stroke_length,
        curvature,
        flow_alignment,
        opacity,
        wet_mix,
        color_jitter_hue,
        color_jitter_val,
        ink_edges,
        ink_threshold,
        ink_thickness,
        ink_color,
        impasto_strength,
        canvas_texture,
        texture_strength,
        halation: 0.0,
        grain: 0.0,
        vignette: 0.0,
        scratches: 0.0,
        pixel_size: 0,
    }
}

/// Attach photographic finish (halation, grain, vignette, print damage)
/// without touching brush or detail settings.
pub(super) fn stock(
    mut style: PaintStyle,
    halation: f32,
    grain: f32,
    vignette: f32,
    scratches: f32,
) -> PaintStyle {
    style.halation = halation.clamp(0.0, 1.0);
    style.grain = grain.clamp(0.0, 1.0);
    style.vignette = vignette.clamp(0.0, 1.0);
    style.scratches = scratches.clamp(0.0, 1.0);
    style
}
