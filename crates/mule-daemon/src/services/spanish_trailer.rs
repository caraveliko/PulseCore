// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

//! Resolución de tráileres oficiales en español de España (`es-ES`) para películas y series.
//! Prioriza TMDB en español y usa búsqueda en YouTube castellano como respaldo sin API keys.

use std::time::Duration;

/// Tiempo máximo de espera por petición externa para no frenar la apertura de la ficha (ms).
const TRAILER_FETCH_TIMEOUT_MS: u64 = 2_500;

/// Longitud estándar de los identificadores de vídeo de YouTube.
const YOUTUBE_ID_LEN: usize = 11;

/// Resuelve el identificador de YouTube en español de España (`es-ES`) para una película o serie.
pub async fn resolve_spanish_youtube_trailer(
    client: &reqwest::Client,
    is_tv: bool,
    tmdb_id: Option<u64>,
    title: &str,
    year: Option<u32>,
) -> Option<String> {
    if let Some(tid) = tmdb_id {
        if let Some(id) = fetch_tmdb_spanish_trailer(client, is_tv, tid).await {
            return Some(id);
        }
    }
    fetch_youtube_castilian_trailer(client, title, year).await
}

async fn fetch_tmdb_spanish_trailer(
    client: &reqwest::Client,
    is_tv: bool,
    tmdb_id: u64,
) -> Option<String> {
    let kind = if is_tv { "tv" } else { "movie" };
    let url = format!("https://www.themoviedb.org/{kind}/{tmdb_id}/videos?language=es-ES");
    let resp = tokio::time::timeout(
        Duration::from_millis(TRAILER_FETCH_TIMEOUT_MS),
        client
            .get(&url)
            .header("Accept-Language", "es-ES,es;q=0.9")
            .send(),
    )
    .await
    .ok()?
    .ok()?;

    if !resp.status().is_success() {
        return None;
    }
    let html = resp.text().await.ok()?;
    extract_tmdb_youtube_id(&html)
}

async fn fetch_youtube_castilian_trailer(
    client: &reqwest::Client,
    title: &str,
    year: Option<u32>,
) -> Option<String> {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        return None;
    }
    let query = match year {
        Some(y) => format!("{clean_title} {y} trailer español castellano"),
        None => format!("{clean_title} trailer español castellano"),
    };
    let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let url = format!("https://www.youtube.com/results?search_query={encoded}&hl=es&gl=ES");

    let resp = tokio::time::timeout(
        Duration::from_millis(TRAILER_FETCH_TIMEOUT_MS),
        client
            .get(&url)
            .header("Accept-Language", "es-ES,es;q=0.9")
            .send(),
    )
    .await
    .ok()?
    .ok()?;

    if !resp.status().is_success() {
        return None;
    }
    let html = resp.text().await.ok()?;
    extract_youtube_search_video_id(&html)
}

fn is_valid_youtube_id(candidate: &str) -> bool {
    candidate.len() == YOUTUBE_ID_LEN
        && candidate
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Extrae el primer ID de YouTube válido desde la página de vídeos en español de TMDB.
pub fn extract_tmdb_youtube_id(html: &str) -> Option<String> {
    for marker in [
        "data-id=\"",
        "data-key=\"",
        "youtube.com/watch?v=",
        "youtu.be/",
    ] {
        let mut rest = html;
        while let Some(pos) = rest.find(marker) {
            let after = &rest[pos + marker.len()..];
            if let Some(candidate) = after.get(..YOUTUBE_ID_LEN) {
                if is_valid_youtube_id(candidate) {
                    return Some(candidate.to_string());
                }
            }
            rest = after;
        }
    }
    None
}

/// Extrae el primer `videoId` de YouTube válido desde el HTML de resultados de búsqueda.
pub fn extract_youtube_search_video_id(html: &str) -> Option<String> {
    let marker = "\"videoId\":\"";
    let mut rest = html;
    while let Some(pos) = rest.find(marker) {
        let after = &rest[pos + marker.len()..];
        if let Some(candidate) = after.get(..YOUTUBE_ID_LEN) {
            if is_valid_youtube_id(candidate) {
                return Some(candidate.to_string());
            }
        }
        rest = after;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{extract_tmdb_youtube_id, extract_youtube_search_video_id};

    #[test]
    fn test_extract_tmdb_youtube_id() {
        let html = r#"<div class="video card"><a class="play_trailer" data-id="dQw4w9WgXcQ" data-site="YouTube"></a></div>"#;
        assert_eq!(
            extract_tmdb_youtube_id(html).as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(extract_tmdb_youtube_id("<div>sin video</div>"), None);
    }

    #[test]
    fn test_extract_youtube_search_video_id() {
        let html = r#"{"videoRenderer":{"videoId":"abcDEF12_34","title":{}}}"#;
        assert_eq!(
            extract_youtube_search_video_id(html).as_deref(),
            Some("abcDEF12_34")
        );
        assert_eq!(extract_youtube_search_video_id("{}"), None);
    }
}
