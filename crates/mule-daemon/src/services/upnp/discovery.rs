// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

//! Lógica de descubrimiento de puerta de enlace y búsqueda SSDP.

use igd_next::{search_gateway, Gateway, SearchOptions};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;
use tracing::debug;

use super::types::detect_primary_local_ipv4;

/// Descubre la puerta de enlace UPnP, probando primero la interfaz de ruta
/// predeterminada primaria y recurriendo en caso de fallo a la difusión comodín en `0.0.0.0:0`.
pub fn discover_gateway_with_fallback() -> Result<Gateway, String> {
    let primary_bind = detect_primary_local_ipv4()
        .map(|v4| SocketAddr::V4(SocketAddrV4::new(v4, 0)))
        .unwrap_or_else(|| SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0)));

    let mut primary_options = SearchOptions::default();
    primary_options.bind_addr = primary_bind;
    primary_options.timeout = Some(Duration::from_secs(4));

    match search_gateway(primary_options) {
        Ok(gw) => Ok(gw),
        Err(primary_err) => {
            debug!("Primary SSDP discovery on {primary_bind} failed: {primary_err}; trying fallback 0.0.0.0");
            let mut fallback_options = SearchOptions::default();
            fallback_options.bind_addr =
                SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0));
            fallback_options.timeout = Some(Duration::from_secs(4));
            search_gateway(fallback_options).map_err(|fallback_err| {
                format!("UPnP discovery failed (primary: {primary_err}, fallback: {fallback_err})")
            })
        }
    }
}
