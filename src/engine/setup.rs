//! Engine setup helpers: source scaling, deterministic seeding and the initial
//! blurred wash.

use crate::analysis::ImageAnalysis;
use crate::brush::CanvasSurface;
use crate::presets::PaintStyle;
use image::RgbImage;

pub(crate) fn prepare_source(img: RgbImage, max_side: u32) -> RgbImage {
    let (w, h) = img.dimensions();
    let longest = w.max(h);
    if longest == 0 || longest <= max_side {
        return img;
    }
    let scale = max_side as f32 / longest as f32;
    let nw = (w as f32 * scale).round().max(1.0) as u32;
    let nh = (h as f32 * scale).round().max(1.0) as u32;
    image::imageops::resize(&img, nw, nh, image::imageops::FilterType::Lanczos3)
}

pub(crate) fn hash_seed(style: &PaintStyle, w: usize, h: usize) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in style
        .name
        .bytes()
        .chain(style.category.bytes())
        .chain(style.era_or_movement.bytes())
    {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash ^= (w as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    hash ^= (h as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    hash
}

/// Soft-but-detailed ground painted before the brush work. A mild blur keeps
/// brush strokes readable while preserving enough structure that the initial
/// preview never looks like a low-resolution mosaic.
pub(crate) fn wash_surface(analysis: &ImageAnalysis) -> CanvasSurface {
    let w = analysis.width;
    let h = analysis.height;
    let sw = (w / 2).max(8) as u32;
    let sh = (h / 2).max(8) as u32;
    let small = image::imageops::resize(
        &analysis.processed,
        sw,
        sh,
        image::imageops::FilterType::Triangle,
    );
    let blurred = image::imageops::resize(
        &small,
        w as u32,
        h as u32,
        image::imageops::FilterType::Triangle,
    );
    let mut surface = CanvasSurface::new(w, h);
    for (i, px) in blurred.pixels().enumerate() {
        let x = (i % w) as u32;
        let y = (i / w) as u32;
        let sharp = analysis.processed.get_pixel(x, y).0;
        for c in 0..3 {
            let soft = px[c] as f32;
            let crisp = sharp[c] as f32;
            let mixed = soft * 0.58 + crisp * 0.42;
            surface.color[i][c] = ((mixed / 255.0) * 0.97 + 0.008).clamp(0.0, 1.0);
        }
    }
    surface
}
