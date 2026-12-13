//! Incremental painting engine, independent from the GUI.
//!
//! The engine performs four stages, advancing in batches of roughly 300
//! strokes per [`PainterEngine::step`] call:
//! 1. underpainting, 2. mid-tones, 3. details, 4. ink and surface finish.

use crate::analysis::ImageAnalysis;
use crate::brush::{BrushMask, CanvasSurface};
use crate::presets::PaintStyle;
use image::RgbImage;
use rand::rngs::StdRng;
use rand::SeedableRng;
use std::collections::HashMap;
use std::path::Path;

mod film;
mod finish;
mod ink;
mod pixel;
mod render;
mod setup;
mod test_image;

use setup::{hash_seed, prepare_source, wash_surface};

/// Built-in procedural landscape used for the first preview.
pub fn default_test_image(width: u32, height: u32) -> RgbImage {
    test_image::generate(width, height)
}

pub const DEFAULT_MAX_SIDE: u32 = 1920;
pub const STROKES_PER_STEP: usize = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Underpainting,
    MidTones,
    Details,
    InkSurface,
    Done,
}

impl Stage {
    pub fn label(self) -> &'static str {
        match self {
            Stage::Underpainting => "Underpainting",
            Stage::MidTones => crate::i18n::tr("Półtony", "Mid-tones"),
            Stage::Details => crate::i18n::tr("Detale", "Details"),
            Stage::InkSurface => crate::i18n::tr("Tusz i faktura", "Ink and texture"),
            Stage::Done => crate::i18n::tr("Gotowe", "Done"),
        }
    }

    pub fn index(self) -> usize {
        match self {
            Stage::Underpainting => 0,
            Stage::MidTones => 1,
            Stage::Details => 2,
            Stage::InkSurface => 3,
            Stage::Done => 4,
        }
    }
}

pub struct PainterEngine {
    pub style: PaintStyle,
    pub source: RgbImage,
    pub analysis: ImageAnalysis,
    pub surface: CanvasSurface,
    pub stage: Stage,
    pub stage_target: usize,
    pub stage_strokes: usize,
    pub total_strokes: usize,
    targets: [usize; 3],
    pub revision: u64,
    pub(crate) rng: StdRng,
    pub(crate) mask_cache: HashMap<(u8, u32), BrushMask>,
    seed: u64,
}

impl PainterEngine {
    /// Build an engine for a source image. The image is downscaled so its
    /// longest side does not exceed `max_side` (CPU rendering stays fluid).
    pub fn new(source: RgbImage, style: PaintStyle, max_side: u32) -> Self {
        let mut style = style;
        style.clamp_all();
        let source = prepare_source(source, max_side);
        let (w, h) = source.dimensions();
        let (wu, hu) = (w as usize, h as usize);
        let analysis = ImageAnalysis::analyze(&source, &style);
        let surface = wash_surface(&analysis);

        // Coverage-driven stage budgets: every stage paints enough brush
        // footprints to cover the canvas two to three times, so no soft wash
        // survives in the final image.
        let area = (wu * hu) as f32;
        let render_scale = (area / 576_000.0).sqrt().clamp(0.65, 1.85);
        let under_size = (style.max_brush_size * 1.8 * render_scale).clamp(16.0, 72.0);
        let under_len = (style.stroke_length * render_scale * 1.5).clamp(under_size * 1.2, 420.0);
        let mid_size = (style.min_brush_size
            + (style.max_brush_size - style.min_brush_size) * 0.72)
            * render_scale.powf(0.7);
        let mid_len = (style.stroke_length * render_scale).clamp(mid_size * 1.4, 360.0);
        let detail_size = (style.min_brush_size
            + (style.max_brush_size - style.min_brush_size) * 0.22)
            * render_scale.powf(0.7);
        let detail_len =
            (style.stroke_length * render_scale * 0.55).clamp(detail_size * 1.6, 260.0);
        let footprint = |size: f32, len: f32| (size * len * 0.45).max(1.0);
        let targets = [
            ((area / footprint(under_size, under_len)) * 2.0).clamp(400.0, 12_000.0) as usize,
            ((area / footprint(mid_size, mid_len)) * 2.4).clamp(900.0, 20_000.0) as usize,
            ((area / footprint(detail_size, detail_len)) * 2.8).clamp(1_400.0, 64_000.0) as usize,
        ];
        let seed = hash_seed(&style, wu, hu);
        PainterEngine {
            style,
            source,
            analysis,
            surface,
            stage: Stage::Underpainting,
            stage_target: targets[0],
            stage_strokes: 0,
            total_strokes: 0,
            targets,
            revision: 0,
            rng: StdRng::seed_from_u64(seed),
            mask_cache: HashMap::new(),
            seed,
        }
    }

    pub fn from_file(path: &Path, style: PaintStyle, max_side: u32) -> Result<Self, String> {
        let img = image::open(path)
            .map_err(|e| {
                crate::i18n::trf(
                    || format!("Nie można wczytać {}: {e}", path.display()),
                    || format!("Cannot load {}: {e}", path.display()),
                )
            })?
            .to_rgb8();
        Ok(Self::new(img, style, max_side))
    }

    pub fn reset(&mut self) {
        self.surface = wash_surface(&self.analysis);
        self.stage = Stage::Underpainting;
        self.stage_strokes = 0;
        self.stage_target = self.targets[0];
        self.total_strokes = 0;
        self.rng = StdRng::seed_from_u64(self.seed);
        self.mask_cache.clear();
        self.revision = self.revision.wrapping_add(1);
    }

    /// Update the live style. Returns `true` when the colour pre-processing
    /// (and therefore the reference image) had to be recomputed.
    pub fn apply_style(&mut self, style: PaintStyle) -> bool {
        let old = std::mem::replace(&mut self.style, style);
        self.style.clamp_all();
        let colour_changed = old.contrast != self.style.contrast
            || old.saturation != self.style.saturation
            || old.posterize_levels != self.style.posterize_levels
            || old.shadow_tint != self.style.shadow_tint
            || old.highlight_tint != self.style.highlight_tint
            || old.tint_color != self.style.tint_color
            || old.tint_strength != self.style.tint_strength
            || old.palette != self.style.palette
            || old.palette_strength != self.style.palette_strength;
        if old.brush_shape != self.style.brush_shape {
            self.mask_cache.clear();
        }
        if colour_changed {
            self.analysis = ImageAnalysis::analyze(&self.source, &self.style);
        }
        colour_changed
    }

    /// Advance the painting by one batch. Returns `true` while work remains.
    pub fn step(&mut self) -> bool {
        match self.stage {
            Stage::Underpainting | Stage::MidTones | Stage::Details => {
                let stage = self.stage;
                let mut painted = 0usize;
                while painted < STROKES_PER_STEP && self.stage == stage {
                    self.paint_one(stage);
                    painted += 1;
                    self.stage_strokes += 1;
                    self.total_strokes += 1;
                    if self.stage_strokes >= self.stage_target {
                        self.advance_stage();
                    }
                }
                self.revision = self.revision.wrapping_add(1);
                !self.is_finished()
            }
            Stage::InkSurface => {
                self.finish_pass();
                self.revision = self.revision.wrapping_add(1);
                false
            }
            Stage::Done => false,
        }
    }

    fn advance_stage(&mut self) {
        match self.stage {
            Stage::Underpainting => {
                self.stage = Stage::MidTones;
                self.stage_target = self.targets[1];
            }
            Stage::MidTones => {
                self.stage = Stage::Details;
                self.stage_target = self.targets[2];
            }
            Stage::Details => {
                self.stage = Stage::InkSurface;
                self.stage_target = 1;
            }
            Stage::InkSurface => {
                self.stage = Stage::Done;
            }
            Stage::Done => {}
        }
        self.stage_strokes = 0;
    }

    pub fn is_finished(&self) -> bool {
        self.stage == Stage::Done
    }

    pub fn stage_progress(&self) -> f32 {
        match self.stage {
            Stage::Done => 1.0,
            Stage::InkSurface => 0.0,
            _ => {
                if self.stage_target == 0 {
                    1.0
                } else {
                    (self.stage_strokes as f32 / self.stage_target as f32).min(1.0)
                }
            }
        }
    }

    pub fn overall_progress(&self) -> f32 {
        let p = self.stage_progress();
        match self.stage {
            Stage::Underpainting => 0.28 * p,
            Stage::MidTones => 0.28 + 0.34 * p,
            Stage::Details => 0.62 + 0.34 * p,
            Stage::InkSurface => 0.96,
            Stage::Done => 1.0,
        }
    }

    pub fn canvas_image(&self) -> RgbImage {
        self.surface.to_rgb_image()
    }

    pub fn save_result(&self, path: &Path) -> Result<(), String> {
        self.canvas_image().save(path).map_err(|e| {
            crate::i18n::trf(
                || format!("Nie można zapisać {}: {e}", path.display()),
                || format!("Cannot save {}: {e}", path.display()),
            )
        })
    }

    /// Convenience for off-line rendering (batch processing).
    #[allow(dead_code)]
    pub fn render_fully(&mut self) {
        while !self.is_finished() {
            self.step();
        }
    }
}
