use super::*;
use crate::presets::PaintStyle;
use std::time::Instant;

#[test]
fn probe_json_parses_rotation_and_audio() {
    let json = br#"{
        "streams": [
            {"codec_type":"video","width":1920,"height":1080,
             "avg_frame_rate":"30000/1001","duration":"12.5",
             "side_data_list":[{"rotation":-90}],
             "disposition":{"attached_pic":0}},
            {"codec_type":"audio"}
        ],
        "format":{"duration":"12.5"}
    }"#;
    let probe = probe::parse_probe(json).expect("probe");
    assert_eq!(probe.width, 1080);
    assert_eq!(probe.height, 1920);
    assert!((probe.fps - 29.97).abs() < 0.01);
    assert!(probe.audio);
    assert!((probe.duration - 12.5).abs() < 0.01);
}

#[test]
fn rate_parser_handles_fractions() {
    assert!((probe::parse_rate(Some("30000/1001")).unwrap() - 29.970).abs() < 0.01);
    assert_eq!(probe::parse_rate(Some("25/1")), Some(25.0));
    assert_eq!(probe::parse_rate(Some("0/0")), None);
    assert_eq!(probe::parse_rate(Some("foo")), None);
}

#[test]
fn tail_truncation_respects_utf8_boundaries() {
    let text = "ą".repeat(1000);
    let short = ffmpeg::tail(&text);
    assert!(short.chars().all(|ch| ch == 'ą'));
    assert!(short.len() <= 700);
    assert_eq!(ffmpeg::tail("  \n "), "brak komunikatu");
}

#[test]
fn duration_is_human_readable() {
    assert_eq!(format_duration(0.0), "—");
    assert_eq!(format_duration(5.4), "0:05");
    assert_eq!(format_duration(65.0), "1:05");
    assert_eq!(format_duration(3661.0), "1:01:01");
}

#[test]
fn output_names_keep_the_source_stem() {
    let clip = std::path::Path::new(r"C:\klipy\urlop.mp4");
    assert!(output_path(clip, false).ends_with("urlop_paintcraft.mp4"));
    assert!(output_path(clip, true).ends_with("urlop_paintcraft_podglad.mp4"));
    assert!(frames_root(clip).ends_with("urlop_paintcraft_klatki"));
}

#[test]
fn frame_estimate_respects_preview_and_fps() {
    let probe = VideoProbe {
        width: 1920,
        height: 1080,
        duration: 10.0,
        fps: 30.0,
        audio: false,
    };
    assert_eq!(probe.frames_estimate(15, None), 150);
    assert_eq!(probe.frames_estimate(15, Some(PREVIEW_SECS)), 75);
}

/// End-to-end smoke test: generate a tiny clip, extract, paint a few frames,
/// mux audio and verify the MP4 can be probed again. Ignored by default because
/// it needs ffmpeg on PATH.
#[test]
#[ignore]
fn qa_video_pipeline_end_to_end() {
    let dir = std::env::temp_dir().join(format!("paintcraft_video_qa_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let clip = dir.join("test.mp4");
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=24",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:sample_rate=44100",
            "-t",
            "1.5",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
        ])
        .arg(&clip)
        .status();
    let Ok(status) = status else {
        eprintln!("ffmpeg missing — skipping video QA");
        return;
    };
    assert!(status.success(), "could not generate test clip");
    let source = probe(&clip).expect("source probe");
    assert!(source.audio, "test clip should have audio");

    let output = dir.join("painted.mp4");
    let options = VideoOptions {
        clip,
        output: output.clone(),
        fps: 8,
        max_side: 160,
        preview_secs: Some(1.0),
        keep_frames: false,
        audio: true,
    };
    let handle = start_video(options, PaintStyle::default());
    let deadline = Instant::now() + std::time::Duration::from_secs(180);
    let mut finished = false;
    while Instant::now() < deadline {
        match handle
            .events
            .recv_timeout(std::time::Duration::from_millis(250))
        {
            Ok(VideoEvent::Finished {
                output: saved,
                frames,
                cancelled,
            }) => {
                assert!(!cancelled);
                assert!(frames > 0);
                assert_eq!(saved, output);
                assert!(saved.is_file(), "output video missing");
                finished = true;
                break;
            }
            Ok(VideoEvent::Failed(err)) => panic!("video pipeline failed: {err}"),
            Ok(_) => {}
            Err(_) => {}
        }
    }
    assert!(finished, "video pipeline timed out");
    let rendered = probe(&output).expect("output probe");
    assert!(rendered.width <= 160 && rendered.height <= 160);
    assert!(rendered.audio, "audio stream should survive");
    let _ = std::fs::remove_dir_all(&dir);
}
