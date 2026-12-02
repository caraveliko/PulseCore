// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach" & Antigravity

use std::path::Path;
use tracing::warn;

use super::naming::MediaServerProfile;
use crate::state::AppState;
use mule_core::model::MediaItem;

fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Genera un archivo `movie.nfo` XML compatible con Kodi y Jellyfin.
pub fn build_movie_nfo_xml(item: &MediaItem) -> String {
    let mut xml =
        String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<movie>\n");
    xml.push_str(&format!("  <title>{}</title>\n", xml_escape(&item.title)));
    if let Some(ref orig) = item.original_title {
        xml.push_str(&format!(
            "  <originaltitle>{}</originaltitle>\n",
            xml_escape(orig)
        ));
    }
    if let Some(y) = item.year {
        xml.push_str(&format!("  <year>{y}</year>\n"));
    }
    if let Some(ref ov) = item.overview {
        xml.push_str(&format!("  <plot>{}</plot>\n", xml_escape(ov)));
    }
    if let Some(tid) = item.tmdb_id {
        xml.push_str(&format!(
            "  <uniqueid type=\"tmdb\" default=\"true\">{tid}</uniqueid>\n"
        ));
    }
    if let Some(ref imdb) = item.imdb_id {
        xml.push_str(&format!(
            "  <uniqueid type=\"imdb\">{}</uniqueid>\n",
            xml_escape(imdb)
        ));
    }
    xml.push_str("</movie>\n");
    xml
}

/// Genera un archivo `tvshow.nfo` XML compatible con Kodi y Jellyfin.
pub fn build_tvshow_nfo_xml(item: &MediaItem) -> String {
    let mut xml =
        String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<tvshow>\n");
    xml.push_str(&format!("  <title>{}</title>\n", xml_escape(&item.title)));
    if let Some(ref orig) = item.original_title {
        xml.push_str(&format!(
            "  <originaltitle>{}</originaltitle>\n",
            xml_escape(orig)
        ));
    }
    if let Some(y) = item.year {
        xml.push_str(&format!("  <year>{y}</year>\n"));
    }
    if let Some(ref ov) = item.overview {
        xml.push_str(&format!("  <plot>{}</plot>\n", xml_escape(ov)));
    }
    if let Some(tvdb) = item.tvdb_id {
        xml.push_str(&format!(
            "  <uniqueid type=\"tvdb\" default=\"true\">{tvdb}</uniqueid>\n"
        ));
    }
    if let Some(tid) = item.tmdb_id {
        xml.push_str(&format!("  <uniqueid type=\"tmdb\">{tid}</uniqueid>\n"));
    }
    if let Some(ref imdb) = item.imdb_id {
        xml.push_str(&format!(
            "  <uniqueid type=\"imdb\">{}</uniqueid>\n",
            xml_escape(imdb)
        ));
    }
    xml.push_str("</tvshow>\n");
    xml
}

fn resolve_artwork_url(raw: &str, size_segment: &str) -> String {
    if raw.starts_with("http://") || raw.starts_with("https://") {
        raw.to_string()
    } else if raw.starts_with('/') {
        format!("https://image.tmdb.org/t/p/{size_segment}{raw}")
    } else {
        format!("https://image.tmdb.org/t/p/{size_segment}/{raw}")
    }
}

/// Lee un ajuste booleano en base de datos aplicando un valor por defecto.
async fn get_bool_setting(state: &AppState, key: &str, default: bool) -> bool {
    let dl_svc = state.downloads.lock().await;
    dl_svc
        .get_setting(key)
        .ok()
        .flatten()
        .map(|v| v != "0" && !v.eq_ignore_ascii_case("false"))
        .unwrap_or(default)
}

/// Comprueba si la organización automática en modo Media Center está activa (por defecto: `true`).
pub async fn is_organize_enabled(state: &AppState) -> bool {
    get_bool_setting(state, "organize_enabled", true).await
}

pub(super) async fn active_media_server_profile(state: &AppState) -> MediaServerProfile {
    let dl_svc = state.downloads.lock().await;
    let raw = dl_svc
        .get_setting("media_server_profile")
        .ok()
        .flatten()
        .unwrap_or_else(|| "jellyfin".to_string());
    MediaServerProfile::from_str_lossy(&raw)
}

async fn is_nfo_artwork_enabled(state: &AppState) -> bool {
    get_bool_setting(state, "generate_nfo_and_artwork", true).await
}

pub(super) async fn write_nfo_and_artwork_if_enabled(
    state: &AppState,
    target_dir: &Path,
    item: &MediaItem,
    is_movie: bool,
) {
    if active_media_server_profile(state).await == MediaServerProfile::Local
        || !is_nfo_artwork_enabled(state).await
    {
        return;
    }
    if let Err(e) = tokio::fs::create_dir_all(target_dir).await {
        warn!(
            "[ORGANIZER] Failed creating dir for NFO/artwork '{}': {e}",
            target_dir.display()
        );
        return;
    }
    let nfo_name = if is_movie { "movie.nfo" } else { "tvshow.nfo" };
    let nfo_path = target_dir.join(nfo_name);
    if !tokio::fs::try_exists(&nfo_path).await.unwrap_or(false) {
        let xml = if is_movie {
            build_movie_nfo_xml(item)
        } else {
            build_tvshow_nfo_xml(item)
        };
        let _ = tokio::fs::write(&nfo_path, xml).await;
    }

    if state.network_policy.state() == mule_network_policy::NetworkState::Disabled {
        return;
    }
    let poster_url = item
        .poster_path
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|s| resolve_artwork_url(s, "w500"));
    let fanart_url = item
        .backdrop_path
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|s| resolve_artwork_url(s, "w1280"));
    let poster_dest = target_dir.join("poster.jpg");
    let fanart_dest = target_dir.join("fanart.jpg");

    if poster_url.is_none() && fanart_url.is_none() {
        return;
    }
    tokio::spawn(async move {
        let Ok(client) = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
        else {
            return;
        };
        if let Some(url) = poster_url {
            if !tokio::fs::try_exists(&poster_dest).await.unwrap_or(false) {
                if let Ok(resp) = client.get(&url).send().await {
                    if resp.status().is_success() {
                        if let Ok(bytes) = resp.bytes().await {
                            let _ = tokio::fs::write(&poster_dest, &bytes).await;
                        }
                    }
                }
            }
        }
        if let Some(url) = fanart_url {
            if !tokio::fs::try_exists(&fanart_dest).await.unwrap_or(false) {
                if let Ok(resp) = client.get(&url).send().await {
                    if resp.status().is_success() {
                        if let Ok(bytes) = resp.bytes().await {
                            let _ = tokio::fs::write(&fanart_dest, &bytes).await;
                        }
                    }
                }
            }
        }
    });
}
