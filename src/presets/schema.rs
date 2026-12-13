//! Preset schema: brush/surface enums and the complete `PaintStyle` model.

use super::builtin::preset_realizm;
use crate::i18n;
use serde::{Deserialize, Serialize};

pub const CATEGORIES: [&str; 5] = ["Malarstwo", "Komiks", "Animacja", "Kino", "Własne"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum BrushShape {
    #[serde(alias = "bristle_flat", alias = "Bristle_Flat", alias = "flat")]
    BristleFlat,
    #[serde(alias = "round_soft", alias = "Round_Soft", alias = "soft")]
    RoundSoft,
    #[serde(alias = "palette_knife", alias = "Palette_Knife", alias = "knife")]
    PaletteKnife,
    #[serde(alias = "dry_brush", alias = "Dry_Brush")]
    DryBrush,
    #[serde(
        alias = "watercolor_blot",
        alias = "Watercolor_Blot",
        alias = "watercolor"
    )]
    WatercolorBlot,
    #[serde(alias = "halftone_dot", alias = "Halftone_Dot", alias = "halftone")]
    HalftoneDot,
}

impl BrushShape {
    pub fn all() -> [BrushShape; 6] {
        [
            BrushShape::BristleFlat,
            BrushShape::RoundSoft,
            BrushShape::PaletteKnife,
            BrushShape::DryBrush,
            BrushShape::WatercolorBlot,
            BrushShape::HalftoneDot,
        ]
    }

    /// Localised label used by the GUI.
    pub fn label(&self) -> &'static str {
        match self {
            BrushShape::BristleFlat => i18n::tr("Włosie płaskie", "Flat bristle"),
            BrushShape::RoundSoft => i18n::tr("Miękki okrągły", "Soft round"),
            BrushShape::PaletteKnife => i18n::tr("Szpachla", "Palette knife"),
            BrushShape::DryBrush => i18n::tr("Suchy pędzel", "Dry brush"),
            BrushShape::WatercolorBlot => i18n::tr("Plama akwarelowa", "Watercolour blot"),
            BrushShape::HalftoneDot => i18n::tr("Kropka rastrowa", "Halftone dot"),
        }
    }

    pub fn cache_id(&self) -> u8 {
        match self {
            BrushShape::BristleFlat => 0,
            BrushShape::RoundSoft => 1,
            BrushShape::PaletteKnife => 2,
            BrushShape::DryBrush => 3,
            BrushShape::WatercolorBlot => 4,
            BrushShape::HalftoneDot => 5,
        }
    }
}

impl Default for BrushShape {
    fn default() -> Self {
        BrushShape::BristleFlat
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum SurfaceType {
    #[serde(alias = "none", alias = "None_")]
    None,
    #[serde(alias = "canvas")]
    Canvas,
    #[serde(
        alias = "watercolor_paper",
        alias = "Watercolor_Paper",
        alias = "paper"
    )]
    WatercolorPaper,
    #[serde(alias = "comic_halftone", alias = "Comic_Halftone", alias = "halftone")]
    ComicHalftone,
    #[serde(alias = "film_grain", alias = "Film_Grain", alias = "grain")]
    FilmGrain,
    #[serde(alias = "smooth_cel", alias = "Smooth_Cel")]
    SmoothCel,
}

impl SurfaceType {
    pub fn all() -> [SurfaceType; 6] {
        [
            SurfaceType::None,
            SurfaceType::Canvas,
            SurfaceType::WatercolorPaper,
            SurfaceType::ComicHalftone,
            SurfaceType::FilmGrain,
            SurfaceType::SmoothCel,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            SurfaceType::None => i18n::tr("Brak", "None"),
            SurfaceType::Canvas => i18n::tr("Płótno", "Canvas"),
            SurfaceType::WatercolorPaper => i18n::tr("Papier akwarelowy", "Watercolour paper"),
            SurfaceType::ComicHalftone => i18n::tr("Raster komiksowy", "Comic halftone"),
            SurfaceType::FilmGrain => i18n::tr("Ziarno filmowe", "Film grain"),
            SurfaceType::SmoothCel => i18n::tr("Gładka celuloza", "Smooth cel"),
        }
    }
}

impl Default for SurfaceType {
    fn default() -> Self {
        SurfaceType::Canvas
    }
}

/// Complete style description, schema v2. All fields are mandatory in the
/// interchange format; `#[serde(default)]` additionally allows partial JSON
/// documents to be imported by filling the missing values with defaults.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct PaintStyle {
    pub name: String,
    pub category: String,
    pub era_or_movement: String,
    pub description: String,

    // 1. Colour and light (pre-processing)
    pub contrast: f32,
    pub saturation: f32,
    pub posterize_levels: u8,
    pub shadow_tint: [u8; 3],
    pub highlight_tint: [u8; 3],
    /// Global colour cast (e.g. giallo red, cyberpunk violet). Strength 0
    /// disables it, so older presets keep their exact look.
    pub tint_color: [u8; 3],
    pub tint_strength: f32,
    /// Optional limited palette. Pixels are pulled toward the nearest swatch;
    /// this is what gives Seurat's dots, Matisse's flats and Munch's acid
    /// contrasts their own temperament. Empty = use the photo's colours.
    pub palette: Vec<[u8; 3]>,
    pub palette_strength: f32,

    // 2. Brush mechanics
    pub brush_shape: BrushShape,
    pub min_brush_size: f32,
    pub max_brush_size: f32,
    pub stroke_length: f32,
    pub curvature: f32,
    pub flow_alignment: f32,
    pub opacity: f32,
    pub wet_mix: f32,

    // 3. Variations
    pub color_jitter_hue: f32,
    pub color_jitter_val: f32,

    // 4. Ink and contour
    pub ink_edges: bool,
    pub ink_threshold: f32,
    pub ink_thickness: f32,
    pub ink_color: [u8; 3],

    // 5. Surface and finish
    pub impasto_strength: f32,
    pub canvas_texture: SurfaceType,
    pub texture_strength: f32,

    // 6. Film emulation (0 disables, so painting presets are unaffected)
    /// Warm bloom around clipped highlights, like light scattering in film.
    pub halation: f32,
    /// Monochrome film grain amount.
    pub grain: f32,
    /// Radial darkening of the frame corners.
    pub vignette: f32,
    /// Vertical emulsion scratches and dust specks.
    pub scratches: f32,
    /// Square block size for pixel-art styles. Zero disables the pass, so
    /// painting presets and older JSON files are unaffected.
    pub pixel_size: u32,
}

impl Default for PaintStyle {
    fn default() -> Self {
        preset_realizm()
    }
}

impl PaintStyle {
    /// Clamp every field into the documented range and repair inconsistent
    /// values. Called after loading and after GUI editing.
    pub fn clamp_all(&mut self) {
        self.name = self.name.trim().to_string();
        if self.name.is_empty() {
            self.name = i18n::tr("Nowy styl", "New style").to_string();
        }
        if !CATEGORIES.contains(&self.category.as_str()) {
            self.category = "Własne".to_string();
        }
        self.contrast = self.contrast.clamp(-1.0, 1.0);
        self.saturation = self.saturation.clamp(0.0, 2.0);
        if self.posterize_levels == 1 {
            self.posterize_levels = 0;
        }
        self.posterize_levels = self.posterize_levels.min(16);

        self.min_brush_size = self.min_brush_size.clamp(0.5, 200.0);
        self.max_brush_size = self.max_brush_size.clamp(self.min_brush_size, 240.0);
        self.stroke_length = self.stroke_length.clamp(2.0, 300.0);
        self.curvature = self.curvature.clamp(0.0, 1.0);
        self.flow_alignment = self.flow_alignment.clamp(0.0, 1.0);
        self.opacity = self.opacity.clamp(0.05, 1.0);
        self.wet_mix = self.wet_mix.clamp(0.0, 1.0);
        self.color_jitter_hue = self.color_jitter_hue.clamp(0.0, 0.5);
        self.color_jitter_val = self.color_jitter_val.clamp(0.0, 0.5);
        self.ink_threshold = self.ink_threshold.clamp(0.02, 1.0);
        self.ink_thickness = self.ink_thickness.clamp(0.5, 12.0);
        self.impasto_strength = self.impasto_strength.clamp(0.0, 1.0);
        self.texture_strength = self.texture_strength.clamp(0.0, 1.0);
        self.tint_strength = self.tint_strength.clamp(0.0, 1.0);
        self.palette.truncate(12);
        self.palette_strength = self.palette_strength.clamp(0.0, 1.0);
        if self.palette.is_empty() {
            self.palette_strength = 0.0;
        }
        self.halation = self.halation.clamp(0.0, 1.0);
        self.grain = self.grain.clamp(0.0, 1.0);
        self.vignette = self.vignette.clamp(0.0, 1.0);
        self.scratches = self.scratches.clamp(0.0, 1.0);
        self.pixel_size = self.pixel_size.min(24);
    }

    /// Filesystem-safe slug derived from the (possibly Polish) name.
    pub fn slug(&self) -> String {
        let mut out = String::new();
        for ch in self.name.chars() {
            let mapped = match ch {
                'ą' | 'Ą' | 'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'Á' | 'À' | 'Â' | 'Ä' | 'Ã'
                | 'Å' => 'a',
                'ć' | 'Ć' | 'ç' | 'Ç' => 'c',
                'ę' | 'Ę' | 'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
                'ł' | 'Ł' => 'l',
                'ń' | 'Ń' | 'ñ' | 'Ñ' => 'n',
                'ó' | 'Ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'Ò' | 'Ô' | 'Ö' | 'Õ' | 'Ø' => {
                    'o'
                }
                'ś' | 'Ś' => 's',
                'ź' | 'Ź' | 'ż' | 'Ż' => 'z',
                'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
                'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
                other => other,
            };
            if mapped.is_ascii_alphanumeric() {
                out.push(mapped.to_ascii_lowercase());
            } else if mapped == ' ' || mapped == '-' || mapped == '_' {
                if !out.ends_with('_') {
                    out.push('_');
                }
            }
        }
        let trimmed = out.trim_matches('_').to_string();
        if trimmed.is_empty() {
            "styl".to_string()
        } else {
            trimmed
        }
    }
}
