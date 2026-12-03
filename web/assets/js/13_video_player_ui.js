/* ==========================================================================
   Videodrome — Interfaz, Gestos Táctiles y Atajos del Reproductor de Vídeo
   Regla de idioma: todos los comentarios están redactados en español de España.
   ========================================================================== */

(() => {
  'use strict';

  const IDLE_HIDE_DELAY_MS = 3000;
  const SEEK_STEP_SECONDS = 10;
  const VOLUME_STEP = 0.05;
  const SUBTITLE_OFFSET_STEP_MS = 500;
  const FRAME_STEP_SECONDS = 1 / 24;

  let idleTimer = null;
  let osdTimer = null;
  let lastUnlockTapMs = 0;
  let lastVideoTapMs = 0;

  function core() {
    return window.__pcPlayerCore;
  }

  function showOsd(text) {
    const osd = core()?.getEl('pc-player-osd');
    if (!osd) return;
    osd.textContent = text;
    osd.classList.add('is-visible');
    if (osdTimer) clearTimeout(osdTimer);
    osdTimer = setTimeout(() => {
      osd.classList.remove('is-visible');
    }, 950);
  }

  function setSpinnerVisible(visible) {
    const sp = core()?.getEl('pc-player-spinner');
    if (sp) sp.classList.toggle('is-visible', Boolean(visible));
  }

  function resetIdleTimer() {
    const c = core();
    if (!c) return;
    const overlay = c.getEl('pc-player-overlay');
    const video = c.getEl('pc-player-video');
    if (!overlay) return;
    overlay.classList.remove('is-idle');
    if (idleTimer) clearTimeout(idleTimer);
    if (video && !video.paused && c.state.isOpen) {
      idleTimer = setTimeout(() => {
        if (c.state.isOpen && video && !video.paused) {
          overlay.classList.add('is-idle');
          const pop = c.getEl('pc-player-settings-popover');
          if (pop) pop.style.display = 'none';
        }
      }, IDLE_HIDE_DELAY_MS);
    }
  }

  function updateProgressUi(overrideRatio = null) {
    const c = core();
    if (!c) return;
    const video = c.getEl('pc-player-video');
    const fill = c.getEl('pc-player-progress-fill');
    const thumb = c.getEl('pc-player-progress-thumb');
    const bufferEl = c.getEl('pc-player-progress-buffer');
    const timeEl = c.getEl('pc-player-time-display');
    if (!video) return;

    const duration = c.getEffectiveDuration();
    const current = overrideRatio !== null && duration > 0
      ? overrideRatio * duration
      : c.getCurrentPlaybackTime();
    const pct = duration > 0 ? Math.min(100, Math.max(0, (current / duration) * 100)) : 0;

    if (fill) fill.style.width = `${pct}%`;
    if (thumb) thumb.style.left = `${pct}%`;
    if (timeEl) {
      timeEl.textContent = `${c.formatPlayerTime(current)} / ${duration > 0 ? c.formatPlayerTime(duration) : '--:--'}`;
    }

    if (bufferEl && duration > 0 && video.buffered && video.buffered.length > 0 && !c.state.isTranscoding) {
      const bufEnd = video.buffered.end(video.buffered.length - 1);
      bufferEl.style.width = `${Math.min(100, Math.max(0, (bufEnd / duration) * 100))}%`;
    } else if (bufferEl && c.state.isTranscoding) {
      bufferEl.style.width = '0%';
    }

    c.updateNextEpisodePrompt(current, duration);
    if (!video.paused && overrideRatio === null) {
      c.savePlaybackProgress(false);
    }
  }

  function updatePlayButtonUi() {
    const c = core();
    const video = c?.getEl('pc-player-video');
    const btn = c?.getEl('pc-player-play-btn');
    if (!video || !btn) return;
    btn.innerHTML = video.paused
      ? '<svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor"><polygon points="6 4 20 12 6 20 6 4"></polygon></svg>'
      : '<svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4" width="4" height="16"></rect><rect x="14" y="4" width="4" height="16"></rect></svg>';
    btn.title = video.paused ? 'Reproducir (Espacio)' : 'Pausar (Espacio)';
  }

  function updateVolumeUi() {
    const c = core();
    const video = c?.getEl('pc-player-video');
    const slider = c?.getEl('pc-player-volume-slider');
    const muteBtn = c?.getEl('pc-player-mute-btn');
    if (!video) return;
    if (slider) slider.value = video.muted ? '0' : String(video.volume);
    if (muteBtn) {
      muteBtn.textContent = video.muted || video.volume === 0 ? '🔇' : (video.volume < 0.5 ? '🔉' : '🔊');
    }
  }

  function updateModeBadge() {
    const c = core();
    const pill = c?.getEl('pc-player-mode-pill');
    if (!c || !pill) return;
    if (c.state.isTranscoding) {
      const accel = c.state.info?.playerPrefs?.accelMode || 'auto';
      pill.textContent = accel !== 'auto' ? `Transcodificación (${accel})` : 'Transcodificación al vuelo';
      pill.classList.add('is-transcode');
    } else {
      pill.textContent = 'Reproducción directa';
      pill.classList.remove('is-transcode');
    }
  }

  function updateSubtitleSyncUi() {
    const c = core();
    const valEl = c?.getEl('pc-player-sub-offset-val');
    if (c && valEl) {
      const secs = (c.state.subtitleOffsetMs / 1000).toFixed(1);
      valEl.textContent = `${c.state.subtitleOffsetMs > 0 ? '+' : ''}${secs}s`;
    }
  }

  function setScreenLocked(locked) {
    const c = core();
    const overlay = c?.getEl('pc-player-overlay');
    if (!c || !overlay) return;
    c.state.isLocked = Boolean(locked);
    overlay.classList.toggle('is-locked', c.state.isLocked);
    if (c.state.isLocked) {
      const pop = c.getEl('pc-player-settings-popover');
      if (pop) pop.style.display = 'none';
      showOsd('🔒 Controles bloqueados');
    } else {
      showOsd('🔓 Controles desbloqueados');
      resetIdleTimer();
    }
  }

  function applyAspectRatio(aspect) {
    const c = core();
    const video = c?.getEl('pc-player-video');
    const sel = c?.getEl('pc-player-aspect-select');
    const val = ['contain', 'cover', 'fill'].includes(aspect) ? aspect : 'contain';
    if (video) video.dataset.aspect = val;
    if (sel) sel.value = val;
  }

  function togglePlayPause() {
    const c = core();
    if (!c || c.state.isLocked) return;
    const video = c.getEl('pc-player-video');
    if (!video) return;
    c.clearAutoNextCountdown();
    if (video.paused) {
      video.play().catch((err) => console.debug('[Videodrome Player] play error:', err));
      showOsd('▶ Reproduciendo');
    } else {
      video.pause();
      c.savePlaybackProgress(true);
      showOsd('⏸ Pausado');
    }
    resetIdleTimer();
  }

  function toggleFullscreen() {
    const overlay = core()?.getEl('pc-player-overlay');
    if (!overlay) return;
    if (!document.fullscreenElement) {
      overlay.requestFullscreen?.().then(() => {
        screen.orientation?.lock?.('landscape').catch(() => {});
      }).catch(() => {});
    } else {
      screen.orientation?.unlock?.();
      document.exitFullscreen?.().catch(() => {});
    }
  }

  function setupProgressScrubbing(progressWrap, timePreview) {
    const c = core();
    if (!c || !progressWrap) return;
    const computeRatio = (clientX) => {
      const rect = progressWrap.getBoundingClientRect();
      return rect.width > 0 ? Math.min(1, Math.max(0, (clientX - rect.left) / rect.width)) : 0;
    };
    const updatePreview = (ratio) => {
      const dur = c.getEffectiveDuration();
      if (timePreview) {
        timePreview.style.left = `${ratio * 100}%`;
        timePreview.textContent = dur > 0 ? c.formatPlayerTime(ratio * dur) : '--:--';
      }
    };

    progressWrap.addEventListener('pointerdown', (e) => {
      if (c.state.isLocked) return;
      c.state.isDraggingProgress = true;
      progressWrap.setPointerCapture?.(e.pointerId);
      const ratio = computeRatio(e.clientX);
      updatePreview(ratio);
      updateProgressUi(ratio);
    });

    progressWrap.addEventListener('pointermove', (e) => {
      const ratio = computeRatio(e.clientX);
      updatePreview(ratio);
      if (c.state.isDraggingProgress) {
        updateProgressUi(ratio);
      }
    });

    progressWrap.addEventListener('pointerup', (e) => {
      if (!c.state.isDraggingProgress) return;
      c.state.isDraggingProgress = false;
      progressWrap.releasePointerCapture?.(e.pointerId);
      const ratio = computeRatio(e.clientX);
      const dur = c.getEffectiveDuration();
      if (dur > 0) {
        c.seekToSeconds(ratio * dur);
        c.savePlaybackProgress(true);
      }
    });
  }

  function setupTouchVerticalGestures(video) {
    const c = core();
    if (!c || !video) return;
    let touchStartY = 0;
    let touchSide = null;
    let startVal = 0;
    let gestureMoved = false;

    video.addEventListener('touchstart', (e) => {
      if (c.state.isLocked || e.touches.length !== 1) return;
      const t = e.touches[0];
      const rect = video.getBoundingClientRect();
      touchStartY = t.clientY;
      touchSide = (t.clientX - rect.left) < rect.width / 2 ? 'left' : 'right';
      startVal = touchSide === 'right' ? video.volume : c.state.brightness;
      gestureMoved = false;
    }, { passive: true });

    video.addEventListener('touchmove', (e) => {
      if (c.state.isLocked || !touchSide || e.touches.length !== 1) return;
      const dy = touchStartY - e.touches[0].clientY;
      if (Math.abs(dy) < 16) return;
      gestureMoved = true;
      const delta = dy / 220;
      if (touchSide === 'right') {
        video.volume = Math.min(1, Math.max(0, startVal + delta));
        video.muted = video.volume === 0;
        updateVolumeUi();
        showOsd(`🔊 ${Math.round(video.volume * 100)}%`);
      } else {
        c.state.brightness = Math.min(1.4, Math.max(0.35, startVal + delta));
        video.style.filter = `brightness(${c.state.brightness.toFixed(2)})`;
        showOsd(`☀ ${Math.round(c.state.brightness * 100)}%`);
      }
    }, { passive: true });

    video.addEventListener('touchend', () => {
      touchSide = null;
      if (gestureMoved) lastVideoTapMs = 0;
    }, { passive: true });
  }

  function bindPlayerEvents() {
    const c = core();
    if (!c) return;
    const overlay = c.getEl('pc-player-overlay');
    const video = c.getEl('pc-player-video');
    if (!overlay || !video) return;

    overlay.addEventListener('mousemove', resetIdleTimer);
    overlay.addEventListener('touchstart', resetIdleTimer, { passive: true });
    c.getEl('pc-player-close-btn')?.addEventListener('click', window.closePulseVideoPlayer);
    c.getEl('pc-player-play-btn')?.addEventListener('click', togglePlayPause);
    c.getEl('pc-player-lock-btn')?.addEventListener('click', () => setScreenLocked(true));
    c.getEl('pc-player-fs-btn')?.addEventListener('click', toggleFullscreen);

    c.getEl('pc-player-unlock-pill')?.addEventListener('click', () => {
      const now = Date.now();
      if (now - lastUnlockTapMs < 450) setScreenLocked(false);
      else lastUnlockTapMs = now;
    });

    const settingsPop = c.getEl('pc-player-settings-popover');
    c.getEl('pc-player-settings-btn')?.addEventListener('click', (e) => {
      e.stopPropagation();
      if (!settingsPop) return;
      settingsPop.style.display = settingsPop.style.display === 'none' ? 'flex' : 'none';
      resetIdleTimer();
    });

    c.getEl('pc-player-pip-btn')?.addEventListener('click', () => {
      if (document.pictureInPictureElement) document.exitPictureInPicture?.().catch(() => {});
      else video.requestPictureInPicture?.().catch(() => {});
    });

    c.getEl('pc-player-next-ep-btn')?.addEventListener('click', () => {
      if (!c.state.info?.nextEpisode) return;
      c.clearAutoNextCountdown();
      c.savePlaybackProgress(true);
      window.openPulseVideoPlayer(c.state.info.nextEpisode);
    });

    c.getEl('pc-player-back10-btn')?.addEventListener('click', () => {
      c.seekToSeconds(c.getCurrentPlaybackTime() - SEEK_STEP_SECONDS);
      showOsd(`↺ -${SEEK_STEP_SECONDS}s`);
    });
    c.getEl('pc-player-fwd10-btn')?.addEventListener('click', () => {
      c.seekToSeconds(c.getCurrentPlaybackTime() + SEEK_STEP_SECONDS);
      showOsd(`↻ +${SEEK_STEP_SECONDS}s`);
    });

    c.getEl('pc-player-mute-btn')?.addEventListener('click', () => {
      video.muted = !video.muted;
      updateVolumeUi();
      showOsd(video.muted ? '🔇 Silenciado' : '🔊 Sonido activado');
    });

    c.getEl('pc-player-volume-slider')?.addEventListener('input', (e) => {
      video.volume = Number(e.target.value);
      video.muted = video.volume === 0;
      updateVolumeUi();
    });

    c.getEl('pc-player-speed-select')?.addEventListener('change', (e) => {
      const rate = Number(e.target.value) || 1;
      video.playbackRate = rate;
      showOsd(`⚡ ${rate}x`);
    });

    c.getEl('pc-player-aspect-select')?.addEventListener('change', (e) => {
      applyAspectRatio(e.target.value);
      showOsd(`📐 ${e.target.options[e.target.selectedIndex]?.text || e.target.value}`);
    });

    c.getEl('pc-player-audio-select')?.addEventListener('change', (e) => {
      const idx = Number(e.target.value) || 0;
      if (idx === c.state.audioTrackIndex) return;
      const curTime = c.getCurrentPlaybackTime();
      c.state.audioTrackIndex = idx;
      c.savePlaybackProgress(true);
      showOsd(`🔊 ${e.target.options[e.target.selectedIndex]?.text || 'Audio'}`);
      c.loadVideoStream({ transcode: true, startSeconds: curTime });
    });

    c.getEl('pc-player-sub-select')?.addEventListener('change', (e) => {
      c.applySubtitleSelection(e.target.value);
      c.savePlaybackProgress(true);
    });

    c.getEl('pc-player-sub-minus')?.addEventListener('click', () => {
      c.state.subtitleOffsetMs -= SUBTITLE_OFFSET_STEP_MS;
      updateSubtitleSyncUi();
      c.applySubtitleOffsetToActiveTrack();
      c.savePlaybackProgress(true);
    });
    c.getEl('pc-player-sub-plus')?.addEventListener('click', () => {
      c.state.subtitleOffsetMs += SUBTITLE_OFFSET_STEP_MS;
      updateSubtitleSyncUi();
      c.applySubtitleOffsetToActiveTrack();
      c.savePlaybackProgress(true);
    });
    c.getEl('pc-player-sub-reset')?.addEventListener('click', () => {
      c.state.subtitleOffsetMs = 0;
      updateSubtitleSyncUi();
      c.applySubtitleOffsetToActiveTrack();
      c.savePlaybackProgress(true);
    });

    setupProgressScrubbing(c.getEl('pc-player-progress-wrap'), c.getEl('pc-player-time-preview'));
    setupTouchVerticalGestures(video);

    video.addEventListener('click', (e) => {
      if (c.state.isLocked) return;
      if (settingsPop && settingsPop.style.display !== 'none') {
        settingsPop.style.display = 'none';
        return;
      }
      const now = Date.now();
      if (window.matchMedia('(pointer: coarse)').matches && now - lastVideoTapMs < 320) {
        const rect = video.getBoundingClientRect();
        const isLeft = (e.clientX - rect.left) < rect.width / 2;
        const delta = isLeft ? -SEEK_STEP_SECONDS : SEEK_STEP_SECONDS;
        c.seekToSeconds(c.getCurrentPlaybackTime() + delta);
        showOsd(isLeft ? `↺ -${SEEK_STEP_SECONDS}s` : `↻ +${SEEK_STEP_SECONDS}s`);
        lastVideoTapMs = 0;
        return;
      }
      lastVideoTapMs = now;
      togglePlayPause();
    });

    video.addEventListener('dblclick', () => {
      if (!c.state.isLocked && !window.matchMedia('(pointer: coarse)').matches) {
        toggleFullscreen();
      }
    });

    video.addEventListener('loadedmetadata', () => {
      if (c.state.resumePendingSeconds > 0 && !c.state.isTranscoding) {
        video.currentTime = c.state.resumePendingSeconds;
        c.state.resumePendingSeconds = 0;
      }
      updateProgressUi();
    });
    video.addEventListener('play', () => {
      updatePlayButtonUi();
      resetIdleTimer();
    });
    video.addEventListener('pause', () => {
      updatePlayButtonUi();
      c.savePlaybackProgress(true);
      resetIdleTimer();
    });
    video.addEventListener('ended', () => {
      c.savePlaybackProgress(true);
      c.startAutoNextCountdown();
    });
    video.addEventListener('waiting', () => setSpinnerVisible(true));
    video.addEventListener('canplay', () => setSpinnerVisible(false));
    video.addEventListener('playing', () => setSpinnerVisible(false));
    video.addEventListener('timeupdate', () => {
      if (!c.state.isDraggingProgress) updateProgressUi();
    });

    video.addEventListener('error', () => {
      if (!c.state.isOpen) return;
      if (!c.state.isTranscoding && !c.state.hasTriedTranscodeFallback && c.state.info?.ffmpegAvailable) {
        c.state.hasTriedTranscodeFallback = true;
        c.loadVideoStream({ transcode: true, startSeconds: c.state.resumePendingSeconds || 0 });
        return;
      }
      setSpinnerVisible(false);
      if (typeof showToast === 'function') {
        showToast('❌ El navegador no pudo decodificar este archivo de vídeo.');
      }
    });

    window.addEventListener('pagehide', () => c.savePlaybackProgress(true));

    document.addEventListener('keydown', (e) => {
      if (!c.state.isOpen) return;
      if (c.state.isLocked && e.key !== 'Escape') return;
      if (['INPUT', 'TEXTAREA', 'SELECT'].includes(document.activeElement?.tagName)) return;

      if (e.key >= '0' && e.key <= '9') {
        const dur = c.getEffectiveDuration();
        if (dur > 0) {
          e.preventDefault();
          const pct = Number(e.key) * 10;
          c.seekToSeconds((pct / 100) * dur);
          showOsd(`${pct}%`);
        }
        resetIdleTimer();
        return;
      }

      switch (e.key) {
        case ' ':
        case 'k':
        case 'K':
          e.preventDefault();
          togglePlayPause();
          break;
        case 'ArrowLeft':
        case 'j':
        case 'J':
          e.preventDefault();
          c.seekToSeconds(c.getCurrentPlaybackTime() - SEEK_STEP_SECONDS);
          showOsd(`↺ -${SEEK_STEP_SECONDS}s`);
          break;
        case 'ArrowRight':
        case 'l':
        case 'L':
          e.preventDefault();
          c.seekToSeconds(c.getCurrentPlaybackTime() + SEEK_STEP_SECONDS);
          showOsd(`↻ +${SEEK_STEP_SECONDS}s`);
          break;
        case ',':
          if (video.paused) {
            e.preventDefault();
            c.seekToSeconds(c.getCurrentPlaybackTime() - FRAME_STEP_SECONDS);
          }
          break;
        case '.':
          if (video.paused) {
            e.preventDefault();
            c.seekToSeconds(c.getCurrentPlaybackTime() + FRAME_STEP_SECONDS);
          }
          break;
        case 'ArrowUp':
          e.preventDefault();
          video.volume = Math.min(1, video.volume + VOLUME_STEP);
          video.muted = false;
          updateVolumeUi();
          showOsd(`🔊 ${Math.round(video.volume * 100)}%`);
          break;
        case 'ArrowDown':
          e.preventDefault();
          video.volume = Math.max(0, video.volume - VOLUME_STEP);
          updateVolumeUi();
          showOsd(`🔉 ${Math.round(video.volume * 100)}%`);
          break;
        case 'm':
        case 'M':
          e.preventDefault();
          video.muted = !video.muted;
          updateVolumeUi();
          showOsd(video.muted ? '🔇 Silenciado' : '🔊 Sonido activado');
          break;
        case 'c':
        case 'C': {
          e.preventDefault();
          const subSel = c.getEl('pc-player-sub-select');
          if (subSel && subSel.options.length > 1) {
            const nextVal = subSel.value === 'off' ? '0' : 'off';
            subSel.value = nextVal;
            c.applySubtitleSelection(nextVal);
            showOsd(nextVal === 'off' ? '💬 Subtítulos desactivados' : '💬 Subtítulos activados');
          }
          break;
        }
        case 'f':
        case 'F':
          e.preventDefault();
          toggleFullscreen();
          break;
        case 'a':
        case 'A': {
          e.preventDefault();
          const order = ['contain', 'cover', 'fill'];
          const cur = video.dataset.aspect || 'contain';
          const next = order[(order.indexOf(cur) + 1) % order.length];
          applyAspectRatio(next);
          showOsd(`📐 ${next}`);
          break;
        }
        case 'Escape':
          e.preventDefault();
          if (c.state.isLocked) setScreenLocked(false);
          else if (document.fullscreenElement) toggleFullscreen();
          else window.closePulseVideoPlayer();
          break;
      }
      resetIdleTimer();
    });
  }

  window.__pcPlayerUi = {
    showOsd,
    setSpinnerVisible,
    resetIdleTimer,
    updateProgressUi,
    updatePlayButtonUi,
    updateVolumeUi,
    updateModeBadge,
    updateSubtitleSyncUi,
    applyAspectRatio,
    togglePlayPause,
  };

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', bindPlayerEvents);
  } else {
    bindPlayerEvents();
  }
})();
