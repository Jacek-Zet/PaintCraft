//! Film styles: photographic emulation rather than oil painting. Small brushes
//! keep detail readable; light, palette, grain, halation and print damage do
//! the medium-specific work. Includes German Expressionism (Caligari,
//! Metropolis) and early trick film-style hand-tinted stage illusion.

use super::builder::{stock, style, with_palette};
use super::schema::{BrushShape, PaintStyle, SurfaceType};

pub(super) fn preset_three_strip() -> PaintStyle {
    let mut style = style(
        "Trójpasmowy kolor / klasyczne Hollywood",
        "Kino",
        "Hollywood, 1939–1955",
        "Nasycone, niemal kolorowane barwy, ciepłe światło i miękka, studyjna elegancja trójpasmowego koloru.",
        (0.08, 1.55, 0, [30, 50, 80], [255, 238, 205]),
        (BrushShape::RoundSoft, 1.0, 4.0, 7.0, 0.25, 0.82, 0.95, 0.08),
        (0.02, 0.03),
        (false, 0.45, 1.0, [30, 28, 30]),
        (0.0, SurfaceType::None, 0.0),
    );
    style.tint_color = [255, 205, 160];
    style.tint_strength = 0.06;
    let style = with_palette(
        style,
        &[
            [190, 48, 38],
            [24, 110, 112],
            [232, 176, 72],
            [244, 224, 188],
            [60, 38, 70],
            [96, 150, 178],
        ],
        0.50,
    );
    stock(style, 0.18, 0.22, 0.22, 0.05)
}

pub(super) fn preset_western() -> PaintStyle {
    let mut style = style(
        "Western / sepia",
        "Kino",
        "lata 50.–60.",
        "Wypalona sepia, kurz i twarde słońce — kadr jak z klasycznego westernu.",
        (0.28, 0.35, 0, [38, 26, 16], [246, 222, 178]),
        (BrushShape::DryBrush, 1.2, 5.0, 9.0, 0.20, 0.78, 0.94, 0.10),
        (0.02, 0.06),
        (false, 0.45, 1.0, [30, 24, 18]),
        (0.0, SurfaceType::None, 0.0),
    );
    style.tint_color = [206, 160, 96];
    style.tint_strength = 0.16;
    let style = with_palette(
        style,
        &[
            [42, 32, 22],
            [110, 82, 54],
            [176, 140, 96],
            [224, 198, 156],
            [236, 224, 196],
        ],
        0.62,
    );
    stock(style, 0.05, 0.34, 0.42, 0.22)
}

pub(super) fn preset_cyberpunk() -> PaintStyle {
    let style = style(
        "Cyberpunk neon",
        "Kino",
        "1982–",
        "Fioletowe cienie, turkusowe światła i gęsta miejska atmosfera nocnego neonowego miasta.",
        (0.30, 1.65, 0, [14, 8, 40], [110, 248, 232]),
        (BrushShape::RoundSoft, 1.0, 3.8, 6.0, 0.20, 0.86, 0.96, 0.06),
        (0.05, 0.08),
        (false, 0.45, 1.0, [20, 18, 30]),
        (0.0, SurfaceType::None, 0.0),
    );
    let style = with_palette(
        style,
        &[
            [14, 10, 32],
            [52, 20, 96],
            [16, 196, 210],
            [236, 44, 148],
            [240, 220, 120],
        ],
        0.58,
    );
    let mut style = style;
    style.tint_color = [34, 16, 88];
    style.tint_strength = 0.18;
    stock(style, 0.42, 0.22, 0.38, 0.04)
}

pub(super) fn preset_symmetric_pastel() -> PaintStyle {
    let mut style = style(
        "Symetryczny pastel / kino autorskie",
        "Kino",
        "od lat 90.",
        "Pastelowe, starannie dobrane barwy i miękkie światło — symetryczny, teatralny kadr.",
        (0.05, 1.12, 0, [80, 92, 120], [255, 230, 214]),
        (BrushShape::RoundSoft, 1.0, 3.2, 6.0, 0.15, 0.85, 0.96, 0.05),
        (0.01, 0.02),
        (false, 0.45, 1.0, [30, 28, 32]),
        (0.0, SurfaceType::None, 0.0),
    );
    style.tint_color = [255, 206, 200];
    style.tint_strength = 0.08;
    let style = with_palette(
        style,
        &[
            [214, 150, 146],
            [214, 176, 104],
            [110, 146, 132],
            [122, 150, 182],
            [238, 226, 206],
            [52, 50, 58],
        ],
        0.50,
    );
    stock(style, 0.06, 0.12, 0.12, 0.0)
}

pub(super) fn preset_silent_film() -> PaintStyle {
    let mut style = style(
        "Kino nieme",
        "Kino",
        "1895–1929",
        "Ciepła sepia, silne światłocienie, ziarno i rysy taśmy — niemy kadr sprzed stu lat.",
        (0.34, 0.0, 0, [22, 18, 14], [238, 224, 192]),
        (BrushShape::DryBrush, 1.2, 4.5, 8.0, 0.20, 0.80, 0.95, 0.08),
        (0.0, 0.04),
        (false, 0.45, 1.0, [20, 18, 14]),
        (0.0, SurfaceType::None, 0.0),
    );
    style.tint_color = [204, 172, 124];
    style.tint_strength = 0.14;
    let style = with_palette(
        style,
        &[[26, 22, 18], [92, 80, 64], [164, 144, 112], [222, 206, 178]],
        0.60,
    );
    stock(style, 0.07, 0.46, 0.50, 0.38)
}

pub(super) fn preset_giallo() -> PaintStyle {
    let mut style = style(
        "Giallo",
        "Kino",
        "Włochy, lata 70.",
        "Krwawe czerwienie, głębokie cienie i nerwowa faktura włoskiego thrillera.",
        (0.38, 1.55, 0, [30, 0, 16], [255, 224, 205]),
        (BrushShape::RoundSoft, 1.0, 4.0, 7.0, 0.20, 0.82, 0.95, 0.10),
        (0.04, 0.06),
        (false, 0.45, 1.0, [22, 12, 14]),
        (0.0, SurfaceType::None, 0.0),
    );
    style.tint_color = [178, 16, 40];
    style.tint_strength = 0.20;
    let style = with_palette(
        style,
        &[
            [14, 10, 12],
            [126, 16, 32],
            [212, 38, 48],
            [36, 92, 96],
            [232, 220, 200],
        ],
        0.50,
    );
    stock(style, 0.14, 0.30, 0.34, 0.10)
}

pub(super) fn preset_caligari() -> PaintStyle {
    let mut style = style(
        "Gabinet dr Caligari",
        "Kino",
        "Niemcy, 1920",
        "Niemiecki ekspresjonizm: ostre, nienaturalne światłocienie, zimne zielenie i koślawa geometria malowanych dekoracji.",
        (0.58, 0.65, 0, [10, 22, 20], [236, 232, 208]),
        (BrushShape::PaletteKnife, 2.0, 7.0, 16.0, 0.45, 0.66, 0.95, 0.20),
        (0.05, 0.08),
        (true, 0.45, 1.8, [12, 16, 14]),
        (0.20, SurfaceType::Canvas, 0.12),
    );
    style.tint_color = [88, 112, 94];
    style.tint_strength = 0.10;
    let style = with_palette(
        style,
        &[
            [8, 12, 10],
            [30, 52, 42],
            [74, 96, 72],
            [160, 164, 128],
            [214, 206, 176],
            [122, 34, 28],
        ],
        0.60,
    );
    stock(style, 0.03, 0.24, 0.46, 0.12)
}

pub(super) fn preset_metropolis() -> PaintStyle {
    let style = style(
        "Metropolis",
        "Kino",
        "Niemcy, 1927",
        "Stalowe, niemal monochromatyczne miasto maszyn: twardy kontrast, srebrne światła i ciepłe akcenty sodu w geometrycznym kadrze.",
        (0.50, 0.28, 0, [8, 12, 18], [238, 242, 248]),
        (BrushShape::BristleFlat, 1.0, 4.0, 9.0, 0.15, 0.90, 0.97, 0.05),
        (0.01, 0.02),
        (false, 0.45, 1.0, [18, 20, 24]),
        (0.0, SurfaceType::None, 0.0),
    );
    let mut style = with_palette(
        style,
        &[
            [6, 8, 12],
            [34, 44, 58],
            [92, 108, 126],
            [168, 184, 200],
            [232, 238, 242],
            [214, 150, 64],
        ],
        0.55,
    );
    style.tint_color = [168, 192, 212];
    style.tint_strength = 0.10;
    stock(style, 0.14, 0.24, 0.32, 0.08)
}

pub(super) fn preset_early_trick() -> PaintStyle {
    let mut style = style(
        "Wczesne kino trikowe / teatr iluzji",
        "Kino",
        "Francja, 1896–1912",
        "Ręcznie kolorowana, teatralna scena: pastelowe plamy, ciepłe światło ramp i czarująca naiwność wczesnego kina trikowego.",
        (0.08, 1.20, 0, [60, 46, 80], [255, 238, 204]),
        (BrushShape::RoundSoft, 1.2, 5.0, 10.0, 0.35, 0.66, 0.92, 0.12),
        (0.03, 0.05),
        (false, 0.45, 1.0, [30, 24, 26]),
        (0.0, SurfaceType::None, 0.0),
    );
    style.tint_color = [255, 214, 170];
    style.tint_strength = 0.12;
    let style = with_palette(
        style,
        &[
            [214, 144, 148],
            [96, 148, 146],
            [232, 200, 124],
            [168, 148, 190],
            [244, 228, 196],
        ],
        0.55,
    );
    stock(style, 0.16, 0.26, 0.42, 0.20)
}
