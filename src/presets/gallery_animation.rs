//! Animation styles: classic cel animation, 90s anime, flat TV cartoon, soft CG
//! and the mid-century modern look, each with its own studio palette.

use super::builder::{stock, style, with_palette};
use super::schema::{BrushShape, PaintStyle, SurfaceType};

pub(super) fn preset_classic_cel() -> PaintStyle {
    let mut style = style(
        "Klasyczna animacja celuloidowa",
        "Animacja",
        "1937–1959",
        "Ciepłe, czyste plamy, miękki kontur i bajkowa jasność ręcznie malowanej celulozy.",
        (0.10, 1.30, 6, [40, 50, 90], [255, 245, 220]),
        (
            BrushShape::RoundSoft,
            2.0,
            14.0,
            16.0,
            0.35,
            0.55,
            0.95,
            0.10,
        ),
        (0.02, 0.05),
        (true, 0.55, 2.0, [30, 25, 30]),
        (0.0, SurfaceType::SmoothCel, 0.15),
    );
    style.tint_color = [255, 220, 180];
    style.tint_strength = 0.06;
    with_palette(
        style,
        &[
            [196, 60, 52],
            [52, 112, 176],
            [240, 196, 92],
            [244, 226, 202],
            [58, 48, 70],
        ],
        0.35,
    )
}

pub(super) fn preset_anime_90s() -> PaintStyle {
    with_palette(
        style(
            "Anime lat 90.",
            "Animacja",
            "Japonia, 1990–1999",
            "Płaskie cienie, czytelny kontur i nasycone barwy klasycznej serii animowanej.",
            (0.15, 1.35, 5, [35, 35, 80], [255, 248, 225]),
            (
                BrushShape::BristleFlat,
                2.5,
                16.0,
                15.0,
                0.30,
                0.65,
                1.0,
                0.0,
            ),
            (0.02, 0.05),
            (true, 0.52, 2.4, [20, 20, 28]),
            (0.0, SurfaceType::SmoothCel, 0.10),
        ),
        &[
            [232, 120, 150],
            [92, 128, 196],
            [244, 214, 160],
            [90, 70, 120],
            [240, 238, 232],
        ],
        0.35,
    )
}

pub(super) fn preset_cartoon_flat() -> PaintStyle {
    with_palette(
        style(
            "Flat TV / animacja telewizyjna",
            "Animacja",
            "od lat 90.",
            "Odważne, płaskie kolory, gruby kontur i maksymalna czytelność telewizyjnej kreskówki.",
            (0.20, 1.60, 4, [35, 30, 70], [255, 250, 225]),
            (
                BrushShape::BristleFlat,
                4.0,
                24.0,
                18.0,
                0.25,
                0.60,
                1.0,
                0.0,
            ),
            (0.02, 0.04),
            (true, 0.46, 3.2, [15, 15, 20]),
            (0.0, SurfaceType::SmoothCel, 0.08),
        ),
        &[
            [238, 72, 58],
            [44, 120, 202],
            [246, 196, 48],
            [64, 178, 120],
            [246, 240, 228],
            [34, 32, 40],
        ],
        0.55,
    )
}

pub(super) fn preset_soft_cg() -> PaintStyle {
    let mut style = style(
        "Miękkie 3D / animacja studyjna",
        "Animacja",
        "od lat 90.",
        "Ciepłe, miękkie światło, gładkie przejścia i detal, który pozostaje przyjazny i trójwymiarowy.",
        (0.05, 1.20, 0, [50, 55, 90], [255, 240, 220]),
        (BrushShape::RoundSoft, 1.5, 11.0, 12.0, 0.45, 0.70, 0.85, 0.25),
        (0.015, 0.04),
        (false, 0.45, 1.0, [30, 28, 30]),
        (0.05, SurfaceType::SmoothCel, 0.10),
    );
    style.tint_color = [255, 220, 190];
    style.tint_strength = 0.06;
    with_palette(
        style,
        &[
            [240, 190, 120],
            [96, 148, 180],
            [220, 120, 100],
            [246, 232, 206],
            [80, 80, 96],
        ],
        0.30,
    )
}

pub(super) fn preset_midcentury() -> PaintStyle {
    let mut style = style(
        "Mid-century modern / animacja",
        "Animacja",
        "USA, lata 50.",
        "Uproszczone, geometryczne formy, ograniczona paleta i ekspresyjna, nowoczesna kreska.",
        (0.18, 1.30, 4, [40, 60, 90], [255, 240, 210]),
        (
            BrushShape::BristleFlat,
            3.0,
            20.0,
            20.0,
            0.55,
            0.40,
            0.95,
            0.10,
        ),
        (0.04, 0.08),
        (true, 0.58, 1.6, [30, 30, 40]),
        (0.0, SurfaceType::WatercolorPaper, 0.30),
    );
    style.tint_color = [255, 220, 170];
    style.tint_strength = 0.08;
    with_palette(
        style,
        &[
            [212, 72, 58],
            [70, 120, 150],
            [236, 196, 84],
            [236, 228, 206],
            [44, 44, 52],
        ],
        0.55,
    )
}

pub(super) fn preset_stop_motion() -> PaintStyle {
    let mut style = style(
        "Animacja plastelinowa / stop-motion",
        "Animacja",
        "od lat 20. XX w.",
        "Namacalna materia gliny i papieru: zaokrąglone formy, odciski palców, ciepłe światło studyjne i lekka, ręczna nieregularność.",
        (0.12, 1.15, 0, [46, 36, 30], [255, 238, 206]),
        (
            BrushShape::RoundSoft,
            2.8,
            18.0,
            18.0,
            0.55,
            0.40,
            0.96,
            0.20,
        ),
        (0.08, 0.12),
        (false, 0.45, 1.0, [38, 30, 24]),
        (0.50, SurfaceType::Canvas, 0.36),
    );
    style.tint_color = [255, 214, 164];
    style.tint_strength = 0.08;
    let style = with_palette(
        style,
        &[
            [48, 36, 28],
            [120, 78, 52],
            [196, 140, 84],
            [236, 196, 140],
            [246, 232, 204],
            [104, 120, 92],
        ],
        0.35,
    );
    stock(style, 0.05, 0.10, 0.16, 0.0)
}

pub(super) fn preset_pixel_art() -> PaintStyle {
    let mut style = style(
        "Pixel art 16-bit",
        "Animacja",
        "gry, lata 80.–90.",
        "Obraz rozbity na widoczne, kwadratowe piksele: ograniczona paleta, ostre schodkowe przejścia i zero gradientów — kadr jak z konsoli 16-bitowej.",
        (0.18, 1.30, 6, [20, 24, 48], [255, 246, 220]),
        (BrushShape::RoundSoft, 2.0, 10.0, 8.0, 0.10, 0.60, 1.0, 0.0),
        (0.0, 0.02),
        (false, 0.45, 1.0, [20, 20, 24]),
        (0.0, SurfaceType::None, 0.0),
    );
    style.pixel_size = 8;
    with_palette(
        style,
        &[
            [20, 28, 52],
            [44, 60, 96],
            [76, 104, 140],
            [120, 152, 176],
            [168, 196, 200],
            [224, 228, 200],
            [248, 244, 214],
            [196, 148, 92],
            [148, 96, 64],
            [96, 64, 52],
            [64, 120, 72],
            [212, 96, 72],
        ],
        0.50,
    )
}
