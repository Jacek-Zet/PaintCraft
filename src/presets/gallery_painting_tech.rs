//! Painting techniques rather than movements: watercolour washes, opaque
//! gouache and loaded oil paint. Each one changes how the medium behaves, not
//! just its colour grade.

use super::builder::{style, with_palette};
use super::schema::{BrushShape, PaintStyle, SurfaceType};

pub(super) fn preset_akwarela() -> PaintStyle {
    let mut style = style(
        "Akwarela",
        "Malarstwo",
        "technika, XVIII–XIX w.",
        "Półprzezroczyste plamy koloru rozlewające się na mokrym papierze: jasne prześwity, miękkie krawędzie i widoczna faktura arkusza.",
        (0.04, 1.18, 0, [92, 110, 132], [255, 252, 240]),
        (
            BrushShape::WatercolorBlot,
            3.5,
            24.0,
            28.0,
            0.50,
            0.35,
            0.56,
            0.64,
        ),
        (0.04, 0.08),
        (false, 0.45, 1.0, [60, 70, 90]),
        (0.0, SurfaceType::WatercolorPaper, 0.46),
    );
    style.tint_color = [220, 236, 246];
    style.tint_strength = 0.05;
    with_palette(
        style,
        &[
            [246, 244, 230],
            [176, 198, 214],
            [128, 158, 176],
            [206, 186, 158],
            [170, 136, 120],
            [118, 142, 110],
        ],
        0.42,
    )
}

pub(super) fn preset_gwasz() -> PaintStyle {
    with_palette(
        style(
            "Gwasz",
            "Malarstwo",
            "technika, pocz. XX w.",
            "Kryjące, matowe plamy kładzione na papierze: mocniejsze niż akwarela, bardziej płaskie niż olej, z ręcznie malowanym konturem.",
            (0.10, 1.18, 5, [50, 60, 90], [255, 246, 225]),
            (BrushShape::BristleFlat, 4.0, 24.0, 20.0, 0.25, 0.45, 1.0, 0.04),
            (0.02, 0.04),
            (false, 0.45, 1.0, [40, 36, 38]),
            (0.03, SurfaceType::WatercolorPaper, 0.34),
        ),
        &[
            [38, 52, 78],
            [188, 72, 60],
            [226, 178, 76],
            [92, 140, 120],
            [238, 228, 206],
            [160, 120, 100],
        ],
        0.50,
    )
}

pub(super) fn preset_olej() -> PaintStyle {
    let mut style = style(
        "Olej / sztaluga",
        "Malarstwo",
        "Europa, XVII–XIX w.",
        "Grubo kładziona farba olejna, widoczne pociągnięcia pędzla i głęboka, werniksowana faktura klasycznego malarstwa sztalugowego.",
        (0.25, 1.15, 0, [20, 18, 16], [255, 242, 214]),
        (
            BrushShape::BristleFlat,
            3.0,
            24.0,
            22.0,
            0.35,
            0.55,
            0.96,
            0.12,
        ),
        (0.04, 0.08),
        (false, 0.45, 1.0, [24, 18, 14]),
        (0.72, SurfaceType::Canvas, 0.30),
    );
    style.tint_color = [255, 214, 160];
    style.tint_strength = 0.06;
    with_palette(
        style,
        &[
            [22, 18, 16],
            [72, 50, 32],
            [132, 92, 52],
            [196, 150, 96],
            [240, 220, 184],
            [120, 64, 50],
        ],
        0.35,
    )
}
