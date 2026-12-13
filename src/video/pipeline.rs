//! Pipeline worker: extract, paint through the batch engine, encode and copy
//! the final MP4. Kept separate so the public video API stays readable.

use super::ffmpeg::{self, StepError};
use super::{frames_root, now_millis, VideoEvent, VideoOptions, VideoPhase};
use crate::batch::{start_batch, BatchEvent, BatchJob, BatchOptions};
use crate::i18n;
use crate::presets::PaintStyle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

pub(super) fn run_pipeline(
    options: VideoOptions,
    style: PaintStyle,
    cancel: Arc<AtomicBool>,
    tx: Sender<VideoEvent>,
) {
    let work = work_dir(&options);
    let frames_dir = work.join("zrodlo");
    let painted_dir = work.join("malowane");
    if options.keep_frames && work.exists() {
        let _ = std::fs::remove_dir_all(&work);
    }
    if let Err(err) =
        std::fs::create_dir_all(&frames_dir).and_then(|_| std::fs::create_dir_all(&painted_dir))
    {
        fail(
            &tx,
            i18n::trf(
                || format!("Nie można utworzyć folderu roboczego: {err}"),
                || format!("Cannot create the working folder: {err}"),
            ),
            &work,
            options.keep_frames,
        );
        return;
    }
    let _ = tx.send(VideoEvent::Log(i18n::trf(
        || format!("Klatki robocze: {}", work.display()),
        || format!("Working frames: {}", work.display()),
    )));

    let _ = tx.send(VideoEvent::Phase(VideoPhase::Extracting));
    match ffmpeg::extract(
        &options.clip,
        &frames_dir,
        options.fps,
        options.max_side,
        options.preview_secs,
        &cancel,
    ) {
        Ok(()) => {}
        Err(StepError::Cancelled) => {
            cancelled(&tx, &options, &work);
            return;
        }
        Err(StepError::Failed(err)) => {
            fail(
                &tx,
                i18n::trf(
                    || format!("Rozkładanie klipu nie powiodło się: {err}"),
                    || format!("Clip extraction failed: {err}"),
                ),
                &work,
                options.keep_frames,
            );
            return;
        }
    }

    let mut frames: Vec<PathBuf> = match std::fs::read_dir(&frames_dir) {
        Ok(entries) => entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("png"))
                    .unwrap_or(false)
            })
            .collect(),
        Err(err) => {
            fail(
                &tx,
                i18n::trf(
                    || format!("Nie można odczytać klatek: {err}"),
                    || format!("Cannot read the frames: {err}"),
                ),
                &work,
                options.keep_frames,
            );
            return;
        }
    };
    frames.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    if frames.is_empty() {
        fail(
            &tx,
            i18n::tr(
                "ffmpeg nie wyciągnął żadnej klatki.",
                "ffmpeg extracted no frames.",
            )
            .to_string(),
            &work,
            options.keep_frames,
        );
        return;
    }
    let frame_total = frames.len();
    let _ = tx.send(VideoEvent::Log(i18n::trf(
        || format!("Wyciągnięto {frame_total} klatek."),
        || format!("Extracted {frame_total} frames."),
    )));

    let jobs: Vec<BatchJob> = frames
        .iter()
        .map(|source| BatchJob {
            source: source.clone(),
            style: style.clone(),
            output: painted_dir.join(source.file_name().unwrap_or_default()),
        })
        .collect();
    let batch = start_batch(
        jobs,
        BatchOptions {
            max_side: options.max_side.max(64),
        },
    );
    let _ = tx.send(VideoEvent::Phase(VideoPhase::Painting));
    loop {
        if cancel.load(Ordering::SeqCst) {
            batch.cancel();
        }
        match batch.events.recv_timeout(Duration::from_millis(200)) {
            Ok(BatchEvent::Started { total }) => {
                let _ = tx.send(VideoEvent::Log(i18n::trf(
                    || format!("Malowanie: {total} klatek."),
                    || format!("Painting: {total} frames."),
                )));
            }
            Ok(BatchEvent::Progress {
                completed,
                total,
                label,
            }) => {
                let _ = tx.send(VideoEvent::Painting {
                    completed,
                    total,
                    label,
                });
            }
            Ok(BatchEvent::Finished {
                completed,
                total,
                cancelled: batch_cancelled,
                saved,
                errors,
            }) => {
                if batch_cancelled || cancel.load(Ordering::SeqCst) {
                    cancelled(&tx, &options, &work);
                    return;
                }
                if !errors.is_empty() {
                    fail(
                        &tx,
                        i18n::trf(
                            || format!("Błąd malowania: {}", errors.join(" | ")),
                            || format!("Painting error: {}", errors.join(" | ")),
                        ),
                        &work,
                        options.keep_frames,
                    );
                    return;
                }
                if saved.len() != total || completed != total {
                    fail(
                        &tx,
                        i18n::trf(
                            || format!("Przemalowano {completed} z {total} klatek."),
                            || format!("Repainted {completed} of {total} frames."),
                        ),
                        &work,
                        options.keep_frames,
                    );
                    return;
                }
                break;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                fail(
                    &tx,
                    i18n::tr(
                        "Robotnik malowania zakończył się nieoczekiwanie.",
                        "The painting worker ended unexpectedly.",
                    )
                    .to_string(),
                    &work,
                    options.keep_frames,
                );
                return;
            }
        }
    }
    if cancel.load(Ordering::SeqCst) {
        cancelled(&tx, &options, &work);
        return;
    }

    let _ = tx.send(VideoEvent::Phase(VideoPhase::Encoding));
    let temp_mp4 = work.join("wynik.mp4");
    match ffmpeg::encode(
        &painted_dir,
        &options.clip,
        options.fps,
        options.audio,
        options.preview_secs,
        &temp_mp4,
        &cancel,
    ) {
        Ok(()) => {}
        Err(StepError::Cancelled) => {
            let _ = std::fs::remove_file(&temp_mp4);
            cancelled(&tx, &options, &work);
            return;
        }
        Err(StepError::Failed(err)) => {
            let _ = std::fs::remove_file(&temp_mp4);
            fail(
                &tx,
                i18n::trf(
                    || format!("Sklejanie MP4 nie powiodło się: {err}"),
                    || format!("MP4 encoding failed: {err}"),
                ),
                &work,
                options.keep_frames,
            );
            return;
        }
    }
    if let Some(parent) = options.output.parent() {
        if let Err(err) = std::fs::create_dir_all(parent) {
            fail(
                &tx,
                i18n::trf(
                    || format!("Nie można utworzyć folderu wyniku: {err}"),
                    || format!("Cannot create the output folder: {err}"),
                ),
                &work,
                options.keep_frames,
            );
            return;
        }
    }
    if let Err(err) = std::fs::copy(&temp_mp4, &options.output) {
        fail(
            &tx,
            i18n::trf(
                || format!("Nie można zapisać {}: {err}", options.output.display()),
                || format!("Cannot save {}: {err}", options.output.display()),
            ),
            &work,
            options.keep_frames,
        );
        return;
    }
    let _ = std::fs::remove_file(&temp_mp4);
    let _ = tx.send(VideoEvent::Log(i18n::trf(
        || {
            format!(
                "Gotowe: {frame_total} klatek → {}",
                options.output.display()
            )
        },
        || format!("Done: {frame_total} frames → {}", options.output.display()),
    )));
    let _ = tx.send(VideoEvent::Finished {
        output: options.output.clone(),
        frames: frame_total,
        cancelled: false,
    });
    if !options.keep_frames {
        let _ = std::fs::remove_dir_all(&work);
    }
}

fn work_dir(options: &VideoOptions) -> PathBuf {
    if options.keep_frames {
        return frames_root(&options.clip);
    }
    std::env::temp_dir().join(format!(
        "paintcraft_video_{}_{}",
        std::process::id(),
        now_millis()
    ))
}

fn cancelled(tx: &Sender<VideoEvent>, options: &VideoOptions, work: &Path) {
    let _ = tx.send(VideoEvent::Finished {
        output: options.output.clone(),
        frames: 0,
        cancelled: true,
    });
    if !options.keep_frames {
        let _ = std::fs::remove_dir_all(work);
    }
}

fn fail(tx: &Sender<VideoEvent>, message: String, work: &Path, keep: bool) {
    let _ = tx.send(VideoEvent::Failed(message));
    if !keep {
        let _ = std::fs::remove_dir_all(work);
    }
}
