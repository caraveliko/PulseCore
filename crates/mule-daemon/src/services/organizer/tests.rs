// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach" & Antigravity

use super::fs_ops::*;
use super::naming::*;
use super::nfo::*;
use super::service::MediaOrganizer;
use crate::state::AppState;
use mule_core::model::{EpisodeItem, MediaItem};
use serde_json::json;

#[test]
fn test_fix_mojibake() {
    assert_eq!(fix_mojibake("La cabaÃ±a (2017)"), "La cabaña (2017)");
    assert_eq!(fix_mojibake("Normal Title (2020)"), "Normal Title (2020)");
}

#[test]
fn test_extract_year_organizer() {
    assert_eq!(extract_year("La cabaña (2017)"), Some(2017));
    assert_eq!(extract_year("The.Matrix.1999.1080p"), Some(1999));
    assert_eq!(extract_year("Title Without Year"), None);
}

#[test]
fn test_clean_movie_title() {
    assert_eq!(clean_movie_title("La cabaña (2017)"), "La cabaña");
    assert_eq!(clean_movie_title("The Matrix (1999) [1080p]"), "The Matrix");
    assert_eq!(clean_movie_title("Oddity.2024.1080p.x264"), "Oddity");
}

#[tokio::test]
async fn test_hardlink_or_copy_removes_source_from_incoming() {
    use tempfile::tempdir;
    let incoming_dir = tempdir().unwrap();
    let library_dir = tempdir().unwrap();

    let src_file = incoming_dir.path().join("Episode.S01E01.mkv");
    std::fs::write(&src_file, b"test video data payload").unwrap();

    let tgt_file = library_dir
        .path()
        .join("Series")
        .join("Season 01")
        .join("Series - S01E01 [1080p].mkv");

    hardlink_or_copy(&src_file, &tgt_file).await.unwrap();

    assert!(
        tgt_file.exists(),
        "Target file must exist in organized library"
    );
    assert!(
        !src_file.exists(),
        "Source file must be unlinked from incoming directory"
    );
    assert_eq!(
        std::fs::read(&tgt_file).unwrap(),
        b"test video data payload"
    );
}

#[tokio::test]
async fn test_nas_root_dir_priority_and_localized_autodiscovery() {
    use tempfile::tempdir;
    let data_dir = tempdir().unwrap();
    let nas_dir = tempdir().unwrap();
    std::fs::create_dir(nas_dir.path().join("Películas")).unwrap();
    std::fs::create_dir(nas_dir.path().join("TV Shows")).unwrap();

    let cfg = crate::config::DaemonConfig::new(data_dir.path().to_path_buf(), "tok");
    let stale_local_movies = cfg.default_download_dir.join("media").join("Movies");
    let dl_svc =
        crate::services::downloads::DownloadService::in_memory(data_dir.path().join("temp"))
            .unwrap();
    let state = AppState::new(cfg, dl_svc);

    // Simular una petición antigua de UI que envía nasRootDir junto al fallback local en moviesDir
    crate::rpc::handlers::settings::handle_settings_set(
        &state,
        Some(json!({
            "nasRootDir": nas_dir.path().to_string_lossy(),
            "moviesDir": stale_local_movies.to_string_lossy(),
        })),
    )
    .await
    .unwrap();

    assert_eq!(
        state.effective_movies_dir().await,
        nas_dir.path().join("Películas")
    );
    assert_eq!(
        state.effective_series_dir().await,
        nas_dir.path().join("TV Shows")
    );

    let settings_resp = crate::rpc::handlers::settings::handle_settings_get(&state)
        .await
        .unwrap();
    assert_eq!(settings_resp["moviesDir"], "");
    assert_eq!(
        settings_resp["effectiveMoviesDir"],
        nas_dir.path().join("Películas").to_string_lossy().as_ref()
    );
    assert_eq!(
        settings_resp["effectiveSeriesDir"],
        nas_dir.path().join("TV Shows").to_string_lossy().as_ref()
    );
}

#[tokio::test]
async fn test_organizer_require_network_mount_blocks_local_destination() {
    use tempfile::tempdir;
    let data_dir = tempdir().unwrap();
    let nas_dir = tempdir().unwrap();
    let incoming_dir = tempdir().unwrap();

    let cfg = crate::config::DaemonConfig::new(data_dir.path().to_path_buf(), "tok");
    let dl_svc =
        crate::services::downloads::DownloadService::in_memory(data_dir.path().join("temp"))
            .unwrap();
    let state = AppState::new(cfg, dl_svc);

    crate::rpc::handlers::settings::handle_settings_set(
        &state,
        Some(json!({
            "nasRootDir": nas_dir.path().to_string_lossy(),
            "nasRequireNfs": true,
        })),
    )
    .await
    .unwrap();

    let item = MediaItem {
        id: "movie-guard-1".to_string(),
        tmdb_id: Some(603),
        imdb_id: None,
        tvdb_id: None,
        media_type: "movie".to_string(),
        title: "The Matrix".to_string(),
        original_title: None,
        year: Some(1999),
        overview: None,
        poster_path: None,
        backdrop_path: None,
        status: "downloading".to_string(),
        monitored: true,
        quality_profile: "1080p-es".to_string(),
        root_folder: nas_dir.path().join("Movies").to_string_lossy().to_string(),
        file_path: None,
        original_release_name: None,
        release_date: None,
        digital_release_date: None,
        release_status: None,
        download_id: Some("dl-guard-1".to_string()),
        created_at: 1,
        updated_at: 1,
    };
    {
        let dl_guard = state.downloads.lock().await;
        dl_guard.db().insert_media_item(&item).unwrap();
    }

    let src_file = incoming_dir.path().join("The.Matrix.1999.1080p.mkv");
    std::fs::write(&src_file, b"video payload").unwrap();

    let res = MediaOrganizer::organize_download(&state, "dl-guard-1", &src_file).await;
    assert!(
        res.is_err(),
        "Debe bloquear la transferencia a disco local cuando nasRequireNfs está activo"
    );
    assert!(
        src_file.exists(),
        "El archivo fuente en incoming debe conservarse intacto"
    );
    assert!(
        !nas_dir.path().join("Movies").exists(),
        "No debe crear subcarpetas en destino bloqueado"
    );
}

#[test]
fn test_format_folder_names_by_profile() {
    assert_eq!(
        format_movie_folder_name(
            "Matrix",
            Some(1999),
            Some(603),
            MediaServerProfile::Jellyfin
        ),
        "Matrix (1999) [tmdbid-603]"
    );
    assert_eq!(
        format_movie_folder_name("Matrix", Some(1999), Some(603), MediaServerProfile::Kodi),
        "Matrix (1999)"
    );
    assert_eq!(
        format_movie_folder_name("Matrix", Some(1999), Some(603), MediaServerProfile::Local),
        "Matrix (1999)"
    );
    assert_eq!(
        format_series_folder_name(
            "Band of Brothers",
            Some(2001),
            Some(74205),
            MediaServerProfile::Jellyfin
        ),
        "Band of Brothers (2001) [tvdbid-74205]"
    );
    assert_eq!(
        format_series_folder_name(
            "Band of Brothers",
            Some(2001),
            Some(74205),
            MediaServerProfile::Local
        ),
        "Band of Brothers (2001)"
    );
    assert_eq!(
        MediaServerProfile::from_str_lossy("plex"),
        MediaServerProfile::Jellyfin
    );
    assert_eq!(
        MediaServerProfile::from_str_lossy("dlna"),
        MediaServerProfile::Local
    );
}

#[test]
fn test_build_movie_nfo_xml_escapes_special_chars() {
    let item = MediaItem {
        id: "m1".to_string(),
        tmdb_id: Some(603),
        imdb_id: Some("tt0133093".to_string()),
        tvdb_id: None,
        media_type: "movie".to_string(),
        title: "Tom & Jerry <Test>".to_string(),
        original_title: None,
        year: Some(1999),
        overview: Some("Sinopsis \"especial\"".to_string()),
        poster_path: None,
        backdrop_path: None,
        status: "completed".to_string(),
        monitored: true,
        quality_profile: "1080p-es".to_string(),
        root_folder: "/movies".to_string(),
        file_path: None,
        original_release_name: None,
        release_date: None,
        digital_release_date: None,
        release_status: None,
        download_id: None,
        created_at: 1,
        updated_at: 1,
    };
    let xml = build_movie_nfo_xml(&item);
    assert!(xml.contains("<title>Tom &amp; Jerry &lt;Test&gt;</title>"));
    assert!(xml.contains("<plot>Sinopsis &quot;especial&quot;</plot>"));
    assert!(xml.contains("<uniqueid type=\"tmdb\" default=\"true\">603</uniqueid>"));
}

#[test]
fn test_titles_match_strictly_rejects_substrings_and_non_latin_empty() {
    assert!(!titles_match_strictly(
        "308 Dos hombres desnudos en una bañera caliente",
        "Alien: El octavo pasajero",
        Some("Alien")
    ));
    assert!(!titles_match_strictly(
        "South Park 404 Timmy",
        "Cure",
        Some("キュア")
    ));
    assert!(!titles_match_strictly(
        "301 Selva Puta Selva",
        "Selma",
        None
    ));
    assert!(titles_match_strictly(
        "South Park Bigger, Longer & Uncut",
        "South Park: Bigger, Longer & Uncut",
        None
    ));
}

#[tokio::test]
async fn test_organize_season_pack_matches_exact_episode_and_rejects_unmatched_episodes_as_movies()
{
    use tempfile::tempdir;
    let data_dir = tempdir().unwrap();
    let nas_dir = tempdir().unwrap();
    let incoming_dir = tempdir().unwrap();
    std::fs::create_dir(nas_dir.path().join("Peliculas")).unwrap();
    std::fs::create_dir(nas_dir.path().join("Series")).unwrap();

    let cfg = crate::config::DaemonConfig::new(data_dir.path().to_path_buf(), "tok");
    let dl_svc =
        crate::services::downloads::DownloadService::in_memory(data_dir.path().join("temp"))
            .unwrap();
    let state = AppState::new(cfg, dl_svc);

    crate::rpc::handlers::settings::handle_settings_set(
        &state,
        Some(json!({
            "nasRootDir": nas_dir.path().to_string_lossy(),
            "nasRequireNfs": false,
            "generateNfoAndArtwork": false,
        })),
    )
    .await
    .unwrap();

    let show = MediaItem {
        id: "show-sp".to_string(),
        tmdb_id: Some(2190),
        imdb_id: None,
        tvdb_id: Some(75897),
        media_type: "tv".to_string(),
        title: "South Park".to_string(),
        original_title: None,
        year: Some(1997),
        overview: None,
        poster_path: None,
        backdrop_path: None,
        status: "downloading".to_string(),
        monitored: true,
        quality_profile: "1080p-es".to_string(),
        root_folder: nas_dir.path().join("Series").to_string_lossy().to_string(),
        file_path: None,
        original_release_name: None,
        release_date: None,
        digital_release_date: None,
        release_status: None,
        download_id: None,
        created_at: 1,
        updated_at: 1,
    };
    let ep1 = EpisodeItem {
        id: "ep-sp-301".to_string(),
        media_id: "show-sp".to_string(),
        season_number: 3,
        episode_number: 1,
        title: "Rainforest Shmainforest".to_string(),
        air_date: None,
        status: "downloading".to_string(),
        monitored: true,
        file_path: None,
        original_release_name: None,
        download_id: Some("pack-sp-t03".to_string()),
        created_at: 1,
        updated_at: 1,
    };
    let ep2 = EpisodeItem {
        id: "ep-sp-302".to_string(),
        media_id: "show-sp".to_string(),
        season_number: 3,
        episode_number: 2,
        title: "Spontaneous Combustion".to_string(),
        air_date: None,
        status: "downloading".to_string(),
        monitored: true,
        file_path: None,
        original_release_name: None,
        download_id: Some("pack-sp-t03".to_string()),
        created_at: 1,
        updated_at: 1,
    };
    {
        let dl_guard = state.downloads.lock().await;
        dl_guard.db().insert_media_item(&show).unwrap();
        dl_guard.db().insert_episode(&ep1).unwrap();
        dl_guard.db().insert_episode(&ep2).unwrap();
    }

    let f_ep2 = incoming_dir
        .path()
        .join("302 Combustion Espontanea [By Macleod].avi");
    std::fs::write(&f_ep2, b"ep2").unwrap();
    let res_ep2 = MediaOrganizer::organize_download(&state, "pack-sp-t03", &f_ep2)
        .await
        .unwrap();
    assert!(
        res_ep2.is_some(),
        "El episodio 302 del pack debe organizarse en Series"
    );
    let dest_ep2 = res_ep2.unwrap();
    assert!(
        dest_ep2.to_string_lossy().contains("S03E02"),
        "El archivo 302 debe ir a S03E02 y no a S03E01: {}",
        dest_ep2.display()
    );

    let f_unmatched = incoming_dir
        .path()
        .join("305 Jakovasaurio [By Macleod].avi");
    std::fs::write(&f_unmatched, b"ep5").unwrap();
    let res_unmatched = MediaOrganizer::organize_download(&state, "manual-305", &f_unmatched)
        .await
        .unwrap();
    assert!(
            res_unmatched.is_none(),
            "Un archivo con patrón de episodio sin serie coincidente nunca debe clasificarse como película"
        );
    assert!(
        f_unmatched.exists(),
        "El archivo no clasificado debe permanecer en incoming"
    );
    let dl_guard = state.downloads.lock().await;
    let movies = dl_guard.db().list_media_items(Some("movie"), None).unwrap();
    assert!(
        movies.is_empty(),
        "No debe haberse creado ninguna película falsa"
    );
}

#[test]
fn test_extract_series_title_from_stem() {
    assert_eq!(extract_series_title_from_stem("Devs.S01E01"), "Devs");
    assert_eq!(
        extract_series_title_from_stem("Devs.2020.S01E06.1080p.WEB-DL"),
        "Devs"
    );
    assert_eq!(
        extract_series_title_from_stem("The.Last.of.Us.S01E01.1080p"),
        "The Last of Us"
    );
    assert_eq!(
        extract_series_title_from_stem("South Park - 1x01 - Cartman"),
        "South Park"
    );
    assert_eq!(
        extract_series_title_from_stem("La.casa.del.dragon.Cap.101"),
        "La casa del dragon"
    );
}
