//! Stroke selection and the final ink / surface passes.

use super::{film, finish, ink, pixel, PainterEngine, Stage};
use crate::brush::{generate_brush_mask, jitter_color, paint_stroke, trace_path, BrushStroke};
use rand::Rng;
use std::f32::consts::PI;

impl PainterEngine {
    fn pick_position(&mut self, stage: Stage) -> (f32, f32) {
        let w = self.surface.width as f32;
        let h = self.surface.height as f32;
        match stage {
            Stage::Underpainting => (self.rng.gen_range(0.0..w), self.rng.gen_range(0.0..h)),
            Stage::MidTones => {
                // Half pure coverage, half error seeking: coverage prevents the
                // wash from surviving, error seeking sharpens failing areas.
                if self.rng.gen_bool(0.5) {
                    return (self.rng.gen_range(0.0..w), self.rng.gen_range(0.0..h));
                }
                let mut best = (w * 0.5, h * 0.5, -1.0f32);
                for _ in 0..8 {
                    let x = self.rng.gen_range(0.0..w);
                    let y = self.rng.gen_range(0.0..h);
                    let target = self.analysis.sample_rgb(x, y);
                    let canvas = self.surface.sample(x, y);
                    let dr = target[0] - canvas[0];
                    let dg = target[1] - canvas[1];
                    let db = target[2] - canvas[2];
                    let error = (dr * dr + dg * dg + db * db).sqrt();
                    let score = error
                        + self.analysis.magnitude_at(x, y) * 0.30
                        + self.rng.gen::<f32>() * 0.045;
                    if score > best.2 {
                        best = (x, y, score);
                    }
                }
                (best.0, best.1)
            }
            Stage::Details => {
                if self.rng.gen_bool(0.35) {
                    return (self.rng.gen_range(0.0..w), self.rng.gen_range(0.0..h));
                }
                let mut best = (w * 0.5, h * 0.5, -1.0f32);
                for _ in 0..18 {
                    let x = self.rng.gen_range(0.0..w);
                    let y = self.rng.gen_range(0.0..h);
                    let target = self.analysis.sample_rgb(x, y);
                    let canvas = self.surface.sample(x, y);
                    let dr = target[0] - canvas[0];
                    let dg = target[1] - canvas[1];
                    let db = target[2] - canvas[2];
                    let error = (dr * dr + dg * dg + db * db).sqrt();
                    let score = error
                        + self.analysis.magnitude_at(x, y) * 0.22
                        + self.rng.gen::<f32>() * 0.035;
                    if score > best.2 {
                        best = (x, y, score);
                    }
                }
                (best.0, best.1)
            }
            _ => (0.0, 0.0),
        }
    }

    pub(crate) fn paint_one(&mut self, stage: Stage) {
        let (px, py) = self.pick_position(stage);
        let area = (self.surface.width * self.surface.height) as f32;
        let render_scale = (area / 576_000.0).sqrt().clamp(0.65, 1.85);
        let (size, length_mul, align_mul, opacity_mul, wet_mul, impasto_mul) = match stage {
            Stage::Underpainting => {
                let size = (self.style.max_brush_size * 1.8 * render_scale).clamp(16.0, 72.0)
                    * self.rng.gen_range(0.82..1.02f32);
                (size, 1.5, 0.55, 1.2, 0.25, 0.70)
            }
            Stage::MidTones => {
                let size = (self.style.min_brush_size
                    + (self.style.max_brush_size - self.style.min_brush_size)
                        * self.rng.gen_range(0.40..0.95f32))
                    * render_scale.powf(0.7);
                (
                    size.clamp(4.0, 96.0),
                    self.rng.gen_range(0.85..1.2f32),
                    1.0,
                    self.rng.gen_range(0.95..1.1f32),
                    0.8,
                    1.0,
                )
            }
            _ => {
                let size = (self.style.min_brush_size
                    + (self.style.max_brush_size - self.style.min_brush_size)
                        * self.rng.gen_range(0.10..0.42f32))
                    * render_scale.powf(0.7);
                (
                    size.clamp(1.2, 96.0),
                    self.rng.gen_range(0.50..0.90f32),
                    1.0,
                    self.rng.gen_range(1.0..1.15f32),
                    0.45,
                    1.1,
                )
            }
        };

        let min_len = if stage == Stage::Underpainting {
            size * 1.4
        } else {
            3.0 + size * 0.8
        };
        let length =
            (self.style.stroke_length * render_scale * length_mul).clamp(min_len.max(3.0), 520.0);
        let curvature = self.style.curvature
            * if stage == Stage::Underpainting {
                1.25
            } else {
                1.0
            };
        let alignment = (self.style.flow_alignment * align_mul).clamp(0.0, 1.0);

        let mut color = self
            .analysis
            .sample_rgb_area(px, py, (size * 0.16).clamp(0.8, 5.0));
        let hue_jitter =
            self.style.color_jitter_hue * if stage == Stage::Details { 0.6 } else { 1.0 };
        let val_jitter =
            self.style.color_jitter_val * if stage == Stage::Details { 0.6 } else { 1.0 };
        color = jitter_color(color, hue_jitter, val_jitter, &mut self.rng);

        let flow = self.analysis.flow_at(px, py);
        let flow_angle = flow.1.atan2(flow.0);
        let heading = if stage == Stage::Underpainting {
            flow_angle
                + self.rng.gen_range(-1.1..1.1f32)
                + if self.rng.gen_bool(0.5) { PI } else { 0.0 }
        } else {
            let flip = if self.rng.gen_bool(0.5) { PI } else { 0.0 };
            let spread = (1.0 - self.style.flow_alignment) * 0.55 + 0.08;
            flow_angle + flip + self.rng.gen_range(-spread..spread)
        };

        let w = self.surface.width as f32;
        let h = self.surface.height as f32;
        let points = {
            let analysis = &self.analysis;
            let rng = &mut self.rng;
            trace_path(
                (px, py),
                heading,
                length,
                curvature,
                alignment,
                w,
                h,
                |x, y| analysis.flow_at(x, y),
                rng,
            )
        };

        let shape = self.style.brush_shape.clone();
        let size_px = size.round().clamp(4.0, 96.0) as u32;
        let key = (shape.cache_id(), size_px);
        let mask_seed =
            self.seed ^ (stage.index() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ size_px as u64;
        let mask = self
            .mask_cache
            .entry(key)
            .or_insert_with(|| generate_brush_mask(&shape, size_px, mask_seed));

        let opacity = match stage {
            Stage::Underpainting => 0.97,
            _ => (self.style.opacity * opacity_mul).clamp(0.30, 1.0),
        };
        let stroke = BrushStroke {
            points,
            size,
            color,
            opacity,
            wet_mix: (self.style.wet_mix * wet_mul).clamp(0.0, 1.0),
            impasto: (self.style.impasto_strength * impasto_mul).clamp(0.0, 1.0),
        };
        paint_stroke(&mut self.surface, mask, &stroke);
    }

    pub(crate) fn finish_pass(&mut self) {
        if self.style.canvas_texture != crate::presets::SurfaceType::None
            && self.style.texture_strength > 0.001
        {
            finish::apply_texture(&mut self.surface, &self.style);
        }
        if self.style.ink_edges {
            ink::apply_ink(&self.analysis, &self.style, &mut self.surface);
        }
        film::apply(&mut self.surface, &self.style);
        pixel::apply(&mut self.surface, self.style.pixel_size);
        self.stage = Stage::Done;
        self.stage_strokes = self.stage_target;
        self.revision = self.revision.wrapping_add(1);
    }
}
