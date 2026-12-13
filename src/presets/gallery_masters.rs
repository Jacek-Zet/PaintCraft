//! Author presets: Leonardo's sfumato, Vermeer's window light, dreamlike surrealism's dream
//! precision and pop-art Ben-Day's blown-up comic panel.

use super::builder::{style, with_palette};
use super::schema::{BrushShape, PaintStyle, SurfaceType};

pub(super) fn preset_leonardo() -> PaintStyle {
    let mut style = style(
        "Renesans / Leonardo",
        "Malarstwo",
        "Włochy, 1480–1519",
        "Sfumato: dymne przejścia światła i cienia, miękkie kontury, ziemista paleta i anatomiczna precyzja wysokiego renesansu.",
        (0.16, 1.00, 0, [28, 32, 28], [255, 244, 218]),
        (
            BrushShape::RoundSoft,
            2.2,
            16.0,
            24.0,
            0.55,
            0.45,
            0.86,
            0.50,
        ),
        (0.01, 0.03),
        (false, 0.45, 1.0, [30, 26, 20]),
        (0.18, SurfaceType::Canvas, 0.18),
    );
    style.tint_color = [230, 205, 160];
    style.tint_strength = 0.05;
    with_palette(
        style,
        &[
            [18, 18, 16],
            [54, 48, 38],
            [112, 92, 64],
            [168, 138, 96],
            [218, 190, 150],
            [244, 232, 206],
        ],
        0.35,
    )
}

pub(super) fn preset_vermeer() -> PaintStyle {
    let mut style = style(
        "Vermeer / światło okna",
        "Malarstwo",
        "Delft, 1656–1675",
        "Perłowe światło z okna, chłodne cienie, ultramaryna i ochra — kameralna, wyciszona scena holenderskiego wnętrza.",
        (0.10, 1.05, 0, [36, 52, 78], [255, 250, 232]),
        (
            BrushShape::RoundSoft,
            2.2,
            16.0,
            26.0,
            0.50,
            0.45,
            0.87,
            0.46,
        ),
        (0.01, 0.03),
        (false, 0.45, 1.0, [30, 30, 34]),
        (0.14, SurfaceType::Canvas, 0.20),
    );
    style.tint_color = [225, 235, 240];
    style.tint_strength = 0.04;
    with_palette(
        style,
        &[
            [20, 30, 54],
            [46, 86, 132],
            [146, 122, 96],
            [196, 164, 92],
            [238, 226, 198],
            [250, 248, 238],
        ],
        0.38,
    )
}

pub(super) fn preset_dream_precision() -> PaintStyle {
    let mut style = style(
        "Surrealizm / senna precyzja",
        "Malarstwo",
        "Hiszpania / Paryż, 1929–1950",
        "Fotograficzna precyzja w nierealnym pejzażu: turkusowe niebo, piasek, wydłużone cienie i dziwnie spokojna, senna logika.",
        (0.30, 1.28, 0, [20, 32, 56], [255, 246, 214]),
        (BrushShape::RoundSoft, 1.2, 8.0, 12.0, 0.18, 0.88, 0.94, 0.10),
        (0.01, 0.02),
        (false, 0.45, 1.0, [30, 30, 34]),
        (0.06, SurfaceType::Canvas, 0.12),
    );
    style.tint_color = [190, 225, 235];
    style.tint_strength = 0.05;
    with_palette(
        style,
        &[
            [16, 36, 64],
            [52, 132, 156],
            [86, 66, 58],
            [180, 96, 64],
            [222, 196, 120],
            [238, 232, 214],
        ],
        0.42,
    )
}

pub(super) fn preset_pop_art() -> PaintStyle {
    with_palette(
        style(
            "Pop-art / Ben-Day",
            "Malarstwo",
            "USA, 1961–1966",
            "Powiększony kadr komiksu: Ben-Day dots, płaskie barwy podstawowe, ciężki czarny kontur i masowa, sitodrukowa energia.",
            (0.25, 1.85, 4, [20, 20, 60], [255, 250, 230]),
            (BrushShape::HalftoneDot, 1.2, 6.0, 5.0, 0.10, 0.30, 0.95, 0.02),
            (0.02, 0.03),
            (true, 0.45, 3.6, [12, 12, 16]),
            (0.0, SurfaceType::ComicHalftone, 0.55),
        ),
        &[
            [230, 54, 44],
            [246, 206, 58],
            [34, 92, 180],
            [240, 150, 170],
            [244, 240, 228],
            [14, 14, 18],
        ],
        0.65,
    )
}
