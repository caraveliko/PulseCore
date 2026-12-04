// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach" & Antigravity

use std::path::{Path, PathBuf};
use tracing::{info, warn};

use crate::state::AppState;

/// Comprueba si el error devuelto por el sistema operativo indica un enlace entre dispositivos o sistemas de archivos diferentes.
/// - En Unix / Linux: `EXDEV` (código de error 18).
/// - En Windows: `ERROR_NOT_SAME_DEVICE` (código 17) o `ERROR_INVALID_FUNCTION` (código 1) en ciertos sistemas de archivos o unidades de red.
fn is_cross_device_error(err: &std::io::Error) -> bool {
    match err.raw_os_error() {
        Some(18) => true,
        #[cfg(target_os = "windows")]
        Some(17) | Some(1) => true,
        _ => false,
    }
}

/// Realiza un enlace duro desde el origen al destino (o copia con tasa predeterminada) y elimina el origen de incoming.
pub async fn hardlink_or_copy(source: &Path, target: &Path) -> std::io::Result<()> {
    hardlink_or_copy_with_rate(
        source,
        target,
        crate::services::nas_transfer::DEFAULT_NAS_TRANSFER_RATE_MBPS,
    )
    .await
}

/// Realiza un enlace duro desde el origen al destino (o copia optimizada con `nas_rate_mbps`) y elimina el origen de incoming
/// para que no queden archivos duplicados ni residuos en incoming.
pub async fn hardlink_or_copy_with_rate(
    source: &Path,
    target: &Path,
    nas_rate_mbps: u32,
) -> std::io::Result<()> {
    let src = source.to_path_buf();
    let tgt = target.to_path_buf();
    tokio::task::spawn_blocking(move || {
        if src == tgt {
            return Ok(());
        }
        crate::services::nfs_mount::verify_destination_mount_ready(&tgt, false)?;
        if tgt.exists() {
            if let (Ok(src_meta), Ok(tgt_meta)) = (std::fs::metadata(&src), std::fs::metadata(&tgt)) {
                if src_meta.len() == tgt_meta.len() {
                    // El destino ya contiene el archivo organizado; eliminar origen de incoming
                    if src.exists() {
                        let _ = std::fs::remove_file(&src);
                        info!(
                            "[ORGANIZER] Removed duplicate source '{}' (target '{}' already exists)",
                            src.display(),
                            tgt.display()
                        );
                    }
                    return Ok(());
                }
                if src_meta.len() > 0 {
                    let _ = std::fs::remove_file(&tgt);
                }
            }
        }

        if let Some(parent) = tgt.parent() {
            std::fs::create_dir_all(parent)?;
        }

        match std::fs::hard_link(&src, &tgt) {
            Ok(_) => {
                if src.exists() {
                    let _ = std::fs::remove_file(&src);
                }
                info!(
                    "[ORGANIZER] Moved (hardlink + unlink source) successfully: '{}' -> '{}'",
                    src.display(),
                    tgt.display()
                );
                Ok(())
            }
            Err(e) if is_cross_device_error(&e) => {
                // Enlace entre dispositivos cruzados, incoming y la mediateca están en montajes/sistemas de archivos separados
                info!(
                    "[ORGANIZER] Cross-device boundary detected; falling back to optimized NAS/local transfer and removing source to leave zero residues on host: '{}' -> '{}'",
                    src.display(),
                    tgt.display()
                );
                crate::services::nas_transfer::transfer_to_destination(
                    &src,
                    &tgt,
                    nas_rate_mbps,
                    None::<fn(&crate::services::nas_transfer::NasTransferProgress)>,
                )?;
                if src.exists() {
                    let _ = std::fs::remove_file(&src);
                }
                Ok(())
            }
            Err(e) => Err(e),
        }
    })
    .await
    .unwrap_or_else(|e| Err(std::io::Error::other(e)))
}

/// Elimina archivos de subtítulos complementarios (.srt, .sub, .vtt) asociados con un archivo de vídeo reemplazado
pub fn remove_companion_subtitles_sync(video_path: &Path) {
    let Some(stem) = video_path.file_stem().and_then(|s| s.to_str()) else {
        return;
    };
    let Some(parent) = video_path.parent() else {
        return;
    };
    for sub_ext in mule_network_policy::content_policy::COMPANION_SUBTITLE_EXTENSIONS {
        for pattern in &[
            format!("{stem}.{sub_ext}"),
            format!("{stem}.es.{sub_ext}"),
            format!("{stem}.spa.{sub_ext}"),
            format!("{stem}.en.{sub_ext}"),
        ] {
            let cand = parent.join(pattern);
            if cand.is_file() {
                let _ = std::fs::remove_file(&cand);
            }
        }
    }
}

/// Elimina cualquier archivo de vídeo reemplazado en `season_dir` que coincida con el mismo `(season_num, ep_num)`
/// que `dest_file` (o coincida con `old_file_path`), junto con sus subtítulos complementarios.
pub(super) fn purge_superseded_episode_files(
    season_dir: &Path,
    season_num: u32,
    ep_num: u32,
    dest_file: &Path,
    old_file_path: Option<&str>,
) {
    if let Some(old_fp) = old_file_path {
        let old_p = Path::new(old_fp);
        if !old_fp.is_empty() && old_p != dest_file && old_p.is_file() {
            info!(
                "[ORGANIZER] Removing superseded episode file '{}' (replaced by '{}')",
                old_p.display(),
                dest_file.display()
            );
            remove_companion_subtitles_sync(old_p);
            let _ = std::fs::remove_file(old_p);
        }
    }

    if let Ok(entries) = std::fs::read_dir(season_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() || p == dest_file {
                continue;
            }
            let Some(fname) = p.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !mule_network_policy::content_policy::is_allowed_video_filename(fname) {
                continue;
            }
            let fname = entry.file_name().to_string_lossy().to_string();
            if let Some((s, e)) =
                crate::services::disk_scanner::extract_season_episode(Some(season_num), &fname)
            {
                if s == season_num && e == ep_num {
                    info!(
                        "[ORGANIZER] Removing duplicate episode file '{}' in '{}' for S{:02}E{:02}",
                        p.display(),
                        season_dir.display(),
                        season_num,
                        ep_num
                    );
                    remove_companion_subtitles_sync(&p);
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
    }
}

/// Elimina cualquier archivo de vídeo reemplazado en `movie_dir` distinto de `dest_file` (y `old_file_path`),
/// junto con sus subtítulos complementarios.
pub(super) fn purge_superseded_movie_files(
    movie_dir: &Path,
    dest_file: &Path,
    old_file_path: Option<&str>,
) {
    if let Some(old_fp) = old_file_path {
        let old_p = Path::new(old_fp);
        if !old_fp.is_empty() && old_p != dest_file && old_p.is_file() {
            info!(
                "[ORGANIZER] Removing superseded movie file '{}' (replaced by '{}')",
                old_p.display(),
                dest_file.display()
            );
            remove_companion_subtitles_sync(old_p);
            let _ = std::fs::remove_file(old_p);
        }
    }

    if let Ok(entries) = std::fs::read_dir(movie_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() || p == dest_file {
                continue;
            }
            let Some(fname) = p.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !mule_network_policy::content_policy::is_allowed_video_filename(fname) {
                continue;
            }
            info!(
                "[ORGANIZER] Removing duplicate movie file '{}' in '{}'",
                p.display(),
                movie_dir.display()
            );
            remove_companion_subtitles_sync(&p);
            let _ = std::fs::remove_file(&p);
        }
    }
}

/// Devuelve true si `path` ya está organizado dentro de un subdirectorio de `movies_dir` o `series_dir`.
pub async fn is_already_in_organized_library(state: &AppState, path: &Path) -> bool {
    let movies_dir = state.effective_movies_dir().await;
    let series_dir = state.effective_series_dir().await;
    for lib_root in [
        &movies_dir,
        &series_dir,
        &state.config.movies_dir,
        &state.config.series_dir,
    ] {
        if path.starts_with(lib_root) && path.parent() != Some(lib_root.as_path()) {
            return true;
        }
    }
    false
}

/// Copia o crea enlaces duros para archivos de subtítulos complementarios (.srt, .sub, .vtt) si están presentes junto al vídeo
pub(super) async fn copy_companion_subtitles(source_video: &Path, dest_video: &Path) {
    let src_stem = match source_video.file_stem().and_then(|s| s.to_str()) {
        Some(s) => s,
        None => return,
    };
    let parent = match source_video.parent() {
        Some(p) => p,
        None => return,
    };

    for sub_ext in mule_network_policy::content_policy::COMPANION_SUBTITLE_EXTENSIONS {
        for pattern in &[
            format!("{src_stem}.{sub_ext}"),
            format!("{src_stem}.es.{sub_ext}"),
            format!("{src_stem}.spa.{sub_ext}"),
        ] {
            let cand_sub = parent.join(pattern);
            if cand_sub.is_file() {
                let dest_sub = dest_video.with_extension(format!("es.{sub_ext}"));
                let _ = hardlink_or_copy(&cand_sub, &dest_sub).await;
                break;
            }
        }
    }
}

/// Verifica de forma asíncrona que el destino no sea un punto de montaje NFS/red caído
/// ni viole la protección estricta de red antes de escribir o copiar subtítulos.
pub(super) async fn ensure_destination_mount_ready(
    dest_path: &Path,
    require_network_mount: bool,
) -> Result<(), String> {
    let dest = dest_path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        crate::services::nfs_mount::verify_destination_mount_ready(&dest, require_network_mount)
    })
    .await
    .map_err(|e| format!("Error de tarea al verificar montaje NFS: {e}"))?
    .map_err(|e| {
        warn!(
            "[ORGANIZER] Guardián NFS bloqueó la transferencia a '{}': {}",
            dest_path.display(),
            e
        );
        e.to_string()
    })
}

/// Resuelve la carpeta raíz activa de destino sustituyendo rutas obsoletas o locales por defecto
/// por la ruta efectiva actual (p. ej. tras configurar `nas_root_dir`).
pub(super) fn resolve_active_root_folder(
    state: &AppState,
    stored_root: &str,
    effective_root: &Path,
    default_dl_dir: &Path,
    default_subdir: &str,
) -> PathBuf {
    let trimmed = stored_root.trim();
    if trimmed.is_empty() {
        return effective_root.to_path_buf();
    }
    let stored_path = Path::new(trimmed);
    if stored_path == effective_root {
        return effective_root.to_path_buf();
    }
    if state.is_default_local_media_subdir(stored_path, default_dl_dir, default_subdir)
        || stored_path.starts_with(default_dl_dir.join("media"))
        || stored_path.starts_with(state.config.default_download_dir.join("media"))
    {
        return effective_root.to_path_buf();
    }
    let status = crate::services::nfs_mount::inspect_directory_status(stored_path, false);
    if !status.unmounted_fstab_trap && !status.is_network_mount && !stored_path.exists() {
        return effective_root.to_path_buf();
    }
    stored_path.to_path_buf()
}
