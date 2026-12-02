// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

//! Detección de subtítulos acompañantes (`.srt` / `.vtt`) junto al archivo de vídeo
//! y conversión al vuelo desde SubRip (`.srt`) hacia WebVTT (`text/vtt`).

use std::path::{Path, PathBuf};

use serde::Serialize;

/// Límite máximo de tamaño permitido al leer un archivo de subtítulos en memoria (16 MiB).
const MAX_SUBTITLE_FILE_BYTES: u64 = 16 * 1024 * 1024;

/// Metadatos públicos de una pista de subtítulos detectada junto al vídeo.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleTrackInfo {
    /// Identificador estable dentro del directorio del vídeo (nombre de archivo).
    pub id: String,
    /// Etiqueta legible para el selector del reproductor (p. ej. «Español»).
    pub label: String,
    /// Código de idioma ISO-639-1 estimado (p. ej. `"es"`, `"en"`, `"und"`).
    pub lang: String,
    /// Ruta local al archivo de subtítulos (no serializada en respuestas JSON).
    #[serde(skip_serializing)]
    pub path: PathBuf,
}

/// Descubre los archivos `.srt` y `.vtt` acompañantes que comparten el prefijo del vídeo.
pub async fn discover_companion_subtitles(video_path: &Path) -> Vec<SubtitleTrackInfo> {
    let owned = video_path.to_path_buf();
    tokio::task::spawn_blocking(move || discover_companion_subtitles_sync(&owned))
        .await
        .unwrap_or_default()
}

/// Implementación síncrona reutilizable en pruebas unitarias.
pub fn discover_companion_subtitles_sync(video_path: &Path) -> Vec<SubtitleTrackInfo> {
    let Some(parent) = video_path.parent() else {
        return Vec::new();
    };
    let Some(video_stem) = video_path.file_stem().and_then(|s| s.to_str()) else {
        return Vec::new();
    };
    let video_stem_lower = video_stem.to_ascii_lowercase();

    let Ok(entries) = std::fs::read_dir(parent) else {
        return Vec::new();
    };

    let mut tracks = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let ext_lower = ext.to_ascii_lowercase();
        if ext_lower != "srt" && ext_lower != "vtt" {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some(sub_stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let sub_stem_lower = sub_stem.to_ascii_lowercase();

        // Coincidencia exacta o sufijo de idioma tras punto/guion (p. ej. `Pelicula.es.srt`).
        let matches = sub_stem_lower == video_stem_lower
            || sub_stem_lower.starts_with(&format!("{video_stem_lower}."))
            || sub_stem_lower.starts_with(&format!("{video_stem_lower}-"))
            || sub_stem_lower.starts_with(&format!("{video_stem_lower}_"));
        if !matches {
            continue;
        }

        let suffix = sub_stem
            .get(video_stem.len()..)
            .unwrap_or("")
            .trim_start_matches(['.', '-', '_']);
        let (lang, label) = classify_subtitle_language(suffix);

        tracks.push(SubtitleTrackInfo {
            id: file_name.to_string(),
            label,
            lang,
            path,
        });
    }

    // Priorizar pistas en español primero y ordenar alfabéticamente el resto.
    tracks.sort_by(|a, b| {
        let a_es = a.lang == "es";
        let b_es = b.lang == "es";
        b_es.cmp(&a_es).then_with(|| a.label.cmp(&b.label))
    });
    tracks
}

/// Carga una pista por su identificador (validado contra la lista descubierta) y la convierte a WebVTT.
pub async fn load_subtitle_as_vtt(video_path: &Path, track_id: &str) -> Option<String> {
    let tracks = discover_companion_subtitles(video_path).await;
    let target = tracks.into_iter().find(|t| t.id == track_id)?;

    let meta = tokio::fs::metadata(&target.path).await.ok()?;
    if meta.len() > MAX_SUBTITLE_FILE_BYTES {
        return None;
    }

    let bytes = tokio::fs::read(&target.path).await.ok()?;
    let is_vtt = target
        .path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("vtt"))
        .unwrap_or(false);

    if is_vtt {
        Some(normalize_vtt(&bytes))
    } else {
        Some(srt_to_webvtt(&bytes))
    }
}

/// Convierte el contenido binario de un archivo SubRip (`.srt`) en una cadena WebVTT válida.
pub fn srt_to_webvtt(srt_bytes: &[u8]) -> String {
    let raw = decode_subtitle_bytes(srt_bytes);
    let normalized = raw
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");

    let mut out = String::with_capacity(normalized.len() + 16);
    out.push_str("WEBVTT\n\n");

    for line in normalized.lines() {
        if line.contains("-->") {
            let converted = convert_srt_timestamp_line(line);
            out.push_str(&converted);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }

    out
}

fn normalize_vtt(vtt_bytes: &[u8]) -> String {
    let raw = decode_subtitle_bytes(vtt_bytes);
    let clean = raw
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    if clean.starts_with("WEBVTT") {
        clean
    } else {
        format!("WEBVTT\n\n{clean}")
    }
}

fn decode_subtitle_bytes(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        // Respaldo ISO-8859-1 / Windows-1252 habitual en subtítulos antiguos.
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    }
}

fn convert_srt_timestamp_line(line: &str) -> String {
    if let Some((left, right)) = line.split_once("-->") {
        let left_vtt = left.trim().replace(',', ".");
        let right_vtt = right.trim().replace(',', ".");
        format!("{left_vtt} --> {right_vtt}")
    } else {
        line.to_string()
    }
}

fn classify_subtitle_language(suffix: &str) -> (String, String) {
    let lower = suffix.to_ascii_lowercase();
    let token = lower.split(['.', '-', '_']).next().unwrap_or("");
    match token {
        "es" | "spa" | "esp" | "castellano" | "espanol" | "español" => {
            ("es".to_string(), "Español".to_string())
        }
        "en" | "eng" | "english" | "ingles" => ("en".to_string(), "Inglés".to_string()),
        "fr" | "fre" | "fra" | "french" => ("fr".to_string(), "Francés".to_string()),
        "de" | "ger" | "deu" | "german" => ("de".to_string(), "Alemán".to_string()),
        "it" | "ita" | "italian" => ("it".to_string(), "Italiano".to_string()),
        "pt" | "por" | "portuguese" => ("pt".to_string(), "Portugués".to_string()),
        "forced" | "forzados" => ("es".to_string(), "Forzados".to_string()),
        "" => ("und".to_string(), "Subtítulos".to_string()),
        other => (other.to_string(), format!("Subtítulos ({suffix})")),
    }
}
