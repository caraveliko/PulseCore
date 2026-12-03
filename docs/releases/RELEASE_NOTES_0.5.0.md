# Videodrome v0.5.0

Salto a versión menor **`v0.5.0`** motivado por la incorporación del **reproductor de vídeo cinematográfico nativo** integrado en Videodrome, manteniendo el principio de cero códecs propietarios empaquetados y mínimo consumo de recursos.

## Novedades principales

### Reproductor de vídeo nativo y *streaming* local
- **Reproducción directa (*Direct Play*) con HTTP `Range`**: soporte completo de `206 Partial Content` para reproducción instantánea y *seek* fluido en `.mp4`, `.webm`, `.m4v` y `.mov` con 0 % de uso de CPU.
- **Respaldo automático al vuelo con `ffmpeg` del sistema**: compatibilidad con `.mkv`, `.avi`, HEVC, AC3/DTS mediante remuxado o transcodificación a MP4 fragmentado, con limpieza automática del proceso al cerrar el reproductor o cambiar de minuto.
- **Multi-audio y subtítulos avanzados**: selector de pistas de audio, detección automática de `.srt` / `.vtt` acompañantes con conversión a WebVTT al vuelo y sincronización temporal instantánea (`±0.5 s`).
- **Progreso persistente (*Resume*)**: guardado automático en SQLite (`media_playback_state`) del minuto exacto, pista de audio, subtítulo y desfase por vídeo.
- **Aceleración Hardware/Software y opciones**: nuevo apartado en **Opciones → Integración / Reproductor** con selección de motor (`auto`, `software`, `vaapi`, `nvenc`, `qsv`, `v4l2m2m`), calidad máxima de transcodificación, tamaño de subtítulos, ajuste de pantalla y asistente de detección/instalación de `ffmpeg` (`winget` en Windows / comando copiable en Linux).
- **UX 2026 adaptativa**: controles flotantes translúcidos, *drag scrubbing*, `Media Session API`, modo bloqueo para smartphone, gestos táctiles (brillo/volumen y doble toque `±10 s`), PiP y cuenta atrás de siguiente episodio.

### Filmoteca, Tráileres en Español y WebUI
- **Tráileres en español de España (`es-ES`)**: resolución automática desde TMDB `es-ES` con respaldo en YouTube castellano tanto para películas como para series.
- **Ficha de Filmoteca reorganizada**: barra de acciones en tres bloques claros (*Visionado*, *Archivo* y menú *Fuentes y versión*), más acceso directo desde miniaturas de episodios completados, menú contextual de descargas y modo **Descarga Directa**.
- **Pulido visual y rendimiento**: dirección de *flip* aleatoria en carátulas, barra de desplazamiento rediseñada, contraste de enlaces corregido, dimensiones explícitas en imágenes `loading="lazy"` y actualización del aviso legal para contemplar la reproducción local.
