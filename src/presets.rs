//! Style presets: schema v2 data model, JSON persistence and built-in styles.
//!
//! The JSON representation is the public interchange format. Enums are written
//! using their variant names (e.g. `"BristleFlat"`), while common snake_case
//! spellings are accepted as aliases on import.

mod builder;
mod builtin;
mod gallery_animation;
mod gallery_comics;
mod gallery_film;
mod gallery_film_modern;
mod gallery_masters;
mod gallery_painting;
mod gallery_painting_tech;
mod io;
mod schema;

pub const PRESETS_DIR: &str = "presets";

#[allow(unused_imports)]
pub use builtin::builtin_styles;
#[allow(unused_imports)]
pub use io::{
    ensure_presets_dir, import_preset_file, load_catalog, load_style_file, presets_dir,
    save_new_preset, save_preset_overwrite, write_style_file,
};
pub use schema::{BrushShape, PaintStyle, SurfaceType, CATEGORIES};
