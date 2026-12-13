//! Small persisted user preferences (currently only the interface language).

use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Default)]
pub struct Settings {
    pub lang: Option<Lang>,
}

#[derive(Default, Serialize, Deserialize)]
struct Raw {
    lang: Option<String>,
}

fn settings_path() -> PathBuf {
    if let Some(dir) = std::env::var_os("APPDATA") {
        return PathBuf::from(dir).join("PaintCraft").join("settings.json");
    }
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        return PathBuf::from(home)
            .join(".config")
            .join("paintcraft")
            .join("settings.json");
    }
    PathBuf::from("paintcraft_settings.json")
}

pub fn load() -> Settings {
    let Ok(text) = std::fs::read_to_string(settings_path()) else {
        return Settings::default();
    };
    let raw: Raw = serde_json::from_str(&text).unwrap_or_default();
    Settings {
        lang: raw.lang.as_deref().and_then(Lang::from_code),
    }
}

pub fn save(settings: &Settings) {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let raw = Raw {
        lang: settings.lang.map(|lang| lang.code().to_string()),
    };
    if let Ok(text) = serde_json::to_string_pretty(&raw) {
        let _ = std::fs::write(path, text);
    }
}
