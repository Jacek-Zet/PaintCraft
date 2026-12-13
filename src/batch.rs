//! Batch rendering: rayon-parallel jobs, mpsc progress reporting, output
//! scaling and cooperative cancellation.
//!
//! A batch renders one tuned style over many source images. Every job renders
//! independently in a bounded rayon pool and writes a PNG to the exact path
//! planned by the UI. The UI receives [`BatchEvent`]s on a channel, so the
//! worker thread never touches egui state directly.

use crate::engine::PainterEngine;
use crate::i18n;
use crate::presets::PaintStyle;
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// One image/style pair with the exact destination path.
#[derive(Clone)]
pub struct BatchJob {
    pub source: PathBuf,
    pub style: PaintStyle,
    pub output: PathBuf,
}

/// Shared rendering options.
#[derive(Clone)]
pub struct BatchOptions {
    /// Longest side of the rendered output; this is the scaling control.
    pub max_side: u32,
}

/// Folder created next to a source frame sequence for sampled keyframes.
pub const KEYFRAME_SUBFOLDER: &str = "KEYFRAMES";

/// Indices of frames sampled every `interval`, always starting with the first
/// frame. The interval is clamped to at least one so the result is never empty
/// for a non-empty sequence.
pub fn keyframe_indices(total: usize, interval: usize) -> Vec<usize> {
    (0..total).step_by(interval.max(1)).collect()
}

/// Build the output path used by both the UI preview and the worker.
///
/// The source stem is preserved exactly; only the extension becomes `.png`.
/// `per_style_subfolder` is kept for callers that group several styles and
/// receive their own folder, so files with the same source name never collide.
pub fn output_path(
    source: &Path,
    style: &PaintStyle,
    base_dir: &Path,
    per_style_subfolder: bool,
) -> PathBuf {
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| i18n::tr("obraz", "image").to_string());
    let dir = if per_style_subfolder {
        base_dir.join(style.slug())
    } else {
        base_dir.to_path_buf()
    };
    dir.join(format!("{stem}.png"))
}

/// Messages sent from the worker pool back to the UI.
#[derive(Debug)]
pub enum BatchEvent {
    Started {
        total: usize,
    },
    Progress {
        completed: usize,
        total: usize,
        label: String,
    },
    Finished {
        completed: usize,
        total: usize,
        cancelled: bool,
        saved: Vec<PathBuf>,
        errors: Vec<String>,
    },
}

/// Owning handle for a running batch.
pub struct BatchHandle {
    pub events: Receiver<BatchEvent>,
    cancel: Arc<AtomicBool>,
}

impl BatchHandle {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
}

enum JobResult {
    Saved(PathBuf),
    Cancelled,
    Failed(String),
}

/// Number of images rendered at once. Each job keeps its own source, analysis
/// and canvas, so an unbounded pool is the main memory risk on big folders.
/// Leaving one core free also keeps the GUI responsive during a long batch.
fn worker_limit() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get().saturating_sub(1))
        .unwrap_or(4)
        .clamp(2, 8)
}

fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        i18n::tr("nieznany błąd", "unknown error").to_string()
    }
}

fn run_one(
    job: &BatchJob,
    options: &BatchOptions,
    cancel: &AtomicBool,
    completed: &AtomicUsize,
    total: usize,
    sink: &Mutex<Sender<BatchEvent>>,
) -> JobResult {
    // A malformed image must never abort the whole batch; catch per job.
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if cancel.load(Ordering::SeqCst) {
            JobResult::Cancelled
        } else {
            render_job(job, options, cancel)
        }
    }));
    let result = match outcome {
        Ok(done) => done,
        Err(payload) => {
            let error = panic_text(payload);
            JobResult::Failed(i18n::trf(
                || format!("Nieoczekiwany błąd przy {}: {error}", job.source.display()),
                || format!("Unexpected error at {}: {error}", job.source.display()),
            ))
        }
    };

    let done = completed.fetch_add(1, Ordering::SeqCst) + 1;
    let label = format!(
        "{}  →  {}",
        job.source
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        i18n::preset(&job.style).name
    );
    if let Ok(guard) = sink.lock() {
        let _ = guard.send(BatchEvent::Progress {
            completed: done,
            total,
            label,
        });
    }
    result
}

/// Launch a batch on a dedicated coordinator thread. The coordinator drives a
/// bounded rayon pool and forwards progress; rendering itself is parallel over
/// jobs.
pub fn start_batch(jobs: Vec<BatchJob>, options: BatchOptions) -> BatchHandle {
    let (tx, rx) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&cancel);

    std::thread::spawn(move || {
        let total = jobs.len();
        let _ = tx.send(BatchEvent::Started { total });

        if total == 0 {
            let _ = tx.send(BatchEvent::Finished {
                completed: 0,
                total: 0,
                cancelled: false,
                saved: Vec::new(),
                errors: vec![
                    i18n::tr("Brak zadań do przetworzenia.", "No jobs to process.").to_string(),
                ],
            });
            return;
        }

        let completed = AtomicUsize::new(0);
        let sink = Mutex::new(tx.clone());
        let render_all = || {
            jobs.par_iter()
                .map(|job| run_one(job, &options, &worker_cancel, &completed, total, &sink))
                .collect::<Vec<JobResult>>()
        };
        let results = match rayon::ThreadPoolBuilder::new()
            .num_threads(worker_limit())
            .build()
        {
            Ok(pool) => pool.install(render_all),
            Err(_) => render_all(),
        };

        let mut saved = Vec::new();
        let mut errors = Vec::new();
        let mut cancelled = false;
        for result in results {
            match result {
                JobResult::Saved(path) => saved.push(path),
                JobResult::Cancelled => cancelled = true,
                JobResult::Failed(message) => errors.push(message),
            }
        }
        let final_done = saved.len() + errors.len();
        let _ = tx.send(BatchEvent::Finished {
            completed: final_done,
            total,
            cancelled,
            saved,
            errors,
        });
    });

    BatchHandle { events: rx, cancel }
}

fn render_job(job: &BatchJob, options: &BatchOptions, cancel: &AtomicBool) -> JobResult {
    let engine = match PainterEngine::from_file(&job.source, job.style.clone(), options.max_side) {
        Ok(engine) => engine,
        Err(err) => return JobResult::Failed(err),
    };
    let mut engine = engine;
    // Render step by step so cancellation is responsive mid-image.
    while !engine.is_finished() {
        if cancel.load(Ordering::SeqCst) {
            return JobResult::Cancelled;
        }
        engine.step();
    }
    if cancel.load(Ordering::SeqCst) {
        return JobResult::Cancelled;
    }

    if let Some(parent) = job.output.parent() {
        if let Err(err) = std::fs::create_dir_all(parent) {
            return JobResult::Failed(i18n::trf(
                || format!("Nie można utworzyć folderu {}: {err}", parent.display()),
                || format!("Cannot create folder {}: {err}", parent.display()),
            ));
        }
    }
    match engine.save_result(&job.output) {
        Ok(()) => JobResult::Saved(job.output.clone()),
        Err(err) => JobResult::Failed(err),
    }
}

#[cfg(test)]
#[path = "batch_tests.rs"]
mod tests;
