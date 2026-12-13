//! Colour grading pipeline: contrast, saturation, split-toning and posterize.

use crate::presets::PaintStyle;
use image::RgbImage;

#[inline]
pub fn luma(r: f32, g: f32, b: f32) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Perceived brightness for highly saturated colours. Pure Rec.709 luma maps
/// saturated blues almost to black, which collapses shadow detail when a style
/// desaturates the image (notably Film Noir). Mixing in the dominant channel
/// behaves closer to how the eye reads those hues.
#[inline]
pub fn perceptual_luma(r: f32, g: f32, b: f32) -> f32 {
    let w = luma(r, g, b);
    let peak = r.max(g).max(b);
    (w * 0.55 + peak * 0.45).clamp(0.0, 1.0)
}

/// Apply the style's colour grading pipeline to the source image.
pub fn apply_color_preprocessing(source: &RgbImage, style: &PaintStyle) -> RgbImage {
    let (w, h) = source.dimensions();
    let mut out = RgbImage::new(w, h);
    // Keep contrast assertive but bounded: a slope beyond ~1.5 clips the
    // shadows of dark source images and destroys the very detail a painting
    // is supposed to reinterpret.
    let contrast_factor = if style.contrast >= 0.0 {
        (1.0 + style.contrast * 1.9).clamp(1.0, 1.36)
    } else {
        (1.0 + style.contrast * 0.85).clamp(0.55, 1.0)
    };
    let shadow = [
        style.shadow_tint[0] as f32 / 255.0,
        style.shadow_tint[1] as f32 / 255.0,
        style.shadow_tint[2] as f32 / 255.0,
    ];
    let highlight = [
        style.highlight_tint[0] as f32 / 255.0,
        style.highlight_tint[1] as f32 / 255.0,
        style.highlight_tint[2] as f32 / 255.0,
    ];
    let levels = style.posterize_levels;
    let posterize = levels >= 2;
    let steps = (levels.max(2) - 1) as f32;
    let saturation = style.saturation;
    // Pre-convert the limited palette once; the inner loop runs per pixel.
    let palette: Vec<[f32; 3]> = if style.palette_strength > 0.001 {
        style
            .palette
            .iter()
            .map(|c| {
                [
                    c[0] as f32 / 255.0,
                    c[1] as f32 / 255.0,
                    c[2] as f32 / 255.0,
                ]
            })
            .collect()
    } else {
        Vec::new()
    };
    let palette_strength = style.palette_strength;

    for (x, y, px) in out.enumerate_pixels_mut() {
        let src = source.get_pixel(x, y).0;
        let mut c = [
            src[0] as f32 / 255.0,
            src[1] as f32 / 255.0,
            src[2] as f32 / 255.0,
        ];

        // Contrast around the mid point.
        for v in &mut c {
            *v = (*v - 0.5) * contrast_factor + 0.5;
        }

        // Saturation around the perceived brightness.
        let l = perceptual_luma(c[0], c[1], c[2]);
        for v in &mut c {
            *v = l + (*v - l) * saturation;
        }

        // Split-toning: shadow and highlight targets with smooth masks.
        let l = perceptual_luma(c[0], c[1], c[2]);
        let shadow_w = ((0.58 - l) / 0.58).clamp(0.0, 1.0).powf(1.4) * 0.55;
        let highlight_w = ((l - 0.58) / 0.42).clamp(0.0, 1.0).powf(1.4) * 0.45;
        for (i, v) in c.iter_mut().enumerate() {
            *v = *v * (1.0 - shadow_w - highlight_w)
                + shadow[i] * shadow_w
                + highlight[i] * highlight_w;
        }

        // Global colour cast (giallo red, cyberpunk violet, sepia, ...).
        if style.tint_strength > 0.001 {
            let s = style.tint_strength;
            let tint = [
                style.tint_color[0] as f32 / 255.0,
                style.tint_color[1] as f32 / 255.0,
                style.tint_color[2] as f32 / 255.0,
            ];
            for (i, v) in c.iter_mut().enumerate() {
                *v = *v * (1.0 - s) + tint[i] * s;
            }
        }

        // Posterization / cel-shading.
        if posterize {
            for v in &mut c {
                *v = ((v.clamp(0.0, 1.0) * steps).round()) / steps;
            }
        }

        // Limited palette: pull each pixel toward its nearest swatch. Applied
        // last so a strength of 1.0 lands exactly on the artist's colours.
        if !palette.is_empty() {
            let mut best = 0;
            let mut best_dist = f32::MAX;
            for (index, swatch) in palette.iter().enumerate() {
                let dr = c[0] - swatch[0];
                let dg = c[1] - swatch[1];
                let db = c[2] - swatch[2];
                let dist = dr * dr * 0.30 + dg * dg * 0.59 + db * db * 0.11;
                if dist < best_dist {
                    best_dist = dist;
                    best = index;
                }
            }
            let target = palette[best];
            for (i, v) in c.iter_mut().enumerate() {
                *v += (target[i] - *v) * palette_strength;
            }
        }

        *px = image::Rgb([
            (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        ]);
    }
    out
}
