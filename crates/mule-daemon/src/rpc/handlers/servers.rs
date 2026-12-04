// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

use serde_json::{json, Value};

use crate::error::JsonRpcError;
use crate::state::AppState;

/// URL predeterminada de eMule Security para descargar la lista de servidores.
pub const DEFAULT_SERVER_MET_URL: &str = "http://upd.emule-security.org/server.met";

/// Nombre del archivo de copia de seguridad local de la lista de servidores.
pub const SERVER_MET_BACKUP_FILENAME: &str = "server.met.bak";

/// Convierte un `ServerMetFile` analizado en entradas `Ed2kServer`, aplica el filtro IP
/// activo y las inserta/actualiza en la base de datos.
async fn import_parsed_server_met(
    state: &AppState,
    parsed: mule_format::ServerMetFile,
) -> Result<(usize, usize, usize, usize), JsonRpcError> {
    let ip_filter = state.network_policy.ip_filter();
    let filter_active = ip_filter.is_enabled();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    let mut allowed_count = 0;
    let mut blocked_count = 0;
    let mut to_upsert = Vec::with_capacity(parsed.servers.len());

    for s in parsed.servers {
        let is_blocked = filter_active && ip_filter.check_ip(std::net::IpAddr::V4(s.ip)).is_some();
        let filter_status = if is_blocked {
            blocked_count += 1;
            mule_core::model::ServerFilterStatus::BlockedByFilter
        } else {
            allowed_count += 1;
            mule_core::model::ServerFilterStatus::Allowed
        };

        to_upsert.push(mule_core::model::Ed2kServer {
            address: format!("{}:{}", s.ip, s.port),
            ip: s.ip.to_string(),
            port: s.port,
            name: s.name,
            description: s.description,
            ping: s.ping,
            preference: s.preference,
            failed_count: s.failed_count,
            dyn_ip: s.dyn_ip,
            version: s.version,
            filter_status,
            last_seen_unix_ms: None,
            created_at_unix_ms: now,
            updated_at_unix_ms: now,
        });
    }

    let total = to_upsert.len();
    let mut dl = state.downloads.lock().await;
    let imported = dl
        .upsert_servers(&to_upsert)
        .map_err(|e| JsonRpcError::business(format!("Database error saving servers: {e}")))?;

    Ok((total, imported, allowed_count, blocked_count))
}

/// Guarda en `data_dir/server.met.bak` una copia binaria de respaldo de la lista de servidores.
async fn save_server_met_backup_bytes(state: &AppState, bytes: &[u8]) {
    let backup_path = state.config.data_dir.join(SERVER_MET_BACKUP_FILENAME);
    if let Err(e) = tokio::fs::write(&backup_path, bytes).await {
        tracing::warn!(
            "[SERVERLIST] No se pudo guardar la copia de seguridad en {}: {e}",
            backup_path.display()
        );
    }
}

/// Serializa la lista actual de servidores de la BD en `data_dir/server.met.bak`
/// antes de vaciarla, para permitir su restauración local sin conexión.
async fn backup_current_servers_to_met(state: &AppState) {
    let servers = {
        let dl = state.downloads.lock().await;
        dl.list_servers().unwrap_or_default()
    };
    if servers.is_empty() {
        return;
    }

    let mut entries = Vec::with_capacity(servers.len());
    for s in servers {
        let Ok(ip) = s.ip.parse::<std::net::Ipv4Addr>() else {
            continue;
        };
        let mut entry = mule_format::ServerEntry::new(ip, s.port, s.name.clone());
        entry.description = s.description.clone();
        entry.ping = s.ping;
        entry.preference = s.preference;
        entry.failed_count = s.failed_count;
        entry.dyn_ip = s.dyn_ip.clone();
        entry.version = s.version.clone();
        if !s.name.is_empty() {
            entry.tags.push(mule_format::met::tags::Tag::new_id(
                mule_format::met::tags::SN_NAME,
                mule_format::met::tags::MetTagValue::String(s.name),
            ));
        }
        if !s.description.is_empty() {
            entry.tags.push(mule_format::met::tags::Tag::new_id(
                mule_format::met::tags::SN_DESCRIPTION,
                mule_format::met::tags::MetTagValue::String(s.description),
            ));
        }
        if s.ping > 0 {
            entry.tags.push(mule_format::met::tags::Tag::new_id(
                mule_format::met::tags::SN_PING,
                mule_format::met::tags::MetTagValue::Uint64(u64::from(s.ping)),
            ));
        }
        if s.preference > 0 {
            entry.tags.push(mule_format::met::tags::Tag::new_id(
                mule_format::met::tags::SN_PREFERENCE,
                mule_format::met::tags::MetTagValue::Uint64(u64::from(s.preference)),
            ));
        }
        entries.push(entry);
    }

    if entries.is_empty() {
        return;
    }

    let met = mule_format::ServerMetFile {
        version: mule_format::SERVER_MET_VERSION,
        servers: entries,
    };
    let mut buf = Vec::new();
    if let Err(e) = met.write_to(&mut buf) {
        tracing::warn!("[SERVERLIST] No se pudo serializar server.met.bak: {e}");
        return;
    }
    save_server_met_backup_bytes(state, &buf).await;
}

pub async fn handle_servers_inspect_met(
    state: &AppState,
    params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    let params = params.ok_or_else(|| JsonRpcError::invalid_params("Missing params"))?;
    let file_path = params["filePath"]
        .as_str()
        .or_else(|| params["path"].as_str())
        .ok_or_else(|| JsonRpcError::invalid_params("Missing 'filePath' parameter"))?;

    let path = std::path::Path::new(file_path);
    if !path.exists() {
        return Err(JsonRpcError::invalid_params(&format!(
            "server.met file does not exist: {}",
            file_path
        )));
    }

    let parsed = mule_format::ServerMetFile::open(path)
        .map_err(|e| JsonRpcError::invalid_params(&format!("Failed to parse server.met: {e}")))?;

    let ip_filter = state.network_policy.ip_filter();
    let filter_active = ip_filter.is_enabled();

    let total_count = parsed.servers.len();
    let mut allowed_count = 0;
    let mut blocked_count = 0;
    let mut entries = Vec::new();

    for s in &parsed.servers {
        let is_blocked = filter_active && ip_filter.check_ip(std::net::IpAddr::V4(s.ip)).is_some();
        if is_blocked {
            blocked_count += 1;
        } else {
            allowed_count += 1;
        }

        entries.push(json!({
            "address": format!("{}:{}", s.ip, s.port),
            "ip": s.ip.to_string(),
            "port": s.port,
            "name": s.name,
            "description": s.description,
            "ping": s.ping,
            "preference": s.preference,
            "failedCount": s.failed_count,
            "dynIp": s.dyn_ip,
            "version": s.version,
            "filterStatus": if is_blocked { "blocked_by_filter" } else { "allowed" },
        }));
    }

    Ok(json!({
        "filePath": file_path,
        "totalCount": total_count,
        "allowedCount": allowed_count,
        "blockedCount": blocked_count,
        "servers": entries,
    }))
}

pub async fn handle_servers_import_met(
    state: &AppState,
    params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    let params = params.ok_or_else(|| JsonRpcError::invalid_params("Missing params"))?;
    let file_path = params["filePath"]
        .as_str()
        .or_else(|| params["path"].as_str())
        .ok_or_else(|| JsonRpcError::invalid_params("Missing 'filePath' parameter"))?;

    let path = std::path::Path::new(file_path);
    if !path.exists() {
        return Err(JsonRpcError::invalid_params(&format!(
            "server.met file does not exist: {}",
            file_path
        )));
    }

    let parsed = mule_format::ServerMetFile::open(path)
        .map_err(|e| JsonRpcError::invalid_params(&format!("Failed to parse server.met: {e}")))?;

    let (total, imported, allowed_count, blocked_count) =
        import_parsed_server_met(state, parsed).await?;

    Ok(json!({
        "success": true,
        "imported": imported,
        "totalCount": total,
        "allowedCount": allowed_count,
        "blockedCount": blocked_count,
    }))
}

pub async fn handle_servers_list(state: &AppState) -> Result<Value, JsonRpcError> {
    let dl = state.downloads.lock().await;
    let servers = dl.list_servers()?;
    Ok(json!({
        "servers": servers,
        "total": servers.len(),
    }))
}

pub async fn handle_servers_set_enabled(
    state: &AppState,
    params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    let params = params.ok_or_else(|| JsonRpcError::invalid_params("Missing params"))?;
    let address = params["address"]
        .as_str()
        .ok_or_else(|| JsonRpcError::invalid_params("Missing 'address' string parameter"))?;
    let enabled = params["enabled"]
        .as_bool()
        .ok_or_else(|| JsonRpcError::invalid_params("Missing 'enabled' boolean parameter"))?;

    let mut dl = state.downloads.lock().await;
    let updated = dl.set_server_enabled(address, enabled)?;
    Ok(json!({
        "address": address,
        "enabled": enabled,
        "updated": updated,
    }))
}

pub async fn handle_servers_delete(
    state: &AppState,
    params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    let params = params.ok_or_else(|| JsonRpcError::invalid_params("Missing params"))?;
    let address = params["address"]
        .as_str()
        .ok_or_else(|| JsonRpcError::invalid_params("Missing 'address' string parameter"))?;

    let mut dl = state.downloads.lock().await;
    let deleted = dl.delete_server(address)?;
    Ok(json!({
        "address": address,
        "deleted": deleted,
    }))
}

pub async fn handle_servers_clear(state: &AppState) -> Result<Value, JsonRpcError> {
    // Guardar copia de seguridad antes de vaciar para permitir la recuperación sin conexión.
    backup_current_servers_to_met(state).await;
    let mut dl = state.downloads.lock().await;
    let count = dl.clear_servers()?;
    Ok(json!({
        "deletedCount": count,
    }))
}

pub async fn handle_servers_connect(
    state: &AppState,
    params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    let params = params.ok_or_else(|| JsonRpcError::invalid_params("Missing params"))?;
    let address_str = params["address"].as_str().ok_or_else(|| {
        JsonRpcError::invalid_params("Missing 'address' parameter (expected 'ip:port')")
    })?;

    let addr: std::net::SocketAddr = address_str.parse().map_err(|e| {
        JsonRpcError::invalid_params(&format!(
            "Invalid socket address format '{address_str}': {e}"
        ))
    })?;

    // Comprobar si el servidor está en la base de datos local y si está deshabilitado
    let server_record = {
        let dl = state.downloads.lock().await;
        let servers = dl.list_servers()?;
        servers.into_iter().find(|s| s.address == address_str)
    };

    if let Some(ref record) = server_record {
        if record.filter_status == mule_core::model::ServerFilterStatus::Disabled {
            return Err(JsonRpcError::business(
                "Cannot connect to server: server is disabled in local server list",
            ));
        }
        if record.filter_status == mule_core::model::ServerFilterStatus::BlockedByFilter {
            return Err(JsonRpcError::business(
                "Cannot connect to server: server is blocked by IP filter",
            ));
        }
    }

    let server_name = server_record.map(|s| s.name);

    // Semántica de eMule: solicitar otro servidor mientras una sesión está
    // activa cambia a este (desconecta primero); reconectarse a la misma
    // dirección es idempotente.
    {
        let snap = state.server_session.snapshot().await;
        use crate::services::server_session::ServerConnectionStatus as S;
        match snap.status {
            S::Connected if snap.server_address.as_deref() == Some(address_str) => {
                return Ok(crate::rpc::handlers::json_value(&snap));
            }
            S::Connected | S::Connecting | S::Disconnecting => {
                let _ = state.server_session.disconnect().await;
            }
            _ => {}
        }
    }

    // Solicitar permiso de conexión TCP al NetworkPolicyManager
    let permit = state
        .network_policy
        .request_tcp_connect(addr, mule_network_policy::ConnectionPurpose::Ed2kServer)
        .map_err(|e| {
            JsonRpcError::business(format!("Connection rejected by network policy: {e}"))
        })?;

    let user_hash = state.identity.lock().await.user_hash();
    let ed2k_port = state.ed2k_port();

    // Iniciar sesión con tiempos de espera adaptados a WAN (10 s conexión, 15 s handshake)
    state
        .server_session
        .connect(
            addr,
            server_name,
            permit,
            10000,
            15000,
            ed2k_port,
            state.current_nickname().await,
            user_hash,
        )
        .await?;

    let snapshot = state.server_session.snapshot().await;
    Ok(crate::rpc::handlers::json_value(&snapshot))
}

pub async fn handle_servers_disconnect(state: &AppState) -> Result<Value, JsonRpcError> {
    state.server_session.disconnect().await?;
    let snapshot = state.server_session.snapshot().await;
    Ok(crate::rpc::handlers::json_value(&snapshot))
}

pub async fn handle_servers_status(state: &AppState) -> Result<Value, JsonRpcError> {
    let snapshot = state.server_session.snapshot().await;
    Ok(crate::rpc::handlers::json_value(&snapshot))
}

pub async fn handle_servers_search(
    state: &AppState,
    params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    let params = params.ok_or_else(|| JsonRpcError::invalid_params("Missing params object"))?;
    let term = params["term"]
        .as_str()
        .ok_or_else(|| JsonRpcError::invalid_params("Missing 'term' parameter for search"))?;

    let mut query = mule_protocol::ed2k::SearchQuery::new(term);
    query.min_size = params["minSize"].as_u64();
    query.max_size = params["maxSize"].as_u64();
    if let Some(ext) = params["extension"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if !mule_network_policy::content_policy::is_allowed_video_extension(ext) {
            return Err(JsonRpcError::invalid_params(&format!(
                "Extensión '.{}' no permitida en búsqueda: Videodrome solo permite archivos de vídeo",
                ext.trim_start_matches('.')
            )));
        }
        query.extension = Some(ext.trim_start_matches('.').to_ascii_lowercase());
    }
    query.file_type = Some("Video".to_string());

    tracing::info!(
        "RPC servers.search received: term='{}', min_size={:?}, max_size={:?}, extension={:?}",
        term,
        query.min_size,
        query.max_size,
        query.extension
    );

    let payload = {
        let limits = mule_protocol::ed2k::Ed2kLimits::default();
        query
            .encode(&limits)
            .map(|p| p.payload.to_vec())
            .unwrap_or_default()
    };

    // `udpOnly` (ámbito de "Búsqueda global" de eMule): omite la búsqueda TCP en el
    // servidor conectado y solo se expande por UDP hacia la lista de servidores.
    let udp_only = params["udpOnly"].as_bool().unwrap_or(false);
    if !udp_only {
        state.server_session.search(query).await?;
    }

    // Búsqueda global UDP (OP_GLOBSEARCHREQ2/3): eMule también consulta servidores por
    // UDP — el servidor conectado más otros servidores conocidos habilitados, en su
    // puerto UDP (TCP+4). Emisión sin espera; las respuestas llegan como OP_GLOBSEARCHRES.
    if !payload.is_empty() {
        let mut targets: Vec<std::net::SocketAddr> = Vec::new();
        if let Some(addr_str) = state.server_session.snapshot().await.server_address {
            if let Ok(mut a) = addr_str.parse::<std::net::SocketAddr>() {
                a.set_port(a.port().saturating_add(4));
                targets.push(a);
            }
        }
        let extra: Vec<std::net::SocketAddr> = {
            let dl_guard = state.downloads.lock().await;
            dl_guard
                .list_servers()
                .unwrap_or_default()
                .into_iter()
                .filter(|s| s.filter_status == mule_core::model::ServerFilterStatus::Allowed)
                .filter_map(|s| s.address.parse::<std::net::SocketAddr>().ok())
                .map(|mut a| {
                    a.set_port(a.port().saturating_add(4));
                    a
                })
                .filter(|a| !targets.contains(a))
                .take(9)
                .collect()
        };
        targets.extend(extra);
        let mut udp_targets = Vec::new();
        for (i, target) in targets.iter().enumerate() {
            // eMule dosifica los envíos globales UDP a ~50 ms por servidor
            // (TimerServerTimeout en SearchResultsWnd) — emitir a todos los servidores
            // a la vez provocaría descartes por límite de tasa en los servidores.
            if i > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
            let form = state.server_udp.send_glob_search(*target, &payload).await;
            udp_targets.push(json!({
                "address": target.to_string(),
                "request": form,
            }));
        }
        return Ok(json!({ "sent": true, "udpTargets": udp_targets }));
    }

    Ok(json!({ "sent": true }))
}

pub async fn handle_servers_query_sources(
    state: &AppState,
    params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    let params = params.ok_or_else(|| JsonRpcError::invalid_params("Missing params object"))?;
    let hash_str = params["fileHash"]
        .as_str()
        .or_else(|| params["hash"].as_str())
        .ok_or_else(|| JsonRpcError::invalid_params("Missing 'fileHash' parameter"))?;

    let file_size = params["fileSize"]
        .as_u64()
        .or_else(|| params["size"].as_u64())
        .unwrap_or(0);

    let raw_bytes = hex::decode(hash_str)
        .map_err(|e| JsonRpcError::invalid_params(&format!("Invalid file hash hex: {e}")))?;
    if raw_bytes.len() != 16 {
        return Err(JsonRpcError::invalid_params(
            "File hash must be exactly 16 bytes (32 hex characters)",
        ));
    }
    let mut file_hash = [0u8; 16];
    file_hash.copy_from_slice(&raw_bytes);

    let req = mule_protocol::ed2k::GetSourcesRequest::with_obfuscation(
        file_hash,
        file_size,
        state.effective_obfuscation().await.0,
    );
    state.server_session.get_sources(req).await?;
    Ok(json!({ "sent": true }))
}

pub async fn handle_servers_update_from_url(
    state: &AppState,
    params: Option<Value>,
) -> Result<Value, JsonRpcError> {
    let url = params
        .as_ref()
        .and_then(|p| p["url"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_SERVER_MET_URL);

    // Anti-SSRF: esquema http/https, solo IPs públicas en perfil
    // público, solo loopback en LocalLab; redirecciones desactivadas e IPs
    // DNS fijadas (`resolve_to`) — de lo contrario, una URL validada podría
    // redirigir hacia un objetivo interno.
    let (_target, bytes) = crate::net_fetch::fetch_url_bytes(state, url).await?;
    let url = _target.url.to_string();

    let mut cursor = std::io::Cursor::new(&bytes);
    let parsed = mule_format::ServerMetFile::read_from(&mut cursor)
        .map_err(|e| JsonRpcError::business(format!("Failed to parse server.met: {e}")))?;

    let (total, imported, allowed_count, blocked_count) =
        import_parsed_server_met(state, parsed).await?;

    if total > 0 {
        save_server_met_backup_bytes(state, &bytes).await;
    }

    Ok(json!({
        "url": url,
        "totalCount": total,
        "imported": imported,
        "allowedCount": allowed_count,
        "blockedCount": blocked_count,
    }))
}

/// Restaura o actualiza la lista de servidores desde una URL `http(s)://`, un archivo
/// local `.met` o, como último recurso sin conexión, desde `data_dir/server.met.bak`.
pub async fn auto_recover_server_list(state: &AppState, configured_path: &str) -> bool {
    let trimmed = configured_path.trim();
    let is_url = trimmed.starts_with("http://") || trimmed.starts_with("https://");

    if !trimmed.is_empty() && !is_url {
        let params = json!({ "filePath": trimmed });
        match handle_servers_import_met(state, Some(params)).await {
            Ok(v) => {
                tracing::info!("[SERVERLIST] lista importada desde archivo local: {v}");
                return true;
            }
            Err(e) => {
                tracing::warn!("[SERVERLIST] error al importar desde ruta local '{trimmed}': {e}");
            }
        }
    }

    // Intentar descarga remota solo si la red está activa y no estamos en perfil aislado loopback.
    let can_fetch_remote = !state.network_policy.profile().is_loopback_only()
        && !matches!(
            state.network_policy.state(),
            mule_network_policy::NetworkState::Disabled
                | mule_network_policy::NetworkState::ShuttingDown
        );

    if can_fetch_remote {
        let target_url = if is_url {
            trimmed
        } else {
            DEFAULT_SERVER_MET_URL
        };
        let params = json!({ "url": target_url });
        match handle_servers_update_from_url(state, Some(params)).await {
            Ok(v) => {
                tracing::info!("[SERVERLIST] lista actualizada desde URL: {v}");
                return true;
            }
            Err(e) => {
                tracing::warn!("[SERVERLIST] error al descargar desde '{target_url}': {e}");
            }
        }
    }

    // Respaldo sin conexión: restaurar desde `data_dir/server.met.bak` si existe.
    let backup_path = state.config.data_dir.join(SERVER_MET_BACKUP_FILENAME);
    if backup_path.is_file() {
        let params = json!({ "filePath": backup_path.to_string_lossy() });
        match handle_servers_import_met(state, Some(params)).await {
            Ok(v) => {
                tracing::info!(
                    "[SERVERLIST] lista restaurada desde copia de seguridad local: {v}"
                );
                return true;
            }
            Err(e) => {
                tracing::warn!("[SERVERLIST] error al restaurar copia de seguridad local: {e}");
            }
        }
    }

    false
}
