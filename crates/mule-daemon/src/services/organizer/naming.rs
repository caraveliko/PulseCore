// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach" & Antigravity

use std::path::Path;

/// Porcentaje mínimo de superposición de tokens exigido para emparejar títulos de películas.
const MIN_MOVIE_TITLE_OVERLAP_PCT: usize = 75;

/// Corrige el mojibake Latin-1 / UTF-8 en nombres de archivo (ej. "La cabaÃ±a" -> "La cabaña")
pub fn fix_mojibake(s: &str) -> String {
    mule_format::fix_mojibake(s)
}

/// Extrae el año de una cadena, ej. "La cabaña (2017)" o "Oddity.2024.1080p"
pub fn extract_year(name: &str) -> Option<u32> {
    if let Some(open) = name.find('(') {
        let rest = &name[open + 1..];
        if let Some(close) = rest.find(')') {
            let inside = rest[..close].trim();
            if inside.len() == 4 {
                if let Ok(y) = inside.parse::<u32>() {
                    if (1900..=2050).contains(&y) {
                        return Some(y);
                    }
                }
            }
        }
    }
    let chars: Vec<char> = name.chars().collect();
    let n = chars.len();
    for i in 0..n {
        if i + 4 <= n && chars[i..i + 4].iter().all(|c| c.is_ascii_digit()) {
            let prev_boundary = i == 0 || !chars[i - 1].is_alphanumeric();
            let next_boundary = (i + 4 == n) || !chars[i + 4].is_alphanumeric();
            if prev_boundary && next_boundary {
                let s: String = chars[i..i + 4].iter().collect();
                if let Ok(y) = s.parse::<u32>() {
                    if (1900..=2050).contains(&y) {
                        return Some(y);
                    }
                }
            }
        }
    }
    None
}

/// Limpia el título de la película a partir del nombre de archivo, eliminando el año y etiquetas comunes
pub fn clean_movie_title(name: &str) -> String {
    let mut title = name.split('(').next().unwrap_or(name);
    if let Some(pos) = title.find('[') {
        title = &title[..pos];
    }
    let lower = title.to_lowercase();
    let mut end = title.len();
    for tag in &[
        "1080p",
        "720p",
        "2160p",
        "4k",
        "bluray",
        "bdrip",
        "webrip",
        "hdrip",
        "x264",
        "x265",
        "h264",
        "h265",
        "dvdrip",
        "ac3",
        "dts",
        "spanish",
        "castellano",
        "english",
        "ingles",
        "vose",
        "dual",
        "latino",
        "subs",
        "subtitulado",
        "aac",
        "eac3",
        "hevc",
    ] {
        if let Some(pos) = lower.find(tag) {
            if pos < end && pos > 0 {
                end = pos;
            }
        }
    }
    let sub = &title[..end];
    let mut words: Vec<&str> = sub
        .split(['.', '_', '-', ' '])
        .filter(|w| !w.is_empty())
        .collect();

    // Si el título termina con un año de 4 dígitos ej. "Oddity 2024", eliminar el año
    if let Some(last) = words.last() {
        if last.len() == 4 {
            if let Ok(y) = last.parse::<u32>() {
                if (1900..=2050).contains(&y) {
                    words.pop();
                }
            }
        }
    }

    words.join(" ")
}

/// Extrae el título de una serie a partir del nombre base de un archivo de episodio,
/// cortando antes del marcador de temporada/episodio (`S01E01`, `1x01`, `Cap.101`, etc.).
pub fn extract_series_title_from_stem(stem: &str) -> String {
    let chars: Vec<(usize, char)> = stem
        .char_indices()
        .map(|(idx, c)| (idx, c.to_ascii_lowercase()))
        .collect();
    let n = chars.len();
    let mut cut_byte: Option<usize> = None;

    // 1. Buscar marcador `S(\d+)[._ -]?E(\d+)` en frontera de palabra
    let mut i = 0;
    while i < n {
        let is_boundary = i == 0 || !chars[i - 1].1.is_alphanumeric();
        if chars[i].1 == 's' && is_boundary {
            let s_start = i + 1;
            let mut s_end = s_start;
            while s_end < n && chars[s_end].1.is_ascii_digit() {
                s_end += 1;
            }
            if s_end > s_start && (s_end - s_start) <= 4 {
                let mut e_idx = s_end;
                if e_idx < n && matches!(chars[e_idx].1, '.' | '-' | '_' | ' ') {
                    e_idx += 1;
                }
                if e_idx < n && chars[e_idx].1 == 'e' {
                    let ep_start = e_idx + 1;
                    let mut ep_end = ep_start;
                    while ep_end < n && chars[ep_end].1.is_ascii_digit() {
                        ep_end += 1;
                    }
                    if ep_end > ep_start
                        && (ep_end - ep_start) <= 4
                        && (ep_end == n || !chars[ep_end].1.is_alphanumeric())
                    {
                        cut_byte = Some(chars[i].0);
                        break;
                    }
                }
            }
        }
        i += 1;
    }

    // 2. Buscar marcador `(\d{1,2})x(\d{1,3})`
    if cut_byte.is_none() {
        i = 0;
        while i < n {
            if chars[i].1 == 'x' {
                let mut s_start = i;
                while s_start > 0 && chars[s_start - 1].1.is_ascii_digit() {
                    s_start -= 1;
                }
                let s_len = i - s_start;
                let is_boundary = s_start == 0 || !chars[s_start - 1].1.is_alphanumeric();
                if (1..=2).contains(&s_len) && is_boundary {
                    let ep_start = i + 1;
                    let mut ep_end = ep_start;
                    while ep_end < n && chars[ep_end].1.is_ascii_digit() {
                        ep_end += 1;
                    }
                    let ep_len = ep_end - ep_start;
                    if (1..=3).contains(&ep_len)
                        && (ep_end == n || !chars[ep_end].1.is_alphanumeric())
                    {
                        cut_byte = Some(chars[s_start].0);
                        break;
                    }
                }
            }
            i += 1;
        }
    }

    // 3. Buscar marcadores textuales (`episodio`, `episode`, `capitulo`, `cap`) seguidos de dígitos
    if cut_byte.is_none() {
        let lower = stem.to_lowercase();
        for marker in &["episodio", "episode", "capitulo", "cap"] {
            if let Some(pos) = lower.find(marker) {
                let prev_ok = pos == 0
                    || !lower[..pos]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_alphanumeric());
                if prev_ok {
                    let rest = lower[pos + marker.len()..].trim_start_matches(['.', ' ', '_', '-']);
                    if rest.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                        cut_byte = Some(pos);
                        break;
                    }
                }
            }
        }
    }

    let prefix = match cut_byte {
        Some(pos) => &stem[..pos],
        None => stem,
    };
    clean_movie_title(prefix)
}

/// Comprueba si dos años opcionales son compatibles (tolerancia de ± 1 año cuando ambos existen).
pub(super) fn years_compatible(a: Option<u32>, b: Option<u32>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => (x as i64 - y as i64).abs() <= 1,
        _ => true,
    }
}

/// Comprueba si todos los tokens completos de `needle` aparecen en `haystack` (sin subcadenas parciales).
pub(super) fn tokens_contain_all(haystack: &[String], needle: &[String]) -> bool {
    !needle.is_empty() && needle.iter().all(|t| haystack.contains(t))
}

/// Evalúa si el título analizado de un archivo coincide de forma estricta (por tokens completos)
/// con el título principal o el título original de una película candidata.
/// Rechaza títulos vacíos o no latinos sin tokens ASCII (p. ej. `"キュア"`) y subcadenas parciales.
pub fn titles_match_strictly(
    parsed_title: &str,
    candidate_title: &str,
    candidate_original: Option<&str>,
) -> bool {
    let parsed_tokens = crate::services::scorer::clean_title_tokens(parsed_title);
    if parsed_tokens.is_empty() {
        return false;
    }

    for ref_title in [Some(candidate_title), candidate_original]
        .into_iter()
        .flatten()
    {
        if ref_title.trim().is_empty() {
            continue;
        }
        let ref_tokens = crate::services::scorer::clean_title_tokens(ref_title);
        if ref_tokens.is_empty() {
            continue;
        }
        if parsed_tokens == ref_tokens {
            return true;
        }
        if tokens_contain_all(&parsed_tokens, &ref_tokens)
            && ref_tokens.len() * 100 >= parsed_tokens.len() * MIN_MOVIE_TITLE_OVERLAP_PCT
        {
            return true;
        }
        if parsed_tokens.len() >= 2
            && tokens_contain_all(&ref_tokens, &parsed_tokens)
            && parsed_tokens.len() * 100 >= ref_tokens.len() * MIN_MOVIE_TITLE_OVERLAP_PCT
        {
            return true;
        }
    }

    false
}

/// Sanea caracteres de nombre de archivo prohibidos en Windows (NTFS), Linux/Unix y reproductores estándar.
pub fn sanitize_name(name: &str) -> String {
    let mut cleaned: String = name
        .replace(':', " -")
        .replace(['/', '\\'], "-")
        .replace(['*', '?', '"', '<', '>'], "")
        .replace('|', "-")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    cleaned = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    if is_windows_reserved_device_name(&cleaned) {
        cleaned.push('_');
    }
    cleaned
}

/// Indica si un nombre coincide con un dispositivo reservado de Windows (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`).
fn is_windows_reserved_device_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name);
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// Perfil de compatibilidad de nombres de carpetas y metadatos para reproductores libres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaServerProfile {
    Jellyfin,
    Kodi,
    Local,
}

impl MediaServerProfile {
    pub fn from_str_lossy(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "kodi" | "infuse" => Self::Kodi,
            "local" | "dlna" | "vlc" | "universal" => Self::Local,
            _ => Self::Jellyfin,
        }
    }
}

/// Construye el nombre de carpeta para una película según el perfil del servidor multimedia.
pub fn format_movie_folder_name(
    title: &str,
    year: Option<u32>,
    tmdb_id: Option<u64>,
    profile: MediaServerProfile,
) -> String {
    let title_clean = sanitize_name(title);
    let year_part = year.map(|y| format!(" ({y})")).unwrap_or_default();
    match (profile, tmdb_id) {
        (MediaServerProfile::Jellyfin, Some(tid)) => {
            format!("{title_clean}{year_part} [tmdbid-{tid}]")
        }
        _ => format!("{title_clean}{year_part}"),
    }
}

/// Construye el nombre de carpeta para una serie según el perfil del servidor multimedia.
pub fn format_series_folder_name(
    title: &str,
    year: Option<u32>,
    tvdb_id: Option<u64>,
    profile: MediaServerProfile,
) -> String {
    let sanitized_title = sanitize_name(title);
    let year_str = year.map(|y| format!(" ({y})")).unwrap_or_default();
    match (profile, tvdb_id) {
        (MediaServerProfile::Jellyfin, Some(tid)) => {
            format!("{sanitized_title}{year_str} [tvdbid-{tid}]")
        }
        _ => format!("{sanitized_title}{year_str}"),
    }
}

/// Resuelve la carpeta de serie existente en disco si ya existe una; de lo contrario construye el nombre canónico.
pub fn resolve_series_folder_name(
    root_folder: &Path,
    series_title: &str,
    year: Option<u32>,
    tvdb_id: Option<u64>,
    profile: MediaServerProfile,
) -> String {
    let clean_target = clean_movie_title(series_title).to_lowercase();
    let norm_target = crate::services::scorer::normalize_accents_and_symbols(&clean_target);

    if let Ok(entries) = std::fs::read_dir(root_folder) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let fname = entry.file_name().to_string_lossy().to_string();
            if let Some(tid) = tvdb_id {
                if fname.contains(&format!("tvdbid-{tid}"))
                    || fname.contains(&format!("tvdb-{tid}"))
                {
                    return fname;
                }
            }
            let clean_fname = clean_movie_title(&fname).to_lowercase();
            let norm_fname = crate::services::scorer::normalize_accents_and_symbols(&clean_fname);
            if clean_fname == clean_target || norm_fname == norm_target {
                if let Some(y) = year {
                    if fname.contains(&y.to_string()) {
                        return fname;
                    }
                } else {
                    return fname;
                }
            }
        }
    }

    format_series_folder_name(series_title, year, tvdb_id, profile)
}

/// Detecta la etiqueta de calidad a partir del nombre de archivo
pub fn detect_quality_tag(filename: &str) -> &'static str {
    let lower = filename.to_lowercase();
    if lower.contains("2160p") || lower.contains("4k") || lower.contains("uhd") {
        "2160p"
    } else if lower.contains("1080p")
        || lower.contains("fhd")
        || lower.contains("bluray")
        || lower.contains("bdrip")
    {
        "1080p"
    } else if lower.contains("720p") || lower.contains("hdrip") || lower.contains("hdtv") {
        "720p"
    } else {
        "SD"
    }
}

#[cfg(test)]
mod tests {
    use super::sanitize_name;

    #[test]
    fn test_sanitize_name_portabilidad_ntfs_y_control() {
        assert_eq!(sanitize_name("S.H.I.E.L.D... "), "S.H.I.E.L.D");
        assert_eq!(sanitize_name("Title:\tTest\x00*?<>|/\\"), "Title -Test---");
        assert_eq!(sanitize_name("CON"), "CON_");
        assert_eq!(sanitize_name("nul"), "nul_");
        assert_eq!(sanitize_name("COM1"), "COM1_");
        assert_eq!(sanitize_name("Matrix"), "Matrix");
    }
}
