//! Offline QA renders. These tests are ignored by default; run them with
//! `cargo test --release qa_ -- --ignored --nocapture` to produce PNGs for
//! visual inspection.

use crate::engine::{default_test_image, PainterEngine};
use crate::presets::{builtin_styles, PaintStyle};
use image::RgbImage;
use std::path::Path;

fn style(slug: &str) -> PaintStyle {
    builtin_styles()
        .into_iter()
        .find(|candidate| candidate.slug() == slug)
        .unwrap_or_else(|| panic!("missing built-in style: {slug}"))
}

fn render(img: RgbImage, style: PaintStyle, max_side: u32, out: &str) {
    let start = std::time::Instant::now();
    let mut engine = PainterEngine::new(img, style, max_side);
    while !engine.is_finished() {
        engine.step();
    }
    eprintln!(
        "{out}: {} strokes, {:.2}s",
        engine.total_strokes,
        start.elapsed().as_secs_f32()
    );
    engine.save_result(Path::new(out)).expect("save render");
}

#[test]
#[ignore]
fn qa_landscape() {
    let img = default_test_image(1600, 600);
    img.save("qa_source.png").expect("save source");
    render(img, style("film_noir"), 1920, "qa_filmnoir.png");
}

#[test]
#[ignore]
fn qa_seed_presets() {
    crate::presets::ensure_presets_dir().expect("presets dir");
    for candidate in crate::presets::builtin_styles() {
        let path = Path::new("presets").join(format!("{}.json", candidate.slug()));
        crate::presets::write_style_file(&candidate, &path).expect("write preset");
        eprintln!("wrote {}", path.display());
    }
}

#[test]
#[ignore]
fn qa_banner() {
    let path = Path::new(r"C:\Users\PC\Downloads\Baner.jpg");
    let Ok(img) = image::open(path) else {
        eprintln!("skipping: banner not found");
        return;
    };
    let _ = std::fs::create_dir_all("preview");
    let rgb = img.to_rgb8();
    rgb.save("preview/baner_zrodlo.png").expect("save source");
    render(
        rgb.clone(),
        style("realizm_malarski"),
        1792,
        "preview/baner_realizm.png",
    );
    render(
        rgb.clone(),
        style("film_noir"),
        1792,
        "preview/baner_film_noir.png",
    );
    render(
        rgb.clone(),
        style("impresjonizm_monet"),
        1792,
        "preview/baner_monet.png",
    );
    render(
        rgb.clone(),
        style("postimpresjonizm_van_gogh"),
        1792,
        "preview/baner_van_gogh.png",
    );
    render(
        rgb.clone(),
        style("malowana_animacja_japonska"),
        1792,
        "preview/baner_malowana_animacja.png",
    );
    render(
        rgb,
        style("komiks_ligne_claire"),
        1792,
        "preview/baner_ligne_claire.png",
    );
}

/// Render every built-in style at thumbnail size into `preview/catalog/` so the
/// whole palette can be reviewed in one folder.
#[test]
#[ignore]
fn qa_catalog() {
    let path = Path::new(r"C:\Users\PC\Downloads\Baner.jpg");
    let Ok(img) = image::open(path) else {
        eprintln!("skipping: banner not found");
        return;
    };
    let _ = std::fs::create_dir_all("preview/catalog");
    let rgb = img.to_rgb8();
    for candidate in builtin_styles() {
        let out = format!("preview/catalog/{}.png", candidate.slug());
        render(rgb.clone(), candidate, 720, &out);
    }
}

/// Stress test for the large-folder report: 70 real-size sources through the
/// production batch runner, one tuned style, bounded pool.
#[test]
#[ignore]
fn qa_batch_seventy() {
    use crate::batch::{start_batch, BatchEvent, BatchJob, BatchOptions};
    use std::time::{Duration, Instant};

    let dir = std::env::temp_dir().join("paintcraft_qa_batch70");
    let _ = std::fs::remove_dir_all(&dir);
    let src = dir.join("zrodla");
    std::fs::create_dir_all(&src).expect("temp dir");
    let img = default_test_image(1920, 1080);
    let style = style("film_noir");
    let mut jobs = Vec::new();
    for i in 0..70 {
        let source = src.join(format!("zdjecie_{i:02}.jpg"));
        img.save(&source).expect("save source");
        jobs.push(BatchJob {
            output: dir.join("Przemalowane").join(format!("zdjecie_{i:02}.png")),
            source,
            style: style.clone(),
        });
    }
    let start = Instant::now();
    let handle = start_batch(jobs, BatchOptions { max_side: 1920 });
    let deadline = Instant::now() + Duration::from_secs(900);
    while Instant::now() < deadline {
        if let Ok(BatchEvent::Finished {
            completed,
            errors,
            saved,
            ..
        }) = handle.events.recv_timeout(Duration::from_millis(500))
        {
            eprintln!(
                "batch 70: {completed} done, {} saved, {} errors in {:.1}s",
                saved.len(),
                errors.len(),
                start.elapsed().as_secs_f32()
            );
            assert!(errors.is_empty(), "errors: {errors:?}");
            assert_eq!(saved.len(), 70);
            let _ = std::fs::remove_dir_all(&dir);
            return;
        }
    }
    panic!("batch 70 timed out");
}

#[test]
#[ignore]
fn qa_photo() {
    let path = Path::new(r"C:\Windows\Web\Wallpaper\Windows\img0.jpg");
    let Ok(img) = image::open(path) else {
        eprintln!("skipping: sample wallpaper not found");
        return;
    };
    let rgb = img.to_rgb8();
    rgb.save("qa_photo_source.png").expect("save source");
    render(rgb.clone(), style("film_noir"), 1280, "qa_photo_noir.png");
    render(
        rgb.clone(),
        style("impresjonizm_monet"),
        1280,
        "qa_photo_impresjonizm.png",
    );
    render(
        rgb,
        style("postimpresjonizm_van_gogh"),
        1280,
        "qa_photo_vangogh.png",
    );
}
