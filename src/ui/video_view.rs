//! Video tab: pick a clip, choose sampling/quality, preview five seconds or
//! render the whole clip, with live progress and cancellation.

mod actions;
mod form;
mod status;

use super::{theme, PainterApp};
use crate::i18n;
use crate::presets::PaintStyle;
use crate::video::{self, VideoEvent, VideoPhase, VideoProbe};
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

/// Settings that a preview was rendered with. A full render is only unlocked
/// when the clip, sampling, size and style still match this snapshot.
#[derive(Clone, PartialEq)]
pub(crate) struct PreviewKey {
    pub clip: PathBuf,
    pub fps: u32,
    pub max_side: u32,
    pub style: PaintStyle,
}

pub(crate) struct VideoState {
    pub clip: Option<PathBuf>,
    pub probe: Option<VideoProbe>,
    pub fps: u32,
    pub max_side: u32,
    pub audio: bool,
    pub keep_frames: bool,
    pub running: bool,
    pub phase: VideoPhase,
    pub completed: usize,
    pub total: usize,
    pub log: Vec<String>,
    pub handle: Option<video::VideoHandle>,
    pub last_output: Option<PathBuf>,
    pub last_cancelled: bool,
    pub preview_for: Option<PreviewKey>,
    pub previewing: bool,
    pub preview_pending: Option<PreviewKey>,
}

impl Default for VideoState {
    fn default() -> Self {
        Self {
            clip: None,
            probe: None,
            fps: video::DEFAULT_FPS,
            max_side: video::DEFAULT_MAX_SIDE,
            audio: true,
            keep_frames: false,
            running: false,
            phase: VideoPhase::Idle,
            completed: 0,
            total: 0,
            log: Vec::new(),
            handle: None,
            last_output: None,
            last_cancelled: false,
            preview_for: None,
            previewing: false,
            preview_pending: None,
        }
    }
}

pub(crate) fn poll(app: &mut PainterApp) {
    let Some(handle) = app.video.handle.take() else {
        return;
    };
    let mut finished = false;
    loop {
        match handle.events.try_recv() {
            Ok(VideoEvent::Phase(phase)) => app.video.phase = phase,
            Ok(VideoEvent::Painting {
                completed,
                total,
                label,
            }) => {
                app.video.completed = completed;
                app.video.total = total;
                app.video.log.push(format!("[{completed}/{total}] {label}"));
            }
            Ok(VideoEvent::Log(line)) => app.video.log.push(line),
            Ok(VideoEvent::Finished {
                output,
                frames,
                cancelled,
            }) => {
                finished = true;
                app.video.running = false;
                app.video.phase = VideoPhase::Done;
                app.video.last_cancelled = cancelled;
                if !cancelled && app.video.previewing {
                    app.video.preview_for = app.video.preview_pending.take();
                }
                app.video.previewing = false;
                app.video.preview_pending = None;
                if cancelled {
                    app.video.log.push(
                        i18n::tr("Render wideo anulowany.", "Video render cancelled.").to_string(),
                    );
                    app.set_status(
                        i18n::tr("Render wideo anulowany.", "Video render cancelled."),
                        false,
                    );
                } else {
                    app.video.last_output = Some(output.clone());
                    app.video.log.push(i18n::trf(
                        || format!("Zapisano {frames} klatek: {}", output.display()),
                        || format!("Saved {frames} frames: {}", output.display()),
                    ));
                    app.set_status(
                        i18n::trf(
                            || format!("Zapisano klip: {}", output.display()),
                            || format!("Saved clip: {}", output.display()),
                        ),
                        false,
                    );
                }
            }
            Ok(VideoEvent::Failed(err)) => {
                finished = true;
                app.video.running = false;
                app.video.phase = VideoPhase::Done;
                app.video.previewing = false;
                app.video.preview_pending = None;
                app.video.log.push(i18n::trf(
                    || format!("BŁĄD: {err}"),
                    || format!("ERROR: {err}"),
                ));
                app.set_status(err, true);
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => {
                if app.video.running {
                    app.video.running = false;
                    app.video.phase = VideoPhase::Done;
                    app.video.previewing = false;
                    app.video.preview_pending = None;
                    app.video.log.push(
                        i18n::tr(
                            "Robotnik wideo zakończył się nieoczekiwanie.",
                            "The video worker ended unexpectedly.",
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
        app.video.handle = Some(handle);
    }
    if app.video.log.len() > 300 {
        let drop = app.video.log.len() - 300;
        app.video.log.drain(0..drop);
    }
}

pub(crate) fn show(app: &mut PainterApp, ctx: &egui::Context) {
    egui::CentralPanel::default()
        .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(18.0, 14.0)))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.heading(i18n::tr("Przerysowanie klipu", "Clip repainting"));
                    ui.label(
                        egui::RichText::new(i18n::tr(
                            "Klip → klatki (ffmpeg) → jeden styl → nowy MP4 z oryginalnym dźwiękiem.",
                            "Clip → frames (ffmpeg) → one style → a new MP4 with the original audio.",
                        ))
                        .small()
                        .color(theme::MUTED),
                    );
                    ui.add_space(8.0);
                    form::clip_card(app, ui);
                    ui.add_space(6.0);
                    form::settings(app, ui);
                    ui.add_space(6.0);
                    form::warning(ui);
                    ui.add_space(6.0);
                    actions::show(app, ui);
                    ui.add_space(6.0);
                    status::progress(app, ui);
                    status::log(app, ui);
                });
        });
    if app.video.running {
        ctx.request_repaint_after(Duration::from_millis(150));
    }
}
