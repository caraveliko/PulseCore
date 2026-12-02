// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use tempfile::TempDir;

use super::range::{parse_byte_range, serve_video_with_range, ByteRange};
use super::resolver::{validate_authorized_video_path_sync, ResolveMediaError};
use super::subtitles::{discover_companion_subtitles_sync, srt_to_webvtt};
use super::transcode::{build_ffmpeg_args, AudioTrackInfo, MediaProbeSummary, TranscodeOptions};

#[test]
fn test_parse_byte_range_cases() {
    assert_eq!(
        parse_byte_range("bytes=0-99", 1000),
        Some(ByteRange { start: 0, end: 99 })
    );
    assert_eq!(
        parse_byte_range("bytes=500-", 1000),
        Some(ByteRange {
            start: 500,
            end: 999
        })
    );
    assert_eq!(
        parse_byte_range("bytes=-200", 1000),
        Some(ByteRange {
            start: 800,
            end: 999
        })
    );
    assert_eq!(
        parse_byte_range("bytes=900-5000", 1000),
        Some(ByteRange {
            start: 900,
            end: 999
        })
    );
    assert_eq!(parse_byte_range("bytes=1000-", 1000), None);
    assert_eq!(parse_byte_range("bytes=500-400", 1000), None);
    assert_eq!(parse_byte_range("bytes=0-10", 0), None);
    assert_eq!(parse_byte_range("items=0-10", 1000), None);
}

#[test]
fn test_srt_to_webvtt_conversion() {
    let srt = "\u{feff}1\r\n00:00:01,500 --> 00:00:04,250\r\nHola mundo\r\n\r\n2\r\n00:01:00,000 --> 00:01:02,100\r\nSegunda línea\r\n";
    let vtt = srt_to_webvtt(srt.as_bytes());
    assert!(vtt.starts_with("WEBVTT\n\n"));
    assert!(vtt.contains("00:00:01.500 --> 00:00:04.250"));
    assert!(vtt.contains("00:01:00.000 --> 00:01:02.100"));
    assert!(!vtt.contains('\r'));
}

#[test]
fn test_discover_companion_subtitles_sync() {
    let dir = TempDir::new().unwrap();
    let video = dir.path().join("Pelicula (2025).mp4");
    std::fs::write(&video, b"fake").unwrap();
    std::fs::write(dir.path().join("Pelicula (2025).en.srt"), b"1").unwrap();
    std::fs::write(dir.path().join("Pelicula (2025).es.srt"), b"1").unwrap();
    std::fs::write(dir.path().join("OtraPelicula.es.srt"), b"1").unwrap();

    let tracks = discover_companion_subtitles_sync(&video);
    assert_eq!(tracks.len(), 2);
    // Español debe ir primero.
    assert_eq!(tracks[0].lang, "es");
    assert_eq!(tracks[0].label, "Español");
    assert_eq!(tracks[1].lang, "en");
    assert_eq!(tracks[1].label, "Inglés");
}

#[test]
fn test_validate_authorized_video_path_security() {
    let auth_dir = TempDir::new().unwrap();
    let outside_dir = TempDir::new().unwrap();

    let valid_video = auth_dir.path().join("demo.mp4");
    let invalid_ext = auth_dir.path().join("notas.txt");
    let outside_video = outside_dir.path().join("secreto.mp4");
    std::fs::write(&valid_video, b"0000").unwrap();
    std::fs::write(&invalid_ext, b"hola").unwrap();
    std::fs::write(&outside_video, b"0000").unwrap();

    let roots = vec![auth_dir.path().to_path_buf()];

    assert!(validate_authorized_video_path_sync(&valid_video, &roots).is_ok());
    assert!(matches!(
        validate_authorized_video_path_sync(&invalid_ext, &roots),
        Err(ResolveMediaError::UnsupportedMedia)
    ));
    assert!(matches!(
        validate_authorized_video_path_sync(&outside_video, &roots),
        Err(ResolveMediaError::Forbidden)
    ));
    let traversal = auth_dir.path().join("..").join("demo.mp4");
    assert!(matches!(
        validate_authorized_video_path_sync(&traversal, &roots),
        Err(ResolveMediaError::Forbidden)
    ));
}

#[tokio::test]
async fn test_serve_video_with_range_partial_and_invalid() {
    let dir = TempDir::new().unwrap();
    let video = dir.path().join("clip.mp4");
    std::fs::write(&video, b"0123456789ABCDEF").unwrap();

    let mut headers = HeaderMap::new();
    headers.insert(header::RANGE, HeaderValue::from_static("bytes=4-9"));
    let resp = serve_video_with_range(&video, 16, &headers).await;
    assert_eq!(resp.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        resp.headers().get(header::CONTENT_RANGE).unwrap(),
        "bytes 4-9/16"
    );
    assert_eq!(resp.headers().get(header::CONTENT_LENGTH).unwrap(), "6");
    let body = axum::body::to_bytes(resp.into_body(), 1024).await.unwrap();
    assert_eq!(&body[..], b"456789");

    let mut bad_headers = HeaderMap::new();
    bad_headers.insert(header::RANGE, HeaderValue::from_static("bytes=99-120"));
    let bad_resp = serve_video_with_range(&video, 16, &bad_headers).await;
    assert_eq!(bad_resp.status(), StatusCode::RANGE_NOT_SATISFIABLE);
}

#[test]
fn test_build_ffmpeg_args_hw_sw_and_multiaudio() {
    let probe = MediaProbeSummary {
        native_playable: false,
        ffmpeg_available: true,
        duration_seconds: Some(120.0),
        video_codec: Some("hevc".to_string()),
        audio_codec: Some("ac3".to_string()),
        audio_tracks: vec![
            AudioTrackInfo {
                index: 0,
                lang: "eng".to_string(),
                title: String::new(),
                codec: "ac3".to_string(),
                channels: 6,
                label: "Inglés #1 (AC3 5.1)".to_string(),
            },
            AudioTrackInfo {
                index: 1,
                lang: "spa".to_string(),
                title: String::new(),
                codec: "aac".to_string(),
                channels: 2,
                label: "Español #2 (AAC 2.0)".to_string(),
            },
        ],
    };

    let vaapi_args = build_ffmpeg_args(
        std::path::Path::new("/tmp/movie.mkv"),
        &probe,
        &TranscodeOptions {
            start_seconds: Some(42.5),
            audio_track_index: Some(1),
            accel_mode: "vaapi".to_string(),
            max_quality: "720p".to_string(),
        },
    );
    assert!(vaapi_args.contains(&"-vaapi_device".to_string()));
    assert!(vaapi_args.contains(&"h264_vaapi".to_string()));
    assert!(vaapi_args.contains(&"0:a:1?".to_string()));
    assert!(vaapi_args.contains(&"copy".to_string()));

    let sw_args = build_ffmpeg_args(
        std::path::Path::new("/tmp/movie.mkv"),
        &probe,
        &TranscodeOptions {
            start_seconds: None,
            audio_track_index: Some(0),
            accel_mode: "software".to_string(),
            max_quality: "original".to_string(),
        },
    );
    assert!(sw_args.contains(&"libx264".to_string()));
    assert!(sw_args.contains(&"-threads".to_string()));
    assert!(sw_args.contains(&"aac".to_string()));
}

#[test]
fn test_playback_state_sqlite_roundtrip() {
    let db = mule_core::Database::open_in_memory().unwrap();
    let rec = mule_core::persistence::sqlite::media::PlaybackState {
        source_kind: "movie".to_string(),
        item_id: "mov-123".to_string(),
        position_seconds: 1234.5,
        duration_seconds: 5400.0,
        audio_track_index: Some(1),
        subtitle_track_id: Some("Pelicula.es.srt".to_string()),
        subtitle_offset_ms: -500,
        completed: false,
        updated_at: 99999,
    };
    db.upsert_playback_state(&rec).unwrap();
    let loaded = db.get_playback_state("movie", "mov-123").unwrap().unwrap();
    assert!((loaded.position_seconds - 1234.5).abs() < 0.01);
    assert_eq!(loaded.audio_track_index, Some(1));
    assert_eq!(loaded.subtitle_track_id.as_deref(), Some("Pelicula.es.srt"));
    assert_eq!(loaded.subtitle_offset_ms, -500);
    assert!(!loaded.completed);
}
