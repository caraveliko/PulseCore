// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach"

use std::fmt;
use url::Url;

use crate::ed2k::hash::Ed2kHash;
use crate::ed2k::source::LinkSource;
use crate::error::FormatError;

const MAX_LINK_LENGTH: usize = 8192;
const MAX_SOURCES_COUNT: usize = 256;
const MAX_PART_HASHES_COUNT: usize = 65536;

/// Enlace de archivo eD2K analizado (`ed2k://|file|...`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ed2kFileLink {
    pub file_name: String,
    pub size: u64,
    pub ed2k_hash: Ed2kHash,
    pub aich_root: Option<[u8; 20]>,
    pub part_hashes: Vec<[u8; 16]>,
    pub web_sources: Vec<Url>,
    pub peer_sources: Vec<LinkSource>,
    pub unknown_fields: Vec<String>,
}

impl Ed2kFileLink {
    /// Analiza una cadena de enlace eD2K con límites defensivos.
    pub fn parse(input: &str) -> Result<Self, FormatError> {
        let trimmed = input.trim();
        if trimmed.len() > MAX_LINK_LENGTH {
            return Err(FormatError::InputTooLarge(trimmed.len()));
        }

        // Debe comenzar con ed2k://
        let lower = trimmed.to_ascii_lowercase();
        if !lower.starts_with("ed2k://") {
            return Err(FormatError::InvalidLink(
                "Missing 'ed2k://' scheme prefix".to_string(),
            ));
        }

        let content = &trimmed[7..]; // Descartar prefijo del esquema
        if !content.starts_with('|') {
            return Err(FormatError::InvalidLink(
                "Expected '|' separator after scheme".to_string(),
            ));
        }

        // Dividir en secciones principales separadas por "/|"
        // p. ej. "|file|name|size|hash|h=...|/|sources,ip:port|/"
        let sections: Vec<&str> = content.split("/|").collect();
        let main_section = sections[0];

        // Procesar sección principal del archivo
        let tokens: Vec<&str> = main_section.split('|').collect();
        // tokens[0] está vacío porque el contenido comenzaba con '|'
        if tokens.len() < 5 {
            return Err(FormatError::InvalidLink(
                "Insufficient fields in file section".to_string(),
            ));
        }

        if tokens[1] != "file" {
            return Err(FormatError::InvalidLink(format!(
                "Expected link type 'file', found '{}'",
                tokens[1]
            )));
        }

        // Decodificar nombre de archivo codificado en por ciento, manejando UTF-8, respaldo Latin-1 y reparación de Mojibake
        let raw_name = tokens[2];
        let decoded_bytes: Vec<u8> = percent_encoding::percent_decode_str(raw_name).collect();
        let file_name = match String::from_utf8(decoded_bytes.clone()) {
            Ok(s) => fix_mojibake(&s),
            Err(_) => {
                let s_latin: String = decoded_bytes.into_iter().map(|b| b as char).collect();
                fix_mojibake(&s_latin)
            }
        };

        if file_name.is_empty() {
            return Err(FormatError::InvalidLink("File name is empty".to_string()));
        }

        let size = tokens[3]
            .parse::<u64>()
            .map_err(|_| FormatError::InvalidLink(format!("Invalid file size '{}'", tokens[3])))?;

        let ed2k_hash = Ed2kHash::from_hex(tokens[4])?;

        let mut aich_root = None;
        let mut part_hashes = Vec::new();
        let mut web_sources = Vec::new();
        let mut unknown_fields = Vec::new();

        // Parámetros opcionales antes de la barra final "/"
        for &token in &tokens[5..] {
            let item = token.trim_end_matches('/');
            if item.is_empty() {
                continue;
            }

            if let Some(aich_str) = item.strip_prefix("h=") {
                let clean_aich = aich_str.trim();
                let mut out = [0u8; 20];
                data_encoding::BASE32_NOPAD
                    .decode_mut(clean_aich.as_bytes(), &mut out)
                    .map_err(|_| FormatError::InvalidAichBase32(clean_aich.to_string()))?;
                aich_root = Some(out);
            } else if let Some(parts_str) = item.strip_prefix("p=") {
                for ph in parts_str.split(':') {
                    if ph.len() == 32 {
                        let mut h = [0u8; 16];
                        if hex::decode_to_slice(ph, &mut h).is_ok()
                            && part_hashes.len() < MAX_PART_HASHES_COUNT
                        {
                            part_hashes.push(h);
                        }
                    }
                }
            } else if let Some(url_str) = item.strip_prefix("s=") {
                if let Ok(parsed_url) = Url::parse(url_str) {
                    if parsed_url.scheme() == "http" || parsed_url.scheme() == "ftp" {
                        web_sources.push(parsed_url);
                    }
                }
            } else {
                unknown_fields.push(item.to_string());
            }
        }

        // Secciones secundarias: p. ej. "sources,IP:PORT,HOST:PORT|/"
        let mut peer_sources = Vec::new();
        for &extra_section in &sections[1..] {
            let cleaned = extra_section.trim_end_matches('/').trim_end_matches('|');
            if let Some(sources_list) = cleaned.strip_prefix("sources,") {
                for src_item in sources_list.split(',') {
                    if let Some(src) = LinkSource::parse(src_item) {
                        if peer_sources.len() < MAX_SOURCES_COUNT {
                            peer_sources.push(src);
                        }
                    }
                }
            } else if !cleaned.is_empty() {
                unknown_fields.push(cleaned.to_string());
            }
        }

        Ok(Self {
            file_name,
            size,
            ed2k_hash,
            aich_root,
            part_hashes,
            web_sources,
            peer_sources,
            unknown_fields,
        })
    }

    /// Crea un nuevo enlace de archivo eD2K con tamaño y nombre de archivo validados.
    pub fn create(
        file_name: impl Into<String>,
        size: u64,
        ed2k_hash: Ed2kHash,
    ) -> Result<Self, FormatError> {
        let raw_name = file_name.into();
        if raw_name.trim().is_empty() {
            return Err(FormatError::InvalidLink(
                "File name cannot be empty".to_string(),
            ));
        }
        if size == 0 {
            return Err(FormatError::EmptyInput);
        }

        Ok(Self {
            file_name: raw_name,
            size,
            ed2k_hash,
            aich_root: None,
            part_hashes: Vec::new(),
            web_sources: Vec::new(),
            peer_sources: Vec::new(),
            unknown_fields: Vec::new(),
        })
    }

    /// Sanea caracteres delimitadores ('|' y '/') para serialización en URI.
    pub fn sanitize_filename(name: &str) -> String {
        let mut out = String::with_capacity(name.len() + 8);
        for c in name.chars() {
            match c {
                '|' => out.push_str("%7C"),
                '/' => out.push_str("%2F"),
                '\r' | '\n' => {}
                other => out.push(other),
            }
        }
        out
    }

    /// Formatea la estructura de vuelta a un enlace canónico `ed2k://` válido.
    pub fn to_link_string(&self) -> String {
        let safe_name = Self::sanitize_filename(&self.file_name);
        let mut s = format!(
            "ed2k://|file|{}|{}|{}|",
            safe_name,
            self.size,
            self.ed2k_hash.to_hex()
        );

        if let Some(aich) = &self.aich_root {
            s.push_str(&format!("h={}|", data_encoding::BASE32_NOPAD.encode(aich)));
        }

        if !self.part_hashes.is_empty() {
            let hashes_str = self
                .part_hashes
                .iter()
                .map(hex::encode)
                .collect::<Vec<_>>()
                .join(":");
            s.push_str(&format!("p={hashes_str}|"));
        }

        for ws in &self.web_sources {
            s.push_str(&format!("s={ws}|"));
        }

        s.push('/');

        if !self.peer_sources.is_empty() {
            let sources_str = self
                .peer_sources
                .iter()
                .map(|p| p.to_string())
                .collect::<Vec<_>>()
                .join(",");
            s.push_str(&format!("|sources,{sources_str}|/"));
        }

        s
    }
}

impl fmt::Display for Ed2kFileLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_link_string())
    }
}

/// Corrige Mojibake de Latin-1 / UTF-8 en cadenas (p. ej. "La cabaÃ±a" -> "La cabaña")
pub fn fix_mojibake(s: &str) -> String {
    if !s.contains('Ã') && !s.contains('Â') {
        return s.to_string();
    }
    let mut bytes = Vec::with_capacity(s.len());
    for c in s.chars() {
        let code = c as u32;
        if code <= 0xFF {
            bytes.push(code as u8);
        } else {
            return s.to_string();
        }
    }
    if let Ok(fixed) = String::from_utf8(bytes) {
        return fixed;
    }
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fix_mojibake_spanish() {
        assert_eq!(
            fix_mojibake("La cabaÃ±a (2017).mkv"),
            "La cabaña (2017).mkv"
        );
        assert_eq!(
            fix_mojibake("Alien.Romulus.(2024).(Fede.Ãlvarez).mkv"),
            "Alien.Romulus.(2024).(Fede.Álvarez).mkv"
        );
        assert_eq!(
            fix_mojibake("Pel\u{c3}\u{ad}cula de acciÃ³n"),
            "Película de acción"
        );
        assert_eq!(
            fix_mojibake("Normal Movie (2020).mkv"),
            "Normal Movie (2020).mkv"
        );
    }

    #[test]
    fn test_ed2k_link_with_mojibake_decoded_cleanly() {
        let link_str = "ed2k://|file|La%20caba%C3%83%C2%B1a%20(2017).mkv|1000|0123456789abcdef0123456789abcdef|/";
        let parsed = Ed2kFileLink::parse(link_str).expect("Should parse");
        assert_eq!(parsed.file_name, "La cabaña (2017).mkv");

        let direct_str =
            "ed2k://|file|La cabaÃ±a (2017).mkv|1000|0123456789abcdef0123456789abcdef|/";
        let parsed_direct = Ed2kFileLink::parse(direct_str).expect("Should parse direct");
        assert_eq!(parsed_direct.file_name, "La cabaña (2017).mkv");
    }
}
