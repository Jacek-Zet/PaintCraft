//! Preset persistence: folder seeding, JSON read/write, import and catalogue
//! scanning.

use super::builtin::builtin_styles;
use super::schema::{PaintStyle, CATEGORIES};
use super::PRESETS_DIR;
use crate::i18n;
use std::fs;
use std::path::{Path, PathBuf};

/// Bumped whenever the shipped catalogue grows. On the first launch after an
/// update, missing built-in JSON files are seeded without touching styles the
/// user already edited or deleted afterwards.
const CATALOG_VERSION: u32 = 6;

fn catalog_version_path(dir: &Path) -> PathBuf {
    dir.join(".catalog_version")
}

fn catalog_version(dir: &Path) -> u32 {
    fs::read_to_string(catalog_version_path(dir))
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

pub fn presets_dir() -> PathBuf {
    PathBuf::from(PRESETS_DIR)
}

fn json_file_count(dir: &Path) -> usize {
    match fs::read_dir(dir) {
        Ok(entries) => entries
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .map(|x| x.eq_ignore_ascii_case("json"))
                    .unwrap_or(false)
            })
            .count(),
        Err(_) => 0,
    }
}

/// Create `./presets/` and seed the built-in catalogue. A fresh folder receives
/// every style; an older installation only receives styles that were added
/// since its recorded catalogue version, and only when the JSON is still
/// missing (so user deletions are respected).
pub fn ensure_presets_dir() -> Result<(), String> {
    let dir = presets_dir();
    fs::create_dir_all(&dir).map_err(|e| {
        i18n::trf(
            || format!("Nie można utworzyć folderu presetów: {e}"),
            || format!("Cannot create the presets folder: {e}"),
        )
    })?;
    let fresh = json_file_count(&dir) == 0;
    if fresh || catalog_version(&dir) < CATALOG_VERSION {
        for style in builtin_styles() {
            let path = dir.join(format!("{}.json", style.slug()));
            if fresh || !path.exists() {
                write_style_file(&style, &path)?;
            }
        }
        let _ = fs::write(catalog_version_path(&dir), CATALOG_VERSION.to_string());
    }
    Ok(())
}

pub fn write_style_file(style: &PaintStyle, path: &Path) -> Result<(), String> {
    let mut clean = style.clone();
    clean.clamp_all();
    let json = serde_json::to_string_pretty(&clean).map_err(|e| {
        i18n::trf(
            || format!("Błąd serializacji presetu: {e}"),
            || format!("Preset serialisation error: {e}"),
        )
    })?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            i18n::trf(
                || format!("Błąd tworzenia folderu: {e}"),
                || format!("Folder creation error: {e}"),
            )
        })?;
    }
    fs::write(path, json).map_err(|e| {
        i18n::trf(
            || format!("Błąd zapisu {}: {e}", path.display()),
            || format!("Error saving {}: {e}", path.display()),
        )
    })
}

fn unique_path(dir: &Path, base: &str) -> PathBuf {
    let mut path = dir.join(format!("{base}.json"));
    let mut counter = 2;
    while path.exists() {
        path = dir.join(format!("{base}_{counter}.json"));
        counter += 1;
    }
    path
}

/// Overwrite the preset file belonging to the style's current slug. This is the
/// "save changes" path used after live slider edits; new presets still go
/// through [`save_new_preset`].
pub fn save_preset_overwrite(style: &PaintStyle) -> Result<PathBuf, String> {
    ensure_presets_dir()?;
    let mut clean = style.clone();
    clean.clamp_all();
    let path = presets_dir().join(format!("{}.json", clean.slug()));
    write_style_file(&clean, &path)?;
    Ok(path)
}

/// Save the style as a new JSON file (never overwrites an existing preset).
pub fn save_new_preset(style: &PaintStyle) -> Result<PathBuf, String> {
    ensure_presets_dir()?;
    let mut clean = style.clone();
    clean.clamp_all();
    let path = unique_path(&presets_dir(), &clean.slug());
    write_style_file(&clean, &path)?;
    Ok(path)
}

fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

pub fn load_style_file(path: &Path) -> Result<PaintStyle, String> {
    let text = fs::read_to_string(path).map_err(|e| {
        i18n::trf(
            || format!("Nie można odczytać {}: {e}", path.display()),
            || format!("Cannot read {}: {e}", path.display()),
        )
    })?;
    let mut style: PaintStyle = serde_json::from_str(strip_bom(&text)).map_err(|e| {
        i18n::trf(
            || format!("Niepoprawny JSON w {}: {e}", path.display()),
            || format!("Invalid JSON in {}: {e}", path.display()),
        )
    })?;
    style.clamp_all();
    Ok(style)
}

/// Import an external JSON preset and copy it into `./presets/`.
pub fn import_preset_file(path: &Path) -> Result<(PaintStyle, PathBuf), String> {
    let style = load_style_file(path)?;
    let saved = save_new_preset(&style)?;
    Ok((style, saved))
}

/// Load every valid JSON preset. Invalid files are reported but do not abort
/// the scan. The result is sorted by category, then by name.
pub fn load_catalog() -> (Vec<PaintStyle>, Vec<String>) {
    let mut errors = Vec::new();
    if let Err(e) = ensure_presets_dir() {
        return (builtin_styles(), vec![e]);
    }
    let dir = presets_dir();
    let mut styles = Vec::new();
    match fs::read_dir(&dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path
                    .extension()
                    .map(|x| x.eq_ignore_ascii_case("json"))
                    .unwrap_or(false)
                {
                    continue;
                }
                match load_style_file(&path) {
                    Ok(s) => styles.push(s),
                    Err(e) => errors.push(e),
                }
            }
        }
        Err(e) => errors.push(i18n::trf(
            || format!("Nie można odczytać folderu presetów: {e}"),
            || format!("Cannot read the presets folder: {e}"),
        )),
    }
    if styles.is_empty() {
        styles = builtin_styles();
    }
    let rank = |category: &str| {
        CATEGORIES
            .iter()
            .position(|known| known == &category)
            .unwrap_or(CATEGORIES.len())
    };
    styles.sort_by(|a, b| {
        rank(&a.category)
            .cmp(&rank(&b.category))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    (styles, errors)
}
