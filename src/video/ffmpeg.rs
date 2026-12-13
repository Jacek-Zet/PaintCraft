//! ffmpeg / ffprobe integration for the video pipeline.
//!
//! Everything is passed as process arguments, never through a shell, so paths
//! with spaces or Polish characters are safe. On Windows the child processes
//! are created without a console window.

use crate::i18n;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub(super) enum StepError {
    Cancelled,
    Failed(String),
}

#[cfg(windows)]
pub(super) fn no_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
pub(super) fn no_window(_cmd: &mut Command) {}

pub(super) fn tool(name: &str) -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let local = dir.join(format!("{name}.exe"));
            if local.is_file() {
                return local;
            }
        }
    }
    PathBuf::from(name)
}

pub(super) fn tail(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return "brak komunikatu".to_string();
    }
    let mut start = trimmed.len().saturating_sub(700);
    while start < trimmed.len() && !trimmed.is_char_boundary(start) {
        start += 1;
    }
    trimmed[start..].replace('\n', " | ")
}

fn scale_filter(side: u32) -> String {
    let side = side.clamp(64, 3840);
    format!(
        "scale=w='min(iw,{side})':h='min(ih,{side})':force_original_aspect_ratio=decrease:force_divisible_by=2,setsar=1"
    )
}

pub(super) fn extract(
    clip: &Path,
    dir: &Path,
    fps: u32,
    side: u32,
    preview: Option<f64>,
    cancel: &AtomicBool,
) -> Result<(), StepError> {
    let filter = format!("fps={},{}", fps.max(1), scale_filter(side));
    let pattern = dir.join("%06d.png");
    let mut cmd = Command::new(tool("ffmpeg"));
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostats", "-y", "-i"])
        .arg(clip);
    if let Some(secs) = preview {
        cmd.args(["-t"]).arg(format!("{secs:.3}"));
    }
    cmd.args(["-map", "0:V:0", "-an", "-vf", &filter, "-start_number", "0"])
        .arg(&pattern);
    run(cmd, cancel)
}

pub(super) fn encode(
    frames: &Path,
    clip: &Path,
    fps: u32,
    audio: bool,
    preview: Option<f64>,
    output: &Path,
    cancel: &AtomicBool,
) -> Result<(), StepError> {
    let pattern = frames.join("%06d.png");
    let mut cmd = Command::new(tool("ffmpeg"));
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostats",
        "-y",
        "-framerate",
    ])
    .arg(fps.max(1).to_string())
    .args(["-start_number", "0", "-i"])
    .arg(&pattern)
    .args(["-i"])
    .arg(clip)
    .args(["-map", "0:v:0"]);
    if audio {
        cmd.args(["-map", "1:a:0"]);
    }
    cmd.args([
        "-c:v",
        "libx264",
        "-preset",
        "medium",
        "-crf",
        "18",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
    ]);
    if audio {
        cmd.args(["-c:a", "aac", "-b:a", "192k"]);
    } else {
        cmd.arg("-an");
    }
    if let Some(secs) = preview {
        cmd.args(["-t"]).arg(format!("{secs:.3}"));
    }
    cmd.arg(output);
    run(cmd, cancel)
}

pub(super) fn extract_still(
    clip: &Path,
    at_secs: f64,
    side: u32,
    output: &Path,
) -> Result<(), String> {
    let filter = scale_filter(side);
    let mut cmd = Command::new(tool("ffmpeg"));
    no_window(&mut cmd);
    let result = cmd
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-nostats",
            "-y",
            "-ss",
        ])
        .arg(format!("{at_secs:.3}"))
        .args(["-i"])
        .arg(clip)
        .args(["-frames:v", "1", "-vf", &filter, "-an"])
        .arg(output)
        .output()
        .map_err(|e| {
            i18n::trf(
                || {
                    format!(
                        "Nie można uruchomić ffmpeg: {e}. Zainstaluj ffmpeg i dodaj go do PATH."
                    )
                },
                || format!("Cannot start ffmpeg: {e}. Install ffmpeg and add it to PATH."),
            )
        })?;
    if result.status.success() {
        Ok(())
    } else {
        Err(i18n::trf(
            || {
                format!(
                    "Nie można wyciągnąć klatki: {}",
                    tail(&String::from_utf8_lossy(&result.stderr))
                )
            },
            || {
                format!(
                    "Cannot extract the frame: {}",
                    tail(&String::from_utf8_lossy(&result.stderr))
                )
            },
        ))
    }
}

fn run(mut cmd: Command, cancel: &AtomicBool) -> Result<(), StepError> {
    no_window(&mut cmd);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| {
        StepError::Failed(i18n::trf(
            || format!("Nie można uruchomić ffmpeg: {e}. Zainstaluj ffmpeg i dodaj go do PATH."),
            || format!("Cannot start ffmpeg: {e}. Install ffmpeg and add it to PATH."),
        ))
    })?;
    let stderr = child.stderr.take();
    let reader = stderr.map(|mut stream| {
        std::thread::spawn(move || {
            let mut text = String::new();
            let _ = stream.read_to_string(&mut text);
            text
        })
    });

    loop {
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            if let Some(reader) = reader {
                let _ = reader.join();
            }
            return Err(StepError::Cancelled);
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let text = reader.and_then(|r| r.join().ok()).unwrap_or_default();
                if status.success() {
                    return Ok(());
                }
                return Err(StepError::Failed(format!("ffmpeg: {}", tail(&text))));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(120)),
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                if let Some(reader) = reader {
                    let _ = reader.join();
                }
                return Err(StepError::Failed(i18n::trf(
                    || format!("Błąd procesu ffmpeg: {err}"),
                    || format!("ffmpeg process error: {err}"),
                )));
            }
        }
    }
}
