// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

//! `CUpDownClient::SendFileRequest` de eMule (`DownloadClient.cpp:257-430`)
//! — el conjunto de solicitud de archivo enviado al conectar, en un intercambio
//! A4AF y en cada reconsulta `FILEREASKTIME` mientras está en cola.
//!
//! eMule emite **un solo** paquete `OP_MULTIPACKET*` cuando el par lo negoció
//! (`SupportMultiPacket() || SupportsFileIdentifiers()`), envolviendo
//! `OP_REQFILENAME` + `OP_SETREQFILEID` + `OP_REQUESTSOURCES(2)` +
//! `OP_AICHFILEHASHREQ` como sub-opcodes incrustados; en caso contrario envía las
//! mismas solicitudes como paquetes separados. Este módulo construye ambas formas y
//! comparte la recopilación de entradas para que el contenido en red sea idéntico
//! sea cual sea la envoltura.

use std::net::SocketAddr;
use std::sync::Arc;

use mule_protocol::ed2k::{
    Ed2kEncoder, Ed2kFileIdentifier, Ed2kMultiPacketFileRef, Ed2kMultiPacketRequest,
    Ed2kMultiPacketSubRequest, Ed2kRequestExtInfo, Ed2kRequestSources, PartAvailabilityMask,
    SOURCE_EXCHANGE2_VERSION,
};
use mule_protocol::framing::RawPacket;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::sync::Mutex;

use crate::services::downloads::DownloadService;
use crate::services::obfuscation_stream::ObfuscatedStream;

use super::log_peer_addr;
use super::source_exchange::{
    mark_sx_request_sent, planned_sx_request, MultiPacketLevel, PeerSxCaps, SxEnv,
};
use super::types::PeerError;
use mule_core::model::PeerFailureReason;

/// Entradas de un paquete `SendFileRequest`, recopiladas una vez por envío para que las
/// formas multipaquete y dividida transporten contenido idéntico.
pub(crate) struct FileRequestInputs {
    /// Hash MD4 del archivo solicitado.
    pub file_hash: [u8; 16],
    /// Tamaño del archivo en bytes (envoltorios EXT/EXT2).
    pub file_size: u64,
    /// Número de partes eD2K — `OP_SETREQFILEID` se omite para
    /// archivos de una sola parte (`DownloadClient.cpp:292`).
    pub part_count: u16,
    /// Versión negociada de peticiones extendidas (`m_byExtendedRequestsVer`).
    pub peer_ext_req: u8,
    /// Nuestra propia disponibilidad de partes para el archivo — información extendida
    /// de `WritePartStatus`, presente si y solo si `peer_ext_req > 0`.
    pub our_part_status: Option<PartAvailabilityMask>,
    /// Petición SX admitida por `IsSourceRequestAllowed` en este ciclo.
    pub sx_request: Option<Ed2kRequestSources>,
    /// Si se debe solicitar la raíz AICH — `peer_supports_aich` y aún sin raíz
    /// de confianza conocida (eMule la pide incondicionalmente; omitirla una vez
    /// aprendida la raíz es una optimización documentada).
    pub aich_file_hash_req: bool,
    /// Nuestra raíz AICH de confianza — incrustada en el `FileIdentifier` EXT2
    /// (`bHasAICHHash` → `WriteIdentifier` la incluye).
    pub aich_root: Option<[u8; 20]>,
    /// Nivel de envoltorio multipaquete negociado.
    pub level: MultiPacketLevel,
}

/// Recopila todo lo que `SendFileRequest` necesita para `file_hash_str` en
/// `target_addr`: geometría de partes, nuestra información extendida de estado de partes, la decisión
/// de SX (`IsSourceRequestAllowed`) y el estado AICH.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn gather_file_request_inputs(
    downloads: &Arc<Mutex<DownloadService>>,
    sx_env: &SxEnv,
    sx_caps: &PeerSxCaps,
    target_addr: SocketAddr,
    file_hash_str: &str,
    dl_hash_bytes: [u8; 16],
    peer_ext_req: u8,
    peer_supports_aich: bool,
) -> FileRequestInputs {
    let (total_bytes, completed_ranges, aich_root, aich_needed) = {
        let dl_svc = downloads.lock().await;
        let snap = dl_svc.find_by_ed2k_hash(file_hash_str);
        (
            snap.as_ref().map(|d| d.total_bytes).unwrap_or(0),
            dl_svc.get_completed_ranges_by_hash(file_hash_str),
            snap.as_ref().and_then(|s| dl_svc.trusted_aich_root(&s.id)),
            snap.as_ref()
                .and_then(|s| dl_svc.trusted_aich_root(&s.id))
                .is_none(),
        )
    };
    let part_size = mule_protocol::ed2k::ED2K_PART_SIZE as u64;
    let part_count = if total_bytes > 0 {
        total_bytes.div_ceil(part_size) as u16
    } else {
        0
    };
    // Nuestro propio estado de partes: partes cuyo rango completo ya está
    // descargado — `WritePartStatus` de eMule (enviado si y solo si ext_req > 0).
    let our_part_status = if peer_ext_req > 0 && part_count > 0 {
        let available: Vec<u16> = (0..part_count)
            .filter(|&p| {
                let start = u64::from(p) * part_size;
                let end = (start + part_size).min(total_bytes);
                completed_ranges
                    .iter()
                    .any(|&(rs, re)| rs <= start && re >= end)
            })
            .collect();
        Some(PartAvailabilityMask::from_parts(&available, part_count))
    } else {
        None
    };
    let sx_request = planned_sx_request(
        target_addr,
        file_hash_str,
        dl_hash_bytes,
        downloads,
        sx_env,
        sx_caps,
    )
    .await;
    FileRequestInputs {
        file_hash: dl_hash_bytes,
        file_size: total_bytes,
        part_count,
        peer_ext_req,
        our_part_status,
        sx_request,
        aich_file_hash_req: peer_supports_aich && aich_needed,
        aich_root,
        level: sx_caps.multipacket,
    }
}

/// `SendFileRequest` de eMule — devuelve los paquetes de cable en orden de envío:
/// un único `OP_MULTIPACKET*` cuando se negoció, o bien el lote dividido
/// `REQFILENAME(+extinfo)` → `SETREQFILEID` → `REQUESTSOURCES` →
/// `AICHFILEHASHREQ` (mismo orden de subpeticiones que el multipaquete de eMule).
pub(crate) fn build_file_request_packets(
    encoder: &Ed2kEncoder,
    inputs: &FileRequestInputs,
) -> Result<Vec<RawPacket>, PeerError> {
    let ext_info = inputs
        .our_part_status
        .as_ref()
        .map(|mask| Ed2kRequestExtInfo {
            part_count: inputs.part_count,
            part_status: bytes::Bytes::copy_from_slice(mask.raw_bytes()),
            complete_sources: (inputs.peer_ext_req > 1).then_some(0),
        });

    let enc_err = |ctx: &str, e: mule_protocol::ed2k::Ed2kEncodeError| {
        PeerError::new(
            PeerFailureReason::InvalidHandshake,
            format!("Failed to encode {ctx}: {e}"),
        )
    };

    if inputs.level != MultiPacketLevel::None {
        // Envoltorio — EXT2 porta el FileIdentifier (hash+tamaño+AICH si
        // se conoce), EXT hash+tamaño, BASIC solo hash. Un archivo de tamaño
        // desconocido se degrada limpiamente hacia el envoltorio de solo hash.
        let file_ref = match inputs.level {
            MultiPacketLevel::Ext2 if inputs.file_size > 0 => {
                let mut id = Ed2kFileIdentifier::new(inputs.file_hash, inputs.file_size);
                id.aich_hash = inputs.aich_root;
                Ed2kMultiPacketFileRef::Identifier(id)
            }
            MultiPacketLevel::Ext if inputs.file_size > 0 => Ed2kMultiPacketFileRef::HashAndSize {
                file_hash: inputs.file_hash,
                file_size: inputs.file_size,
            },
            _ => Ed2kMultiPacketFileRef::Hash(inputs.file_hash),
        };
        // Sub-opcodes en el orden de eMule: REQFILENAME → SETREQFILEID →
        // REQUESTSOURCES(2) → AICHFILEHASHREQ (nunca bajo EXT2: la
        // raíz AICH ya viaja en el FileIdentifier).
        let mut subs = Vec::with_capacity(4);
        subs.push(Ed2kMultiPacketSubRequest::FileName { ext_info });
        if inputs.part_count > 1 {
            subs.push(Ed2kMultiPacketSubRequest::SetReqFileId);
        }
        if let Some(sx) = &inputs.sx_request {
            subs.push(if sx.version >= SOURCE_EXCHANGE2_VERSION {
                Ed2kMultiPacketSubRequest::RequestSources2 {
                    version: sx.version,
                    options: 0,
                }
            } else {
                Ed2kMultiPacketSubRequest::RequestSources
            });
        }
        if inputs.aich_file_hash_req && !matches!(inputs.level, MultiPacketLevel::Ext2) {
            subs.push(Ed2kMultiPacketSubRequest::AichFileHash);
        }
        let pkt = mule_protocol::ed2k::encoder::encode_multipacket_request(
            &encoder.limits,
            &Ed2kMultiPacketRequest {
                file: file_ref,
                sub_requests: subs,
            },
        )
        .map_err(|e| enc_err("OP_MULTIPACKET*", e))?;
        return Ok(vec![pkt]);
    }

    // Forma dividida (heredada) — mismo orden que la rama `else` de
    // `SendFileRequest`: REQFILENAME, SETREQFILEID, SOURCES, AICH.
    let mut packets = Vec::with_capacity(4);
    let req_filename_pkt =
        if let (Some(mask), true) = (inputs.our_part_status.as_ref(), inputs.peer_ext_req > 0) {
            mule_protocol::ed2k::encoder::encode_req_filename(
                &encoder.limits,
                &inputs.file_hash,
                mask,
                ext_info
                    .as_ref()
                    .and_then(|e| e.complete_sources)
                    .unwrap_or(0),
                inputs.peer_ext_req,
            )
            .map_err(|e| enc_err("OP_REQFILENAME", e))?
        } else {
            encoder
                .encode_file_status_req_with_opcode(
                    &mule_protocol::ed2k::Ed2kFileStatusReq {
                        file_hash: inputs.file_hash,
                    },
                    mule_protocol::ed2k::OP_REQFILENAME,
                )
                .map_err(|e| enc_err("OP_REQFILENAME", e))?
        };
    packets.push(req_filename_pkt);

    if inputs.part_count > 1 {
        packets.push(
            encoder
                .encode_file_status_req_with_opcode(
                    &mule_protocol::ed2k::Ed2kFileStatusReq {
                        file_hash: inputs.file_hash,
                    },
                    mule_protocol::ed2k::OP_SETREQFILEID_EMULE,
                )
                .map_err(|e| enc_err("OP_SETREQFILEID_EMULE", e))?,
        );
    }
    if let Some(sx) = &inputs.sx_request {
        packets.push(
            encoder
                .encode_request_sources(sx)
                .map_err(|e| enc_err("OP_REQUESTSOURCES", e))?,
        );
    }
    if inputs.aich_file_hash_req {
        packets.push(
            encoder
                .encode_aich_file_hash_req(&mule_protocol::ed2k::Ed2kAichFileHashReq {
                    file_hash: inputs.file_hash,
                })
                .map_err(|e| enc_err("OP_AICHFILEHASHREQ", e))?,
        );
    }
    Ok(packets)
}

/// `ListenSocket.cpp:1071-1099` de eMule — expande una respuesta entrante
/// `OP_MULTIPACKETANSWER`/`OP_MULTIPACKETANSWER_EXT2` en los paquetes independientes
/// equivalentes (el hash de archivo del envoltorio se antepone de nuevo a cada
/// subrespuesta), de modo que el despacho normal por opcode los procesa sin
/// cambios. Devuelve `None` para paquetes que no son respuestas multipaquete,
/// y `Some(vec![])` para respuestas malformadas (consumidas).
pub(crate) fn expand_multipacket_answer(packet: &RawPacket) -> Option<Vec<RawPacket>> {
    use mule_protocol::ed2k::{
        Ed2kMultiPacketSubAnswer, OP_AICHFILEHASHRES, OP_FILESTATUS, OP_MULTIPACKETANSWER,
        OP_MULTIPACKETANSWER_EXT2, OP_REQFILENAME_ANSWER,
    };
    if packet.protocol != mule_protocol::ed2k::PR_EMULE
        || !matches!(
            packet.opcode,
            OP_MULTIPACKETANSWER | OP_MULTIPACKETANSWER_EXT2
        )
    {
        return None;
    }
    let ans = match mule_protocol::ed2k::decoder::decode_multipacket_answer(
        packet.protocol,
        packet.opcode,
        &packet.payload,
        0,
        &mule_protocol::ed2k::Ed2kLimits::default(),
    ) {
        Ok(a) => a,
        Err(e) => {
            tracing::debug!("Malformed OP_MULTIPACKETANSWER ignored: {e}");
            return Some(Vec::new());
        }
    };
    let file_hash = ans.file.file_hash();
    let mut out = Vec::with_capacity(ans.sub_answers.len());
    for sub in ans.sub_answers {
        match sub {
            Ed2kMultiPacketSubAnswer::FileName(name) => {
                // `OP_REQFILENAMEANSWER` independiente = hash16 + len u16 + name.
                let mut payload = Vec::with_capacity(18 + name.len());
                payload.extend_from_slice(&file_hash);
                payload.extend_from_slice(&(name.len() as u16).to_le_bytes());
                payload.extend_from_slice(name.as_bytes());
                out.push(RawPacket::new(
                    mule_protocol::ed2k::PR_ED2K,
                    OP_REQFILENAME_ANSWER,
                    bytes::Bytes::from(payload),
                ));
            }
            Ed2kMultiPacketSubAnswer::FileStatus {
                part_count,
                part_status,
            } => {
                // `OP_FILESTATUS` independiente = hash16 + u16 + bitfield.
                let mut payload = Vec::with_capacity(18 + part_status.len());
                payload.extend_from_slice(&file_hash);
                payload.extend_from_slice(&part_count.to_le_bytes());
                payload.extend_from_slice(&part_status);
                out.push(RawPacket::new(
                    mule_protocol::ed2k::PR_ED2K,
                    OP_FILESTATUS,
                    bytes::Bytes::from(payload),
                ));
            }
            Ed2kMultiPacketSubAnswer::AichFileHash(root) => {
                // `OP_AICHFILEHASHANS` independiente = hash16 + root 20B.
                let mut payload = Vec::with_capacity(36);
                payload.extend_from_slice(&file_hash);
                payload.extend_from_slice(&root);
                out.push(RawPacket::new(
                    mule_protocol::ed2k::PR_EMULE,
                    OP_AICHFILEHASHRES,
                    bytes::Bytes::from(payload),
                ));
            }
        }
    }
    Some(out)
}

/// Construye y escribe el lote de `SendFileRequest`, aplicando después la
/// contabilidad de `SetLastAskedForSources` cuando se envió una petición SX
/// (eMule la marca tras `SendPacket`).
pub(crate) async fn send_file_request_packets(
    stream: &mut ObfuscatedStream<TcpStream>,
    encoder: &Ed2kEncoder,
    sx_env: &SxEnv,
    target_addr: SocketAddr,
    inputs: &FileRequestInputs,
) -> Result<(), PeerError> {
    let packets = build_file_request_packets(encoder, inputs)?;
    for pkt in &packets {
        let mut out_wire = Vec::with_capacity(6 + pkt.payload.len());
        out_wire.push(pkt.protocol);
        out_wire.extend_from_slice(&(pkt.frame_len() as u32).to_le_bytes());
        out_wire.push(pkt.opcode);
        out_wire.extend_from_slice(&pkt.payload);
        if let Err(e) = stream.write_all(&out_wire).await {
            return Err(PeerError::new(
                PeerFailureReason::ConnectRefused,
                format!(
                    "Failed to send file request (opcode 0x{:02X}): {e}",
                    pkt.opcode
                ),
            ));
        }
    }
    if inputs.sx_request.is_some() {
        mark_sx_request_sent(sx_env, target_addr.ip(), inputs.file_hash);
    }
    tracing::debug!(
        "SendFileRequest to peer {peer}: {} packet(s), level={:?}",
        packets.len(),
        inputs.level,
        peer = log_peer_addr(target_addr)
    );
    Ok(())
}
