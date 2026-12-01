// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

use crate::error::JsonRpcError;
use crate::state::AppState;

pub(super) async fn apply_port_change(state: &AppState) -> Result<(), JsonRpcError> {
    let (tcp, udp) = {
        let dl = state.downloads.lock().await;
        let tcp = dl
            .get_setting("ed2k_port")?
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or_else(|| state.ed2k_port());
        let udp = dl
            .get_setting("kad_port")?
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or_else(|| state.kad_port());
        (tcp, udp)
    };
    state.set_effective_ports(tcp, udp);
    state.kad.set_ed2k_tcp_port(tcp);
    let (obf_e, obf_r) = state.effective_obfuscation().await;
    let opts: u8 = if obf_e { 0x03 } else { 0 } | if obf_r { 0x04 } else { 0 };
    state.kad.udp().set_buddy_tcp_info(tcp, opts);
    state.upnp.set_ports(tcp, udp).await;

    let profile = state.network_policy.profile();
    let bind_ip = if profile.is_loopback_only() {
        "127.0.0.1"
    } else {
        "0.0.0.0"
    };

    // Revincular el listener TCP entrante si ya estaba escuchando.
    if state.inbound_listener.snapshot().await.is_listening {
        state.inbound_listener.stop().await;
        let addr: std::net::SocketAddr = format!("{bind_ip}:{tcp}")
            .parse()
            .map_err(|e| JsonRpcError::invalid_params(&format!("Invalid bind addr: {e}")))?;
        state
            .inbound_listener
            .start(addr)
            .await
            .map_err(|e| JsonRpcError::business(format!("TCP rebind failed: {e}")))?;
    }

    // Revincular Kad UDP en el nuevo puerto cuando UDP esté habilitado y permitido.
    if state.udp_enabled() && profile.allows_udp_kad() {
        if let Ok(addr) = format!("{bind_ip}:{udp}").parse::<std::net::SocketAddr>() {
            let current_addr = state.kad.udp().bind_addr().await;
            if current_addr != Some(addr) {
                let _ = state.kad.udp().stop().await;
                if let Err(e) = state.kad.udp().start(addr).await {
                    tracing::warn!("Kad UDP rebind failed on {addr}: {e}");
                }
            }
        }
    }
    Ok(())
}

/// Inicia/detiene los servicios UDP según el selector `udp_enabled` (eMule
/// «UDP desactivado»). Kad UDP + servidor UDP comparten el selector; la capa UDP
/// de clientes va montada sobre el socket Kad, por lo que lo sigue automáticamente.
pub(crate) async fn apply_udp_state(state: &AppState, enabled: bool) {
    let profile = state.network_policy.profile();
    if enabled && profile.allows_udp_kad() {
        let ip = if profile.is_loopback_only() {
            "127.0.0.1"
        } else {
            "0.0.0.0"
        };
        if let Ok(addr) = format!("{ip}:{}", state.kad_port()).parse::<std::net::SocketAddr>() {
            let current_addr = state.kad.udp().bind_addr().await;
            if current_addr != Some(addr) {
                if let Err(e) = state.kad.udp().start(addr).await {
                    tracing::warn!("Kad UDP start failed on {addr}: {e}");
                }
            }
        }
        if let Ok(ip_addr) = ip.parse() {
            let _ = state.server_udp.start(ip_addr).await;
        }
        let _ = state.start_quic_transport().await;
    } else {
        let _ = state.kad.udp().stop().await;
        state.server_udp.stop().await;
        state.stop_quic_transport().await;
    }
}
