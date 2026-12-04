// Videodrome WebUI — Nicki Brand (guía local interactiva) y subpaneles de configuración del servidor.
// Extraído de web/index.html.

// === GUÍA LOCAL INTERACTIVA NICKI BRAND (DRAWER SIN CONEXIÓN A MODELOS IA) ===
let assistantTurnActive = false;
let currentAssistantMsgEl = null;

/**
 * Navega directamente desde Nicki Brand a cualquier vista, pestaña o subpestaña de Opciones.
 */
window.nickiGoTo = function(target, optSubTab) {
  if (target === 'media-library' || target === 'media-queue' || target === 'media-calendar') {
    if (typeof window.navigateShell === 'function') window.navigateShell(target);
    return;
  }
  const btn = document.querySelector(`.nav-btn[data-tab="${target}"]`);
  if (btn) btn.click();
  if (target === 'tab-settings' && optSubTab && typeof window.switchOptionsTab === 'function') {
    window.switchOptionsTab(optSubTab);
  }
};

const AST_CATEGORY_INTROS = {
  filmoteca: {
    icon: '📺',
    title: 'Filmoteca, Reproductor y Subtítulos',
    color: '#fb7185',
    desc: 'Organiza tu biblioteca estilo Plex/Jellyfin con <i>hardlinks</i>, reproduce al instante en el navegador y descarga subtítulos <code>.es.srt</code> sincronizados.',
    actions: [
      { icon: '🎬', title: 'Filmoteca y Plex', sub: 'Cartelera 3D y hardlinks', prompt: 'tutorial:filmoteca' },
      { icon: '🔀', title: 'Directo vs. Filmoteca', sub: 'Alternar modo de cola', prompt: 'tutorial:modos' },
      { icon: '▶️', title: 'Reproductor', sub: 'Streaming y FFmpeg', prompt: 'tutorial:player' },
      { icon: '💬', title: 'Subtítulos', sub: 'Huella 64-bit y ajuste', prompt: 'tutorial:subtitulos' }
    ]
  },
  descargas: {
    icon: '📥',
    title: 'Cola de Descargas y Buscador',
    color: '#4ade80',
    desc: 'Añade enlaces <code>ed2k://</code>, <code>magnet:</code> o archivos <code>.torrent</code>, reanima descargas sin fuentes y localiza contenido en segundos con <code>Ctrl+K</code>.',
    actions: [
      { icon: '📥', title: 'Cómo descargar', sub: 'eD2K, magnet y .torrent', prompt: 'tutorial:links' },
      { icon: '🐢', title: 'Descargas lentas', sub: 'Diagnóstico y fuentes', prompt: 'Descargas lentas o paradas' },
      { icon: '🔍', title: 'Buscador (Ctrl+K)', sub: 'Prowlarr, eD2K y Kad', prompt: 'tutorial:buscar' },
      { icon: '🧹', title: 'Limpiar historial', sub: 'Quitar completadas', prompt: 'Limpiar descargas completadas' }
    ]
  },
  red: {
    icon: '🌐',
    title: 'Red P2P (eD2K, Kad y Subida)',
    color: '#38bdf8',
    desc: 'Comprueba la salud del nodo en vivo, abre puertos para conseguir <b>HighID</b>, mantén Kademlia DHT conectado y regula la subida con USS.',
    actions: [
      { icon: '📊', title: 'Estado general', sub: 'Diagnóstico en vivo', prompt: '¿Cuál es el estado general del nodo y las transferencias?' },
      { icon: '🌐', title: 'Puertos / HighID', sub: 'Router y UPnP', prompt: 'tutorial:router' },
      { icon: '🕸️', title: 'Kademlia DHT', sub: 'Contactos y nodes.dat', prompt: 'tutorial:kad' },
      { icon: '📤', title: 'Subida y USS', sub: 'Latencia y créditos', prompt: 'tutorial:uss' }
    ]
  },
  sistema: {
    icon: '⚙️',
    title: 'Sistema, Seguridad e Integraciones',
    color: '#c084fc',
    desc: 'Protege tus discos con el filtro <b>Solo Vídeo</b> y Guardián NAS, configura alertas push, gestiona copias <code>.zip</code> o conecta asistentes vía MCP.',
    actions: [
      { icon: '🛡️', title: 'Solo Vídeo y NAS', sub: 'Filtro y discos de red', prompt: 'tutorial:solovideo' },
      { icon: '🔒', title: 'Privacidad e IPFilter', sub: 'Loopback y Kill Switch', prompt: 'tutorial:seguridad' },
      { icon: '🔔', title: 'Notificaciones', sub: 'Telegram, Discord, ntfy', prompt: 'tutorial:notificaciones' },
      { icon: '🤖', title: 'IA y MCP', sub: 'Integrar mule-mcp', prompt: 'tutorial:mcp' }
    ]
  }
};

function renderAssistantCategoryOverview(cat) {
  const container = document.getElementById('ast-messages');
  if (!container) return;
  const info = AST_CATEGORY_INTROS[cat] || AST_CATEGORY_INTROS.filmoteca;
  const tilesHtml = info.actions
    .map(a => `
      <button type="button" class="ast-action-tile" onclick="sendQuickPrompt('${a.prompt}')">
        <span class="ast-action-tile-ico">${a.icon}</span>
        <span>
          <div class="ast-action-tile-title">${a.title}</div>
          <div class="ast-action-tile-sub">${a.sub}</div>
        </span>
      </button>
    `)
    .join('');
  container.innerHTML = `
    <div class="ast-overview-card" style="--ast-accent: ${info.color};">
      <div class="ast-overview-head">
        <div class="ast-overview-badge">${info.icon}</div>
        <div class="ast-overview-title" style="color: ${info.color};">${info.title}</div>
      </div>
      <div class="ast-overview-desc">${info.desc}</div>
      <div class="ast-action-grid">
        ${tilesHtml}
      </div>
    </div>
  `;
  container.scrollTop = 0;
}

/**
 * Cambia la categoría activa en la guía local, filtra sus accesos y muestra su resumen específico.
 */
window.switchAssistantCategory = function(cat) {
  document.querySelectorAll('#ast-cat-bar .ast-cat-btn').forEach(btn => {
    btn.classList.toggle('active', btn.dataset.astCat === cat);
  });
  document.querySelectorAll('#ast-quick-prompts .ast-chip').forEach(chip => {
    chip.style.display = (!chip.dataset.cat || chip.dataset.cat === cat) ? '' : 'none';
  });
  renderAssistantCategoryOverview(cat);
};

function detectContextAssistantCategory() {
  const activeNav = document.querySelector('.sidebar-nav-btn.active');
  const shell = activeNav?.dataset?.shellNav || '';
  const tab = activeNav?.dataset?.tab || '';
  if (shell === 'media-queue') return 'descargas';
  if (tab === 'tab-servers' || tab === 'tab-shares') return 'red';
  if (tab === 'tab-settings' || tab === 'tab-logs') return 'sistema';
  return 'filmoteca';
}

window.toggleAssistantDrawer = function() {
  const drawer = document.getElementById('assistant-drawer');
  if (!drawer) return;
  const isVisible = drawer.style.display !== 'none';
  if (isVisible) {
    drawer.style.display = 'none';
  } else {
    switchAssistantCategory(detectContextAssistantCategory());
    drawer.style.display = 'flex';
  }
};

window.clearAssistantChat = function() {
  const activeCatBtn = document.querySelector('#ast-cat-bar .ast-cat-btn.active');
  const currentCat = activeCatBtn?.dataset?.astCat || detectContextAssistantCategory();
  renderAssistantCategoryOverview(currentCat);
};

function setAssistantChipsEnabled(enabled) {
  document.querySelectorAll('#ast-quick-prompts .ast-chip').forEach(btn => {
    btn.disabled = !enabled;
  });
}

function appendUserMessage(text) {
  const container = document.getElementById('ast-messages');
  if (!container) return;
  const msgDiv = document.createElement('div');
  msgDiv.className = 'ast-msg user';
  msgDiv.innerHTML = `
    <div class="ast-msg-avatar"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2"></path><circle cx="12" cy="7" r="4"></circle></svg></div>
    <div class="ast-msg-body">${escapeHtml(text)}</div>
  `;
  container.appendChild(msgDiv);
  container.scrollTop = container.scrollHeight;
}

function ensureAssistantMessageBubble() {
  if (currentAssistantMsgEl) return currentAssistantMsgEl;
  const container = document.getElementById('ast-messages');
  if (!container) return null;
  const msgDiv = document.createElement('div');
  msgDiv.className = 'ast-msg assistant';
  msgDiv.innerHTML = `
    <div class="ast-msg-avatar"><img src="/assets/nicki-brand-avatar.svg?v=1" alt="Nicki Brand" class="ast-avatar-img" style="border-radius: 50%;"></div>
    <div class="ast-msg-body"></div>
  `;
  container.appendChild(msgDiv);
  currentAssistantMsgEl = msgDiv.querySelector('.ast-msg-body');
  container.scrollTop = container.scrollHeight;
  return currentAssistantMsgEl;
}

window.sendQuickPrompt = async function(promptText) {
  const text = (promptText || '').trim();
  if (!text || assistantTurnActive) return;

  const container = document.getElementById('ast-messages');
  if (container) container.innerHTML = '';

  appendUserMessage(text);
  currentAssistantMsgEl = null;
  assistantTurnActive = true;
  setAssistantChipsEnabled(false);

  // Guía local interactiva (consulta únicamente el daemon RPC local y guías integradas)
  try {
    await handleAutonomousAssistantTurn(text);
  } finally {
    assistantTurnActive = false;
    setAssistantChipsEnabled(true);
    if (container) container.scrollTop = 0;
  }
};

async function handleAutonomousAssistantTurn(query) {
  const q = query.toLowerCase();

  // 1. Tutorial y Apertura de Puertos / LowID / NAT
  if (q.includes('puerto') || q.includes('nat') || q.includes('router') || q.includes('lowid') || q.includes('highid') || q.includes('firewall') || q === 'tutorial:router') {
    let tcpPort = 4662;
    let kadPort = 4672;
    try {
      const s = await client.call('settings.get');
      tcpPort = s.ed2kPort || 4662;
      kadPort = s.kadPort || 4672;
    } catch (err) { console.warn('[Videodrome] error en diagnóstico local:', err); }

    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #f59e0b; margin-bottom: 6px; display: flex; align-items: center; gap: 6px;">
          <span>🌐</span> <span>Guía Interactiva: Abrir Puertos en el Router (HighID)</span>
        </div>
        <div>
          Para conseguir <b>HighID</b> en eD2k y estado <b>Abierto</b> en Kademlia, otros usuarios deben poder conectarse a tus puertos sin que el router los rechace:
        </div>
        
        <div style="background: rgba(0,0,0,0.3); border-radius: 6px; padding: 8px; margin: 8px 0; border: 1px solid rgba(255,255,255,0.08);">
          <div style="font-weight:600; color:#38bdf8; margin-bottom:4px;">Puertos activos en este equipo:</div>
          • <b>TCP:</b> <code style="color:#60a5fa;">${tcpPort}</code> (Transferencias eD2k)<br>
          • <b>UDP:</b> <code style="color:#34d399;">${kadPort}</code> (Búsquedas Kademlia DHT)<br>
          • <b>IP Local Destino:</b> <code style="color:#10b981;">${window.location.hostname || '192.168.1.X'}</code>
        </div>

        <div style="margin-top: 6px;">
          <b>Pasos para configurar el router:</b>
          <ol style="margin: 4px 0 8px 16px; padding: 0;">
            <li>Entra al router abriendo <a href="http://192.168.1.1" target="_blank" style="color: #38bdf8;">192.168.1.1</a> o <a href="http://192.168.0.1" target="_blank" style="color: #38bdf8;">192.168.0.1</a>.</li>
            <li>Ve a <i>Port Forwarding / Reenvío de Puertos / Servidores Virtuales</i>.</li>
            <li>Crea una regla TCP para el puerto <code>${tcpPort}</code> y una UDP para <code>${kadPort}</code> hacia tu IP local.</li>
          </ol>
        </div>

        <div style="margin-top: 8px; display: flex; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="openPortTutorialModal()" style="font-size: 0.74rem;">📖 Abrir Guía Visual Completa</button>
          <button class="btn btn-sm" onclick="tryUpnpQuickFix(this)" style="font-size: 0.74rem;">⚡ Probar UPnP Automático</button>
        </div>
      `;
    }
    return;
  }

  // 2. Cómo añadir descargas y enlaces
  if (q.includes('descargar') || q.includes('enlace') || q.includes('ed2k://') || q.includes('magnet') || q.includes('torrent') || q === 'tutorial:links') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #34d399; margin-bottom: 6px;">📥 Cómo Añadir Descargas en Videodrome</div>
        <div>
          Videodrome admite enlaces <b>eD2k</b> y <b>magnet:?</b> (BitTorrent) en un mismo motor:
        </div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Botón "+ Añadir":</b> Pulsa el botón superior en la vista de descargas y pega enlaces con formato <code>ed2k://|file|...</code> o <code>magnet:?xt=...</code>.</li>
          <li><b>Búsqueda Directa:</b> Usa la pestaña <i>"Buscar"</i> o el atajo <kbd style="background:#1e293b; padding:1px 4px; border-radius:3px;">Ctrl + K</kbd> para localizar contenidos en los servidores eD2k y DHT.</li>
          <li><b>Mediateca Automática:</b> Si usas la Filmoteca, el auto-grabber rastreará lanzamientos automáticamente.</li>
        </ul>
        <button class="btn btn-sm btn-primary" onclick="document.getElementById('add-modal').classList.add('active')" style="font-size: 0.74rem; margin-top: 4px;">＋ Abrir Diálogo de Añadir</button>
      `;
    }
    return;
  }

  // 3. Kademlia DHT
  if (q.includes('kad') || q.includes('kademlia') || q.includes('dht') || q.includes('nodes.dat') || q === 'tutorial:kad') {
    let kadCount = 0;
    let isUdp = false;
    try {
      const k = await client.call('kad.status');
      kadCount = k.totalContacts || 0;
      isUdp = !!k.isUdpActive;
    } catch (err) { console.warn('[Videodrome] error en diagnóstico local:', err); }

    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #a855f7; margin-bottom: 6px;">🚀 Red Kademlia DHT (P2P Descentralizado)</div>
        <div>
          A diferencia de los servidores eD2k centrales, <b>Kademlia</b> no depende de ningún servidor fijo: cada usuario es un nodo de búsqueda.
        </div>
        <div style="background: rgba(0,0,0,0.3); border-radius: 6px; padding: 8px; margin: 8px 0;">
          • <b>Estado UDP:</b> ${isUdp ? '🟢 Activo' : '🔴 Inactivo'}<br>
          • <b>Contactos en memoria:</b> <code>${kadCount} nodos</code>
        </div>
        <div style="margin-top: 6px; display: flex; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="document.getElementById('btn-bootstrap-kad').click()" style="font-size: 0.74rem;">🚀 Bootstrap nodes.dat</button>
          <button class="btn btn-sm" onclick="switchNetworkView('kad')" style="font-size: 0.74rem;">Ir a Red Kademlia</button>
        </div>
      `;
    }
    return;
  }

  // 4. Diagnóstico en vivo de Salud y Rendimiento (Estado general)
  if (q.includes('estado') || q.includes('salud') || q.includes('general') || q.includes('resumen') || q.includes('velocidad')) {
    let serversStatus = null;
    let kadStatus = null;
    let dls = [];
    try {
      serversStatus = await client.call('servers.status');
      kadStatus = await client.call('kad.status');
      const dlRes = await client.call('downloads.list');
      dls = dlRes.downloads || [];
    } catch (err) { console.warn('[Videodrome] error en diagnóstico local:', err); }

    const activeDls = dls.filter(d => (d.status || '').toLowerCase() === 'downloading');
    const completedDls = dls.filter(d => (d.status || '').toLowerCase() === 'completed');
    const isEd2kConnected = serversStatus && serversStatus.status === 'connected';
    const isHighId = serversStatus && serversStatus.isHighId;

    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #38bdf8; margin-bottom: 6px;">📊 Telemetría y Diagnóstico del Sistema</div>
        <div style="display: flex; flex-direction: column; gap: 6px; margin: 8px 0;">
          <div style="padding: 6px 8px; background: rgba(0,0,0,0.25); border-radius: 4px;">
            <b>eD2k:</b> ${isEd2kConnected ? `🟢 Conectado (${isHighId ? 'HighID ✔' : 'LowID ⚠'})` : '⚪ Desconectado'}
          </div>
          <div style="padding: 6px 8px; background: rgba(0,0,0,0.25); border-radius: 4px;">
            <b>Kademlia:</b> ${kadStatus && kadStatus.isUdpActive ? `🟢 ${kadStatus.totalContacts || 0} nodos (${kadStatus.udpFirewallStatus || 'ok'})` : '⚪ Inactivo'}
          </div>
          <div style="padding: 6px 8px; background: rgba(0,0,0,0.25); border-radius: 4px;">
            <b>Descargas:</b> ${dls.length} en cola (${activeDls.length} activas, ${completedDls.length} completadas)
          </div>
        </div>
        ${!isHighId && isEd2kConnected ? '<div style="color: #fbbf24; font-size: 0.75rem;">⚠️ Estás en LowID. Pulsa abajo para ver la guía de apertura de puertos.</div>' : ''}
        <div style="margin-top: 8px; display: flex; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="sendQuickPrompt('tutorial:router')" style="font-size: 0.74rem;">Ver Guía Puertos</button>
          <button class="btn btn-sm" onclick="cleanCompletedDownloads()" style="font-size: 0.74rem;">Limpiar Completadas</button>
        </div>
      `;
    }
    return;
  }

  // 5. Reanimar descargas lentas o paradas
  if (q.includes('lenta') || q.includes('parada') || q.includes('reanimar') || q.includes('fuentes')) {
    let restarted = 0;
    try {
      const res = await client.call('downloads.list');
      const dls = res.downloads || [];
      for (const d of dls) {
        const st = (d.status || '').toLowerCase();
        if (st === 'downloading' || st === 'waiting' || st === 'paused') {
          try {
            await client.call('downloads.retry', { id: d.id });
            restarted++;
          } catch (err) { console.warn('[Videodrome] error en diagnóstico local:', err); }
        }
      }
    } catch (err) { console.warn('[Videodrome] error en diagnóstico local:', err); }

    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #34d399; margin-bottom: 6px;">⚡ Acción Ejecutada: Reconsulta de Fuentes</div>
        <div>
          Se ha forzado la reconexión y petición de fuentes en servidores y red DHT para <b>${restarted}</b> descargas activas.
        </div>
        <div style="font-size: 0.75rem; color: var(--text-muted); margin-top: 6px;">
          Las fuentes eD2k y Kad responderán progresivamente durante los próximos minutos.
        </div>
      `;
    }
    return;
  }

  // 6. Limpieza de completadas
  if (q.includes('limpiar') || q.includes('limpieza') || q.includes('completada')) {
    cleanCompletedDownloads();
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #38bdf8; margin-bottom: 6px;">🧹 Limpieza de Cola de Descargas</div>
        <div>
          Se han retirado las descargas completadas de la lista para mantener la interfaz limpia.
          Tus archivos permanecen intactos en la carpeta de destino o NAS.
        </div>
      `;
    }
    return;
  }

  // 8. Filmoteca, Modos de Uso (Simple vs Plex/Jellyfin/Kodi) y Calendario
  if (q.includes('filmoteca') || q.includes('plex') || q.includes('jellyfin') || q.includes('kodi') || q.includes('emby') || q.includes('organiza') || q.includes('calendario') || q.includes('cartelera') || q === 'tutorial:filmoteca') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #fb7185; margin-bottom: 6px;">🎬 Filmoteca, Plex/Jellyfin y Modos de Uso</div>
        <div>
          Videodrome adapta su flujo según cómo consumas tu cine y series:
        </div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Modo Descarga Directa (Simple):</b> descarga archivos tal cual en tu carpeta de entrada, sin renombrar ni crear biblioteca.</li>
          <li><b>Modo Media Center (Plex / Jellyfin / Kodi):</b> organiza automáticamente por películas y temporadas usando <i>hardlinks</i> (enlaces duros sin duplicar espacio), descarga carátulas/sinopsis en español y avisa al servidor para que escanee al instante.</li>
          <li><b>Tarjetas 3D y Mejora de Calidad:</b> pasa el cursor por una carátula para ver su sinopsis y pulsa en <i>Ficha</i> o <i>Fuentes</i>. Si aparece una versión con mejor calidad, puede actualizarse sola.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="nickiGoTo('media-library')" style="font-size: 0.74rem;">🎬 Ir a Filmoteca</button>
          <button class="btn btn-sm" onclick="nickiGoTo('media-calendar')" style="font-size: 0.74rem;">📅 Calendario</button>
          <button class="btn btn-sm" onclick="nickiGoTo('tab-settings', 'opt-servarr')" style="font-size: 0.74rem;">⚙️ Modos en Opciones</button>
        </div>
      `;
    }
    return;
  }

  // 8b. Modo Descarga Directa vs. Modo Filmoteca
  if (q === 'tutorial:modos') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #f43f5e; margin-bottom: 6px;">🔀 Modo Descarga Directa vs. Modo Filmoteca</div>
        <div>
          Puedes alternar el comportamiento de Videodrome según cómo prefieras gestionar tus vídeos:
        </div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Modo Descarga Directa:</b> interfaz centrada en la cola clásica de descargas (<code>eD2K</code>, <code>Kad</code> y <code>BitTorrent</code>). Los vídeos terminados se guardan tal cual en tu carpeta de entrada sin crear fichas ni renombrar.</li>
          <li><b>Modo Filmoteca (Media Center):</b> añade catálogo visual 3D, seguimiento de películas y series por temporadas, organización automática con <i>hardlinks</i> para Plex/Jellyfin y subtítulos al vuelo.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="nickiGoTo('tab-settings', 'opt-folders')" style="font-size: 0.74rem;">⚙️ Cambiar Modo en Opciones</button>
          <button class="btn btn-sm" onclick="nickiGoTo('media-queue')" style="font-size: 0.74rem;">📥 Ver Cola de Descargas</button>
        </div>
      `;
    }
    return;
  }

  // 8c. Automatización Servarr y Calendario
  if (q === 'tutorial:servarr') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #38bdf8; margin-bottom: 6px;">📅 Automatización Servarr y Calendario</div>
        <div>
          Videodrome integra automatización nativa sin depender de apps externas:
        </div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Búsqueda y puntuación automática:</b> consulta tus indexadores configurados, filtra falsos positivos (tolerancia de año ±1) y prioriza calidad e idioma <code>es-ES</code>.</li>
          <li><b>Calendario de estrenos:</b> muestra próximos episodios y lanzamientos de las obras que sigues en Filmoteca.</li>
          <li><b>Integración Plex / Jellyfin:</b> notifica el escaneo de biblioteca automáticamente al terminar cada organización.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="nickiGoTo('media-calendar')" style="font-size: 0.74rem;">📅 Abrir Calendario</button>
          <button class="btn btn-sm" onclick="nickiGoTo('tab-settings', 'opt-servarr')" style="font-size: 0.74rem;">⚙️ Ajustes Cine y Series</button>
          <button class="btn btn-sm" onclick="nickiGoTo('tab-settings', 'opt-integration')" style="font-size: 0.74rem;">🔗 Integraciones Arr/Media</button>
        </div>
      `;
    }
    return;
  }

  // 9. Reproductor de vídeo integrado y FFmpeg
  if (q.includes('reproductor') || (q.includes('video') && !q.includes('solo')) || q.includes('ffmpeg') || q.includes('player') || q.includes('reproducir') || q.includes('transcod') || q === 'tutorial:player') {
    const ffStatus = document.getElementById('player-ffmpeg-status-badge')?.textContent?.trim();
    const ffBadgeHtml = ffStatus ? `<div style="margin-bottom: 6px; font-size: 0.76rem; color: #94a3b8;">Estado actual: <b>${escapeHtml(ffStatus)}</b></div>` : '';
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #38bdf8; margin-bottom: 6px;">▶️ Reproductor de Vídeo Integrado</div>
        ${ffBadgeHtml}
        <div>
          Puedes ver tus películas y episodios directamente desde el navegador sin salir de Videodrome:
        </div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Reproducción directa instantánea:</b> archivos <code>.mp4</code>, <code>.webm</code>, <code>.m4v</code> y <code>.mov</code> con salto de minuto al instante (cabeceras HTTP <code>Range</code>).</li>
          <li><b>Soporte MKV / AVI / HEVC con FFmpeg:</b> si tienes <code>ffmpeg</code> instalado en el equipo, remuxea y transcodifica al vuelo con cambio de pista de audio y aceleración hardware (NVENC, VAAPI, QSV, V4L2M2M).</li>
          <li><b>Atajos útiles:</b> <code>Espacio</code> (pausa), <code>← / →</code> (saltar), <code>F</code> (pantalla completa), y guardado automático del minuto exacto donde lo dejaste.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="nickiGoTo('media-library')" style="font-size: 0.74rem;">🎬 Abrir Filmoteca</button>
          <button class="btn btn-sm" onclick="nickiGoTo('tab-settings', 'opt-integration')" style="font-size: 0.74rem;">⚙️ Ajustes de FFmpeg</button>
        </div>
      `;
    }
    return;
  }

  // 10. Subtítulos automáticos (.es.srt)
  if (q.includes('subtitul') || q.includes('subtítul') || q.includes('srt') || q.includes('opensubtitles') || q.includes('desfase') || q === 'tutorial:subtitulos') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #c084fc; margin-bottom: 6px;">💬 Subtítulos Automáticos y Sincronización</div>
        <div>
          Videodrome integra búsqueda y descarga automática de subtítulos en español (<code>.es.srt</code>):
        </div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Huella exacta de 64 bits:</b> calcula el hash único del archivo de vídeo para bajar el subtítulo que coincide al milisegundo con tu versión.</li>
          <li><b>Normalización UTF-8:</b> repara eñes y tildes rotas (<code>fix_mojibake</code>) automáticamente.</li>
          <li><b>Desfase en vivo:</b> en el reproductor integrado puedes ajustar <code>±0.5 s</code> en tiempo real sin recargar el vídeo.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="nickiGoTo('tab-settings', 'opt-servarr')" style="font-size: 0.74rem;">⚙️ Configurar OpenSubtitles</button>
        </div>
      `;
    }
    return;
  }

  // 11. Motor lingüístico es-ES (Castellano vs Latino)
  if (q.includes('idioma') || q.includes('castellano') || q.includes('latino') || q.includes('es-es') || q.includes('español') || q.includes('titulo') || q === 'tutorial:espanol') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #f59e0b; margin-bottom: 6px;">🇪🇸 Algoritmo Estricto para Español de España (es-ES)</div>
        <div>
          A diferencia de otras herramientas pensadas para inglés, Videodrome filtra pensando en el ecosistema hispano:
        </div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Castellano vs. Latino:</b> detecta etiquetas reales (<code>Castellano</code>, <code>ESP</code>, <code>ES-ES</code>, <code>Dual</code>) y descarta doblajes latinos cuando usas perfiles <code>es-ES</code>.</li>
          <li><b>Cruce bilingüe EN ↔ ES-ES:</b> relaciona automáticamente títulos originales con su título en España y entiende formatos clásicos como <code>1x05</code>, <code>Temp. 2</code> o <code>Cap. 101</code>.</li>
          <li><b>Reparación de nombres:</b> corrige caracteres rotos procedentes de clientes eMule antiguos.</li>
        </ul>
      `;
    }
    return;
  }

  // 12. Política Solo Vídeo, Guardián NAS/NFS y Almacenamiento
  if (q.includes('solo video') || q.includes('solo vídeo') || q.includes('nas') || q.includes('nfs') || q.includes('disco') || q.includes('exe') || q === 'tutorial:solovideo') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #34d399; margin-bottom: 6px;">🛡️ Política «Solo Vídeo» y Guardián NAS/NFS</div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Solo Vídeo fijo en compilación:</b> bloquea ejecutables, comprimidos y dobles extensiones engañosas (<code>pelicula.exe.mkv</code>) tanto por nombre como inspeccionando en memoria la cabecera binaria real de la parte 0.</li>
          <li><b>Guardián NAS / NFS:</b> antes de mover archivos a un montaje de red, comprueba que el NAS siga montado y accesible para no llenar por accidente el disco local o la tarjeta SD de una Raspberry Pi.</li>
          <li><b>Anti-SSRF y Kill Switch:</b> aísla tu red local frente a peticiones maliciosas.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="toggleTelemetrySheet(undefined, 'storage')" style="font-size: 0.74rem;">💾 Ver Estado de Discos / NAS</button>
          <button class="btn btn-sm" onclick="nickiGoTo('tab-settings', 'opt-folders')" style="font-size: 0.74rem;">⚙️ Ver Carpetas</button>
        </div>
      `;
    }
    return;
  }

  // 12b. Privacidad, IPFilter y Seguridad de Red
  if (q === 'tutorial:seguridad') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #34d399; margin-bottom: 6px;">🔒 Privacidad, IPFilter y Seguridad</div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Aislamiento Loopback y Token:</b> la WebUI y las APIs escuchan en local por defecto, con control de acceso y protección anti-SSRF en todas las peticiones externas.</li>
          <li><b>Filtrado IP (<code>ipfilter.dat</code>):</b> bloquea rangos de IPs no deseados tanto en conexiones entrantes como salientes.</li>
          <li><b>Interruptor de corte (Kill Switch):</b> detiene de inmediato el tráfico de red si es necesario sin cerrar tus descargas locales.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="nickiGoTo('tab-settings', 'opt-security')" style="font-size: 0.74rem;">🔒 Privacidad y Acceso</button>
          <button class="btn btn-sm" onclick="nickiGoTo('tab-settings', 'opt-network')" style="font-size: 0.74rem;">🌐 Redes P2P</button>
        </div>
      `;
    }
    return;
  }

  // 12c. Modo Básico vs. Modo Avanzado de la WebUI
  if (q === 'tutorial:modoui') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #a855f7; margin-bottom: 6px;">🎛️ Modo Básico vs. Modo Avanzado</div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Modo Básico:</b> muestra una interfaz limpia enfocada en <i>Filmoteca</i>, <i>Descargas</i>, <i>Calendario</i> y ajustes esenciales.</li>
          <li><b>Modo Avanzado:</b> desbloquea las pestañas técnicas de <i>Red P2P (eD2K / Kad)</i>, <i>Archivos Compartidos</i> y el <i>Registro en vivo</i> del daemon, además de todas las secciones avanzadas en Opciones.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="nickiGoTo('tab-settings', 'opt-security')" style="font-size: 0.74rem;">🎛️ Configurar en Opciones</button>
        </div>
      `;
    }
    return;
  }

  // 13. Compartidos y Control de Subida (USS)
  if (q.includes('compartid') || q.includes('subida') || q.includes('uss') || q.includes('ratio') || q === 'tutorial:uss') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #38bdf8; margin-bottom: 6px;">📤 Compartidos y Control de Subida (USS)</div>
        <div>
          En eD2K compartir te da créditos y prioridad en las colas de otros usuarios, sin ahogar tu conexión:
        </div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>USS (Upload Speed Sense):</b> ajusta automáticamente la velocidad de subida midiendo la latencia de tu red para no afectar a videollamadas ni juegos.</li>
          <li><b>Prioridades por archivo:</b> puedes dar prioridad alta o lanzamiento a tus archivos compartidos desde la pestaña <i>Compartidos</i>.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="nickiGoTo('tab-shares')" style="font-size: 0.74rem;">📤 Ir a Compartidos</button>
          <button class="btn btn-sm" onclick="nickiGoTo('tab-settings', 'opt-connection')" style="font-size: 0.74rem;">⚡ Velocidad y USS</button>
        </div>
      `;
    }
    return;
  }

  // 14. Notificaciones Push
  if (q.includes('notif') || q.includes('telegram') || q.includes('discord') || q.includes('ntfy') || q.includes('push') || q.includes('alerta') || q === 'tutorial:notificaciones') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #fbbf24; margin-bottom: 6px;">🔔 Centro de Notificaciones y Alertas Push</div>
        <div>
          Recibe avisos al instante cuando termina una descarga, aparece un episodio o hay una actualización:
        </div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Canales compatibles:</b> Telegram, Discord, Gotify, ntfy, Pushover y Webhook genérico (protegidos contra SSRF).</li>
          <li><b>Horarios silenciosos:</b> configura franjas nocturnas para no recibir avisos mientras duermes.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="nickiGoTo('tab-settings', 'opt-notifications')" style="font-size: 0.74rem;">🔔 Configurar Canales en Opciones</button>
        </div>
      `;
    }
    return;
  }

  // 15. Actualizaciones, Rollback y Copias de Seguridad
  if (q.includes('actualiz') || q.includes('update') || q.includes('rollback') || q.includes('backup') || q.includes('copia') || q.includes('zip') || q === 'tutorial:updates') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #34d399; margin-bottom: 6px;">🚀 Actualizaciones (Rollback O(1)) y Copias de Seguridad</div>
        <ul style="margin: 6px 0 8px 16px; padding: 0;">
          <li><b>Centro de Actualizaciones:</b> comprueba versiones oficiales o sube un binario local validado, con respaldo automático <code>.old</code> para revertir en 1 clic si algo falla.</li>
          <li><b>Copias portables (.zip):</b> exporta e importa toda tu configuración y biblioteca desde <i>Opciones</i>.</li>
        </ul>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="openUpdateModal()" style="font-size: 0.74rem;">🚀 Centro de Actualizaciones</button>
          <button class="btn btn-sm" onclick="nickiGoTo('tab-settings', 'opt-updates')" style="font-size: 0.74rem;">💾 Copias en Opciones</button>
        </div>
      `;
    }
    return;
  }

  // 16. Buscador global (Ctrl+K)
  if (q.includes('buscar') || q.includes('buscador') || q.includes('ctrl') || q.includes('spotlight') || q === 'tutorial:buscar') {
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #38bdf8; margin-bottom: 6px;">🔍 Buscador Unificado y Atajo Rápido</div>
        <div>
          Pulsa <kbd style="background:#1e293b; padding:1px 5px; border-radius:3px;">Ctrl + K</kbd> en cualquier pantalla para abrir la paleta rápida de Videodrome: busca en tu Filmoteca, salta a cualquier ajuste o lanza búsquedas en eD2K/Kad.
        </div>
        <div style="margin-top: 8px; display: flex; flex-wrap: wrap; gap: 6px;">
          <button class="btn btn-sm btn-primary" onclick="if(typeof openSpotlight==='function')openSpotlight()" style="font-size: 0.74rem;">🔍 Abrir Buscador (Ctrl+K)</button>
          <button class="btn btn-sm" onclick="if(typeof openAddModal==='function')openAddModal()" style="font-size: 0.74rem;">➕ Añadir Enlace</button>
        </div>
      `;
    }
    return;
  }

  // 7. Automatización con IA mediante servidor MCP
  if (q.includes('mcp') || q.includes('ia') || q.includes('claude') || q.includes('antigravity') || q.includes('gemini') || q.includes('modelo') || q.includes('llm') || q.includes('ollama') || q === 'tutorial:mcp') {
    const host = window.location.hostname || '127.0.0.1';
    const port = window.location.port || '4660';
    const body = ensureAssistantMessageBubble();
    if (body) {
      body.innerHTML = `
        <div style="font-weight: 700; color: #fbbf24; margin-bottom: 6px;">🤖 Automatización con IA mediante MCP</div>
        <div>
          Yo soy <b>Nicki Brand</b>, tu guía local sin conexión a modelos de lenguaje. Si quieres controlar Videodrome con IA en lenguaje natural, puedes usar el servidor <b>Model Context Protocol</b> (<code>mule-mcp</code>).
        </div>
        <div style="background: rgba(0,0,0,0.3); border-radius: 6px; padding: 8px; margin: 8px 0; border: 1px solid rgba(255,255,255,0.08);">
          <div style="font-weight: 600; color: #38bdf8; margin-bottom: 4px;">Detalles de conexión MCP:</div>
          • <b>Binario:</b> <code>mule-mcp</code><br>
          • <b>Daemon RPC:</b> <code>ws://${escapeHtml(host)}:${escapeHtml(port)}/rpc</code><br>
          • <b>Clientes compatibles:</b> Antigravity, Claude Code, Gemini CLI, Cursor
        </div>
        <div style="font-size: 0.75rem; color: var(--text-muted);">
          Consulta <code>wiki/11-Automatizacion-con-IA-y-MCP.md</code> para ver ejemplos y perfiles de seguridad (<code>read</code>, <code>safe</code>, <code>full</code>).
        </div>
      `;
    }
    return;
  }

  // Respuesta genérica de ayuda local (Nicki Brand — índice completo)
  const body = ensureAssistantMessageBubble();
  if (body) {
    body.innerHTML = `
      <div>
        Soy <b>Nicki Brand</b>, tu guía interactiva de <b>Videodrome</b>. Elige cualquier área para ver cómo funciona y acceder con un clic:
      </div>
      <div style="margin-top: 8px; display: flex; flex-direction: column; gap: 5px;">
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:filmoteca')" style="text-align: left; font-size: 0.75rem;">🎬 <b>Filmoteca y Plex/Jellyfin:</b> Cartelera 3D, modos y temporadas</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:player')" style="text-align: left; font-size: 0.75rem;">▶️ <b>Reproductor integrado:</b> Streaming directo, FFmpeg y atajos</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:subtitulos')" style="text-align: left; font-size: 0.75rem;">💬 <b>Subtítulos automáticos:</b> Huella 64-bit y ajuste en vivo</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:links')" style="text-align: left; font-size: 0.75rem;">📥 <b>Cómo descargar:</b> Enlaces eD2k, magnets y buscador</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:router')" style="text-align: left; font-size: 0.75rem;">🌐 <b>Puertos y HighID:</b> Guía del router y UPnP automático</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:espanol')" style="text-align: left; font-size: 0.75rem;">🇪🇸 <b>Idioma es-ES:</b> Filtro estricto para Castellano de España</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:solovideo')" style="text-align: left; font-size: 0.75rem;">🛡️ <b>Solo Vídeo y Guardián NAS:</b> Protección de descargas y discos</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:notificaciones')" style="text-align: left; font-size: 0.75rem;">🔔 <b>Notificaciones Push:</b> Telegram, Discord, Gotify y ntfy</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:updates')" style="text-align: left; font-size: 0.75rem;">🚀 <b>Actualizaciones y Backup:</b> Rollback O(1) y copias .zip</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('estado general')" style="text-align: left; font-size: 0.75rem;">📊 <b>Diagnóstico en vivo:</b> Estado de redes y transferencias</button>
        <button class="btn btn-sm" onclick="sendQuickPrompt('tutorial:mcp')" style="text-align: left; font-size: 0.75rem;">🤖 <b>IA y MCP:</b> Conectar asistentes mediante <code>mule-mcp</code></button>
      </div>
    `;
  }
}

// Filtros de descargas (Pestañas de estado sobre la tabla)
document.querySelectorAll('#filter-status-group .filter-btn').forEach(btn => {
  btn.addEventListener('click', () => {
    document.querySelectorAll('#filter-status-group .filter-btn').forEach(b => b.classList.remove('active'));
    btn.classList.add('active');
    currentFilterStatus = btn.dataset.filter;
    lastRenderedDownloadIds = '';
    renderDownloadsTable();
  });
});

// Filtros de protocolo (Segmented control a la derecha sobre la tabla)
document.querySelectorAll('#filter-proto-group .filter-btn').forEach(btn => {
  btn.addEventListener('click', () => {
    document.querySelectorAll('#filter-proto-group .filter-btn').forEach(b => b.classList.remove('active'));
    btn.classList.add('active');
    currentFilterProto = btn.dataset.proto;
    lastRenderedDownloadIds = '';
    renderDownloadsTable();
  });
});

const searchInput = document.getElementById('filter-dl-search');
if (searchInput) {
  searchInput.addEventListener('input', (e) => {
    currentSearchFilter = e.target.value.trim().toLowerCase();
    lastRenderedDownloadIds = '';
    renderDownloadsTable();
  });
}

// Navegación
let activeNetworkSubView = 'servers';

/**
 * Cambia entre las subvistas de Servidores eD2k y Red Kademlia DHT bajo Red P2P.
 */
function switchNetworkView(sub) {
  activeNetworkSubView = sub === 'kad' ? 'kad' : 'servers';

  const targetId = activeNetworkSubView === 'kad' ? 'tab-kad' : 'tab-servers';

  document.querySelectorAll('.nav-btn').forEach(b => b.classList.remove('active'));
  document.querySelectorAll('.view-panel').forEach(p => p.classList.remove('active'));
  const netNav = document.querySelector('.nav-btn[data-tab="tab-servers"]');
  if (netNav) netNav.classList.add('active');
  const target = document.getElementById(targetId);
  if (target) target.classList.add('active');

  if (activeNetworkSubView === 'kad') {
    refreshKad();
    refreshKadContacts();
  } else {
    refreshServers();
  }
}

document.querySelectorAll('.nav-btn').forEach(btn => {
  btn.addEventListener('click', () => {
    if (btn.dataset.tab === 'tab-servers') {
      switchNetworkView(activeNetworkSubView);
      return;
    }
    document.querySelectorAll('.nav-btn').forEach(b => b.classList.remove('active'));
    document.querySelectorAll('.view-panel').forEach(p => p.classList.remove('active'));
    btn.classList.add('active');
    const target = document.getElementById(btn.dataset.tab);
    if (target) {
      target.classList.add('active');
      if (btn.dataset.tab === 'tab-kad') { refreshKad(); refreshKadContacts(); }
      if (btn.dataset.tab === 'tab-settings') loadPreferences();
      if (btn.dataset.tab === 'tab-media') loadMediaLibrary();
      if (btn.dataset.tab === 'tab-logs') refreshSystemLogs();
      if (btn.dataset.tab === 'tab-shares') refreshShares();
    }
  });
});

// Modal Add
const addModal = document.getElementById('add-modal');
document.getElementById('btn-open-add-modal').onclick = () => addModal.classList.add('active');
document.getElementById('btn-close-modal').onclick = () => addModal.classList.remove('active');
document.getElementById('btn-submit-link').onclick = async () => {
  const rawText = document.getElementById('ed2k-input').value.trim();
  if (!rawText) return appNotify('Por favor pega uno o varios enlaces ed2k:// o magnet: válidos', 'warning', '⚠️');

  const categoryChoice = document.getElementById('ed2k-category')?.value || 'auto';
  const initialPriority = document.getElementById('ed2k-priority')?.value || 'auto';

  // Extraer todos los enlaces ed2k://|file|... y magnet:?xt=...
  const lines = rawText.split(/\r?\n/).map(l => l.trim()).filter(l => l.length > 0);
  const links = [];
  for (const line of lines) {
    const ed2kMatches = line.match(/ed2k:\/\/\|file\|[^|]+\|\d+\|[a-fA-F0-9]{32}\|[^\s]*/g);
    if (ed2kMatches) {
      links.push(...ed2kMatches);
    } else if (line.startsWith('magnet:?')) {
      links.push(line);
    } else if (line.startsWith('ed2k://')) {
      links.push(line);
    }
  }

  if (links.length === 0) {
    return appNotify('No se detectaron enlaces eD2k ni Magnet válidos en el texto.', 'warning', '⚠️');
  }

  function detectCategoryFromLink(link) {
    const lower = link.toLowerCase();
    if (/\.(mkv|mp4|avi|mov|wmv|mpg|mpeg|m4v)/.test(lower)) return 'video';
    if (/\.(mp3|flac|wav|aac|ogg|m4a|alac|opus)/.test(lower)) return 'audio';
    if (/\.(iso|zip|rar|7z|tar|gz|bin|cue)/.test(lower)) return 'software';
    if (/\.(pdf|epub|mobi|cbz|cbr|txt)/.test(lower)) return 'docs';
    return undefined;
  }

  const submitBtn = document.getElementById('btn-submit-link');
  submitBtn.disabled = true;
  submitBtn.textContent = `Añadiendo ${links.length}...`;

  let addedCount = 0;
  let errorCount = 0;
  for (const link of links) {
    let cat = categoryChoice;
    if (cat === 'auto') {
      cat = detectCategoryFromLink(link);
    } else if (!cat) {
      cat = undefined;
    }

    try {
      await client.call('downloads.addEd2kLink', {
        link,
        categoryId: cat,
        priority: initialPriority
      });
      addedCount++;
    } catch (e) {
      errorCount++;
      console.error('Error añadiendo enlace:', link, e);
    }
  }

  submitBtn.disabled = false;
  submitBtn.textContent = 'Descargar';
  document.getElementById('ed2k-input').value = '';
  addModal.classList.remove('active');
  refreshDownloads();

  if (addedCount > 0) {
    const msg = addedCount === 1 ? 'Descarga añadida a la cola' : `${addedCount} descargas añadidas a la cola`;
    addLog('success', msg);
    showToast(`✅ ${msg}`);
  }
  if (errorCount > 0) {
    addLog('warn', `Hubo ${errorCount} enlaces que no se pudieron procesar.`);
  }
};

// Modal NAS Details
const nasModal = document.getElementById('nas-details-modal');
const storagePillNas = document.getElementById('storage-pill-nas');
if (storagePillNas && nasModal) {
  storagePillNas.onclick = () => {
    nasModal.classList.add('active');
    refreshNasTelemetry(true);
  };
}
const btnCloseNasModal = document.getElementById('btn-close-nas-modal');
if (btnCloseNasModal && nasModal) {
  btnCloseNasModal.onclick = () => nasModal.classList.remove('active');
}
const btnRefreshNasModal = document.getElementById('btn-refresh-nas-modal');
if (btnRefreshNasModal) {
  btnRefreshNasModal.onclick = async () => {
    btnRefreshNasModal.disabled = true;
    btnRefreshNasModal.textContent = '⏳ Leyendo NAS...';
    await refreshNasTelemetry(true);
    btnRefreshNasModal.disabled = false;
    btnRefreshNasModal.textContent = '🔄 Actualizar datos';
  };
}
if (nasModal) {
  nasModal.onclick = (e) => {
    if (e.target === nasModal) nasModal.classList.remove('active');
  };
}

let activeOptionsTabId = 'opt-folders';

function switchOptionsTab(tabId) {
  activeOptionsTabId = tabId;
  const searchInput = document.getElementById('opt-search-input');
  if (searchInput && searchInput.value) {
    searchInput.value = '';
    const section = document.getElementById('tab-settings');
    if (section) delete section.dataset.optSearching;
    document.querySelectorAll('#tab-settings .opt-card').forEach(c => c.style.display = '');
  }
  document.querySelectorAll('.opt-subpanel').forEach(p => p.style.display = 'none');
  document.querySelectorAll('#options-nav-cluster .settings-nav-btn, #options-nav-cluster .filter-btn').forEach(b => b.classList.remove('active'));
  const target = document.getElementById(tabId);
  if (target) target.style.display = 'block';
  const btn = document.getElementById('btn-' + tabId);
  if (btn) btn.classList.add('active');
  if (tabId === 'opt-notifications' && typeof loadNotificationConfig === 'function') {
    loadNotificationConfig();
  }
}

function setOptionsViewMode(mode) {
  const normalized = mode === 'advanced' ? 'advanced' : 'essential';
  try { localStorage.setItem('pulsecore_opt_view_mode', normalized); } catch (err) { console.debug('[Videodrome] localStorage no disponible:', err); }
  const section = document.getElementById('tab-settings');
  if (section) section.dataset.optView = normalized;
  document.querySelectorAll('#opt-mode-toggle .opt-mode-btn').forEach(btn => {
    btn.classList.toggle('active', btn.getAttribute('data-opt-mode') === normalized);
  });
}

function filterOptionsBySearch(rawQuery) {
  const q = String(rawQuery || '').trim().toLowerCase();
  const section = document.getElementById('tab-settings');
  if (!q) {
    if (section) delete section.dataset.optSearching;
    document.querySelectorAll('#tab-settings .opt-card').forEach(c => c.style.display = '');
    switchOptionsTab(activeOptionsTabId || 'opt-folders');
    return;
  }
  if (section) section.dataset.optSearching = 'true';
  document.querySelectorAll('.opt-subpanel').forEach(panel => {
    let anyCardVisible = false;
    panel.querySelectorAll('.opt-card').forEach(card => {
      const text = (card.textContent || '').toLowerCase();
      const match = text.includes(q);
      card.style.display = match ? '' : 'none';
      if (match) anyCardVisible = true;
    });
    panel.style.display = anyCardVisible ? 'block' : 'none';
  });
}

function setStorageLocationMode(mode) {
  const isNas = mode === 'nas';
  const localCard = document.getElementById('storage-mode-local');
  const nasCard = document.getElementById('storage-mode-nas');
  if (localCard) localCard.classList.toggle('active', !isNas);
  if (nasCard) nasCard.classList.toggle('active', isNas);

  const lbl = document.getElementById('lbl-nas-root-dir');
  const help = document.getElementById('help-nas-root-dir');
  const input = document.getElementById('pref-nas-root-dir');
  const nasWrap = document.getElementById('nas-only-settings-wrap');
  const reqNfs = document.getElementById('pref-nas-require-nfs');

  if (lbl) lbl.textContent = isNas ? 'Punto de montaje del NAS (NFS / SMB)' : 'Carpeta principal de tu Mediateca';
  if (help) {
    help.innerHTML = isNas
      ? 'Ruta donde está montado el NAS. Autodetecta subcarpetas como <code>Movies</code>/<code>Películas</code> y <code>Series</code>/<code>TV Shows</code>.'
      : 'PulseCore organizará aquí tus películas y series automáticamente. Detecta subcarpetas como <code>Movies</code>/<code>Películas</code> y <code>Series</code>/<code>TV Shows</code>.';
  }
  if (input) input.placeholder = isNas ? '/mnt/nas' : 'Ej. /mnt/hdd/Multimedia o D:\\Media';
  if (nasWrap) nasWrap.style.display = isNas ? 'block' : 'none';
  if (!isNas && reqNfs) reqNfs.checked = false;
}

/**
 * Actualiza el estado visual y funcional del botón Guardar Opciones y los avisos de cambios.
 */
function setPreferencesDirtyState(isDirty) {
  const unsaved = document.getElementById('pref-unsaved-badge');
  const saved = document.getElementById('pref-saved-badge');
  const btn = document.getElementById('btn-save-preferences');
  if (unsaved) unsaved.style.display = isDirty ? 'inline-flex' : 'none';
  if (isDirty && saved) saved.style.display = 'none';
  if (btn) {
    btn.disabled = !isDirty;
    btn.classList.toggle('is-dirty', isDirty);
    btn.setAttribute('aria-disabled', isDirty ? 'false' : 'true');
  }
}

function markPreferencesDirty() {
  setPreferencesDirtyState(true);
}

(function initOptionsEnhancements() {
  try {
    const savedMode = localStorage.getItem('pulsecore_opt_view_mode');
    setOptionsViewMode(savedMode === 'advanced' ? 'advanced' : 'essential');
  } catch (err) { console.debug('[Videodrome] localStorage no disponible:', err); }
  const settingsEl = document.getElementById('tab-settings');
  if (settingsEl) {
    settingsEl.addEventListener('input', (e) => {
      const id = e.target && e.target.id;
      if (id === 'opt-search-input' || id === 'mcp-tool-search') return;
      markPreferencesDirty();
    });
    settingsEl.addEventListener('change', (e) => {
      const id = e.target && e.target.id;
      if (id === 'opt-search-input' || id === 'mcp-tool-search') return;
      markPreferencesDirty();
    });
  }
})();

function updateRamProfileBadge() {
  const select = document.getElementById('pref-ram-profile');
  const badge = document.getElementById('ram-profile-badge');
  if (!select || !badge) return;
  const val = select.value;
  if (val === 'low') {
    badge.textContent = 'Bajo consumo (~25MB)';
    badge.style.background = 'rgba(34, 197, 94, 0.2)';
    badge.style.color = '#4ade80';
  } else if (val === 'high') {
    badge.textContent = 'Alto rendimiento (~150MB+)';
    badge.style.background = 'rgba(239, 68, 68, 0.2)';
    badge.style.color = '#f87171';
  } else {
    badge.textContent = 'Equilibrado (~60MB)';
    badge.style.background = 'rgba(99, 102, 241, 0.2)';
    badge.style.color = '#818cf8';
  }
}

function renderHardlinkStatus(hardlinkCapable) {
  const box = document.getElementById('hardlink-status-box');
  if (!box) return;
  box.style.borderColor = '';
  box.style.background = '';
  box.style.color = '';
  if (hardlinkCapable === true) {
    box.style.display = 'flex';
    box.className = 'lib-copy-notice is-ok';
    box.innerHTML = '<span class="lib-status-dot is-ok"></span><div><strong>Movimiento instantáneo activo:</strong> descargas y filmoteca están en el mismo volumen (sin duplicar espacio).</div>';
  } else if (hardlinkCapable === false) {
    box.style.display = 'flex';
    box.className = 'lib-copy-notice is-warn';
    box.innerHTML = '<span class="lib-status-dot is-warn"></span><div><strong>Descargas y filmoteca en discos distintos:</strong> al terminar, los vídeos se copiarán al NAS en lugar de moverse al instante. <span class="lib-notice-tip" title="Error EXDEV entre volúmenes: para mover al instante con enlaces duros, monta descargas y mediateca dentro del mismo volumen (p. ej. /data).">¿Por qué?</span></div>';
  } else {
    box.style.display = 'none';
    box.className = 'lib-copy-notice';
    box.innerHTML = '';
  }
}

function renderNfsMountStatus(nfsStatus, discoveredMounts) {
  const box = document.getElementById('nfs-mount-status-box');
  if (!box) return;

  let statusHtml = '';
  const activeMountPoint = nfsStatus?.mountPoint || '';
  if (nfsStatus) {
    let dotCls = 'is-warn';
    let titleColor = '#fbbf24';
    let title = `Almacenamiento local (${escapeHtml(nfsStatus.targetPath || '')})`;
    if (nfsStatus.unmountedFstabTrap) {
      dotCls = 'is-err';
      titleColor = '#f87171';
      const exp = nfsStatus.remoteExport ? ` (${escapeHtml(nfsStatus.remoteExport)})` : '';
      title = `Montaje de red desmontado${exp} — escritura bloqueada para proteger el disco local`;
    } else if (nfsStatus.nfsPortReachable === false) {
      dotCls = 'is-err';
      titleColor = '#f87171';
      const host = nfsStatus.serverHost ? `${escapeHtml(nfsStatus.serverHost)}:2049` : 'puerto 2049';
      title = `Servidor NFS sin respuesta en ${host} — transferencias al NAS pausadas`;
    } else if (nfsStatus.isNetworkMount) {
      dotCls = 'is-ok';
      titleColor = '#4ade80';
      const kind = escapeHtml((nfsStatus.fsKind || 'nfs').toUpperCase());
      const exp = escapeHtml(nfsStatus.remoteExport || nfsStatus.mountPoint || '');
      title = `${kind} conectado · ${exp}`;
    }
    const moviesDir = nfsStatus.resolvedMoviesDir || '';
    const seriesDir = nfsStatus.resolvedSeriesDir || '';
    statusHtml += `
      <div class="lib-status-head" style="color: ${titleColor};">
        <span class="lib-status-dot ${dotCls}"></span>
        <span>${title}</span>
      </div>
      <div class="lib-resolved-dirs">
        <div class="lib-resolved-row"><span>Películas</span><code title="${escapeHtml(moviesDir)}">${escapeHtml(moviesDir)}</code></div>
        <div class="lib-resolved-row"><span>Series</span><code title="${escapeHtml(seriesDir)}">${escapeHtml(seriesDir)}</code></div>
      </div>`;
  }

  if (Array.isArray(discoveredMounts) && discoveredMounts.length > 0) {
    statusHtml += `<details class="lib-mounts-details">
      <summary>Cambiar volumen detectado (${discoveredMounts.length})</summary>
      <div class="lib-mounts-list">`;
    discoveredMounts.forEach((m, idx) => {
      const isActive = activeMountPoint && m.mountPoint === activeMountPoint;
      const dotCls = m.mounted ? 'is-ok' : 'is-warn';
      const badge = isActive ? '<span class="lib-mount-badge is-active">En uso</span>' : (!m.mounted ? '<span class="lib-mount-badge is-warn">Desmontado</span>' : '');
      statusHtml += `<button type="button" class="btn btn-sm btn-select-nfs-mount lib-mount-chip" data-mount-idx="${idx}">
        <span class="lib-mount-main">
          <span class="lib-status-dot ${dotCls}"></span>
          <span class="lib-mount-path">${escapeHtml(m.mountPoint)}</span>
          <span class="lib-mount-remote">${escapeHtml(m.remoteExport)} [${escapeHtml(m.fsType)}]</span>
        </span>
        ${badge}
      </button>`;
    });
    statusHtml += `</div></details>`;
  }

  if (!statusHtml) {
    box.style.display = 'none';
    box.innerHTML = '';
    return;
  }
  box.style.display = 'block';
  box.innerHTML = statusHtml;

  box.querySelectorAll('.btn-select-nfs-mount').forEach(btn => {
    btn.addEventListener('click', () => {
      const idx = parseInt(btn.getAttribute('data-mount-idx'), 10);
      const mount = discoveredMounts[idx];
      if (!mount) return;
      const nasInput = document.getElementById('pref-nas-root-dir');
      const movInput = document.getElementById('pref-movies-dir');
      const serInput = document.getElementById('pref-series-dir');
      if (nasInput) nasInput.value = mount.mountPoint;
      if (movInput) {
        movInput.value = '';
        movInput.placeholder = `${mount.mountPoint.replace(/\/+$/, '')}/Movies (se autodetectará al guardar)`;
      }
      if (serInput) {
        serInput.value = '';
        serInput.placeholder = `${mount.mountPoint.replace(/\/+$/, '')}/Series (se autodetectará al guardar)`;
      }
    });
  });
}

async function loadPreferences() {
  try {
    const s = await client.call('settings.get');
    if (!s) return;

    const setVal = (id, val) => { const el = document.getElementById(id); if (el && val !== undefined && val !== null) el.value = val; };
    const setChk = (id, val) => { const el = document.getElementById(id); if (el && val !== undefined && val !== null) el.checked = !!val; };

    // Directorios
    window.__lastDefaultDownloadDir = s.defaultDownloadDir || '';
    setVal('pref-download-dir', s.defaultDownloadDir || '');
    setVal('pref-temp-dir', s.tempDir || '');
    const tempEl = document.getElementById('pref-temp-dir');
    if (tempEl) {
      if (s.workdirPath) {
        const cleanWorkdir = String(s.workdirPath).replace(/[\\/]+$/, '');
        const sep = cleanWorkdir.includes('\\') ? '\\' : '/';
        tempEl.placeholder = `${cleanWorkdir}${sep}temp`;
        tempEl.classList.toggle('is-effective-default', !s.tempDir);
      } else {
        tempEl.classList.remove('is-effective-default');
      }
    }
    setChk('pref-share-download-dir', s.shareDownloadDir !== false);
    setVal('pref-nas-root-dir', s.nasRootDir || '');
    setChk('pref-nas-require-nfs', !!s.nasRequireNfs);
    setVal('pref-movies-dir', s.moviesDir || '');
    setVal('pref-series-dir', s.seriesDir || '');
    const movEl = document.getElementById('pref-movies-dir');
    if (movEl) {
      movEl.placeholder = s.effectiveMoviesDir || 'Autodetectada dentro de la raíz del NAS';
      movEl.classList.toggle('is-effective-default', !s.moviesDir && Boolean(s.effectiveMoviesDir));
    }
    const serEl = document.getElementById('pref-series-dir');
    if (serEl) {
      serEl.placeholder = s.effectiveSeriesDir || 'Autodetectada dentro de la mediateca';
      serEl.classList.toggle('is-effective-default', !s.seriesDir && Boolean(s.effectiveSeriesDir));
    }
    const nasRootStr = String(s.nasRootDir || '').trim().toLowerCase();
    const initialStorageMode = (s.nasRequireNfs || (s.nfsStatus && s.nfsStatus.isNetworkMount) || nasRootStr.startsWith('/mnt/nas') || nasRootStr.startsWith('//')) ? 'nas' : 'local';
    setStorageLocationMode(initialStorageMode);
    renderNfsMountStatus(s.nfsStatus, s.discoveredMounts);
    renderHardlinkStatus(s.hardlinkCapable);
    if (typeof s.runningInDocker === 'boolean' && typeof window._applyDockerOptionsNotices === 'function') {
      window._applyDockerOptionsNotices(s.runningInDocker, s.workdirPath);
    }

    // Conexión & Caudal
    setVal('pref-cap-down', s.capacityDownloadKbs || '');
    setVal('pref-cap-up', s.capacityUploadKbs || '');
    setVal('pref-min-upload', s.minUploadKbs || 10);
    setChk('pref-uss-enabled', s.ussEnabled);
    setVal('pref-idle-upload-cap', s.idleUploadCapKbs || '');
    setVal('pref-streaming-upload-cap', s.streamingUploadCapKbs || '');
    setVal('pref-smart-slot-target', s.smartSlotTargetKbs || '');
    setVal('pref-quota-eco-upload', s.quotaEcoUploadKbs || '');
    setVal('pref-max-global', s.maxGlobalDownloadPeers || s.maxConnections || 500);
    setVal('pref-max-conn-min', s.maxConnPerMin || 60);
    setVal('pref-max-per-file', s.maxPeersPerDownload || 300);
    setVal('pref-max-active-downloads', s.maxActiveDownloads || 30);
    setVal('pref-max-upload-queue', s.maxUploadQueue || 1000);
    setVal('pref-daily-quota', s.dailyUploadQuotaGb || '');
    if (s.ramProfile) {
      setVal('pref-ram-profile', s.ramProfile);
      updateRamProfileBadge();
    }

    // Redes P2P
    setVal('pref-ed2k-port', s.ed2kPort || 4662);
    setVal('pref-kad-port', s.kadPort || 4672);
    setChk('pref-upnp-enabled', s.upnpEnabled);
    setChk('pref-udp-enabled', s.udpEnabled !== false);
    setChk('pref-server-reconnect', s.serverReconnect !== false);
    setChk('pref-server-autoconnect', !!s.serverAutoconnect);
    setChk('pref-server-autoremove-dead', s.serverAutoremoveDead !== false);
    setChk('pref-safe-connect', !!s.safeConnect);
    setVal('pref-server-autoupdate-path', s.serverAutoupdatePath || '');

    // Servarr y Modo de Uso Dinámico
    selectOrganizeMode(s.organizeEnabled !== false);
    if (s.mediaServerProfile) setVal('pref-media-server-profile', s.mediaServerProfile);
    setChk('pref-generate-nfo-artwork', s.generateNfoAndArtwork !== false);
    setVal('pref-jellyfin-url', s.jellyfinUrl || '');
    setVal('pref-jellyfin-url-integration', s.jellyfinUrl || '');
    setVal('pref-jellyfin-apikey', s.jellyfinApiKey || '');
    setVal('pref-kodi-url', s.kodiUrl || '');
    setChk('pref-auto-grabber-enabled', s.autoGrabberEnabled !== false);
    setChk('pref-quality-upgrade-enabled', s.qualityUpgradeEnabled !== false);
    if (s.qualityMaxResolution) setVal('pref-quality-max-resolution', s.qualityMaxResolution);
    setChk('pref-scorer-anti-fake', s.scorerAntiFake !== false);
    setChk('pref-cleaner-enabled', s.cleanerEnabled !== false);
    setChk('pref-subtitles-auto', s.subtitlesAutoDownload !== false);
    if (s.subtitlesLanguage) setVal('pref-subtitles-language', s.subtitlesLanguage);
    if (s.playerAccelMode) setVal('pref-player-accel-mode', s.playerAccelMode);
    setVal('pref-external-player-mode', s.externalPlayerMode || 'm3u');
    if (s.playerMaxQuality) setVal('pref-player-max-quality', s.playerMaxQuality);
    if (s.playerDefaultAspect) setVal('pref-player-default-aspect', s.playerDefaultAspect);
    if (s.playerSubtitleSize) setVal('pref-player-subtitle-size', s.playerSubtitleSize);
    setChk('pref-player-resume-enabled', s.playerResumeEnabled !== false);
    setChk('pref-player-autoplay-next', s.playerAutoPlayNext !== false);
    const hwBadge = document.getElementById('player-hw-status-badge');
    if (hwBadge) {
      const accels = Array.isArray(s.playerAvailableHwAccels) ? s.playerAvailableHwAccels : [];
      hwBadge.textContent = accels.length > 0 ? `HW: ${accels.join(', ')}` : 'Solo Software / Direct Play';
    }
    const ffBadge = document.getElementById('player-ffmpeg-status-badge');
    const ffBtn = document.getElementById('btn-install-ffmpeg');
    const ffDesc = document.getElementById('player-ffmpeg-desc');
    const hasFfmpeg = Boolean(s.playerFfmpegAvailable);
    if (ffBadge) {
      ffBadge.textContent = hasFfmpeg ? '✓ ffmpeg disponible' : '⚠ ffmpeg no detectado';
      ffBadge.style.color = hasFfmpeg ? '#4ade80' : '#fbbf24';
    }
    if (ffDesc && s.playerFfmpegPath) {
      ffDesc.textContent = `Binario detectado en: ${s.playerFfmpegPath}`;
    }
    if (ffBtn) {
      ffBtn.style.display = hasFfmpeg ? 'none' : 'inline-flex';
      if (!hasFfmpeg && s.playerFfmpegInstallHint?.autoInstallSupported) {
        ffBtn.textContent = 'Instalar ffmpeg (1 clic)';
      } else if (!hasFfmpeg) {
        ffBtn.textContent = 'Copiar comando de instalación';
      }
    }
    window.__playerFfmpegHint = s.playerFfmpegInstallHint || null;
    selectUsageMode(s.usageMode || 'mediaserver', false);
    selectPlayerProfile(s.mediaServerProfile || 'jellyfin', false);

    // Seguridad & Privacidad
    setChk('pref-obf-enabled', !!s.obfuscationEnabled);
    setChk('pref-obf-required', !!s.obfuscationRequired);
    setChk('pref-paranoid-mode', !!s.paranoidMode);
    if (s.viewSharedFiles) setVal('pref-view-shared', s.viewSharedFiles);
    setVal('pref-identity-rotation', s.identityRotationHours || '');
    setChk('pref-ich-enabled', s.ichEnabled !== false);
    setChk('pref-swarm-healing', s.swarmHealing !== false);
    setChk('pref-remember-cancelled', s.rememberCancelled !== false);
    setChk('pref-remember-downloaded', s.rememberDownloaded !== false);
    setVal('pref-retention-days', s.historyRetentionDays || 30);

    const webuiPassEl = document.getElementById('pref-webui-password');
    if (webuiPassEl) webuiPassEl.value = '';
    const webuiBadge = document.getElementById('webui-pass-status-badge');
    const clearWebuiBtn = document.getElementById('btn-clear-webui-password');
    const hasWebuiPass = Boolean(s.webuiPasswordEnabled);
    if (webuiBadge) {
      webuiBadge.textContent = hasWebuiPass ? '🔒 Protegida en LAN' : 'Sin contraseña';
      webuiBadge.style.color = hasWebuiPass ? '#4ade80' : 'var(--text-muted)';
      webuiBadge.style.background = hasWebuiPass ? 'rgba(34, 197, 94, 0.14)' : 'rgba(148, 163, 184, 0.14)';
      webuiBadge.style.borderColor = hasWebuiPass ? 'rgba(34, 197, 94, 0.35)' : 'var(--border)';
    }
    if (clearWebuiBtn) {
      clearWebuiBtn.style.display = hasWebuiPass ? 'inline-flex' : 'none';
    }

    // Integración & API
    setVal('pref-jellyfin-url', s.jellyfinUrl || '');
    setVal('pref-jellyfin-url-integration', s.jellyfinUrl || '');
    setVal('pref-nickname', s.nickname || 'eMuleRust');

    // Protocolo MCP & Agentes IA
    setChk('pref-mcp-enabled', s.mcpEnabled !== false);
    if (s.mcpToolProfile) setVal('pref-mcp-profile', s.mcpToolProfile);
    const sessionToken = window.MULE_SESSION?.token || '';
    if (sessionToken) {
      window.mcpAuthToken = sessionToken;
    }
    updateMcpProfileExplainer();
    updateMcpSnippets();
    renderMcpTools();
    setPreferencesDirtyState(false);
  } catch (e) {
    console.error('Error loading preferences:', e);
  }
}

function selectOrganizeMode(enabled) {
  const isMediaCenter = !!enabled;
  const hidden = document.getElementById('pref-organize-enabled');
  if (hidden) hidden.value = isMediaCenter ? 'true' : 'false';
  document.getElementById('organize-mode-card-mediacenter')?.classList.toggle('active', isMediaCenter);
  document.getElementById('organize-mode-card-simple')?.classList.toggle('active', !isMediaCenter);
  const details = document.getElementById('opt-mediacenter-details');
  if (details) details.style.display = isMediaCenter ? 'block' : 'none';
}
window.selectOrganizeMode = selectOrganizeMode;

function selectPlayerProfile(profile, applyPreset = false) {
  const normalized = ['jellyfin', 'kodi', 'local'].includes(profile) ? profile : 'jellyfin';
  const sel = document.getElementById('pref-media-server-profile');
  if (sel) sel.value = normalized;

  ['jellyfin', 'kodi', 'local'].forEach(p => {
    document.getElementById(`usage-player-${p}`)?.classList.toggle('active', p === normalized);
    const fields = document.getElementById(`player-fields-${p}`);
    if (fields) {
      fields.style.display = p === normalized ? (p === 'local' ? 'block' : 'grid') : 'none';
    }
  });

  if (applyPreset) {
    const nfoEl = document.getElementById('pref-generate-nfo-artwork');
    if (nfoEl) {
      nfoEl.checked = normalized !== 'local';
    }
    const modeEl = document.getElementById('pref-usage-mode');
    const curMode = modeEl ? modeEl.value : 'mediaserver';
    if ((normalized === 'kodi' || normalized === 'local') && curMode !== 'server247') {
      selectUsageMode('kodi', false);
    } else if (normalized === 'jellyfin' && curMode === 'kodi') {
      selectUsageMode('mediaserver', false);
    }
    markPreferencesDirty();
  }
}
window.selectPlayerProfile = selectPlayerProfile;

function selectUsageMode(mode, applyPresets = false) {
  const validMode = ['direct', 'kodi', 'mediaserver', 'server247'].includes(mode) ? mode : 'mediaserver';
  const hidden = document.getElementById('pref-usage-mode');
  if (hidden) hidden.value = validMode;

  document.documentElement.dataset.usageMode = validMode;
  try {
    localStorage.setItem('pulsecore_usage_mode', validMode);
  } catch (err) {
    console.debug('No se pudo guardar pulsecore_usage_mode en localStorage:', err);
  }

  const tabSettings = document.getElementById('tab-settings');
  if (tabSettings) tabSettings.dataset.usageMode = validMode;

  ['direct', 'kodi', 'mediaserver', 'server247'].forEach(m => {
    document.getElementById(`usage-card-${m}`)?.classList.toggle('active', m === validMode);
  });

  const isDirect = validMode === 'direct';
  const isKodi = validMode === 'kodi';
  const isMediaServer = validMode === 'mediaserver';
  const isServer247 = validMode === 'server247';

  // Visibilidad de tarjetas, pestañas y bloques contextuales
  const libCard = document.getElementById('opt-card-library-location');
  if (libCard) libCard.style.display = isDirect ? 'none' : '';

  const btnServarr = document.getElementById('btn-opt-servarr');
  if (btnServarr) btnServarr.style.display = isDirect ? 'none' : '';

  const btnInteg = document.getElementById('btn-opt-integration');
  if (btnInteg) btnInteg.style.display = (isDirect || isKodi) ? 'none' : '';

  const btnMcp = document.getElementById('btn-opt-mcp');
  if (btnMcp) btnMcp.style.display = isDirect ? 'none' : '';

  const streamRow = document.getElementById('opt-row-streaming-cap');
  if (streamRow) {
    streamRow.style.display = (isKodi || isMediaServer || isServer247) ? 'flex' : 'none';
  }

  const playerPills = document.getElementById('usage-player-pills');
  if (playerPills) {
    playerPills.style.display = isDirect ? 'none' : 'flex';
  }

  // Si la pestaña activa quedó oculta al cambiar de modo, volver a Almacenamiento
  const activePanel = document.querySelector('#tab-settings .opt-subpanel[style*="display: block"]');
  if (activePanel) {
    const id = activePanel.id;
    if ((isDirect && (id === 'opt-servarr' || id === 'opt-integration' || id === 'opt-mcp')) || (isKodi && id === 'opt-integration')) {
      if (typeof switchOptionsTab === 'function') switchOptionsTab('opt-folders');
    }
  }

  const summaryEl = document.getElementById('usage-mode-summary-text');
  if (summaryEl) {
    const summaries = {
      direct: '📥 Modo Descarga Directa: Filmoteca oculta; solo ves Descargas con buscador P2P directo, carpetas, velocidad y privacidad.',
      kodi: '🛋️ Modo Kodi / Local / DLNA: prioriza carpetas limpias, ficheros .nfo opcionales, subtítulos .es.srt y reproducción local o por Kodi JSON-RPC.',
      mediaserver: '🍿 Modo Servidor Multimedia: adaptado a Jellyfin (100 % libre) con etiquetas TMDB, Auto-Grabber y recorte de subida en streaming.',
      server247: '🖥️ Modo Servidor 24/7 / NAS: muestra todo el panel completo (protección NFS, autoactualización, integraciones *Arr, MCP y cuotas).'
    };
    summaryEl.textContent = summaries[validMode] || '';
  }

  // Si está en Descarga Directa y se encontraba en Filmoteca o Calendario, redirigir a Descargas
  if (isDirect && typeof window.navigateShell === 'function') {
    const mediaSection = document.getElementById('tab-media');
    const isMediaActive = mediaSection && mediaSection.classList.contains('active');
    const sub = mediaSection ? mediaSection.getAttribute('data-media-subview') : '';
    if (isMediaActive && (sub === 'library' || sub === 'calendar')) {
      window.navigateShell('media-queue');
    }
  }

  if (applyPresets) {
    if (isDirect) {
      selectOrganizeMode(false);
    } else {
      selectOrganizeMode(true);
      if (isKodi) {
        selectPlayerProfile('kodi', false);
        const nfo = document.getElementById('pref-generate-nfo-artwork');
        if (nfo) nfo.checked = true;
        const sub = document.getElementById('pref-subtitles-auto');
        if (sub) sub.checked = true;
      } else if (isMediaServer) {
        const curProf = document.getElementById('pref-media-server-profile')?.value || 'jellyfin';
        selectPlayerProfile(curProf === 'kodi' ? 'jellyfin' : curProf, false);
        const grab = document.getElementById('pref-auto-grabber-enabled');
        if (grab) grab.checked = true;
      }
    }
    if (typeof markOptionsDirty === 'function') markOptionsDirty();
  }
}
window.selectUsageMode = selectUsageMode;

async function installPlayerFfmpeg() {
  const btn = document.getElementById('btn-install-ffmpeg');
  if (btn) btn.disabled = true;
  try {
    const res = await client.call('system.installFfmpeg', {});
    if (res && res.ok) {
      showToast('✅ ffmpeg instalado y listo: ' + (res.path || ''));
      if (typeof loadPreferences === 'function') await loadPreferences();
      return;
    }
    const cmd = res?.hint?.command || window.__playerFfmpegHint?.command || 'sudo apt update && sudo apt install -y ffmpeg';
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(cmd).catch(() => {});
    }
    showToast(`📋 Ejecuta en tu terminal: ${cmd}`);
  } catch (err) {
    showToast('❌ Error comprobando ffmpeg: ' + (err.message || err));
  } finally {
    if (btn) btn.disabled = false;
  }
}
window.installPlayerFfmpeg = installPlayerFfmpeg;

async function savePreferences() {
  const btn = document.getElementById('btn-save-preferences');
  const btnLabel = btn ? btn.querySelector('.btn-save-prefs-label') : null;
  const badge = document.getElementById('pref-saved-badge');
  let savedOk = false;
  if (btn) {
    btn.disabled = true;
    if (btnLabel) btnLabel.textContent = 'Guardando...';
  }
  try {
    const payload = {};
    const getStr = id => { const el = document.getElementById(id); return el ? el.value.trim() : null; };
    const getInt = id => { const el = document.getElementById(id); if (!el) return null; const n = parseInt(el.value, 10); return isNaN(n) ? null : n; };
    const getBool = id => { const el = document.getElementById(id); return el ? el.checked : null; };

    // Directorios
    const dlDir = getStr('pref-download-dir');
    if (dlDir !== null) payload.defaultDownloadDir = dlDir;
    const tempDir = getStr('pref-temp-dir');
    if (tempDir !== null) payload.tempDir = tempDir;
    const shareDl = getBool('pref-share-download-dir');
    if (shareDl !== null) payload.shareDownloadDir = shareDl;
    const nasDir = getStr('pref-nas-root-dir');
    if (nasDir !== null) payload.nasRootDir = nasDir;
    const nasReqNfs = getBool('pref-nas-require-nfs');
    if (nasReqNfs !== null) payload.nasRequireNfs = nasReqNfs;
    let movDir = getStr('pref-movies-dir');
    let serDir = getStr('pref-series-dir');
    if (nasDir) {
      const baseLocal = (window.__lastDefaultDownloadDir || dlDir || '').replace(/\/+$/, '');
      if (movDir && baseLocal && movDir === `${baseLocal}/media/Movies`) movDir = '';
      if (serDir && baseLocal && serDir === `${baseLocal}/media/Series`) serDir = '';
    }
    if (movDir !== null) payload.moviesDir = movDir;
    if (serDir !== null) payload.seriesDir = serDir;

    // Conexión
    const capDown = getInt('pref-cap-down');
    if (capDown !== null) payload.capacityDownloadKbs = capDown;
    const capUp = getInt('pref-cap-up');
    if (capUp !== null) payload.capacityUploadKbs = capUp;
    const minUp = getInt('pref-min-upload');
    if (minUp !== null) payload.minUploadKbs = minUp;
    const uss = getBool('pref-uss-enabled');
    if (uss !== null) payload.ussEnabled = uss;
    const idleCap = getInt('pref-idle-upload-cap');
    payload.idleUploadCapKbs = idleCap !== null ? idleCap : 0;
    const streamCap = getInt('pref-streaming-upload-cap');
    payload.streamingUploadCapKbs = streamCap !== null ? streamCap : 0;
    const slotTarget = getInt('pref-smart-slot-target');
    payload.smartSlotTargetKbs = slotTarget !== null ? slotTarget : 0;
    const quotaEco = getInt('pref-quota-eco-upload');
    payload.quotaEcoUploadKbs = quotaEco !== null ? quotaEco : 0;
    const maxG = getInt('pref-max-global');
    if (maxG !== null) { payload.maxGlobalDownloadPeers = maxG; payload.maxConnections = maxG; }
    const maxCMin = getInt('pref-max-conn-min');
    if (maxCMin !== null) payload.maxConnPerMin = maxCMin;
    const maxF = getInt('pref-max-per-file');
    if (maxF !== null) payload.maxPeersPerDownload = maxF;
    const maxA = getInt('pref-max-active-downloads');
    if (maxA !== null && maxA > 0) payload.maxActiveDownloads = maxA;
    const maxQ = getInt('pref-max-upload-queue');
    if (maxQ !== null) payload.maxUploadQueue = maxQ;
    const dailyQ = getInt('pref-daily-quota');
    if (dailyQ !== null) payload.dailyUploadQuotaGb = dailyQ;
    const ramProf = getStr('pref-ram-profile');
    if (ramProf) payload.ramProfile = ramProf;

    // Redes P2P
    const ed2kP = getInt('pref-ed2k-port');
    if (ed2kP !== null && ed2kP > 0) payload.ed2kPort = ed2kP;
    const kadP = getInt('pref-kad-port');
    if (kadP !== null && kadP > 0) payload.kadPort = kadP;
    const upnp = getBool('pref-upnp-enabled');
    if (upnp !== null) payload.upnpEnabled = upnp;
    const udp = getBool('pref-udp-enabled');
    if (udp !== null) payload.udpEnabled = udp;
    const srvRec = getBool('pref-server-reconnect');
    if (srvRec !== null) payload.serverReconnect = srvRec;
    const srvAuto = getBool('pref-server-autoconnect');
    if (srvAuto !== null) payload.serverAutoconnect = srvAuto;
    const srvDead = getBool('pref-server-autoremove-dead');
    if (srvDead !== null) payload.serverAutoremoveDead = srvDead;
    const safeConn = getBool('pref-safe-connect');
    if (safeConn !== null) payload.safeConnect = safeConn;
    const srvUpd = getStr('pref-server-autoupdate-path');
    if (srvUpd !== null) payload.serverAutoupdatePath = srvUpd;

    // Servarr y Modo de Uso Dinámico
    const usageModeVal = getStr('pref-usage-mode');
    if (usageModeVal) payload.usageMode = usageModeVal;
    const orgEl = document.getElementById('pref-organize-enabled');
    if (orgEl) payload.organizeEnabled = orgEl.value !== 'false';
    const msProf = getStr('pref-media-server-profile');
    if (msProf) payload.mediaServerProfile = msProf;
    const nfoEn = getBool('pref-generate-nfo-artwork');
    if (nfoEn !== null) payload.generateNfoAndArtwork = nfoEn;
    const jfUrl = getStr('pref-jellyfin-url');
    if (jfUrl !== null) payload.jellyfinUrl = jfUrl;
    const jfKey = getStr('pref-jellyfin-apikey');
    if (jfKey !== null) payload.jellyfinApiKey = jfKey;
    const kdUrl = getStr('pref-kodi-url');
    if (kdUrl !== null) payload.kodiUrl = kdUrl;
    const autoGrab = getBool('pref-auto-grabber-enabled');
    if (autoGrab !== null) payload.autoGrabberEnabled = autoGrab;
    const upgEn = getBool('pref-quality-upgrade-enabled');
    if (upgEn !== null) payload.qualityUpgradeEnabled = upgEn;
    const maxRes = getStr('pref-quality-max-resolution');
    if (maxRes) payload.qualityMaxResolution = maxRes;
    const antiFake = getBool('pref-scorer-anti-fake');
    if (antiFake !== null) payload.scorerAntiFake = antiFake;
    const cleaner = getBool('pref-cleaner-enabled');
    if (cleaner !== null) payload.cleanerEnabled = cleaner;
    const subAuto = getBool('pref-subtitles-auto');
    if (subAuto !== null) payload.subtitlesAutoDownload = subAuto;
    const subLang = getStr('pref-subtitles-language');
    if (subLang) payload.subtitlesLanguage = subLang;
    const playerAccel = getStr('pref-player-accel-mode');
    if (playerAccel) payload.playerAccelMode = playerAccel;
    const extPlayer = getStr('pref-external-player-mode');
    if (extPlayer) payload.externalPlayerMode = extPlayer;
    const playerMaxQ = getStr('pref-player-max-quality');
    if (playerMaxQ) payload.playerMaxQuality = playerMaxQ;
    const playerAspect = getStr('pref-player-default-aspect');
    if (playerAspect) payload.playerDefaultAspect = playerAspect;
    const playerSubSz = getStr('pref-player-subtitle-size');
    if (playerSubSz) payload.playerSubtitleSize = playerSubSz;
    const playerResume = getBool('pref-player-resume-enabled');
    if (playerResume !== null) payload.playerResumeEnabled = playerResume;
    const playerNext = getBool('pref-player-autoplay-next');
    if (playerNext !== null) payload.playerAutoPlayNext = playerNext;

    // Seguridad & Privacidad
    const obfEn = getBool('pref-obf-enabled');
    if (obfEn !== null) payload.obfuscationEnabled = obfEn;
    const obfReq = getBool('pref-obf-required');
    if (obfReq !== null) payload.obfuscationRequired = obfReq;
    const paranoid = getBool('pref-paranoid-mode');
    if (paranoid !== null) payload.paranoidMode = paranoid;
    const viewShared = getStr('pref-view-shared');
    if (viewShared) payload.viewSharedFiles = viewShared;
    const idRot = getInt('pref-identity-rotation');
    if (idRot !== null) payload.identityRotationHours = idRot;
    const ich = getBool('pref-ich-enabled');
    if (ich !== null) payload.ichEnabled = ich;
    const healing = getBool('pref-swarm-healing');
    if (healing !== null) payload.swarmHealing = healing;
    const remCanc = getBool('pref-remember-cancelled');
    if (remCanc !== null) payload.rememberCancelled = remCanc;
    const remDl = getBool('pref-remember-downloaded');
    if (remDl !== null) payload.rememberDownloaded = remDl;
    const retDays = getInt('pref-retention-days');
    if (retDays !== null) payload.historyRetentionDays = retDays;

    const webuiPassEl = document.getElementById('pref-webui-password');
    const webuiPassVal = webuiPassEl ? webuiPassEl.value : '';
    if (webuiPassVal && webuiPassVal.length > 0) {
      payload.webuiPassword = webuiPassVal;
    }

    // Integración & API
    const jelly = getStr('pref-jellyfin-url');
    if (jelly !== null) payload.jellyfinUrl = jelly;
    const nick = getStr('pref-nickname');
    if (nick) payload.nickname = nick;

    // Protocolo MCP
    const mcpEn = getBool('pref-mcp-enabled');
    if (mcpEn !== null) payload.mcpEnabled = mcpEn;
    const mcpProf = getStr('pref-mcp-profile');
    if (mcpProf) payload.mcpToolProfile = mcpProf;

    await client.call('settings.set', payload);
    if (typeof saveNotificationConfig === 'function') {
      await saveNotificationConfig(true);
    }
    if (payload.webuiPassword) {
      const webuiPassInput = document.getElementById('pref-webui-password');
      if (webuiPassInput) webuiPassInput.value = '';
    }
    await loadPreferences();
    refreshStorage();
    savedOk = true;
    setPreferencesDirtyState(false);
    if (badge) {
      badge.style.display = 'inline-block';
      setTimeout(() => { badge.style.display = 'none'; }, 3500);
    }
  } catch (e) {
    appNotify('Error al guardar opciones: ' + (e.message || JSON.stringify(e)), 'error', '❌');
  } finally {
    if (btn) {
      if (btnLabel) btnLabel.textContent = 'Guardar Opciones';
      if (!savedOk) {
        setPreferencesDirtyState(true);
      }
    }
  }
}

if (document.getElementById('btn-save-preferences')) {
  document.getElementById('btn-save-preferences').onclick = savePreferences;
}

// === ESCÁNER DE ANCHO DE BANDA Y PERFILES INTELIGENTES DE VELOCIDAD ===
let lastBandwidthScanResult = null;
let selectedSmartProfileId = localStorage.getItem('pulsecore_smart_speed_profile') || '';

function getSmartScanBaseContext() {
  const hint = document.getElementById('bw-line-hint')?.value || 'auto';
  const hostMemBytes = lastDiskSpaceInfo?.host?.memTotalBytes || 0;
  const hostRamGb = hostMemBytes > 0 ? hostMemBytes / (1024 * 1024 * 1024) : 4.0;
  const hostOs = lastDiskSpaceInfo?.host?.os || 'linux';
  const isNas = Boolean(lastDiskSpaceInfo?.nas?.nfs?.isNetworkMount);

  if (lastBandwidthScanResult && hint === 'auto') {
    return lastBandwidthScanResult;
  }

  let downMbps = 300;
  let upMbps = 300;
  if (hint !== 'auto') {
    const n = parseInt(hint, 10) || 300;
    downMbps = n;
    upMbps = n;
  } else if (lastBandwidthScanResult) {
    downMbps = lastBandwidthScanResult.downMbps;
    upMbps = lastBandwidthScanResult.upMbps;
  }

  return {
    downMbps,
    upMbps,
    rttMs: lastBandwidthScanResult ? lastBandwidthScanResult.rttMs : 12,
    hostRamGb,
    hostOs,
    isNas,
    isLowRamDevice: hostRamGb > 0 && hostRamGb <= 4.5,
    measured: Boolean(lastBandwidthScanResult)
  };
}

function buildSmartSpeedProfiles(ctx) {
  const capDownKbs = Math.round((ctx.downMbps * 1000) / 8);
  const capUpKbs = Math.round((ctx.upMbps * 1000) / 8);
  const isLowRam = ctx.isLowRamDevice;

  return [
    {
      id: 'eco',
      icon: '🌱',
      title: 'Eco · 24/7 Silencioso',
      tag: isLowRam ? 'Ideal RPi / NAS' : 'Bajo consumo',
      desc: 'Prioriza estabilidad térmica, disco/NAS y navegación sin saturación.',
      capDownKbs,
      capUpKbs,
      dlLimitKbs: Math.max(512, Math.round(capDownKbs * 0.75)),
      ulLimitKbs: Math.max(128, Math.round(capUpKbs * 0.55)),
      ussEnabled: true,
      idleCapKbs: Math.max(128, Math.round(capUpKbs * 0.45)),
      streamCapKbs: Math.max(64, Math.round(capUpKbs * 0.30)),
      smartSlotKbs: 128,
      maxGlobal: 280,
      maxConnMin: 45,
      maxPerFile: 180,
      maxActive: 15,
      ramProfile: 'low'
    },
    {
      id: 'balanced',
      icon: '⚖️',
      title: 'Equilibrado Inteligente',
      tag: 'Recomendado',
      desc: 'Máxima bajada con USS/LEDBAT++ controlando la latencia de subida.',
      capDownKbs,
      capUpKbs,
      dlLimitKbs: 0,
      ulLimitKbs: Math.max(256, Math.round(capUpKbs * 0.80)),
      ussEnabled: true,
      idleCapKbs: 0,
      streamCapKbs: Math.max(128, Math.round(capUpKbs * 0.45)),
      smartSlotKbs: 256,
      maxGlobal: 500,
      maxConnMin: 60,
      maxPerFile: 300,
      maxActive: 25,
      ramProfile: isLowRam ? 'balanced' : 'balanced'
    },
    {
      id: 'streaming',
      icon: '🎬',
      title: 'Prioridad Streaming',
      tag: 'Latencia cero',
      desc: 'Recorta la subida automáticamente al reproducir en Jellyfin o Kodi.',
      capDownKbs,
      capUpKbs,
      dlLimitKbs: Math.max(1024, Math.round(capDownKbs * 0.85)),
      ulLimitKbs: Math.max(200, Math.round(capUpKbs * 0.70)),
      ussEnabled: true,
      idleCapKbs: Math.max(200, Math.round(capUpKbs * 0.70)),
      streamCapKbs: Math.max(64, Math.round(capUpKbs * 0.22)),
      smartSlotKbs: 192,
      maxGlobal: 400,
      maxConnMin: 50,
      maxPerFile: 240,
      maxActive: 20,
      ramProfile: 'balanced'
    },
    {
      id: 'turbo',
      icon: '🚀',
      title: 'Turbo Fibra · Enjambre',
      tag: 'Máximo caudal',
      desc: 'Exprime toda la línea para descargas grandes y compartición agresiva.',
      capDownKbs,
      capUpKbs,
      dlLimitKbs: 0,
      ulLimitKbs: Math.max(512, Math.round(capUpKbs * 0.92)),
      ussEnabled: true,
      idleCapKbs: 0,
      streamCapKbs: Math.max(256, Math.round(capUpKbs * 0.60)),
      smartSlotKbs: 512,
      maxGlobal: isLowRam ? 650 : 900,
      maxConnMin: 120,
      maxPerFile: 450,
      maxActive: 35,
      ramProfile: isLowRam ? 'balanced' : 'high'
    }
  ];
}

function renderSmartSpeedProfiles() {
  const grid = document.getElementById('smart-profile-grid');
  if (!grid) return;
  const ctx = getSmartScanBaseContext();
  const profiles = buildSmartSpeedProfiles(ctx);

  grid.innerHTML = profiles.map(p => {
    const isActive = selectedSmartProfileId === p.id;
    const dlText = p.dlLimitKbs === 0 ? 'Ilimitada' : `${(p.dlLimitKbs / 1024).toFixed(1)} MB/s`;
    const ulText = `${(p.ulLimitKbs / 1024).toFixed(1)} MB/s`;
    return `
      <button type="button" class="smart-profile-card ${isActive ? 'active' : ''}" onclick="applySmartSpeedProfile('${p.id}')">
        <div class="smart-profile-head">
          <span class="smart-profile-title">${p.icon} ${p.title}</span>
          <span class="smart-profile-tag">${p.tag}</span>
        </div>
        <div class="smart-profile-desc">${p.desc}</div>
        <div class="smart-profile-specs">
          <span>⬇ ${dlText}</span>
          <span>⬆ ${ulText}</span>
          <span>🔌 ${p.maxGlobal} conns</span>
          <span>🧠 RAM: ${p.ramProfile}</span>
        </div>
      </button>
    `;
  }).join('');
}

window.refreshSmartProfilesPreview = function() {
  renderSmartSpeedProfiles();
};

async function runSmartBandwidthScanner() {
  const btn = document.getElementById('btn-run-bw-scanner');
  const progWrap = document.getElementById('bw-scanner-progress-wrap');
  const stepEl = document.getElementById('bw-scanner-step');
  const pctEl = document.getElementById('bw-scanner-pct');
  const barEl = document.getElementById('bw-scanner-bar');
  const metricsEl = document.getElementById('bw-scanner-metrics');

  if (btn) {
    btn.disabled = true;
    btn.textContent = '⏳ Escaneando...';
  }
  if (progWrap) progWrap.style.display = 'block';

  const setProg = (pct, label) => {
    if (barEl) barEl.style.width = `${pct}%`;
    if (pctEl) pctEl.textContent = `${pct}%`;
    if (stepEl) stepEl.textContent = label;
  };

  try {
    setProg(18, 'Consultando hardware del servidor y almacenamiento...');
    const diskInfo = await client.call('system.diskSpace', {}).catch(() => lastDiskSpaceInfo);
    const limitsInfo = await client.call('limits.get', {}).catch(() => cachedLimitsInfo);

    setProg(46, 'Midiendo latencia RTT y estabilidad de enlace...');
    const rttSamples = [];
    for (let i = 0; i < 4; i++) {
      const t0 = performance.now();
      await client.call('system.status', {}).catch(() => null);
      rttSamples.push(performance.now() - t0);
    }
    const avgRpcMs = rttSamples.reduce((a, b) => a + b, 0) / Math.max(1, rttSamples.length);

    setProg(75, 'Midiendo caudal efectivo de transferencia...');
    let measuredDownMbps = 0;
    try {
      const tStart = performance.now();
      const resp = await fetch(`/assets/theme.css?scan=${Date.now()}`, { cache: 'no-store' });
      const buf = await resp.arrayBuffer();
      const dtSec = Math.max(0.004, (performance.now() - tStart) / 1000);
      const mbps = (buf.byteLength * 8) / (dtSec * 1_000_000);
      measuredDownMbps = Math.round(Math.max(25, Math.min(1000, mbps)));
    } catch (_) {
      measuredDownMbps = 300;
    }

    const hint = document.getElementById('bw-line-hint')?.value || 'auto';
    const peakSessionDownMbps = sessionPeakDown > 0 ? Math.round((sessionPeakDown * 8) / 1_000_000) : 0;
    const peakSessionUpMbps = sessionPeakUp > 0 ? Math.round((sessionPeakUp * 8) / 1_000_000) : 0;

    let finalDownMbps = hint !== 'auto' ? parseInt(hint, 10) : Math.max(measuredDownMbps, peakSessionDownMbps);
    if (!Number.isFinite(finalDownMbps) || finalDownMbps < 50) finalDownMbps = 300;
    // Normalizar a escalones habituales de fibra si está cerca
    const tiers = [100, 300, 500, 600, 1000];
    if (hint === 'auto') {
      const closest = tiers.find(t => Math.abs(t - finalDownMbps) <= 75);
      if (closest) finalDownMbps = closest;
    }
    const finalUpMbps = hint !== 'auto'
      ? finalDownMbps
      : Math.max(Math.round(finalDownMbps * 0.8), peakSessionUpMbps, 100);

    const ussPing = limitsInfo?.uss?.lowestPingMs || limitsInfo?.uss?.latencyMs || null;
    const rttMs = Math.round(ussPing || avgRpcMs || 10);
    const memBytes = diskInfo?.host?.memTotalBytes || 0;
    const hostRamGb = memBytes > 0 ? (memBytes / (1024 * 1024 * 1024)) : 4.0;
    const hostName = diskInfo?.host?.hostname || 'PulseCore';
    const isNas = Boolean(diskInfo?.nas?.nfs?.isNetworkMount);

    lastBandwidthScanResult = {
      downMbps: finalDownMbps,
      upMbps: finalUpMbps,
      rttMs,
      hostRamGb,
      hostOs: diskInfo?.host?.os || 'linux',
      hostName,
      isNas,
      isLowRamDevice: hostRamGb <= 4.5,
      measured: true
    };

    setProg(100, 'Escaneo completado · Perfiles recalculados a tu medida');

    if (metricsEl) {
      metricsEl.style.display = 'grid';
      metricsEl.innerHTML = `
        <div class="bw-scan-stat"><span>Bajada estimada</span><strong>${finalDownMbps} Mbps (${Math.round(finalDownMbps / 8)} MB/s)</strong></div>
        <div class="bw-scan-stat"><span>Subida estimada</span><strong>${finalUpMbps} Mbps (${Math.round(finalUpMbps / 8)} MB/s)</strong></div>
        <div class="bw-scan-stat"><span>Latencia RTT</span><strong>${rttMs} ms</strong></div>
        <div class="bw-scan-stat"><span>Equipo detectado</span><strong>${escapeHtml(hostName)} · ${hostRamGb.toFixed(1)} GB${isNas ? ' · NAS' : ''}</strong></div>
      `;
    }

    renderSmartSpeedProfiles();
    showToast('Escaneo completado: selecciona un perfil a medida', 'success', '📡');
  } finally {
    if (btn) {
      btn.disabled = false;
      btn.textContent = '📡 Escanear Red y Equipo';
    }
  }
}

async function applySmartSpeedProfile(profileId) {
  const ctx = getSmartScanBaseContext();
  const profile = buildSmartSpeedProfiles(ctx).find(p => p.id === profileId);
  if (!profile) return;

  const setVal = (id, v) => { const el = document.getElementById(id); if (el) el.value = String(v); };
  const setChk = (id, v) => { const el = document.getElementById(id); if (el) el.checked = Boolean(v); };

  setVal('pref-cap-down', profile.capDownKbs);
  setVal('pref-cap-up', profile.capUpKbs);
  setChk('pref-uss-enabled', profile.ussEnabled);
  setVal('pref-idle-upload-cap', profile.idleCapKbs);
  setVal('pref-streaming-upload-cap', profile.streamCapKbs);
  setVal('pref-smart-slot-target', profile.smartSlotKbs);
  setVal('pref-max-global', profile.maxGlobal);
  setVal('pref-max-conn-min', profile.maxConnMin);
  setVal('pref-max-per-file', profile.maxPerFile);
  setVal('pref-max-active-downloads', profile.maxActive);
  setVal('pref-ram-profile', profile.ramProfile);
  updateRamProfileBadge();

  selectedSmartProfileId = profile.id;
  try { localStorage.setItem('pulsecore_smart_speed_profile', profile.id); } catch (_) { /* Ignorar */ }
  renderSmartSpeedProfiles();

  const badge = document.getElementById('smart-profile-active-badge');
  if (badge) {
    badge.textContent = `${profile.icon} ${profile.title}`;
    badge.style.display = 'inline-flex';
  }

  try {
    await client.call('limits.set', {
      downloadLimit: profile.dlLimitKbs,
      uploadLimit: profile.ulLimitKbs,
      connectionsPerMinute: profile.maxConnMin,
      smartSlotTargetKbs: profile.smartSlotKbs,
      uss: {
        enabled: profile.ussEnabled,
        maxUploadBytesPerSec: profile.ulLimitKbs * 1024,
        idleUploadCapBytesPerSec: profile.idleCapKbs * 1024,
        streamingUploadCapBytesPerSec: profile.streamCapKbs * 1024
      }
    });
    await savePreferences();
    showToast(`Perfil "${profile.title}" aplicado y guardado`, 'success', profile.icon);
  } catch (e) {
    showToast(`Error aplicando perfil: ${e.message || e}`, 'error', '❌');
  }
}

window.runSmartBandwidthScanner = runSmartBandwidthScanner;
window.applySmartSpeedProfile = applySmartSpeedProfile;
renderSmartSpeedProfiles();

