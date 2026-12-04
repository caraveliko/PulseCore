// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

use serde_json::{json, Value};

use super::are_paths_on_same_device;
use crate::error::JsonRpcError;
use crate::state::AppState;

/// Valor centinela devuelto cuando una clave API está configurada, para no exponerla en texto plano.
pub(crate) const MASKED_SECRET_SENTINEL: &str = "••••••••";

pub async fn handle_settings_get(state: &AppState) -> Result<Value, JsonRpcError> {
    let all_settings = state.downloads.lock().await.get_all_settings()?;
    let get_str = |key: &str| -> Option<&str> { all_settings.get(key).map(|s| s.as_str()) };
    let get_bool = |key: &str, default: bool| -> bool {
        get_str(key)
            .map(|v| matches!(v.trim().to_lowercase().as_str(), "1" | "true" | "on"))
            .unwrap_or(default)
    };
    let get_u64 = |key: &str, default: u64| -> u64 {
        get_str(key)
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(default)
    };
    let get_usize =
        |key: &str| -> Option<usize> { get_str(key).and_then(|s| s.trim().parse::<usize>().ok()) };

    let custom_dir = get_str("default_download_directory").map(str::to_string);
    let retention_days = get_str("history_retention_days")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(30);
    let max_global =
        get_usize("max_global_download_peers").unwrap_or(state.config.max_global_download_peers);
    let max_per_file =
        get_usize("max_peers_per_download").unwrap_or(state.config.max_peers_per_download);
    let min_per_file =
        get_usize("min_peers_per_download").unwrap_or(state.config.min_peers_per_download);
    let max_active_downloads = get_usize("max_active_downloads").unwrap_or(30);
    let share_dir = get_str("share_download_dir")
        .map(|v| !matches!(v, "0" | "false" | "off"))
        .unwrap_or(true);
    let nickname = get_str("nickname")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("eMuleRust")
        .to_string();
    let obf_enabled = get_bool("obfuscation_enabled", state.config.obfuscation_enabled);
    let obf_required = get_bool("obfuscation_required", state.config.obfuscation_required);
    let max_conn = get_usize("max_connections")
        .map(|v| v.clamp(1, mule_network_policy::MAX_PEER_CONNECTIONS_CAP))
        .unwrap_or(state.network_policy.budgets().max_active_peer_connections);
    let conn_per_min = get_str("max_conn_per_min")
        .and_then(|s| s.parse::<u32>().ok())
        .map(|v| v.clamp(1, 1200))
        .unwrap_or(state.network_policy.budgets().rate_limit_per_min);
    let max_queue = get_usize("max_upload_queue")
        .map(|v| v.clamp(10, 5000))
        .unwrap_or(crate::services::upload_queue::MAX_UPLOAD_QUEUE);

    let uss_enabled = state.uss.config().enabled;
    let upnp_enabled = state.upnp.snapshot().await.enabled;
    let cap_dl = get_u64("capacity_download_kbs", 0);
    let cap_ul = get_u64("capacity_upload_kbs", 0);
    let current_dir = custom_dir
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| state.config.default_download_dir.clone());

    let bools = {
        let min_up = get_u64("min_upload_kbs", 1);

        let default_local_media = state.config.default_download_dir.join("media");
        let nas_root_persisted = get_str("nas_root_dir")
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let env_nas = (state.config.nas_root_dir != default_local_media
            && !state.config.nas_root_dir.as_os_str().is_empty())
        .then(|| state.config.nas_root_dir.to_string_lossy().to_string());
        let nas_root_dir_out = if !nas_root_persisted.is_empty() {
            nas_root_persisted
        } else {
            env_nas.unwrap_or_default()
        };
        let nas_root_active = !nas_root_dir_out.is_empty();

        let custom_media_dir = |key: &str, subdir: &str, cfg_dir: &std::path::Path| -> String {
            let persisted = get_str(key)
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            if !persisted.is_empty() {
                if nas_root_active
                    && state.is_default_local_media_subdir(
                        std::path::Path::new(&persisted),
                        &current_dir,
                        subdir,
                    )
                {
                    return String::new();
                }
                return persisted;
            }
            if !nas_root_active
                && !cfg_dir.as_os_str().is_empty()
                && !state.is_default_local_media_subdir(cfg_dir, &current_dir, subdir)
            {
                return cfg_dir.to_string_lossy().to_string();
            }
            String::new()
        };

        let mut base_settings = json!({
            "minUploadKbs": min_up,
            "smartSlotTargetKbs": get_u64("smart_slot_target_kbs", 0),
            "ichEnabled": get_bool("ich_enabled", true),
            "rememberCancelled": get_bool("remember_cancelled", true),
            "rememberDownloaded": get_bool("remember_downloaded", true),
            "serverReconnect": get_bool("server_reconnect", true),
            "serverAutoconnect": get_bool("server_autoconnect", false),
            "serverAutoremoveDead": get_bool("server_autoremove_dead", true),
            "serverAutoupdateList": get_bool("server_autoupdate_list", false),
            "safeConnect": get_bool("safe_connect", false),
            // eMule `DAPPref`/`UAPPref` — por defecto `true` en ambos casos.
            "autoPriorityNewDownloads": get_bool("auto_priority_new_downloads", true),
            "autoPriorityUploads": get_bool("auto_priority_uploads", true),
            // Opciones propias de eMuleRust (sin equivalente en eMule).
            "identityRotationHours": get_u64("identity_rotation_hours", 0),
            "dailyUploadQuotaGb": get_u64("daily_upload_quota_gb", 0),
            "quotaEcoUploadKbs": get_u64("quota_eco_upload_kbs", 0),
            "uploadQuotaUsedBytes": get_u64("upload_quota_used_bytes", 0),
            "paranoidMode": get_bool("paranoid_mode", false),
            "swarmHealing": get_bool("swarm_healing", true),
            "serverAutoupdatePath": get_str("server_autoupdate_path").unwrap_or_default(),
            "tempDir": get_str("temp_dir").unwrap_or_default(),
            "moviesDir": custom_media_dir("movies_dir", "Movies", &state.config.movies_dir),
            "seriesDir": custom_media_dir("series_dir", "Series", &state.config.series_dir),
            "nasRootDir": nas_root_dir_out,
            "nasRequireNfs": get_bool("nas_require_nfs", false),
            "autoGrabberEnabled": get_bool("auto_grabber_enabled", true),
            "organizeEnabled": get_bool("organize_enabled", true),
            "mediaServerProfile": match get_str("media_server_profile") {
                Some("kodi") => "kodi",
                Some("local") => "local",
                _ => "jellyfin",
            },
            "generateNfoAndArtwork": get_bool("generate_nfo_and_artwork", true),
            "qualityUpgradeEnabled": get_bool("quality_upgrade_enabled", true),
            "qualityMaxResolution": get_str("quality_max_resolution").unwrap_or("1080p"),
            "scorerAntiFake": get_bool("scorer_anti_fake", true),
            "subtitlesAutoDownload": get_bool("subtitles_auto_download", true),
            "subtitlesLanguage": get_str("subtitles_language").unwrap_or("spa"),
            "cleanerEnabled": get_bool("cleaner_enabled", true),
            "legalDisclaimerAccepted": get_bool("legal_disclaimer_accepted", false),
            "mcpEnabled": get_bool("mcp_enabled", true),
            "mcpToolProfile": get_str("mcp_tool_profile").unwrap_or("safe"),
            "ramProfile": get_str("ram_profile").unwrap_or("balanced"),
            "sonarrUrl": get_str("sonarr_url").unwrap_or_default(),
            "radarrUrl": get_str("radarr_url").unwrap_or_default(),
            "jellyfinUrl": get_str("jellyfin_url").unwrap_or_default(),
        });
        if let Some(obj) = base_settings.as_object_mut() {
            obj.insert(
                "externalPlayerMode".to_string(),
                json!(get_str("external_player_mode").unwrap_or("m3u")),
            );
            obj.insert(
                "nasTransferRateMbps".to_string(),
                json!(get_u64(
                    "nas_transfer_rate_mbps",
                    crate::services::nas_transfer::DEFAULT_NAS_TRANSFER_RATE_MBPS as u64,
                )),
            );
            let jf_key = get_str("jellyfin_api_key").unwrap_or_default();
            obj.insert(
                "jellyfinApiKey".to_string(),
                json!(if jf_key.is_empty() { "" } else { MASKED_SECRET_SENTINEL }),
            );
            obj.insert(
                "hasJellyfinApiKey".to_string(),
                json!(!jf_key.is_empty()),
            );
            obj.insert(
                "kodiUrl".to_string(),
                json!(get_str("kodi_url").unwrap_or_default()),
            );
            obj.insert(
                "subtitlesVariant".to_string(),
                json!(get_str("subtitles_variant").unwrap_or("es-ES")),
            );
            let persisted_usage_mode = get_str("usage_mode")
                .filter(|m| matches!(*m, "direct" | "kodi" | "mediaserver" | "server247"));
            let inferred_usage_mode = persisted_usage_mode.unwrap_or_else(|| {
                if !get_bool("organize_enabled", true) {
                    "direct"
                } else if get_bool("nas_require_nfs", false) {
                    "server247"
                } else {
                    let ms_prof = get_str("media_server_profile").unwrap_or("jellyfin");
                    if matches!(ms_prof, "kodi" | "local") {
                        "kodi"
                    } else {
                        "mediaserver"
                    }
                }
            });
            obj.insert("usageMode".to_string(), json!(inferred_usage_mode));
            obj.insert(
                "subtitlesAllowHi".to_string(),
                json!(get_bool("subtitles_allow_hi", false)),
            );
            obj.insert(
                "subtitlesMinScore".to_string(),
                json!(get_u64("subtitles_min_score", 40) as u32),
            );
            obj.insert(
                "subtitlesAutoSync".to_string(),
                json!(get_str("subtitles_auto_sync").unwrap_or("embedded_sub")),
            );
            let os_key = get_str("opensubtitles_api_key").unwrap_or_default();
            obj.insert(
                "opensubtitlesApiKey".to_string(),
                json!(if os_key.is_empty() { "" } else { MASKED_SECRET_SENTINEL }),
            );
            obj.insert(
                "hasOpensubtitlesApiKey".to_string(),
                json!(!os_key.is_empty()),
            );
            obj.insert(
                "playerAccelMode".to_string(),
                json!(get_str("player_accel_mode").unwrap_or("auto")),
            );
            obj.insert(
                "playerMaxQuality".to_string(),
                json!(get_str("player_max_quality").unwrap_or("original")),
            );
            obj.insert(
                "playerResumeEnabled".to_string(),
                json!(get_bool("player_resume_enabled", true)),
            );
            obj.insert(
                "playerDefaultAspect".to_string(),
                json!(get_str("player_default_aspect").unwrap_or("contain")),
            );
            obj.insert(
                "playerSubtitleSize".to_string(),
                json!(get_str("player_subtitle_size").unwrap_or("medium")),
            );
            obj.insert(
                "playerAutoPlayNext".to_string(),
                json!(get_bool("player_auto_play_next", true)),
            );
        }
        base_settings
    };

    let player_ffmpeg_path =
        crate::rpc::streaming::ffmpeg_locator::resolve_media_binary("ffmpeg").await;
    let player_ffmpeg_available = player_ffmpeg_path.is_some();
    let player_hw_accels = crate::rpc::streaming::transcode::detect_hw_accels().await;
    let player_install_hint =
        crate::rpc::streaming::ffmpeg_locator::recommended_ffmpeg_install_info();

    let effective_movies_dir = state.effective_movies_dir().await;
    let effective_series_dir = state.effective_series_dir().await;
    let effective_nas_root = state.effective_nas_root_dir().await;
    let fallback_nas_root = effective_nas_root.clone();
    let (nfs_status, discovered_mounts) = tokio::task::spawn_blocking(move || {
        let status =
            crate::services::nfs_mount::inspect_directory_status(&effective_nas_root, true);
        let mounts = crate::services::nfs_mount::discover_system_network_mounts();
        (status, mounts)
    })
    .await
    .unwrap_or_else(|_| {
        (
            crate::services::nfs_mount::inspect_directory_status(&fallback_nas_root, false),
            Vec::new(),
        )
    });

    let portable_default =
        crate::workdir::WorkDirectoryResolver::resolve(None, None).default_download_dir;
    let hardlink_capable = are_paths_on_same_device(&current_dir, &fallback_nas_root);
    let active_update_channel = state.updater.get_channel().await;
    let auto_update_enabled = state.updater.is_auto_update_enabled();
    let mut result = json!({
        "updateChannel": active_update_channel,
        "autoUpdateEnabled": auto_update_enabled,
        "defaultDownloadDir": current_dir.to_string_lossy(),
        "portableDownloadDir": portable_default.to_string_lossy(),
        "workdirPath": state.config.data_dir.to_string_lossy(),
        "runningInDocker": crate::services::updater::is_running_in_docker(),
        "hardlinkCapable": hardlink_capable,
        "isCustom": custom_dir.is_some(),
        "effectiveMoviesDir": effective_movies_dir.to_string_lossy(),
        "effectiveSeriesDir": effective_series_dir.to_string_lossy(),
        "nfsStatus": nfs_status,
        "discoveredMounts": discovered_mounts,
        "hasAuthToken": !state.config.auth_token.is_empty(),
        "webuiPasswordEnabled": state.has_webui_password(),
        "historyRetentionDays": retention_days,
        "maxGlobalDownloadPeers": max_global,
        "maxPeersPerDownload": max_per_file,
        "minPeersPerDownload": min_per_file,
        "maxActiveDownloads": max_active_downloads,
        "shareDownloadDir": share_dir,
        "viewSharedFiles": state
            .downloads
            .lock()
            .await
            .get_setting(crate::services::inbound_listener::share_browser::SETTING_VIEW_SHARED_FILES)
            .ok()
            .flatten()
            .unwrap_or_else(|| "everybody".to_string()),
        "nickname": nickname,
        "obfuscationEnabled": obf_enabled,
        "obfuscationRequired": obf_required,
        "maxConnections": max_conn,
        "maxConnPerMin": conn_per_min,
        "maxUploadQueue": max_queue,
        "ussEnabled": uss_enabled,
        "idleUploadCapKbs": state.uss.config().idle_upload_cap_bps / 1024,
        "streamingUploadCapKbs": state.uss.config().streaming_upload_cap_bps / 1024,
        "ed2kPort": state.ed2k_port(),
        "kadPort": state.kad_port(),
        "udpEnabled": state.udp_enabled(),
        "upnpEnabled": upnp_enabled,
        "capacityDownloadKbs": cap_dl,
        "capacityUploadKbs": cap_ul,
        // Solo en tiempo de ejecución — refleja la especificación EnvFilter efectiva, no
        // un ajuste persistido.
        "logLevel": state.current_log_level(),
        "playerAvailableHwAccels": player_hw_accels,
        "playerFfmpegAvailable": player_ffmpeg_available,
        "playerFfmpegPath": player_ffmpeg_path.map(|p| p.to_string_lossy().into_owned()),
        "playerFfmpegInstallHint": player_install_hint,
    });
    if let (Some(out), Some(extra)) = (result.as_object_mut(), bools.as_object()) {
        out.extend(extra.clone());
    }
    Ok(result)
}
