//! ffprobe JSON parsing: duration, display size (rotation-aware), source fps
//! and audio presence.

use super::ffmpeg::{no_window, tail, tool};
use super::VideoProbe;
use crate::i18n;
use std::path::Path;
use std::process::Command;

pub(super) fn probe(clip: &Path) -> Result<VideoProbe, String> {
    let mut cmd = Command::new(tool("ffprobe"));
    no_window(&mut cmd);
    let output = cmd
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(clip)
        .output()
        .map_err(|e| {
            i18n::trf(
                || {
                    format!(
                        "Nie można uruchomić ffprobe: {e}. Zainstaluj ffmpeg i dodaj go do PATH."
                    )
                },
                || format!("Cannot start ffprobe: {e}. Install ffmpeg and add it to PATH."),
            )
        })?;
    if !output.status.success() {
        return Err(i18n::trf(
            || {
                format!(
                    "ffprobe nie odczytał klipu: {}",
                    tail(&String::from_utf8_lossy(&output.stderr))
                )
            },
            || {
                format!(
                    "ffprobe could not read the clip: {}",
                    tail(&String::from_utf8_lossy(&output.stderr))
                )
            },
        ));
    }
    parse_probe(&output.stdout)
}

pub(super) fn parse_probe(bytes: &[u8]) -> Result<VideoProbe, String> {
    let root: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| {
        i18n::trf(
            || format!("Niepoprawny JSON z ffprobe: {e}"),
            || format!("Invalid JSON from ffprobe: {e}"),
        )
    })?;
    let streams = root
        .get("streams")
        .and_then(|v| v.as_array())
        .ok_or_else(|| {
            i18n::tr(
                "ffprobe nie zwrócił strumieni.",
                "ffprobe returned no streams.",
            )
            .to_string()
        })?;
    let video = streams
        .iter()
        .find(|stream| {
            stream.get("codec_type").and_then(|v| v.as_str()) == Some("video")
                && stream
                    .get("disposition")
                    .and_then(|d| d.get("attached_pic"))
                    .and_then(|v| v.as_u64())
                    != Some(1)
        })
        .ok_or_else(|| {
            i18n::tr(
                "Klip nie zawiera ścieżki wideo.",
                "The clip has no video stream.",
            )
            .to_string()
        })?;

    let mut width = video.get("width").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let mut height = video.get("height").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    if width == 0 || height == 0 {
        return Err(i18n::tr(
            "Nie można ustalić wymiarów klipu.",
            "Cannot determine the clip dimensions.",
        )
        .to_string());
    }
    if rotation(video).rem_euclid(180) != 0 {
        std::mem::swap(&mut width, &mut height);
    }

    let fps = parse_rate(video.get("avg_frame_rate").and_then(|v| v.as_str()))
        .or_else(|| parse_rate(video.get("r_frame_rate").and_then(|v| v.as_str())))
        .unwrap_or(0.0);
    let duration = root
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .or_else(|| {
            video
                .get("duration")
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<f64>().ok())
        })
        .unwrap_or(0.0);
    let audio = streams
        .iter()
        .any(|stream| stream.get("codec_type").and_then(|v| v.as_str()) == Some("audio"));
    Ok(VideoProbe {
        width,
        height,
        duration,
        fps,
        audio,
    })
}

fn rotation(stream: &serde_json::Value) -> i32 {
    if let Some(items) = stream.get("side_data_list").and_then(|v| v.as_array()) {
        for item in items {
            if let Some(value) = item.get("rotation").and_then(|v| v.as_f64()) {
                return value.round() as i32;
            }
        }
    }
    stream
        .get("tags")
        .and_then(|tags| tags.get("rotate"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0)
}

pub(super) fn parse_rate(text: Option<&str>) -> Option<f64> {
    let text = text?;
    let (num, den) = text.split_once('/')?;
    let num: f64 = num.parse().ok()?;
    let den: f64 = den.parse().ok()?;
    if num <= 0.0 || den <= 0.0 {
        None
    } else {
        Some(num / den)
    }
}
