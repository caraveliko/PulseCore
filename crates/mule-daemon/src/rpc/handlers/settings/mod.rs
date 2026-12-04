// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

use serde_json::{json, Value};

use crate::error::JsonRpcError;
use crate::state::AppState;

mod fs_browser;
mod get;
mod logs;
mod ports;
mod set;
mod system_metrics;

pub use fs_browser::{
    handle_settings_list_dirs, handle_settings_open_folder, handle_settings_pick_folder,
};
pub use get::handle_settings_get;
pub(crate) use get::MASKED_SECRET_SENTINEL;
pub use logs::handle_logs;
pub(crate) use ports::apply_udp_state;
pub use set::handle_settings_set;
pub use system_metrics::{
    get_cached_nas_disk_space, handle_disk_space, handle_nas_info,
    handle_stats_reset_lifetime_totals, handle_status, handle_stop,
};

/// Longitud máxima permitida para la contraseña opcional de la WebUI.
const MAX_WEBUI_PASSWORD_LEN: usize = 128;

/// Claves camelCase reconocidas por `settings.set` — cualquier otra clave es
/// ignorada (se emite una advertencia para facilitar el diagnóstico de erratas).
const KNOWN_SETTINGS_KEYS: &[&str] = &[
    "defaultDownloadDir",
    "historyRetentionDays",
    "maxGlobalDownloadPeers",
    "maxPeersPerDownload",
    "minPeersPerDownload",
    "shareDownloadDir",
    "nickname",
    "obfuscationEnabled",
    "obfuscationRequired",
    "maxConnections",
    "maxConnPerMin",
    "maxUploadQueue",
    "ussEnabled",
    "ed2kPort",
    "kadPort",
    "udpEnabled",
    "upnpEnabled",
    "capacityDownloadKbs",
    "capacityUploadKbs",
    "minUploadKbs",
    "idleUploadCapKbs",
    "streamingUploadCapKbs",
    "smartSlotTargetKbs",
    "quotaEcoUploadKbs",
    "ichEnabled",
    "rememberCancelled",
    "rememberDownloaded",
    "serverReconnect",
    "serverAutoconnect",
    "serverAutoremoveDead",
    "serverAutoupdateList",
    "serverAutoupdatePath",
    "safeConnect",
    "autoPriorityNewDownloads",
    "autoPriorityUploads",
    "swarmHealing",
    "tempDir",
    "identityRotationHours",
    "dailyUploadQuotaGb",
    "paranoidMode",
    "viewSharedFiles",
    "maxActiveDownloads",
    "nasRootDir",
    "nasRequireNfs",
    "nasTransferRateMbps",
    "moviesDir",
    "seriesDir",
    "sonarrUrl",
    "radarrUrl",
    "jellyfinUrl",
    "jellyfinApiKey",
    "kodiUrl",
    "autoGrabberEnabled",
    "organizeEnabled",
    "mediaServerProfile",
    "generateNfoAndArtwork",
    "qualityUpgradeEnabled",
    "qualityMaxResolution",
    "scorerAntiFake",
    "subtitlesAutoDownload",
    "subtitlesLanguage",
    "subtitlesVariant",
    "subtitlesAllowHi",
    "subtitlesMinScore",
    "subtitlesAutoSync",
    "opensubtitlesApiKey",
    "cleanerEnabled",
    "mcpEnabled",
    "mcpToolProfile",
    "ramProfile",
    "logLevel",
    "updateChannel",
    "autoUpdateEnabled",
    "webuiPassword",
    "legalDisclaimerAccepted",
    "usageMode",
    "playerAccelMode",
    "externalPlayerMode",
    "playerMaxQuality",
    "playerResumeEnabled",
    "playerDefaultAspect",
    "playerSubtitleSize",
    "playerAutoPlayNext",
];

pub async fn handle_settings_set_retention_days(
    state: &AppState,
    params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    let params = params.ok_or_else(|| JsonRpcError::invalid_params("Missing params object"))?;
    let retention_days = params["retentionDays"]
        .as_u64()
        .ok_or_else(|| JsonRpcError::invalid_params("Missing 'retentionDays' parameter"))?
        as u32;

    let mut dls = state.downloads.lock().await;
    dls.set_setting("history_retention_days", &retention_days.to_string())?;
    let pruned_count = dls.apply_retention_policy(retention_days)?;
    drop(dls);
    state.emit_event(|sequence| crate::services::DaemonEvent::SettingsChanged {
        sequence,
        keys: vec!["historyRetentionDays".to_string()],
    });
    Ok(json!({
        "success": true,
        "retentionDays": retention_days,
        "prunedCount": pruned_count
    }))
}

pub async fn handle_settings_reset_download_dir(state: &AppState) -> Result<Value, JsonRpcError> {
    state
        .downloads
        .lock()
        .await
        .remove_setting("default_download_directory")?;

    let portable_default =
        crate::workdir::WorkDirectoryResolver::resolve(None, None).default_download_dir;
    state.emit_event(|sequence| crate::services::DaemonEvent::SettingsChanged {
        sequence,
        keys: vec!["defaultDownloadDir".to_string()],
    });
    Ok(json!({
        "success": true,
        "defaultDownloadDir": portable_default.to_string_lossy(),
        "isCustom": false
    }))
}

/// Resuelve el primer ancestro existente de una ruta para consultar sus metadatos en disco.
#[cfg(unix)]
fn existing_ancestor_metadata(path: &std::path::Path) -> Option<std::fs::Metadata> {
    let mut current = Some(path);
    while let Some(p) = current {
        if let Ok(meta) = std::fs::metadata(p) {
            return Some(meta);
        }
        current = p.parent();
    }
    None
}

/// Comprueba si dos rutas residen en el mismo dispositivo (`st_dev`) para permitir enlaces duros (`hard_link`).
pub(crate) fn are_paths_on_same_device(
    path_a: &std::path::Path,
    path_b: &std::path::Path,
) -> Option<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta_a = existing_ancestor_metadata(path_a)?;
        let meta_b = existing_ancestor_metadata(path_b)?;
        Some(meta_a.dev() == meta_b.dev())
    }
    #[cfg(not(unix))]
    {
        let _ = (path_a, path_b);
        None
    }
}

/// Instala `ffmpeg` automáticamente en Windows mediante `winget` o devuelve el comando
/// recomendado para el gestor de paquetes en Linux/macOS.
pub async fn handle_system_install_ffmpeg(
    _state: &AppState,
    _params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    use crate::rpc::streaming::ffmpeg_locator::{
        invalidate_ffmpeg_cache, recommended_ffmpeg_install_info, resolve_media_binary,
    };

    if let Some(existing) = resolve_media_binary("ffmpeg").await {
        return Ok(json!({
            "ok": true,
            "alreadyInstalled": true,
            "path": existing.to_string_lossy(),
        }));
    }

    #[cfg(windows)]
    {
        let status = tokio::process::Command::new("winget")
            .args([
                "install",
                "-e",
                "--id",
                "Gyan.FFmpeg",
                "--accept-source-agreements",
                "--accept-package-agreements",
            ])
            .status()
            .await
            .map_err(|e| JsonRpcError::business(format!("No se pudo ejecutar winget: {e}")))?;

        invalidate_ffmpeg_cache().await;
        let path = resolve_media_binary("ffmpeg").await;
        Ok(json!({
            "ok": status.success() && path.is_some(),
            "alreadyInstalled": false,
            "path": path.map(|p| p.to_string_lossy().into_owned()),
            "hint": recommended_ffmpeg_install_info(),
        }))
    }

    #[cfg(not(windows))]
    {
        invalidate_ffmpeg_cache().await;
        Ok(json!({
            "ok": false,
            "manualRequired": true,
            "hint": recommended_ffmpeg_install_info(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::are_paths_on_same_device;

    #[test]
    fn test_are_paths_on_same_device_mismo_tempdir() {
        let tmp = tempfile::tempdir().expect("tempdir válido");
        let dir_a = tmp.path().join("downloads");
        let dir_b = tmp.path().join("media/Movies");
        std::fs::create_dir_all(&dir_a).expect("crear downloads");
        #[cfg(unix)]
        assert_eq!(are_paths_on_same_device(&dir_a, &dir_b), Some(true));
        #[cfg(not(unix))]
        assert_eq!(are_paths_on_same_device(&dir_a, &dir_b), None);
    }
}
