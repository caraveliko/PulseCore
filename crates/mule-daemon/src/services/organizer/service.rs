// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach" & Antigravity

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tracing::{info, warn};
use uuid::Uuid;

use super::fs_ops::{
    copy_companion_subtitles, ensure_destination_mount_ready, hardlink_or_copy_with_rate,
    is_already_in_organized_library, purge_superseded_episode_files, purge_superseded_movie_files,
    resolve_active_root_folder,
};
use super::naming::{
    clean_movie_title, detect_quality_tag, extract_series_title_from_stem, extract_year,
    fix_mojibake, format_movie_folder_name, resolve_series_folder_name, sanitize_name,
    titles_match_strictly, tokens_contain_all, years_compatible, MediaServerProfile,
};
use super::nfo::{
    active_media_server_profile, is_organize_enabled, write_nfo_and_artwork_if_enabled,
};
use crate::services::downloads::types::now_ms;
use crate::state::AppState;
use mule_core::model::{EpisodeItem, MediaItem};

/// Tamaño mínimo de un archivo de vídeo independiente en una carpeta entrante adicional (50 MiB).
const MIN_STANDALONE_VIDEO_BYTES: u64 = 50 * 1024 * 1024;
/// Tamaño máximo considerado como extracto «sample / trailer» (85 MiB).
const MAX_SAMPLE_VIDEO_BYTES: u64 = 85 * 1024 * 1024;
/// Profundidad máxima de subdirectorios explorados dentro de un torrent completado.
const MAX_TORRENT_SCAN_DEPTH: usize = 2;

pub struct MediaOrganizer;

impl MediaOrganizer {
    /// Notifica a los servidores de medios libres configurados (Jellyfin y Kodi) para refrescar sus bibliotecas.
    pub fn notify_media_servers(state: &AppState) {
        if state.network_policy.state() == mule_network_policy::NetworkState::Disabled {
            return;
        }
        let downloads = state.downloads.clone();
        let cfg_jf_url = state.config.jellyfin_url.clone();
        let cfg_jf_key = state.config.jellyfin_api_key.clone();

        tokio::spawn(async move {
            let (profile, jf_url, jf_key, kodi_url) = {
                let dls = downloads.lock().await;
                let read_s = |k: &str| {
                    dls.get_setting(k)
                        .ok()
                        .flatten()
                        .unwrap_or_default()
                        .trim()
                        .to_string()
                };
                let prof = MediaServerProfile::from_str_lossy(&read_s("media_server_profile"));
                let j_u = {
                    let s = read_s("jellyfin_url");
                    if s.is_empty() {
                        cfg_jf_url
                    } else {
                        s
                    }
                };
                let j_k = {
                    let s = read_s("jellyfin_api_key");
                    if s.is_empty() {
                        cfg_jf_key.unwrap_or_default()
                    } else {
                        s
                    }
                };
                let k_u = read_s("kodi_url");
                (prof, j_u, j_k, k_u)
            };

            if profile == MediaServerProfile::Local {
                return;
            }

            let Ok(client) = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
            else {
                return;
            };

            // 1. Jellyfin
            if !jf_url.is_empty() {
                let url = format!("{}/Library/Refresh", jf_url.trim_end_matches('/'));
                let mut req = client.post(&url);
                if !jf_key.is_empty() {
                    req = req.header("Authorization", format!("MediaBrowser Token=\"{jf_key}\""));
                }
                let _ = req.send().await;
            }

            // 2. Kodi JSON-RPC
            if !kodi_url.is_empty() {
                let url = format!("{}/jsonrpc", kodi_url.trim_end_matches('/'));
                let payload = serde_json::json!({
                    "jsonrpc": "2.0",
                    "method": "VideoLibrary.Scan",
                    "id": 1
                })
                .to_string();
                let _ = client
                    .post(&url)
                    .header("Content-Type", "application/json")
                    .body(payload)
                    .send()
                    .await;
            }

            info!("[ORGANIZER] Dispatched library refresh signal to configured media servers");
        });
    }

    /// Lanza en segundo plano la descarga de subtítulos respetando `SubtitleRuntimeConfig`,
    /// el estado de red, `original_release_name` y `subtitle_blacklist`.
    #[allow(clippy::too_many_arguments)]
    fn spawn_subtitle_auto_fetch(
        state: &AppState,
        video_path: PathBuf,
        orig_release: Option<String>,
        title: String,
        year: Option<u32>,
        imdb_id: Option<String>,
        media_id: String,
        is_movie: bool,
        season_ep: Option<(u32, u32)>,
    ) {
        let state_cloned = state.clone();
        tokio::spawn(async move {
            if matches!(
                state_cloned.network_policy.state(),
                mule_network_policy::NetworkState::Disabled
                    | mule_network_policy::NetworkState::ShuttingDown
            ) || state_cloned.network_policy.profile().is_loopback_only()
            {
                return;
            }
            let cfg = crate::services::SubtitleService::load_runtime_config(&state_cloned).await;
            if !cfg.enabled {
                return;
            }
            let bl_key = match season_ep {
                Some((s, e)) => format!("{media_id}:S{s:02}E{e:02}"),
                None => media_id,
            };
            let blacklisted: std::collections::HashSet<(String, String)> = {
                let dl_svc = state_cloned.downloads.lock().await;
                dl_svc
                    .db()
                    .list_subtitle_blacklist(&bl_key)
                    .unwrap_or_default()
                    .into_iter()
                    .collect()
            };
            let _ = crate::services::SubtitleService::auto_fetch_for_video_with_config(
                &video_path,
                orig_release.as_deref(),
                &title,
                year,
                imdb_id.as_deref(),
                is_movie,
                season_ep,
                &cfg,
                &blacklisted,
            )
            .await;
        });
    }

    /// Organiza un único archivo completado mediante su ID de descarga
    pub async fn organize_download(
        state: &AppState,
        download_id: &str,
        completed_file_path: &Path,
    ) -> Result<Option<PathBuf>, String> {
        if !is_organize_enabled(state).await {
            return Ok(None);
        }
        if !completed_file_path.is_file() {
            return Ok(None);
        }

        let server_profile = active_media_server_profile(state).await;

        // Omitir archivos que ya están organizados dentro de una subcarpeta de película o serie
        if is_already_in_organized_library(state, completed_file_path).await {
            return Ok(None);
        }

        let Some(raw_file_name) = completed_file_path.file_name().and_then(|n| n.to_str()) else {
            return Ok(None);
        };
        if !mule_network_policy::content_policy::is_allowed_video_filename(raw_file_name) {
            return Ok(None);
        }
        let ext = mule_network_policy::content_policy::normalized_extension(raw_file_name)
            .unwrap_or_else(|| "mkv".to_string());

        // Rechazar clips de muestra / tráiler para evitar organizarlos como episodios o películas completos
        if let Some(fname) = completed_file_path.file_name().and_then(|n| n.to_str()) {
            let lower = fname.to_lowercase();
            let size = completed_file_path.metadata().map(|m| m.len()).unwrap_or(0);
            if size > 0
                && size < MAX_SAMPLE_VIDEO_BYTES
                && (lower.contains("sample")
                    || lower.contains("trailer")
                    || lower.contains("rarbg.com"))
            {
                let _ = tokio::fs::remove_file(completed_file_path).await;
                info!(
                    "[ORGANIZER] Removed sample/trailer video clip '{}' ({} bytes)",
                    completed_file_path.display(),
                    size
                );
                return Ok(None);
            }
        }

        let now = now_ms();
        let quality = detect_quality_tag(&completed_file_path.to_string_lossy());
        let effective_dl_dir = state.effective_download_dir().await;
        let require_net = state.nas_require_network_mount().await;

        // 1. Comprobar si la descarga corresponde a uno o varios episodios de TV (packs de temporada)
        let ep_matches = {
            let dl_svc = state.downloads.lock().await;
            dl_svc
                .db()
                .find_episodes_by_download_id(download_id)
                .unwrap_or_default()
        };

        let ep_match = if ep_matches.len() <= 1 {
            ep_matches.into_iter().next()
        } else {
            let folder_season = completed_file_path
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .and_then(crate::services::disk_scanner::extract_season_from_folder);
            let clean_fname = fix_mojibake(raw_file_name);
            let extracted =
                crate::services::disk_scanner::extract_season_episode(folder_season, &clean_fname)
                    .or_else(|| {
                        crate::services::disk_scanner::extract_compact_season_episode(&clean_fname)
                    });
            match extracted {
                Some((s_num, ep_num)) => {
                    let found = ep_matches
                        .into_iter()
                        .find(|e| e.season_number == s_num && e.episode_number == ep_num);
                    if found.is_none() {
                        warn!(
                            "[ORGANIZER] El archivo '{}' (S{:02}E{:02}) del pack '{}' no coincide con ningún episodio enlazado; se omite",
                            completed_file_path.display(),
                            s_num,
                            ep_num,
                            download_id
                        );
                        return Ok(None);
                    }
                    found
                }
                None => {
                    warn!(
                        "[ORGANIZER] No se pudo extraer temporada/episodio de '{}' dentro del pack '{}'; se omite",
                        completed_file_path.display(),
                        download_id
                    );
                    return Ok(None);
                }
            }
        };

        if let Some(ep) = ep_match {
            let series_item = {
                let dl_svc = state.downloads.lock().await;
                dl_svc.db().get_media_item(&ep.media_id).ok().flatten()
            };

            if let Some(series) = series_item {
                let effective_series_root = state.effective_series_dir().await;
                let active_series_root = resolve_active_root_folder(
                    state,
                    &series.root_folder,
                    &effective_series_root,
                    &effective_dl_dir,
                    "Series",
                );
                ensure_destination_mount_ready(&active_series_root, require_net).await?;

                let series_title = sanitize_name(&series.title);
                let series_folder = resolve_series_folder_name(
                    &active_series_root,
                    &series.title,
                    series.year,
                    series.tvdb_id,
                    server_profile,
                );

                let season_folder = format!("Season {:02}", ep.season_number);

                let ep_title_clean = sanitize_name(&ep.title);
                let ep_file_name = if !ep_title_clean.is_empty()
                    && !ep_title_clean.to_lowercase().starts_with("episode")
                {
                    format!(
                        "{} - S{:02}E{:02} - {} [{}].{}",
                        series_title,
                        ep.season_number,
                        ep.episode_number,
                        ep_title_clean,
                        quality,
                        ext
                    )
                } else {
                    format!(
                        "{} - S{:02}E{:02} [{}].{}",
                        series_title, ep.season_number, ep.episode_number, quality, ext
                    )
                };

                let dest_dir = active_series_root.join(&series_folder).join(&season_folder);
                let dest_file = dest_dir.join(&ep_file_name);

                ensure_destination_mount_ready(&dest_file, require_net).await?;
                copy_companion_subtitles(completed_file_path, &dest_file).await;

                let nas_rate_mbps = state.effective_nas_transfer_rate_mbps().await;
                hardlink_or_copy_with_rate(completed_file_path, &dest_file, nas_rate_mbps)
                    .await
                    .map_err(|e| format!("Hardlink/copy failed: {e}"))?;

                purge_superseded_episode_files(
                    &dest_dir,
                    ep.season_number,
                    ep.episode_number,
                    &dest_file,
                    ep.file_path.as_deref(),
                );

                let dest_str = dest_file.to_string_lossy().to_string();
                {
                    let mut dl_svc = state.downloads.lock().await;
                    if let Ok(dl_uuid) = Uuid::parse_str(download_id) {
                        let _ = dl_svc.update_target_path(&dl_uuid, &dest_file);
                    }
                    let orig_release = completed_file_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(|s| s.to_string());
                    let _ = dl_svc.db().update_episode_status(
                        &ep.id,
                        "completed",
                        Some(&dest_str),
                        None,
                        now,
                    );
                    if let Some(ref rel) = orig_release {
                        let _ = dl_svc
                            .db()
                            .set_episode_original_release_name(&ep.id, rel, now);
                    }

                    // Si todos los episodios monitorizados están ahora completados, marcar la serie como completada
                    let all_eps = dl_svc
                        .db()
                        .get_episodes_for_media(&series.id)
                        .unwrap_or_default();
                    let remaining = all_eps
                        .iter()
                        .filter(|e| e.monitored && e.status != "completed")
                        .count();
                    if remaining == 0 {
                        let _ = dl_svc
                            .db()
                            .update_media_status(&series.id, "completed", None, now);
                        info!(
                            "[ORGANIZER] All episodes completed for series '{}'; marked completed!",
                            series.title
                        );
                    }
                }

                info!(
                    "[ORGANIZER] Organized episode '{} S{:02}E{:02}' -> '{}'",
                    series.title, ep.season_number, ep.episode_number, dest_str
                );

                // Obtener subtítulos en segundo plano respetando configuración y lista negra
                Self::spawn_subtitle_auto_fetch(
                    state,
                    dest_file.clone(),
                    completed_file_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(str::to_string),
                    series.title.clone(),
                    series.year,
                    series.imdb_id.clone(),
                    series.id.clone(),
                    false,
                    Some((ep.season_number, ep.episode_number)),
                );

                Self::notify_media_servers(state);
                let series_root_dir = active_series_root.join(&series_folder);
                write_nfo_and_artwork_if_enabled(state, &series_root_dir, &series, false).await;
                return Ok(Some(dest_file));
            }
        }

        // 2. Comprobar si la descarga corresponde a una película
        let movie_match = {
            let dl_svc = state.downloads.lock().await;
            dl_svc
                .db()
                .find_media_by_download_id(download_id)
                .ok()
                .flatten()
                .filter(|m| m.media_type == "movie")
        };

        if let Some(item) = movie_match {
            let year_str = item
                .year
                .map(|y| y.to_string())
                .unwrap_or_else(|| "".to_string());
            let title_clean = sanitize_name(&item.title);

            let folder_name =
                format_movie_folder_name(&item.title, item.year, item.tmdb_id, server_profile);

            let file_name = if !year_str.is_empty() {
                format!("{} ({}) [{}].{}", title_clean, year_str, quality, ext)
            } else {
                format!("{} [{}].{}", title_clean, quality, ext)
            };

            let effective_movies_root = state.effective_movies_dir().await;
            let active_movies_root = resolve_active_root_folder(
                state,
                &item.root_folder,
                &effective_movies_root,
                &effective_dl_dir,
                "Movies",
            );
            let dest_dir = active_movies_root.join(&folder_name);
            let dest_file = dest_dir.join(&file_name);

            ensure_destination_mount_ready(&dest_file, require_net).await?;
            copy_companion_subtitles(completed_file_path, &dest_file).await;

            let nas_rate_mbps = state.effective_nas_transfer_rate_mbps().await;
            hardlink_or_copy_with_rate(completed_file_path, &dest_file, nas_rate_mbps)
                .await
                .map_err(|e| format!("Hardlink/copy failed: {e}"))?;

            purge_superseded_movie_files(&dest_dir, &dest_file, item.file_path.as_deref());

            let orig_release = completed_file_path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string());
            let dest_str = dest_file.to_string_lossy().to_string();
            {
                let mut dl_svc = state.downloads.lock().await;
                if let Ok(dl_uuid) = Uuid::parse_str(download_id) {
                    let _ = dl_svc.update_target_path(&dl_uuid, &dest_file);
                }
                let _ = dl_svc.db().update_media_completed(&item.id, &dest_str, now);
                if let Some(ref rel) = orig_release {
                    let _ = dl_svc
                        .db()
                        .set_media_original_release_name(&item.id, rel, now);
                }
            }

            info!(
                "[ORGANIZER] Organized movie '{}' -> '{}'",
                item.title, dest_str
            );
            write_nfo_and_artwork_if_enabled(state, &dest_dir, &item, true).await;

            // Obtener subtítulos en segundo plano respetando configuración y lista negra
            Self::spawn_subtitle_auto_fetch(
                state,
                dest_file.clone(),
                orig_release,
                item.title.clone(),
                item.year,
                item.imdb_id.clone(),
                item.id.clone(),
                true,
                None,
            );

            Self::notify_media_servers(state);
            return Ok(Some(dest_file));
        }

        // 3. Respaldo: Identificación automática para descargas manuales de eMule/Kad/Torrent
        let file_stem = completed_file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let raw_filename = completed_file_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("");

        let clean_filename = fix_mojibake(raw_filename);
        let clean_stem = fix_mojibake(file_stem);

        // A. ¿Es un episodio de una serie conocida?
        let parent_dir_name = completed_file_path
            .parent()
            .filter(|p| {
                *p != effective_dl_dir.as_path()
                    && *p != state.config.default_download_dir.as_path()
                    && !state
                        .config
                        .extra_incoming_dirs
                        .iter()
                        .any(|d| d.as_path() == *p)
            })
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .map(fix_mojibake);
        let folder_season = parent_dir_name
            .as_deref()
            .and_then(crate::services::disk_scanner::extract_season_from_folder);

        if let Some((s_num, ep_num)) =
            crate::services::disk_scanner::extract_season_episode(folder_season, &clean_filename)
                .or_else(|| {
                    crate::services::disk_scanner::extract_compact_season_episode(&clean_filename)
                })
        {
            let file_tokens = crate::services::scorer::clean_title_tokens(&clean_stem);
            let parent_tokens = parent_dir_name
                .as_deref()
                .map(crate::services::scorer::clean_title_tokens)
                .unwrap_or_default();
            let mut matched_show = {
                let dl_svc = state.downloads.lock().await;
                let db = dl_svc.db();
                db.list_media_items(Some("tv"), None)
                    .ok()
                    .and_then(|shows| {
                        shows.into_iter().find(|s| {
                            [Some(s.title.as_str()), s.original_title.as_deref()]
                                .into_iter()
                                .flatten()
                                .any(|ref_title| {
                                    let show_tokens =
                                        crate::services::scorer::clean_title_tokens(ref_title);
                                    tokens_contain_all(&file_tokens, &show_tokens)
                                        || tokens_contain_all(&parent_tokens, &show_tokens)
                                })
                        })
                    })
            };

            // Si la serie aún no está en la mediateca, intentar identificarla automáticamente en TVDB/TMDB
            if matched_show.is_none() {
                let mut parsed_series_title = extract_series_title_from_stem(&clean_stem);
                if parsed_series_title.is_empty() && folder_season.is_none() {
                    if let Some(ref pdir) = parent_dir_name {
                        parsed_series_title = clean_movie_title(pdir);
                    }
                }
                let parsed_year = extract_year(&clean_stem);

                if !parsed_series_title.is_empty() {
                    let effective_series_root = state.effective_series_dir().await;
                    if let Ok(results) = state
                        .media_metadata
                        .search_shows(&parsed_series_title)
                        .await
                    {
                        let best = results.into_iter().find(|r| {
                            titles_match_strictly(
                                &parsed_series_title,
                                &r.title,
                                r.original_title.as_deref(),
                            ) && years_compatible(parsed_year, r.year)
                        });
                        if let Some(meta) = best {
                            let episodes_to_insert = if let Some(tv_id) = meta.tvdb_id {
                                state.media_metadata.get_show_episodes(tv_id).await.ok()
                            } else {
                                None
                            };
                            let id = Uuid::new_v4().to_string();
                            let item = MediaItem {
                                id: id.clone(),
                                tmdb_id: meta.tmdb_id,
                                tvdb_id: meta.tvdb_id,
                                imdb_id: meta.imdb_id,
                                media_type: "tv".to_string(),
                                title: meta.title,
                                original_title: meta.original_title,
                                year: meta.year.or(parsed_year),
                                overview: meta.overview,
                                poster_path: meta.poster_url,
                                backdrop_path: meta.backdrop_url,
                                status: "downloading".to_string(),
                                monitored: true,
                                quality_profile: "1080p-es".to_string(),
                                root_folder: effective_series_root.to_string_lossy().to_string(),
                                file_path: None,
                                original_release_name: None,
                                release_date: None,
                                digital_release_date: None,
                                release_status: None,
                                download_id: None,
                                created_at: now,
                                updated_at: now,
                            };

                            let mut dl_svc = state.downloads.lock().await;
                            let exclusions =
                                crate::services::media_exclusions::load_deleted_media_exclusions(
                                    &dl_svc,
                                );
                            if crate::services::media_exclusions::is_media_excluded(
                                &exclusions,
                                "tv",
                                &item.title,
                                item.tvdb_id,
                                item.tmdb_id,
                            ) {
                                warn!(
                                    "[ORGANIZER] Serie '{}' excluida tras borrado manual; se omite '{}'",
                                    item.title,
                                    completed_file_path.display()
                                );
                                return Ok(None);
                            }
                            let _ = dl_svc.db().insert_media_item(&item);
                            if let Some(eps) = episodes_to_insert {
                                let ep_items: Vec<EpisodeItem> = eps
                                    .into_iter()
                                    .map(|(s, ep, ep_title, air_date)| EpisodeItem {
                                        id: Uuid::new_v4().to_string(),
                                        media_id: id.clone(),
                                        season_number: s,
                                        episode_number: ep,
                                        title: ep_title,
                                        air_date,
                                        status: "wanted".to_string(),
                                        monitored: true,
                                        file_path: None,
                                        original_release_name: None,
                                        download_id: None,
                                        created_at: now,
                                        updated_at: now,
                                    })
                                    .collect();
                                if !ep_items.is_empty() {
                                    let _ = dl_svc.db_mut().insert_episodes_batch(&ep_items);
                                }
                            }
                            matched_show = Some(item);
                        }
                    }

                    if matched_show.is_none() && parsed_year.is_none() {
                        warn!(
                            "[ORGANIZER] No se pudo identificar '{}' como serie fiable (sin año ni coincidencia en TVDB/TMDB); se conserva en incoming",
                            completed_file_path.display()
                        );
                        return Ok(None);
                    }

                    if matched_show.is_none() {
                        let item = MediaItem {
                            id: Uuid::new_v4().to_string(),
                            tmdb_id: None,
                            tvdb_id: None,
                            imdb_id: None,
                            media_type: "tv".to_string(),
                            title: parsed_series_title,
                            original_title: None,
                            year: parsed_year,
                            overview: None,
                            poster_path: None,
                            backdrop_path: None,
                            status: "downloading".to_string(),
                            monitored: true,
                            quality_profile: "1080p-es".to_string(),
                            root_folder: effective_series_root.to_string_lossy().to_string(),
                            file_path: None,
                            original_release_name: None,
                            release_date: None,
                            digital_release_date: None,
                            release_status: None,
                            download_id: None,
                            created_at: now,
                            updated_at: now,
                        };
                        let dl_svc = state.downloads.lock().await;
                        let exclusions =
                            crate::services::media_exclusions::load_deleted_media_exclusions(
                                &dl_svc,
                            );
                        if crate::services::media_exclusions::is_media_excluded(
                            &exclusions,
                            "tv",
                            &item.title,
                            item.tvdb_id,
                            item.tmdb_id,
                        ) {
                            return Ok(None);
                        }
                        let _ = dl_svc.db().insert_media_item(&item);
                        matched_show = Some(item);
                    }
                }
            }

            if let Some(series) = matched_show {
                let existing_ep = {
                    let dl_svc = state.downloads.lock().await;
                    dl_svc
                        .db()
                        .get_episodes_for_media(&series.id)
                        .ok()
                        .and_then(|eps| {
                            eps.into_iter()
                                .find(|e| e.season_number == s_num && e.episode_number == ep_num)
                        })
                };

                let effective_series_root = state.effective_series_dir().await;
                let active_series_root = resolve_active_root_folder(
                    state,
                    &series.root_folder,
                    &effective_series_root,
                    &effective_dl_dir,
                    "Series",
                );
                ensure_destination_mount_ready(&active_series_root, require_net).await?;

                let series_title = sanitize_name(&series.title);
                let series_folder = resolve_series_folder_name(
                    &active_series_root,
                    &series.title,
                    series.year,
                    series.tvdb_id,
                    server_profile,
                );
                let season_folder = format!("Season {:02}", s_num);
                let dest_dir = active_series_root.join(&series_folder).join(&season_folder);

                let ep_title_clean = existing_ep
                    .as_ref()
                    .map(|e| sanitize_name(&e.title))
                    .unwrap_or_default();
                let ep_file_name = if !ep_title_clean.is_empty()
                    && !ep_title_clean.to_lowercase().starts_with("episode")
                    && !ep_title_clean.ends_with(".mkv")
                {
                    format!(
                        "{} - S{:02}E{:02} - {} [{}].{}",
                        series_title, s_num, ep_num, ep_title_clean, quality, ext
                    )
                } else {
                    format!(
                        "{} - S{:02}E{:02} [{}].{}",
                        series_title, s_num, ep_num, quality, ext
                    )
                };

                let dest_file = dest_dir.join(&ep_file_name);
                let old_ep_fp = existing_ep.as_ref().and_then(|e| e.file_path.clone());

                ensure_destination_mount_ready(&dest_file, require_net).await?;
                copy_companion_subtitles(completed_file_path, &dest_file).await;

                let nas_rate_mbps = state.effective_nas_transfer_rate_mbps().await;
                hardlink_or_copy_with_rate(completed_file_path, &dest_file, nas_rate_mbps)
                    .await
                    .map_err(|e| format!("Hardlink/copy failed: {e}"))?;

                purge_superseded_episode_files(
                    &dest_dir,
                    s_num,
                    ep_num,
                    &dest_file,
                    old_ep_fp.as_deref(),
                );

                let dest_str = dest_file.to_string_lossy().to_string();
                {
                    let mut dl_svc = state.downloads.lock().await;
                    if let Ok(dl_uuid) = Uuid::parse_str(download_id) {
                        let _ = dl_svc.update_target_path(&dl_uuid, &dest_file);
                    }
                    let orig_release = completed_file_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(|s| s.to_string());
                    if let Some(mut ep) = existing_ep {
                        ep.file_path = Some(dest_str.clone());
                        if orig_release.is_some() {
                            ep.original_release_name = orig_release;
                        }
                        ep.status = "completed".to_string();
                        ep.download_id = Some(download_id.to_string());
                        ep.updated_at = now;
                        let _ = dl_svc.db().insert_episode(&ep);
                    } else {
                        let ep_id = Uuid::new_v4().to_string();
                        let ep_item = EpisodeItem {
                            id: ep_id,
                            media_id: series.id.clone(),
                            season_number: s_num,
                            episode_number: ep_num,
                            title: ep_file_name.clone(),
                            air_date: None,
                            status: "completed".to_string(),
                            monitored: true,
                            file_path: Some(dest_str.clone()),
                            original_release_name: orig_release,
                            download_id: Some(download_id.to_string()),
                            created_at: now,
                            updated_at: now,
                        };
                        let _ = dl_svc.db().insert_episode(&ep_item);
                    }
                    let all_eps = dl_svc
                        .db()
                        .get_episodes_for_media(&series.id)
                        .unwrap_or_default();
                    let remaining = all_eps
                        .iter()
                        .filter(|e| e.monitored && e.status != "completed")
                        .count();
                    if !all_eps.is_empty() && remaining == 0 {
                        let _ = dl_svc
                            .db()
                            .update_media_status(&series.id, "completed", None, now);
                        info!("[ORGANIZER] Todos los episodios completados para '{}'; serie marcada como completada", series.title);
                    }
                }

                info!(
                    "[ORGANIZER] Auto-organized manual download episode '{} S{:02}E{:02}' -> '{}'",
                    series.title, s_num, ep_num, dest_str
                );

                Self::spawn_subtitle_auto_fetch(
                    state,
                    dest_file.clone(),
                    completed_file_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(str::to_string),
                    series.title.clone(),
                    series.year,
                    series.imdb_id.clone(),
                    series.id.clone(),
                    false,
                    Some((s_num, ep_num)),
                );

                Self::notify_media_servers(state);
                let series_root_dir = active_series_root.join(&series_folder);
                write_nfo_and_artwork_if_enabled(state, &series_root_dir, &series, false).await;
                return Ok(Some(dest_file));
            }
        }

        // B. ¿Es una película?
        if crate::services::disk_scanner::looks_like_tv_episode_filename(&clean_filename) {
            warn!(
                "[ORGANIZER] Archivo '{}' descartado en respaldo de películas porque tiene patrón de episodio de TV",
                completed_file_path.display()
            );
            return Ok(None);
        }

        let parsed_year = extract_year(&clean_stem);
        let parsed_title = clean_movie_title(&clean_stem);

        if !parsed_title.is_empty() {
            let dl_svc = state.downloads.lock().await;
            let db = dl_svc.db();

            let mut matched_movie = None;
            if let Ok(movies) = db.list_media_items(Some("movie"), None) {
                matched_movie = movies.into_iter().find(|m| {
                    titles_match_strictly(&parsed_title, &m.title, m.original_title.as_deref())
                        && years_compatible(parsed_year, m.year)
                });
            }
            drop(dl_svc);

            if matched_movie.is_none() {
                if let Ok(results) = state.media_metadata.search_movies(&parsed_title).await {
                    let best = results.into_iter().find(|r| {
                        titles_match_strictly(&parsed_title, &r.title, r.original_title.as_deref())
                            && years_compatible(parsed_year, r.year)
                    });

                    let effective_movies_root = state.effective_movies_dir().await;
                    if let Some(meta) = best {
                        let id = Uuid::new_v4().to_string();
                        let item = MediaItem {
                            id: id.clone(),
                            tmdb_id: meta.tmdb_id,
                            imdb_id: meta.imdb_id,
                            tvdb_id: None,
                            media_type: "movie".to_string(),
                            title: meta.title,
                            original_title: meta.original_title,
                            year: meta.year.or(parsed_year),
                            overview: meta.overview,
                            poster_path: meta.poster_url,
                            backdrop_path: meta.backdrop_url,
                            status: "completed".to_string(),
                            monitored: true,
                            quality_profile: "1080p-es".to_string(),
                            root_folder: effective_movies_root.to_string_lossy().to_string(),
                            file_path: None,
                            original_release_name: None,
                            release_date: None,
                            digital_release_date: None,
                            release_status: None,
                            download_id: Some(download_id.to_string()),
                            created_at: now,
                            updated_at: now,
                        };
                        let dl_svc = state.downloads.lock().await;
                        let exclusions =
                            crate::services::media_exclusions::load_deleted_media_exclusions(
                                &dl_svc,
                            );
                        if !crate::services::media_exclusions::is_media_excluded(
                            &exclusions,
                            "movie",
                            &item.title,
                            item.tvdb_id,
                            item.tmdb_id,
                        ) {
                            let _ = dl_svc.db().insert_media_item(&item);
                        }
                        matched_movie = Some(item);
                    }
                }
            }

            if matched_movie.is_none() && parsed_year.is_none() {
                warn!(
                    "[ORGANIZER] No se pudo identificar '{}' como película fiable (sin año ni coincidencia en TMDB); se conserva en incoming",
                    completed_file_path.display()
                );
                return Ok(None);
            }

            let effective_movies_root = state.effective_movies_dir().await;
            let was_new_movie = matched_movie.is_none();
            let final_movie = matched_movie.unwrap_or_else(|| MediaItem {
                id: Uuid::new_v4().to_string(),
                tmdb_id: None,
                imdb_id: None,
                tvdb_id: None,
                media_type: "movie".to_string(),
                title: parsed_title.clone(),
                original_title: None,
                year: parsed_year,
                overview: None,
                poster_path: None,
                backdrop_path: None,
                status: "completed".to_string(),
                monitored: true,
                quality_profile: "1080p-es".to_string(),
                root_folder: effective_movies_root.to_string_lossy().to_string(),
                file_path: None,
                original_release_name: None,
                release_date: None,
                digital_release_date: None,
                release_status: None,
                download_id: Some(download_id.to_string()),
                created_at: now,
                updated_at: now,
            });

            let year_str = final_movie.year.map(|y| y.to_string()).unwrap_or_default();
            let title_clean = sanitize_name(&final_movie.title);

            let folder_name = format_movie_folder_name(
                &final_movie.title,
                final_movie.year,
                final_movie.tmdb_id,
                server_profile,
            );

            let file_name = if !year_str.is_empty() {
                format!("{} ({}) [{}].{}", title_clean, year_str, quality, ext)
            } else {
                format!("{} [{}].{}", title_clean, quality, ext)
            };

            let active_movies_root = resolve_active_root_folder(
                state,
                &final_movie.root_folder,
                &effective_movies_root,
                &effective_dl_dir,
                "Movies",
            );
            let dest_dir = active_movies_root.join(&folder_name);
            let dest_file = dest_dir.join(&file_name);

            ensure_destination_mount_ready(&dest_file, require_net).await?;
            copy_companion_subtitles(completed_file_path, &dest_file).await;

            let nas_rate_mbps = state.effective_nas_transfer_rate_mbps().await;
            hardlink_or_copy_with_rate(completed_file_path, &dest_file, nas_rate_mbps)
                .await
                .map_err(|e| format!("Hardlink/copy failed: {e}"))?;

            purge_superseded_movie_files(&dest_dir, &dest_file, final_movie.file_path.as_deref());

            let orig_release = completed_file_path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string());
            let dest_str = dest_file.to_string_lossy().to_string();
            {
                let mut dl_svc = state.downloads.lock().await;
                if let Ok(dl_uuid) = Uuid::parse_str(download_id) {
                    let _ = dl_svc.update_target_path(&dl_uuid, &dest_file);
                }
                if was_new_movie {
                    let exclusions =
                        crate::services::media_exclusions::load_deleted_media_exclusions(&dl_svc);
                    if !crate::services::media_exclusions::is_media_excluded(
                        &exclusions,
                        "movie",
                        &final_movie.title,
                        final_movie.tvdb_id,
                        final_movie.tmdb_id,
                    ) {
                        let _ = dl_svc.db().insert_media_item(&final_movie);
                    }
                }
                let _ = dl_svc
                    .db()
                    .update_media_completed(&final_movie.id, &dest_str, now);
                if let Some(ref rel) = orig_release {
                    let _ = dl_svc
                        .db()
                        .set_media_original_release_name(&final_movie.id, rel, now);
                }
            }

            info!(
                "[ORGANIZER] Auto-organized manual download movie '{}' -> '{}'",
                final_movie.title, dest_str
            );
            write_nfo_and_artwork_if_enabled(state, &dest_dir, &final_movie, true).await;

            Self::spawn_subtitle_auto_fetch(
                state,
                dest_file.clone(),
                orig_release,
                final_movie.title.clone(),
                final_movie.year,
                final_movie.imdb_id.clone(),
                final_movie.id.clone(),
                true,
                None,
            );

            Self::notify_media_servers(state);
            return Ok(Some(dest_file));
        }

        Ok(None)
    }

    /// Barrido completo sobre descargas activas de eMule y torrents de BitTorrent para organizar archivos terminados
    pub async fn sweep_and_organize(state: &AppState) -> Value {
        if !is_organize_enabled(state).await {
            return serde_json::json!({ "organized": [], "skipped": "simple_mode" });
        }
        let mut organized_files = Vec::new();

        // 1. Comprobar descargas de eMule
        let completed_ed2k: Vec<(String, PathBuf)> = {
            let dl_svc = state.downloads.lock().await;
            let list = dl_svc.list_download_details();
            list.into_iter()
                .filter(|d| d.snapshot.status == "completed")
                .map(|d| (d.snapshot.id.to_string(), PathBuf::from(d.target_path)))
                .collect()
        };

        let effective_dl_dir = state.effective_download_dir().await;
        for (dl_id, path) in completed_ed2k {
            if path.is_file() && !is_already_in_organized_library(state, &path).await {
                if let Ok(Some(dest)) = Self::organize_download(state, &dl_id, &path).await {
                    organized_files.push(json!({
                        "protocol": "ed2k",
                        "downloadId": dl_id,
                        "source": path.to_string_lossy(),
                        "target": dest.to_string_lossy()
                    }));
                }
            }
        }

        // 2. Comprobar torrents de BitTorrent
        if let Ok(torrent_engine) = state.torrent_engine().await {
            let torrents = torrent_engine.list();
            for tor in torrents {
                if tor.status == "completed" {
                    let out_dir = PathBuf::from(&tor.output_dir);
                    // Archivo individual o directorio
                    let candidate = out_dir.join(&tor.name);
                    let mut torrent_organized_any = false;
                    let mut all_organized = true;
                    if candidate.is_file() {
                        match Self::organize_download(state, &tor.info_hash, &candidate).await {
                            Ok(Some(dest)) => {
                                torrent_organized_any = true;
                                organized_files.push(json!({
                                    "protocol": "torrent",
                                    "downloadId": tor.info_hash,
                                    "source": candidate.to_string_lossy(),
                                    "target": dest.to_string_lossy()
                                }));
                            }
                            _ => {
                                all_organized = false;
                            }
                        }
                    } else if candidate.is_dir() {
                        // Escanear directorio hasta MAX_TORRENT_SCAN_DEPTH en busca de archivos de vídeo sin bloquear Tokio
                        let cand_clone = candidate.clone();
                        let video_files = tokio::task::spawn_blocking(move || {
                            fn collect_videos(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
                                if depth > MAX_TORRENT_SCAN_DEPTH {
                                    return;
                                }
                                if let Ok(entries) = std::fs::read_dir(dir) {
                                    for entry in entries.flatten() {
                                        let p = entry.path();
                                        if p.is_dir() {
                                            collect_videos(&p, depth + 1, out);
                                        } else if p.is_file()
                                            && p.file_name()
                                                .and_then(|n| n.to_str())
                                                .is_some_and(mule_network_policy::content_policy::is_allowed_video_filename)
                                        {
                                            out.push(p);
                                        }
                                    }
                                }
                            }
                            let mut out = Vec::new();
                            collect_videos(&cand_clone, 0, &mut out);
                            out
                        })
                        .await
                        .unwrap_or_default();
                        for p in video_files {
                            match Self::organize_download(state, &tor.info_hash, &p).await {
                                Ok(Some(dest)) => {
                                    torrent_organized_any = true;
                                    organized_files.push(json!({
                                        "protocol": "torrent",
                                        "downloadId": tor.info_hash,
                                        "source": p.to_string_lossy(),
                                        "target": dest.to_string_lossy()
                                    }));
                                }
                                _ => {
                                    all_organized = false;
                                }
                            }
                        }
                    }

                    // Solo eliminar el torrent y sus residuos en incoming cuando todos sus vídeos se hayan organizado
                    // (o si el candidato ya no existe en disco).
                    if (torrent_organized_any && all_organized)
                        || !tokio::fs::try_exists(&candidate).await.unwrap_or(false)
                    {
                        let _ = torrent_engine.delete(tor.id, true).await;
                        if candidate.is_dir() {
                            let _ = tokio::fs::remove_dir_all(&candidate).await;
                        } else if candidate.is_file() {
                            let _ = tokio::fs::remove_file(&candidate).await;
                        }
                        info!(
                            "[ORGANIZER] Cleaned up completed torrent '{}' from incoming after organization",
                            tor.name
                        );
                    }
                }
            }
        }

        // 3. Escanear directorios de descarga y los directorios adicionales configurados en busca de archivos de vídeo independientes
        let mut incoming_dirs = vec![effective_dl_dir, state.config.default_download_dir.clone()];
        for d in &state.config.extra_incoming_dirs {
            if !incoming_dirs.contains(d) {
                incoming_dirs.push(d.clone());
            }
        }

        for inc_dir in &incoming_dirs {
            let dir_clone = inc_dir.clone();
            let standalone_candidates = tokio::task::spawn_blocking(move || {
                let mut out = Vec::new();
                if dir_clone.is_dir() {
                    if let Ok(entries) = std::fs::read_dir(&dir_clone) {
                        for entry in entries.flatten() {
                            let p = entry.path();
                            if p.is_file() {
                                let size = p.metadata().map(|m| m.len()).unwrap_or(0);
                                if size >= MIN_STANDALONE_VIDEO_BYTES
                                    && p.file_name()
                                        .and_then(|n| n.to_str())
                                        .is_some_and(mule_network_policy::content_policy::is_allowed_video_filename)
                                {
                                    out.push(p);
                                }
                            }
                        }
                    }
                }
                out
            })
            .await
            .unwrap_or_default();

            for p in standalone_candidates {
                if !is_already_in_organized_library(state, &p).await {
                    let pseudo_id = format!(
                        "manual-{}",
                        p.file_name().unwrap_or_default().to_string_lossy()
                    );
                    if let Ok(Some(dest)) = Self::organize_download(state, &pseudo_id, &p).await {
                        organized_files.push(json!({
                        "protocol": "manual",
                                    "downloadId": pseudo_id,
                                    "source": p.to_string_lossy(),
                                    "target": dest.to_string_lossy()
                                }));
                    }
                }
            }
        }

        json!({
            "organized": organized_files
        })
    }
}
