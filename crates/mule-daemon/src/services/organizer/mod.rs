// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright (C) 2026 Laurent Geynet "Loulach" & Antigravity

//! Organizador automático multimedia (Plex / Jellyfin / Emby).

pub mod fs_ops;
pub mod naming;
pub mod nfo;
pub mod service;
#[cfg(test)]
mod tests;

pub use fs_ops::{
    hardlink_or_copy, hardlink_or_copy_with_rate, is_already_in_organized_library,
    remove_companion_subtitles_sync,
};
pub use naming::{
    clean_movie_title, detect_quality_tag, extract_series_title_from_stem, extract_year,
    fix_mojibake, format_movie_folder_name, format_series_folder_name, resolve_series_folder_name,
    sanitize_name, titles_match_strictly, MediaServerProfile,
};
pub use nfo::{build_movie_nfo_xml, build_tvshow_nfo_xml, is_organize_enabled};
pub use service::MediaOrganizer;
