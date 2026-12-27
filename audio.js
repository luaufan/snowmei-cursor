// Pure Web Audio API procedural sound engine for Snowmei Cat Cursor.
// Synthesizes cute snow-leopard chirps/meows, gentle purr rumbles, paw swats,
// yarn thumps, and tumble whooshes without external audio assets.

(function (global) {
  'use strict';

  let ctx = null;
  let masterGain = null;
  let enabled = true;
  let volume = 0.65;
  let purrNodes = null;

  function ensureCtx() {
    if (!enabled) return null;
    if (!ctx) {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return null;
      ctx = new AC();
      masterGain = ctx.createGain();
      masterGain.gain.value = enabled ? volume : 0;
      masterGain.connect(ctx.destination);
    }
    if (ctx.state === 'suspended') {
      ctx.resume().catch(() => {});
    }
    return ctx;
  }

  function setEnabled(on) {
    enabled = Boolean(on);
    if (masterGain && ctx) {
      masterGain.gain.setTargetAtTime(enabled ? volume : 0, ctx.currentTime, 0.03);
    }
    if (!enabled) stopPurr();
  }

  function setVolume(v) {
    volume = Math.max(0, Math.min(1, Number(v) || 0));
    if (masterGain && ctx) {
      masterGain.gain.setTargetAtTime(enabled ? volume : 0, ctx.currentTime, 0.03);
    }
  }

  // Cute snow-leopard chirp / meow (Mei Mei's tiny calm squeak-meow!)
  function meow(pitchScale = 1) {
    const c = ensureCtx();
    if (!c) return;
    const now = c.currentTime;
    const osc = c.createOscillator();
    const osc2 = c.createOscillator();
    const filter = c.createBiquadFilter();
    const gain = c.createGain();

    osc.type = 'triangle';
    osc2.type = 'sine';
    const base = 610 * pitchScale * (0.94 + Math.random() * 0.14);
    osc.frequency.setValueAtTime(base * 0.85, now);
    osc.frequency.exponentialRampToValueAtTime(base * 1.42, now + 0.11);
    osc.frequency.exponentialRampToValueAtTime(base * 0.96, now + 0.34);

    osc2.frequency.setValueAtTime(base * 1.7, now);
    osc2.frequency.exponentialRampToValueAtTime(base * 2.84, now + 0.11);
    osc2.frequency.exponentialRampToValueAtTime(base * 1.9, now + 0.34);

    filter.type = 'bandpass';
    filter.frequency.setValueAtTime(1150, now);
    filter.frequency.exponentialRampToValueAtTime(1800, now + 0.13);
    filter.frequency.exponentialRampToValueAtTime(860, now + 0.34);
    filter.Q.value = 2.6;

    const g2 = c.createGain();
    g2.gain.value = 0.25;

    gain.gain.setValueAtTime(0.0001, now);
    gain.gain.linearRampToValueAtTime(0.28, now + 0.045);
    gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.38);

    osc.connect(filter);
    osc2.connect(g2);
    g2.connect(filter);
    filter.connect(gain);
    gain.connect(masterGain);

    osc.start(now);
    osc2.start(now);
    osc.stop(now + 0.42);
    osc2.stop(now + 0.42);
  }

  // Soft paw-pad swat pat
  function swat() {
    const c = ensureCtx();
    if (!c) return;
    const now = c.currentTime;
    const len = Math.floor(c.sampleRate * 0.08);
    const buf = c.createBuffer(1, len, c.sampleRate);
    const d = buf.getChannelData(0);
    for (let i = 0; i < len; i++) {
      d[i] = (Math.random() * 2 - 1) * Math.exp(-i / (len * 0.26));
    }
    const src = c.createBufferSource();
    src.buffer = buf;
    const bp = c.createBiquadFilter();
    bp.type = 'bandpass';
    bp.frequency.setValueAtTime(920, now);
    bp.frequency.exponentialRampToValueAtTime(340, now + 0.075);
    bp.Q.value = 1.4;
    const g = c.createGain();
    g.gain.setValueAtTime(0.32, now);
    g.gain.exponentialRampToValueAtTime(0.001, now + 0.08);
    src.connect(bp);
    bp.connect(g);
    g.connect(masterGain);
    src.start(now);
  }

  // Soft tumble whoosh for spinFall / mouse shake
  function tumble() {
    const c = ensureCtx();
    if (!c) return;
    const now = c.currentTime;
    const osc = c.createOscillator();
    const g = c.createGain();
    osc.type = 'sine';
    osc.frequency.setValueAtTime(340, now);
    osc.frequency.exponentialRampToValueAtTime(140, now + 0.28);
    osc.frequency.exponentialRampToValueAtTime(290, now + 0.46);
    g.gain.setValueAtTime(0.0001, now);
    g.gain.linearRampToValueAtTime(0.16, now + 0.06);
    g.gain.exponentialRampToValueAtTime(0.0001, now + 0.5);
    osc.connect(g);
    g.connect(masterGain);
    osc.start(now);
    osc.stop(now + 0.52);
  }

  // Gentle purr rumble (auto-stops after duration)
  function purr(durationSec = 1.6) {
    const c = ensureCtx();
    if (!c) return;
    stopPurr();
    const now = c.currentTime;
    const osc = c.createOscillator();
    const lfo = c.createOscillator();
    const lfoGain = c.createGain();
    const filter = c.createBiquadFilter();
    const g = c.createGain();

    osc.type = 'sawtooth';
    osc.frequency.value = 26;
    lfo.type = 'sine';
    lfo.frequency.value = 25;
    lfoGain.gain.value = 0.08;
    filter.type = 'lowpass';
    filter.frequency.value = 165;

    g.gain.setValueAtTime(0.0001, now);
    g.gain.linearRampToValueAtTime(0.18, now + 0.2);
    g.gain.setValueAtTime(0.18, now + Math.max(0.25, durationSec - 0.35));
    g.gain.exponentialRampToValueAtTime(0.0001, now + durationSec);

    lfo.connect(lfoGain);
    lfoGain.connect(g.gain);
    osc.connect(filter);
    filter.connect(g);
    g.connect(masterGain);

    osc.start(now);
    lfo.start(now);
    osc.stop(now + durationSec + 0.05);
    lfo.stop(now + durationSec + 0.05);
    purrNodes = { osc, lfo };
  }

  function stopPurr() {
    if (purrNodes) {
      try { purrNodes.osc.stop(); } catch (_) {}
      try { purrNodes.lfo.stop(); } catch (_) {}
      purrNodes = null;
    }
  }

  // Soft yarn bounce thump
  function yarnTap() {
    const c = ensureCtx();
    if (!c) return;
    const now = c.currentTime;
    const osc = c.createOscillator();
    const g = c.createGain();
    osc.type = 'sine';
    osc.frequency.setValueAtTime(210, now);
    osc.frequency.exponentialRampToValueAtTime(95, now + 0.09);
    g.gain.setValueAtTime(0.16, now);
    g.gain.exponentialRampToValueAtTime(0.0001, now + 0.11);
    osc.connect(g);
    g.connect(masterGain);
    osc.start(now);
    osc.stop(now + 0.12);
  }

  global.SnowmeiAudio = {
    setEnabled,
    setVolume,
    isEnabled: () => enabled,
    getVolume: () => volume,
    meow,
    swat,
    tumble,
    purr,
    stopPurr,
    yarnTap,
  };
})(window);
