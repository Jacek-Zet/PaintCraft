//! Video repaint pipeline: ffmpeg extracts frames, the batch engine paints them
//! with one tuned style and ffmpeg glues the result back into an MP4.
//!
//! The worker only talks to the GUI through [`VideoEvent`]s. Temporary frames
//! live outside the source folder and are removed after encoding; the source
//! clip is never modified.

mod ffmpeg;
mod pipeline;
mod probe;
#[cfg(test)]
#[path = "video_tests.rs"]
mod tests;

use crate::presets::PaintStyle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub const PREVIEW_SECS: f64 = 5.0;
pub const DEFAULT_FPS: u32 = 15;
pub const DEFAULT_MAX_SIDE: u32 = 1280;

#[derive(Clone, Debug)]
pub struct VideoProbe {
    pub width: u32,
    pub height: u32,
    pub duration: f64,
    pub fps: f64,
    pub audio: bool,
}

impl VideoProbe {
    pub fn size_label(&self) -> String {
        format!("{} × {}", self.width, self.height)
    }

    pub fn fps_label(&self) -> String {
        if self.fps > 0.5 {
            format!("{:.1} fps", self.fps)
        } else {
            "fps —".to_string()
        }
    }

    /// Rough count for the UI; the real number is known after extraction.
    pub fn frames_estimate(&self, fps: u32, preview_secs: Option<f64>) -> usize {
        let secs = match preview_secs {
            Some(limit) => self.duration.min(limit),
            None => self.duration,
        }
        .max(0.0);
        if secs <= 0.0 {
            0
        } else {
            ((secs * fps.max(1) as f64).ceil() as usize).max(1)
        }
    }
}

pub fn format_duration(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "—".to_string();
    }
    let total = secs.round() as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

pub fn output_path(clip: &Path, preview: bool) -> PathBuf {
    let stem = clip
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "klip".to_string());
    let suffix = if preview {
        "_paintcraft_podglad.mp4"
    } else {
        "_paintcraft.mp4"
    };
    clip.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!("{stem}{suffix}"))
}

/// Folder kept next to the clip when the user wants to inspect extracted and
/// painted frames.
pub fn frames_root(clip: &Path) -> PathBuf {
    let stem = clip
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "klip".to_string());
    clip.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!("{stem}_paintcraft_klatki"))
}

pub fn probe(clip: &Path) -> Result<VideoProbe, String> {
    probe::probe(clip)
}

/// Extract one representative still so the preset can be tuned in Studio.
pub fn grab_still(clip: &Path, duration: f64, max_side: u32) -> Result<PathBuf, String> {
    let at = if duration > 0.0 {
        (duration * 0.10).clamp(0.0, 5.0)
    } else {
        0.0
    };
    let path = std::env::temp_dir().join(format!(
        "paintcraft_still_{}_{}.png",
        std::process::id(),
        now_millis()
    ));
    ffmpeg::extract_still(clip, at, max_side, &path)?;
    Ok(path)
}

#[derive(Clone, Debug)]
pub struct VideoOptions {
    pub clip: PathBuf,
    pub output: PathBuf,
    pub fps: u32,
    pub max_side: u32,
    /// `Some(5.0)` renders only the first five seconds.
    pub preview_secs: Option<f64>,
    pub keep_frames: bool,
    pub audio: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VideoPhase {
    #[default]
    Idle,
    Extracting,
    Painting,
    Encoding,
    Done,
}

impl VideoPhase {
    pub fn label(self) -> &'static str {
        match self {
            VideoPhase::Idle => crate::i18n::tr("Gotowe do startu", "Ready to start"),
            VideoPhase::Extracting => {
                crate::i18n::tr("Rozkładanie klipu na klatki", "Extracting frames")
            }
            VideoPhase::Painting => crate::i18n::tr("Malowanie klatek", "Painting frames"),
            VideoPhase::Encoding => crate::i18n::tr("Sklejanie MP4", "Encoding MP4"),
            VideoPhase::Done => crate::i18n::tr("Gotowe", "Done"),
        }
    }
}

#[derive(Debug)]
pub enum VideoEvent {
    Phase(VideoPhase),
    Painting {
        completed: usize,
        total: usize,
        label: String,
    },
    Log(String),
    Finished {
        output: PathBuf,
        frames: usize,
        cancelled: bool,
    },
    Failed(String),
}

pub struct VideoHandle {
    pub events: Receiver<VideoEvent>,
    cancel: Arc<AtomicBool>,
}

impl VideoHandle {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
}

pub fn start_video(options: VideoOptions, style: PaintStyle) -> VideoHandle {
    let (tx, rx) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&cancel);
    std::thread::spawn(move || pipeline::run_pipeline(options, style, worker_cancel, tx));
    VideoHandle { events: rx, cancel }
}

pub(super) fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}
