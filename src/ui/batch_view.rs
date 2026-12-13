//! Batch tab entry point: shared state, event polling and panel composition.

use super::{batch_options, batch_queue, PainterApp};
use crate::batch::{BatchEvent, BatchHandle};
use crate::i18n;
use eframe::egui;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SLEEP_DELAY: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum OutputMode {
    /// `<source folder>/<subfolder>/<stem>.png` — the default, keeps results
    /// next to the photos and never renames them.
    #[default]
    NextToSource,
    /// A single custom root chosen by the user.
    CustomDir,
}

pub(crate) struct BatchState {
    pub sources: Vec<PathBuf>,
    pub save_mode: OutputMode,
    pub subfolder: String,
    pub output_dir: String,
    pub last_root: Option<PathBuf>,
    pub max_side: u32,
    pub handle: Option<BatchHandle>,
    pub running: bool,
    pub total: usize,
    pub completed: usize,
    pub log: Vec<String>,
    pub saved: Vec<PathBuf>,
    pub errors: Vec<String>,
    pub cancelled: bool,
    /// Suspend the machine after the batch, with a short cancellable delay.
    pub sleep_after: bool,
    pub sleep_at: Option<Instant>,
    /// Set when the user opts out of a pending countdown.
    pub sleep_cancel: Option<Arc<AtomicBool>>,
    pub sleep_rx: Option<Receiver<Result<(), String>>>,
    /// Video-frame mode: render only every Nth source into `KEYFRAMES`.
    pub keyframes: bool,
    pub keyframe_interval: usize,
}

impl Default for BatchState {
    fn default() -> Self {
        Self {
            sources: Vec::new(),
            save_mode: OutputMode::NextToSource,
            subfolder: i18n::tr("Przemalowane", "Repainted").to_string(),
            output_dir: "output".to_string(),
            last_root: None,
            max_side: crate::engine::DEFAULT_MAX_SIDE,
            handle: None,
            running: false,
            total: 0,
            completed: 0,
            log: Vec::new(),
            saved: Vec::new(),
            errors: Vec::new(),
            cancelled: false,
            sleep_after: false,
            sleep_at: None,
            sleep_cancel: None,
            sleep_rx: None,
            keyframes: false,
            keyframe_interval: 5,
        }
    }
}

impl BatchState {
    /// Sampling step: one for a normal batch, N for keyframes.
    pub(crate) fn step(&self) -> usize {
        if self.keyframes {
            self.keyframe_interval.max(1)
        } else {
            1
        }
    }

    /// Every source index for a normal batch, every Nth for keyframes.
    pub(crate) fn selected_indices(&self) -> Vec<usize> {
        crate::batch::keyframe_indices(self.sources.len(), self.step())
    }

    pub(crate) fn selected_count(&self) -> usize {
        if self.sources.is_empty() {
            0
        } else {
            (self.sources.len() + self.step() - 1) / self.step()
        }
    }

    pub(crate) fn is_keyframe(&self, index: usize) -> bool {
        !self.keyframes || index % self.step() == 0
    }
}

/// Drain channel events. Called every frame, even on the Studio tab, so a
/// running batch keeps reporting while the user inspects another view.
pub(crate) fn poll(app: &mut PainterApp) {
    poll_sleep(app);
    let Some(handle) = app.batch.handle.take() else {
        return;
    };
    let mut finished = false;
    loop {
        match handle.events.try_recv() {
            Ok(BatchEvent::Started { total }) => {
                app.batch.total = total;
                app.batch.completed = 0;
                app.batch.log.push(i18n::trf(
                    || format!("Start: {total} zadań."),
                    || format!("Start: {total} jobs."),
                ));
            }
            Ok(BatchEvent::Progress {
                completed,
                total,
                label,
            }) => {
                app.batch.completed = completed;
                app.batch.total = total;
                app.batch.log.push(format!("[{completed}/{total}] {label}"));
            }
            Ok(BatchEvent::Finished {
                completed,
                total,
                cancelled,
                saved,
                errors,
            }) => {
                finished = true;
                app.batch.running = false;
                app.batch.completed = completed;
                app.batch.total = total;
                app.batch.cancelled = cancelled;
                app.batch.saved = saved;
                app.batch.errors = errors;
                app.batch.log.push(if cancelled {
                    i18n::trf(
                        || format!("Anulowano po {completed}/{total}."),
                        || format!("Cancelled after {completed}/{total}."),
                    )
                } else {
                    i18n::trf(
                        || format!("Zakończono: zapisano {completed} z {total}."),
                        || format!("Finished: saved {completed} of {total}."),
                    )
                });
                for err in &app.batch.errors {
                    app.batch.log.push(i18n::trf(
                        || format!("BŁĄD: {err}"),
                        || format!("ERROR: {err}"),
                    ));
                }
                if cancelled {
                    cancel_sleep(app);
                } else if app.batch.sleep_after {
                    schedule_sleep(app);
                }
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => {
                if !finished {
                    app.batch.running = false;
                    app.batch.log.push(
                        i18n::tr(
                            "Robotnik zakończył się nieoczekiwanie.",
                            "The worker ended unexpectedly.",
                        )
                        .to_string(),
                    );
                }
                finished = true;
                break;
            }
        }
    }
    if !finished {
        app.batch.handle = Some(handle);
    }
    if app.batch.log.len() > 400 {
        let drop = app.batch.log.len() - 400;
        app.batch.log.drain(0..drop);
    }
}

/// Countdown runs on its own thread: a repaint-driven timer would stop when the
/// window is minimized, exactly when sleeping matters most. `poll` only collects
/// the outcome for the log and the checkbox state.
fn schedule_sleep(app: &mut PainterApp) {
    cancel_sleep(app);
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&cancel);
    let (tx, rx) = mpsc::channel();
    app.batch.sleep_cancel = Some(cancel);
    app.batch.sleep_rx = Some(rx);
    app.batch.sleep_at = Some(Instant::now() + SLEEP_DELAY);
    app.batch.log.push(
        i18n::tr(
            "Komputer uśnie za 5 s — odznacz opcję, aby anulować.",
            "The computer will sleep in 5 s — uncheck the option to cancel.",
        )
        .to_string(),
    );
    std::thread::spawn(move || {
        let deadline = Instant::now() + SLEEP_DELAY;
        while Instant::now() < deadline {
            if flag.load(Ordering::Relaxed) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        if flag.load(Ordering::Relaxed) {
            return;
        }
        let _ = tx.send(crate::power::sleep_machine());
    });
}

/// Abort a pending countdown: the user unchecked the option or started a new
/// batch before the delay elapsed.
pub(crate) fn cancel_sleep(app: &mut PainterApp) {
    if let Some(flag) = app.batch.sleep_cancel.take() {
        flag.store(true, Ordering::Relaxed);
    }
    app.batch.sleep_rx = None;
    app.batch.sleep_at = None;
}

fn poll_sleep(app: &mut PainterApp) {
    let Some(rx) = app.batch.sleep_rx.as_ref() else {
        return;
    };
    match rx.try_recv() {
        Ok(Ok(())) => {
            app.batch.log.push(
                i18n::tr("Usypianie komputera…", "Putting the computer to sleep…").to_string(),
            );
            app.batch.sleep_rx = None;
            app.batch.sleep_cancel = None;
            app.batch.sleep_at = None;
        }
        Ok(Err(err)) => {
            app.batch.log.push(i18n::trf(
                || format!("BŁĄD usypiania: {err}"),
                || format!("SLEEP ERROR: {err}"),
            ));
            app.batch.sleep_after = false;
            app.batch.sleep_rx = None;
            app.batch.sleep_cancel = None;
            app.batch.sleep_at = None;
        }
        Err(TryRecvError::Empty) => {}
        Err(TryRecvError::Disconnected) => {
            app.batch.sleep_rx = None;
            app.batch.sleep_cancel = None;
            app.batch.sleep_at = None;
        }
    }
}

pub(crate) fn show(app: &mut PainterApp, ctx: &egui::Context) {
    batch_queue::panel(app, ctx);
    egui::CentralPanel::default().show(ctx, |ui| batch_options::panel(app, ui));

    if app.batch.running {
        ctx.request_repaint_after(Duration::from_millis(120));
    }
}
