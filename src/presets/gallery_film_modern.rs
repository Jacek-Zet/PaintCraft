//! Contemporary film looks: neon noir, faded 70s/80s stock and a deliberately
//! unstylised documentary realism. All three keep small brushes; the palette,
//! light and film stock do the work.

use super::builder::{stock, style, with_palette};
use super::schema::{BrushShape, PaintStyle, SurfaceType};

pub(super) fn preset_neo_noir() -> PaintStyle {
    let style = style(
        "Neo-noir",
        "Kino",
        "od lat 80.",
        "Cienie klasycznego noir w neonowym mieście: mokra czerń, turkusowe światła i czerwone akcenty naładowane niepokojem.",
        (0.38, 1.10, 0, [6, 10, 22], [226, 238, 255]),
        (BrushShape::DryBrush, 1.2, 4.8, 9.0, 0.20, 0.82, 0.95, 0.08),
        (0.0, 0.04),
        (false, 0.45, 1.0, [10, 12, 20]),
        (0.0, SurfaceType::None, 0.0),
    );
    let style = with_palette(
        style,
        &[
            [4, 6, 14],
            [18, 28, 52],
            [40, 92, 150],
            [12, 180, 190],
            [220, 40, 70],
            [232, 238, 244],
            [120, 60, 140],
        ],
        0.50,
    );
    stock(style, 0.16, 0.30, 0.46, 0.06)
}

pub(super) fn preset_vintage() -> PaintStyle {
    let mut style = style(
        "Vintage / lata 70.–80.",
        "Kino",
        "1970–1989",
        "Wyblakła, ciepła taśma: amberowy odcień, miękkie światła, ziarno i winieta — nostalgiczny kadr z rodzinnego albumu.",
        (0.10, 0.82, 0, [58, 44, 32], [255, 228, 176]),
        (BrushShape::RoundSoft, 1.2, 6.0, 8.0, 0.20, 0.80, 0.92, 0.12),
        (0.01, 0.04),
        (false, 0.45, 1.0, [36, 28, 22]),
        (0.0, SurfaceType::None, 0.0),
    );
    style.tint_color = [236, 178, 108];
    style.tint_strength = 0.16;
    let style = with_palette(
        style,
        &[
            [40, 32, 26],
            [104, 78, 58],
            [168, 132, 96],
            [212, 184, 142],
            [238, 222, 192],
            [150, 150, 130],
        ],
        0.30,
    );
    stock(style, 0.24, 0.46, 0.50, 0.24)
}

pub(super) fn preset_film_realism() -> PaintStyle {
    let style = style(
        "Realizm filmowy",
        "Kino",
        "kino dokumentalne, od lat 50.",
        "Naturalne światło, uczciwy kolor i widoczna faktura skóry — bez upiększeń, filtrów i stylizacji; kamera patrzy, nie poprawia.",
        (0.04, 1.02, 0, [30, 32, 36], [255, 252, 244]),
        (BrushShape::RoundSoft, 0.9, 5.5, 7.0, 0.15, 0.90, 0.96, 0.06),
        (0.005, 0.02),
        (false, 0.45, 1.0, [24, 24, 26]),
        (0.02, SurfaceType::None, 0.0),
    );
    stock(style, 0.04, 0.16, 0.08, 0.0)
}
