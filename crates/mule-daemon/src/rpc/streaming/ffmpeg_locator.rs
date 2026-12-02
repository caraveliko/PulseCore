// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

//! Localizador multi-ruta de los binarios externos `ffmpeg` y `ffprobe`.
//! Nunca empaqueta códecs propietarios; busca binarios instalados en el sistema
//! o en rutas estándar de Windows y Linux, actualizando la caché al detectarlos.

use std::path::PathBuf;
use std::process::Stdio;
use std::sync::OnceLock;

use tokio::process::Command;
use tokio::sync::RwLock;

/// Caché en memoria de la ruta resuelta para `ffmpeg` (se rellena cuando existe).
static FFMPEG_PATH_CACHE: OnceLock<RwLock<Option<PathBuf>>> = OnceLock::new();

/// Caché en memoria de la ruta resuelta para `ffprobe` (se rellena cuando existe).
static FFPROBE_PATH_CACHE: OnceLock<RwLock<Option<PathBuf>>> = OnceLock::new();

fn cache_for(name: &str) -> &'static RwLock<Option<PathBuf>> {
    if name.eq_ignore_ascii_case("ffprobe") {
        FFPROBE_PATH_CACHE.get_or_init(|| RwLock::new(None))
    } else {
        FFMPEG_PATH_CACHE.get_or_init(|| RwLock::new(None))
    }
}

/// Limpia la caché de rutas resueltas (útil tras instalar `ffmpeg` en caliente).
pub async fn invalidate_ffmpeg_cache() {
    *cache_for("ffmpeg").write().await = None;
    *cache_for("ffprobe").write().await = None;
}

/// Devuelve la lista ordenada de rutas candidatas donde puede residir `ffmpeg` o `ffprobe`.
pub fn candidate_binary_paths(binary_name: &str) -> Vec<PathBuf> {
    let exe_name = if cfg!(windows) {
        format!("{binary_name}.exe")
    } else {
        binary_name.to_string()
    };

    let mut candidates = vec![PathBuf::from(&exe_name)];

    if let Ok(current_exe) = std::env::current_exe() {
        if let Some(dir) = current_exe.parent() {
            candidates.push(dir.join(&exe_name));
            candidates.push(dir.join("bin").join(&exe_name));
            candidates.push(dir.join("tools").join("ffmpeg").join(&exe_name));
        }
    }

    #[cfg(windows)]
    {
        candidates.push(PathBuf::from("C:\\ffmpeg\\bin").join(&exe_name));
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local_app_data)
                    .join("Microsoft")
                    .join("WinGet")
                    .join("Links")
                    .join(&exe_name),
            );
        }
    }

    #[cfg(not(windows))]
    {
        candidates.push(PathBuf::from("/usr/bin").join(&exe_name));
        candidates.push(PathBuf::from("/usr/local/bin").join(&exe_name));
        candidates.push(PathBuf::from("/opt/homebrew/bin").join(&exe_name));
    }

    candidates
}

/// Resuelve la ruta ejecutable de `ffmpeg` o `ffprobe`, comprobando primero la caché
/// y buscando después en `PATH` y ubicaciones estándar del sistema.
pub async fn resolve_media_binary(binary_name: &str) -> Option<PathBuf> {
    let lock = cache_for(binary_name);
    {
        let guard = lock.read().await;
        if let Some(ref cached) = *guard {
            return Some(cached.clone());
        }
    }

    for candidate in candidate_binary_paths(binary_name) {
        let ok = Command::new(&candidate)
            .arg("-version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await
            .map(|s| s.success())
            .unwrap_or(false);

        if ok {
            let mut guard = lock.write().await;
            *guard = Some(candidate.clone());
            return Some(candidate);
        }
    }

    None
}

/// Devuelve el comando recomendado para instalar `ffmpeg` según el sistema operativo.
pub fn recommended_ffmpeg_install_info() -> serde_json::Value {
    #[cfg(windows)]
    {
        serde_json::json!({
            "autoInstallSupported": true,
            "method": "winget",
            "command": "winget install -e --id Gyan.FFmpeg --accept-source-agreements --accept-package-agreements",
        })
    }
    #[cfg(not(windows))]
    {
        let os_release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
        let lower = os_release.to_ascii_lowercase();
        let cmd = if lower.contains("arch") || lower.contains("manjaro") {
            "sudo pacman -S --noconfirm ffmpeg"
        } else if lower.contains("fedora") || lower.contains("rhel") || lower.contains("centos") {
            "sudo dnf install -y ffmpeg"
        } else {
            "sudo apt update && sudo apt install -y ffmpeg"
        };
        serde_json::json!({
            "autoInstallSupported": false,
            "method": "package_manager",
            "command": cmd,
        })
    }
}
