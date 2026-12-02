// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

//! Resolución segura de rutas locales de vídeo para reproducción en flujo (*streaming*).
//! Garantiza la validación anti-recorrido de rutas (*path traversal*) y el cumplimiento
//! estricto de la política «Solo Vídeo».

use std::path::{Component, Path, PathBuf};

use mule_core::model::DownloadStatus;
use mule_core::DownloadRepository;
use mule_network_policy::content_policy::validate_video_filename;
use thiserror::Error;
use uuid::Uuid;

use crate::state::AppState;

/// Origen admitido para resolver un archivo multimedia reproducible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaSourceKind {
    /// Descarga completada identificada por su UUID.
    Download,
    /// Película de la Filmoteca identificada por su `media_id`.
    Movie,
    /// Episodio de una serie de la Filmoteca identificado por su `episode_id`.
    Episode,
}

impl MediaSourceKind {
    /// Convierte el segmento de ruta HTTP en un tipo de origen válido.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "download" | "downloads" => Some(Self::Download),
            "movie" | "movies" => Some(Self::Movie),
            "episode" | "episodes" => Some(Self::Episode),
            _ => None,
        }
    }
}

/// Metadatos resueltos y validados de un archivo de vídeo listo para servir.
#[derive(Debug, Clone)]
pub struct ResolvedMediaFile {
    /// Ruta canónica verificada dentro de una carpeta autorizada.
    pub path: PathBuf,
    /// Título principal para mostrar en la interfaz del reproductor.
    pub title: String,
    /// Subtítulo contextual opcional (p. ej. `T01E03 · Título del episodio`).
    pub subtitle: Option<String>,
    /// Nombre de archivo legible.
    pub file_name: String,
    /// Tamaño total en bytes en disco.
    pub size_bytes: u64,
}

/// Errores de resolución y validación de acceso a archivos multimedia.
#[derive(Debug, Error)]
pub enum ResolveMediaError {
    #[error("Origen multimedia no válido")]
    InvalidSource,
    #[error("Identificador no válido")]
    InvalidId,
    #[error("Elemento no encontrado o sin archivo asociado")]
    NotFound,
    #[error("El archivo solicitado aún no está completado")]
    NotCompleted,
    #[error("Acceso denegado: ruta fuera de las carpetas autorizadas")]
    Forbidden,
    #[error("Tipo de archivo no permitido por la política Solo Vídeo")]
    UnsupportedMedia,
    #[error("Error interno de base de datos o E/S: {0}")]
    Internal(String),
}

/// Recopila las carpetas raíz autorizadas desde la configuración del daemon y los ajustes persistidos.
pub async fn collect_authorized_roots(state: &AppState) -> Vec<PathBuf> {
    let mut roots = vec![
        state.config.default_download_dir.clone(),
        state.config.movies_dir.clone(),
        state.config.series_dir.clone(),
        state.config.nas_root_dir.clone(),
    ];
    roots.extend(state.config.extra_incoming_dirs.iter().cloned());

    let dl_svc = state.downloads.lock().await;
    for key in ["download_dir", "movies_dir", "series_dir", "nas_root_dir"] {
        if let Ok(Some(val)) = dl_svc.db().get_setting(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                roots.push(PathBuf::from(trimmed));
            }
        }
    }
    roots
}

/// Resuelve el archivo local correspondiente al origen e identificador solicitados,
/// validando su existencia, estado completado, extensión de vídeo y pertenencia a carpetas autorizadas.
pub async fn resolve_media_file(
    state: &AppState,
    source: MediaSourceKind,
    id: &str,
) -> Result<ResolvedMediaFile, ResolveMediaError> {
    let (candidate_path, title, subtitle) = match source {
        MediaSourceKind::Download => resolve_download_candidate(state, id).await?,
        MediaSourceKind::Movie => resolve_movie_candidate(state, id).await?,
        MediaSourceKind::Episode => resolve_episode_candidate(state, id).await?,
    };

    let roots = collect_authorized_roots(state).await;
    let canonical_path = validate_authorized_video_path(&candidate_path, &roots).await?;

    let metadata = tokio::fs::metadata(&canonical_path)
        .await
        .map_err(|e| ResolveMediaError::Internal(format!("No se pudo leer metadatos: {e}")))?;

    let file_name = canonical_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| title.clone());

    Ok(ResolvedMediaFile {
        path: canonical_path,
        title,
        subtitle,
        file_name,
        size_bytes: metadata.len(),
    })
}

async fn resolve_download_candidate(
    state: &AppState,
    raw_id: &str,
) -> Result<(PathBuf, String, Option<String>), ResolveMediaError> {
    let uuid = Uuid::parse_str(raw_id.trim()).map_err(|_| ResolveMediaError::InvalidId)?;
    let dl_svc = state.downloads.lock().await;

    if let Some(snap) = dl_svc.get_download(&uuid) {
        if !snap.status.eq_ignore_ascii_case("completed") {
            return Err(ResolveMediaError::NotCompleted);
        }
        if let Some((_, target_path, _, _)) = dl_svc.get_download_file_info(&uuid) {
            return Ok((target_path, snap.file_name, None));
        }
    }

    let persisted = dl_svc
        .db()
        .get_download(&uuid)
        .map_err(|e| ResolveMediaError::Internal(e.to_string()))?
        .ok_or(ResolveMediaError::NotFound)?;

    if persisted.status != DownloadStatus::Completed {
        return Err(ResolveMediaError::NotCompleted);
    }

    Ok((persisted.target_path, persisted.display_name, None))
}

async fn resolve_movie_candidate(
    state: &AppState,
    media_id: &str,
) -> Result<(PathBuf, String, Option<String>), ResolveMediaError> {
    let clean_id = media_id.trim();
    if clean_id.is_empty() {
        return Err(ResolveMediaError::InvalidId);
    }

    let dl_svc = state.downloads.lock().await;
    let item = dl_svc
        .db()
        .get_media_item(clean_id)
        .map_err(|e| ResolveMediaError::Internal(e.to_string()))?
        .ok_or(ResolveMediaError::NotFound)?;

    let file_path = item
        .file_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(ResolveMediaError::NotFound)?;

    let subtitle = item.year.map(|y| format!("{y}"));
    Ok((PathBuf::from(file_path), item.title, subtitle))
}

async fn resolve_episode_candidate(
    state: &AppState,
    episode_id: &str,
) -> Result<(PathBuf, String, Option<String>), ResolveMediaError> {
    let clean_id = episode_id.trim();
    if clean_id.is_empty() {
        return Err(ResolveMediaError::InvalidId);
    }

    let dl_svc = state.downloads.lock().await;
    let ep = dl_svc
        .db()
        .get_episode_by_id(clean_id)
        .map_err(|e| ResolveMediaError::Internal(e.to_string()))?
        .ok_or(ResolveMediaError::NotFound)?;

    let file_path = ep
        .file_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(ResolveMediaError::NotFound)?;

    let series_title = dl_svc
        .db()
        .get_media_item(&ep.media_id)
        .ok()
        .flatten()
        .map(|m| m.title)
        .unwrap_or_else(|| "Serie".to_string());

    let ep_code = format!("S{:02}E{:02}", ep.season_number, ep.episode_number);
    let ep_label = if ep.title.trim().is_empty() {
        ep_code
    } else {
        format!("{ep_code} · {}", ep.title.trim())
    };

    Ok((PathBuf::from(file_path), series_title, Some(ep_label)))
}

/// Comprueba de forma síncrona (en hilo bloqueante) que `candidate` no contenga segmentos `..`,
/// exista como fichero regular, cumpla la política «Solo Vídeo» y resida bajo alguna carpeta autorizada.
pub async fn validate_authorized_video_path(
    candidate: &Path,
    roots: &[PathBuf],
) -> Result<PathBuf, ResolveMediaError> {
    let candidate_owned = candidate.to_path_buf();
    let roots_owned = roots.to_vec();

    tokio::task::spawn_blocking(move || {
        validate_authorized_video_path_sync(&candidate_owned, &roots_owned)
    })
    .await
    .map_err(|e| ResolveMediaError::Internal(format!("Error en tarea de validación: {e}")))?
}

/// Implementación síncrona reutilizable en pruebas unitarias sin tiempo de ejecución asíncrono.
pub fn validate_authorized_video_path_sync(
    candidate: &Path,
    roots: &[PathBuf],
) -> Result<PathBuf, ResolveMediaError> {
    if !candidate.is_absolute()
        || candidate
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(ResolveMediaError::Forbidden);
    }

    let file_name = candidate
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(ResolveMediaError::NotFound)?;

    if validate_video_filename(file_name).is_err() {
        return Err(ResolveMediaError::UnsupportedMedia);
    }

    let canonical_file = std::fs::canonicalize(candidate).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            ResolveMediaError::NotFound
        } else {
            ResolveMediaError::Internal(e.to_string())
        }
    })?;

    if !canonical_file.is_file() {
        return Err(ResolveMediaError::NotFound);
    }

    let is_inside_authorized_root = roots.iter().any(|root| {
        std::fs::canonicalize(root)
            .map(|canonical_root| canonical_file.starts_with(&canonical_root))
            .unwrap_or(false)
    });

    if !is_inside_authorized_root {
        return Err(ResolveMediaError::Forbidden);
    }

    Ok(canonical_file)
}
