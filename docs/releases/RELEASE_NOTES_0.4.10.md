# Notas de lanzamiento — eMuleRust v0.4.10

**Fecha:** 2026-12-02  
**Rama:** `master` (desde `Beta` / `Dev`)

## Resumen de mejoras

### 1. Interfaz Web responsiva, vista móvil y adaptación táctil (`web`)
- **Navegación y diseño móvil**: barra lateral colapsable en escritorio/tablet, barra de navegación inferior fija en móvil (`#mobile-bottom-nav`), hojas inferiores (*bottom sheets*) e iconografía SVG unificada (`pulse-icons.svg`).
- **Filmoteca móvil**: botón directo **«Buscar series o pelis»** visible en Filmoteca y en el estado vacío, ocultación de la barra de búsqueda local en móvil (`<= 768px`) y eliminación del doble indicador verde en la barra superior.
- **Cola de Descargas en móvil**: envoltura limpia de `.dl-unified-toolbar`, restauración completa de las celdas de las tarjetas (`dl-cell-name`, `dl-cell-size`, `dl-cell-progress`, `dl-cell-speed`, `dl-cell-sources`), menús desplegables `.dl-status-menu` en columna vertical y botón `⋮` visible en cada fila.
- **Ficha de Películas y Series**: diseño móvil en columna con póster centrado, pestañas de temporadas desplazables, desactivación de `backdrop-filter` en botones de modales móviles (evita el renderizado en blanco en Chrome Android) y barra de acciones rediseñada con iconos SVG y botones tonales reales (`.btn-primary`, `.btn-tone-warn`, `.btn-tone-info`, `.btn-tone-danger`).
- **Pantalla táctil (`@media (hover: none), (pointer: coarse)`)**: áreas táctiles ampliadas (`>= 38-42px`), tarjetas de Filmoteca siempre accesibles sin depender de `:hover` y eliminación de *hover-cards* o atajos de teclado en dispositivos táctiles.

### 2. Metadatos en español y automatización multimedia (`mule-daemon`)
- **Traducción automática fiable**: incorporación de `translate_en_to_es_google` como traductor principal con respaldo de MyMemory y ampliación de `is_likely_english_text`.
- **Sinopsis de episodios en español**: traducción por lotes (`translate_episode_overviews_in_place`) de las descripciones de episodios obtenidas desde Skyhook/TVDB con caché en memoria.
- **Organizador**: autoidentificación de series nuevas en descargas manuales.

### 3. Limpieza arquitectónica y calidad (`mule-torrent`, `mule-daemon`, `mule-core`)
- Eliminación del motor híbrido y simplificación de `mule-torrent` a enlaces `magnet:` sin *seeding*.
- Modularización de `services/organizer` y `rpc/handlers/settings`, errores tipados con `thiserror` y cumplimiento estricto de `clippy -D warnings` y `rustdoc`.
