// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

//! Respaldo automático con `ffmpeg` / `ffprobe` externo del sistema para contenedores
//! o códecs no reproducibles de forma nativa en el navegador (`.mkv`, `.avi`, HEVC, AC3/DTS),
//! con soporte multi-audio, limitación de calidad y aceleración por hardware o software.
//! No empaqueta códecs propietarios; delega íntegramente en el binario del sistema si existe.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use axum::{
    body::Body,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use bytes::Bytes;
use futures_util::stream;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};
use tokio::sync::OnceCell;

use super::ffmpeg_locator::resolve_media_binary;

/// Caché en memoria de los aceleradores hardware detectados por `ffmpeg -hwaccels`.
static HW_ACCELS_CACHE: OnceCell<Vec<String>> = OnceCell::const_new();

/// Tamaño de bloque leído desde la salida estándar de `ffmpeg` (64 KiB).
const FFMPEG_STREAM_CHUNK_BYTES: usize = 64 * 1024;

/// Tiempo máximo permitido para que `ffprobe` inspeccione un archivo local (ms).
const FFPROBE_TIMEOUT_MS: u64 = 4_000;

/// Tiempo máximo para consultar los aceleradores hardware de `ffmpeg` (ms).
const FFMPEG_HWACCEL_TIMEOUT_MS: u64 = 2_000;

/// Tasa de bits de audio AAC al transcodificar pistas incompatibles (AC3/DTS/TrueHD).
const TRANSCODE_AUDIO_BITRATE: &str = "192k";

/// Factor de calidad constante (CRF) para transcodificación H.264 rápida por software.
const TRANSCODE_VIDEO_CRF: &str = "23";

/// Número máximo de hilos de CPU en codificación por software para contener el consumo.
const SOFTWARE_TRANSCODE_THREADS: &str = "2";

/// Metadatos de una pista de audio detectada en el contenedor multimedia.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioTrackInfo {
    /// Índice relativo de pista de audio (`0`, `1`, ... para `-map 0:a:<index>`).
    pub index: usize,
    /// Código de idioma (p. ej. `"spa"`, `"eng"`, `"und"`).
    pub lang: String,
    /// Título descriptivo de la pista si existe en los metadatos.
    pub title: String,
    /// Códec de audio (`"aac"`, `"ac3"`, `"dts"`, etc.).
    pub codec: String,
    /// Número de canales de audio (`2`, `6`, etc.).
    pub channels: u32,
    /// Etiqueta legible para el selector del reproductor.
    pub label: String,
}

/// Resultado de la inspección de compatibilidad de un archivo de vídeo.
#[derive(Debug, Clone)]
pub struct MediaProbeSummary {
    /// `true` si el navegador puede reproducirlo directamente con HTTP `Range`.
    pub native_playable: bool,
    /// `true` si `ffmpeg` está disponible en el sistema como respaldo.
    pub ffmpeg_available: bool,
    /// Duración total en segundos si pudo determinarse.
    pub duration_seconds: Option<f64>,
    /// Códec de vídeo detectado (p. ej. `"h264"`, `"hevc"`).
    pub video_codec: Option<String>,
    /// Códec de audio principal detectado (p. ej. `"aac"`, `"ac3"`, `"dts"`).
    pub audio_codec: Option<String>,
    /// Lista completa de pistas de audio disponibles en el archivo.
    pub audio_tracks: Vec<AudioTrackInfo>,
}

/// Opciones de transcodificación / remuxado solicitadas para una reproducción.
#[derive(Debug, Clone)]
pub struct TranscodeOptions {
    pub start_seconds: Option<f64>,
    pub audio_track_index: Option<usize>,
    pub accel_mode: String,
    pub max_quality: String,
}

#[derive(Debug, Deserialize)]
struct FfprobeOutput {
    format: Option<FfprobeFormat>,
    streams: Option<Vec<FfprobeStream>>,
}

#[derive(Debug, Deserialize)]
struct FfprobeFormat {
    duration: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FfprobeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    channels: Option<u32>,
    tags: Option<FfprobeStreamTags>,
}

#[derive(Debug, Deserialize)]
struct FfprobeStreamTags {
    language: Option<String>,
    title: Option<String>,
}

/// Comprueba si `ffmpeg` está disponible en el sistema o rutas estándar.
pub async fn is_ffmpeg_available() -> bool {
    resolve_media_binary("ffmpeg").await.is_some()
}

/// Detecta los métodos de aceleración hardware anunciados por `ffmpeg -hwaccels` (resultado cacheado).
pub async fn detect_hw_accels() -> Vec<String> {
    let Some(ffmpeg_bin) = resolve_media_binary("ffmpeg").await else {
        return Vec::new();
    };
    HW_ACCELS_CACHE
        .get_or_init(|| async move {
            let fut = Command::new(&ffmpeg_bin)
                .args(["-hide_banner", "-hwaccels"])
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output();

            let Ok(Ok(output)) =
                tokio::time::timeout(Duration::from_millis(FFMPEG_HWACCEL_TIMEOUT_MS), fut).await
            else {
                return Vec::new();
            };
            if !output.status.success() {
                return Vec::new();
            }

            let text = String::from_utf8_lossy(&output.stdout);
            let mut accels = Vec::new();
            for line in text.lines() {
                let token = line.trim().to_ascii_lowercase();
                let mapped = match token.as_str() {
                    "vaapi" => Some("vaapi"),
                    "cuda" => Some("nvenc"),
                    "qsv" => Some("qsv"),
                    "v4l2m2m" => Some("v4l2m2m"),
                    _ => None,
                };
                if let Some(name) = mapped {
                    if !accels.iter().any(|existing: &String| existing == name) {
                        accels.push(name.to_string());
                    }
                }
            }
            accels
        })
        .await
        .clone()
}

/// Inspecciona el contenedor, códecs y pistas de audio del vídeo mediante `ffprobe`
/// (o mediante extensión si `ffprobe` no está instalado).
pub async fn probe_media_file(path: &Path) -> MediaProbeSummary {
    let ffmpeg_available = is_ffmpeg_available().await;
    let ext_native = is_container_browser_friendly(path);

    let Some(ffprobe_bin) = resolve_media_binary("ffprobe").await else {
        return MediaProbeSummary {
            native_playable: ext_native,
            ffmpeg_available,
            duration_seconds: None,
            video_codec: None,
            audio_codec: None,
            audio_tracks: Vec::new(),
        };
    };

    let probe_future = Command::new(&ffprobe_bin)
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();

    let Ok(Ok(output)) =
        tokio::time::timeout(Duration::from_millis(FFPROBE_TIMEOUT_MS), probe_future).await
    else {
        return MediaProbeSummary {
            native_playable: ext_native,
            ffmpeg_available,
            duration_seconds: None,
            video_codec: None,
            audio_codec: None,
            audio_tracks: Vec::new(),
        };
    };

    if !output.status.success() {
        return MediaProbeSummary {
            native_playable: ext_native,
            ffmpeg_available,
            duration_seconds: None,
            video_codec: None,
            audio_codec: None,
            audio_tracks: Vec::new(),
        };
    }

    let parsed: Option<FfprobeOutput> = serde_json::from_slice(&output.stdout).ok();
    let duration_seconds = parsed
        .as_ref()
        .and_then(|p| p.format.as_ref())
        .and_then(|f| f.duration.as_deref())
        .and_then(|d| d.parse::<f64>().ok())
        .filter(|d| d.is_finite() && *d > 0.0);

    let mut video_codec: Option<String> = None;
    let mut audio_codec: Option<String> = None;
    let mut audio_tracks: Vec<AudioTrackInfo> = Vec::new();

    if let Some(streams) = parsed.and_then(|p| p.streams) {
        for s in streams {
            match s.codec_type.as_deref() {
                Some("video") if video_codec.is_none() => {
                    video_codec = s.codec_name.map(|c| c.to_ascii_lowercase());
                }
                Some("audio") => {
                    let codec = s
                        .codec_name
                        .unwrap_or_else(|| "audio".to_string())
                        .to_ascii_lowercase();
                    if audio_codec.is_none() {
                        audio_codec = Some(codec.clone());
                    }
                    let lang = s
                        .tags
                        .as_ref()
                        .and_then(|t| t.language.as_deref())
                        .unwrap_or("und")
                        .to_ascii_lowercase();
                    let title = s
                        .tags
                        .as_ref()
                        .and_then(|t| t.title.as_deref())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    let channels = s.channels.unwrap_or(2);
                    let idx = audio_tracks.len();
                    let label = format_audio_track_label(idx, &lang, &title, &codec, channels);
                    audio_tracks.push(AudioTrackInfo {
                        index: idx,
                        lang,
                        title,
                        codec,
                        channels,
                        label,
                    });
                }
                _ => {}
            }
        }
    }

    let video_ok = video_codec
        .as_deref()
        .map(is_video_codec_browser_friendly)
        .unwrap_or(true);
    let audio_ok = audio_codec
        .as_deref()
        .map(is_audio_codec_browser_friendly)
        .unwrap_or(true);

    MediaProbeSummary {
        native_playable: ext_native && video_ok && audio_ok && audio_tracks.len() <= 1,
        ffmpeg_available,
        duration_seconds,
        video_codec,
        audio_codec,
        audio_tracks,
    }
}

fn format_audio_track_label(
    index: usize,
    lang: &str,
    title: &str,
    codec: &str,
    channels: u32,
) -> String {
    let lang_name = match lang {
        "es" | "spa" | "esp" => "Español",
        "en" | "eng" => "Inglés",
        "fr" | "fra" | "fre" => "Francés",
        "de" | "deu" | "ger" => "Alemán",
        "it" | "ita" => "Italiano",
        "pt" | "por" => "Portugués",
        "ja" | "jpn" => "Japonés",
        "und" | "" => "Pista",
        other => other,
    };
    let ch_label = match channels {
        1 => "1.0",
        2 => "2.0",
        6 => "5.1",
        8 => "7.1",
        _ => "",
    };
    let codec_upper = codec.to_ascii_uppercase();
    let base = if title.is_empty() {
        format!("{lang_name} #{}", index + 1)
    } else {
        format!("{lang_name} · {title}")
    };
    if ch_label.is_empty() {
        format!("{base} ({codec_upper})")
    } else {
        format!("{base} ({codec_upper} {ch_label})")
    }
}

fn is_container_browser_friendly(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref(),
        Some("mp4" | "m4v" | "webm" | "mov")
    )
}

fn is_video_codec_browser_friendly(codec: &str) -> bool {
    matches!(codec, "h264" | "avc1" | "vp8" | "vp9" | "av1")
}

fn is_audio_codec_browser_friendly(codec: &str) -> bool {
    matches!(codec, "aac" | "mp3" | "opus" | "vorbis" | "flac")
}

/// Construye la lista de argumentos de `ffmpeg` para remuxado o transcodificación HW/SW.
/// Función pura y comprobable en pruebas unitarias sin invocar procesos externos.
pub fn build_ffmpeg_args(
    path: &Path,
    probe: &MediaProbeSummary,
    opts: &TranscodeOptions,
) -> Vec<String> {
    let mut args = vec![
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
    ];

    if let Some(secs) = opts.start_seconds.filter(|s| s.is_finite() && *s > 0.0) {
        args.push("-ss".to_string());
        args.push(format!("{secs:.3}"));
    }

    let accel = opts.accel_mode.trim().to_ascii_lowercase();
    let quality_capped = matches!(opts.max_quality.as_str(), "1080p" | "720p" | "480p");
    let can_copy_video = !quality_capped
        && probe
            .video_codec
            .as_deref()
            .map(|c| matches!(c, "h264" | "avc1"))
            .unwrap_or(false);

    if !can_copy_video && accel == "vaapi" {
        args.extend([
            "-vaapi_device".to_string(),
            "/dev/dri/renderD128".to_string(),
        ]);
    }

    args.push("-i".to_string());
    args.push(path.to_string_lossy().into_owned());

    let audio_idx = opts
        .audio_track_index
        .filter(|&i| probe.audio_tracks.is_empty() || i < probe.audio_tracks.len())
        .unwrap_or(0);
    args.extend([
        "-map".to_string(),
        "0:v:0".to_string(),
        "-map".to_string(),
        format!("0:a:{audio_idx}?"),
    ]);

    if can_copy_video {
        args.extend(["-c:v".to_string(), "copy".to_string()]);
    } else {
        let scale_height = match opts.max_quality.as_str() {
            "1080p" => Some(1080),
            "720p" => Some(720),
            "480p" => Some(480),
            _ => None,
        };
        match accel.as_str() {
            "vaapi" => {
                let vf = match scale_height {
                    Some(h) => format!("format=nv12,hwupload,scale_vaapi=w=-2:h='min({h},ih)'"),
                    None => "format=nv12,hwupload".to_string(),
                };
                args.extend([
                    "-vf".to_string(),
                    vf,
                    "-c:v".to_string(),
                    "h264_vaapi".to_string(),
                ]);
            }
            "nvenc" => {
                if let Some(h) = scale_height {
                    args.extend(["-vf".to_string(), format!("scale=-2:'min({h},ih)'")]);
                }
                args.extend([
                    "-c:v".to_string(),
                    "h264_nvenc".to_string(),
                    "-preset".to_string(),
                    "p4".to_string(),
                ]);
            }
            "qsv" => {
                if let Some(h) = scale_height {
                    args.extend(["-vf".to_string(), format!("scale=-2:'min({h},ih)'")]);
                }
                args.extend([
                    "-c:v".to_string(),
                    "h264_qsv".to_string(),
                    "-preset".to_string(),
                    "veryfast".to_string(),
                ]);
            }
            "v4l2m2m" => {
                if let Some(h) = scale_height {
                    args.extend(["-vf".to_string(), format!("scale=-2:'min({h},ih)'")]);
                }
                args.extend(["-c:v".to_string(), "h264_v4l2m2m".to_string()]);
            }
            _ => {
                // Modo software / auto acotado en hilos para mantener bajo consumo de CPU.
                if let Some(h) = scale_height {
                    args.extend(["-vf".to_string(), format!("scale=-2:'min({h},ih)'")]);
                }
                args.extend([
                    "-c:v".to_string(),
                    "libx264".to_string(),
                    "-preset".to_string(),
                    "veryfast".to_string(),
                    "-tune".to_string(),
                    "zerolatency".to_string(),
                    "-crf".to_string(),
                    TRANSCODE_VIDEO_CRF.to_string(),
                    "-threads".to_string(),
                    SOFTWARE_TRANSCODE_THREADS.to_string(),
                    "-pix_fmt".to_string(),
                    "yuv420p".to_string(),
                ]);
            }
        }
    }

    let selected_audio_codec = probe
        .audio_tracks
        .get(audio_idx)
        .map(|t| t.codec.as_str())
        .or(probe.audio_codec.as_deref());
    let copy_audio = selected_audio_codec
        .map(|c| matches!(c, "aac" | "mp3"))
        .unwrap_or(false);

    if copy_audio {
        args.extend(["-c:a".to_string(), "copy".to_string()]);
    } else {
        args.extend([
            "-c:a".to_string(),
            "aac".to_string(),
            "-ac".to_string(),
            "2".to_string(),
            "-b:a".to_string(),
            TRANSCODE_AUDIO_BITRATE.to_string(),
        ]);
    }

    args.extend([
        "-f".to_string(),
        "mp4".to_string(),
        "-movflags".to_string(),
        "frag_keyframe+empty_moov+default_base_moof".to_string(),
        "pipe:1".to_string(),
    ]);

    args
}

/// Guarda de proceso hijo que garantiza la terminación inmediata de `ffmpeg`
/// en cuanto se abandona el flujo HTTP (cierre del reproductor o salto temporal).
struct FfmpegProcessStream {
    child: Child,
    stdout: ChildStdout,
    buf: Vec<u8>,
}

impl Drop for FfmpegProcessStream {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}

/// Inicia un proceso `ffmpeg` bajo demanda para remuxar o transcodificar al vuelo a MP4 fragmentado.
pub async fn stream_with_ffmpeg(
    path: &Path,
    probe: &MediaProbeSummary,
    opts: &TranscodeOptions,
) -> Response {
    let Some(ffmpeg_bin) = resolve_media_binary("ffmpeg").await else {
        return (
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Formato no compatible de forma nativa y ffmpeg no está disponible en el sistema",
        )
            .into_response();
    };

    let args = build_ffmpeg_args(path, probe, opts);
    let mut cmd = Command::new(&ffmpeg_bin);
    cmd.kill_on_drop(true);
    cmd.args(&args);
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::null());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "Error al iniciar ffmpeg");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "No se pudo iniciar ffmpeg para la reproducción al vuelo",
            )
                .into_response();
        }
    };

    let Some(stdout) = child.stdout.take() else {
        let _ = child.start_kill();
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    let state = FfmpegProcessStream {
        child,
        stdout,
        buf: vec![0u8; FFMPEG_STREAM_CHUNK_BYTES],
    };

    let body_stream = stream::unfold(state, |mut st| async move {
        match st.stdout.read(&mut st.buf).await {
            Ok(0) => None,
            Ok(n) => {
                let chunk = Bytes::copy_from_slice(&st.buf[..n]);
                Some((Ok::<Bytes, std::io::Error>(chunk), st))
            }
            Err(e) => Some((Err(e), st)),
        }
    });

    match Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "video/mp4")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(body_stream))
    {
        Ok(resp) => resp,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
