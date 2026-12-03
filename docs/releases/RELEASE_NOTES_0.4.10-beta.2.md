# Notas de la Versión — Videodrome v0.4.10-beta.2

**Fecha de publicación:** 2 de diciembre de 2026  
**Estado:** Versión beta — **Rediseño minimalista responsive y vista móvil sin cortes**, **Auto-Grab en Live Pill con drawer**, **autoidentificación de series en descargas manuales**, **simplificación de `mule-torrent` (sin motor híbrido)** y **modularización interna de servicios**.

---

## 1. Síntesis de la Versión

La versión **v0.4.10-beta.2** refuerza la experiencia móvil y de escritorio de la WebUI embebida, corrige la detección de series en descargas manuales y culmina una importante limpieza arquitectónica del núcleo: se elimina el motor híbrido y el rastreador DHT para centrar `mule-torrent` exclusivamente en descargas `magnet:` sin *seeding*, y se dividen módulos extensos en submódulos cohesivos.

---

## 2. Novedades y Mejoras Principales

### Interfaz Web y Experiencia de Usuario (`web/`)
- **Shell responsivo y vista móvil auditada**: navegación adaptativa con barra lateral colapsable en escritorio, barra inferior fija para smartphone e iconos SVG unificados (`pulse-icons.svg`).
- **Auto-Grab Live Pill**: panel de Auto-Grab rediseñado como píldora compacta en vivo con *drawer* lateral.
- **Corrección de tarjetas en smartphone y rail colapsado**:
  - Cuadrículas de Filmoteca, episodios, servidores, métricas y opciones adaptadas con `minmax(min(100%, ...), 1fr)` y `minmax(0, 1fr)` para que las tarjetas se redimensionen y ajusten al ancho de la pantalla sin recortes.
  - Píldora `#smart-status-pill` alineada a `44px` en modo rail colapsado con espaciado limpio en los indicadores de velocidad (`↓ 0` / `↑ 0`).

### Organizador Multimedia y Daemon (`mule-daemon`)
- **Autoidentificación de series en descargas manuales**: el organizador detecta y clasifica automáticamente episodios de series nuevas añadidos manualmente.
- **Compatibilidad Windows**: corrección de `clippy::needless_bool` en `is_transient_accept_error`.

### Limpieza Arquitectónica y Calidad de Código (`mule-torrent`, `mule-core`, `mule-daemon`, `mule-mcp`)
- **Eliminación del motor híbrido y red P2P de torrent**: retirada de `services/hybrid`, `rpc/handlers/hybrid.rs`, `hybrid_index.rs`, `dht_crawler`, `hybrid_io.rs`, `emule_hybrid_status` y `#tab-hybrid`; `mule-torrent` conserva únicamente la descarga mediante enlaces `magnet:` con pausa automática al finalizar.
- **Modularización de servicios**: división de `services/organizer` (`naming.rs`, `fs_ops.rs`, `nfo.rs`, `service.rs`, `tests.rs`) y `rpc/handlers/settings` (`get.rs`, `set.rs`, `ports.rs`).
- **Errores tipados y documentación**: migración a `thiserror` (`HolePunchError`, `SrtError`), formato unificado con `cargo fmt --all` y corrección de avisos `rustdoc`.

---

## 3. Verificación e Integridad

Validado mediante `python3 scripts/smart_test.py --mode smart` (sintaxis JavaScript, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, guardia de duplicados B1 y pruebas del workspace) y compilación/despliegue en vivo para Raspberry Pi (`aarch64-unknown-linux-gnu`) antes de lanzar los artefactos de **Windows x64**, **Linux x64** y **Linux ARM64 (`aarch64`)** en GitHub Actions.
