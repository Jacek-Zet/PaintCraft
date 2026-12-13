//! Comic styles: superhero ink, monochrome manga, noir, underground and the
//! pastel European album look. Each has its own limited palette.

use super::builder::{style, with_palette};
use super::schema::{BrushShape, PaintStyle, SurfaceType};

pub(super) fn preset_superhero() -> PaintStyle {
    with_palette(
        style(
            "Komiks superbohaterski / srebrna era",
            "Komiks",
            "USA, lata 60.",
            "Gruby kontur, płaskie nasycone plamy i rastrowane cienie — dynamika amerykańskiego komiksu.",
            (0.20, 1.55, 5, [30, 30, 95], [255, 240, 210]),
            (BrushShape::BristleFlat, 3.0, 20.0, 16.0, 0.20, 0.65, 1.0, 0.0),
            (0.02, 0.05),
            (true, 0.50, 3.4, [12, 12, 20]),
            (0.0, SurfaceType::ComicHalftone, 0.45),
        ),
        &[
            [212, 46, 42],
            [34, 76, 168],
            [242, 196, 52],
            [238, 232, 218],
            [24, 24, 30],
        ],
        0.45,
    )
}

pub(super) fn preset_manga() -> PaintStyle {
    with_palette(
        style(
            "Manga czarno-biała",
            "Komiks",
            "Japonia, od lat 50.",
            "Czysta czerń i biel, rastrowane półtony oraz precyzyjna kreska japońskiego komiksu.",
            (0.25, 0.0, 4, [0, 0, 0], [255, 255, 255]),
            (
                BrushShape::DryBrush,
                1.5,
                12.0,
                12.0,
                0.30,
                0.75,
                0.90,
                0.05,
            ),
            (0.0, 0.05),
            (true, 0.60, 1.8, [10, 10, 10]),
            (0.0, SurfaceType::ComicHalftone, 0.40),
        ),
        &[[18, 18, 20], [92, 92, 96], [168, 168, 172], [236, 236, 238]],
        0.65,
    )
}

pub(super) fn preset_noir_comic() -> PaintStyle {
    with_palette(
        style(
            "Komiks noir / wysoki kontrast",
            "Komiks",
            "USA, 1991",
            "Kontrastowa czerń, biały błysk i ciężkie kontury — brutalny, deszczowy neo-noir.",
            (0.32, 0.05, 4, [0, 0, 0], [245, 245, 245]),
            (
                BrushShape::DryBrush,
                2.5,
                18.0,
                20.0,
                0.20,
                0.70,
                0.95,
                0.05,
            ),
            (0.0, 0.06),
            (true, 0.48, 3.2, [0, 0, 0]),
            (0.0, SurfaceType::ComicHalftone, 0.50),
        ),
        &[[10, 10, 12], [70, 70, 74], [200, 200, 200], [214, 48, 42]],
        0.72,
    )
}

pub(super) fn preset_underground() -> PaintStyle {
    let mut style = style(
        "Underground / kontrkultura",
        "Komiks",
        "San Francisco, lata 60.",
        "Zadziorna, gęsta kreska, papierowa faktura i brudne, ziemiste kolory kontrkultury.",
        (0.12, 1.25, 0, [30, 30, 50], [255, 242, 220]),
        (
            BrushShape::DryBrush,
            1.5,
            14.0,
            14.0,
            0.45,
            0.45,
            0.90,
            0.10,
        ),
        (0.05, 0.10),
        (true, 0.58, 2.6, [25, 20, 18]),
        (0.05, SurfaceType::WatercolorPaper, 0.35),
    );
    style.tint_color = [220, 190, 150];
    style.tint_strength = 0.08;
    with_palette(
        style,
        &[
            [36, 30, 24],
            [120, 92, 64],
            [196, 164, 120],
            [232, 216, 190],
        ],
        0.40,
    )
}

pub(super) fn preset_vertical_comic() -> PaintStyle {
    let mut style = style(
        "Pionowy komiks cyfrowy",
        "Komiks",
        "Korea / global, od lat 2000.",
        "Czysta cyfrowa kreska, miękkie pastelowe cieniowanie i jasna, czytelna paleta — kadr zaprojektowany pod pionowe przewijanie na telefonie.",
        (0.08, 1.22, 0, [70, 80, 120], [255, 248, 240]),
        (
            BrushShape::RoundSoft,
            4.0,
            20.0,
            14.0,
            0.25,
            0.35,
            1.0,
            0.25,
        ),
        (0.005, 0.02),
        (true, 0.55, 1.8, [50, 46, 58]),
        (0.0, SurfaceType::SmoothCel, 0.06),
    );
    style.tint_color = [255, 230, 240];
    style.tint_strength = 0.05;
    with_palette(
        style,
        &[
            [250, 220, 214],
            [246, 190, 200],
            [150, 180, 226],
            [236, 214, 178],
            [120, 108, 140],
            [250, 248, 246],
        ],
        0.34,
    )
}

pub(super) fn preset_classic_strip() -> PaintStyle {
    let mut style = style(
        "Classic Comic Strip",
        "Komiks",
        "USA, 1930–1960",
        "Gazetowy pasek: prosta, czytelna kreska, płaskie ograniczone kolory i ciepły papier — humor opowiedziany w trzech kadrach.",
        (0.18, 1.35, 5, [50, 54, 80], [255, 248, 226]),
        (
            BrushShape::BristleFlat,
            2.0,
            12.0,
            12.0,
            0.20,
            0.65,
            1.0,
            0.02,
        ),
        (0.02, 0.03),
        (true, 0.56, 3.0, [28, 26, 30]),
        (0.0, SurfaceType::ComicHalftone, 0.35),
    );
    style.tint_color = [230, 210, 170];
    style.tint_strength = 0.06;
    with_palette(
        style,
        &[
            [212, 74, 60],
            [240, 190, 70],
            [74, 126, 156],
            [96, 148, 108],
            [238, 224, 198],
            [40, 38, 40],
        ],
        0.55,
    )
}

pub(super) fn preset_european_fantasy() -> PaintStyle {
    let mut style = style(
        "Europejski komiks fantastyczny",
        "Komiks",
        "Francja, 1975–2000",
        "Pastelowe, świetliste plamy, cienki kontur i spokojna, europejska precyzja kadru.",
        (0.06, 1.20, 0, [55, 60, 110], [255, 240, 215]),
        (
            BrushShape::WatercolorBlot,
            1.8,
            16.0,
            18.0,
            0.40,
            0.50,
            0.65,
            0.45,
        ),
        (0.06, 0.10),
        (true, 0.62, 1.2, [30, 30, 45]),
        (0.0, SurfaceType::WatercolorPaper, 0.35),
    );
    style.tint_color = [200, 220, 255];
    style.tint_strength = 0.07;
    with_palette(
        style,
        &[
            [222, 168, 120],
            [180, 96, 70],
            [96, 128, 148],
            [222, 218, 202],
            [60, 80, 96],
        ],
        0.42,
    )
}
