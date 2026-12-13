//! Painting styles, individualised per artist: Monet's broken light, Van
//! Gogh's swirling impasto, Seurat's dots, Munch's acid curves, Matisse's
//! flats, Klimt's gold, Hokusai's woodblock, Caravaggio's chiaroscuro and
//! Turner's haze. Each preset owns its brush mechanics, colour grade and a
//! limited palette instead of sharing a generic "movement" look.

use super::builder::{style, with_palette};
use super::schema::{BrushShape, PaintStyle, SurfaceType};

pub(super) fn preset_seurat() -> PaintStyle {
    with_palette(
        style(
            "Pointylizm / Seurat",
            "Malarstwo",
            "Georges Seurat, 1884–1891",
            "Tysiące drobnych, czystych punktów; optyczne mieszanie barw daje świetlistą, chłodną mgłę zamiast gładkich przejść.",
            (0.04, 1.18, 0, [60, 70, 120], [255, 248, 220]),
            (BrushShape::HalftoneDot, 1.0, 6.0, 4.0, 0.10, 0.24, 0.80, 0.05),
            (0.04, 0.10),
            (false, 0.45, 1.0, [30, 30, 40]),
            (0.03, SurfaceType::Canvas, 0.18),
        ),
        &[
            [84, 116, 172],
            [126, 174, 196],
            [112, 162, 122],
            [242, 200, 96],
            [228, 148, 92],
            [188, 150, 184],
            [240, 232, 214],
        ],
        0.62,
    )
}

pub(super) fn preset_munch() -> PaintStyle {
    with_palette(
        style(
            "Ekspresjonizm / Munch",
            "Malarstwo",
            "Edvard Munch, 1893–1910",
            "Gorączkowe, faliste linie, jaskrawy pomarańcz przeciw zimnemu błękitowi i ciężka impastowa materia — niepokój zamiast spokoju.",
            (0.22, 1.38, 0, [22, 30, 72], [255, 208, 128]),
            (BrushShape::BristleFlat, 2.2, 18.0, 48.0, 0.95, 0.90, 0.92, 0.08),
            (0.10, 0.16),
            (false, 0.45, 1.0, [26, 18, 30]),
            (0.80, SurfaceType::Canvas, 0.35),
        ),
        &[
            [24, 36, 86],
            [32, 94, 124],
            [232, 132, 44],
            [244, 196, 88],
            [166, 46, 52],
            [232, 214, 190],
        ],
        0.55,
    )
}

pub(super) fn preset_matisse() -> PaintStyle {
    with_palette(
        style(
            "Fowizm / Matisse",
            "Malarstwo",
            "Henri Matisse, 1905–1914",
            "Płaskie, śmiałe płaszczyzny czystego koloru, taneczny rytm i dekoracyjna swoboda formy — kolor ważniejszy niż rzeczywistość.",
            (0.10, 1.95, 6, [40, 30, 90], [255, 240, 200]),
            (BrushShape::BristleFlat, 5.0, 32.0, 20.0, 0.15, 0.25, 1.0, 0.02),
            (0.04, 0.06),
            (false, 0.45, 1.0, [30, 20, 20]),
            (0.04, SurfaceType::Canvas, 0.10),
        ),
        &[
            [32, 72, 158],
            [214, 66, 44],
            [28, 136, 92],
            [242, 186, 58],
            [226, 116, 148],
            [246, 236, 214],
        ],
        0.78,
    )
}

pub(super) fn preset_klimt() -> PaintStyle {
    let mut style = style(
        "Secesja / Klimt",
        "Malarstwo",
        "Wiedeń, 1897–1918",
        "Złote światła, dekoracyjny blask i miękkie, mozaikowe plamy — portret jak ozdobny złoty relief.",
        (0.08, 1.25, 0, [50, 35, 20], [255, 224, 130]),
        (BrushShape::PaletteKnife, 2.0, 14.0, 16.0, 0.45, 0.60, 0.85, 0.25),
        (0.08, 0.14),
        (false, 0.45, 1.0, [40, 30, 18]),
        (0.65, SurfaceType::Canvas, 0.25),
    );
    style.tint_color = [255, 196, 90];
    style.tint_strength = 0.16;
    with_palette(
        style,
        &[
            [26, 22, 18],
            [212, 168, 78],
            [246, 214, 132],
            [46, 92, 84],
            [162, 76, 72],
            [236, 220, 196],
        ],
        0.42,
    )
}

pub(super) fn preset_ukiyoe() -> PaintStyle {
    with_palette(
        style(
            "Ukiyo-e / Hokusai",
            "Malarstwo",
            "Japonia, 1830–1849",
            "Płaskie, czyste plamy koloru, odważny kontur i papierowa faktura japońskiego drzeworytu.",
            (0.18, 1.20, 5, [32, 56, 90], [255, 246, 222]),
            (BrushShape::BristleFlat, 3.0, 18.0, 14.0, 0.20, 0.55, 0.92, 0.08),
            (0.03, 0.06),
            (true, 0.55, 2.2, [22, 26, 38]),
            (0.0, SurfaceType::WatercolorPaper, 0.30),
        ),
        &[
            [30, 52, 92],
            [214, 86, 58],
            [96, 140, 112],
            [234, 214, 170],
            [40, 38, 36],
        ],
        0.50,
    )
}

pub(super) fn preset_barok() -> PaintStyle {
    let mut style = style(
        "Barok / Caravaggio",
        "Malarstwo",
        "Włochy, 1595–1610",
        "Teatralny światłocień: głębokie czernie, ciepłe światło i ciężka, olejna materia malarska.",
        (0.40, 1.10, 0, [10, 10, 14], [255, 238, 205]),
        (BrushShape::PaletteKnife, 2.5, 20.0, 18.0, 0.30, 0.50, 0.95, 0.15),
        (0.03, 0.10),
        (false, 0.45, 1.0, [18, 14, 12]),
        (0.45, SurfaceType::Canvas, 0.25),
    );
    style.tint_color = [150, 95, 45];
    style.tint_strength = 0.10;
    with_palette(
        style,
        &[
            [14, 12, 14],
            [72, 54, 38],
            [196, 152, 96],
            [255, 238, 205],
            [94, 72, 58],
        ],
        0.42,
    )
}

pub(super) fn preset_turner() -> PaintStyle {
    let mut style = style(
        "Romantyzm / Turner",
        "Malarstwo",
        "Anglia, 1830–1851",
        "Światło rozpływające się w mgle, miękkie przejścia i burzliwa, romantyczna atmosfera.",
        (0.02, 1.05, 0, [70, 80, 105], [255, 240, 210]),
        (
            BrushShape::RoundSoft,
            2.0,
            22.0,
            34.0,
            0.65,
            0.35,
            0.75,
            0.45,
        ),
        (0.05, 0.10),
        (false, 0.45, 1.0, [30, 30, 40]),
        (0.15, SurfaceType::Canvas, 0.30),
    );
    style.tint_color = [255, 214, 160];
    style.tint_strength = 0.08;
    with_palette(
        style,
        &[
            [236, 228, 208],
            [208, 196, 172],
            [152, 166, 178],
            [204, 158, 96],
            [116, 130, 148],
        ],
        0.38,
    )
}
