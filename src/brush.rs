//! Brushes: canvas surface, procedural mask bank, colour jitter, flow-guided
//! stroke paths and impasto compositing.
#![allow(dead_code)]
//!
//! The modules below contain the mask generator (`mask`) and the actual
//! stamping routine (`paint`). This file owns the shared data structures and
//! the deterministic path tracer used by the rendering engine.

use crate::analysis::luma;
use image::RgbImage;
use rand::Rng;
use std::f32::consts::TAU;

pub mod mask;
pub mod paint;

pub use mask::{generate_brush_mask, BrushMask};
pub use paint::paint_stroke;

#[derive(Clone, Debug)]
pub struct CanvasSurface {
    pub width: usize,
    pub height: usize,
    pub color: Vec<[f32; 3]>,
    pub height_map: Vec<f32>,
}

impl CanvasSurface {
    pub fn new(width: usize, height: usize) -> Self {
        CanvasSurface {
            width,
            height,
            color: vec![[0.5, 0.5, 0.5]; width * height],
            height_map: vec![0.0; width * height],
        }
    }

    pub fn fill(&mut self, color: [f32; 3]) {
        self.color.fill(color);
        self.height_map.fill(0.0);
    }

    pub fn get(&self, x: usize, y: usize) -> [f32; 3] {
        self.color[y * self.width + x]
    }

    pub fn height_at(&self, x: usize, y: usize) -> f32 {
        self.height_map[y * self.width + x]
    }

    /// Bilinear sampled canvas colour.
    pub fn sample(&self, x: f32, y: f32) -> [f32; 3] {
        let x = x.clamp(0.0, self.width as f32 - 1.0);
        let y = y.clamp(0.0, self.height as f32 - 1.0);
        let x0 = x.floor() as usize;
        let y0 = y.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let fx = x - x0 as f32;
        let fy = y - y0 as f32;
        let p00 = self.color[y0 * self.width + x0];
        let p10 = self.color[y0 * self.width + x1];
        let p01 = self.color[y1 * self.width + x0];
        let p11 = self.color[y1 * self.width + x1];
        let mut out = [0.0f32; 3];
        for c in 0..3 {
            let top = p00[c] * (1.0 - fx) + p10[c] * fx;
            let bottom = p01[c] * (1.0 - fx) + p11[c] * fx;
            out[c] = top * (1.0 - fy) + bottom * fy;
        }
        out
    }

    pub fn average_color(&self) -> [f32; 3] {
        let mut sum = [0.0f64; 3];
        for c in &self.color {
            sum[0] += c[0] as f64;
            sum[1] += c[1] as f64;
            sum[2] += c[2] as f64;
        }
        let n = self.color.len().max(1) as f64;
        [
            (sum[0] / n) as f32,
            (sum[1] / n) as f32,
            (sum[2] / n) as f32,
        ]
    }

    pub fn to_rgb_image(&self) -> RgbImage {
        let mut img = RgbImage::new(self.width as u32, self.height as u32);
        for (i, px) in img.pixels_mut().enumerate() {
            let c = self.color[i];
            *px = image::Rgb([
                (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
            ]);
        }
        img
    }
}

#[derive(Clone, Debug)]
pub struct BrushStroke {
    pub points: Vec<(f32, f32)>,
    pub size: f32,
    pub color: [f32; 3],
    pub opacity: f32,
    pub wet_mix: f32,
    pub impasto: f32,
}

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    mask::smoothstep(edge0, edge1, x)
}

#[inline]
pub fn rgb_u8_to_f32(c: [u8; 3]) -> [f32; 3] {
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
    ]
}

#[inline]
pub fn f32_to_rgb_u8(c: [f32; 3]) -> [u8; 3] {
    [
        (c[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (c[2].clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

pub fn rgb_to_hsv(c: [f32; 3]) -> [f32; 3] {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    let delta = max - min;
    let hue = if delta <= 1e-6 {
        0.0
    } else if max == c[0] {
        (((c[1] - c[2]) / delta).rem_euclid(6.0)) / 6.0
    } else if max == c[1] {
        ((c[2] - c[0]) / delta + 2.0) / 6.0
    } else {
        ((c[0] - c[1]) / delta + 4.0) / 6.0
    };
    let saturation = if max <= 1e-6 { 0.0 } else { delta / max };
    [hue.clamp(0.0, 1.0), saturation, max]
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.0);
    let h6 = h * 6.0;
    let sector = h6.floor() as i32 % 6;
    let f = h6 - h6.floor();
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match sector {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// Slight HSV jitter for hand-made colour variation.
pub fn jitter_color<R: Rng + ?Sized>(
    color: [f32; 3],
    hue_amount: f32,
    value_amount: f32,
    rng: &mut R,
) -> [f32; 3] {
    if hue_amount <= 1e-5 && value_amount <= 1e-5 {
        return color;
    }
    let mut hsv = rgb_to_hsv(color);
    if hue_amount > 1e-5 {
        hsv[0] = (hsv[0] + rng.gen_range(-hue_amount..=hue_amount)).rem_euclid(1.0);
    }
    hsv[1] = (hsv[1] * (1.0 + rng.gen_range(-0.10..=0.10))).clamp(0.0, 1.0);
    if value_amount > 1e-5 {
        hsv[2] = (hsv[2] * (1.0 + rng.gen_range(-value_amount..=value_amount))).clamp(0.0, 1.0);
    }
    hsv_to_rgb(hsv[0], hsv[1], hsv[2])
}

fn wrap_angle(mut a: f32) -> f32 {
    while a > std::f32::consts::PI {
        a -= TAU;
    }
    while a < -std::f32::consts::PI {
        a += TAU;
    }
    a
}

/// Trace a stroke along the (axial) vector-flow field.
///
/// The heading is gently pulled toward the local flow direction and receives a
/// sinusoidal wander controlled by `curvature`. Returns pixel-space points.
#[allow(clippy::too_many_arguments)]
pub fn trace_path<F, R>(
    start: (f32, f32),
    mut heading: f32,
    length: f32,
    curvature: f32,
    flow_alignment: f32,
    width: f32,
    height: f32,
    mut sample_flow: F,
    rng: &mut R,
) -> Vec<(f32, f32)>
where
    F: FnMut(f32, f32) -> (f32, f32),
    R: Rng + ?Sized,
{
    let step = 1.5f32;
    let steps = (length / step).round().max(1.0) as usize;
    let phase = rng.gen::<f32>() * TAU;
    let wander_freq = 0.22 + rng.gen::<f32>() * 0.30;
    let margin = 2.0;
    let mut points = Vec::with_capacity(steps + 1);
    let (mut x, mut y) = start;
    points.push((x, y));

    for i in 0..steps {
        let flow = sample_flow(x, y);
        let flow_angle = flow.1.atan2(flow.0);
        let mut diff = wrap_angle(flow_angle - heading);
        // Flow is axial: either direction is valid.
        if diff > std::f32::consts::FRAC_PI_2 {
            diff -= std::f32::consts::PI;
        } else if diff < -std::f32::consts::FRAC_PI_2 {
            diff += std::f32::consts::PI;
        }
        heading = wrap_angle(heading + diff * flow_alignment * 0.35);
        heading = wrap_angle(
            heading
                + (phase + i as f32 * wander_freq).sin()
                    * curvature
                    * 0.085
                    * (1.0 - flow_alignment * 0.6),
        );

        x += heading.cos() * step;
        y += heading.sin() * step;
        if x < margin || y < margin || x > width - margin || y > height - margin {
            break;
        }
        points.push((x, y));
    }
    points
}

/// Convenience: relative luminance of an RGB triplet in 0..1.
#[inline]
pub fn color_luma(c: [f32; 3]) -> f32 {
    luma(c[0], c[1], c[2])
}
