//! Minimal two-language layer.
//!
//! The language is a process-wide setting so background batch/video workers
//! and error messages use the same language as the visible UI.

mod presets_en;

use crate::presets::PaintStyle;
use std::borrow::Cow;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Pl,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Pl => "pl",
            Lang::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "pl" | "pol" | "polish" | "polski" => Some(Lang::Pl),
            "en" | "eng" | "english" => Some(Lang::En),
            _ => None,
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn lang() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::En,
        _ => Lang::Pl,
    }
}

pub fn set_lang(lang: Lang) {
    CURRENT.store(
        match lang {
            Lang::Pl => 0,
            Lang::En => 1,
        },
        Ordering::Relaxed,
    );
}

/// Best-effort system language detection. Windows uses the user UI language;
/// Unix-like systems fall back to the usual `LANG` variables.
pub fn detect() -> Lang {
    if system_is_polish() {
        Lang::Pl
    } else {
        Lang::En
    }
}

#[cfg(windows)]
fn system_is_polish() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // The low 10 bits are the primary language identifier; 0x15 is Polish.
    unsafe { (GetUserDefaultUILanguage() & 0x03ff) == 0x0015 }
}

#[cfg(not(windows))]
fn system_is_polish() -> bool {
    ["LANG", "LC_ALL", "LC_MESSAGES"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .any(|value| value.to_ascii_lowercase().starts_with("pl"))
}

pub fn tr(pl: &'static str, en: &'static str) -> &'static str {
    match lang() {
        Lang::Pl => pl,
        Lang::En => en,
    }
}

pub fn trf(pl: impl FnOnce() -> String, en: impl FnOnce() -> String) -> String {
    match lang() {
        Lang::Pl => pl(),
        Lang::En => en(),
    }
}

pub fn category_label(category: &str) -> Cow<'_, str> {
    if lang() == Lang::Pl {
        return Cow::Borrowed(category);
    }
    match category {
        "Malarstwo" => Cow::Borrowed("Painting"),
        "Komiks" => Cow::Borrowed("Comics"),
        "Animacja" => Cow::Borrowed("Animation"),
        "Kino" => Cow::Borrowed("Cinema"),
        "Własne" => Cow::Borrowed("Custom"),
        other => Cow::Borrowed(other),
    }
}

/// Curated English metadata for one built-in preset.
pub struct PresetText {
    pub name: &'static str,
    pub era: &'static str,
    pub description: &'static str,
}

pub struct PresetView<'a> {
    pub name: Cow<'a, str>,
    pub category: Cow<'a, str>,
    pub era: Cow<'a, str>,
    pub description: Cow<'a, str>,
}

/// Display text for a preset. Polish presets keep their authored metadata;
/// English uses the curated map and falls back to the original for user files.
pub fn preset(style: &PaintStyle) -> PresetView<'_> {
    if lang() == Lang::En {
        if let Some(text) = presets_en::lookup(&style.name) {
            return PresetView {
                name: Cow::Borrowed(text.name),
                category: category_label(&style.category),
                era: Cow::Borrowed(text.era),
                description: Cow::Borrowed(text.description),
            };
        }
    }
    PresetView {
        name: Cow::Borrowed(&style.name),
        category: category_label(&style.category),
        era: Cow::Borrowed(&style.era_or_movement),
        description: Cow::Borrowed(&style.description),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_round_trip() {
        let old = lang();
        set_lang(Lang::En);
        assert_eq!(lang(), Lang::En);
        assert_eq!(tr("Tak", "Yes"), "Yes");
        set_lang(Lang::Pl);
        assert_eq!(lang(), Lang::Pl);
        assert_eq!(tr("Tak", "Yes"), "Tak");
        set_lang(old);
    }

    #[test]
    fn detects_codes() {
        assert_eq!(Lang::from_code("PL"), Some(Lang::Pl));
        assert_eq!(Lang::from_code("en-US"), None);
        assert_eq!(Lang::from_code("english"), Some(Lang::En));
    }
}
