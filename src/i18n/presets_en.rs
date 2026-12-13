//! English display metadata for the built-in catalogue.
//!
//! Keys are the canonical Polish names stored in JSON. User presets that are
//! not listed here fall back to their authored metadata.

use super::PresetText;

macro_rules! text {
    ($name:expr, $era:expr, $description:expr) => {
        PresetText {
            name: $name,
            era: $era,
            description: $description,
        }
    };
}

pub(super) fn lookup(name: &str) -> Option<PresetText> {
    let text = match name {
        // Painting
        "Akwarela" => text!("Watercolour", "technique, 18th–19th c.", "Transparent pools of colour spreading over wet paper: bright glazes, soft edges and the visible texture of the sheet."),
        "Barok / Caravaggio" => text!("Baroque / Caravaggio", "Italy, 1595–1610", "Theatrical chiaroscuro: deep blacks, warm light and the heavy material of oil paint."),
        "Ekspresjonizm / Munch" => text!("Expressionism / Munch", "Edvard Munch, 1893–1910", "Feverish, undulating lines, vivid orange against cold blue and a heavy impasto surface — unease instead of calm."),
        "Fowizm / Matisse" => text!("Fauvism / Matisse", "Henri Matisse, 1905–1914", "Flat, bold fields of pure colour, a dancing rhythm and decorative freedom of form — colour matters more than reality."),
        "Gwasz" => text!("Gouache", "technique, early 20th c.", "Opaque, matte pools laid on paper: stronger than watercolour, flatter than oil, with a hand-painted contour."),
        "Impresjonizm / Monet" => text!("Impressionism / Monet", "Claude Monet, 1872–1892", "Shimmering reflections, short loaded dabs and a cool water-lily palette instead of linear drawing."),
        "Olej / sztaluga" => text!("Oil / Easel", "Europe, 17th–19th c.", "Thickly applied oil paint, visible brushstrokes and the deep, varnished surface of classical easel painting."),
        "Pointylizm / Seurat" => text!("Pointillism / Seurat", "Georges Seurat, 1884–1891", "Thousands of small, pure dots; optical colour mixing yields a luminous, cool haze instead of smooth transitions."),
        "Pop-art / Ben-Day" => text!("Pop Art / Ben-Day", "USA, 1961–1966", "An enlarged comic frame: Ben-Day dots, flat primaries, a heavy black contour and mass-produced screen-print energy."),
        "Postimpresjonizm / Van Gogh" => text!("Post-Impressionism / Van Gogh", "Netherlands / France, 1886–1890", "Passionate, swirling streaks of pure colour, a thick impasto surface and a rhythmic flow field."),
        "Realizm malarski" => text!("Painterly Realism", "Contemporary", "A faithful yet clearly painted rendering of detail: a fine brush, dense strokes and a delicate canvas texture."),
        "Renesans / Leonardo" => text!("Renaissance / Leonardo", "Italy, 1480–1519", "Sfumato: smoky transitions of light and shadow, soft contours, an earthy palette and High Renaissance anatomical precision."),
        "Romantyzm / Turner" => text!("Romanticism / Turner", "England, 1830–1851", "Light dissolving into mist, soft transitions and a turbulent, romantic atmosphere."),
        "Secesja / Klimt" => text!("Art Nouveau / Klimt", "Vienna, 1897–1918", "Golden light, decorative radiance and soft mosaic-like patches — a portrait like an ornate gold relief."),
        "Surrealizm / senna precyzja" => text!("Surrealism / Dreamlike Precision", "Spain / Paris, 1929–1950", "Photographic precision in an unreal landscape: turquoise sky, sand, long shadows and a strangely calm dream logic."),
        "Ukiyo-e / Hokusai" => text!("Ukiyo-e / Hokusai", "Japan, 1830–1849", "Flat, clean fields of colour, a bold contour and the paper texture of a Japanese woodblock print."),
        "Vermeer / światło okna" => text!("Vermeer / Window Light", "Delft, 1656–1675", "Pearly light from a window, cool shadows, ultramarine and ochre — an intimate, hushed Dutch interior."),
        // Comics
        "Classic Comic Strip" => text!("Classic Comic Strip", "USA, 1930–1960", "A newspaper strip: simple readable linework, flat limited colours and warm paper — a story told in three panels."),
        "Europejski komiks fantastyczny" => text!("European Fantasy Comic", "France, 1975–2000", "Pastel, luminous patches, a thin contour and the calm, European precision of the frame."),
        "Komiks Ligne Claire" => text!("Ligne Claire Comic", "Belgium, 1950s", "A clean, even line, flat colour fields and halftone shadows in the spirit of the Belgian comic school."),
        "Komiks noir / wysoki kontrast" => text!("Noir Comic / High Contrast", "USA, 1991", "Contrasting black, a white glare and heavy contours — a brutal, rain-soaked neo-noir."),
        "Komiks superbohaterski / srebrna era" => text!("Superhero Comic / Silver Age", "USA, 1960s", "Thick contours, flat saturated fields and halftone shadows — the drive of American comics."),
        "Manga czarno-biała" => text!("Black-and-White Manga", "Japan, since the 1950s", "Pure black and white, halftone tones and the precise linework of Japanese comics."),
        "Pionowy komiks cyfrowy" => text!("Vertical Digital Comic", "Korea / global, since the 2000s", "Clean digital linework, soft pastel shading and a bright readable palette — a frame designed for vertical phone scrolling."),
        "Underground / kontrkultura" => text!("Underground / Counterculture", "San Francisco, 1960s", "Scrappy, dense linework, paper texture and the dirty, earthy colours of the counterculture."),
        // Animation
        "Animacja plastelinowa / stop-motion" => text!("Claymation / Stop-Motion", "since the 1920s", "The tactile matter of clay and paper: rounded forms, finger marks, warm studio light and a gentle handmade irregularity."),
        "Anime lat 90." => text!("1990s Anime", "Japan, 1990–1999", "Flat shadows, a clear contour and the saturated colours of a classic animated series."),
        "Flat TV / animacja telewizyjna" => text!("Flat TV / Television Animation", "since the 1990s", "Bold flat colours, a thick contour and maximum readability for television cartoons."),
        "Klasyczna animacja celuloidowa" => text!("Classic Cel Animation", "1937–1959", "Warm, clean colour fields, a soft contour and the storybook brightness of hand-painted celluloid."),
        "Malowana animacja japońska" => text!("Japanese Painted Animation", "Japan, since the 1980s", "Warm, hand-painted backgrounds: lush green, clear sky and a soft watercolour haze."),
        "Mid-century modern / animacja" => text!("Mid-Century Modern / Animation", "USA, 1950s", "Simplified geometric forms, a limited palette and expressive, modern linework."),
        "Miękkie 3D / animacja studyjna" => text!("Soft 3D / Studio Animation", "since the 1990s", "Warm, soft light, smooth transitions and detail that stays friendly and three-dimensional."),
        "Pixel art 16-bit" => text!("16-Bit Pixel Art", "games, 1980s–90s", "An image broken into visible square pixels: a limited palette, hard stepped transitions and no gradients — a 16-bit console frame."),
        // Cinema
        "Cyberpunk neon" => text!("Cyberpunk Neon", "1982–", "Violet shadows, turquoise lights and the dense urban atmosphere of a neon city at night."),
        "Film Noir" => text!("Film Noir", "Hollywood, 1941–1958", "Hard chiaroscuro, smoky black and cool silvery midtones like a frame from a dark crime film."),
        "Gabinet dr Caligari" => text!("The Cabinet of Dr. Caligari", "Germany, 1920", "German Expressionism: sharp unnatural shadows, cold greens and the crooked geometry of painted sets."),
        "Giallo" => text!("Giallo", "Italy, 1970s", "Blood reds, deep shadows and the nervous texture of the Italian thriller."),
        "Kino nieme" => text!("Silent Cinema", "1895–1929", "Warm sepia, strong chiaroscuro, grain and film scratches — a silent frame from a century ago."),
        "Metropolis" => text!("Metropolis", "Germany, 1927", "A steely, almost monochrome city of machines: hard contrast, silver light and warm sodium accents in a geometric frame."),
        "Neo-noir" => text!("Neo-Noir", "since the 1980s", "Classic noir shadows in a neon city: wet black, turquoise light and red accents charged with unease."),
        "Realizm filmowy" => text!("Cinematic Realism", "documentary cinema, since the 1950s", "Natural light, honest colour and visible skin texture — no beautifying, filters or stylisation; the camera watches, it does not improve."),
        "Symetryczny pastel / kino autorskie" => text!("Symmetrical Pastel / Auteur Cinema", "since the 1990s", "Pastel, carefully chosen colours and soft light — a symmetrical, theatrical frame."),
        "Trójpasmowy kolor / klasyczne Hollywood" => text!("Three-Strip Colour / Classic Hollywood", "Hollywood, 1939–1955", "Saturated, almost painted colours, warm light and the soft studio elegance of three-strip colour."),
        "Vintage / lata 70.–80." => text!("Vintage / 1970s–80s", "1970–1989", "Faded warm film: an amber cast, soft highlights, grain and vignette — a nostalgic frame from a family album."),
        "Wczesne kino trikowe / teatr iluzji" => text!("Early Trick Film / Theatre of Illusion", "France, 1896–1912", "A hand-coloured theatrical scene: pastel patches, warm footlights and the charming naivety of early trick cinema."),
        "Western / sepia" => text!("Western / Sepia", "1950s–60s", "Sun-bleached sepia, dust and hard sunlight — a frame from a classic western."),
        _ => return None,
    };
    Some(text)
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_builtin_has_english_text() {
        for style in crate::presets::builtin_styles() {
            assert!(
                super::lookup(&style.name).is_some(),
                "missing English metadata for {}",
                style.name
            );
        }
    }
}
