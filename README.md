<div align="center">

<img src="docs/assets/hero-videodrome.svg" alt="Max Renn — Mascota oficial de Videodrome" width="100%"/>

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/videodrome-title-dark.svg"/>
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/videodrome-title-light.svg"/>
    <img alt="Videodrome" src="docs/assets/videodrome-title-light.svg" width="500"/>
  </picture>
</h1>

**La reinvención moderna y asíncrona en Rust de las redes eMule (eD2K + Kad DHT) y Torrent, con cifrado `PC26`, filmoteca inteligente en español e interfaz web integrada.**

[![Licencia: GPL-2.0-or-later](https://img.shields.io/badge/Licencia-GPL--2.0--or--later-blue.svg)](LICENSE)
[![Última versión](https://img.shields.io/github/v/release/caraveliko/Videodrome?include_prereleases&label=%C3%9Altima%20versi%C3%B3n&color=success)](https://github.com/caraveliko/Videodrome/releases/latest)
[![Plataforma](https://img.shields.io/badge/Plataforma-Windows%20%7C%20Linux%20%7C%20aarch64-lightgrey)](#descarga)
[![Docker](https://img.shields.io/badge/Docker-amd64%20%7C%20arm64-2496ED.svg)](docs/docker.md)
[![Rust: 1.80+](https://img.shields.io/badge/Rust-1.80%2B-orange.svg)](Cargo.toml)
[![Wiki](https://img.shields.io/badge/Documentaci%C3%B3n-Wiki-blueviolet.svg)](wiki/Home.md)
[![Idioma](https://img.shields.io/badge/Idioma-Espa%C3%B1ol%20(ES--ES)-red)](README.md)

<br/>

[![Descargar para Windows (64 bits)](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20Descargar%20para%20Windows%20(x64)-Paquete%20.ZIP%20listo%20para%20usar-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/caraveliko/Videodrome/releases/latest/download/Videodrome-Server-Windows-x64.zip)
&nbsp;
[![Todas las descargas](https://img.shields.io/badge/Otras%20descargas-EXE%20%7C%20Linux%20%7C%20ARM64-2ea44f?style=for-the-badge)](https://github.com/caraveliko/Videodrome/releases/latest)

<br/>

[⬇️ Descargar](#descarga) • [🖥️ Interfaz Web](#interfaz-web) • [⚡ Características](#caracteristicas) • [🚀 Inicio Rápido](#inicio-rapido) • [🌐 Puertos](#puertos-y-red) • [🏗️ Arquitectura](#arquitectura) • [📖 Wiki Oficial](wiki/Home.md) • [🛠️ Soporte](#reportar-un-error)

</div>

---

**Videodrome** traslada la herencia de eMule a la era moderna: un único binario ligero y asíncrono (`mule-daemon`) construido en **Rust** con **Tokio** y **Axum** que unifica **eD2K**, **Kademlia DHT** y enlaces **`magnet:`** en un solo motor sin bloqueos, con apenas **~45 MB de RAM** en reposo. Funciona igual de bien en un PC con **Windows 10/11** (con icono en la bandeja del sistema) que en modo servidor 24/7 en **Linux, NAS o Raspberry Pi**.

<table>
  <tr>
    <td width="25%" align="center" valign="top">
      <br/>
      <strong>⚡ Ultra ligero</strong><br/>
      <sub>~45 MB de RAM en reposo. Sin Java, sin Node.js ni bloqueos de interfaz.</sub>
      <br/><br/>
    </td>
    <td width="25%" align="center" valign="top">
      <br/>
      <strong>🇪🇸 Motor <code>es-ES</code> nativo</strong><br/>
      <sub>Distingue Castellano de Latino, cruza títulos y corrige acentos/eñes rotos.</sub>
      <br/><br/>
    </td>
    <td width="25%" align="center" valign="top">
      <br/>
      <strong>🛡️ Seguridad y Solo Vídeo</strong><br/>
      <sub>Cifrado <code>PC26</code>, aislamiento anti-SSRF y bloqueo automático de no-vídeo.</sub>
      <br/><br/>
    </td>
    <td width="25%" align="center" valign="top">
      <br/>
      <strong>🌐 WebUI + Bandeja</strong><br/>
      <sub>Panel reactivo en <code>http://127.0.0.1:4660</code> listo al instante.</sub>
      <br/><br/>
    </td>
  </tr>
</table>

> [!TIP]
> **Listo en segundos:** Arranca el programa y abre **`http://127.0.0.1:4660`** en tu navegador para gestionar descargas, gráficas de tráfico en vivo, filmoteca y notificaciones sin instalar servidores externos.

> [!NOTE]
> **Neutralidad tecnológica:** Videodrome es un motor de transporte descentralizado; **no incluye, no aloja ni indexa** archivos multimedia, enlaces ni listas de servidores de terceros. El uso final es responsabilidad exclusiva del usuario.

### 🔄 De eMule clásico (2002) a Videodrome

| Aspecto | eMule clásico (2002) | Videodrome |
| :--- | :--- | :--- |
| **Motor** | C++ / MFC 32 bits, propenso a bloqueos de interfaz | **Rust asíncrono 64 bits** (`Tokio` + `Axum`, ~45 MB RAM) |
| **Interfaz** | Ventana local acoplada a Windows | **Panel Web moderno en tiempo real** + bandeja de Windows |
| **Redes** | eD2K + Kad clásico | **eD2K + Kad endurecido + `magnet:` + transporte cifrado `PC26`** |
| **Biblioteca** | Lista plana de descargas | **Filmoteca 3D**, organización Plex/Jellyfin y subtítulos `.es.srt` |
| **Despliegue** | PC de escritorio Windows | **Windows 10/11**, **Linux**, **Docker** y **Raspberry Pi (`aarch64`)** |

---

<a id="interfaz-web"></a>
## 🖥️ Interfaz Web integrada

Controla toda tu actividad desde cualquier navegador o móvil en **`http://127.0.0.1:4660`**, sin dependencias externas:

<div align="center">
  <img src="docs/screenshots/filmoteca-cartelera.png" alt="Filmoteca y cartelera multimedia de Videodrome" width="92%"/>
  <p><em><strong>Filmoteca integrada:</strong> cartelera multimedia con seguimiento en vivo de descargas eD2K/Torrent, perfiles de calidad y filtros instantáneos.</em></p>
</div>

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/descargas-cinema.png" alt="Cola de descargas eD2K y Torrent" width="100%"/>
      <br/>
      <strong>Cola de descargas híbrida (eD2K + Torrent)</strong><br/>
      <sub>Mapa continuo de partes, prioridades, fuentes y telemetría de ancho de banda en tiempo real.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/red-p2p-silk.png" alt="Red P2P: Servidores eD2K y Kademlia DHT" width="100%"/>
      <br/>
      <strong>Red P2P unificada (eD2K + Kad DHT)</strong><br/>
      <sub>Conexión HighID con soporte PC26-AEAD, estado de servidores y tabla de enrutamiento Kademlia.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/compartidos-emerald.png" alt="Biblioteca compartida y subidas activas" width="100%"/>
      <br/>
      <strong>Compartidos y control de subida (USS)</strong><br/>
      <sub>KPIs de ratio global, tráfico histórico, prioridad por archivo y envíos activos en vivo.</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/opciones-midnight.png" alt="Opciones, almacenamiento y guardián NFS/NAS" width="100%"/>
      <br/>
      <strong>Opciones y guardián NFS / NAS</strong><br/>
      <sub>Configuración de almacenamiento, detección de montajes de red, límites USS y automatización.</sub>
    </td>
  </tr>
</table>

- **Cartelera con tarjetas 3D Flip**: pasa el cursor sobre una carátula para ver su sinopsis en español, puntuación, géneros, botones directos (`Ficha`, `Fuentes`, `Carpeta`, `Eliminar`) y descarga selectiva por temporadas en series.
- **Pipeline visual en 4 etapas**: observa en vivo cuando una descarga al 100 % pasa por `1. Verificar` → `2. Reconstruir` → `3. Copiar` → `4. Organizar`.
- **Perfiles por modo de uso y escáner de red**: adapta los ajustes a **Descarga Directa**, **Kodi / Local**, **Plex / Jellyfin** o **Servidor 24/7 / NAS**, con prueba automática de hardware y latencia.
- **Telemetría SVG y alertas en vivo**: gráficas de tráfico de hasta 10 minutos por protocolo y campana de notificaciones sin recargar la página.

---

<a id="caracteristicas"></a>
## ⚡ Qué hace diferente a Videodrome

### 1. Redes eD2K/Kad y `magnet:` en un solo motor (`PC26`)
- **Compatibilidad clásica + moderna**: descarga y comparte con clientes eMule (`0.72a` / `aMule`) y admite enlaces `magnet:?` en enjambres Torrent (pausando al completar, sin *seeding*).
- **Cifrado y rendimiento de nueva generación**: incorpora el perfil **[Videodrome 2026 (`PC26`)](docs/ed2k/decisions/0005-negociacion-pares-2026.md)** con cifrado autenticado y transporte **QUIC**.
- **Conectividad sin complicaciones**: apertura automática de puertos (`UPnP IGD → PCP → NAT-PMP`), soporte IPv6 y defensa **LowID Buddy** en Kad DHT.

<details>
<summary>🔍 Ver detalles técnicos de red y protocolo PC26</summary>

- **Criptografía**: intercambio efímero `X25519` e híbrido post-cuántico `X25519 + ML-KEM-768` (FIPS 203), `ChaCha20-Poly1305`, identidad `Ed25519` (SUI v3), compresión `Zstd` acotada, verificación Merkle `BLAKE3/SHA-256`, *pipelining* adaptativo por BDP y control `LEDBAT++` pasivo.
- **Dual-Stack y NAT**: *pinholes* IPv6, Happy Eyeballs v2 (RFC 8305) y perforación simultánea UDP (`PCHP`).
- **Kad DHT endurecido**: cliente **LowID Buddy** (`0x51`, enlace TCP con ofuscación RC4 opcional, latidos y callbacks), límites anti-Sybil por IP y subred `/24`, revalidación LRU y publicación por lotes.
- **Torrent acotado**: `uTP` (BEP 29), Dual-Stack IPv6, *fastresume* y rechazo estricto de archivos `.torrent`.

</details>

### 2. Filmoteca propia, Plex/Jellyfin y guardián NAS
- **Modo Simple o Media Center**: descarga directa sin tocar nombres, u organización automática con enlaces duros (`hard_link`) sin duplicar espacio para **Plex**, **Jellyfin / Emby** y **Kodi / Infuse**.
- **Mejora progresiva de calidades**: si aparece una versión de mayor resolución o mejor códec de un título de tu catálogo, la actualiza de forma transparente.
- **Guardián de montajes NFS / NAS**: comprueba `/proc/mounts`, `/etc/fstab` y el puerto `2049` antes de mover archivos para no llenar por error el disco local o la tarjeta SD si el NAS se desconecta.
- **Subtítulos sincronizados al milisegundo**: integración nativa con OpenSubtitles (VLSub) por huella de 64 bits y normalización automática a UTF-8 (`.es.srt`).

### 3. Motor Lingüístico Nativo para Español de España (`es-ES`)
Diseñado desde cero para el ecosistema hispano de eMule y P2P:
- **Castellano real**: distingue `Castellano (es-ES)` de `Latino (es-LA)` y `VOSE`, descartando falsos positivos.
- **Cruce bilingüe y numeración española**: relaciona automáticamente títulos originales con su título en España (*Die Hard* ↔ *Jungla de cristal*) y entiende formatos como `1x01`, `Temp. 1`, `Cap. 101` o `S01E01`.
- **Reparación de caracteres (`fix_mojibake`)**: corrige al vuelo eñes (`ñ`), tildes y signos (`¿`, `¡`) rotos entre clientes antiguos `ISO-8859-1` y `UTF-8`.

| Escenario real en redes P2P | Herramienta anglosajona (`*Arr` estándar) | Motor `es-ES` de Videodrome |
| :--- | :--- | :--- |
| `La.Jungla.de.Cristal.(1988).[1080p.Castellano.AC3].mkv` | ❌ No lo asocia con *Die Hard (1988)* | ✅ Cruza título `EN ↔ ES-ES` y prioriza `Castellano` |
| Episodio eD2K `Serie - 2x05 - Capitulo [ESP].mkv` | ❌ Suele exigir formato estricto `S02E05` | ✅ Reconoce `2x05`, `Cap. 205`, `T2` y `S02E05` |
| Lanzamiento `[Latino]` al buscar en Castellano | ⚠️ Lo descarga como `Spanish` genérico | ✅ Distingue `es-ES` (Castellano) de `es-LA` (Latino) |
| Caracteres rotos `El.SeÃ±or.de.los.Anillos.mkv` o `.srt` ANSI | ⚠️ Nombres o subtítulos con símbolos rotos | ✅ Reparación `fix_mojibake` y normalización `UTF-8` |

### 4. Política estricta «Solo Vídeo» (`ADR 0006`)
Videodrome aplica de forma fija en compilación la **[Política de Contenido «Solo Vídeo»](docs/ed2k/decisions/0006-politica-contenido-solo-video.md)**: bloquea ejecutables, archivos comprimidos o dobles extensiones (`pelicula.exe.mkv`) tanto por nombre como inspeccionando en memoria la cabecera real del contenedor de vídeo al verificar la parte 0.

### 5. Notificaciones, autoactualización y seguridad sin concesiones
- **Notificaciones multicanal**: historial filtrable y alertas *Push* para **Telegram, Discord, Gotify, ntfy, Pushover y Webhook**, con horarios silenciosos.
- **Actualización segura con *rollback* `O(1)`**: comprobación oficial y subida local autenticada con respaldo `.old` para revertir en un clic si algo falla.
- **Control por IA (`mule-mcp` + `mule-assistant`)**: servidor MCP con **98 herramientas** por perfiles de riesgo (`read`, `safe`, `full`) y asistente local compatible con Ollama / `llama.cpp`.
- **Blindaje de red**: aislamiento *loopback* anti-SSRF, filtrado dinámico `ipfilter.dat`, cuotas por subred (`/24` y `/48`) e interruptor de corte atómico (*kill switch*).

---

<a id="inicio-rapido"></a>
## 🚀 Inicio Rápido

<a id="descarga"></a>
### <img src="docs/assets/icons/windows.svg" width="20" height="20" align="absmiddle" alt="Windows"/> Descarga directa para Windows (Listo para usar)

Si solo quieres usar **Videodrome** en tu ordenador, **no necesitas saber usar GitHub ni compilar código**. Descarga directamente la versión lista para funcionar:

| Opción | Descarga directa | Qué incluye |
| :--- | :--- | :--- |
| **Paquete completo Windows (Recomendado)** | [⬇️ **Videodrome-Server-Windows-x64.zip**](https://github.com/caraveliko/Videodrome/releases/latest/download/Videodrome-Server-Windows-x64.zip) | Carpeta portable con `mule-daemon.exe`, scripts de arranque y verificación. |
| **Solo el ejecutable** | [⬇️ **mule-daemon.exe**](https://github.com/caraveliko/Videodrome/releases/latest/download/mule-daemon.exe) | Binario único para Windows 10 / 11 (64 bits). |
| **Linux / Raspberry Pi y otras versiones** | [📦 **Ver todas las descargas (Releases)**](https://github.com/caraveliko/Videodrome/releases/latest) | Paquetes `.tar.gz` para Linux `x64` / `arm64` y notas de versión. |

#### ¿Cómo arrancarlo en Windows en 3 pasos?
1. **Descarga y descomprime** `Videodrome-Server-Windows-x64.zip` en una carpeta de tu PC (por ejemplo, `C:\Videodrome`).
2. **Haz doble clic** en el archivo de inicio o en `mule-daemon.exe`.
3. **¡Listo!** Verás el icono de Videodrome en la bandeja del sistema (junto al reloj) y podrás abrir tu panel de control desde cualquier navegador en **`http://127.0.0.1:4660`**.

> [!IMPORTANT]
> **Aviso de Windows SmartScreen:** Al ser software libre sin firma digital comercial, Windows puede mostrar el mensaje *«Windows protegió su PC»* la primera vez que lo abras. Pulsa en **Más información** → **Ejecutar de todas formas**.

---

<a id="docker"></a>
### <img src="docs/assets/icons/docker.svg" width="20" height="20" align="absmiddle" alt="Docker"/> Despliegue con Docker (NAS, servidores y Raspberry Pi)

Videodrome incluye soporte oficial multi-arquitectura (`linux/amd64` y `linux/arm64`) basado en `debian:bookworm-slim` con `HEALTHCHECK` en `/health` y soporte `PUID`/`PGID`:

```bash
git clone https://github.com/caraveliko/Videodrome.git
cd Videodrome
docker compose up -d --build
```

También puedes usar la imagen precompilada de GitHub Container Registry (`ghcr.io/caraveliko/videodrome:latest`) descomentando `image:` en [`docker-compose.yml`](docker-compose.yml). Consulta [`docs/docker.md`](docs/docker.md) para volúmenes *hardlink* (`/config` y `/data`), modo `host` (UPnP) o VPN con Gluetun.

---

<details>
<summary><strong>🛠️ Para desarrolladores: compilar desde el código fuente y empaquetar</strong></summary>

### Requisitos previos (compilación nativa)
- **Rust** (`stable`, 1.80 o superior con `cargo`).
- Compilador C/C++ del sistema (MSVC en Windows, GCC o Clang en Linux).

### Compilación nativa con Cargo (Universal)

```bash
# 1. Clonar el repositorio
git clone https://github.com/caraveliko/Videodrome.git
cd Videodrome

# 2. Compilar el daemon principal en modo Release
cargo build --release -p mule-daemon

# (Opcional) Compilar daemon, CLI, servidor MCP y asistente local:
cargo build --release --bin mule-daemon --bin mule-cli --bin mule-mcp --bin mule-assistant
```

Ejecutar el binario generado:

- <img src="docs/assets/icons/linux.svg" width="17" height="17" align="absmiddle" alt="Linux"/> **En Linux / Raspberry Pi (`x86_64` / `aarch64`):**
  ```bash
  ./target/release/mule-daemon
  ```
- <img src="docs/assets/icons/windows.svg" width="16" height="16" align="absmiddle" alt="Windows"/> **En Windows (CMD o PowerShell):**
  ```powershell
  .\target\release\mule-daemon.exe
  ```

### <img src="docs/assets/icons/linux.svg" width="20" height="20" align="absmiddle" alt="Linux"/> Actualización y despliegue en Linux / Raspberry Pi (`systemd`)

```bash
# Compilar y actualizar el demonio local en 127.0.0.1
./scripts/update_linux.sh --local

# Compilación cruzada aarch64 y despliegue en Raspberry Pi (o con --ssh)
./scripts/update_linux.sh --rpi

# Consultar estado, comprobar lanzamientos o revertir al binario anterior vía CLI
./target/release/mule-cli update status
./target/release/mule-cli update rollback
```

### <img src="docs/assets/icons/windows.svg" width="18" height="18" align="absmiddle" alt="Windows"/> Empaquetado para distribución en Windows (Opcional)

```powershell
powershell -NoProfile -ExecutionPolicy RemoteSigned -File scripts\build_windows_server.ps1
```

</details>

---

<a id="puertos-y-red"></a>
## 🌐 Configuración de red y puertos

| Puerto por defecto | Protocolo | Servicio | Función |
| :---: | :---: | :--- | :--- |
| **`4660`** | TCP | WebUI & JSON-RPC | Panel de control web en navegador y APIs de control local. |
| **`39735`** | TCP | Transferencias eD2K | Conexión con clientes eDonkey/eMule para descarga y subida. |
| **`39737`** | UDP | Kademlia (Kad DHT) | Búsqueda descentralizada de fuentes y enrutamiento global. |
| **`6881`** | TCP / UDP | Transferencias Torrent | Tráfico del enjambre Torrent y negociación de piezas. |

*(Todos los puertos son configurables en caliente o mediante variables de entorno).*

---

<a id="arquitectura"></a>
## 🏗️ Arquitectura del Workspace

El proyecto está estructurado en **12 crates modulares** en Rust con separación estricta entre red, protocolo, seguridad y dominio:

```mermaid
flowchart LR
    U["WebUI (:4660) / Tray / CLI"] --> D["mule-daemon (Tokio + Axum)"]
    AI["Agentes IA (mule-mcp / mule-assistant)"] --> D
    P2P["Redes eD2K / Kad / Magnet"] --> POL["mule-network-policy (Anti-SSRF + Solo Vídeo)"]
    POL --> D
    D --> CORE["mule-core (SQLite + Disperso + Filmoteca)"]
    D --> TOR["mule-torrent (Magnet sin seeding)"]
    D --> PROTO["mule-protocol / mule-crypto (PC26 + MD4/AICH)"]
    CORE --> OUT["Plex / Jellyfin / Kodi + Notificaciones"]
```

<details>
<summary><strong>📦 Ver inventario completo de los 12 crates</strong></summary>

| Crate | Rol principal |
| :--- | :--- |
| **`crates/mule-daemon`** | Servidor principal Tokio/Axum, WebUI embebida, APIs RPC/WebSocket, servicios P2P/multimedia/notificaciones, actualizador y bandeja de Windows (`src/tray.rs`). |
| **`crates/mule-protocol`** | Códecs de cable acotados eD2K/Kad y capa `PC26` (Zstd, etiquetas TLV, marcadores de ofuscación) basados en eMule 0.72a. |
| **`crates/mule-core`** | Dominio de negocio, gestor de descargas con *staging* en RAM, persistencia SQLite WAL, tabla Kademlia y motor de almacenamiento disperso. |
| **`crates/mule-torrent`** | Motor BitTorrent acotado exclusivamente a enlaces `magnet:` sin *seeding* (`librqbit`), política «Solo Vídeo», *fastresume* y filtrado IP unificado. |
| **`crates/mule-crypto`** | Primitivas criptográficas: MD4, AICH, RSA-384, `Ed25519`, `X25519`, `ML-KEM-768`, `ChaCha20-Poly1305` y árboles Merkle `BLAKE3/SHA-256`. |
| **`crates/mule-network-policy`** | Canalización anti-SSRF, aislamiento loopback por defecto, presupuestos de red, *kill switch* y fuente única de la política «Solo Vídeo». |
| **`crates/mule-filter`** | Filtrado de rangos IP maliciosos (`ipfilter.dat`), limitación de caudal y seudonimización. |
| **`crates/mule-format`** | Decodificación y serialización acotada de formatos clásicos (`.met`, `.dat`, enlaces eD2K). |
| **`crates/mule-mcp`** | Servidor MCP con 98 herramientas gobernadas por perfiles (`read`, `safe`, `full`) para asistentes y agentes de IA. |
| **`crates/mule-assistant`** | Orquestador LLM local en loopback (Ollama/`llama.cpp`, REPL y servidor WebSocket) sobre las herramientas MCP. |
| **`crates/mule-cli`** | CLI de control (`inspect-link`, `hash`, `make-link`, `inspect-part-met`, `inspect-known-met`, `import-amule` y `update`). |
| **`crates/mule-test-support`** | Utilidades y *fixtures* compartidos exclusivamente en pruebas de integración entre crates (100 % sin conexión). |

</details>

---

<a id="reportar-un-error"></a>
## 🛠️ Antes de reportar un error y colaboración

1. **Reproducción en la rama principal**: asegúrate de que el fallo persiste en la última versión publicada o en `master`.
2. **Registros de depuración**: arranca el daemon activando `tracing`:
   ```bash
   RUST_LOG=mule_daemon=debug,mule_protocol=debug,mule_core=debug ./target/release/mule-daemon
   ```
3. **Detalles del entorno**: indica tu sistema operativo (*Windows 11*, *Arch Linux*, *Raspberry Pi OS*), arquitectura (`x86_64` o `aarch64`) y subsistema afectado.
4. **Pruebas sin conexión (desarrolladores)**: consulta [`docs/INDEX.md`](docs/INDEX.md) y [`AGENTS.md`](AGENTS.md); toda aportación debe superar `python3 scripts/smart_test.py --mode smart`, `cargo test --workspace --all-features --lib --tests` y `clippy -D warnings`.

<details>
<summary>ℹ️ Nota de ingeniería (SDD / TDD asistido por IA)</summary>

Videodrome es un proyecto concebido, diseñado, dirigido y validado en entornos reales por su autor mediante **SDD** (*Spec-Driven Development*) y **TDD** (*Test-Driven Development*), usando agentes de IA bajo reglas estrictas ([`AGENTS.md`](AGENTS.md)) y registros de decisiones de arquitectura ([`docs/ed2k/decisions/`](docs/ed2k/decisions/)).

</details>

---

## 📄 Licencia y Atribución

Este proyecto se distribuye bajo la licencia **GPL-2.0-or-later**.
Consulta [`LICENSE`](LICENSE) y [`NOTICE`](NOTICE) para información sobre autoría original, licencias de terceros y referencias protocolarias.

Este proyecto utiliza metadatos públicos procedentes de [TMDB](https://www.themoviedb.org/), pero no está respaldado ni certificado por TMDB.

---

## ⚖️ Exención de Responsabilidad Legal

1. **Finalidad técnica y de preservación**: **Videodrome** es un proyecto de software libre con fines didácticos, de investigación y de preservación tecnológica de protocolos P2P históricos.
2. **Ausencia de índices de descarga**: El proyecto no aloja, no indexa ni distribuye archivos multimedia, enlaces `ed2k://`, enlaces `magnet:?`, rastreadores ni listas de servidores de terceros. La integración con servicios públicos de metadatos (como TMDB) se limita exclusivamente a información descriptiva para catalogar la biblioteca local del usuario.
3. **Responsabilidad exclusiva del usuario**: Corresponde al usuario asegurarse de que su utilización del software se ajusta a las leyes y regulaciones vigentes en su territorio.
4. **Garantía**: Conforme a la licencia GPL-2.0-or-later, este software se suministra «TAL CUAL», sin ninguna garantía explícita ni implícita.

---

<div align="center">
  <img src="docs/assets/mascot/max-renn-network.png" alt="Max Renn — Mascota oficial de Videodrome" width="76" align="absmiddle"/>
  &nbsp;
  <strong>Max Renn</strong>, mascota oficial de Videodrome
  &nbsp;—&nbsp;
  <a href="docs/assets/mascot/README.md">Ver paquete de <em>assets</em> de Max Renn</a>
</div>

<br/>

<div align="center">
  <sub>Si <strong>Videodrome</strong> te resulta útil, considera darle una ⭐ en GitHub para apoyar el proyecto.</sub>
</div>
