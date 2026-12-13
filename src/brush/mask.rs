//! Procedural brush-tip masks.
//!
//! A mask is a square alpha map. The local coordinate `u` runs along the
//! stroke, `v` across it, both in `-1..1` with the centre at `(0, 0)`.

use crate::presets::BrushShape;
use std::f32::consts::TAU;

#[derive(Clone, Debug)]
pub struct BrushMask {
    pub width: usize,
    pub height: usize,
    pub alpha: Vec<f32>,
}

impl BrushMask {
    /// Bilinear sample with coordinates in `-1..1`.
    pub fn sample(&self, u: f32, v: f32) -> f32 {
        let fx = ((u * 0.5 + 0.5) * (self.width as f32 - 1.0)).clamp(0.0, self.width as f32 - 1.0);
        let fy =
            ((v * 0.5 + 0.5) * (self.height as f32 - 1.0)).clamp(0.0, self.height as f32 - 1.0);
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let a00 = self.alpha[y0 * self.width + x0];
        let a10 = self.alpha[y0 * self.width + x1];
        let a01 = self.alpha[y1 * self.width + x0];
        let a11 = self.alpha[y1 * self.width + x1];
        let top = a00 * (1.0 - tx) + a10 * tx;
        let bottom = a01 * (1.0 - tx) + a11 * tx;
        (top * (1.0 - ty) + bottom * ty).clamp(0.0, 1.0)
    }
}

#[inline]
pub(crate) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if (edge1 - edge0).abs() < 1e-6 {
        return if x < edge0 { 0.0 } else { 1.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[inline]
fn hash01(x: u32, y: u32, seed: u32) -> f32 {
    let h = hash_u32(
        x.wrapping_mul(0x9E37_79B1)
            ^ y.wrapping_mul(0x85EB_CA77)
            ^ hash_u32(seed.wrapping_add(0x1656_67B1)),
    );
    h as f32 / u32::MAX as f32
}

fn build_mask(size: usize, seed: u32, shape: &BrushShape) -> BrushMask {
    let mut alpha = vec![0.0f32; size * size];
    let half = (size as f32 - 1.0) * 0.5;
    let lanes = (size as f32 * 0.62).clamp(4.0, 26.0);
    let phase0 = hash01(7, 11, seed) * TAU;

    for y in 0..size {
        let v = (y as f32 - half) / half;
        for x in 0..size {
            let u = (x as f32 - half) / half;
            let radial = (u * u + v * v).sqrt();
            let fine = 0.92 + 0.08 * hash01(x as u32, y as u32, seed ^ 0x51ED_2701);
            let value = match shape {
                BrushShape::BristleFlat => {
                    let lane_pos = (v * 0.5 + 0.5) * (lanes - 1.0);
                    let lane = lane_pos.floor() as u32;
                    let lane_alpha = 0.68 + 0.32 * hash01(lane, 1, seed);
                    let lane_phase = hash01(lane, 2, seed) * TAU;
                    let freq = 3.0 + 9.0 * hash01(lane, 3, seed);
                    let streak = 0.90 + 0.10 * (u * freq + lane_phase).sin();
                    let gap = if hash01(lane, 4, seed) < 0.06 {
                        0.72
                    } else {
                        1.0
                    };
                    let axial = 1.0 - smoothstep(0.88, 1.0, u.abs());
                    let across = 1.0 - smoothstep(0.90, 1.0, v.abs());
                    axial * across * lane_alpha * streak * gap
                }
                BrushShape::RoundSoft => {
                    let core = 1.0 - smoothstep(0.25, 1.0, radial);
                    let inner = 0.82 + 0.18 * (u * 5.0 + phase0).sin() * (v * 4.0).cos();
                    core * inner
                }
                BrushShape::PaletteKnife => {
                    let limit = 0.96 + 0.03 * (v.atan2(u) * 4.0 + phase0).sin();
                    let square = u.abs().max(v.abs());
                    let edge = 1.0 - smoothstep(limit - 0.07, limit, square);
                    let ridges = 0.92 + 0.08 * (u * 17.0 + v * 8.0 + phase0).sin();
                    edge * ridges
                }
                BrushShape::DryBrush => {
                    let lane_pos = (v * 0.5 + 0.5) * (lanes - 1.0);
                    let lane = lane_pos.floor() as u32;
                    let lane_rand = hash01(lane, 5, seed);
                    let lane_alpha = if lane_rand < 0.30 {
                        0.0
                    } else {
                        0.40 + 0.60 * lane_rand
                    };
                    let reach = 0.45 + 0.55 * hash01(lane, 6, seed);
                    let axial = 1.0 - smoothstep(reach - 0.16, reach, u.abs());
                    let across = 1.0 - smoothstep(0.90, 1.0, v.abs());
                    let hole = if hash01(x as u32 / 2, y as u32 / 2, seed ^ 0xABCD) > 0.14 {
                        1.0
                    } else {
                        0.12
                    };
                    axial * across * lane_alpha * hole * (0.55 + 0.45 * fine)
                }
                BrushShape::WatercolorBlot => {
                    let angle = v.atan2(u);
                    let wobble = 0.80
                        + 0.12 * (angle * 3.0 + phase0).sin()
                        + 0.05 * (angle * 7.0 + phase0 * 1.7).sin();
                    let edge = 1.0 - smoothstep(wobble - 0.22, wobble, radial);
                    let mottle =
                        0.62 + 0.38 * ((u * 9.0 + phase0).sin() * (v * 8.0 - phase0).cos()).abs();
                    let ring = (-((radial - wobble * 0.88).powi(2)) / 0.006).exp();
                    ((edge * (0.62 + 0.38 * mottle) + edge * ring * 0.28) * 0.9).min(1.0)
                }
                BrushShape::HalftoneDot => 1.0 - smoothstep(0.84, 1.0, radial),
            };
            alpha[y * size + x] = value.clamp(0.0, 1.0);
        }
    }

    BrushMask {
        width: size,
        height: size,
        alpha,
    }
}

/// Generate a brush-tip alpha mask. `size_px` is the approximate tip
/// diameter; masks are cached by the engine, so generation is not hot code.
pub fn generate_brush_mask(shape: &BrushShape, size_px: u32, seed: u64) -> BrushMask {
    let size = (size_px.clamp(6, 96)) as usize;
    build_mask(
        size,
        (seed ^ (size as u64).wrapping_mul(0x9E37_79B9)) as u32,
        shape,
    )
}
