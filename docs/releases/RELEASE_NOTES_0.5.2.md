# Videodrome v0.5.2 — NAS atómico, reproductor externo multiplataforma y WebUI afinada

Esta versión mejora el flujo completo de almacenamiento en NAS/NFS, añade compatibilidad con reproductores externos del sistema desde la WebUI (tanto en Windows como en Linux) y pule el rendimiento visual y la accesibilidad de la interfaz.

## Novedades principales

### 1. Almacenamiento NAS / NFS y Filmoteca
- **Escritura atómica en NAS**: las transferencias entre dispositivos escriben primero en un archivo temporal oculto (`.pulsecore.tmp`), fuerzan `sync_data()` y ejecutan un `rename` atómico final para que Plex, Jellyfin o Kodi nunca indexen vídeos a medio copiar.
- **Tasa NAS configurable (`nasTransferRateMbps`)**: nuevo ajuste en Opciones y API RPC (`0` = máxima velocidad disponible, `20` MB/s por defecto para proteger NAS modestos).
- **Soporte `x-systemd.automount` (`autofs`) y diagnóstico NFS**: evita falsos bloqueos cuando systemd desmonta un recurso NFS por inactividad, despierta el automontaje tras verificar el puerto TCP `2049` e informa de versión NFS, `rsize`/`wsize` y advertencias (`sync`, `soft`, tamaños bajos).
- **Telemetría NAS universal y escaneo seguro**: `system.nasInfo` consulta dinámicamente el volumen exportado (con respaldo a `/volume1` y `/`) y detecta salud de `mdstat` y `zpool status`; `disk_scanner` verifica que el montaje esté listo antes de recorrer la filmoteca.

### 2. Compatibilidad Windows
- **Unidades de red mapeadas (`Z:\...`)**: detección automática mediante Win32 `GetDriveTypeW` (`DRIVE_REMOTE`) para aplicar bloques de red de `128 KiB` y la regulación `nasTransferRateMbps`.
- **Telemetría SSH en Windows**: omisión de `ControlMaster` / `ControlPath` en plataformas no-Unix para compatibilidad con OpenSSH nativo de Windows.

### 3. WebUI, Fluidez y Reproductor Externo
- **Reproductor externo del sistema (Windows y Linux)**: nuevo selector `externalPlayerMode` en Opciones (**Lista `.m3u` universal con subtítulos**, `vlc://`, `mpv://`, `potplayer://` o copiar URL) con botones **«Abrir fuera»** en películas y **`↗`** en episodios.
- **Optimización GPU y fluidez**: eliminado `filter: blur(82px)` en tiempo real de los orbes ambientales, sombras `:hover` sin *repaint*, transiciones de vista con `View Transitions API` y soporte para modo rendimiento / movimiento reducido.
- **Pulido visual y técnico**: cabecera minimalista con contador sincronizado, barra de progreso de `2px` en carátulas en descarga, tabla **Compartidos** corregida sin desbordamiento horizontal y con títulos limpios, asociación `for="..."` en todas las etiquetas de formulario y supresión de errores transitorios `WebSocket not connected` en consola.
