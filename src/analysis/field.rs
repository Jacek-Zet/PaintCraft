//! Structure-tensor analysis and sampling helpers.

use super::color::{apply_color_preprocessing, luma};
use super::filters::{box_blur, sobel};
use crate::presets::PaintStyle;
use image::RgbImage;
use std::f32::consts::FRAC_PI_2;

pub struct ImageAnalysis {
    pub width: usize,
    pub height: usize,
    /// Colour-graded reference image used to sample paint colours.
    pub processed: RgbImage,
    pub gray: Vec<f32>,
    /// Raw Sobel gradients (range roughly -1..1).
    pub gx: Vec<f32>,
    pub gy: Vec<f32>,
    /// Normalized edge strength, 98th percentile mapped to 1.0.
    pub magnitude: Vec<f32>,
    /// Unit tangent vectors of the smoothed vector flow field.
    pub flow_x: Vec<f32>,
    pub flow_y: Vec<f32>,
    /// 0..1 coherence of the structure tensor (confidence of the flow).
    pub coherence: Vec<f32>,
    pub mean_color: [f32; 3],
}

impl ImageAnalysis {
    pub fn analyze(source: &RgbImage, style: &PaintStyle) -> Self {
        let (wu, hu) = source.dimensions();
        let w = wu as usize;
        let h = hu as usize;
        let processed = apply_color_preprocessing(source, style);

        let mut gray = vec![0.0f32; w * h];
        let mut mean = [0.0f64; 3];
        for (i, px) in processed.pixels().enumerate() {
            let r = px[0] as f32 / 255.0;
            let g = px[1] as f32 / 255.0;
            let b = px[2] as f32 / 255.0;
            gray[i] = luma(r, g, b);
            mean[0] += r as f64;
            mean[1] += g as f64;
            mean[2] += b as f64;
        }
        let count = (w * h).max(1) as f64;
        let mean_color = [
            (mean[0] / count) as f32,
            (mean[1] / count) as f32,
            (mean[2] / count) as f32,
        ];

        let (gx, gy) = sobel(&gray, w, h);
        let mut mag = vec![0.0f32; w * h];
        let mut max_mag = 0.0f32;
        for i in 0..mag.len() {
            let m = (gx[i] * gx[i] + gy[i] * gy[i]).sqrt();
            mag[i] = m;
            if m > max_mag {
                max_mag = m;
            }
        }

        // Percentile normalization: a single specular pixel must not flatten
        // the edge response of the whole image.
        let scale = if max_mag <= 1e-5 {
            1.0
        } else {
            let mut hist = [0usize; 512];
            for &m in &mag {
                let bin = ((m / max_mag) * 511.0) as usize;
                hist[bin.min(511)] += 1;
            }
            let target = (mag.len() as f32 * 0.985) as usize;
            let mut acc = 0usize;
            let mut percentile = 0usize;
            for (i, &c) in hist.iter().enumerate() {
                acc += c;
                if acc >= target {
                    percentile = i;
                    break;
                }
            }
            ((percentile as f32 / 511.0) * max_mag).max(0.015)
        };
        for m in &mut mag {
            *m = (*m / scale).min(1.5);
        }

        // Structure tensor, smoothed to obtain a coherent direction field.
        let radius = ((w.min(h) as f32) / 170.0).round().clamp(2.0, 7.0) as usize;
        let mut jxx = vec![0.0f32; w * h];
        let mut jxy = vec![0.0f32; w * h];
        let mut jyy = vec![0.0f32; w * h];
        for i in 0..jxx.len() {
            jxx[i] = gx[i] * gx[i];
            jxy[i] = gx[i] * gy[i];
            jyy[i] = gy[i] * gy[i];
        }
        let jxx = box_blur(&jxx, w, h, radius);
        let jxy = box_blur(&jxy, w, h, radius);
        let jyy = box_blur(&jyy, w, h, radius);

        let mut flow_x = vec![1.0f32; w * h];
        let mut flow_y = vec![0.0f32; w * h];
        let mut coherence = vec![0.0f32; w * h];
        for i in 0..flow_x.len() {
            let a = jxx[i];
            let b = jxy[i];
            let c = jyy[i];
            let energy = a + c;
            if energy > 1e-7 {
                let theta = 0.5f32 * (2.0 * b).atan2(a - c);
                let tangent = theta + FRAC_PI_2;
                flow_x[i] = tangent.cos();
                flow_y[i] = tangent.sin();
                let diff = ((a - c) * (a - c) + 4.0 * b * b).sqrt();
                coherence[i] = (diff / (energy + 1e-7)).clamp(0.0, 1.0);
            }
        }

        ImageAnalysis {
            width: w,
            height: h,
            processed,
            gray,
            gx,
            gy,
            magnitude: mag,
            flow_x,
            flow_y,
            coherence,
            mean_color,
        }
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    #[inline]
    pub fn clamp_xy(&self, x: f32, y: f32) -> (usize, usize) {
        (
            x.clamp(0.0, self.width as f32 - 1.0) as usize,
            y.clamp(0.0, self.height as f32 - 1.0) as usize,
        )
    }

    pub fn magnitude_at(&self, x: f32, y: f32) -> f32 {
        let (ix, iy) = self.clamp_xy(x, y);
        self.magnitude[iy * self.width + ix]
    }

    pub fn flow_at(&self, x: f32, y: f32) -> (f32, f32) {
        let (ix, iy) = self.clamp_xy(x, y);
        let i = iy * self.width + ix;
        (self.flow_x[i], self.flow_y[i])
    }

    pub fn coherence_at(&self, x: f32, y: f32) -> f32 {
        let (ix, iy) = self.clamp_xy(x, y);
        self.coherence[iy * self.width + ix]
    }

    /// Bilinear RGB sample from the colour-graded reference.
    pub fn sample_rgb(&self, x: f32, y: f32) -> [f32; 3] {
        let x = x.clamp(0.0, self.width as f32 - 1.0);
        let y = y.clamp(0.0, self.height as f32 - 1.0);
        let x0 = x.floor() as usize;
        let y0 = y.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let fx = x - x0 as f32;
        let fy = y - y0 as f32;
        let p00 = self.processed.get_pixel(x0 as u32, y0 as u32).0;
        let p10 = self.processed.get_pixel(x1 as u32, y0 as u32).0;
        let p01 = self.processed.get_pixel(x0 as u32, y1 as u32).0;
        let p11 = self.processed.get_pixel(x1 as u32, y1 as u32).0;
        let mut out = [0.0f32; 3];
        for c in 0..3 {
            let top = p00[c] as f32 * (1.0 - fx) + p10[c] as f32 * fx;
            let bottom = p01[c] as f32 * (1.0 - fx) + p11[c] as f32 * fx;
            out[c] = (top * (1.0 - fy) + bottom * fy) / 255.0;
        }
        out
    }

    /// Average colour over a small disc around the requested point.
    pub fn sample_rgb_area(&self, x: f32, y: f32, radius: f32) -> [f32; 3] {
        let samples = 9;
        let mut out = self.sample_rgb(x, y);
        let mut total = 1.0f32;
        for k in 0..samples {
            let a = k as f32 * std::f32::consts::TAU / samples as f32;
            let sx = x + a.cos() * radius * 0.7;
            let sy = y + a.sin() * radius * 0.7;
            let c = self.sample_rgb(sx, sy);
            for i in 0..3 {
                out[i] += c[i];
            }
            total += 1.0;
        }
        for v in &mut out {
            *v /= total;
        }
        out
    }

    /// Edge confidence at a point (normalized magnitude).
    pub fn edge_confidence(&self, x: f32, y: f32, threshold: f32) -> f32 {
        let m = self.magnitude_at(x, y);
        if m < threshold {
            0.0
        } else {
            ((m - threshold) / (1.0 - threshold + 1e-5)).clamp(0.0, 1.0)
        }
    }
}
