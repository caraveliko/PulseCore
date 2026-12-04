/* ==========================================================================
   Videodrome — Núcleo del Reproductor de Vídeo (Estado, Streaming y Media Session)
   Regla de idioma: todos los comentarios están redactados en español de España.
   ========================================================================== */

(() => {
  'use strict';

  const PROGRESS_SAVE_INTERVAL_MS = 12000;
  const NEXT_EPISODE_PROMPT_SECONDS = 40;
  const RESUME_MIN_THRESHOLD_SECONDS = 5;
  const AUTO_NEXT_COUNTDOWN_SECS = 5;

  const state = {
    isOpen: false,
    isLocked: false,
    isDraggingProgress: false,
    source: null,
    id: null,
    info: null,
    isTranscoding: false,
    seekOffsetSeconds: 0,
    totalDurationSeconds: 0,
    audioTrackIndex: 0,
    subtitleTrackId: null,
    subtitleOffsetMs: 0,
    resumePendingSeconds: 0,
    resumeEnabled: true,
    lastProgressSaveMs: 0,
    brightness: 1,
    hasTriedTranscodeFallback: false,
    autoNextTimer: null,
    autoNextRemaining: 0,
  };

  function getEl(id) {
    return document.getElementById(id);
  }

  function buildAuthQuery(extraParams = {}) {
    const params = new URLSearchParams();
    if (typeof client !== 'undefined' && client && client.token) {
      params.set('token', client.token);
    }
    for (const [k, v] of Object.entries(extraParams)) {
      if (v !== undefined && v !== null && v !== '') {
        params.set(k, String(v));
      }
    }
    const qs = params.toString();
    return qs ? `?${qs}` : '';
  }

  function formatPlayerTime(totalSeconds) {
    if (!Number.isFinite(totalSeconds) || totalSeconds < 0) return '00:00';
    const secs = Math.floor(totalSeconds);
    const h = Math.floor(secs / 3600);
    const m = Math.floor((secs % 3600) / 60);
    const s = secs % 60;
    const mm = String(m).padStart(2, '0');
    const ss = String(s).padStart(2, '0');
    return h > 0 ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
  }

  function getCurrentPlaybackTime() {
    const video = getEl('pc-player-video');
    const raw = video && Number.isFinite(video.currentTime) ? video.currentTime : 0;
    return state.isTranscoding ? state.seekOffsetSeconds + raw : raw;
  }

  function getEffectiveDuration() {
    const video = getEl('pc-player-video');
    if (state.totalDurationSeconds > 0) return state.totalDurationSeconds;
    if (video && Number.isFinite(video.duration) && video.duration > 0) {
      return video.duration;
    }
    return 0;
  }

  function savePlaybackProgress(force = false) {
    if (!state.isOpen || !state.resumeEnabled || !state.source || !state.id) return;
    const now = Date.now();
    if (!force && now - state.lastProgressSaveMs < PROGRESS_SAVE_INTERVAL_MS) return;
    state.lastProgressSaveMs = now;

    const current = getCurrentPlaybackTime();
    const duration = getEffectiveDuration();
    if (!Number.isFinite(current) || current < 1) return;

    const url = `/api/media/progress/${encodeURIComponent(state.source)}/${encodeURIComponent(state.id)}${buildAuthQuery()}`;
    fetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      keepalive: true,
      body: JSON.stringify({
        positionSeconds: current,
        durationSeconds: duration,
        audioTrackIndex: state.audioTrackIndex,
        subtitleTrackId: state.subtitleTrackId,
        subtitleOffsetMs: state.subtitleOffsetMs,
      }),
    }).catch(() => {});
  }

  function clearAutoNextCountdown() {
    if (state.autoNextTimer) {
      clearInterval(state.autoNextTimer);
      state.autoNextTimer = null;
    }
    state.autoNextRemaining = 0;
  }

  function startAutoNextCountdown() {
    if (!state.info?.nextEpisode || !state.info.playerPrefs?.autoPlayNext) return;
    clearAutoNextCountdown();
    state.autoNextRemaining = AUTO_NEXT_COUNTDOWN_SECS;
    const btn = getEl('pc-player-next-ep-btn');
    const lbl = getEl('pc-player-next-ep-label');
    if (btn) btn.style.display = 'inline-flex';
    const updateLbl = () => {
      if (lbl) {
        lbl.textContent = `Siguiente en ${state.autoNextRemaining}s · ${state.info.nextEpisode.subtitle || 'Episodio'}`;
      }
    };
    updateLbl();
    state.autoNextTimer = setInterval(() => {
      state.autoNextRemaining -= 1;
      if (state.autoNextRemaining <= 0) {
        clearAutoNextCountdown();
        if (state.isOpen && state.info?.nextEpisode) {
          savePlaybackProgress(true);
          openPulseVideoPlayer(state.info.nextEpisode);
        }
        return;
      }
      updateLbl();
    }, 1000);
  }

  function updateNextEpisodePrompt(current, duration) {
    if (state.autoNextTimer) return;
    const btn = getEl('pc-player-next-ep-btn');
    const lbl = getEl('pc-player-next-ep-label');
    if (!btn || !state.info || !state.info.nextEpisode) {
      if (btn) btn.style.display = 'none';
      return;
    }
    const remaining = duration - current;
    const show = duration > 60 && remaining > 0 && remaining <= NEXT_EPISODE_PROMPT_SECONDS;
    btn.style.display = show ? 'inline-flex' : 'none';
    if (show && lbl) {
      lbl.textContent = `Siguiente: ${state.info.nextEpisode.subtitle || 'Episodio'}`;
    }
  }

  function shiftTrackCues(track, offsetSeconds) {
    if (!track || !track.cues) return;
    for (let i = 0; i < track.cues.length; i++) {
      const cue = track.cues[i];
      const baseStart = cue.__pcOrigStart !== undefined ? cue.__pcOrigStart : cue.startTime;
      const baseEnd = cue.__pcOrigEnd !== undefined ? cue.__pcOrigEnd : cue.endTime;
      cue.__pcOrigStart = baseStart;
      cue.__pcOrigEnd = baseEnd;
      cue.startTime = Math.max(0, baseStart + offsetSeconds);
      cue.endTime = Math.max(cue.startTime + 0.05, baseEnd + offsetSeconds);
    }
  }

  function applySubtitleOffsetToActiveTrack() {
    const video = getEl('pc-player-video');
    if (!video || !video.textTracks) return;
    const offsetSec = state.subtitleOffsetMs / 1000;
    for (let i = 0; i < video.textTracks.length; i++) {
      const tr = video.textTracks[i];
      if (tr.mode === 'showing') {
        shiftTrackCues(tr, offsetSec);
      }
    }
  }

  function applySubtitleSelection(val) {
    const video = getEl('pc-player-video');
    if (!video || !video.textTracks) return;
    const list = Array.isArray(state.info?.subtitles) ? state.info.subtitles : [];
    if (val === 'off') {
      state.subtitleTrackId = 'off';
    } else if (list[Number(val)]) {
      state.subtitleTrackId = list[Number(val)].id;
    }
    for (let i = 0; i < video.textTracks.length; i++) {
      video.textTracks[i].mode = (val !== 'off' && Number(val) === i) ? 'showing' : 'disabled';
    }
    applySubtitleOffsetToActiveTrack();
  }

  function setupMediaSession(title, subtitle) {
    if (!('mediaSession' in navigator)) return;
    try {
      navigator.mediaSession.metadata = new MediaMetadata({
        title: title || 'Videodrome',
        artist: subtitle || 'Reproducción local',
        album: 'Videodrome Filmoteca',
      });
      navigator.mediaSession.setActionHandler('play', () => window.__pcPlayerUi?.togglePlayPause());
      navigator.mediaSession.setActionHandler('pause', () => window.__pcPlayerUi?.togglePlayPause());
      navigator.mediaSession.setActionHandler('seekbackward', () => {
        seekToSeconds(getCurrentPlaybackTime() - 10);
      });
      navigator.mediaSession.setActionHandler('seekforward', () => {
        seekToSeconds(getCurrentPlaybackTime() + 10);
      });
    } catch (err) {
      console.debug('[Videodrome MediaSession]', err);
    }
  }

  function clearMediaSession() {
    if (!('mediaSession' in navigator)) return;
    try {
      navigator.mediaSession.metadata = null;
      ['play', 'pause', 'seekbackward', 'seekforward'].forEach((a) => {
        navigator.mediaSession.setActionHandler(a, null);
      });
    } catch (_) {}
  }

  function loadVideoStream({ transcode, startSeconds }) {
    const video = getEl('pc-player-video');
    if (!video || !state.source || !state.id) return;

    clearAutoNextCountdown();
    state.isTranscoding = Boolean(transcode);
    state.seekOffsetSeconds = state.isTranscoding && startSeconds > 0 ? startSeconds : 0;
    window.__pcPlayerUi?.updateModeBadge();
    window.__pcPlayerUi?.setSpinnerVisible(true);

    const query = buildAuthQuery({
      transcode: state.isTranscoding ? 1 : undefined,
      start: state.isTranscoding && startSeconds > 0 ? startSeconds.toFixed(2) : undefined,
      audio: state.audioTrackIndex > 0 ? state.audioTrackIndex : undefined,
    });
    video.src = `/api/media/stream/${encodeURIComponent(state.source)}/${encodeURIComponent(state.id)}${query}`;
    video.load();
    video.play().catch((err) => {
      console.debug('[Videodrome Player] auto-play diferido:', err);
    });
  }

  function seekToSeconds(targetSeconds) {
    const video = getEl('pc-player-video');
    if (!video) return;
    const duration = getEffectiveDuration();
    const clamped = duration > 0
      ? Math.max(0, Math.min(duration - 0.5, targetSeconds))
      : Math.max(0, targetSeconds);

    if (state.isTranscoding) {
      loadVideoStream({ transcode: true, startSeconds: clamped });
    } else {
      video.currentTime = clamped;
    }
    window.__pcPlayerUi?.updateProgressUi();
  }

  function populateAudioTracks(tracks, preferredIndex) {
    const row = getEl('pc-player-pop-audio-row');
    const select = getEl('pc-player-audio-select');
    if (!row || !select) return;

    const list = Array.isArray(tracks) ? tracks : [];
    select.innerHTML = '';
    if (list.length <= 1) {
      row.style.display = 'none';
      state.audioTrackIndex = 0;
      return;
    }

    row.style.display = 'flex';
    list.forEach((tr) => {
      const opt = document.createElement('option');
      opt.value = String(tr.index);
      opt.textContent = tr.label || `Pista ${tr.index + 1}`;
      select.appendChild(opt);
    });

    const validIdx = Number.isInteger(preferredIndex) && preferredIndex >= 0 && preferredIndex < list.length
      ? preferredIndex
      : 0;
    state.audioTrackIndex = validIdx;
    select.value = String(validIdx);
  }

  function populateSubtitles(tracks, preferredTrackId) {
    const video = getEl('pc-player-video');
    const select = getEl('pc-player-sub-select');
    if (!video || !select) return;

    video.querySelectorAll('track').forEach(t => t.remove());
    select.innerHTML = '<option value="off">Desactivados</option>';

    const list = Array.isArray(tracks) ? tracks : [];
    list.forEach((tr, idx) => {
      const trackEl = document.createElement('track');
      trackEl.kind = 'subtitles';
      trackEl.label = tr.label || `Pista ${idx + 1}`;
      trackEl.srclang = tr.lang || 'und';
      trackEl.src = `/api/media/subtitles/${encodeURIComponent(state.source)}/${encodeURIComponent(state.id)}/${encodeURIComponent(tr.id)}${buildAuthQuery()}`;
      trackEl.addEventListener('load', applySubtitleOffsetToActiveTrack);
      trackEl.addEventListener('cuechange', applySubtitleOffsetToActiveTrack);
      video.appendChild(trackEl);

      const opt = document.createElement('option');
      opt.value = String(idx);
      opt.textContent = tr.label || tr.id;
      select.appendChild(opt);
    });

    let selectedIdx = -1;
    if (preferredTrackId === 'off') {
      selectedIdx = -1;
    } else if (preferredTrackId) {
      selectedIdx = list.findIndex(t => t.id === preferredTrackId);
    } else {
      selectedIdx = list.findIndex(t => t.lang === 'es');
    }

    if (selectedIdx >= 0) {
      select.value = String(selectedIdx);
      state.subtitleTrackId = list[selectedIdx].id;
      applySubtitleSelection(String(selectedIdx));
    } else {
      select.value = 'off';
      state.subtitleTrackId = 'off';
      applySubtitleSelection('off');
    }
  }

  function closePulseVideoPlayer() {
    savePlaybackProgress(true);
    clearAutoNextCountdown();
    clearMediaSession();

    const overlay = getEl('pc-player-overlay');
    const video = getEl('pc-player-video');
    const pop = getEl('pc-player-settings-popover');
    if (document.fullscreenElement) {
      screen.orientation?.unlock?.();
      document.exitFullscreen?.().catch(() => {});
    }
    if (pop) pop.style.display = 'none';
    if (video) {
      video.pause();
      video.style.filter = '';
      video.removeAttribute('src');
      video.querySelectorAll('track').forEach(t => t.remove());
      video.load();
    }
    if (overlay) {
      overlay.classList.remove('is-open', 'is-idle', 'is-locked');
    }
    state.isOpen = false;
    state.isLocked = false;
    state.source = null;
    state.id = null;
    state.info = null;
    state.isTranscoding = false;
    state.seekOffsetSeconds = 0;
    state.totalDurationSeconds = 0;
    state.resumePendingSeconds = 0;
    state.brightness = 1;
    state.hasTriedTranscodeFallback = false;
  }

  async function openPulseVideoPlayer({ source, id, title, subtitle }) {
    if (!source || !id) return;
    const overlay = getEl('pc-player-overlay');
    const titleEl = getEl('pc-player-title');
    const subEl = getEl('pc-player-subtitle');
    const speedSel = getEl('pc-player-speed-select');
    const video = getEl('pc-player-video');
    const nextBtn = getEl('pc-player-next-ep-btn');
    if (!overlay || !video) return;

    clearAutoNextCountdown();
    state.isOpen = true;
    state.isLocked = false;
    state.source = source;
    state.id = id;
    state.seekOffsetSeconds = 0;
    state.totalDurationSeconds = 0;
    state.audioTrackIndex = 0;
    state.subtitleTrackId = null;
    state.subtitleOffsetMs = 0;
    state.resumePendingSeconds = 0;
    state.brightness = 1;
    state.hasTriedTranscodeFallback = false;

    video.style.filter = '';
    const errBox = getEl('pc-player-error-box');
    if (errBox) errBox.style.display = 'none';
    if (nextBtn) nextBtn.style.display = 'none';
    if (titleEl) titleEl.textContent = title || 'Cargando vídeo…';
    if (subEl) subEl.textContent = subtitle || '';
    if (speedSel) {
      speedSel.value = '1';
      video.playbackRate = 1;
    }

    overlay.classList.add('is-open');
    overlay.classList.remove('is-idle', 'is-locked');
    window.__pcPlayerUi?.setSpinnerVisible(true);
    window.__pcPlayerUi?.updateVolumeUi();
    window.__pcPlayerUi?.updateSubtitleSyncUi();
    window.__pcPlayerUi?.resetIdleTimer();

    try {
      const resp = await fetch(
        `/api/media/info/${encodeURIComponent(source)}/${encodeURIComponent(id)}${buildAuthQuery()}`,
      );
      if (!resp.ok) {
        const errBody = await resp.json().catch(() => ({}));
        throw new Error(errBody.error || `Error HTTP ${resp.status}`);
      }
      const info = await resp.json();
      if (!state.isOpen) return;

      state.info = info;
      state.totalDurationSeconds = Number(info.durationSeconds) || 0;
      state.resumeEnabled = info.playerPrefs?.resumeEnabled !== false;
      overlay.dataset.subSize = info.playerPrefs?.subtitleSize || 'medium';
      window.__pcPlayerUi?.applyAspectRatio(info.playerPrefs?.defaultAspect || 'contain');

      const finalTitle = info.title || title || info.fileName || 'Vídeo';
      const finalSub = info.subtitle || subtitle || info.fileName || '';
      if (titleEl) titleEl.textContent = finalTitle;
      if (subEl) subEl.textContent = finalSub;
      setupMediaSession(finalTitle, finalSub);

      const saved = info.playbackState;
      const startSec = saved && !saved.completed && saved.positionSeconds > RESUME_MIN_THRESHOLD_SECONDS
        ? Number(saved.positionSeconds)
        : 0;

      state.subtitleOffsetMs = saved && Number.isFinite(saved.subtitleOffsetMs)
        ? Number(saved.subtitleOffsetMs)
        : 0;
      window.__pcPlayerUi?.updateSubtitleSyncUi();

      populateAudioTracks(info.audioTracks, saved?.audioTrackIndex);
      populateSubtitles(info.subtitles, saved?.subtitleTrackId);

      const useTranscode = !info.nativePlayable || state.audioTrackIndex > 0;
      if (useTranscode && !info.ffmpegAvailable) {
        window.__pcPlayerUi?.setSpinnerVisible(false);
        const errBox = getEl('pc-player-error-box');
        if (errBox) errBox.style.display = 'flex';
        return;
      }

      if (startSec > 0 && !useTranscode) {
        state.resumePendingSeconds = startSec;
      }
      if (startSec > 0) {
        window.__pcPlayerUi?.showOsd(`↺ Reanudado en ${formatPlayerTime(startSec)}`);
      }

      loadVideoStream({ transcode: useTranscode, startSeconds: useTranscode ? startSec : 0 });
    } catch (err) {
      console.error('[Videodrome Player] error al abrir vídeo:', err);
      window.__pcPlayerUi?.setSpinnerVisible(false);
      if (typeof showToast === 'function') {
        showToast('❌ No se pudo reproducir el vídeo: ' + (err.message || err));
      }
      closePulseVideoPlayer();
    }
  }

  window.__pcPlayerCore = {
    state,
    getEl,
    formatPlayerTime,
    getCurrentPlaybackTime,
    getEffectiveDuration,
    savePlaybackProgress,
    updateNextEpisodePrompt,
    startAutoNextCountdown,
    clearAutoNextCountdown,
    applySubtitleOffsetToActiveTrack,
    applySubtitleSelection,
    loadVideoStream,
    seekToSeconds,
  };
  /**
   * Abre una película o episodio en el reproductor externo configurado (Windows o Linux):
   * - m3u: descarga una lista #EXTM3U universal (VLC, mpv, MPC-HC, sistema) con subtítulo opcional.
   * - vlc / mpv / potplayer: lanza el esquema URI del reproductor sobre la URL de streaming.
   * - copy: copia la URL directa de streaming al portapapeles.
   */
  async function openExternalMediaPlayer({ source, id, title, subtitle }) {
    if (!source || !id) return;
    const origin = window.location.origin;
    const authQ = buildAuthQuery();
    const streamUrl = `${origin}/api/media/stream/${encodeURIComponent(source)}/${encodeURIComponent(id)}${authQ}`;
    const displayTitle = [title, subtitle].filter(Boolean).join(' - ') || 'Videodrome';
    const modeEl = getEl('pref-external-player-mode');
    const mode = (modeEl && modeEl.value) ? modeEl.value : 'm3u';

    if (mode === 'copy') {
      try {
        await navigator.clipboard.writeText(streamUrl);
        if (typeof showToast === 'function') showToast('📋 URL de streaming copiada al portapapeles');
      } catch (err) {
        console.debug('[External Player] fallo al copiar al portapapeles:', err);
        if (typeof showToast === 'function') showToast(`URL: ${streamUrl}`);
      }
      return;
    }

    if (mode === 'vlc' || mode === 'mpv' || mode === 'potplayer') {
      window.location.assign(`${mode}://${streamUrl}`);
      return;
    }

    let subLine = '';
    try {
      const infoRes = await fetch(`/api/media/info/${encodeURIComponent(source)}/${encodeURIComponent(id)}${authQ}`);
      if (infoRes.ok) {
        const info = await infoRes.json();
        const firstSub = Array.isArray(info.subtitles) && info.subtitles[0];
        if (firstSub && firstSub.track) {
          const subUrl = `${origin}/api/media/subtitles/${encodeURIComponent(source)}/${encodeURIComponent(id)}/${encodeURIComponent(firstSub.track)}${authQ}`;
          subLine = `#EXTVLCOPT:sub-file=${subUrl}\n`;
        }
      }
    } catch (err) {
      console.debug('[External Player] no se pudieron consultar subtítulos para .m3u:', err);
    }

    const m3uContent = `#EXTM3U\n#EXTINF:-1,${displayTitle.replace(/[\r\n]+/g, ' ')}\n${subLine}${streamUrl}\n`;
    const blob = new Blob([m3uContent], { type: 'audio/x-mpegurl;charset=utf-8' });
    const blobUrl = URL.createObjectURL(blob);
    const a = document.createElement('a');
    const safeName = displayTitle.replace(/[\\/:*?"<>|]+/g, '_').slice(0, 80) || 'videodrome';
    a.href = blobUrl;
    a.download = `${safeName}.m3u`;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(blobUrl), 5000);
    if (typeof showToast === 'function') {
      showToast('🎬 Lista .m3u generada para tu reproductor del sistema');
    }
  }

  window.openPulseVideoPlayer = openPulseVideoPlayer;
  window.closePulseVideoPlayer = closePulseVideoPlayer;
  window.openExternalMediaPlayer = openExternalMediaPlayer;
})();
