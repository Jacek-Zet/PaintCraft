//! Batch runner tests, split out to keep `batch.rs` focused.

use super::*;
use std::time::{Duration, Instant};

fn wait_for_finish(handle: BatchHandle, timeout: Duration) -> (usize, Vec<PathBuf>, Vec<String>) {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        match handle.events.recv_timeout(Duration::from_millis(250)) {
            Ok(BatchEvent::Finished {
                completed,
                saved,
                errors,
                ..
            }) => return (completed, saved, errors),
            Ok(_) => {}
            Err(_) => continue,
        }
    }
    panic!("batch must finish in time");
}

#[test]
fn renders_single_batch_job() {
    let dir = std::env::temp_dir().join(format!("dap_batch_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let source = dir.join("source.png");
    crate::engine::default_test_image(240, 160)
        .save(&source)
        .expect("write source");

    let output = dir.join("out").join("source.png");
    let handle = start_batch(
        vec![BatchJob {
            source,
            style: PaintStyle::default(),
            output: output.clone(),
        }],
        BatchOptions { max_side: 320 },
    );

    let (completed, saved, errors) = wait_for_finish(handle, Duration::from_secs(180));
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    assert_eq!(completed, 1);
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0], output);
    assert_eq!(
        saved[0].file_name().and_then(|n| n.to_str()),
        Some("source.png"),
        "the source file name must be preserved"
    );
    assert!(saved[0].exists(), "output file was not written");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Regression for the large-folder crash: seventy files must all finish, keep
/// their names and never abort the batch.
#[test]
fn renders_seventy_jobs_without_dropping_files() {
    let dir = std::env::temp_dir().join(format!("dap_batch_70_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let src_dir = dir.join("zrodla");
    std::fs::create_dir_all(&src_dir).expect("temp dir");
    let image = crate::engine::default_test_image(160, 120);
    let base = dir.join("Przemalowane");
    let style = PaintStyle::default();
    let mut jobs = Vec::new();
    for i in 0..70 {
        let source = src_dir.join(format!("zdjecie_{i:02}.jpg"));
        image.save(&source).expect("write source");
        jobs.push(BatchJob {
            output: output_path(&source, &style, &base, false),
            source,
            style: style.clone(),
        });
    }

    let handle = start_batch(jobs, BatchOptions { max_side: 96 });
    let (completed, saved, errors) = wait_for_finish(handle, Duration::from_secs(300));
    assert!(errors.is_empty(), "unexpected errors: {errors:?}");
    assert_eq!(completed, 70);
    assert_eq!(saved.len(), 70);
    assert!(saved.iter().all(|path| path.exists()));
    assert_eq!(
        saved
            .iter()
            .filter_map(|p| p.file_name())
            .collect::<std::collections::HashSet<_>>()
            .len(),
        70
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Sampling starts at the first frame and then steps by the chosen interval.
#[test]
fn keyframe_sampling_respects_interval() {
    assert!(keyframe_indices(0, 5).is_empty());
    assert_eq!(keyframe_indices(3, 0), vec![0, 1, 2]);
    assert_eq!(keyframe_indices(10, 5), vec![0, 5]);
    assert_eq!(keyframe_indices(10, 4), vec![0, 4, 8]);
    assert_eq!(keyframe_indices(31, 30), vec![0, 30]);
}

#[test]
fn output_path_preserves_source_stem() {
    let source = Path::new(r"C:\obrazy\sesja 01\portret.jpg");
    let style = PaintStyle::default();
    let base = Path::new(r"C:\obrazy\sesja 01\Przemalowane");

    let single = output_path(source, &style, base, false);
    assert_eq!(single, base.join("portret.png"));

    let multi = output_path(source, &style, base, true);
    assert_eq!(multi, base.join(style.slug()).join("portret.png"));
}
