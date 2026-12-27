// Snowmei Cat Cursor — Original Procedural 3D-Projected Figurine Engine
// Renders Snowmei (snow leopard Mei Mei) and companion coats with both
// Cycles-inspired soft `lit` figurine shading + warm sticker outline and crisp `flat` mode.

(function (global) {
  'use strict';

  const DEG = Math.PI / 180;
  const TAU = Math.PI * 2;
  const clamp = (v, lo, hi) => (v < lo ? lo : v > hi ? hi : v);
  const lerp = (a, b, t) => a + (b - a) * t;
  const smooth = (t) => {
    const x = clamp(t, 0, 1);
    return x * x * (3 - 2 * x);
  };
  const easeOutBack = (t) => {
    const c1 = 1.70158;
    const c3 = c1 + 1;
    const x = clamp(t, 0, 1) - 1;
    return 1 + c3 * x * x * x + c1 * x * x;
  };
  const easeInOut = (t) => {
    const x = clamp(t, 0, 1);
    return x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2;
  };

  // Coat presets — Snowmei is the star & default
  const COATS = [
    {
      id: 'snowmei',
      label: 'Snowmei',
      subtitle: 'Snow leopard',
      fur: '#f1f2f4',
      furShade: '#c6cad1',
      furHighlight: '#ffffff',
      belly: '#fbfcfd',
      rim: '#484a50',
      earInner: '#dfd1d2',
      earOuter: '#6e7179',
      earStyle: 'round', // short rounded snow-leopard ears!
      eyeOuter: '#171110',
      eyeInner: '#2e1e18',
      eyeRing: '#100c0b',
      eyeSize: 1.24,
      pupil: null,
      nose: '#2d2d32',
      mouth: '#1e1e22',
      tongue: '#d87b84',
      pad: '#18181b',
      pawRim: '#f8f8fa',
      tailTip: '#2a2b30',
      tailRings: true,
      tailThick: 1.28,
      speckles: true,
      rosettes: true,
      cheekStripes: true,
      noseBridge: true,
      sticker: '#fafaf7',
      accent: '#7ea2bf',
      spin: ['#18181b', '#7e8694'],
    },
    {
      id: 'black',
      label: 'Obsidian',
      subtitle: 'Black cat',
      fur: '#19191c',
      furShade: '#0d0d0f',
      furHighlight: '#3b3c42',
      belly: '#222226',
      rim: '#36373d',
      earInner: '#4c393d',
      earOuter: '#141416',
      earStyle: 'pointy',
      eyeOuter: '#e9b53a',
      eyeInner: '#f4ce6a',
      eyeRing: '#050505',
      eyeSize: 1.0,
      pupil: '#0c0c0e',
      nose: '#40383a',
      mouth: '#a32a38',
      tongue: '#cc5260',
      pad: '#2d282a',
      pawRim: '#3a3a40',
      tailTip: '#121215',
      tailRings: false,
      tailThick: 0.92,
      speckles: false,
      rosettes: false,
      cheekStripes: false,
      noseBridge: false,
      sticker: '#f7f7f4',
      accent: '#e9b53a',
      spin: ['#e9b53a', '#4d4d52'],
    },
    {
      id: 'ginger',
      label: 'Bengal',
      subtitle: 'Golden spotted',
      fur: '#dfa055',
      furShade: '#b7742d',
      furHighlight: '#f7c888',
      belly: '#f7dfc0',
      rim: '#6f4219',
      earInner: '#ebb3a5',
      earOuter: '#8d5320',
      earStyle: 'pointy',
      eyeOuter: '#6cae4c',
      eyeInner: '#9dd276',
      eyeRing: '#201812',
      eyeSize: 1.0,
      pupil: '#15120f',
      nose: '#5a3525',
      mouth: '#3e2318',
      tongue: '#dc7478',
      pad: '#5e3c31',
      pawRim: '#f4caa0',
      tailTip: '#5d3719',
      tailRings: true,
      tailThick: 0.95,
      speckles: false,
      rosettes: true,
      cheekStripes: true,
      noseBridge: false,
      sticker: '#faf9f5',
      accent: '#dfa055',
      spin: ['#dfa055', '#6f4219'],
    },
    {
      id: 'ragdoll',
      label: 'Ragdoll',
      subtitle: 'Cream point',
      fur: '#f3ede3',
      furShade: '#cfc3b3',
      furHighlight: '#ffffff',
      belly: '#faf6ef',
      rim: '#6f5b4f',
      earInner: '#dfc4c0',
      earOuter: '#6c564a',
      earStyle: 'pointy',
      eyeOuter: '#4590d6',
      eyeInner: '#78b9ef',
      eyeRing: '#1b2029',
      eyeSize: 1.08,
      pupil: '#0c121b',
      nose: '#5d4942',
      mouth: '#4a3833',
      tongue: '#df828c',
      pad: '#6b534c',
      pawRim: '#faf5ee',
      tailTip: '#6b5548',
      tailRings: false,
      tailThick: 1.15,
      speckles: false,
      rosettes: false,
      cheekStripes: false,
      noseBridge: true,
      mask: '#6c5548',
      sticker: '#fafaf7',
      accent: '#4590d6',
      spin: ['#4590d6', '#6c5548'],
    },
    {
      id: 'british',
      label: 'British Blue',
      subtitle: 'Shorthair',
      fur: '#7d8a9c',
      furShade: '#566273',
      furHighlight: '#a8b4c4',
      belly: '#9aa6b5',
      rim: '#3f4957',
      earInner: '#b99ca5',
      earOuter: '#5d697a',
      earStyle: 'round',
      eyeOuter: '#ea9e36',
      eyeInner: '#f7c164',
      eyeRing: '#1d1c1a',
      eyeSize: 1.1,
      pupil: '#15120f',
      nose: '#464d59',
      mouth: '#2e333c',
      tongue: '#cf747f',
      pad: '#4a4e57',
      pawRim: '#9aa6b5',
      tailTip: '#5a6576',
      tailRings: false,
      tailThick: 1.05,
      speckles: false,
      rosettes: false,
      cheekStripes: false,
      noseBridge: false,
      sticker: '#fafaf7',
      accent: '#ea9e36',
      spin: ['#ea9e36', '#566273'],
    },
    {
      id: 'calico',
      label: 'Bobtail',
      subtitle: 'Calico',
      fur: '#f5efe6',
      furShade: '#d2c6b6',
      furHighlight: '#ffffff',
      belly: '#fcfaf6',
      rim: '#3c342e',
      earInner: '#e7c1b8',
      earOuter: '#2d2825',
      earStyle: 'pointy',
      eyeOuter: '#b8943a',
      eyeInner: '#dfbe64',
      eyeRing: '#1a1714',
      eyeSize: 1.04,
      pupil: '#110f0d',
      nose: '#d6938c',
      mouth: '#443530',
      tongue: '#de7882',
      pad: '#d89b94',
      pawRim: '#faf7f2',
      tailTip: '#d97a36',
      tailRings: false,
      tailThick: 0.78,
      speckles: false,
      rosettes: false,
      cheekStripes: false,
      noseBridge: false,
      patchA: '#2a2623',
      patchB: '#d97a36',
      sticker: '#fafaf7',
      accent: '#d97a36',
      spin: ['#d97a36', '#2a2623'],
    },
    {
      id: 'fold',
      label: 'Scottish Fold',
      subtitle: 'Silver tabby',
      fur: '#adb4bd',
      furShade: '#7d858f',
      furHighlight: '#d2d7de',
      belly: '#d0d5db',
      rim: '#484f59',
      earInner: '#c8aeb3',
      earOuter: '#6e7682',
      earStyle: 'fold',
      eyeOuter: '#84c254',
      eyeInner: '#b2df84',
      eyeRing: '#17191c',
      eyeSize: 1.12,
      pupil: '#101215',
      nose: '#4b5059',
      mouth: '#2f343b',
      tongue: '#d87a83',
      pad: '#555861',
      pawRim: '#d0d5db',
      tailTip: '#4d545e',
      tailRings: true,
      tailThick: 0.98,
      speckles: false,
      rosettes: false,
      cheekStripes: true,
      noseBridge: false,
      sticker: '#fafaf7',
      accent: '#84c254',
      spin: ['#84c254', '#555d69'],
    },
  ];

  const COAT_BY_ID = Object.fromEntries(COATS.map((c) => [c.id, c]));

  // Default rest pose matching Snowmei's iconic seated figurine silhouette
  function makePose() {
    return {
      root: { x: 0, y: 0, z: 0, yaw: 0, pitch: 0, roll: 0, squash: 1, tilt: 0 },
      pelvis: { x: 0, y: 17, z: -13, r: 16.5 },
      chest: { x: 0, y: 29, z: 7, r: 14.5 },
      head: { x: 0, y: 49, z: 12, yaw: 0, pitch: 0, roll: 0, r: 17.5 },
      earL: { pitch: 0, splay: 0 },
      earR: { pitch: 0, splay: 0 },
      legFL: { x: -8.5, y: 0, z: 14, showPad: 0, lift: 0 },
      legFR: { x: 8.5, y: 0, z: 14, showPad: 0, lift: 0 },
      legBL: { x: -11.5, y: 0, z: -14, showPad: 0, lift: 0 },
      legBR: { x: 11.5, y: 0, z: -14, showPad: 0, lift: 0 },
      tail: { lift: 22 * DEG, side: 14 * DEG, curlUp: 28 * DEG, curlSide: 32 * DEG, wave: 0, phase: 0, ground: 1 },
      eyes: { open: 1, lookX: 0, lookY: 0, happy: 0, dizzy: 0, phase: 0 },
      mouth: { open: 0 },
      spinner: { alpha: 0, phase: 0 },
      shadow: { alpha: 1, scale: 1 },
      fx: { zzz: 0, hearts: 0, meow: 0, phase: 0, pawPop: 0 },
      sit: 0.75,
    };
  }

  function applySitPose(p, breath, phase) {
    p.sit = 1;
    p.pelvis.x = 0; p.pelvis.y = 14.5 + breath * 0.5; p.pelvis.z = -9;
    p.chest.x = 0; p.chest.y = 31 + breath * 0.9; p.chest.z = 2.5;
    p.head.x = 0; p.head.y = 51.5 + breath * 1.1; p.head.z = 4.5;
    p.head.pitch = 0.04 * Math.sin(phase * 1.1);
    p.head.roll = 0.03 * Math.sin(phase * 0.7);
    p.legBL.x = -11.5; p.legBL.y = 4.5; p.legBL.z = -8;
    p.legBR.x = 11.5; p.legBR.y = 4.5; p.legBR.z = -8;
    p.legFL.x = -7.8; p.legFL.y = 3; p.legFL.z = 11;
    p.legFR.x = 7.8; p.legFR.y = 3; p.legFR.z = 11;
    p.tail.lift = -0.08;
    p.tail.side = 0.65 + 0.14 * Math.sin(phase * 1.3);
    p.tail.curlSide = 0.55 + 0.25 * Math.sin(phase * 1.0 - 0.6);
    p.tail.curlUp = 0.12 + 0.06 * Math.cos(phase * 1.2);
    p.tail.wave = 0.08;
    p.tail.phase = phase;
    p.tail.ground = 1;
  }

  function blinkAt(t, period, at) {
    const u = ((t % period) + period) % period;
    const d = Math.abs(u - at);
    if (d > 0.14) return 1;
    return smooth(Math.abs(d - 0) / 0.14);
  }

  // All 16 procedural clips
  const CLIPS = {
    idle: {
      label: 'Idle',
      duration: 4.0,
      loop: true,
      frames: 32,
      pose(t) {
        const p = makePose();
        const ph = (t / 4.0) * TAU;
        const breath = Math.sin(ph);
        applySitPose(p, breath, ph);
        // Signature Snowmei "*paws at you*" periodic raised paw with chunky black toe beans!
        const pawWindow = smooth((Math.sin(ph - 0.65) + 0.25) * 1.8);
        p.legFR.x = lerp(7.8, 5.2, pawWindow);
        p.legFR.y = lerp(3, 21.5 + Math.sin(ph * 3) * 1.2, pawWindow);
        p.legFR.z = lerp(11, 20.5, pawWindow);
        p.legFR.showPad = pawWindow;
        p.legFR.lift = pawWindow;
        p.head.yaw = 0.12 * Math.sin(ph * 0.5);
        p.earL.pitch = 0.08 * Math.sin(ph * 2);
        p.earR.pitch = -0.08 * Math.sin(ph * 2 + 0.4);
        p.eyes.open = Math.min(blinkAt(t, 4.0, 2.35), blinkAt(t, 4.0, 3.65));
        p.eyes.phase = ph;
        return p;
      },
    },
    walk: {
      label: 'Walk',
      duration: 0.72,
      loop: true,
      frames: 16,
      strideLength: 42,
      pose(t) {
        const p = makePose();
        const ph = (t / 0.72) * TAU;
        p.sit = 0;
        const bob = Math.abs(Math.sin(ph));
        p.pelvis.y = 19 + bob * 2.4; p.pelvis.z = -14;
        p.chest.y = 22.5 + Math.abs(Math.sin(ph + 0.5)) * 2.4; p.chest.z = 11;
        p.head.y = 40.5 + bob * 2.1; p.head.z = 21;
        p.head.pitch = 0.06 * Math.sin(ph * 2);
        p.root.roll = 0.045 * Math.sin(ph);
        const legs = [
          [p.legFL, 0, -8.5, 13],
          [p.legBR, 0.12, 10.5, -13],
          [p.legFR, Math.PI, 8.5, 13],
          [p.legBL, Math.PI + 0.12, -10.5, -13],
        ];
        for (const [leg, off, bx, bz] of legs) {
          const s = Math.sin(ph + off);
          const lift = Math.max(0, Math.cos(ph + off));
          leg.x = bx;
          leg.z = bz + s * 11;
          leg.y = lift * 9.5;
          leg.lift = lift;
          leg.showPad = lift * 0.45;
        }
        p.tail.lift = 0.58 + 0.12 * Math.sin(ph * 2);
        p.tail.side = 0.32 * Math.sin(ph);
        p.tail.curlUp = 0.52;
        p.tail.wave = 0.2;
        p.tail.phase = ph;
        p.tail.ground = 0;
        return p;
      },
    },
    run: {
      label: 'Run',
      duration: 0.44,
      loop: true,
      frames: 12,
      strideLength: 78,
      pose(t) {
        const p = makePose();
        const ph = (t / 0.44) * TAU;
        p.sit = 0;
        const arc = Math.sin(ph);
        p.root.y = Math.max(0, arc) * 11;
        p.root.pitch = 0.17 * Math.cos(ph);
        p.pelvis.y = 19; p.pelvis.z = -16.5;
        p.chest.y = 22; p.chest.z = 14.5;
        p.head.y = 39; p.head.z = 26;
        p.head.pitch = -0.1 * Math.cos(ph);
        const fSwing = Math.sin(ph);
        const bSwing = Math.sin(ph + Math.PI * 0.85);
        p.legFL.x = -8.5; p.legFL.z = 15 + fSwing * 14; p.legFL.y = Math.max(0, Math.cos(ph)) * 12; p.legFL.showPad = 0.35;
        p.legFR.x = 8.5; p.legFR.z = 15 + Math.sin(ph + 0.25) * 14; p.legFR.y = Math.max(0, Math.cos(ph + 0.25)) * 12; p.legFR.showPad = 0.35;
        p.legBL.x = -11; p.legBL.z = -15 + bSwing * 15; p.legBL.y = Math.max(0, -Math.cos(ph)) * 11;
        p.legBR.x = 11; p.legBR.z = -15 + Math.sin(ph + Math.PI * 0.85 + 0.25) * 15; p.legBR.y = Math.max(0, -Math.cos(ph + 0.25)) * 11;
        p.tail.lift = 0.22;
        p.tail.side = 0.18 * Math.sin(ph);
        p.tail.curlUp = 0.18;
        p.tail.wave = 0.25;
        p.tail.phase = ph;
        p.tail.ground = 0;
        p.shadow.scale = 1 - p.root.y * 0.015;
        p.shadow.alpha = 1 - p.root.y * 0.02;
        p.earL.pitch = -0.22; p.earR.pitch = -0.22;
        return p;
      },
    },
    sit: {
      label: 'Sit',
      duration: 4.0,
      loop: true,
      frames: 32,
      pose(t) {
        const p = makePose();
        const ph = (t / 4.0) * TAU;
        applySitPose(p, Math.sin(ph), ph);
        p.legFR.x = 6.2;
        p.legFR.y = 19.5 + Math.sin(ph * 2) * 1.4;
        p.legFR.z = 19.5;
        p.legFR.showPad = 1;
        p.legFR.lift = 1;
        p.head.pitch = 0.03 * Math.sin(ph * 1.5);
        p.eyes.open = blinkAt(t, 4.0, 1.9);
        return p;
      },
    },
    loading: {
      label: 'Loading',
      duration: 3.2,
      loop: true,
      frames: 32,
      pose(t) {
        const p = makePose();
        const ph = (t / 3.2) * TAU;
        applySitPose(p, Math.sin(ph * 2), ph);
        p.head.roll = 0.24 * Math.sin(ph);
        p.head.yaw = 0.22 * Math.cos(ph);
        p.eyes.lookX = Math.cos(ph) * 0.7;
        p.eyes.lookY = Math.sin(ph) * 0.55;
        p.spinner.alpha = 1;
        p.spinner.phase = ph * 2;
        p.legFR.x = 6.2; p.legFR.y = 16 + Math.sin(ph * 2) * 3; p.legFR.z = 18; p.legFR.showPad = 0.9;
        return p;
      },
    },
    lieDown: {
      label: 'Lie down',
      duration: 2.1,
      loop: false,
      frames: 32,
      next: 'sleep',
      pose(t) {
        const u = clamp(t / 2.1, 0, 1);
        const s = easeInOut(u);
        const p = makePose();
        applySitPose(p, Math.sin(u * Math.PI), u * TAU);
        p.pelvis.y = lerp(14.5, 11.5, s); p.pelvis.z = lerp(-9, -12, s);
        p.chest.y = lerp(31, 14.5, s); p.chest.z = lerp(2.5, 9, s);
        p.head.y = lerp(51.5, 24.5, s); p.head.z = lerp(4.5, 17, s);
        p.head.pitch = lerp(0, 0.26, s);
        p.legFL.y = lerp(3, 1.5, s); p.legFL.z = lerp(11, 17, s);
        p.legFR.y = lerp(3, 1.5, s); p.legFR.z = lerp(11, 17, s);
        p.tail.side = lerp(0.65, 1.28, s);
        p.tail.curlSide = lerp(0.55, 1.15, s);
        p.eyes.open = lerp(1, 0.08, smooth((u - 0.35) / 0.6));
        return p;
      },
    },
    sleep: {
      label: 'Sleep',
      duration: 3.6,
      loop: true,
      frames: 32,
      pose(t) {
        const p = makePose();
        const ph = (t / 3.6) * TAU;
        const br = Math.sin(ph);
        p.sit = 0;
        p.pelvis.x = 0; p.pelvis.y = 11.5 + br * 0.6; p.pelvis.z = -11;
        p.chest.x = 0; p.chest.y = 13.8 + br * 1.1; p.chest.z = 8.5;
        p.head.x = 0; p.head.y = 24 + br * 0.9; p.head.z = 16.5;
        p.head.yaw = 0.28; p.head.pitch = 0.28; p.head.roll = 0.22;
        p.legFL.x = -7; p.legFL.y = 1; p.legFL.z = 16.5;
        p.legFR.x = 7; p.legFR.y = 1; p.legFR.z = 16.5;
        p.legBL.x = -11; p.legBL.y = 2; p.legBL.z = -10;
        p.legBR.x = 11; p.legBR.y = 2; p.legBR.z = -10;
        p.tail.lift = -0.14;
        p.tail.side = 1.28;
        p.tail.curlSide = 1.15;
        p.tail.curlUp = 0.06;
        p.tail.wave = 0.04;
        p.tail.phase = ph;
        p.tail.ground = 1;
        p.eyes.open = 0.03;
        p.fx.zzz = 1;
        p.fx.phase = t / 3.6;
        p.shadow.scale = 1.08;
        return p;
      },
    },
    wakeUp: {
      label: 'Wake up',
      duration: 2.8,
      loop: false,
      frames: 42,
      next: 'idle',
      pose(t) {
        const u = clamp(t / 2.8, 0, 1);
        const s = easeOutBack(clamp((u - 0.1) / 0.75, 0, 1));
        const p = makePose();
        applySitPose(p, Math.sin(u * Math.PI * 2), u * TAU);
        p.pelvis.y = lerp(11.5, 14.5, smooth(u));
        p.chest.y = lerp(13.8, 31, clamp(s, 0, 1.05));
        p.chest.z = lerp(8.5, 2.5, smooth(u));
        p.head.y = lerp(24, 51.5, clamp(s, 0, 1.06));
        p.head.z = lerp(16.5, 4.5, smooth(u));
        p.head.yaw = lerp(0.28, 0, smooth(u * 1.4));
        p.head.roll = lerp(0.22, 0, smooth(u * 1.4));
        p.eyes.open = smooth((u - 0.25) / 0.5);
        p.mouth.open = Math.sin(clamp((u - 0.2) / 0.45, 0, 1) * Math.PI) * 0.75; // sleepy yawn!
        p.earL.pitch = 0.2 * Math.sin(u * Math.PI);
        p.earR.pitch = 0.2 * Math.sin(u * Math.PI);
        return p;
      },
    },
    pawLeft: {
      label: 'Left paw',
      duration: 0.52,
      loop: false,
      frames: 16,
      next: 'idle',
      pose(t) {
        const u = clamp(t / 0.52, 0, 1);
        const swat = Math.sin(u * Math.PI);
        const p = makePose();
        applySitPose(p, swat * 0.6, u * TAU);
        p.legFL.x = lerp(-7.8, -11.5, swat);
        p.legFL.y = lerp(3, 28, easeOutBack(swat));
        p.legFL.z = lerp(11, 27, swat);
        p.legFL.showPad = 1;
        p.legFL.lift = swat;
        p.head.yaw = -0.18 * swat;
        p.head.roll = -0.1 * swat;
        p.root.squash = 1 + 0.08 * swat;
        p.fx.pawPop = swat;
        return p;
      },
    },
    pawRight: {
      label: 'Right paw',
      duration: 0.52,
      loop: false,
      frames: 16,
      next: 'idle',
      pose(t) {
        const u = clamp(t / 0.52, 0, 1);
        const swat = Math.sin(u * Math.PI);
        const p = makePose();
        applySitPose(p, swat * 0.6, u * TAU);
        p.legFR.x = lerp(7.8, 10.5, swat);
        p.legFR.y = lerp(3, 29, easeOutBack(swat));
        p.legFR.z = lerp(11, 27.5, swat);
        p.legFR.showPad = 1;
        p.legFR.lift = swat;
        p.head.yaw = 0.18 * swat;
        p.head.roll = 0.1 * swat;
        p.root.squash = 1 + 0.08 * swat;
        p.fx.pawPop = swat;
        return p;
      },
    },
    pawBoth: {
      label: 'Both paws',
      duration: 0.62,
      loop: false,
      frames: 20,
      next: 'idle',
      pose(t) {
        const u = clamp(t / 0.62, 0, 1);
        const swat = Math.sin(u * Math.PI);
        const p = makePose();
        applySitPose(p, swat, u * TAU);
        p.root.y = swat * 10;
        p.legFL.x = lerp(-7.8, -11, swat);
        p.legFL.y = lerp(3, 27, swat);
        p.legFL.z = lerp(11, 26, swat);
        p.legFL.showPad = 1;
        p.legFR.x = lerp(7.8, 11, swat);
        p.legFR.y = lerp(3, 27, swat);
        p.legFR.z = lerp(11, 26, swat);
        p.legFR.showPad = 1;
        p.eyes.happy = swat * 0.6;
        p.fx.pawPop = swat;
        p.shadow.scale = 1 - swat * 0.14;
        return p;
      },
    },
    spinFall: {
      label: 'Spin and fall',
      duration: 3.4,
      loop: false,
      frames: 48,
      next: 'idle',
      pose(t) {
        const u = clamp(t / 3.4, 0, 1);
        const p = makePose();
        applySitPose(p, 0, u * TAU);
        if (u < 0.42) {
          const s = u / 0.42;
          p.root.yaw = easeInOut(s) * TAU * 3;
          p.root.y = Math.sin(s * Math.PI) * 16;
          p.eyes.dizzy = 1;
        } else if (u < 0.72) {
          const s = (u - 0.42) / 0.30;
          p.root.yaw = TAU * 3;
          p.root.roll = Math.sin(Math.min(1, s * 1.4) * Math.PI * 0.5) * 1.38;
          p.root.y = Math.abs(Math.sin(s * Math.PI * 2)) * 5 * (1 - s);
          p.eyes.dizzy = 1;
          p.tail.lift = -0.1;
          p.tail.side = 0.85;
        } else {
          const s = easeOutBack((u - 0.72) / 0.28);
          p.root.roll = lerp(1.38, 0, s);
          p.eyes.dizzy = 1 - smooth((u - 0.72) / 0.25);
          p.eyes.open = 1;
        }
        p.eyes.phase = t * 5;
        p.shadow.scale = 1 - p.root.y * 0.012;
        return p;
      },
    },
    purr360: {
      label: 'Purr and turn',
      duration: 2.6,
      loop: false,
      frames: 40,
      next: 'idle',
      pose(t) {
        const u = clamp(t / 2.6, 0, 1);
        const p = makePose();
        applySitPose(p, Math.sin(u * Math.PI * 4) * 0.8, u * TAU);
        p.root.yaw = easeInOut(u) * TAU;
        p.root.y = Math.sin(u * Math.PI) * 7;
        p.eyes.happy = Math.sin(u * Math.PI);
        p.legFR.x = 6; p.legFR.y = 20; p.legFR.z = 19; p.legFR.showPad = 1;
        p.tail.lift = 0.85;
        p.tail.curlUp = 0.65;
        p.tail.side = Math.sin(u * TAU * 2) * 0.45;
        p.tail.ground = 0;
        p.fx.hearts = 1;
        p.fx.phase = u;
        return p;
      },
    },
    stretch: {
      label: 'Stretch',
      duration: 2.8,
      loop: true,
      frames: 24,
      pose(t) {
        const ph = (t / 2.8) * TAU;
        const st = smooth((Math.sin(ph - Math.PI / 2) + 1) * 0.5);
        const p = makePose();
        p.sit = 1 - st;
        p.pelvis.y = lerp(16, 26, st); p.pelvis.z = lerp(-10, -17, st);
        p.chest.y = lerp(29, 13, st); p.chest.z = lerp(4, 14, st);
        p.head.y = lerp(49, 25, st); p.head.z = lerp(7, 25, st);
        p.head.pitch = lerp(0, -0.25, st);
        p.legFL.x = -8; p.legFL.z = lerp(11, 27, st); p.legFL.y = lerp(2, 1, st);
        p.legFR.x = 8; p.legFR.z = lerp(11, 27, st); p.legFR.y = lerp(2, 1, st);
        p.legBL.x = -11; p.legBL.z = -15; p.legBL.y = 2;
        p.legBR.x = 11; p.legBR.z = -15; p.legBR.y = 2;
        p.tail.lift = lerp(0.1, 1.05, st);
        p.tail.curlUp = lerp(0.25, 0.72, st);
        p.tail.ground = 0;
        p.eyes.happy = st * 0.9;
        return p;
      },
    },
    meow: {
      label: 'Meow',
      duration: 1.1,
      loop: false,
      frames: 28,
      next: 'idle',
      pose(t) {
        const u = clamp(t / 1.1, 0, 1);
        const m = Math.sin(u * Math.PI);
        const p = makePose();
        applySitPose(p, m * 0.9, u * TAU);
        p.head.y += m * 3.5;
        p.head.pitch = -0.22 * m;
        p.mouth.open = Math.sin(clamp((u - 0.1) / 0.7, 0, 1) * Math.PI);
        p.legFR.x = 6.2; p.legFR.y = 21 + m * 3; p.legFR.z = 20; p.legFR.showPad = 1;
        p.earL.splay = 0.18 * m;
        p.earR.splay = 0.18 * m;
        p.fx.meow = m;
        p.fx.phase = u;
        return p;
      },
    },
    roll: {
      label: 'Roll',
      duration: 0.64,
      loop: true,
      frames: 24,
      pose(t) {
        const ph = (t / 0.64) * TAU;
        const p = makePose();
        p.sit = 0;
        p.root.y = 20 + Math.abs(Math.sin(ph)) * 3;
        p.root.pitch = ph;
        p.pelvis.y = 14; p.pelvis.z = -7;
        p.chest.y = 18; p.chest.z = 7;
        p.head.y = 30; p.head.z = 11;
        p.legFL.x = -7; p.legFL.y = 6; p.legFL.z = 12; p.legFL.showPad = 0.8;
        p.legFR.x = 7; p.legFR.y = 6; p.legFR.z = 12; p.legFR.showPad = 0.8;
        p.legBL.x = -8; p.legBL.y = 4; p.legBL.z = -9;
        p.legBR.x = 8; p.legBR.y = 4; p.legBR.z = -9;
        p.tail.lift = 0.45;
        p.tail.curlUp = 1.25;
        p.tail.side = 0.4;
        p.tail.ground = 0;
        p.eyes.happy = 0.7;
        return p;
      },
    },
  };

  const CLIP_ORDER = [
    'idle', 'walk', 'run', 'sit', 'loading',
    'lieDown', 'sleep', 'wakeUp',
    'pawLeft', 'pawRight', 'pawBoth',
    'spinFall', 'purr360', 'stretch', 'meow', 'roll',
  ];

  // 3D transform helper (YXZ + roll around Z)
  function rotPt(x, y, z, yaw, pitch, roll) {
    // Pitch around X
    const cp = Math.cos(pitch), sp = Math.sin(pitch);
    let y1 = y * cp - z * sp;
    let z1 = y * sp + z * cp;
    let x1 = x;
    // Roll around Z
    const cr = Math.cos(roll), sr = Math.sin(roll);
    let x2 = x1 * cr - y1 * sr;
    let y2 = x1 * sr + y1 * cr;
    let z2 = z1;
    // Yaw around Y
    const cy = Math.cos(yaw), sy = Math.sin(yaw);
    return {
      x: x2 * cy + z2 * sy,
      y: y2,
      z: -x2 * sy + z2 * cy,
    };
  }

  function makeProjector(cx, cy, scale, yaw, camPitch) {
    const cp = Math.cos(camPitch), sp = Math.sin(camPitch);
    const cyw = Math.cos(yaw), syw = Math.sin(yaw);
    const persp = 360;
    return function proj(pt) {
      // Rotate world point by facing yaw around Y
      const rx = pt.x * cyw + pt.z * syw;
      const rz = -pt.x * syw + pt.z * cyw;
      const ry = pt.y;
      // Camera pitch looking slightly down (positive camPitch lifts camera)
      const vy = ry * cp - rz * sp;
      const vz = ry * sp + rz * cp;
      const k = persp / (persp - vz * 0.45);
      return {
        x: cx + rx * scale * k,
        y: cy - vy * scale * k,
        z: vz,
        s: scale * k,
      };
    };
  }

  function shadeHex(hex, factor) {
    const c = hex.replace('#', '');
    const r = clamp(Math.round(parseInt(c.slice(0, 2), 16) * factor), 0, 255);
    const g = clamp(Math.round(parseInt(c.slice(2, 4), 16) * factor), 0, 255);
    const b = clamp(Math.round(parseInt(c.slice(4, 6), 16) * factor), 0, 255);
    return `rgb(${r},${g},${b})`;
  }

  function drawSphereFill(ctx, x, y, rx, ry, coat, mode, overrideBase, overrideShade) {
    ctx.beginPath();
    ctx.ellipse(x, y, Math.max(0.5, rx), Math.max(0.5, ry), 0, 0, TAU);
    if (mode === 'flat') {
      ctx.fillStyle = overrideBase || coat.fur;
      ctx.fill();
      return;
    }
    const base = overrideBase || coat.fur;
    const shade = overrideShade || coat.furShade;
    const g = ctx.createRadialGradient(
      x - rx * 0.30,
      y - ry * 0.34,
      Math.max(1, rx * 0.14),
      x + rx * 0.06,
      y + ry * 0.12,
      Math.max(rx, ry) * 1.24
    );
    g.addColorStop(0, coat.furHighlight && !overrideBase ? coat.furHighlight : base);
    g.addColorStop(0.72, base);
    g.addColorStop(1, overrideShade ? shade : lerpHex(base, shade, 0.52));
    ctx.fillStyle = g;
    ctx.fill();
  }

  function lerpHex(hexA, hexB, t) {
    const a = hexA.replace('#', '');
    const b = hexB.replace('#', '');
    const r = Math.round(lerp(parseInt(a.slice(0, 2), 16), parseInt(b.slice(0, 2), 16), t));
    const g = Math.round(lerp(parseInt(a.slice(2, 4), 16), parseInt(b.slice(2, 4), 16), t));
    const bl = Math.round(lerp(parseInt(a.slice(4, 6), 16), parseInt(b.slice(4, 6), 16), t));
    return `rgb(${r},${g},${bl})`;
  }

  function drawRosette(ctx, x, y, r, color, alpha) {
    ctx.save();
    ctx.globalAlpha = alpha;
    ctx.fillStyle = color;
    const pts = [
      [-0.55, -0.45, 0.38],
      [0.52, -0.35, 0.34],
      [-0.3, 0.56, 0.36],
      [0.48, 0.45, 0.30],
    ];
    for (const [ox, oy, rr] of pts) {
      ctx.beginPath();
      ctx.arc(x + ox * r, y + oy * r, Math.max(0.6, rr * r), 0, TAU);
      ctx.fill();
    }
    ctx.globalAlpha = alpha * 0.38;
    ctx.beginPath();
    ctx.arc(x, y, r * 0.34, 0, TAU);
    ctx.fill();
    ctx.restore();
  }

  // Reusable offscreen buffer for crisp figurine sticker outline
  let _buf = null;
  let _bctx = null;
  let _sbuf = null;
  let _sbctx = null;

  function ensureBuf(w, h) {
    if (!_buf) {
      _buf = document.createElement('canvas');
      _bctx = _buf.getContext('2d');
      _sbuf = document.createElement('canvas');
      _sbctx = _sbuf.getContext('2d');
    }
    if (_buf.width !== w || _buf.height !== h) {
      _buf.width = w; _buf.height = h;
      _sbuf.width = w; _sbuf.height = h;
    }
  }

  function computeTailPoints(pose, coat) {
    const segs = 12;
    const len = 4.6 * (coat.id === 'calico' ? 0.45 : 1.0);
    const pts = [];
    let x = pose.pelvis.x;
    let y = pose.pelvis.y - 3;
    let z = pose.pelvis.z - 11;
    let yaw = Math.PI + pose.tail.side;
    let pitch = pose.tail.lift;
    for (let i = 0; i <= segs; i++) {
      const f = i / segs;
      pts.push({ x, y, z, r: lerp(6.8, 7.6, f * 0.7) * (coat.tailThick || 1) * (1 - Math.pow(Math.max(0, f - 0.85) / 0.15, 2) * 0.35), f });
      const w = Math.sin(pose.tail.phase * 2 + f * 3.8) * pose.tail.wave;
      yaw += (pose.tail.curlSide / segs) + w * 0.08;
      pitch += pose.tail.curlUp / segs;
      const dx = Math.sin(yaw) * Math.cos(pitch) * len;
      const dz = Math.cos(yaw) * Math.cos(pitch) * len;
      const dy = Math.sin(pitch) * len;
      x += dx;
      y += dy;
      z += dz;
      if (pose.tail.ground && y < 4.5) y = 4.5;
    }
    return pts;
  }

  function applyRootTransform(pt, pose) {
    const cy = pose.root.y + 18;
    const lx = pt.x;
    const ly = pt.y - 18;
    const lz = pt.z;
    const rp = rotPt(lx, ly * pose.root.squash, lz, pose.root.yaw, pose.root.pitch, pose.root.roll);
    return { x: rp.x + pose.root.x, y: rp.y + cy, z: rp.z + pose.root.z };
  }

  function renderCoreCat(ctx, pose, coat, proj, mode, showBones) {
    const items = [];
    const T = (pt) => applyRootTransform(pt, pose);

    // 1. Tail segments (12-segment plush snow-leopard tail with rings & charcoal tip)
    const tailPts = computeTailPoints(pose, coat);
    const tailWorld = tailPts.map((pt) => {
      const wp = T(pt);
      return { ...proj(wp), r: pt.r, f: pt.f, wp };
    });
    for (let i = 0; i < tailWorld.length; i++) {
      const tp = tailWorld[i];
      items.push({
        z: tp.z - 0.2,
        draw() {
          const r = tp.r * tp.s;
          let col = coat.fur;
          let shd = coat.furShade;
          if (tp.f >= 0.80) {
            col = coat.tailTip;
            shd = shadeHex(coat.tailTip, 0.72);
          } else if (coat.tailRings && tp.f >= 0.62 && tp.f < 0.70) {
            col = '#5a5d65';
            shd = '#3a3d44';
          }
          drawSphereFill(ctx, tp.x, tp.y, r, r * 0.96, coat, mode, col, shd);
          if (coat.rosettes && tp.f > 0.16 && tp.f < 0.58 && i % 3 === 0) {
            ctx.save();
            ctx.fillStyle = 'rgba(42,44,50,0.68)';
            ctx.beginPath();
            ctx.ellipse(tp.x + r * 0.15, tp.y - r * 0.12, r * 0.34, r * 0.26, 0.2, 0, TAU);
            ctx.fill();
            ctx.restore();
          }
          if (coat.id === 'calico' && tp.f > 0.45 && tp.f < 0.78) {
            drawSphereFill(ctx, tp.x, tp.y, r, r, coat, mode, coat.patchA, '#181615');
          }
        },
      });
    }

    // 2. Body pelvis & chest + neck bridge (plump collectible cat silhouette)
    const pPelvis = proj(T(pose.pelvis));
    const pChest = proj(T(pose.chest));
    const pMid = proj(T({
      x: lerp(pose.pelvis.x, pose.chest.x, 0.5),
      y: lerp(pose.pelvis.y, pose.chest.y, 0.5),
      z: lerp(pose.pelvis.z, pose.chest.z, 0.5),
    }));
    const pNeck = proj(T({
      x: lerp(pose.chest.x, pose.head.x, 0.52),
      y: lerp(pose.chest.y, pose.head.y, 0.52),
      z: lerp(pose.chest.z, pose.head.z, 0.52),
    }));

    const bodyParts = [
      { p: pPelvis, rx: pose.pelvis.r * 1.08, ry: pose.pelvis.r * 0.96, spot: true },
      { p: pMid, rx: 15.8, ry: 14.5, spot: true },
      { p: pChest, rx: pose.chest.r * 1.03, ry: pose.chest.r * 1.0, spot: false },
      { p: pNeck, rx: 12.6, ry: 10.6, spot: false },
    ];
    for (const bp of bodyParts) {
      items.push({
        z: bp.p.z,
        draw() {
          const rx = bp.rx * bp.p.s;
          const ry = bp.ry * bp.p.s;
          drawSphereFill(ctx, bp.p.x, bp.p.y, rx, ry, coat, mode);
          if (coat.rosettes && bp.spot) {
            drawRosette(ctx, bp.p.x - rx * 0.48, bp.p.y - ry * 0.1, rx * 0.34, coat.rim, mode === 'flat' ? 0.65 : 0.55);
            drawRosette(ctx, bp.p.x + rx * 0.44, bp.p.y + ry * 0.08, rx * 0.31, coat.rim, mode === 'flat' ? 0.62 : 0.52);
          }
          if (coat.id === 'calico' && bp.spot) {
            ctx.save();
            ctx.fillStyle = coat.patchB;
            ctx.beginPath();
            ctx.ellipse(bp.p.x + rx * 0.45, bp.p.y + ry * 0.12, rx * 0.45, ry * 0.42, 0.25, 0, TAU);
            ctx.fill();
            ctx.restore();
          }
        },
      });
    }

    // 3. Legs & signature "*paws at you*" black toe beans!
    const legDefs = [
      { key: 'legBL', leg: pose.legBL, r: 7.4, front: false },
      { key: 'legBR', leg: pose.legBR, r: 7.4, front: false },
      { key: 'legFL', leg: pose.legFL, r: 7.6, front: true },
      { key: 'legFR', leg: pose.legFR, r: 8.1, front: true },
    ];
    for (const ld of legDefs) {
      const shoulder = ld.front
        ? { x: pose.chest.x + Math.sign(ld.leg.x) * 7.5, y: pose.chest.y - 3, z: pose.chest.z + 4 }
        : { x: pose.pelvis.x + Math.sign(ld.leg.x) * 9, y: pose.pelvis.y - 2, z: pose.pelvis.z - 2 };
      const pTop = proj(T(shoulder));
      const pPaw = proj(T(ld.leg));
      const pMidLeg = { x: lerp(pTop.x, pPaw.x, 0.55), y: lerp(pTop.y, pPaw.y, 0.55), z: lerp(pTop.z, pPaw.z, 0.55), s: lerp(pTop.s, pPaw.s, 0.55) };
      items.push({
        z: pPaw.z + (ld.leg.showPad > 0.35 ? 2.2 : 0.4),
        draw() {
          // limb bridge capsule
          const pr = ld.r * pPaw.s;
          ctx.save();
          ctx.lineCap = 'round';
          ctx.lineWidth = pr * 1.65;
          ctx.strokeStyle = mode === 'flat' ? coat.fur : coat.furShade;
          ctx.beginPath();
          ctx.moveTo(pTop.x, pTop.y);
          ctx.lineTo(pMidLeg.x, pMidLeg.y);
          ctx.lineTo(pPaw.x, pPaw.y);
          ctx.stroke();
          ctx.restore();

          // fluffy snow-leopard paw sphere
          drawSphereFill(ctx, pPaw.x, pPaw.y, pr * 1.12, pr * 1.02, coat, mode);

          // Tiny dark leg dot on Snowmei
          if (coat.speckles && ld.leg.showPad < 0.3) {
            ctx.fillStyle = 'rgba(42,44,50,0.62)';
            ctx.beginPath();
            ctx.arc(pPaw.x + pr * 0.28, pPaw.y - pr * 0.18, pr * 0.18, 0, TAU);
            ctx.fill();
          }

          // Iconic chunky glossy black toe beans facing forward ("*paws at you*")!
          if (ld.leg.showPad > 0.08) {
            const a = clamp(ld.leg.showPad, 0, 1);
            ctx.save();
            ctx.globalAlpha = a;
            // Subtle crisp ring around bean cluster
            const beans = [
              [-0.48, -0.22, 0.19, 0.26, -0.35],
              [-0.17, -0.44, 0.19, 0.27, -0.1],
              [0.17, -0.44, 0.19, 0.27, 0.1],
              [0.48, -0.22, 0.19, 0.26, 0.35],
            ];
            for (const [bx, by, rx, ry, rot] of beans) {
              ctx.save();
              ctx.translate(pPaw.x + bx * pr, pPaw.y + by * pr);
              ctx.rotate(rot);
              ctx.fillStyle = coat.pad;
              ctx.beginPath();
              ctx.ellipse(0, 0, rx * pr, ry * pr, 0, 0, TAU);
              ctx.fill();
              if (mode !== 'flat') {
                ctx.fillStyle = 'rgba(255,255,255,0.28)';
                ctx.beginPath();
                ctx.ellipse(-rx * pr * 0.25, -ry * pr * 0.3, rx * pr * 0.28, ry * pr * 0.22, 0, 0, TAU);
                ctx.fill();
              }
              ctx.restore();
            }
            // Main chunky center metacarpal pad
            ctx.fillStyle = coat.pad;
            ctx.beginPath();
            ctx.ellipse(pPaw.x, pPaw.y + pr * 0.24, pr * 0.44, pr * 0.34, 0, 0, TAU);
            ctx.fill();
            if (mode !== 'flat') {
              ctx.fillStyle = 'rgba(255,255,255,0.22)';
              ctx.beginPath();
              ctx.ellipse(pPaw.x - pr * 0.14, pPaw.y + pr * 0.11, pr * 0.14, pr * 0.08, -0.2, 0, TAU);
              ctx.fill();
            }
            ctx.restore();
          }
        },
      });
    }

    // 4. Head + Snowmei Ears + Unmistakable Mei Mei Face!
    const headBase = T(pose.head);
    const pHead = proj(headBase);
    const hYaw = pose.head.yaw;
    const hPitch = pose.head.pitch;
    const hRoll = pose.head.roll;
    const headPt = (lx, ly, lz) => {
      const rp = rotPt(lx, ly, lz, hYaw, hPitch, hRoll);
      return proj(T({ x: pose.head.x + rp.x, y: pose.head.y + rp.y, z: pose.head.z + rp.z }));
    };

    // Ears
    for (const side of [-1, 1]) {
      const earCfg = side < 0 ? pose.earL : pose.earR;
      const isRound = coat.earStyle === 'round';
      const isFold = coat.earStyle === 'fold';
      const basePos = isRound
        ? headPt(side * 12.6, 11.4 + earCfg.pitch * 2, -0.5)
        : headPt(side * 11.2, 12.2 + earCfg.pitch * 2, -1.0);
      const tipPos = isRound
        ? headPt(side * (16.4 + earCfg.splay * 3), 17.5 + earCfg.pitch * 2, -0.6)
        : isFold
          ? headPt(side * 15.2, 11.2, 4.5)
          : headPt(side * (14.4 + earCfg.splay * 4), 24.5 + earCfg.pitch * 3, -0.8);
      items.push({
        z: basePos.z - 0.1,
        draw() {
          const er = 6.9 * basePos.s;
          ctx.save();
          if (isRound) {
            // Iconic short wide rounded Snowmei ears with smoky charcoal outer rim!
            ctx.translate(lerp(basePos.x, tipPos.x, 0.45), lerp(basePos.y, tipPos.y, 0.45));
            const ang = Math.atan2(tipPos.y - basePos.y, tipPos.x - basePos.x) + Math.PI / 2;
            ctx.rotate(ang);
            drawSphereFill(ctx, 0, 0, er * 1.05, er * 0.96, coat, mode, coat.fur, coat.earOuter);
            // Smoky dark outer rim crescent
            ctx.strokeStyle = coat.earOuter;
            ctx.lineWidth = Math.max(1.2, er * 0.24);
            ctx.beginPath();
            ctx.arc(0, -er * 0.05, er * 0.86, Math.PI * 1.08, Math.PI * 1.92);
            ctx.stroke();
            // Pale dusty pink-grey inner cup
            ctx.fillStyle = coat.earInner;
            ctx.beginPath();
            ctx.ellipse(0, er * 0.08, er * 0.56, er * 0.48, 0, 0, TAU);
            ctx.fill();
          } else if (isFold) {
            ctx.translate(basePos.x, basePos.y);
            ctx.rotate(side * 0.55);
            drawSphereFill(ctx, 0, 0, er * 1.05, er * 0.72, coat, mode, coat.fur, coat.earOuter);
          } else {
            // Classic pointed cat ear
            const earCol = coat.id === 'calico' && side < 0 ? coat.patchA : coat.id === 'calico' ? coat.patchB : coat.earOuter;
            ctx.fillStyle = earCol;
            ctx.beginPath();
            ctx.moveTo(basePos.x - er * 0.7, basePos.y + er * 0.35);
            ctx.quadraticCurveTo(tipPos.x, tipPos.y - er * 0.22, basePos.x + er * 0.78, basePos.y + er * 0.28);
            ctx.closePath();
            ctx.fill();
            // Inner ear
            ctx.fillStyle = coat.earInner;
            ctx.beginPath();
            ctx.moveTo(basePos.x - er * 0.34, basePos.y + er * 0.2);
            ctx.quadraticCurveTo(lerp(basePos.x, tipPos.x, 0.72), lerp(basePos.y, tipPos.y, 0.72), basePos.x + er * 0.4, basePos.y + er * 0.16);
            ctx.closePath();
            ctx.fill();
          }
          ctx.restore();
        },
      });
    }

    // Cranium + puffy cheeks
    items.push({
      z: pHead.z,
      draw() {
        const rx = pose.head.r * (coat.id === 'snowmei' ? 1.12 : 1.05) * pHead.s;
        const ry = pose.head.r * (coat.id === 'snowmei' ? 0.96 : 0.98) * pHead.s;
        drawSphereFill(ctx, pHead.x, pHead.y, rx, ry, coat, mode);
        // Fluffy broad lower cheeks framing Snowmei's face
        const pCheekL = headPt(-9.2, -3.5, 4.5);
        const pCheekR = headPt(9.2, -3.5, 4.5);
        drawSphereFill(ctx, pCheekL.x, pCheekL.y, rx * 0.46, ry * 0.42, coat, mode);
        drawSphereFill(ctx, pCheekR.x, pCheekR.y, rx * 0.46, ry * 0.42, coat, mode);

        // Ragdoll face mask
        if (coat.mask) {
          const pm = headPt(0, 1.5, 11);
          if (pm.z > pHead.z - 2) {
            ctx.save();
            ctx.globalAlpha = 0.85;
            ctx.fillStyle = coat.mask;
            ctx.beginPath();
            ctx.ellipse(pm.x, pm.y, rx * 0.78, ry * 0.62, 0, 0, TAU);
            ctx.fill();
            ctx.restore();
          }
        }
        // Calico ear/crown patch
        if (coat.id === 'calico') {
          const pa = headPt(-8, 6, 8);
          if (pa.z > pHead.z - 4) {
            ctx.fillStyle = coat.patchA;
            ctx.beginPath();
            ctx.ellipse(pa.x, pa.y, rx * 0.45, ry * 0.42, -0.4, 0, TAU);
            ctx.fill();
          }
        }
        // Back-of-head rosette for turnaround viewing!
        const pBack = headPt(0, 1, -15);
        if (coat.rosettes && pBack.z > pHead.z) {
          drawRosette(ctx, pBack.x, pBack.y - ry * 0.15, rx * 0.34, coat.rim, 0.56);
          drawRosette(ctx, pBack.x - rx * 0.3, pBack.y + ry * 0.25, rx * 0.28, coat.rim, 0.48);
        }

        // Front-facing Snowmei features — only draw when facing camera
        const frontVec = headPt(0, 0, 16);
        const facing = frontVec.z - pHead.z;
        if (facing > 1.5) {
          const fa = smooth((facing - 1.5) / 8);
          ctx.save();
          ctx.globalAlpha = fa;

          // Dense delicate Snowmei forehead speckles fanning softly across the crown
          if (coat.speckles) {
            ctx.save();
            ctx.fillStyle = '#53565e';
            ctx.globalAlpha = fa * 0.72;
            const rows = [
              [-4.8, 13.6], [-1.6, 14.2], [1.6, 14.2], [4.8, 13.6],
              [-6.0, 11.4], [-3.0, 12.0], [0, 12.3], [3.0, 12.0], [6.0, 11.4],
              [-4.4, 9.5], [-1.4, 9.9], [1.4, 9.9], [4.4, 9.5],
              [-2.8, 7.6], [0, 7.8], [2.8, 7.6],
            ];
            for (const [fx, fy] of rows) {
              const sp = headPt(fx, fy, 13.8 - Math.abs(fx) * 0.25);
              ctx.beginPath();
              ctx.ellipse(sp.x, sp.y, Math.max(0.55, 0.62 * sp.s), Math.max(0.8, 1.15 * sp.s), fx * 0.04, 0, TAU);
              ctx.fill();
            }
            ctx.restore();
          }

          // Broad soft smoky nose bridge gradient
          if (coat.noseBridge) {
            const pBridge = headPt(0, -1.2, 15.6);
            const g = ctx.createRadialGradient(pBridge.x, pBridge.y, 1, pBridge.x, pBridge.y, 7.2 * pBridge.s);
            g.addColorStop(0, 'rgba(90,94,102,0.34)');
            g.addColorStop(1, 'rgba(90,94,102,0)');
            ctx.fillStyle = g;
            ctx.beginPath();
            ctx.ellipse(pBridge.x, pBridge.y, 4.8 * pBridge.s, 7.0 * pBridge.s, 0, 0, TAU);
            ctx.fill();
          }

          // Cheek stripes flanking eyes
          if (coat.cheekStripes) {
            ctx.fillStyle = coat.id === 'snowmei' ? '#404248' : coat.rim;
            for (const side of [-1, 1]) {
              for (let j = 0; j < 3; j++) {
                const cs = headPt(side * (12.2 + j * 0.35), 1.4 - j * 2.8, 10.2 - j * 0.6);
                ctx.beginPath();
                ctx.ellipse(cs.x, cs.y, 1.9 * cs.s, 0.95 * cs.s, side * (0.18 - j * 0.08), 0, TAU);
                ctx.fill();
              }
            }
          }

          // HUGE wide-open liquid-black/deep-espresso Mei Mei eyes!
          for (const side of [-1, 1]) {
            const ep = headPt(side * 6.9, 1.9, 14.5);
            const er = 4.65 * (coat.eyeSize || 1) * ep.s;
            if (pose.eyes.dizzy > 0.25) {
              // Spinning dizzy spiral eyes
              ctx.save();
              ctx.translate(ep.x, ep.y);
              ctx.rotate(pose.eyes.phase * 1.4 * side);
              ctx.strokeStyle = coat.eyeRing;
              ctx.lineWidth = Math.max(1.4, er * 0.22);
              ctx.beginPath();
              for (let a = 0; a < Math.PI * 3.8; a += 0.2) {
                const rr = (a / (Math.PI * 3.8)) * er * 0.85;
                if (a === 0) ctx.moveTo(Math.cos(a) * rr, Math.sin(a) * rr);
                else ctx.lineTo(Math.cos(a) * rr, Math.sin(a) * rr);
              }
              ctx.stroke();
              ctx.restore();
            } else if (pose.eyes.happy > 0.4) {
              // Happy purr arcs ^ ^
              ctx.save();
              ctx.strokeStyle = coat.eyeRing;
              ctx.lineWidth = Math.max(1.8, er * 0.26);
              ctx.lineCap = 'round';
              ctx.beginPath();
              ctx.arc(ep.x, ep.y + er * 0.2, er * 0.68, Math.PI * 1.15, Math.PI * 1.85);
              ctx.stroke();
              ctx.restore();
            } else if (pose.eyes.open < 0.2) {
              // Sleepy closed line
              ctx.save();
              ctx.strokeStyle = coat.eyeRing;
              ctx.lineWidth = Math.max(1.6, er * 0.22);
              ctx.lineCap = 'round';
              ctx.beginPath();
              ctx.arc(ep.x, ep.y - er * 0.08, er * 0.65, Math.PI * 0.18, Math.PI * 0.82);
              ctx.stroke();
              ctx.restore();
            } else {
              // Wide-open liquid-black / colored figurine eye
              const hScale = clamp(pose.eyes.open, 0.2, 1.0);
              const lx = clamp(pose.eyes.lookX, -1, 1) * er * 0.18;
              const ly = clamp(pose.eyes.lookY, -1, 1) * er * 0.16;
              ctx.save();
              ctx.translate(ep.x, ep.y);
              ctx.scale(1, hScale);
              // Outer dark ring
              ctx.fillStyle = coat.eyeRing;
              ctx.beginPath();
              ctx.ellipse(0, 0, er * 1.04, er * 1.0, 0, 0, TAU);
              ctx.fill();
              // Rich liquid espresso/iris fill
              const eg = ctx.createRadialGradient(lx - er * 0.22, ly - er * 0.25, er * 0.1, 0, 0, er);
              eg.addColorStop(0, coat.eyeInner);
              eg.addColorStop(0.55, coat.eyeOuter);
              eg.addColorStop(1, coat.eyeRing);
              ctx.fillStyle = eg;
              ctx.beginPath();
              ctx.ellipse(0, 0, er * 0.90, er * 0.86, 0, 0, TAU);
              ctx.fill();
              if (coat.pupil) {
                ctx.fillStyle = coat.pupil;
                ctx.beginPath();
                ctx.ellipse(lx, ly, er * 0.56, er * 0.62, 0, 0, TAU);
                ctx.fill();
              }
              // Single crisp bright catchlight (classic Snowmei / Mei Mei soulfulness!)
              ctx.fillStyle = '#ffffff';
              ctx.beginPath();
              ctx.ellipse(lx - er * 0.28, ly - er * 0.28, er * 0.30, er * 0.27, -0.35, 0, TAU);
              ctx.fill();
              // Subtle soft espresso lower reflection
              ctx.fillStyle = 'rgba(130, 92, 74, 0.26)';
              ctx.beginPath();
              ctx.ellipse(lx + er * 0.14, ly + er * 0.44, er * 0.44, er * 0.16, 0, 0, TAU);
              ctx.fill();
              ctx.restore();
            }
          }

          // Wide feline nose + calm deadpan Snowmei mouth
          const np = headPt(0, -4.4, 16.5);
          const nr = 3.2 * np.s;
          ctx.fillStyle = coat.nose;
          ctx.beginPath();
          ctx.moveTo(np.x - nr * 1.05, np.y - nr * 0.38);
          ctx.quadraticCurveTo(np.x, np.y - nr * 0.88, np.x + nr * 1.05, np.y - nr * 0.38);
          ctx.quadraticCurveTo(np.x + nr * 0.65, np.y + nr * 0.52, np.x, np.y + nr * 0.72);
          ctx.quadraticCurveTo(np.x - nr * 0.65, np.y + nr * 0.52, np.x - nr * 1.05, np.y - nr * 0.38);
          ctx.fill();

          const mp = headPt(0, -7.2, 16.0);
          if (pose.mouth.open > 0.12) {
            // Little open meow mouth
            ctx.fillStyle = coat.tongue;
            ctx.strokeStyle = coat.mouth;
            ctx.lineWidth = Math.max(1.2, 1.0 * mp.s);
            ctx.beginPath();
            ctx.ellipse(mp.x, mp.y + 0.8 * mp.s, 2.8 * mp.s, (1.5 + pose.mouth.open * 2.8) * mp.s, 0, 0, TAU);
            ctx.fill();
            ctx.stroke();
          } else {
            // Deadpan little cat mouth (ω / soft feline curve)
            ctx.strokeStyle = coat.mouth;
            ctx.lineWidth = Math.max(1.2, 1.15 * mp.s);
            ctx.lineCap = 'round';
            ctx.lineJoin = 'round';
            ctx.beginPath();
            ctx.moveTo(np.x, np.y + nr * 0.65);
            ctx.lineTo(mp.x, mp.y - 0.1 * mp.s);
            ctx.moveTo(mp.x - 3.3 * mp.s, mp.y + 0.7 * mp.s);
            ctx.quadraticCurveTo(mp.x - 1.5 * mp.s, mp.y + 2.0 * mp.s, mp.x, mp.y - 0.1 * mp.s);
            ctx.quadraticCurveTo(mp.x + 1.5 * mp.s, mp.y + 2.0 * mp.s, mp.x + 3.3 * mp.s, mp.y + 0.7 * mp.s);
            ctx.stroke();
          }
          ctx.restore();
        }
      },
    });

    items.sort((a, b) => a.z - b.z);
    for (const it of items) it.draw();

    // Bone/skeleton overlay for #sheet Mechanism view
    if (showBones) {
      drawSkeletonOverlay(ctx, pose, tailWorld, proj, T);
    }
  }

  function drawSkeletonOverlay(ctx, pose, tailWorld, proj, T) {
    const pPel = proj(T(pose.pelvis));
    const pCh = proj(T(pose.chest));
    const pHd = proj(T(pose.head));
    const s = pHd.s;
    const bone = (a, b, col) => {
      ctx.strokeStyle = col;
      ctx.lineWidth = Math.max(1.5, 1.8 * s);
      ctx.beginPath();
      ctx.moveTo(a.x, a.y);
      ctx.lineTo(b.x, b.y);
      ctx.stroke();
    };
    const joint = (p, col, r) => {
      ctx.fillStyle = col;
      ctx.strokeStyle = '#ffffff';
      ctx.lineWidth = Math.max(1, 0.9 * s);
      ctx.beginPath();
      ctx.arc(p.x, p.y, Math.max(2.5, r * s), 0, TAU);
      ctx.fill();
      ctx.stroke();
    };

    ctx.save();
    ctx.lineCap = 'round';
    // Spine
    bone(pPel, pCh, '#e0533c');
    bone(pCh, pHd, '#e0533c');
    // Tail spline
    for (let i = 0; i < tailWorld.length - 1; i++) {
      bone(tailWorld[i], tailWorld[i + 1], '#4c7be8');
    }
    // Limbs
    const legs = [
      [pose.chest, pose.legFL, -7.5, '#2b9e6c'],
      [pose.chest, pose.legFR, 7.5, '#2b9e6c'],
      [pose.pelvis, pose.legBL, -9, '#b8761c'],
      [pose.pelvis, pose.legBR, 9, '#b8761c'],
    ];
    for (const [base, leg, ox, col] of legs) {
      const sh = proj(T({ x: base.x + ox, y: base.y - 2, z: base.z }));
      const pw = proj(T(leg));
      const kn = { x: lerp(sh.x, pw.x, 0.5) + (leg.lift || 0) * 2 * s, y: lerp(sh.y, pw.y, 0.5) - (leg.lift || 0) * 3 * s };
      bone(sh, kn, col);
      bone(kn, pw, col);
      joint(sh, col, 2.5);
      joint(kn, col, 2.1);
      joint(pw, leg.showPad > 0.35 ? '#18181b' : col, 2.7);
    }
    // Ears
    const eL = proj(T({ x: pose.head.x - 13, y: pose.head.y + 15, z: pose.head.z }));
    const eR = proj(T({ x: pose.head.x + 13, y: pose.head.y + 15, z: pose.head.z }));
    bone(pHd, eL, '#9354d6');
    bone(pHd, eR, '#9354d6');
    joint(eL, '#9354d6', 2.2);
    joint(eR, '#9354d6', 2.2);
    // Spine joints
    joint(pPel, '#e0533c', 3.2);
    joint(pCh, '#e0533c', 3.2);
    joint(pHd, '#e0533c', 3.5);
    // Tail joints
    for (let i = 0; i < tailWorld.length; i += 2) {
      joint(tailWorld[i], '#4c7be8', 2.0);
    }
    ctx.restore();
  }

  function drawFX(ctx, pose, coat, cx, cy, scale) {
    if (pose.fx.zzz > 0.1) {
      ctx.save();
      ctx.font = `700 ${Math.round(13 * scale)}px Figtree, system-ui, sans-serif`;
      ctx.fillStyle = '#4c5260';
      for (let i = 0; i < 3; i++) {
        const u = (pose.fx.phase + i * 0.33) % 1;
        ctx.globalAlpha = Math.sin(u * Math.PI) * 0.85;
        ctx.fillText(
          i === 1 ? 'Z' : 'z',
          cx + (18 + u * 20) * scale,
          cy - (42 + u * 34) * scale
        );
      }
      ctx.restore();
    }
    if (pose.fx.hearts > 0.1) {
      ctx.save();
      for (let i = 0; i < 3; i++) {
        const u = (pose.fx.phase + i * 0.28) % 1;
        const hx = cx + (Math.sin(u * TAU + i) * 24) * scale;
        const hy = cy - (56 + u * 36) * scale;
        const hs = (5 + (i % 2) * 2) * scale;
        ctx.globalAlpha = Math.sin(u * Math.PI) * 0.9;
        ctx.fillStyle = i === 1 ? '#eb6c7a' : '#f295a0';
        ctx.beginPath();
        ctx.moveTo(hx, hy + hs * 0.45);
        ctx.bezierCurveTo(hx - hs, hy - hs * 0.4, hx - hs * 0.4, hy - hs, hx, hy - hs * 0.35);
        ctx.bezierCurveTo(hx + hs * 0.4, hy - hs, hx + hs, hy - hs * 0.4, hx, hy + hs * 0.45);
        ctx.fill();
      }
      ctx.restore();
    }
    if (pose.fx.meow > 0.1) {
      ctx.save();
      ctx.strokeStyle = coat.accent || '#7ea2bf';
      ctx.lineWidth = Math.max(1.5, 2 * scale);
      ctx.globalAlpha = pose.fx.meow * 0.85;
      const r = (14 + pose.fx.phase * 22) * scale;
      ctx.beginPath();
      ctx.arc(cx + 18 * scale, cy - 66 * scale, r, -0.7, 0.7);
      ctx.stroke();
      ctx.restore();
    }
    if (pose.spinner.alpha > 0.05) {
      ctx.save();
      ctx.translate(cx, cy - 42 * scale);
      ctx.globalAlpha = pose.spinner.alpha;
      const r = 46 * scale;
      ctx.strokeStyle = coat.spin ? coat.spin[1] : '#7e8694';
      ctx.lineWidth = Math.max(2, 3.2 * scale);
      ctx.globalAlpha = 0.25 * pose.spinner.alpha;
      ctx.beginPath();
      ctx.arc(0, 0, r, 0, TAU);
      ctx.stroke();
      ctx.globalAlpha = pose.spinner.alpha;
      ctx.strokeStyle = coat.spin ? coat.spin[0] : '#18181b';
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.arc(0, 0, r, pose.spinner.phase, pose.spinner.phase + Math.PI * 0.72);
      ctx.stroke();
      ctx.restore();
    }
  }

  /**
   * Main public renderer: draws a posed Snowmei (or companion coat) at (cx, cy)
   * with optional sticker outline, shadow disc, and bone skeleton overlay.
   */
  function drawCat(ctx, opts) {
    const {
      cx,
      cy,
      scale = 1,
      yaw = 0,
      camPitch = 0.22,
      pose,
      coatId = 'snowmei',
      mode = 'lit', // 'lit' | 'flat'
      sticker = true,
      shadow = true,
      showBones = false,
      disc = false,
    } = opts;

    const coat = COAT_BY_ID[coatId] || COATS[0];

    // 1. Studio shadow / figurine pedestal disc (matches catcursor.space image.png!)
    if (shadow) {
      ctx.save();
      const sScale = pose.shadow.scale || 1;
      const sAlpha = (pose.shadow.alpha ?? 1) * (disc ? 0.95 : 0.22);
      if (disc) {
        ctx.fillStyle = `rgba(202, 204, 208, ${sAlpha})`;
        ctx.beginPath();
        ctx.ellipse(cx, cy + 4 * scale, 52 * scale * sScale, 20 * scale * sScale, 0, 0, TAU);
        ctx.fill();
      } else {
        const g = ctx.createRadialGradient(cx, cy + 4 * scale, 2, cx, cy + 4 * scale, 34 * scale * sScale);
        g.addColorStop(0, `rgba(18, 20, 24, ${sAlpha})`);
        g.addColorStop(1, 'rgba(18, 20, 24, 0)');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.ellipse(cx, cy + 4 * scale, 36 * scale * sScale, 14 * scale * sScale, 0, 0, TAU);
        ctx.fill();
      }
      ctx.restore();
    }

    // 2. Render cat to offscreen buffer for crisp die-cut sticker outline
    const pad = Math.ceil(92 * scale);
    const bw = Math.max(64, pad * 2);
    const bh = Math.max(64, Math.ceil(pad * 2.15));
    const ocx = bw * 0.5;
    const ocy = bh * 0.72;
    const proj = makeProjector(ocx, ocy, scale, yaw, camPitch);

    if (sticker) {
      ensureBuf(bw, bh);
      _bctx.clearRect(0, 0, bw, bh);
      renderCoreCat(_bctx, pose, coat, proj, mode, false);

      // Build white sticker silhouette from rendered alpha
      const thick = Math.max(2.2, Math.min(6, 3.6 * scale));
      _sbctx.clearRect(0, 0, bw, bh);
      _sbctx.globalCompositeOperation = 'source-over';
      const steps = 12;
      for (let i = 0; i < steps; i++) {
        const a = (i / steps) * TAU;
        _sbctx.drawImage(_buf, Math.cos(a) * thick, Math.sin(a) * thick);
      }
      _sbctx.globalCompositeOperation = 'source-in';
      _sbctx.fillStyle = coat.sticker || '#fafaf7';
      _sbctx.fillRect(0, 0, bw, bh);
      _sbctx.globalCompositeOperation = 'source-over';

      ctx.save();
      ctx.shadowColor = 'rgba(0,0,0,0.16)';
      ctx.shadowBlur = Math.max(3, 6 * scale);
      ctx.shadowOffsetY = Math.max(1, 2.5 * scale);
      ctx.drawImage(_sbuf, cx - ocx, cy - ocy);
      ctx.restore();

      ctx.drawImage(_buf, cx - ocx, cy - ocy);

      if (showBones) {
        const directProj = makeProjector(cx, cy, scale, yaw, camPitch);
        const tailPts = computeTailPoints(pose, coat).map((pt) => {
          const wp = applyRootTransform(pt, pose);
          return { ...directProj(wp), r: pt.r, f: pt.f, wp };
        });
        drawSkeletonOverlay(ctx, pose, tailPts, directProj, (pt) => applyRootTransform(pt, pose));
      }
    } else {
      const directProj = makeProjector(cx, cy, scale, yaw, camPitch);
      renderCoreCat(ctx, pose, coat, directProj, mode, showBones);
    }

    drawFX(ctx, pose, coat, cx, cy, scale);
  }

  global.SnowmeiRig = {
    COATS,
    COAT_BY_ID,
    CLIPS,
    CLIP_ORDER,
    makePose,
    drawCat,
  };
})(window);
