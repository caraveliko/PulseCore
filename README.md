<div align="center">

<img src="docs/assets/pulse-core-logo.svg" alt="Pulse Core logo" width="260"/>

# Pulse Core

**Reinvención moderna y asíncrona en Rust de las redes eMule (eD2K + Kad DHT) y Torrent, con protocolo PC26, automatización multimedia nativa, centro de notificaciones e interfaz web integrada.**

[![Licencia: GPL-2.0-or-later](https://img.shields.io/badge/Licencia-GPL--2.0--or--later-blue.svg)](LICENSE)
[![Última versión](https://img.shields.io/github/v/release/caraveliko/PulseCore?label=%C3%9Altima%20versi%C3%B3n&color=success)](https://github.com/caraveliko/PulseCore/releases/latest)
[![Plataforma](https://img.shields.io/badge/Plataforma-Windows%20%7C%20Linux%20%7C%20aarch64-lightgrey)](#descarga)
[![Docker](https://img.shields.io/badge/Docker-amd64%20%7C%20arm64-2496ED.svg)](docs/docker.md)
[![Rust: 1.80+](https://img.shields.io/badge/Rust-1.80%2B-orange.svg)](Cargo.toml)
[![Wiki](https://img.shields.io/badge/Documentaci%C3%B3n-Wiki-blueviolet.svg)](wiki/Home.md)
[![Idioma](https://img.shields.io/badge/Idioma-Espa%C3%B1ol%20(ES--ES)-red)](README.md)

<br/>

[![Descargar para Windows (64 bits)](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20Descargar%20para%20Windows%20(x64)-Paquete%20.ZIP%20listo%20para%20usar-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/caraveliko/PulseCore/releases/latest/download/PulseCore-Server-Windows-x64.zip)
&nbsp;
[![Todas las descargas](https://img.shields.io/badge/Otras%20descargas-EXE%20%7C%20Linux%20%7C%20ARM64-2ea44f?style=for-the-badge)](https://github.com/caraveliko/PulseCore/releases/latest)

<br/>

[⬇️ Descargar](#descarga) • [📖 Wiki Oficial](wiki/Home.md) • [Características](#caracteristicas) • [Interfaz Web](#interfaz-web) • [Puertos y Red](#puertos-y-red) • [Arquitectura](#arquitectura) • [Docker](#docker) • [Inicio Rápido](#inicio-rapido) • [Reportar un error](#reportar-un-error)

</div>

---

> [![Aviso Importante](https://img.shields.io/badge/AVISO-IMPORTANTE-8a2be2.svg)](README.md)
>
> **Ingeniería dirigida por humano, asistida por IA:** Pulse Core es un proyecto concebido, diseñado, dirigido y validado en entornos reales por su autor, desarrollado mediante **SDD** (*Spec-Driven Development*) y **TDD** (*Test-Driven Development*) a partir de sus propias especificaciones, utilizando agentes de IA como herramienta de programación asistida bajo reglas estrictas ([`AGENTS.md`](AGENTS.md)) y registros de decisiones de arquitectura ([`docs/ed2k/decisions/`](docs/ed2k/decisions/)). Ningún cambio entra sin pasar revisión, pruebas reales en hardware y validación automatizada (`smart_test.py` + `clippy -D warnings`).

El cliente original de eMule nació en 2002 sobre C++ y MFC para Windows de 32 bits, sufriendo los bloqueos de interfaz y las fugas de memoria típicas de la época. **Pulse Core** traslada toda esa herencia a la era moderna: un único binario ligero y asíncrono (`mule-daemon`) basado en **Tokio** y **Axum** que unifica los protocolos **eD2K**, la red DHT **Kademlia de 128 bits** y enjambres **Torrent** en un mismo bucle de eventos sin bloqueo.

Está especialmente diseñado para **servidores domésticos, microservidores, NAS (Synology, QNAP, TrueNAS, Unraid) y Raspberry Pi**: opera de manera 100 % *headless* (sin necesidad de monitor ni interfaz gráfica instalada en el sistema) con un consumo mínimo de apenas ~45 MB de RAM en reposo, administrable de forma remota y segura a través de su panel web embebido. En equipos de sobremesa con Windows 10/11, se integra de forma transparente en la bandeja del sistema.

> [![Advertencia](https://img.shields.io/badge/ADVERTENCIA-DESARROLLO%20ACTIVO-orange.svg)](README.md)
>
> **Estado actual del proyecto (`v0.4.10`):** El núcleo operativo y la infraestructura de servidor están completos y probados: identificación eD2K (MD4 + AICH + SUI V2/V3), perfil de transporte moderno `PC26` (`X25519 + ML-KEM-768`, `ChaCha20-Poly1305` y `QUIC`), endurecimiento de Kad DHT para WAN (defensa anti-Sybil y cliente *LowID Buddy*), política fija «Solo Vídeo», motor heurístico y lingüístico nativo para **español de España (`es-ES`)** con traducción automática de sinopsis y episodios, soporte `magnet:` simplificado sin *seeding* (tras retirar el antiguo motor híbrido), centro de notificaciones multicanal, autoactualizador con *rollback* `O(1)`, guardián de montajes NFS/NAS, interfaz web responsiva y táctil con iconos SVG unificados, pipeline de finalización en 4 etapas y telemetría de ancho de banda en tiempo real.
>
> **Entornos validados:** Probado con éxito en estaciones de trabajo AMD Ryzen / Intel Core bajo Windows 10/11 x64, Linux x86_64 (Arch, Debian, Ubuntu) y procesadores ARM64 (Raspberry Pi 4 y 5 bajo Raspberry Pi OS, con consumos inferiores a ~45 MB de RAM en reposo).

> [![Consejo](https://img.shields.io/badge/CONSEJO-ACCESO%20R%C3%81PIDO-brightgreen.svg)](README.md)
>
> **Panel Web instantáneo sin dependencias:** No necesitas Node.js ni servidores HTTP externos para controlar Pulse Core de forma nativa (y si prefieres contenedores, también cuentas con soporte oficial para Docker). Inicia el daemon y abre de inmediato en tu navegador **`http://127.0.0.1:4660`** para supervisar transferencias y gráficas de tráfico mediante WebSockets, añadir enlaces `ed2k://` o `magnet:?` al vuelo, recibir alertas y gestionar el catálogo multimedia sin latencia.
>
> Para colaborar o inspeccionar las decisiones de diseño, consulta [`docs/INDEX.md`](docs/INDEX.md) y [`AGENTS.md`](AGENTS.md). Recuerda que cualquier aportación debe superar la validación inteligente (`python3 scripts/smart_test.py --mode smart`), la suite completa (`cargo test --workspace --all-features --lib --tests`) y `clippy` sin advertencias.

> [![Nota](https://img.shields.io/badge/NOTA-EXENCI%C3%93N%20LEGAL-blue.svg)](README.md)
>
> **Neutralidad tecnológica absoluta:** Pulse Core **no incluye, no aloja, no indexa ni proporciona acceso a ningún archivo, película, serie o material con derechos de autor**. No suministra listas de servidores de terceros ni rastreadores preconfigurados. Es un motor de transporte de datos agnóstico y descentralizado; el uso y la legalidad del material descargado son responsabilidad exclusiva del usuario final.

---

<a id="interfaz-web"></a>
## 🖥️ Interfaz Web integrada

El servicio incorpora un panel de control web reactivo y moderno servido directamente en el puerto `4660`, sin dependencias externas:

<div align="center">
  <img src="docs/screenshots/filmoteca-cartelera.png" alt="Filmoteca y cartelera multimedia de Pulse Core" width="92%"/>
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

Además de la gestión de descargas, búsquedas, servidores eD2K, red Kad y biblioteca Cine & Series, la WebUI integra:
- **Cartelera con tarjetas 3D Flip estilo Trakt.tv**: al situar el cursor sobre una carátula realiza un zoom previo suave y se voltea en 3D mostrando la sinopsis en español, puntuación, géneros y botones directos (`Ficha`, `Fuentes`, `Carpeta`, `Eliminar`), además de soporte de **descarga selectiva por temporadas** en series.
- **Pipeline visual de finalización en 4 etapas**: en la cola de descargas muestra en vivo si un archivo al 100 % está en `1. Verificar` (hashes MD4/eD2K), `2. Reconstruir` (contenedor `.part`), `3. Copiar` (porcentaje real hacia destino/NAS) o `4. Organizar` (Filmoteca y Compartidos).
- **Opciones dinámicas por Modo de Uso y escáner inteligente de red**: adapta la configuración a tu perfil (**Descarga Directa**, **Kodi / Local**, **Servidor Plex / Jellyfin** o **Servidor 24/7 / NAS + Arr**) e incluye un escáner de hardware y latencia con 4 perfiles de velocidad a medida.
- **Monitor interactivo de ancho de banda y tráfico P2P**: gráfica SVG de hasta 10 minutos con ventanas configurables, picos, medias y desglose por protocolo (`eD2K/Kad` y `Torrent`).
- **Centro de notificaciones en tiempo real**: campana animada con contador de no leídos, *toasts* no intrusivos, filtros por severidad y configuración directa de canales externos.
- **Estado de montajes NFS/NAS y autoactualización configurable**: diagnóstico del almacenamiento de red, modo de actualización manual o desatendida (cada 6 h con verificación Ed25519) y modal *Drag & Drop* con *rollback* `O(1)`.

---

<a id="caracteristicas"></a>
## ⚡ Qué hace diferente a Pulse Core

### 1. Redes eD2K/Kad y descarga `magnet:` en un solo motor asíncrono (`PC26`)
Unifica en un único binario dos flujos P2P independientes: descarga y compartición completa con clientes clásicos de eMule (`0.72a` / `aMule`, con almacenamiento disperso validado mediante sumas MD4 y árboles AICH), y descarga de enlaces **`magnet:?`** en enjambres **Torrent** (`uTP` BEP 29, Dual-Stack IPv6 y `fastresume`, rechazando archivos `.torrent` y pausando al completar sin *seeding*). Sobre la pila eD2K clásica retrocompatible incorpora además el perfil moderno **[Pulse Core 2026 (`PC26`)](docs/ed2k/decisions/0005-negociacion-pares-2026.md)**:
- **Transporte cifrado `PC26-AEAD` y post-cuántico**: intercambio efímero `X25519` e híbrido `X25519 + ML-KEM-768` (FIPS 203) con `ChaCha20-Poly1305`, identidad `Ed25519` (SUI v3), compresión `Zstd` acotada, verificación Merkle `BLAKE3/SHA-256`, transporte **QUIC** (RFC 9000), *pipelining* adaptativo por BDP y estimador `LEDBAT++` pasivo.
- **Conectividad NAT y Dual-Stack**: cascada automática de apertura de puertos (`UPnP IGD → PCP → NAT-PMP`), *pinholes* IPv6, conexión saliente con Happy Eyeballs v2 (RFC 8305) y perforación simultánea UDP (`PCHP`).
- **Kad DHT endurecido para WAN**: cliente completo **LowID Buddy** (`0x51`, enlace TCP con ofuscación RC4 opcional, latidos y callbacks), límites globales anti-Sybil por IP y subred `/24`, revalidación periódica LRU y publicación de palabras clave por lotes.

### 2. Organización multimedia propia y protección de montajes NAS / NFS
Pulse Core incorpora su propio motor de gestión de medios sin depender de programas de terceros ni servicios externos:
- **Modo Simple vs. Modo Media Center (Plex, Jellyfin/Emby y Kodi/Infuse)**: elige entre descarga directa sin renombrado ni reorganización (**Modo Simple**) u organización automática mediante enlaces duros (`hard_link`) sin duplicar espacio, con nomenclatura nativa para **Jellyfin / Emby** (`[tmdbid-...]`), **Plex** (`{tmdb-...}`) y **Kodi / Infuse**, generación opcional de metadatos (`movie.nfo`, `tvshow.nfo`, `poster.jpg`, `fanart.jpg`) y notificación automática de escaneo al servidor multimedia.
- **Actualización y mejora progresiva de calidades**: supervisa activamente el catálogo de medios local. Cuando detecta una versión con mayor resolución, mejor códec o calidad superior para una película o serie ya descargada, la captura automáticamente, la descarga y actualiza la biblioteca sustituyendo el enlace de forma transparente.
- **Guardián de montajes NFS / NAS (`nfs_mount`)**: inspecciona `/proc/mounts`, `/etc/fstab` y la disponibilidad TCP en el puerto `2049` antes de crear directorios o transferir archivos, evitando saturar accidentalmente la tarjeta SD o el disco local si el NAS se encuentra desmontado.
- **Sincronización de subtítulos y puntuación inteligente**: cliente REST integrado con OpenSubtitles (VLSub) que calcula el hash exacto de 64 bits (`primeros 64 KB + últimos 64 KB + tamaño`) para descargar y normalizar a UTF-8 el subtítulo `.es.srt` sincronizado al milisegundo, junto con algoritmos propios de filtrado y descarte de falsos positivos.

### 3. Motor Lingüístico y Heurístico Nativo para Español de España (`es-ES`)
A diferencia de las herramientas de automatización pensadas únicamente para el ecosistema anglosajón, Pulse Core integra en `mule-daemon::services::scorer` y `media_metadata` un motor diseñado específicamente para las redes P2P y el catálogo audiovisual en **español de España**:
- **Distinción estricta `Castellano (es-ES)` vs. `Latino` vs. `VOSE`**: identifica etiquetas reales de nuestras redes (`Castellano`, `Castellano 5.1`, `ESP`, `ES-ES`, `Dual`, `[Spa]`) y penaliza o descarta doblajes `Latino` cuando el perfil activo es `1080p-es` / `2160p-es`.
- **Cruce bilingüe de títulos (`EN ↔ ES-ES`) y numeración española**: relaciona automáticamente el título original con la traducción oficial en España (p. ej. *Die Hard* ↔ *Jungla de cristal*, *Talk to Me* ↔ *Háblame*) y reconoce tanto la nomenclatura clásica española en eMule (`1x01`, `Temp. 1`, `Cap. 101`, `T1`) como el estándar internacional (`S01E01`).
- **Heurística de confianza de la escena P2P española**: prioriza lanzamientos verificados de grupos y *uploaders* reconocidos del entorno hispano (`Bryan_122`, `eth@n`, `yamil`, `Caloriana`, `HDO`, `Geot`, `krom`, `Wolfmax4K`, `NocturniaP2P`, `ExploradoresP2P`, `Hispashare`, etc.) descartando falsos positivos.
- **Metadatos, géneros y sinopsis 100 % en `es-ES`**: prioriza traducciones oficiales `es-ES` y clasificación por edades de España (`ES`), traduce automáticamente los géneros y aplica traducción de respaldo cuando un proveedor externo (como TVDB/Skyhook) solo devuelve sinopsis en inglés.
- **Reparación automática de caracteres (`fix_mojibake`) y subtítulos `.es.srt`**: corrige al vuelo eñes (`ñ`), tildes y signos (`¿`, `¡`) mal codificados entre clientes clásicos `ISO-8859-1 / Windows-1252` y `UTF-8`, tanto en nombres de archivo eD2K como en los subtítulos descargados por huella de 64 bits.

| Escenario real en redes P2P | Herramienta anglosajona (`*Arr` estándar) | Motor `es-ES` de Pulse Core |
| :--- | :--- | :--- |
| `La.Jungla.de.Cristal.(1988).[1080p.Castellano.AC3].mkv` | ❌ No lo asocia con *Die Hard (1988)* | ✅ Cruza título `EN ↔ ES-ES` y prioriza `Castellano` |
| Episodio eD2K `Serie - 2x05 - Capitulo [ESP].mkv` | ❌ Suele exigir formato estricto `S02E05` | ✅ Reconoce `2x05`, `Cap. 205`, `T2` y `S02E05` |
| Lanzamiento `[Latino]` al buscar en Castellano | ⚠️ Lo descarga como `Spanish` genérico | ✅ Distingue `es-ES` (Castellano) de `es-LA` (Latino) |
| Caracteres rotos `El.SeÃ±or.de.los.Anillos.mkv` o `.srt` ANSI | ⚠️ Nombres o subtítulos con símbolos rotos | ✅ Reparación `fix_mojibake` y normalización `UTF-8` |

### 4. Política estricta «Solo Vídeo» e inspección en vuelo (`ADR 0006`)
Pulse Core aplica de forma fija en compilación la **[Política de Contenido «Solo Vídeo»](docs/ed2k/decisions/0006-politica-contenido-solo-video.md)** centralizada en `mule_network_policy::content_policy`, sin opciones para desactivarla y con cuatro puertas defensivas:
- **Admisión y búsquedas**: bloqueo nominal de ejecutables, archivos comprimidos, imágenes de disco o dobles extensiones engañosas (`pelicula.exe.mkv`) en búsquedas eD2K/Kad/Torznab y al añadir enlaces.
- **Inspección binaria temprana en vuelo**: al completarse y verificarse por MD4 la parte 0, valida en memoria la cabecera real del contenedor de vídeo antes de consolidar la descarga.
- **Prefinalización, compartidos y `magnet:`**: exige cabeceras válidas al importar `.part.met`, compartir carpetas o admitir enlaces `magnet:` multifichero (seleccionando exclusivamente pistas de vídeo y sus subtítulos acompañantes).

### 5. Centro de notificaciones y alertas *Push* multicanal
Mantiene un registro histórico filtrable en SQLite con entregas en tiempo real hacia la WebUI (`event.notificationCreated`) y soporte nativo para canales externos protegidos contra SSRF (**Telegram, Discord, Gotify, ntfy, Pushover y Webhook genérico**), incluyendo horarios silenciosos configurables y redacción segura de credenciales.

### 6. Actualización en caliente con *Rollback* `O(1)`
Diseñado para mantenerse al día en servidores domésticos sin fricción:
- **Autoactualización y subida local autenticada**: comprobación oficial bajo `NetworkPolicyManager` y endpoint autenticado (`POST /api/system/upload-update`) con validación estricta de cabeceras `ELF64` (`x86_64` / `aarch64`) o `PE`.
- **Respaldo instantáneo `.old` e integración `systemd`**: guarda la versión previa mediante enlace duro en Unix para revertir con un clic desde la WebUI, `mule-cli update rollback` o `scripts/update_linux.sh`, liberando el bloqueo de directorio al reiniciar bajo `systemd`.

### 7. Control por Inteligencia Artificial (Servidor MCP + Asistente LLM local)
- **Servidor MCP (`mule-mcp`) con 98 herramientas**: expone todo el control del daemon mediante *Model Context Protocol* para asistentes como Antigravity, Claude Code o Gemini CLI, con clasificación por nivel de riesgo (`Read`, `Mutate`, `Destructive`) y filtrado estricto mediante perfiles `--tool-profile` (`read`, `safe`, `full`).
- **Orquestador LLM local (`mule-assistant`)**: permite interactuar en lenguaje natural contra modelos locales en loopback (Ollama o `llama.cpp` vía `/api/chat`), solicitando confirmación explícita ante acciones destructivas.

### 8. Seguridad de red sin concesiones
- **Aislamiento Loopback y Anti-SSRF**: ningún paquete malicioso ni redirección HTTP puede forzar al daemon a escanear tu red local o comunicarse con servicios internos protegidos.
- **Filtrado dinámico de IPs (`ipfilter.dat`) unificado**: descarte inmediato de rangos sospechosos compartido de forma atómica entre eD2K/Kad y el motor Torrent.
- **Cuotas pre-handshake e interruptor de corte atómico (*kill switch*)**: limitación simultánea por subred (`/24` en IPv4 y `/48` en IPv6) con tiempos de espera estrictos y cierre fulminante de todo el tráfico ante cualquier anomalía.

---

<a id="puertos-y-red"></a>
## 🌐 Configuración de red y puertos

Para despliegues domésticos, servidores dedicados o contenedores NAS, estos son los puertos estándar utilizados por el motor:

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

El proyecto está organizado en un workspace de Cargo modular de 12 crates, donde cada componente tiene una única responsabilidad bien definida:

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

---

<a id="inicio-rapido"></a>
## 🚀 Inicio Rápido

<a id="descarga"></a>
### <img src="docs/assets/icons/windows.svg" width="20" height="20" align="absmiddle" alt="Windows"/> Descarga directa para Windows (Listo para usar)

Si solo quieres usar **Pulse Core** en tu ordenador, **no necesitas saber usar GitHub ni compilar código**. Descarga directamente la versión lista para funcionar:

| Opción | Descarga directa | Qué incluye |
| :--- | :--- | :--- |
| **Paquete completo Windows (Recomendado)** | [⬇️ **PulseCore-Server-Windows-x64.zip**](https://github.com/caraveliko/PulseCore/releases/latest/download/PulseCore-Server-Windows-x64.zip) | Carpeta portable con `mule-daemon.exe`, scripts de arranque y verificación. |
| **Solo el ejecutable** | [⬇️ **mule-daemon.exe**](https://github.com/caraveliko/PulseCore/releases/latest/download/mule-daemon.exe) | Binario único para Windows 10 / 11 (64 bits). |
| **Linux / Raspberry Pi y otras versiones** | [📦 **Ver todas las descargas (Releases)**](https://github.com/caraveliko/PulseCore/releases/latest) | Paquetes `.tar.gz` para Linux `x64` / `arm64` y notas de versión. |

#### ¿Cómo arrancarlo en Windows en 3 pasos?
1. **Descarga y descomprime** `PulseCore-Server-Windows-x64.zip` en una carpeta de tu PC (por ejemplo, `C:\PulseCore`).
2. **Haz doble clic** en el archivo de inicio o en `mule-daemon.exe`.
   > **Nota sobre Windows SmartScreen:** Al ser software libre sin firma digital comercial, Windows puede mostrar el aviso *«Windows protegió su PC»*. Pulsa en **Más información** → **Ejecutar de todas formas**.
3. **¡Listo!** Verás el icono de Pulse Core en la bandeja del sistema (junto al reloj) y podrás abrir tu panel de control desde cualquier navegador en:
   > 🌐 **`http://127.0.0.1:4660`**

---

<a id="docker"></a>
### <img src="docs/assets/icons/docker.svg" width="20" height="20" align="absmiddle" alt="Docker"/> Despliegue con Docker (NAS, servidores y Raspberry Pi)

Pulse Core incluye soporte oficial para Docker (`linux/amd64` y `linux/arm64`) basado en `debian:bookworm-slim` con `tikv-jemallocator`, `HEALTHCHECK` integrado en `/health`, apagado ordenado por `SIGTERM` y ejecución no-root configurable mediante `PUID`/`PGID`.

```bash
# Clonar el repositorio y levantar el contenedor (compilación local multi-etapa)
git clone https://github.com/caraveliko/PulseCore.git
cd PulseCore
docker compose up -d --build
```

También puedes usar directamente la imagen multi-arquitectura publicada en GitHub Container Registry (`ghcr.io/caraveliko/pulsecore:latest`) descomentando `image:` en [`docker-compose.yml`](docker-compose.yml).

- **Volúmenes pensados para *hardlinks***: monta `/config` para persistencia (`mule.db`, `logs/`, `auth.token`) y un único volumen `/data` (`/data/downloads` y `/data/media/{Movies,Series}`) para que el organizador cree enlaces duros instantáneos sin duplicar espacio.
- **Guía completa**: consulta [`docs/docker.md`](docs/docker.md) para configurar `PUID`/`PGID`, modo `network_mode: host` (UPnP), enrutamiento VPN con Gluetun y uso de `mule-cli` dentro del contenedor.

---

<details>
<summary><strong>🛠️ Para desarrolladores: compilar desde el código fuente y empaquetar</strong></summary>

### Requisitos previos (compilación nativa)
- **Rust** (`stable`, 1.80 o superior con `cargo`).
- Compilador C/C++ del sistema (MSVC en Windows, GCC o Clang en Linux).

---

### Compilación nativa con Cargo (Universal)

Puedes compilar el servicio en cualquier sistema operativo directamente con el gestor de paquetes y compilador de Rust:

```bash
# 1. Clonar el repositorio
git clone https://github.com/caraveliko/PulseCore.git
cd PulseCore

# 2. Compilar el daemon principal en modo Release
cargo build --release -p mule-daemon

# (Opcional) Compilar daemon, CLI, servidor MCP y asistente local:
cargo build --release --bin mule-daemon --bin mule-cli --bin mule-mcp --bin mule-assistant
```

Una vez finalizada la compilación, ejecuta el binario generado:

- <img src="docs/assets/icons/linux.svg" width="17" height="17" align="absmiddle" alt="Linux"/> **En Linux / Raspberry Pi (`x86_64` / `aarch64`):**
  ```bash
  ./target/release/mule-daemon
  ```
- <img src="docs/assets/icons/windows.svg" width="16" height="16" align="absmiddle" alt="Windows"/> **En Windows (CMD o PowerShell):**
  ```powershell
  .\target\release\mule-daemon.exe
  ```

Una vez iniciado el servicio, accede a la interfaz desde cualquier navegador:
> 🌐 **`http://127.0.0.1:4660`**

---

### <img src="docs/assets/icons/linux.svg" width="20" height="20" align="absmiddle" alt="Linux"/> Actualización y despliegue en Linux / Raspberry Pi (`systemd`)

Para compilar, instalar o actualizar el servicio en un host Linux local o de forma cruzada hacia una Raspberry Pi (`aarch64`) con respaldo `.old`:

```bash
# Compilar y actualizar el demonio local en 127.0.0.1
./scripts/update_linux.sh --local

# Compilación cruzada aarch64 y despliegue en Raspberry Pi (o con --ssh)
./scripts/update_linux.sh --rpi

# Consultar estado, comprobar lanzamientos o revertir al binario anterior vía CLI
./target/release/mule-cli update status
./target/release/mule-cli update rollback
```

---

### <img src="docs/assets/icons/windows.svg" width="18" height="18" align="absmiddle" alt="Windows"/> Empaquetado para distribución en Windows (Opcional)

Si deseas empaquetar una versión completa comprimida en `.zip` con scripts `.bat` de arranque automático y manifiestos SBOM:
```powershell
powershell -NoProfile -ExecutionPolicy RemoteSigned -File scripts\build_windows_server.ps1
```

</details>

---

<a id="reportar-un-error"></a>
## 🛠️ Antes de reportar un error

Para resolver cualquier problema con la mayor rapidez posible, comprueba lo siguiente antes de abrir una incidencia (*issue*):

1. **Reproducción en la rama principal**: Asegúrate de que el fallo persista en la última versión de la rama `master`.
2. **Captura de registros detallados**: Arranca el daemon activando los registros de depuración de Tokio y `tracing`:
   ```bash
   RUST_LOG=mule_daemon=debug,mule_protocol=debug,mule_core=debug ./target/release/mule-daemon
   ```
3. **Detalles del entorno**: Especifica tu sistema operativo (p. ej. *Windows 11 23H2*, *Arch Linux* o *Raspberry Pi OS*), arquitectura de procesador (`x86_64` o `aarch64`), y el subsistema afectado (eD2K, Kad, Torrent, WebUI, Notificaciones o Catalogación multimedia).
4. **Pruebas sin conexión**: Comprueba el estado de las pruebas afectadas o la suite del protocolo en bucle cerrado:
   ```bash
   python3 scripts/smart_test.py --mode smart
   cargo test -p mule-protocol --all-features
   ```

---

## 📄 Licencia y Atribución

Este proyecto se distribuye bajo la licencia **GPL-2.0-or-later**.
Consulta los archivos [`LICENSE`](LICENSE) y [`NOTICE`](NOTICE) para información sobre autoría original, licencias de terceros y referencias protocolarias.

Este proyecto utiliza metadatos públicos procedentes de [TMDB](https://www.themoviedb.org/), pero no está respaldado ni certificado por TMDB.

---

## ⚖️ Exención de Responsabilidad Legal

1. **Finalidad técnica y de preservación**: **Pulse Core** es un proyecto de software libre con fines didácticos, de investigación y de preservación tecnológica de protocolos P2P históricos.
2. **Ausencia de índices de descarga**: El proyecto no aloja, no indexa ni distribuye archivos multimedia, enlaces `ed2k://`, enlaces `magnet:?`, rastreadores ni listas de servidores de terceros. La integración con servicios públicos de metadatos (como TMDB) se limita exclusivamente a información descriptiva (títulos, años, sinopsis y carátulas) para catalogar y organizar la biblioteca local del usuario.
3. **Responsabilidad exclusiva del usuario**: Corresponde al usuario asegurarse de que su utilización del software se ajusta a las leyes y regulaciones vigentes en su territorio en materia de telecomunicaciones y propiedad intelectual.
4. **Garantía**: Conforme a los términos de la licencia GPL-2.0-or-later, este software se suministra «TAL CUAL», sin ninguna garantía explícita ni implícita de rendimiento o adecuación a un fin particular.
