//! Surface texture pass: canvas weave, watercolour paper, comic halftone,
//! film grain and a subtle cel finish.

use crate::brush::{smoothstep, CanvasSurface};
use crate::presets::{PaintStyle, SurfaceType};

#[inline]
fn hash01(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(y.wrapping_mul(0x85EB_CA77))
        .wrapping_add(seed);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    h as f32 / u32::MAX as f32
}

pub(crate) fn apply_texture(surface: &mut CanvasSurface, style: &PaintStyle) {
    let strength = style.texture_strength.clamp(0.0, 1.0);
    let w = surface.width as f32;
    let h = surface.height as f32;
    let seed = 0xDAB5_EED5u32;
    let surface_type = style.canvas_texture.clone();

    for y in 0..surface.height {
        let fy = y as f32;
        for x in 0..surface.width {
            let fx = x as f32;
            let idx = y * surface.width + x;
            let c = surface.color[idx];
            let l = (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]).clamp(0.0, 1.0);
            let factor = match surface_type {
                SurfaceType::None => 1.0,
                SurfaceType::Canvas => {
                    let weave = (fx * 0.39).sin() * 0.58
                        + (fy * 0.31).sin() * 0.30
                        + ((fx + fy) * 0.17).sin() * 0.12;
                    let fiber = hash01(x as u32 / 2, y as u32 / 2, seed) * 2.0 - 1.0;
                    1.0 + strength * (0.020 * weave + 0.024 * fiber)
                }
                SurfaceType::WatercolorPaper => {
                    let grain = hash01(x as u32, y as u32, seed) * 2.0 - 1.0;
                    let coarse = (fx * 0.11 + (fy * 0.07).sin()).sin() * (fy * 0.13).cos();
                    1.0 + strength * (0.050 * grain + 0.040 * coarse)
                }
                SurfaceType::ComicHalftone => {
                    let s = 5.2f32;
                    let inv_sqrt2 = 0.707_106_77f32;
                    let rx = (fx + fy) * inv_sqrt2;
                    let ry = (fx - fy) * inv_sqrt2;
                    let cx = (rx / s).floor() * s + s * 0.5;
                    let cy = (ry / s).floor() * s + s * 0.5;
                    let dx = rx - cx;
                    let dy = ry - cy;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let dot_radius = s * 0.5 * (0.18 + 0.72 * (1.0 - l));
                    let dot = 1.0 - smoothstep(dot_radius - 0.55, dot_radius + 0.15, dist);
                    1.0 - strength * 0.12 * dot * (0.35 + 0.65 * (1.0 - l))
                }
                SurfaceType::FilmGrain => {
                    let grain = hash01(x as u32, y as u32, seed) * 2.0 - 1.0;
                    let nx = (fx / w - 0.5) * 2.0;
                    let ny = (fy / h - 0.5) * 2.0;
                    let vignette = 1.0 - strength * 0.24 * (nx * nx + ny * ny) * 0.5;
                    (1.0 + strength * 0.14 * grain) * vignette
                }
                SurfaceType::SmoothCel => {
                    1.0 + strength * 0.018 * ((fx * 0.045).sin() + (fy * 0.061).cos())
                }
            };
            for value in surface.color[idx].iter_mut() {
                *value = (*value * factor).clamp(0.0, 1.0);
            }
        }
    }
}
