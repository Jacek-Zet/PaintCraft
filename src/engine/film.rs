//! Film emulation finish: halation, monochrome grain, vignette and emulsion
//! scratches. These effects are independent of the brush engine, so a film
//! preset can keep a photographic base instead of looking like an oil sketch.

use crate::analysis::box_blur;
use crate::brush::{smoothstep, CanvasSurface};
use crate::presets::PaintStyle;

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

/// Soft warm glow around the brightest areas. Real film scatters light inside
/// the emulsion, so highlights bleed while shadows stay clean.
fn halation(surface: &mut CanvasSurface, amount: f32) {
    let w = surface.width;
    let h = surface.height;
    if w == 0 || h == 0 {
        return;
    }
    let mut glow = vec![0.0f32; w * h];
    for (i, c) in surface.color.iter().enumerate() {
        let luma = (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]).clamp(0.0, 1.0);
        let bright = ((luma - 0.62) / 0.38).clamp(0.0, 1.0);
        glow[i] = bright * bright;
    }
    let radius = ((w.min(h) as f32) / 150.0).round().clamp(2.0, 10.0) as usize;
    let glow = box_blur(&glow, w, h, radius);
    let warm = [1.0, 0.58, 0.34];
    let scale = amount * 0.34;
    for (i, c) in surface.color.iter_mut().enumerate() {
        let g = glow[i] * scale;
        for ch in 0..3 {
            c[ch] = (c[ch] + warm[ch] * g).clamp(0.0, 1.0);
        }
    }
}

/// Apply the photographic finish in one pass. Every parameter is optional:
/// zero leaves the painting untouched.
pub(crate) fn apply(surface: &mut CanvasSurface, style: &PaintStyle) {
    let halation_amount = style.halation.clamp(0.0, 1.0);
    if halation_amount > 0.001 {
        halation(surface, halation_amount);
    }

    let grain = style.grain.clamp(0.0, 1.0);
    let vignette = style.vignette.clamp(0.0, 1.0);
    let scratches = style.scratches.clamp(0.0, 1.0);
    if grain < 0.001 && vignette < 0.001 && scratches < 0.001 {
        return;
    }

    let w = surface.width;
    let h = surface.height;
    if w == 0 || h == 0 {
        return;
    }
    let fw = w as f32;
    let fh = h as f32;
    let seed = 0xF11A_9E21u32;

    // Precompute the vertical scratch tracks once per image.
    let mut tracks = vec![0.0f32; w];
    let count = (scratches * 9.0).round() as u32;
    for s in 0..count {
        let x = (hash01(s, 3, seed) * fw) as usize % w;
        let strength = (0.35 + 0.65 * hash01(s, 7, seed)) * scratches;
        tracks[x] = tracks[x].max(strength);
    }

    for y in 0..h {
        let fy = y as f32;
        let ny = (fy / fh - 0.5) * 2.0;
        for x in 0..w {
            let idx = y * w + x;
            let fx = x as f32;
            let nx = (fx / fw - 0.5) * 2.0;
            let c = &mut surface.color[idx];
            let luma = (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]).clamp(0.0, 1.0);

            let mut add = 0.0f32;
            let mut mul = 1.0f32;

            if grain > 0.001 {
                let noise = hash01(x as u32, y as u32, seed) * 2.0 - 1.0;
                let shadow_weight = 0.55 + 0.45 * (1.0 - luma);
                add += noise * grain * 0.085 * shadow_weight;
            }

            if vignette > 0.001 {
                let radius = (nx * nx + ny * ny).sqrt() * 0.707;
                let falloff = smoothstep(0.28, 1.0, radius);
                mul *= 1.0 - vignette * 0.62 * falloff;
            }

            if scratches > 0.001 && tracks[x] > 0.0 {
                let alive = hash01(x as u32 / 2, y as u32 / 36, seed ^ 0x51ED) > 0.22;
                if alive {
                    add += tracks[x] * 0.20;
                }
            }

            // Sparse dust flakes: bright specks and a few dark ones.
            if scratches > 0.001 {
                let dust = hash01(x as u32, y as u32, seed ^ 0xD057);
                if dust > 0.99935 {
                    add += scratches * 0.22;
                } else if dust < 0.00045 {
                    add -= scratches * 0.16;
                }
            }

            for ch in 0..3 {
                c[ch] = ((c[ch] * mul) + add).clamp(0.0, 1.0);
            }
        }
    }
}
