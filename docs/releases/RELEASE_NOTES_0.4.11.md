# Notas de lanzamiento — eMuleRust v0.4.11

**Fecha:** 2026-12-02  
**Rama:** `master`

## Resumen de mejoras desde v0.4.10

### 1. Seguridad y endurecimiento
- **Validación SSRF de servicios (`parse_service_url`)**: nueva validación en `mule-network-policy` para URLs configurables (Sonarr, Radarr, Jellyfin, Kodi, indexadores Torznab) que permite loopback y red local RFC1918 mientras bloquea esquemas distintos de `http`/`https`, credenciales incrustadas y direcciones de enlace local / metadatos en la nube (`169.254.0.0/16`, `fe80::/10`, `0.0.0.0`, multidifusión).
- **Autenticación y sistema de archivos**: comparación en tiempo constante (`constant_time_eq`) para `auth_token` en `handle_hello`, bloqueo de rutas sensibles del sistema (`is_sensitive_system_path`) en `fs_browser.rs` y comprobación segura de ramas en `AichNode::set_leaf_hash`.

### 2. Rendimiento en ruta crítica y SQLite
- **Caché de sentencias SQLite (`prepare_cached`)**: reutilización de consultas preparadas en los módulos de persistencia de `mule-core` y consolidación transaccional `persist_stats_deltas` para evitar múltiples transacciones por pulso en `statsTick`.
- **Verificación MD4 sin bloqueo global**: extracción de la verificación de partes completadas (`PendingPartVerification` / `verify_pending_part`) fuera del mutex de `DownloadService` en `downloads/operations.rs` y `peer_session/transfer.rs`.

### 3. Portabilidad multiplataforma (Windows, Linux x64, ARM64)
- **Saneamiento NTFS en `sanitize_name`**: eliminación de caracteres de control, recorte de puntos y espacios finales y protección frente a nombres de dispositivo reservados de Windows (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`).
- **Verificación cruzada**: validación de compilación, enlazado y `clippy -- -D warnings` en `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` y `x86_64-pc-windows-gnu`.

### 4. Filmoteca, Calendario y WebUI
- **Gestión de temporadas**: nuevo método RPC `media.deleteSeason` (`delete_season_episodes`) en `mule-daemon` y soporte en la interfaz web.
- **Calendario y filtros rápidos**: vista de calendario mensual y en lista (`setCalendarViewMode`, `renderCalendarEvents`), píldoras de filtro rápido en Filmoteca (`applyQuickMediaFilter`) y mejoras visuales en `base.css`, `responsive_shell.css` y `theme.css`.
