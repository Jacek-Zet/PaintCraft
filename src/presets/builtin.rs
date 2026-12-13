//! Built-in style catalogue. The six original presets live here; the wider
//! "iconic" gallery is split by discipline into sibling modules so no file
//! grows into an unreadable table.

use super::builder::{style, with_palette};
use super::gallery_animation::{
    preset_anime_90s, preset_cartoon_flat, preset_classic_cel, preset_midcentury, preset_pixel_art,
    preset_soft_cg, preset_stop_motion,
};
use super::gallery_comics::{
    preset_classic_strip, preset_european_fantasy, preset_manga, preset_noir_comic,
    preset_superhero, preset_underground, preset_vertical_comic,
};
use super::gallery_film::{
    preset_caligari, preset_cyberpunk, preset_early_trick, preset_giallo, preset_metropolis,
    preset_silent_film, preset_symmetric_pastel, preset_three_strip, preset_western,
};
use super::gallery_film_modern::{preset_film_realism, preset_neo_noir, preset_vintage};
use super::gallery_masters::{
    preset_dream_precision, preset_leonardo, preset_pop_art, preset_vermeer,
};
use super::gallery_painting::{
    preset_barok, preset_klimt, preset_matisse, preset_munch, preset_seurat, preset_turner,
    preset_ukiyoe,
};
use super::gallery_painting_tech::{preset_akwarela, preset_gwasz, preset_olej};
use super::schema::{BrushShape, PaintStyle, SurfaceType};

/// Default, detail-oriented style. Small brushes and a dense detail budget
/// keep faces, text and machinery readable instead of dissolving into blobs.
pub fn preset_realizm() -> PaintStyle {
    style(
        "Realizm malarski",
        "Malarstwo",
        "Współczesność",
        "Możliwie wierne, ale wyraźnie malarskie oddanie detalu: drobny pędzel, gęste pociągnięcia i delikatna faktura płótna.",
        (0.05, 1.08, 0, [40, 44, 58], [255, 248, 236]),
        (BrushShape::RoundSoft, 1.6, 12.0, 13.0, 0.30, 0.78, 0.88, 0.20),
        (0.015, 0.04),
        (false, 0.45, 1.0, [28, 24, 22]),
        (0.12, SurfaceType::Canvas, 0.16),
    )
}

pub fn preset_monet() -> PaintStyle {
    with_palette(
        style(
            "Impresjonizm / Monet",
            "Malarstwo",
            "Claude Monet, 1872–1892",
            "Roztańczone refleksy światła, krótkie nakładane dabs i chłodna paleta lilii wodnych zamiast linearnego rysunku.",
            (0.02, 1.10, 0, [58, 66, 110], [255, 238, 210]),
            (BrushShape::BristleFlat, 2.5, 16.0, 18.0, 0.50, 0.35, 0.55, 0.50),
            (0.05, 0.10),
            (false, 0.45, 1.5, [30, 25, 20]),
            (0.25, SurfaceType::Canvas, 0.30),
        ),
        &[
            [110, 132, 180],
            [150, 178, 198],
            [124, 158, 124],
            [196, 206, 162],
            [240, 228, 196],
            [214, 168, 176],
        ],
        0.40,
    )
}

pub fn preset_van_gogh() -> PaintStyle {
    with_palette(
        style(
            "Postimpresjonizm / Van Gogh",
            "Malarstwo",
            "Niderlandy / Francja, 1886–1890",
            "Namiętne, wirujące smugi czystego koloru, gruba impastowa faktura i rytmiczne pole przepływu.",
            (0.12, 1.22, 0, [34, 48, 96], [255, 228, 150]),
            (BrushShape::BristleFlat, 2.5, 18.0, 34.0, 0.75, 0.90, 0.85, 0.20),
            (0.12, 0.16),
            (false, 0.40, 1.5, [35, 28, 20]),
            (0.75, SurfaceType::Canvas, 0.25),
        ),
        &[
            [30, 50, 120],
            [72, 112, 176],
            [238, 188, 68],
            [222, 128, 46],
            [62, 122, 84],
            [240, 230, 202],
        ],
        0.35,
    )
}

pub fn preset_japanese_painted() -> PaintStyle {
    style(
        "Malowana animacja japońska",
        "Animacja",
        "Japonia, od lat 80.",
        "Ciepłe, ręcznie malowane tła: soczysta zieleń, czyste niebo i miękka akwarelowa mgła.",
        (0.08, 1.25, 0, [70, 100, 130], [255, 248, 220]),
        (
            BrushShape::RoundSoft,
            2.0,
            14.0,
            18.0,
            0.50,
            0.40,
            0.50,
            0.50,
        ),
        (0.03, 0.06),
        (false, 0.40, 1.2, [45, 50, 45]),
        (0.08, SurfaceType::WatercolorPaper, 0.30),
    )
}

pub fn preset_ligne_claire() -> PaintStyle {
    style(
        "Komiks Ligne Claire",
        "Komiks",
        "Belgia, lata 50. XX w.",
        "Czysta, jednolita kreska, płaskie plamy koloru i rastrowane cienie w duchu Belgian comic schoola.",
        (0.20, 1.40, 5, [40, 50, 90], [255, 250, 225]),
        (
            BrushShape::BristleFlat,
            4.5,
            24.0,
            20.0,
            0.15,
            0.60,
            0.95,
            0.0,
        ),
        (0.0, 0.03),
        (true, 0.52, 3.0, [20, 20, 28]),
        (0.0, SurfaceType::ComicHalftone, 0.30),
    )
}

pub fn preset_film_noir() -> PaintStyle {
    let mut style = style(
        "Film Noir",
        "Kino",
        "Hollywood, 1941–1958",
        "Twarde światłocienie, dymna czerń i chłodne, srebrzyste półtony niczym kadr z czarnego kryminału.",
        (0.42, 0.0, 0, [10, 12, 20], [212, 210, 204]),
        (BrushShape::DryBrush, 1.2, 4.6, 9.0, 0.15, 0.80, 0.95, 0.08),
        (0.0, 0.04),
        (false, 0.40, 2.0, [8, 8, 10]),
        (0.0, SurfaceType::None, 0.0),
    );
    style.palette = vec![
        [6, 7, 10],
        [28, 32, 40],
        [78, 84, 92],
        [158, 162, 166],
        [226, 226, 222],
    ];
    style.palette_strength = 0.55;
    style.halation = 0.06;
    style.grain = 0.38;
    style.vignette = 0.40;
    style.scratches = 0.14;
    style
}

/// Every shipped style, in catalogue order. The UI sorts by category, but this
/// order also documents the intended grouping.
pub fn builtin_styles() -> Vec<PaintStyle> {
    vec![
        // Malarstwo
        preset_realizm(),
        preset_monet(),
        preset_van_gogh(),
        preset_seurat(),
        preset_munch(),
        preset_matisse(),
        preset_klimt(),
        preset_ukiyoe(),
        preset_barok(),
        preset_turner(),
        preset_akwarela(),
        preset_gwasz(),
        preset_olej(),
        preset_leonardo(),
        preset_vermeer(),
        preset_dream_precision(),
        preset_pop_art(),
        // Komiks
        preset_ligne_claire(),
        preset_superhero(),
        preset_manga(),
        preset_noir_comic(),
        preset_underground(),
        preset_european_fantasy(),
        preset_classic_strip(),
        preset_vertical_comic(),
        // Animacja
        preset_japanese_painted(),
        preset_classic_cel(),
        preset_anime_90s(),
        preset_cartoon_flat(),
        preset_soft_cg(),
        preset_midcentury(),
        preset_stop_motion(),
        preset_pixel_art(),
        // Kino
        preset_film_noir(),
        preset_three_strip(),
        preset_western(),
        preset_caligari(),
        preset_metropolis(),
        preset_early_trick(),
        preset_cyberpunk(),
        preset_symmetric_pastel(),
        preset_silent_film(),
        preset_giallo(),
        preset_neo_noir(),
        preset_vintage(),
        preset_film_realism(),
    ]
}
