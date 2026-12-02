// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

//! Identificación segura de usuario (SUI) heredada de eMule — RSA-384, RSASSA-PKCS1v15-SHA1.
//!
//! Confirmado frente a eMule `ClientCredits.cpp` / aMule `ClientCreditsList.cpp`:
//! el esquema de firma es `CryptoPP::RSASSA_PKCS1v15_SHA` y la carga útil firmada
//! es `challenger_pubkey_der || challenge_u32_le [|| ip_u32_le || kind_u8]`.
//!
//! Solo por compatibilidad — no reutilizar nunca para la criptografía moderna de eMuleRust.

use rsa::pkcs1v15::Pkcs1v15Sign;
use rsa::traits::PublicKeyParts;
use rsa::{PrivateKey, PublicKey};

/// `RSAKEYSIZE` de eMule (opcodes.h): 384 bits.
pub const EMULE_RSA_BITS: usize = 384;

#[derive(Debug, thiserror::Error)]
pub enum LegacySuiError {
    #[error("rsa operation failed: {0}")]
    Rsa(#[from] rsa::Error),
    #[error("signature failure: {0}")]
    Signature(#[from] rsa::signature::Error),
    #[error("missing V2 ip field")]
    MissingV2Ip,
    #[error("missing V2 ip kind field")]
    MissingV2IpKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecureIdentVersion {
    V1,
    V2,
}

/// Construye la secuencia exacta de bytes que firma eMule:
/// `challenger_pubkey || challenge_u32_le [|| ip_u32_le || kind_u8]`.
pub fn build_sui_signing_payload(
    version: SecureIdentVersion,
    challenger_public_key_der: &[u8],
    challenge: u32,
    ip: Option<u32>,
    ip_kind: Option<u8>,
) -> Result<Vec<u8>, LegacySuiError> {
    let extra = match version {
        SecureIdentVersion::V1 => 4,
        SecureIdentVersion::V2 => 9,
    };
    let mut payload = Vec::with_capacity(challenger_public_key_der.len() + extra);
    payload.extend_from_slice(challenger_public_key_der);
    payload.extend_from_slice(&challenge.to_le_bytes());
    if matches!(version, SecureIdentVersion::V2) {
        payload.extend_from_slice(&ip.ok_or(LegacySuiError::MissingV2Ip)?.to_le_bytes());
        payload.push(ip_kind.ok_or(LegacySuiError::MissingV2IpKind)?);
    }
    Ok(payload)
}

/// Firma RSASSA-PKCS1v15-SHA1, coincidente con `RSASSA_PKCS1v15_SHA_Signer::SignMessage`.
/// La crate `rsa` espera un resumen previamente procesado; aquí resumimos la carga útil con SHA-1.
pub fn sign_sui_payload(key: &PrivateKey, payload: &[u8]) -> Result<Vec<u8>, LegacySuiError> {
    use sha1::Digest;
    let digest = sha1::Sha1::digest(payload);
    let scheme = Pkcs1v15Sign::new::<sha1::Sha1>();
    Ok(key.sign(scheme, &digest)?)
}

/// `MAXPUBKEYSIZE` de eMule: longitud máxima aceptada de clave pública en cable.
pub const MAX_PUBKEY_WIRE: usize = 80;

fn public_key_from_pkcs1_ref(
    pkcs1_key: rsa::pkcs1::RsaPublicKeyRef<'_>,
) -> Result<PublicKey, LegacySuiError> {
    let n_bytes = pkcs1_key.modulus.as_bytes();
    let e_bytes = pkcs1_key.public_exponent.as_bytes();
    let n_bits = u32::try_from(n_bytes.len())
        .ok()
        .and_then(|l| l.checked_mul(8))
        .ok_or_else(|| LegacySuiError::Signature(rsa::signature::Error::new()))?;
    let e_bits = u32::try_from(e_bytes.len())
        .ok()
        .and_then(|l| l.checked_mul(8))
        .ok_or_else(|| LegacySuiError::Signature(rsa::signature::Error::new()))?;
    let n = rsa::BoxedUint::from_be_slice(n_bytes, n_bits)
        .map_err(|_| LegacySuiError::Signature(rsa::signature::Error::new()))?;
    let e = rsa::BoxedUint::from_be_slice(e_bytes, e_bits)
        .map_err(|_| LegacySuiError::Signature(rsa::signature::Error::new()))?;
    Ok(PublicKey::new_with_size_limits(
        n,
        e,
        EMULE_RSA_BITS..=PublicKey::MAX_SIZE,
    )?)
}

/// Analiza la clave pública de cable de un par. Acepta PKCS#1 `RSAPublicKey` DER
/// (`SEQUENCE { n INTEGER, e INTEGER }`, los mismos bytes que produce Crypto++
/// `GetMaterial().Save()`) y, como alternativa, `SubjectPublicKeyInfo` X.509
/// (`SEQUENCE { AlgorithmIdentifier, BIT STRING }`) que algunos clientes envían en su lugar.
pub fn parse_peer_public_key(der: &[u8]) -> Result<PublicKey, LegacySuiError> {
    use rsa::pkcs8::der::Decode;
    if der.len() > MAX_PUBKEY_WIRE {
        return Err(LegacySuiError::Signature(rsa::signature::Error::new()));
    }
    let pkcs1_key = match rsa::pkcs1::RsaPublicKeyRef::from_der(der) {
        Ok(k) => k,
        Err(_) => {
            let spki = rsa::pkcs8::SubjectPublicKeyInfoRef::from_der(der)
                .map_err(|e| LegacySuiError::Signature(rsa::signature::Error::from_source(e)))?;
            if spki.algorithm.oid != rsa::pkcs1::ALGORITHM_OID {
                return Err(LegacySuiError::Signature(rsa::signature::Error::new()));
            }
            let inner = spki
                .subject_public_key
                .as_bytes()
                .ok_or_else(|| LegacySuiError::Signature(rsa::signature::Error::new()))?;
            rsa::pkcs1::RsaPublicKeyRef::from_der(inner)
                .map_err(|e| LegacySuiError::Signature(rsa::signature::Error::from_source(e)))?
        }
    };
    let key = public_key_from_pkcs1_ref(pkcs1_key)?;
    // Rechazar módulos degenerados que harían que la verificación de firma carezca de sentido.
    if key.size() == 0 || key.size() > 1024 {
        return Err(LegacySuiError::Signature(rsa::signature::Error::new()));
    }
    Ok(key)
}

/// Verificación, coincidente con `RSASSA_PKCS1v15_SHA_Verifier::VerifyMessage`.
/// `signature.len()` debe ser igual a la longitud del módulo (48 bytes para RSA-384).
pub fn verify_sui_signature(
    public_key: &PublicKey,
    payload: &[u8],
    signature: &[u8],
) -> Result<(), LegacySuiError> {
    let expected = public_key.size();
    if signature.len() != expected {
        return Err(LegacySuiError::Signature(rsa::signature::Error::new()));
    }
    use sha1::Digest;
    let digest = sha1::Sha1::digest(payload);
    let scheme = Pkcs1v15Sign::new::<sha1::Sha1>();
    public_key.verify(scheme, &digest, signature)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rsa::traits::{PrivateKeyParts, PublicKeyParts};

    /// Spike: ¿admite el crate `rsa` la generación de claves de 384 bits?
    #[test]
    fn rsa_384_generation_is_supported() {
        let mut rng = getrandom::SysRng;
        let key = PrivateKey::new_unchecked(&mut rng, EMULE_RSA_BITS)
            .expect("RSA-384 generation must be supported for legacy SUI");
        assert_eq!(key.n().bit_width() as usize, EMULE_RSA_BITS);
    }

    /// Spike: ciclo completo de firma + verificación a 384 bits con el esquema de eMule.
    #[test]
    fn rsa_384_pkcs1v15_sha1_roundtrip() {
        let mut rng = getrandom::SysRng;
        let key = PrivateKey::new_unchecked(&mut rng, EMULE_RSA_BITS).unwrap();
        let public = PublicKey::from(&key);

        let payload = build_sui_signing_payload(
            SecureIdentVersion::V1,
            &[0x30; 76], // bytes comodín de clave pública con formato DER
            0xDEADBEEF,
            None,
            None,
        )
        .unwrap();

        let sig = sign_sui_payload(&key, &payload).unwrap();
        assert_eq!(sig.len(), EMULE_RSA_BITS / 8); // 48 bytes
        verify_sui_signature(&public, &payload, &sig).unwrap();

        // Firma incorrecta / carga útil incorrecta debe fallar
        assert!(verify_sui_signature(&public, &payload, &[0u8; 48]).is_err());
        let mut bad = payload.clone();
        bad[0] ^= 1;
        assert!(verify_sui_signature(&public, &bad, &sig).is_err());
    }

    /// Spike: reconstruir una clave a partir de componentes (ruta de importación de cryptkey.dat).
    #[test]
    fn rsa_384_from_components_roundtrip() {
        let mut rng = getrandom::SysRng;
        let key = PrivateKey::new_unchecked(&mut rng, EMULE_RSA_BITS).unwrap();
        let rebuilt = PrivateKey::from_components(
            key.n().clone().get(),
            key.e().clone(),
            key.d().clone(),
            key.primes().iter().map(|p| p.clone().get()).collect(),
        )
        .unwrap();
        let payload = build_sui_signing_payload(
            SecureIdentVersion::V2,
            &[0x30; 76],
            7,
            Some(0x0100007F),
            Some(20), // CRYPT_CIP_LOCALCLIENT
        )
        .unwrap();
        assert_eq!(payload.len(), 76 + 4 + 4 + 1);
        let sig = sign_sui_payload(&rebuilt, &payload).unwrap();
        verify_sui_signature(&PublicKey::from(&rebuilt), &payload, &sig).unwrap();
    }

    /// Comprobación de tamaño de clave pública en cable: eMule limita OP_PUBLICKEY a 80 bytes.
    #[test]
    fn rsa_384_pubkey_fits_80_byte_wire_limit() {
        let mut rng = getrandom::SysRng;
        let key = PrivateKey::new_unchecked(&mut rng, EMULE_RSA_BITS).unwrap();
        let public = PublicKey::from(&key);
        // DER SEQUENCE { n INTEGER, e INTEGER } = PKCS#1 RSAPublicKey,
        // coincidente con la salida de CryptoPP `GetMaterial().Save()` / `DEREncode()`.
        use rsa::pkcs1::EncodeRsaPublicKey;
        let der = public.to_pkcs1_der().unwrap();
        assert!(
            der.as_bytes().len() <= 80,
            "der len = {}",
            der.as_bytes().len()
        );
    }

    /// Las claves de pares que llegan como `SubjectPublicKeyInfo` X.509 (observadas en la
    /// red real: `SEQUENCE { AlgorithmIdentifier, BIT STRING }`) se aceptan mediante el
    /// mecanismo de respaldo SPKI, no solo PKCS#1 puro.
    #[test]
    fn spki_wrapped_pubkey_is_accepted() {
        use rsa::pkcs1::EncodeRsaPublicKey;
        use rsa::pkcs8::EncodePublicKey;
        let mut rng = getrandom::SysRng;
        let key = PrivateKey::new_unchecked(&mut rng, EMULE_RSA_BITS).unwrap();
        let public = PublicKey::from(&key);

        let pkcs1 = public.to_pkcs1_der().unwrap();
        let spki = public.to_public_key_der().unwrap();
        assert!(
            spki.as_bytes().len() <= MAX_PUBKEY_WIRE,
            "spki len = {}",
            spki.as_bytes().len()
        );

        let parsed_pkcs1 = parse_peer_public_key(pkcs1.as_bytes()).unwrap();
        let parsed_spki = parse_peer_public_key(spki.as_bytes()).unwrap();
        assert_eq!(parsed_pkcs1, parsed_spki);

        // Una firma también se verifica contra la clave analizada mediante SPKI.
        let payload = build_sui_signing_payload(
            SecureIdentVersion::V1,
            pkcs1.as_bytes(),
            0x12345678,
            None,
            None,
        )
        .unwrap();
        let sig = sign_sui_payload(&key, &payload).unwrap();
        verify_sui_signature(&parsed_spki, &payload, &sig).unwrap();
    }

    /// Orden de la carga útil V2: pubkey || challenge || ip || kind.
    #[test]
    fn v2_payload_byte_order() {
        let payload = build_sui_signing_payload(
            SecureIdentVersion::V2,
            &[0xAA, 0xBB],
            0x01020304,
            Some(0x7F000001),
            Some(10),
        )
        .unwrap();
        assert_eq!(
            payload,
            vec![0xAA, 0xBB, 0x04, 0x03, 0x02, 0x01, 0x01, 0x00, 0x00, 0x7F, 10]
        );
    }
}
