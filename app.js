// Snowmei Cat Cursor — Main Interactive Web App
// Playground, #sheet Sprite Sheet Inspector & Exporter, 1:1 Square Mode, and #showcase Gallery

(function () {
  'use strict';

  const { COATS, COAT_BY_ID, CLIPS, CLIP_ORDER, drawCat } = window.SnowmeiRig;
  const Audio = window.SnowmeiAudio;
  const TAU = Math.PI * 2;
  const clamp = (v, lo, hi) => (v < lo ? lo : v > hi ? hi : v);
  const lerp = (a, b, t) => a + (b - a) * t;

  const $ = (id) => document.getElementById(id);

  // Global app state
  const state = {
    view: 'play', // 'play' | 'sheet' | 'showcase'
    square: false,
    sqTab: 'play',
    coatId: 'snowmei',
    mode: 'lit',
    sticker: true,
    showBonesPlay: false,
    hideCursor: false,
    showYarn: true,

    // Playground cat state
    catX: window.innerWidth * 0.5,
    catY: window.innerHeight * 0.52,
    catYaw: 0,
    targetX: window.innerWidth * 0.5,
    targetY: window.innerHeight * 0.52,
    pointerX: window.innerWidth * 0.5,
    pointerY: window.innerHeight * 0.52,
    pointerSeen: false,
    clip: 'idle',
    clipT: 0,
    idleSec: 0,
    shakeSamples: [],
    pawPrints: [],

    // Draggable yarn ball
    yarn: {
      x: Math.min(window.innerWidth - 120, window.innerWidth * 0.72),
      y: Math.min(window.innerHeight - 200, window.innerHeight * 0.45),
      vx: 0,
      vy: 0,
      r: 20,
      drag: false,
      rot: 0,
      trail: [],
    },

    // #sheet inspector state
    sheetClip: 'idle',
    sheetPlaying: true,
    sheetFrame: 0,
    sheetDirIdx: 0, // 0=Front, 1=Front-Right, ... 7=Front-Left
    sheetSpeed: 1,
    sheetBones: false,
    sheetDisc: true,
    sheetAccum: 0,
  };

  // 8-way compass grid (3x3 with center spacer)
  const DIR_CELLS = [
    { label: '↖', yaw: Math.PI * 0.75, title: 'Back-left' },
    { label: '↑', yaw: Math.PI, title: 'Back' },
    { label: '↗', yaw: -Math.PI * 0.75, title: 'Back-right' },
    { label: '←', yaw: Math.PI * 0.5, title: 'Left' },
    null,
    { label: '→', yaw: -Math.PI * 0.5, title: 'Right' },
    { label: '↙', yaw: Math.PI * 0.25, title: 'Front-left' },
    { label: '↓', yaw: 0, title: 'Front' },
    { label: '↘', yaw: -Math.PI * 0.25, title: 'Front-right' },
  ];

  // Bottom 11-slot playground dock moves
  const DOCK_MOVES = [
    'idle', 'walk', 'run', 'sit', 'pawRight',
    'pawBoth', 'meow', 'purr360', 'stretch', 'roll', 'sleep',
  ];

  const catCanvas = $('cat-canvas');
  const catCtx = catCanvas.getContext('2d');
  let dpr = Math.min(window.devicePixelRatio || 1, 2);

  function resizeCanvases() {
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    catCanvas.width = Math.max(1, Math.floor(window.innerWidth * dpr));
    catCanvas.height = Math.max(1, Math.floor(window.innerHeight * dpr));
    catCanvas.style.width = `${window.innerWidth}px`;
    catCanvas.style.height = `${window.innerHeight}px`;

    const sv = $('sheet-view');
    if (sv && sv.clientWidth > 0) {
      sv.width = Math.floor(sv.clientWidth * dpr);
      sv.height = Math.floor(sv.clientHeight * dpr);
    }

    const sqc = $('sq-canvas');
    if (sqc && sqc.clientWidth > 0) {
      sqc.width = Math.floor(sqc.clientWidth * dpr);
      sqc.height = Math.floor(sqc.clientHeight * dpr);
    }
  }

  function triggerClip(name, withSound = true) {
    if (!CLIPS[name]) return;
    state.clip = name;
    state.clipT = 0;
    if (name !== 'sleep' && name !== 'lieDown') state.idleSec = 0;
    updateDockActive();
    if (!withSound) return;
    if (name === 'meow') Audio.meow(state.coatId === 'snowmei' ? 1.04 : 1.0);
    else if (name === 'pawLeft' || name === 'pawRight' || name === 'pawBoth') Audio.swat();
    else if (name === 'purr360') Audio.purr(1.9);
    else if (name === 'spinFall') Audio.tumble();
  }

  // Build Coat selector in header
  function buildCoatPicker() {
    const host = $('coats');
    host.innerHTML = '';
    for (const coat of COATS) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.title = `${coat.label} (${coat.subtitle})`;
      btn.setAttribute('aria-label', `Choose ${coat.label}`);
      btn.setAttribute('aria-pressed', String(coat.id === state.coatId));
      const c = document.createElement('canvas');
      c.width = 80;
      c.height = 80;
      const ctx = c.getContext('2d');
      drawCat(ctx, {
        cx: 40,
        cy: 64,
        scale: 0.66,
        yaw: 0.12,
        pose: CLIPS.sit.pose(0.4),
        coatId: coat.id,
        mode: 'lit',
        sticker: true,
        shadow: false,
      });
      btn.appendChild(c);
      btn.onclick = () => selectCoat(coat.id);
      host.appendChild(btn);
    }
  }

  function selectCoat(coatId) {
    state.coatId = coatId;
    document.querySelectorAll('#coats button').forEach((b, i) => {
      b.setAttribute('aria-pressed', String(COATS[i].id === coatId));
    });
    document.querySelectorAll('#coat-gallery button').forEach((b) => {
      const on = b.dataset.coat === coatId;
      b.classList.toggle('selected', on);
      b.textContent = on ? 'Active coat' : 'Select coat';
    });
    if (state.view === 'sheet') buildSheetGallery();
    renderDockPreviews();
    Audio.meow(coatId === 'snowmei' ? 1.06 : 0.96);
  }

  // Build Showcase figurine gallery (inspired by catcursor.space cards)
  function buildShowcaseGallery() {
    const grid = $('coat-gallery');
    grid.innerHTML = '';
    for (const coat of COATS) {
      const card = document.createElement('div');
      card.className = 'coat-card';
      const c = document.createElement('canvas');
      c.width = 320;
      c.height = 260;
      const ctx = c.getContext('2d');
      drawCat(ctx, {
        cx: 160,
        cy: 212,
        scale: 2.05,
        yaw: coat.id === 'snowmei' ? -0.18 : 0.25,
        pose: coat.id === 'snowmei' ? CLIPS.sit.pose(0.4) : CLIPS.idle.pose(0.1),
        coatId: coat.id,
        mode: 'lit',
        sticker: true,
        shadow: true,
        disc: true,
      });
      const row = document.createElement('div');
      row.className = 'coat-row';
      row.innerHTML = `<span>${coat.label}</span><span class="coat-sub">${coat.subtitle}</span>`;
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.dataset.coat = coat.id;
      const active = coat.id === state.coatId;
      btn.className = active ? 'selected' : '';
      btn.textContent = active ? 'Active coat' : 'Select coat';
      btn.onclick = () => {
        selectCoat(coat.id);
        setView('play');
      };
      card.append(c, row, btn);
      grid.appendChild(card);
    }
  }

  // Build bottom 11-slot animated move dock
  const dockCanvases = [];
  function buildDock() {
    const host = $('moves');
    host.innerHTML = '';
    dockCanvases.length = 0;
    for (const id of DOCK_MOVES) {
      const clip = CLIPS[id];
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.dataset.clip = id;
      const pill = document.createElement('i');
      const c = document.createElement('canvas');
      c.width = 232;
      c.height = 176;
      const sp = document.createElement('span');
      sp.textContent = id === 'pawRight' ? 'Paw swat' : clip.label;
      btn.append(pill, c, sp);
      btn.onclick = (e) => {
        e.stopPropagation();
        triggerClip(id, true);
      };
      host.appendChild(btn);
      dockCanvases.push({ id, c, ctx: c.getContext('2d') });
    }
    updateDockActive();
    renderDockPreviews();
  }

  function updateDockActive() {
    document.querySelectorAll('#moves button').forEach((b) => {
      b.classList.toggle('on', b.dataset.clip === state.clip);
    });
  }

  function renderDockPreviews(t = 0) {
    for (const item of dockCanvases) {
      const { id, c, ctx } = item;
      const clip = CLIPS[id];
      ctx.clearRect(0, 0, c.width, c.height);
      const sampleT = id === 'pawRight' ? clip.duration * 0.45 : (t % clip.duration);
      drawCat(ctx, {
        cx: 116,
        cy: 142,
        scale: 1.08,
        yaw: id === 'walk' || id === 'run' || id === 'stretch' ? -0.95 : id === 'roll' ? -1.1 : -0.15,
        pose: clip.pose(sampleT),
        coatId: state.coatId,
        mode: state.mode,
        sticker: state.sticker,
        shadow: false,
      });
    }
  }

  // Build #sheet controls & full stacked frame-strip gallery
  function buildSheetControls() {
    const clipsHost = $('clips');
    clipsHost.innerHTML = '';
    for (const id of CLIP_ORDER) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'b';
      b.textContent = CLIPS[id].label;
      b.dataset.clip = id;
      b.setAttribute('aria-pressed', String(id === state.sheetClip));
      b.onclick = () => selectSheetClip(id);
      clipsHost.appendChild(b);
    }

    const dirsHost = $('dirs');
    dirsHost.innerHTML = '';
    DIR_CELLS.forEach((cell, idx) => {
      if (!cell) {
        const sp = document.createElement('div');
        sp.className = 'center-dot';
        dirsHost.appendChild(sp);
        return;
      }
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'b';
      b.textContent = cell.label;
      b.title = cell.title;
      b.dataset.dir = String(idx);
      b.setAttribute('aria-pressed', String(cell.yaw === 0 && state.sheetDirIdx === 0 || idx === state.sheetDirIdx));
      b.onclick = () => {
        state.sheetDirIdx = idx;
        dirsHost.querySelectorAll('button').forEach((btn) => {
          btn.setAttribute('aria-pressed', String(Number(btn.dataset.dir) === idx));
        });
        buildSheetGallery();
      };
      dirsHost.appendChild(b);
    });
    // default to Front (index 7 = ↓)
    state.sheetDirIdx = 7;
    dirsHost.querySelectorAll('button').forEach((btn) => {
      btn.setAttribute('aria-pressed', String(Number(btn.dataset.dir) === 7));
    });

    const speedHost = $('speed-btns');
    speedHost.innerHTML = '';
    for (const sp of [0.25, 0.5, 1, 1.5, 2]) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'b';
      b.textContent = `${sp}×`;
      b.setAttribute('aria-pressed', String(sp === state.sheetSpeed));
      b.onclick = () => {
        state.sheetSpeed = sp;
        speedHost.querySelectorAll('button').forEach((btn) => {
          btn.setAttribute('aria-pressed', String(btn === b));
        });
      };
      speedHost.appendChild(b);
    }

    $('play-pause').onclick = () => {
      state.sheetPlaying = !state.sheetPlaying;
      $('play-icon').setAttribute(
        'd',
        state.sheetPlaying ? 'M6 4h3v12H6zM11 4h3v12h-3z' : 'M6 4l10 6-10 6z'
      );
      $('play-pause').setAttribute('aria-label', state.sheetPlaying ? 'Pause' : 'Play');
    };
    $('prev-frame').onclick = () => stepSheetFrame(-1);
    $('next-frame').onclick = () => stepSheetFrame(1);
    $('scrub').oninput = (e) => {
      state.sheetPlaying = false;
      $('play-icon').setAttribute('d', 'M6 4l10 6-10 6z');
      state.sheetFrame = Number(e.target.value);
      updateSheetMeta();
    };
    $('bones-btn').onclick = () => {
      state.sheetBones = !state.sheetBones;
      $('bones-btn').setAttribute('aria-pressed', String(state.sheetBones));
      buildSheetGallery();
    };
    $('disc-btn').onclick = () => {
      state.sheetDisc = !state.sheetDisc;
      $('disc-btn').setAttribute('aria-pressed', String(state.sheetDisc));
    };
    $('sheet-mode').onclick = () => {
      state.mode = state.mode === 'lit' ? 'flat' : 'lit';
      syncModeButtons();
      buildSheetGallery();
    };
    $('sheet-sticker').onclick = () => {
      state.sticker = !state.sticker;
      syncModeButtons();
      buildSheetGallery();
    };
    $('export-png').onclick = exportSpriteSheetPNG;
    $('export-json').onclick = exportSpriteSheetJSON;
  }

  function selectSheetClip(id) {
    state.sheetClip = id;
    state.sheetFrame = 0;
    state.sheetAccum = 0;
    document.querySelectorAll('#clips .b').forEach((b) => {
      b.setAttribute('aria-pressed', String(b.dataset.clip === id));
    });
    const maxF = CLIPS[id].frames - 1;
    $('scrub').max = String(maxF);
    $('scrub').value = '0';
    updateSheetMeta();
  }

  function stepSheetFrame(delta) {
    const n = CLIPS[state.sheetClip].frames;
    state.sheetPlaying = false;
    $('play-icon').setAttribute('d', 'M6 4l10 6-10 6z');
    state.sheetFrame = (state.sheetFrame + delta + n) % n;
    $('scrub').value = String(state.sheetFrame);
    updateSheetMeta();
  }

  function updateSheetMeta() {
    const clip = CLIPS[state.sheetClip];
    $('frame-info').textContent = `Frame ${state.sheetFrame + 1} / ${clip.frames} · ${clip.duration.toFixed(2)}s`;
    $('scrub').value = String(state.sheetFrame);
  }

  function buildSheetGallery() {
    const rows = $('rows');
    rows.innerHTML = '';
    const yaw = (DIR_CELLS[state.sheetDirIdx] && DIR_CELLS[state.sheetDirIdx].yaw) || 0;
    for (const id of CLIP_ORDER) {
      const clip = CLIPS[id];
      const sec = document.createElement('section');
      const h = document.createElement('h3');
      h.innerHTML = `${clip.label}<span class="meta">${clip.frames} frames · ${clip.duration.toFixed(2)}s · ${clip.loop ? 'loop' : 'once'}</span>`;
      const wrap = document.createElement('div');
      wrap.className = 'strip-wrap';
      const strip = document.createElement('div');
      strip.className = 'strip';
      // Show up to 12 evenly spaced representative frames for crisp fast gallery rendering
      const showCount = Math.min(clip.frames, 12);
      for (let i = 0; i < showCount; i++) {
        const fi = Math.floor((i / showCount) * clip.frames);
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'cell';
        btn.title = `${clip.label} frame ${fi + 1}`;
        const c = document.createElement('canvas');
        c.width = 168;
        c.height = 168;
        const ctx = c.getContext('2d');
        const t = (fi / clip.frames) * clip.duration;
        drawCat(ctx, {
          cx: 84,
          cy: 132,
          scale: 0.94,
          yaw,
          pose: clip.pose(t),
          coatId: state.coatId,
          mode: state.mode,
          sticker: state.sticker,
          shadow: true,
          showBones: state.sheetBones,
        });
        btn.appendChild(c);
        btn.onclick = () => {
          selectSheetClip(id);
          state.sheetFrame = fi;
          state.sheetPlaying = false;
          $('play-icon').setAttribute('d', 'M6 4l10 6-10 6z');
          updateSheetMeta();
          window.scrollTo({ top: 0, behavior: 'smooth' });
        };
        strip.appendChild(btn);
      }
      wrap.appendChild(strip);
      sec.append(h, wrap);
      rows.appendChild(sec);
    }
  }

  // Export crisp transparent PNG sprite sheet (all 16 clips x 8 frames @ 128x128)
  function exportSpriteSheetPNG() {
    const cols = 8;
    const cell = 128;
    const sheet = document.createElement('canvas');
    sheet.width = cols * cell;
    sheet.height = CLIP_ORDER.length * cell;
    const ctx = sheet.getContext('2d');
    const yaw = (DIR_CELLS[state.sheetDirIdx] && DIR_CELLS[state.sheetDirIdx].yaw) || 0;
    CLIP_ORDER.forEach((id, rowIdx) => {
      const clip = CLIPS[id];
      for (let col = 0; col < cols; col++) {
        const t = (col / cols) * clip.duration;
        drawCat(ctx, {
          cx: col * cell + cell * 0.5,
          cy: rowIdx * cell + cell * 0.78,
          scale: 0.86,
          yaw,
          pose: clip.pose(t),
          coatId: state.coatId,
          mode: state.mode,
          sticker: state.sticker,
          shadow: true,
          showBones: state.sheetBones,
        });
      }
    });
    const a = document.createElement('a');
    a.download = `${state.coatId}-spritesheet.png`;
    a.href = sheet.toDataURL('image/png');
    a.click();
  }

  function exportSpriteSheetJSON() {
    const meta = {
      character: state.coatId,
      cellSize: [128, 128],
      columns: 8,
      mode: state.mode,
      sticker: state.sticker,
      clips: CLIP_ORDER.map((id, row) => ({
        id,
        label: CLIPS[id].label,
        row,
        frames: 8,
        sourceFrames: CLIPS[id].frames,
        durationSec: CLIPS[id].duration,
        loop: CLIPS[id].loop,
      })),
    };
    const blob = new Blob([JSON.stringify(meta, null, 2)], { type: 'application/json' });
    const a = document.createElement('a');
    a.download = `${state.coatId}-spritesheet.json`;
    a.href = URL.createObjectURL(blob);
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1500);
  }

  // View routing (Playground / #sheet / #showcase + 1:1 square toggle)
  function setView(v, pushHash = true) {
    if (!['play', 'sheet', 'showcase'].includes(v)) v = 'play';
    state.view = v;
    if (pushHash) {
      const targetHash = v === 'play' ? '#play' : `#${v}`;
      if (location.hash !== targetHash) history.replaceState(null, '', targetHash);
    }
    document.documentElement.classList.toggle('play', v === 'play' && !state.square);
    document.documentElement.classList.toggle('hide-cursor', v === 'play' && !state.square && state.hideCursor);
    $('view-play').hidden = v !== 'play' || state.square;
    $('view-sheet').hidden = v !== 'sheet' || state.square;
    $('view-showcase').hidden = v !== 'showcase' || state.square;
    catCanvas.hidden = v !== 'play' || state.square;
    $('square-frame').hidden = !state.square;
    document.documentElement.classList.toggle('post', state.square);

    document.querySelectorAll('nav.views a[data-view]').forEach((a) => {
      if (a.dataset.view === v) a.setAttribute('aria-current', 'page');
      else a.removeAttribute('aria-current');
    });
    if (v === 'sheet') {
      buildSheetGallery();
      updateSheetMeta();
    }
    resizeCanvases();
  }

  function syncModeButtons() {
    $('toggle-mode').textContent = state.mode === 'lit' ? 'Lit figurine' : 'Flat toon';
    $('toggle-mode').setAttribute('aria-pressed', String(state.mode === 'flat'));
    $('sheet-mode').textContent = state.mode === 'lit' ? 'Lit mode' : 'Flat mode';
    $('sheet-mode').setAttribute('aria-pressed', String(state.mode === 'flat'));
    $('toggle-sticker').setAttribute('aria-pressed', String(state.sticker));
    $('sheet-sticker').setAttribute('aria-pressed', String(state.sticker));
    renderDockPreviews();
  }

  // 1:1 Square post footer controls
  function buildSquareFooter() {
    const foot = $('sq-footer');
    foot.innerHTML = '';
    const sampleClips = ['idle', 'walk', 'pawRight', 'meow', 'purr360', 'stretch', 'sleep'];
    for (const id of sampleClips) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'b';
      b.textContent = id === 'pawRight' ? 'Paw swat' : CLIPS[id].label;
      b.onclick = () => {
        state.clip = id;
        state.clipT = 0;
        state.sheetClip = id;
        Audio.swat();
      };
      foot.appendChild(b);
    }
  }

  // Draw draggable yarn ball
  function drawYarn(ctx, yarn) {
    // Trailing yarn thread
    if (yarn.trail.length > 2) {
      ctx.save();
      ctx.strokeStyle = '#d45f55';
      ctx.lineWidth = 3;
      ctx.lineCap = 'round';
      ctx.beginPath();
      yarn.trail.forEach((p, i) => {
        if (i === 0) ctx.moveTo(p.x, p.y);
        else ctx.lineTo(p.x, p.y);
      });
      ctx.stroke();
      ctx.restore();
    }
    ctx.save();
    ctx.translate(yarn.x, yarn.y);
    // Ground shadow
    ctx.fillStyle = 'rgba(0,0,0,0.14)';
    ctx.beginPath();
    ctx.ellipse(0, yarn.r * 0.92, yarn.r * 0.85, yarn.r * 0.3, 0, 0, TAU);
    ctx.fill();
    // Yarn sphere
    ctx.rotate(yarn.rot);
    const g = ctx.createRadialGradient(-yarn.r * 0.35, -yarn.r * 0.35, 2, 0, 0, yarn.r);
    g.addColorStop(0, '#f48d82');
    g.addColorStop(0.65, '#d45f55');
    g.addColorStop(1, '#9d3b34');
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.arc(0, 0, yarn.r, 0, TAU);
    ctx.fill();
    // Cross-wound yarn wraps
    ctx.strokeStyle = 'rgba(255,235,230,0.55)';
    ctx.lineWidth = 2.2;
    for (let i = 0; i < 4; i++) {
      ctx.beginPath();
      ctx.arc(0, 0, yarn.r * (0.45 + i * 0.14), i * 0.9, i * 0.9 + Math.PI * 0.95);
      ctx.stroke();
    }
    ctx.strokeStyle = 'rgba(85,20,18,0.42)';
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    ctx.ellipse(0, 0, yarn.r * 0.95, yarn.r * 0.38, 0.7, 0, TAU);
    ctx.stroke();
    ctx.restore();
  }

  // Click paw-print markers ("You always see where you click")
  function addPawPrint(x, y) {
    state.pawPrints.push({ x, y, age: 0, maxAge: 0.75 });
  }

  function drawPawPrints(ctx, dt) {
    for (let i = state.pawPrints.length - 1; i >= 0; i--) {
      const pp = state.pawPrints[i];
      pp.age += dt;
      if (pp.age >= pp.maxAge) {
        state.pawPrints.splice(i, 1);
        continue;
      }
      const u = pp.age / pp.maxAge;
      const a = (1 - u) * 0.72;
      const r = 7 + u * 8;
      ctx.save();
      ctx.translate(pp.x, pp.y);
      ctx.globalAlpha = a;
      ctx.fillStyle = '#18181b';
      // main pad
      ctx.beginPath();
      ctx.ellipse(0, 3, r * 0.65, r * 0.5, 0, 0, TAU);
      ctx.fill();
      // 4 toe beans
      const toes = [[-0.65, -0.35], [-0.22, -0.68], [0.22, -0.68], [0.65, -0.35]];
      for (const [tx, ty] of toes) {
        ctx.beginPath();
        ctx.ellipse(tx * r, ty * r, r * 0.24, r * 0.32, tx * 0.35, 0, TAU);
        ctx.fill();
      }
      ctx.restore();
    }
  }

  // Main animation loop
  let lastTs = performance.now();
  let dockAnimAcc = 0;

  function tick(ts) {
    const dt = Math.min(0.05, Math.max(0.001, (ts - lastTs) / 1000));
    lastTs = ts;

    // Advance Playground simulation
    const activeClip = CLIPS[state.clip] || CLIPS.idle;
    state.clipT += dt;
    if (!activeClip.loop && state.clipT >= activeClip.duration) {
      state.clip = activeClip.next || 'idle';
      state.clipT = 0;
      updateDockActive();
    } else if (activeClip.loop) {
      state.clipT = state.clipT % activeClip.duration;
    }

    // Yarn physics
    const y = state.yarn;
    if (!y.drag && state.showYarn) {
      y.x += y.vx * dt;
      y.y += y.vy * dt;
      y.vx *= Math.pow(0.2, dt);
      y.vy *= Math.pow(0.2, dt);
      y.rot += (y.vx + y.vy * 0.3) * dt * 0.04;
      const minX = 36, maxX = window.innerWidth - 36;
      const minY = 90, maxY = Math.max(180, window.innerHeight - 165);
      if (y.x < minX) { y.x = minX; y.vx = Math.abs(y.vx) * 0.7; }
      if (y.x > maxX) { y.x = maxX; y.vx = -Math.abs(y.vx) * 0.7; }
      if (y.y < minY) { y.y = minY; y.vy = Math.abs(y.vy) * 0.7; }
      if (y.y > maxY) { y.y = maxY; y.vy = -Math.abs(y.vy) * 0.7; }
    }
    y.trail.unshift({ x: y.x, y: y.y });
    if (y.trail.length > 14) y.trail.pop();

    // Cat cursor following (chases yarn if being dragged, otherwise pointer)
    if (state.view === 'play' && !state.square) {
      const maxCatY = Math.max(220, window.innerHeight - 190);
      if (state.showYarn && y.drag) {
        state.targetX = y.x;
        state.targetY = Math.min(maxCatY, y.y + 18);
      } else if (state.pointerSeen) {
        state.targetX = state.pointerX;
        state.targetY = Math.min(maxCatY, state.pointerY + 46);
      }

      const dx = state.targetX - state.catX;
      const dy = state.targetY - state.catY;
      const dist = Math.hypot(dx, dy);
      const lockedMoves = ['pawLeft', 'pawRight', 'pawBoth', 'meow', 'purr360', 'spinFall', 'lieDown', 'wakeUp'];
      const isLocked = lockedMoves.includes(state.clip);

      if (!isLocked) {
        if (dist > 36) {
          const speed = dist > 230 ? 370 : 185;
          const desiredClip = dist > 230 ? 'run' : 'walk';
          if (state.clip !== desiredClip && state.clip !== 'roll') {
            state.clip = desiredClip;
            state.clipT = 0;
            updateDockActive();
          }
          const step = Math.min(dist, speed * dt);
          state.catX += (dx / dist) * step;
          state.catY += (dy / dist) * step;
          const targetYaw = Math.atan2(-dx, Math.max(40, dy + 40)) * 1.1;
          state.catYaw = lerp(state.catYaw, clamp(targetYaw, -1.25, 1.25), clamp(dt * 8, 0, 1));
          state.idleSec = 0;
        } else {
          state.idleSec += dt;
          if (state.clip === 'walk' || state.clip === 'run') {
            state.clip = 'idle';
            state.clipT = 0;
            updateDockActive();
          }
          // Face forward gently when resting so Snowmei shows off her Mei Mei eyes & toe beans!
          state.catYaw = lerp(state.catYaw, 0, clamp(dt * 4, 0, 1));
          // Drift into a cozy nap after 18s idle
          if (state.idleSec > 18 && state.clip === 'idle') {
            triggerClip('lieDown', false);
          }
        }
      }

      // Render playground frame
      catCtx.save();
      catCtx.scale(dpr, dpr);
      catCtx.clearRect(0, 0, window.innerWidth, window.innerHeight);

      drawPawPrints(catCtx, dt);
      if (state.showYarn) drawYarn(catCtx, y);

      const pose = (CLIPS[state.clip] || CLIPS.idle).pose(state.clipT);
      // Track cursor subtly with Snowmei's liquid-black eyes
      if (state.pointerSeen && state.clip !== 'sleep') {
        pose.eyes.lookX = clamp((state.pointerX - state.catX) / 220, -1, 1);
        pose.eyes.lookY = clamp((state.pointerY - (state.catY - 56)) / 220, -1, 1);
      }

      drawCat(catCtx, {
        cx: state.catX,
        cy: state.catY,
        scale: 1.55,
        yaw: state.catYaw,
        pose,
        coatId: state.coatId,
        mode: state.mode,
        sticker: state.sticker,
        shadow: true,
        showBones: state.showBonesPlay,
        disc: false,
      });

      catCtx.restore();

      // Update live dock mini animations at ~15 fps to stay super light
      dockAnimAcc += dt;
      if (dockAnimAcc > 0.07) {
        dockAnimAcc = 0;
        renderDockPreviews(ts * 0.001);
      }
    }

    // Advance & render #sheet player
    if (state.view === 'sheet' && !state.square) {
      const sv = $('sheet-view');
      const clip = CLIPS[state.sheetClip];
      if (state.sheetPlaying) {
        const fps = clip.frames / clip.duration;
        state.sheetAccum += dt * fps * state.sheetSpeed;
        if (state.sheetAccum >= 1) {
          const step = Math.floor(state.sheetAccum);
          state.sheetAccum -= step;
          state.sheetFrame = (state.sheetFrame + step) % clip.frames;
          updateSheetMeta();
        }
      }
      if (sv.width > 0) {
        const sctx = sv.getContext('2d');
        const w = sv.width / dpr;
        const h = sv.height / dpr;
        sctx.save();
        sctx.scale(dpr, dpr);
        sctx.clearRect(0, 0, w, h);
        const yaw = (DIR_CELLS[state.sheetDirIdx] && DIR_CELLS[state.sheetDirIdx].yaw) || 0;
        const t = (state.sheetFrame / clip.frames) * clip.duration;
        drawCat(sctx, {
          cx: w * 0.5,
          cy: h * 0.72,
          scale: Math.min(w, h) / 118,
          yaw,
          pose: clip.pose(t),
          coatId: state.coatId,
          mode: state.mode,
          sticker: state.sticker,
          shadow: true,
          showBones: state.sheetBones,
          disc: state.sheetDisc,
        });
        sctx.restore();
      }
    }

    // Render 1:1 Square Mode
    if (state.square) {
      const sqc = $('sq-canvas');
      if (sqc.width > 0) {
        const qctx = sqc.getContext('2d');
        const w = sqc.width / dpr;
        const h = sqc.height / dpr;
        qctx.save();
        qctx.scale(dpr, dpr);
        qctx.clearRect(0, 0, w, h);
        if (state.sqTab === 'sheet') {
          const cols = 4;
          const rows = 4;
          const cw = w / cols;
          const ch = h / rows;
          CLIP_ORDER.forEach((id, idx) => {
            const cx = (idx % cols) * cw + cw * 0.5;
            const cy = Math.floor(idx / cols) * ch + ch * 0.76;
            const clip = CLIPS[id];
            drawCat(qctx, {
              cx,
              cy,
              scale: Math.min(cw, ch) / 118,
              yaw: -0.15,
              pose: clip.pose((ts * 0.001) % clip.duration),
              coatId: state.coatId,
              mode: state.mode,
              sticker: state.sticker,
              shadow: true,
            });
            qctx.fillStyle = '#4d4d4b';
            qctx.font = '700 11px Figtree, system-ui, sans-serif';
            qctx.textAlign = 'center';
            qctx.fillText(clip.label, cx, cy + ch * 0.16);
          });
        } else {
          const clip = CLIPS[state.clip] || CLIPS.idle;
          drawCat(qctx, {
            cx: w * 0.5,
            cy: h * 0.70,
            scale: Math.min(w, h) / 138,
            yaw: state.sqTab === 'rig' ? Math.sin(ts * 0.0007) * 0.9 : -0.15,
            pose: clip.pose(state.clipT),
            coatId: state.coatId,
            mode: state.mode,
            sticker: state.sticker,
            shadow: true,
            showBones: state.sqTab === 'rig',
            disc: true,
          });
        }
        qctx.restore();
      }
    }

    requestAnimationFrame(tick);
  }

  // Event wiring
  function bindEvents() {
    window.addEventListener('resize', resizeCanvases);
    window.addEventListener('hashchange', () => {
      const h = location.hash.replace('#', '');
      setView(h === 'sheet' || h === 'showcase' ? h : 'play', false);
    });

    document.querySelectorAll('a[data-view]').forEach((a) => {
      a.addEventListener('click', (e) => {
        e.preventDefault();
        state.square = false;
        $('sq-toggle').setAttribute('aria-pressed', 'false');
        setView(a.dataset.view, true);
      });
    });

    $('brand-link').addEventListener('click', (e) => {
      e.preventDefault();
      state.square = false;
      $('sq-toggle').setAttribute('aria-pressed', 'false');
      setView('play', true);
    });

    $('sq-toggle').addEventListener('click', () => {
      state.square = !state.square;
      $('sq-toggle').setAttribute('aria-pressed', String(state.square));
      setView(state.view, false);
    });

    $('sq-close').addEventListener('click', () => {
      state.square = false;
      $('sq-toggle').setAttribute('aria-pressed', 'false');
      setView(state.view, false);
    });

    document.querySelectorAll('.sq-tabs button').forEach((b) => {
      b.onclick = () => {
        state.sqTab = b.dataset.sq;
        document.querySelectorAll('.sq-tabs button').forEach((x) => {
          x.setAttribute('aria-pressed', String(x === b));
        });
      };
    });

    $('showcase-download-xcursor').onclick = () => {
      $('fht-card').scrollIntoView({ behavior: 'smooth', block: 'center' });
    };

    // Sound toggle & vertical volume slider
    const soundBtn = $('sound-btn');
    const volWrap = $('vol-wrap');
    soundBtn.addEventListener('click', (e) => {
      if (e.shiftKey) {
        volWrap.hidden = !volWrap.hidden;
        return;
      }
      const next = !Audio.isEnabled();
      Audio.setEnabled(next);
      soundBtn.setAttribute('aria-pressed', String(next));
      if (next) Audio.meow(1.08);
    });
    soundBtn.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      volWrap.hidden = !volWrap.hidden;
    });

    const updateVolFromEvent = (e) => {
      const rect = volWrap.getBoundingClientRect();
      const v = clamp(1 - (e.clientY - rect.top) / rect.height, 0, 1);
      Audio.setVolume(v);
      Audio.setEnabled(v > 0.01);
      soundBtn.setAttribute('aria-pressed', String(v > 0.01));
      $('vol-fill').style.height = `${Math.round(v * 100)}%`;
      volWrap.setAttribute('aria-valuenow', String(Math.round(v * 100)));
    };
    let volDrag = false;
    volWrap.addEventListener('pointerdown', (e) => { volDrag = true; volWrap.setPointerCapture(e.pointerId); updateVolFromEvent(e); });
    volWrap.addEventListener('pointermove', (e) => { if (volDrag) updateVolFromEvent(e); });
    volWrap.addEventListener('pointerup', () => { volDrag = false; });

    // Playground toolbar chips
    $('toggle-mode').onclick = () => { state.mode = state.mode === 'lit' ? 'flat' : 'lit'; syncModeButtons(); };
    $('toggle-sticker').onclick = () => { state.sticker = !state.sticker; syncModeButtons(); };
    $('toggle-bones-play').onclick = () => {
      state.showBonesPlay = !state.showBonesPlay;
      $('toggle-bones-play').setAttribute('aria-pressed', String(state.showBonesPlay));
    };
    $('toggle-yarn').onclick = () => {
      state.showYarn = !state.showYarn;
      $('toggle-yarn').setAttribute('aria-pressed', String(state.showYarn));
    };
    $('toggle-cursor').onclick = () => {
      state.hideCursor = !state.hideCursor;
      $('toggle-cursor').setAttribute('aria-pressed', String(state.hideCursor));
      document.documentElement.classList.toggle('hide-cursor', state.view === 'play' && state.hideCursor);
    };

    // Pointer tracking, yarn drag, shake detection, click swat + paw print
    window.addEventListener('pointermove', (e) => {
      state.pointerX = e.clientX;
      state.pointerY = e.clientY;
      state.pointerSeen = true;

      if (state.yarn.drag) {
        state.yarn.vx = (e.clientX - state.yarn.x) * 14;
        state.yarn.vy = (e.clientY - state.yarn.y) * 14;
        state.yarn.x = e.clientX;
        state.yarn.y = e.clientY;
        return;
      }

      if (state.view === 'play' && !state.square) {
        const now = performance.now();
        state.shakeSamples.push({ x: e.clientX, t: now });
        while (state.shakeSamples.length > 0 && now - state.shakeSamples[0].t > 450) {
          state.shakeSamples.shift();
        }
        let flips = 0;
        let lastDir = 0;
        for (let i = 1; i < state.shakeSamples.length; i++) {
          const dx = state.shakeSamples[i].x - state.shakeSamples[i - 1].x;
          if (Math.abs(dx) > 14) {
            const d = Math.sign(dx);
            if (lastDir && d !== lastDir) flips++;
            lastDir = d;
          }
        }
        if (flips >= 4 && state.clip !== 'spinFall') {
          state.shakeSamples.length = 0;
          triggerClip('spinFall', true);
        }
      }
    });

    const playArea = $('view-play');
    playArea.addEventListener('pointerdown', (e) => {
      if (e.button === 2) return;
      $('ctx-menu').hidden = true;
      if (e.target.closest('#moves') || e.target.closest('.play-tools') || e.target.closest('.play-hint')) return;

      // Check yarn ball grab
      const y = state.yarn;
      if (state.showYarn && Math.hypot(e.clientX - y.x, e.clientY - y.y) <= y.r + 18) {
        y.drag = true;
        Audio.yarnTap();
        return;
      }

      addPawPrint(e.clientX, e.clientY);
      const side = e.clientX < state.catX ? 'pawLeft' : 'pawRight';
      triggerClip(side, true);
    });

    window.addEventListener('pointerup', () => {
      if (state.yarn.drag) {
        state.yarn.drag = false;
        Audio.yarnTap();
      }
    });

    playArea.addEventListener('wheel', () => {
      if (state.view === 'play' && !state.square) {
        triggerClip('roll', false);
        clearTimeout(playArea._rollTimer);
        playArea._rollTimer = setTimeout(() => {
          if (state.clip === 'roll') triggerClip('idle', false);
        }, 700);
      }
    }, { passive: true });

    // Right-click mini menu in Playground
    const menu = $('ctx-menu');
    playArea.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      menu.style.left = `${Math.min(e.clientX, window.innerWidth - 200)}px`;
      menu.style.top = `${Math.min(e.clientY, window.innerHeight - 230)}px`;
      menu.hidden = false;
    });
    window.addEventListener('click', (e) => {
      if (!e.target.closest('#ctx-menu')) menu.hidden = true;
    });
    menu.addEventListener('click', (e) => {
      const btn = e.target.closest('button');
      if (!btn) return;
      const act = btn.dataset.act;
      menu.hidden = true;
      if (act === 'paw') triggerClip('pawRight', true);
      else if (act === 'meow') triggerClip('meow', true);
      else if (act === 'purr') triggerClip('purr360', true);
      else if (act === 'stretch') triggerClip('stretch', false);
      else if (act === 'sleep') triggerClip('lieDown', false);
      else if (act === 'sheet') setView('sheet', true);
    });
  }

  // Boot
  buildCoatPicker();
  buildShowcaseGallery();
  buildDock();
  buildSheetControls();
  buildSquareFooter();
  bindEvents();
  const initialHash = location.hash.replace('#', '');
  setView(initialHash === 'sheet' || initialHash === 'showcase' ? initialHash : 'play', false);
  resizeCanvases();
  requestAnimationFrame(tick);
})();
