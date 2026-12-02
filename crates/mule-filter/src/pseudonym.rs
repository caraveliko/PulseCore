// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::RwLock;

/// Seudonimizador determinista de sesión para direcciones en registros de auditoría e informes.
/// Transforma `198.51.100.23:39735` en `peer-01:39735` o `server-01:39735` sin filtrar la IP real.
pub struct SessionPseudonymizer {
    peer_map: RwLock<HashMap<String, String>>,
    server_map: RwLock<HashMap<String, String>>,
}

impl Default for SessionPseudonymizer {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionPseudonymizer {
    pub fn new() -> Self {
        Self {
            peer_map: RwLock::new(HashMap::new()),
            server_map: RwLock::new(HashMap::new()),
        }
    }

    /// Devuelve un identificador determinista para una dirección de par, preservando el puerto.
    /// Ejemplo: `peer-01:39735`.
    pub fn pseudonymize_peer(&self, addr: SocketAddr) -> String {
        let ip_str = addr.ip().to_string();
        let mut map = self.peer_map.write().unwrap_or_else(|p| p.into_inner());
        let next_id = map.len() + 1;
        let prefix = map
            .entry(ip_str)
            .or_insert_with(|| format!("peer-{:02}", next_id));
        format!("{}:{}", prefix, addr.port())
    }

    /// Devuelve un identificador determinista para una IP pura (sin puerto),
    /// compartiendo la tabla de pares para que `peer-NN` se mantenga coherente con
    /// [`SessionPseudonymizer::pseudonymize_peer`].
    /// Ejemplo: `peer-01`.
    pub fn pseudonymize_ip(&self, ip: std::net::IpAddr) -> String {
        let ip_str = ip.to_string();
        let mut map = self.peer_map.write().unwrap_or_else(|p| p.into_inner());
        let next_id = map.len() + 1;
        map.entry(ip_str)
            .or_insert_with(|| format!("peer-{:02}", next_id))
            .clone()
    }

    /// Devuelve un identificador determinista para una dirección de servidor, preservando el puerto.
    /// Ejemplo: `server-01:49661`.
    pub fn pseudonymize_server(&self, addr: SocketAddr) -> String {
        let ip_str = addr.ip().to_string();
        let mut map = self.server_map.write().unwrap_or_else(|p| p.into_inner());
        let next_id = map.len() + 1;
        let prefix = map
            .entry(ip_str)
            .or_insert_with(|| format!("server-{:02}", next_id));
        format!("{}:{}", prefix, addr.port())
    }

    pub fn clear(&self) {
        self.peer_map
            .write()
            .unwrap_or_else(|p| p.into_inner())
            .clear();
        self.server_map
            .write()
            .unwrap_or_else(|p| p.into_inner())
            .clear();
    }
}
