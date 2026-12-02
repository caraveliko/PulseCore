# Notas de lanzamiento — eMuleRust v0.4.10

**Fecha:** 2026-12-02  
**Rama:** `master` (desde `Beta` / `Dev`)

## Resumen de mejoras desde v0.4.9

### 1. Eliminación del motor híbrido y simplificación de `mule-torrent`
- **Retirada completa del motor híbrido BT⇄eD2K**: eliminados `services/hybrid`, `rpc/handlers/hybrid.rs`, `hybrid_index.rs`, `dht_crawler`, `hybrid_io.rs`, la herramienta MCP `emule_hybrid_status` y la pestaña `#tab-hybrid` en la WebUI.
- **Descargas `magnet:` sin *seeding***: `mule-torrent` conserva exclusivamente la descarga mediante enlaces `magnet:?`, rechaza archivos `.torrent` y pausa automáticamente cada descarga al completarse para evitar *seeding* involuntario.

### 2. AutoGrabber, búsqueda en servidores eD2K y clasificación multimedia
- **Estado `Por estrenar` y Auto-Grab inicial**: seguimiento de títulos futuros sin fecha digital confirmada y captura automática inicial al añadir contenido.
- **Búsqueda integrada en servidor eD2K**: integración de búsquedas en servidores eD2K dentro del flujo de Auto-Grab y protección de colas QR.
- **Emparejamiento y clasificación inteligente**: mejoras en la captura de anime, prevención de clasificación errónea de episodios como películas, emparejamiento de *packs* multiarchivo, deduplicación en el escáner de disco y autoidentificación de series nuevas en descargas manuales dentro del organizador.

### 3. Metadatos y traducción automática al español (`es-ES`)
- **Traducción automática fiable**: incorporación de `translate_en_to_es_google` (endpoint `gtx`) como motor principal con MyMemory como respaldo, evitando fallos por límite diario de cuota.
- **Sinopsis de episodios en español**: traducción por lotes (`translate_episode_overviews_in_place`) de las descripciones de episodios de Skyhook/TVDB con caché en memoria.
- **Detección ampliada**: mejora de `is_likely_english_text` para detectar también sinopsis cortas en inglés de películas y capítulos.

### 4. Rediseño integral de la Interfaz Web, vista móvil y experiencia táctil
- **Arquitectura responsiva e iconografía SVG**: barra lateral colapsable en escritorio/tablet, navegación inferior móvil (`#mobile-bottom-nav`), hojas inferiores (*bottom sheets*) e iconos SVG unificados (`pulse-icons.svg`).
- **Panel de Auto-Grab y Red P2P**: rediseño de Auto-Grab como *Live Pill* compacta con *drawer* lateral y renovación visual de la vista de Servidores eD2K.
- **Filmoteca móvil**: botón directo **«Buscar series o pelis»** en Filmoteca y estado vacío, eliminación de la barra de búsqueda local en móvil (`<= 768px`) y unificación del indicador de estado en la barra superior (sin doble círculo verde).
- **Cola de Descargas en móvil**: `.dl-unified-toolbar` adaptable en varias líneas, restauración de todas las celdas de las tarjetas (`dl-cell-name`, `dl-cell-size`, `dl-cell-progress`, `dl-cell-speed`, `dl-cell-sources`) frente a reglas heredadas de `base.css`, menús `.dl-status-menu` en columna vertical y botón `⋮` visible en cada fila.
- **Ficha de Películas y Series**: vista móvil en columna con póster centrado, pestañas de temporadas desplazables, desactivación de `backdrop-filter` en botones de modales móviles (evita el renderizado en blanco en Chrome Android) y barra de acciones rediseñada con iconos SVG y jerarquía tonal real (`.btn-primary`, `.btn-tone-warn`, `.btn-tone-info`, `.btn-tone-danger`).
- **Adaptación táctil (`@media (hover: none), (pointer: coarse)`)**: objetivos táctiles ampliados (`>= 38–42px`), tarjetas siempre accesibles sin depender de `:hover` y supresión de *hover-cards* / atajos de teclado en dispositivos táctiles.

### 5. Refactorización estructural y calidad de código
- **Modularización**: división de `services/organizer.rs` en submódulos cohesivos (`naming.rs`, `fs_ops.rs`, `nfo.rs`, `service.rs`, `tests.rs`) y de `rpc/handlers/settings/mod.rs` en `get.rs`, `set.rs` y `ports.rs`.
- **Robustez y lint**: migración a errores tipados con `thiserror` en `hole_punch.rs` (`HolePunchError`) y `subtitles/srt.rs` (`SrtError`), corrección de `clippy::needless_bool` en Windows (`is_transient_accept_error`), formato unificado con `cargo fmt --all` y `rustdoc` limpio con `-D warnings`.
