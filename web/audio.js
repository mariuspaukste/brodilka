// Brodilka's sounds, made on the spot with the Web Audio API: noise and
// oscillators shaped by filters and envelopes, so there are no sound files.
// The game says what was heard and where (src/game/sfx.rs); this plays it,
// quieter and panned with distance, and keeps the ambience going: wind,
// rain and thunder, running water, crickets by night, birds in the woods by
// day, and the low hum of the Ethereal Void.
'use strict';
const Sound = (() => {
  const KEY = 'brodilka.sound';
  // (storage can be refused: private windows, sandboxed frames)
  const store = {
    get: () => { try { return localStorage.getItem(KEY); } catch (_) { return null; } },
    set: (v) => { try { localStorage.setItem(KEY, v); } catch (_) { /* kept for this visit */ } },
  };
  let on = store.get() !== 'off';
  let ctx = null, master = null, sfxBus = null, ambBus = null, noiseBuf = null;
  let amb = null, ambState = null, nextCricket = 0, nextBird = 0, nextThunder = 0, nextDrip = 0;

  function start() {
    if (!on) return;
    if (ctx) { if (ctx.state === 'suspended') ctx.resume(); return; }
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return;
    ctx = new AC();
    const comp = ctx.createDynamicsCompressor();
    comp.threshold.value = -14; comp.ratio.value = 4;
    comp.connect(ctx.destination);
    master = ctx.createGain(); master.gain.value = 0.85; master.connect(comp);
    sfxBus = ctx.createGain(); sfxBus.gain.value = 1; sfxBus.connect(master);
    ambBus = ctx.createGain(); ambBus.gain.value = 0.7; ambBus.connect(master);
    // two seconds of white noise, looped or cut as each sound needs
    noiseBuf = ctx.createBuffer(1, ctx.sampleRate * 2, ctx.sampleRate);
    const d = noiseBuf.getChannelData(0);
    for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    buildAmbience();
  }

  // ---- building blocks
  function out(vol, pan) {
    const g = ctx.createGain();
    g.gain.value = vol;
    if (ctx.createStereoPanner) {
      const p = ctx.createStereoPanner();
      p.pan.value = Math.max(-1, Math.min(1, pan));
      g.connect(p); p.connect(sfxBus);
    } else g.connect(sfxBus);
    return g;
  }
  // an envelope on a fresh gain: up in `a`, down over `d` seconds
  function env(dest, t0, a, d, peak = 1) {
    const g = ctx.createGain();
    g.gain.setValueAtTime(0.0001, t0);
    g.gain.linearRampToValueAtTime(peak, t0 + a);
    g.gain.exponentialRampToValueAtTime(0.0001, t0 + a + d);
    g.connect(dest);
    return g;
  }
  function noise(dest, t0, dur, type, f0, f1, q = 1, a = 0.005, peak = 1) {
    const s = ctx.createBufferSource();
    s.buffer = noiseBuf;
    s.loop = true;
    const f = ctx.createBiquadFilter();
    f.type = type; f.Q.value = q;
    f.frequency.setValueAtTime(f0, t0);
    if (f1 !== f0) f.frequency.exponentialRampToValueAtTime(f1, t0 + dur);
    s.connect(f); f.connect(env(dest, t0, a, dur, peak));
    s.start(t0, Math.random() * 1.5); s.stop(t0 + a + dur + 0.05);
  }
  function tone(dest, t0, dur, type, f0, f1, a = 0.005, peak = 1) {
    const o = ctx.createOscillator();
    o.type = type;
    o.frequency.setValueAtTime(f0, t0);
    if (f1 !== f0) o.frequency.exponentialRampToValueAtTime(f1, t0 + dur);
    o.connect(env(dest, t0, a, dur, peak));
    o.start(t0); o.stop(t0 + a + dur + 0.05);
    return o;
  }
  const rnd = (a, b) => a + Math.random() * (b - a);

  // ---- the sounds, by the game's numbers (src/game/sfx.rs)
  const SFX = [
    /* swing */ (o, t) => noise(o, t, 0.16, 'bandpass', rnd(1600, 2200), 450, 1.2, 0.03, 0.35),
    /* hit */ (o, t) => { tone(o, t, 0.16, 'sine', 150, 48, 0.003, 0.9); noise(o, t, 0.07, 'lowpass', 900, 300, 1, 0.002, 0.6); },
    /* clang */ (o, t) => { for (const [f, v] of [[620, 0.35], [1185, 0.25], [1730, 0.18], [2410, 0.1]]) tone(o, t, 0.45, 'triangle', f * rnd(0.98, 1.02), f, 0.002, v); noise(o, t, 0.04, 'highpass', 3000, 3000, 1, 0.001, 0.4); },
    /* die */ (o, t) => { tone(o, t, 0.55, 'sawtooth', rnd(160, 200), 55, 0.02, 0.18); noise(o, t, 0.6, 'lowpass', 500, 120, 1, 0.01, 0.5); },
    /* hurt */ (o, t) => { tone(o, t, 0.16, 'sine', 210, 95, 0.003, 0.8); noise(o, t, 0.09, 'bandpass', 700, 300, 2, 0.003, 0.4); },
    /* spell */ (o, t) => { for (let k = 0; k < 6; k++) tone(o, t + k * 0.05, 0.5, 'sine', rnd(700, 1400), rnd(1600, 2600), 0.04, 0.12); noise(o, t, 0.6, 'bandpass', 900, 4000, 3, 0.1, 0.15); },
    /* heal */ (o, t) => { [523, 659, 784, 1047].forEach((f, k) => tone(o, t + k * 0.08, 0.5, 'sine', f, f, 0.01, 0.22)); },
    /* coin */ (o, t) => { tone(o, t, 0.12, 'triangle', 1900, 1900, 0.001, 0.3); tone(o, t + 0.07, 0.2, 'triangle', 2530, 2530, 0.001, 0.3); },
    /* door */ (o, t) => { tone(o, t, 0.35, 'sawtooth', 85, 140, 0.05, 0.08); noise(o, t + 0.3, 0.12, 'lowpass', 400, 150, 1, 0.003, 0.5); },
    /* chop */ (o, t) => { noise(o, t, 0.06, 'bandpass', 1100, 700, 2, 0.001, 0.7); tone(o, t, 0.12, 'sine', 220, 90, 0.001, 0.6); },
    /* mine */ (o, t) => { tone(o, t, 0.18, 'triangle', rnd(2000, 2300), 2000, 0.001, 0.35); tone(o, t, 0.12, 'triangle', 3150, 3100, 0.001, 0.2); noise(o, t, 0.05, 'highpass', 2500, 2500, 1, 0.001, 0.5); },
    /* splash */ (o, t) => noise(o, t, 0.45, 'lowpass', 2200, 260, 0.8, 0.01, 0.6),
    /* gate */ (o, t) => { noise(o, t, 0.6, 'bandpass', 250, 2200, 4, 0.3, 0.5); noise(o, t + 0.6, 0.6, 'bandpass', 2200, 250, 4, 0.01, 0.4); tone(o, t, 1.2, 'sine', 220, 440, 0.3, 0.12); tone(o, t, 1.2, 'sine', 331, 662, 0.3, 0.08); },
    /* gain */ (o, t) => tone(o, t, 0.25, 'sine', 1320, 1320, 0.01, 0.1),
    /* zap */ (o, t) => { noise(o, t, 0.25, 'highpass', 4000, 1500, 0.7, 0.001, 0.9); thunder(o, t + 0.05, 0.8); },
    /* death */ (o, t) => { for (const [f, v] of [[98, 0.5], [196, 0.3], [294, 0.15], [415, 0.08]]) tone(o, t, 3.0, 'sine', f, f * 0.99, 0.01, v); },
    /* kick */ (o, t) => { tone(o, t, 0.14, 'sine', 120, 40, 0.002, 0.9); noise(o, t, 0.05, 'lowpass', 600, 200, 1, 0.001, 0.5); },
    /* groan */ (o, t) => { const f = ctx.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = 380; f.connect(o); tone(f, t, 1.3, 'sawtooth', rnd(70, 85), 52, 0.25, 0.5); tone(f, t, 1.3, 'sawtooth', rnd(88, 95), 60, 0.3, 0.3); },
    /* creak */ (o, t) => { const f = ctx.createBiquadFilter(); f.type = 'bandpass'; f.frequency.value = 650; f.Q.value = 6; f.connect(o); tone(f, t, 0.5, 'sawtooth', 55, 110, 0.05, 0.9); tone(f, t + 0.5, 0.6, 'sawtooth', 110, 70, 0.02, 0.9); },
    /* bell */ (o, t) => { for (const [f, v] of [[660, 0.3], [1320, 0.15], [1985, 0.1], [2640, 0.05]]) tone(o, t, 2.2, 'sine', f, f, 0.005, v); },
    /* click */ (o, t) => noise(o, t, 0.03, 'highpass', 3000, 3000, 1, 0.001, 0.5),
    /* gulp */ (o, t) => { tone(o, t, 0.08, 'sine', 300, 520, 0.005, 0.5); tone(o, t + 0.13, 0.08, 'sine', 280, 500, 0.005, 0.5); },
    // footfalls: grass, stone, sand, snow, wood, and hooves
    /* grass */ (o, t) => noise(o, t, rnd(0.05, 0.08), 'lowpass', rnd(800, 1100), 350, 0.7, 0.008, 0.22),
    /* stone */ (o, t) => { noise(o, t, 0.035, 'bandpass', rnd(2200, 2800), 1800, 1.5, 0.002, 0.25); tone(o, t, 0.04, 'sine', 190, 120, 0.001, 0.12); },
    /* sand */ (o, t) => noise(o, t, rnd(0.07, 0.1), 'bandpass', rnd(3200, 4200), 2500, 0.8, 0.01, 0.16),
    /* snow */ (o, t) => { noise(o, t, 0.11, 'lowpass', 1500, 600, 1, 0.02, 0.22); noise(o, t + 0.03, 0.06, 'bandpass', 3000, 2600, 2, 0.005, 0.08); },
    /* wood */ (o, t) => { tone(o, t, 0.07, 'sine', rnd(150, 175), 105, 0.002, 0.3); noise(o, t, 0.05, 'bandpass', 650, 500, 1.5, 0.002, 0.2); },
    /* hoof */ (o, t) => { for (const dt of [0, 0.085]) { tone(o, t + dt, 0.05, 'triangle', rnd(480, 560), 280, 0.001, 0.3); noise(o, t + dt, 0.03, 'bandpass', 1800, 1200, 1.5, 0.001, 0.25); } },
    // a creature's cry as it turns on the player
    /* growl */ (o, t) => { const f = lp(o, 520); const g = trem(f, t, 1.0, 23); tone(g, t, 0.9, 'sawtooth', rnd(85, 100), 68, 0.08, 0.7); },
    /* rattle */ (o, t) => { for (let k = 0; k < 14; k++) noise(o, t + k * rnd(0.025, 0.04), 0.02, 'bandpass', rnd(2400, 3400), 2400, 3, 0.001, 0.5); },
    /* moan */ (o, t) => { const f = lp(o, 750); const v = vib(t, 1.5, 5, 9); const osc = tone(f, t, 1.5, 'sawtooth', rnd(200, 240), 150, 0.35, 0.5); v.connect(osc.frequency); },
    /* shout */ (o, t) => { const f = ctx.createBiquadFilter(); f.type = 'bandpass'; f.frequency.value = 850; f.Q.value = 2.5; f.connect(o); tone(f, t, 0.35, 'sawtooth', rnd(170, 200), 140, 0.03, 0.9); tone(f, t + 0.42, 0.3, 'sawtooth', rnd(180, 210), 130, 0.03, 0.7); },
    /* hiss */ (o, t) => noise(o, t, 0.9, 'highpass', 4200, 5200, 0.8, 0.12, 0.35),
    /* roar */ (o, t) => { const f = lp(o, 650); tone(f, t, 1.6, 'sawtooth', 75, 42, 0.12, 0.9); tone(f, t, 1.6, 'sawtooth', 112, 64, 0.15, 0.5); noise(o, t, 1.5, 'lowpass', 700, 200, 0.7, 0.15, 0.5); },
    /* shriek */ (o, t) => { tone(o, t, 0.12, 'sine', 2400, 3900, 0.005, 0.25); tone(o, t + 0.12, 0.18, 'sine', 3900, 1900, 0.005, 0.2); },
    /* bow */ (o, t) => { tone(o, t, 0.18, 'triangle', 190, 150, 0.002, 0.5); noise(o, t, 0.22, 'bandpass', 1800, 600, 2, 0.004, 0.35); },
    // a little tune on the lute: plucked notes of a minor pentatonic
    /* lute */ (o, t) => {
      const scale = [220, 261.6, 293.7, 329.6, 392, 440, 523.3];
      let k = Math.floor(rnd(1, 4));
      for (let n = 0; n < 9; n++) {
        k = Math.max(0, Math.min(scale.length - 1, k + Math.floor(rnd(-2, 3))));
        const f = scale[k], at = t + n * 0.3 + rnd(0, 0.03);
        const p = lp(o, 2600);
        tone(p, at, 0.7, 'triangle', f, f, 0.003, 0.32);
        tone(p, at, 0.35, 'sawtooth', f * 2, f * 2, 0.002, 0.06);
        if (n % 3 === 0) tone(p, at, 0.9, 'triangle', f / 2, f / 2, 0.004, 0.18);
      }
    },
    // a beat on the drum: deep thumps and a lighter rap between
    /* drum */ (o, t) => {
      for (let n = 0; n < 8; n++) {
        const at = t + n * 0.33;
        if (n % 2 === 0) { tone(o, at, 0.35, 'sine', 110, 52, 0.002, 0.9); noise(o, at, 0.08, 'lowpass', 400, 150, 1, 0.001, 0.3); }
        else noise(o, at, 0.07, 'bandpass', 900, 600, 2, 0.001, 0.4);
      }
    },
    // a steam whistle: a chord blown through a reed, then the chuffs of
    // the engine getting under way
    /* whistle */ (o, t) => {
      const f = ctx.createBiquadFilter(); f.type = 'bandpass'; f.frequency.value = 900; f.Q.value = 1.5; f.connect(o);
      for (const [fr, v] of [[440, 0.3], [554, 0.25], [659, 0.2]]) tone(f, t, 1.3, 'sawtooth', fr * 0.97, fr, 0.08, v);
      noise(o, t, 1.3, 'bandpass', 2400, 2400, 3, 0.08, 0.12);
      for (let n = 0; n < 6; n++) noise(o, t + 1.5 + n * (0.42 - n * 0.03), 0.16, 'lowpass', 900, 250, 1, 0.005, 0.5);
    },
    // an elephant's trumpet: a brassy blare down the trunk, rising and
    // wavering, with the rasp of its breath through it
    /* trumpet */ (o, t) => {
      const f = ctx.createBiquadFilter(); f.type = 'bandpass'; f.frequency.value = 1100; f.Q.value = 1.2; f.connect(o);
      const v = vib(t, 1.3, 7, 16);
      const b = rnd(360, 440);
      for (const [m, g] of [[1, 0.5], [1.5, 0.22], [2, 0.16]]) {
        const osc = tone(f, t, 1.1, 'sawtooth', b * m * 0.78, b * m * 1.12, 0.07, g);
        v.connect(osc.frequency);
      }
      noise(o, t, 1.0, 'bandpass', 1700, 2600, 2, 0.06, 0.16);
    },
    // an elephant's tread: a deep, soft thud through the ground
    /* stomp */ (o, t) => { tone(o, t, 0.3, 'sine', rnd(62, 72), 38, 0.01, 0.75); noise(o, t, 0.18, 'lowpass', 320, 110, 1, 0.01, 0.35); },
    // black powder (src/game/blast.rs): the blast, a deep thump and a
    // tearing crack rolling away into rumble, debris pattering down after
    /* boom */ (o, t) => {
      tone(o, t, 0.9, 'sine', 70, 28, 0.004, 1.0);
      noise(o, t, 0.25, 'lowpass', 5000, 900, 0.7, 0.001, 0.9);
      noise(o, t, 1.8, 'lowpass', 900, 60, 0.7, 0.01, 0.9);
      for (let k = 0; k < 6; k++) noise(o, t + rnd(0.02, 0.25), 0.04, 'highpass', 2500, 2500, 1, 0.001, 0.25);
      thunder(o, t + 0.15, 0.55);
      for (let k = 0; k < 10; k++) noise(o, t + rnd(0.7, 1.9), 0.03, 'bandpass', rnd(900, 2400), 900, 2, 0.001, 0.12);
    },
    /* glass */ (o, t) => {
      noise(o, t, 0.12, 'highpass', 4500, 3000, 0.7, 0.001, 0.5);
      for (let k = 0; k < 7; k++) tone(o, t + rnd(0, 0.09), rnd(0.06, 0.2), 'triangle', rnd(2600, 5600), rnd(2400, 5000), 0.001, 0.12);
    },
    /* thud */ (o, t) => { tone(o, t, 0.2, 'sine', rnd(95, 125), 52, 0.002, 0.7); tone(o, t, 0.12, 'triangle', rnd(190, 230), 140, 0.002, 0.2); noise(o, t, 0.08, 'bandpass', 500, 250, 1.5, 0.002, 0.35); },
    /* rubble */ (o, t) => {
      tone(o, t, 0.35, 'sine', 85, 40, 0.005, 0.5);
      for (let k = 0; k < 9; k++) noise(o, t + k * rnd(0.02, 0.06), rnd(0.04, 0.08), 'bandpass', rnd(500, 1600), 400, 1.5, 0.001, 0.4);
    },
    /* fuse */ (o, t) => {
      noise(o, t, 0.55, 'highpass', 3200, 5200, 0.8, 0.02, 0.22);
      for (let k = 0; k < 5; k++) noise(o, t + rnd(0, 0.5), 0.015, 'highpass', 5000, 5000, 1, 0.001, 0.3);
    },
    // hail: a rattle of ice on the ground and the roofs
    /* hail */ (o, t) => {
      for (let k = 0; k < 16; k++) noise(o, t + rnd(0, 0.5), 0.012, 'bandpass', rnd(2500, 6000), 3000, 2, 0.001, rnd(0.15, 0.35));
      noise(o, t, 0.5, 'highpass', 3000, 3000, 0.7, 0.05, 0.08);
    },
    // a tornado: a freight-train roar, rising and falling, with the howl of
    // the wind over it
    /* wind */ (o, t) => {
      const g = trem(o, t, 1.9, rnd(3, 5));
      noise(g, t, 1.9, 'lowpass', 260, 180, 0.8, 0.3, 0.9);
      noise(o, t, 1.9, 'bandpass', rnd(500, 700), rnd(800, 1100), 3, 0.4, 0.25);
      tone(o, t, 1.9, 'sawtooth', 38, 34, 0.3, 0.12);
    },
    // an earthquake: a deep grinding rumble, cracking now and then
    /* quake */ (o, t) => {
      noise(o, t, 1.6, 'lowpass', 120, 70, 0.7, 0.2, 1.0);
      tone(o, t, 1.6, 'sine', rnd(28, 34), 24, 0.25, 0.6);
      for (let k = 0; k < 3; k++) noise(o, t + rnd(0.1, 1.3), 0.08, 'bandpass', rnd(300, 700), 200, 2, 0.002, 0.4);
    },
    // a steam carriage (src/game/carriage.rs): one beat of its engine, a
    // short puff of exhaust up the chimney, and a clank of the rods
    /* chuff */ (o, t) => {
      noise(o, t, 0.13, 'lowpass', rnd(700, 900), 220, 1, 0.004, 0.32);
      noise(o, t, 0.05, 'bandpass', 2600, 1800, 2, 0.002, 0.05);
      tone(o, t, 0.05, 'triangle', rnd(150, 170), 120, 0.002, 0.06);
    },
    // and its whistle: two short shrill toots
    /* toot */ (o, t) => {
      const f = ctx.createBiquadFilter(); f.type = 'bandpass'; f.frequency.value = 1500; f.Q.value = 2; f.connect(o);
      for (const at of [0, 0.32]) {
        for (const [fr, v] of [[784, 0.26], [988, 0.2]]) tone(f, t + at, 0.24, 'sawtooth', fr * 0.98, fr, 0.03, v);
        noise(o, t + at, 0.24, 'bandpass', 3000, 3000, 3, 0.03, 0.08);
      }
    },
    // the Night of Lamps (src/game/feast.rs): a rocket whistling up, its
    // shell breaking a long way overhead, and the sparks crackling
    /* rocket */ (o, t) => { tone(o, t, 0.9, 'sine', rnd(700, 900), rnd(2100, 2600), 0.05, 0.07); noise(o, t, 0.9, 'highpass', 2600, 4600, 0.8, 0.03, 0.12); },
    /* burst */ (o, t) => { tone(o, t, 0.5, 'sine', rnd(88, 110), 38, 0.003, 0.6); noise(o, t, 0.16, 'lowpass', 3200, 500, 0.7, 0.001, 0.4); noise(o, t + 0.12, 1.1, 'lowpass', 420, 90, 0.7, 0.05, 0.3); },
    /* crackle */ (o, t) => { for (let k = 0; k < 26; k++) noise(o, t + rnd(0.15, 1.5), 0.012, 'bandpass', rnd(2600, 6500), 4000, 2, 0.001, rnd(0.08, 0.28)); },
  ];
  function lp(dest, f) { const n = ctx.createBiquadFilter(); n.type = 'lowpass'; n.frequency.value = f; n.connect(dest); return n; }
  // tremolo: a gain swayed by a fast oscillator
  function trem(dest, t, dur, rate) {
    const g = ctx.createGain(); g.gain.value = 0.6; g.connect(dest);
    const o = ctx.createOscillator(); o.frequency.value = rate;
    const d = ctx.createGain(); d.gain.value = 0.4; o.connect(d); d.connect(g.gain);
    o.start(t); o.stop(t + dur + 0.1);
    return g;
  }
  // vibrato: an oscillator to connect to a frequency, depth in Hz
  function vib(t, dur, rate, depth) {
    const o = ctx.createOscillator(); o.frequency.value = rate;
    const d = ctx.createGain(); d.gain.value = depth; o.connect(d);
    o.start(t); o.stop(t + dur + 0.1);
    return d;
  }
  function thunder(o, t, v) {
    noise(o, t, rnd(1.5, 3), 'lowpass', 220, 50, 0.7, 0.04, v);
    noise(o, t + rnd(0.1, 0.4), rnd(1, 2), 'lowpass', 140, 40, 0.7, 0.2, v * 0.8);
  }

  // what the game queued this frame: "kind,dx,dy;..."
  function play(list) {
    if (!ctx || !on || !list) return;
    try { playList(list); } catch (e) { console.warn('sound', e); }
  }
  function playList(list) {
    const t = ctx.currentTime + 0.01;
    for (const s of list.split(';')) {
      const [k, dx, dy] = s.split(',').map(Number);
      const f = SFX[k];
      if (!f) continue;
      const d = Math.hypot(dx, dy);
      // the screen runs along x - y, so that is left and right
      f(out(1 / (1 + d * 0.22), (dx - dy) / 12), t);
    }
  }

  // ---- the ambience: beds that are always running, brought up and down
  function bed(type, freq, q) {
    const s = ctx.createBufferSource();
    s.buffer = noiseBuf; s.loop = true;
    const f = ctx.createBiquadFilter();
    f.type = type; f.frequency.value = freq; f.Q.value = q;
    const g = ctx.createGain(); g.gain.value = 0;
    s.connect(f); f.connect(g); g.connect(ambBus);
    s.start();
    return { f, g };
  }
  function buildAmbience() {
    amb = {
      wind: bed('lowpass', 380, 0.8),
      rain: bed('highpass', 1300, 0.5),
      water: bed('bandpass', 650, 0.6),
    };
    // the Void's hum: low, slow-beating sines
    const hum = ctx.createGain(); hum.gain.value = 0; hum.connect(ambBus);
    for (const f of [55, 55.6, 110.3, 165.2]) {
      const o = ctx.createOscillator(); o.type = 'sine'; o.frequency.value = f;
      const g = ctx.createGain(); g.gain.value = f < 100 ? 0.5 : 0.15;
      o.connect(g); g.connect(hum); o.start();
    }
    amb.hum = { g: hum };
  }
  const level = (b, v) => b.g.gain.setTargetAtTime(v, ctx.currentTime, 0.8);

  // the game's ambience every half second or so (src/game/sfx.rs)
  function setAmbience(a) {
    ambState = a;
    Music.set(a);
    if (!ctx || !amb) return;
    const outside = a.in ? 0.3 : 1;
    const voidy = a.realm === 3 || a.realm === 4;
    const rain = a.w === 1 ? a.wk : a.w === 2 ? a.wk * 1.4 : 0;
    let wind = voidy ? 0 : 0.05 + (a.w === 2 ? 0.25 * a.wk : 0) + (a.w === 4 ? 0.14 * a.wk : 0) + (a.realm === 2 ? 0.08 : 0);
    if (a.ghost) wind += 0.06;
    level(amb.wind, wind * outside);
    level(amb.rain, rain * 0.16 * outside);
    // under a roof the rain drums dull and low on it, instead of hissing
    const roof = a.in ? 'bandpass' : 'highpass';
    if (amb.rain.f.type !== roof) amb.rain.f.type = roof;
    amb.rain.f.frequency.setTargetAtTime(a.in ? 650 : 1300, ctx.currentTime, 0.4);
    level(amb.water, a.water * 0.14 * outside);
    level(amb.hum, voidy ? 0.07 : 0);
    // the wind's voice wanders a little
    amb.wind.f.frequency.setTargetAtTime(rnd(260, 520), ctx.currentTime, 1.5);
  }

  // crickets, birds and thunder, scattered through time
  function tick() {
    if (!ctx || !on || !ambState) return;
    const a = ambState, now = ctx.currentTime;
    const land = a.realm < 3, out = !a.in;
    // under the ground: water dripping somewhere in the dark
    if ((a.realm === 4 || a.realm === 5) && now > nextDrip) {
      nextDrip = now + rnd(1.2, 4.5);
      const o = ambOut(rnd(0.04, 0.1), rnd(-0.9, 0.9));
      const f = rnd(1400, 2400);
      tone(o, now, 0.09, 'sine', f, f * 0.55, 0.002, 1);
    }
    if (now > nextCricket) {
      nextCricket = now + rnd(0.25, 0.9);
      if (land && out && a.dark > 0.45 && a.w !== 4 && a.w !== 2 && a.realm !== 2) {
        const o = ambOut(0.035 * (1 + a.wood), rnd(-0.8, 0.8));
        const f = rnd(4100, 4700);
        for (let k = 0; k < 3; k++) tone(o, now + k * 0.045, 0.025, 'sine', f, f, 0.004, 1);
      }
    }
    if (now > nextBird) {
      nextBird = now + rnd(1.5, 5);
      if (land && out && a.dark < 0.2 && a.w !== 2 && a.w !== 1 && (a.wood > 0.1 || Math.random() < 0.3)) {
        const o = ambOut(0.05 + a.wood * 0.06, rnd(-0.9, 0.9));
        let t = now, f = rnd(2200, 3400);
        for (let k = 0, n = 2 + Math.floor(Math.random() * 4); k < n; k++) {
          tone(o, t, rnd(0.05, 0.12), 'sine', f, f * rnd(1.1, 1.5), 0.01, 1);
          t += rnd(0.08, 0.16); f *= rnd(0.9, 1.12);
        }
      }
    }
    if (a.w === 2 && a.wk > 0.5 && land) {
      if (!nextThunder) nextThunder = now + rnd(4, 12);
      if (now > nextThunder) {
        nextThunder = now + rnd(9, 24);
        thunder(ambOut(a.in ? 0.25 : 0.55, rnd(-0.6, 0.6)), now, 1);
      }
    } else nextThunder = 0;
  }
  function ambOut(vol, pan) {
    const g = ctx.createGain(); g.gain.value = vol;
    if (ctx.createStereoPanner) { const p = ctx.createStereoPanner(); p.pan.value = pan; g.connect(p); p.connect(ambBus); }
    else g.connect(ambBus);
    return g;
  }

  // ---------------------------------------------------------------- music
  // A quiet score made as it plays: for each kind of place a mode, a pace
  // and its instruments; a melody wanders the mode in phrases (a phrase is
  // often answered by a varied repeat of itself), over a drone or pads that
  // follow a slow round of chords, with a drum where the place has one.
  // It turns darker and slower at night, and when something is on the
  // player the fight's own drums and ostinato take over.
  const MKEY = 'brodilka.music';
  const SCALES = {
    dorian: [0, 2, 3, 5, 7, 9, 10], aeolian: [0, 2, 3, 5, 7, 8, 10], phrygian: [0, 1, 3, 5, 7, 8, 10],
    lydian: [0, 2, 4, 6, 7, 9, 11], bhairav: [0, 1, 4, 5, 7, 8, 11], kafi: [0, 2, 3, 5, 7, 9, 10],
    hijaz: [0, 1, 4, 5, 7, 8, 10], minor: [0, 2, 3, 5, 7, 8, 11],
    mixolydian: [0, 2, 4, 5, 7, 9, 10], penta: [0, 2, 4, 7, 9],
  };
  const THEMES = {
    town:    { sc: 'dorian',   root: 50, bpm: 88, lead: 'pluck', pad: true,  drone: false, dens: 0.62, chords: [0, 3, 4, 0, 5, 3, 4, 4] },
    wild:    { sc: 'aeolian',  root: 45, bpm: 64, lead: 'flute', pad: false, drone: true,  dens: 0.4,  chords: [0, 5, 3, 4] },
    eerie:   { sc: 'phrygian', root: 38, bpm: 50, lead: 'bell',  pad: true,  drone: true,  dens: 0.26, chords: [0, 1, 0, 6] },
    hold:    { sc: 'minor',    root: 36, bpm: 70, lead: 'horn',  pad: true,  drone: true,  dens: 0.4,  chords: [0, 5, 3, 4], perc: 'frame' },
    raj:     { sc: 'bhairav',  root: 49, bpm: 76, lead: 'sitar', pad: false, tanpura: true, dens: 0.55, chords: [0], perc: 'tabla' },
    tropics: { sc: 'kafi',     root: 49, bpm: 58, lead: 'flute', pad: false, tanpura: true, dens: 0.38, chords: [0] },
    desert:  { sc: 'hijaz',    root: 50, bpm: 80, lead: 'oud',   pad: false, drone: true,  dens: 0.5,  chords: [0, 6, 0, 1], perc: 'frame' },
    void:    { sc: 'lydian',   root: 48, bpm: 44, lead: 'bell',  pad: true,  drone: false, dens: 0.22, chords: [0, 1, 0, 4] },
    astra:   { sc: 'lydian',   root: 53, bpm: 58, lead: 'harp',  pad: true,  drone: false, dens: 0.55, chords: [0, 4, 1, 0] },
    // Rome: a lyre over a frame drum in the city, a shepherd's pipe out in
    // the hills; China: a plucked zither and a woodblock, a bamboo flute
    rome:    { sc: 'mixolydian', root: 50, bpm: 84, lead: 'harp',  pad: true,  drone: false, dens: 0.55, chords: [0, 3, 4, 0, 6, 4], perc: 'frame' },
    romewild: { sc: 'dorian',  root: 45, bpm: 62, lead: 'flute', pad: false, drone: true,  dens: 0.36, chords: [0, 3, 0, 4] },
    china:   { sc: 'penta',    root: 50, bpm: 72, lead: 'zither', pad: false, drone: false, dens: 0.5, chords: [0, 2, 0, 3], perc: 'woodblock' },
    chinawild: { sc: 'penta',  root: 45, bpm: 54, lead: 'flute', pad: false, drone: true,  dens: 0.32, chords: [0, 3, 0, 2] },
    // Velaquara: a plucked guitar over soft chords and a shaker and
    // surdo's sway in the city; in the Sunken Ward, a bell over a drone
    vela:    { sc: 'mixolydian', root: 52, bpm: 92, lead: 'pluck', pad: true,  drone: false, dens: 0.6, chords: [0, 3, 1, 4, 0, 5, 1, 4], perc: 'samba' },
    sunken:  { sc: 'phrygian', root: 40, bpm: 48, lead: 'bell',  pad: true,  drone: true,  dens: 0.2,  chords: [0, 1, 0, 6] },
    // the Burning Sea: a lute a long way off, and under it the sand
    erg:     { sc: 'hijaz',    root: 38, bpm: 52, lead: 'oud',   pad: true,  drone: true,  dens: 0.2,  chords: [0, 1, 0, 6], perc: 'deep' },
    // Nyanza: thumb-piano over drums in its towns, a flute out on the grass
    nyanza:  { sc: 'penta',    root: 53, bpm: 96, lead: 'pluck', pad: false, drone: false, dens: 0.66, chords: [0, 3, 0, 4], perc: 'samba' },
    // the Sundered Sea: a jig gone sour, a sitar over water, a clock, the wind
    sorrow:   { sc: 'dorian',   root: 45, bpm: 104, lead: 'pluck', pad: false, drone: true, dens: 0.6,  chords: [0, 6, 3, 4], perc: 'frame' },
    lotus:    { sc: 'penta',    root: 50, bpm: 66,  lead: 'sitar', pad: true, tanpura: true, dens: 0.42, chords: [0, 3, 0, 4], perc: 'tabla' },
    counted:  { sc: 'phrygian', root: 41, bpm: 60,  lead: 'bell',  pad: true,  drone: true,  dens: 0.25, chords: [0, 0, 1, 0], perc: 'deep' },
    sundered: { sc: 'dorian',   root: 40, bpm: 56,  lead: 'flute', pad: true,  drone: true,  dens: 0.22, chords: [0, 3, 0, 6] },
    march:     { sc: 'dorian',   root: 45, bpm: 92, lead: 'pluck', pad: false, drone: true,  dens: 0.5,  chords: [0, 0, 6, 3], perc: 'frame' },
    marchwild: { sc: 'phrygian', root: 38, bpm: 58, lead: 'flute', pad: true,  drone: true,  dens: 0.22, chords: [0, 1, 0, 6], perc: 'frame' },
    nyanzawild: { sc: 'penta', root: 48, bpm: 66, lead: 'flute', pad: true,  drone: true,  dens: 0.3,  chords: [0, 2, 0, 3], perc: 'frame' },
    // Hrimland: a lyre over a frame drum by the water; out in the snow a
    // horn, a long way off
    norse:   { sc: 'dorian',   root: 45, bpm: 76, lead: 'harp',  pad: false, drone: true,  dens: 0.46, chords: [0, 6, 0, 3], perc: 'frame' },
    norsewild: { sc: 'aeolian', root: 38, bpm: 46, lead: 'horn', pad: true,  drone: true,  dens: 0.18, chords: [0, 5, 0, 6] },
    under:   { sc: 'phrygian', root: 33, bpm: 40, lead: 'bell',  pad: true,  drone: true,  dens: 0.16, chords: [0, 1, 0, 5] },
    // Dolgrim: a low horn over the drone, and far off, drums in the deep
    deep:    { sc: 'minor',    root: 31, bpm: 44, lead: 'horn',  pad: true,  drone: true,  dens: 0.14, chords: [0, 5, 0, 6], perc: 'deep' },
    // and when the orcs' war-band is abroad, the drums come on, nearer
    deepwar: { sc: 'minor',    root: 31, bpm: 62, lead: 'horn',  pad: true,  drone: true,  dens: 0.2,  chords: [0, 5, 0, 6], perc: 'deepwar' },
    fight:   { sc: 'phrygian', root: 40, bpm: 126, lead: 'ostinato', pad: false, drone: true, dens: 1, chords: [0, 0, 1, 0], perc: 'toms' },
  };
  const PERC = {
    frame: [1, 0, 0, 2, 0, 0, 2, 0],
    tabla: [1, 0, 3, 2, 0, 3, 2, 3],
    toms:  [1, 0, 2, 0, 1, 1, 2, 0],
    deep:  [1, 0, 0, 0, 1, 0, 0, 0],
    deepwar: [1, 0, 1, 0, 1, 0, 1, 1],
    woodblock: [1, 0, 2, 0, 0, 2, 1, 0],
    samba: [1, 3, 2, 3, 1, 3, 2, 2],
  };
  const OSTINATO = [0, 0, 1, 0, 0, 0, 3, 1];
  const Music = (() => {
    let mOn = (() => { try { return localStorage.getItem(MKEY) !== 'off'; } catch (_) { return true; } })();
    let bus = null, verb = null, layer = null, theme = null, name = '', night = false;
    let next = 0, step = 0, timer = 0, deg = 2, phrase = [], memory = null, phraseNo = 0;
    const hz = (m) => 440 * Math.pow(2, (m - 69) / 12);
    function init() {
      if (bus || !ctx) return;
      bus = ctx.createGain(); bus.gain.value = mOn ? 0.26 : 0; bus.connect(master);
      // a hall's reverb from decaying noise
      verb = ctx.createConvolver();
      const n = ctx.sampleRate * 2.6, ir = ctx.createBuffer(2, n, ctx.sampleRate);
      for (let c = 0; c < 2; c++) { const d = ir.getChannelData(c); for (let i = 0; i < n; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / n, 2.6); }
      verb.buffer = ir;
      const wet = ctx.createGain(); wet.gain.value = 0.45; verb.connect(wet); wet.connect(bus);
      timer = setInterval(schedule, 60);
    }
    function set(a) {
      if (!ctx) return;
      init();
      const want = a.fight ? 'fight' : (a.zone || 'wild');
      const dark = a.dark > 0.45 && want !== 'fight';
      if (want === name && dark === night) return;
      name = want; night = dark;
      theme = THEMES[want] || THEMES.wild;
      // cross-fade: the old layer dies away, a new one rises
      if (layer) { layer.gain.setTargetAtTime(0, ctx.currentTime, 1.2); const old = layer; setTimeout(() => old.disconnect(), 6000); }
      layer = ctx.createGain(); layer.gain.value = 0; layer.connect(bus); layer.connect(verb);
      layer.gain.setTargetAtTime(1, ctx.currentTime + 0.3, want === 'fight' ? 0.4 : 1.8);
      next = Math.max(next, ctx.currentTime + 0.1); step = 0; memory = null; phrase = [];
    }
    function midi(d) {
      const sc = SCALES[theme.sc], n = sc.length;
      const o = Math.floor(d / n), k = ((d % n) + n) % n;
      return theme.root + 12 * o + sc[k];
    }
    // ---- instruments
    function voice(t, m, dur, kind, vol) {
      const f = hz(m), o = layer;
      switch (kind) {
        case 'pluck': case 'oud': case 'harp': case 'ostinato': {
          const flt = ctx.createBiquadFilter(); flt.type = 'lowpass';
          const top = kind === 'oud' ? 2200 : kind === 'harp' ? 5000 : kind === 'ostinato' ? 1400 : 3600;
          flt.frequency.setValueAtTime(top, t); flt.frequency.exponentialRampToValueAtTime(kind === 'harp' ? 1400 : 500, t + 0.35);
          flt.connect(o);
          const d = kind === 'harp' ? 2.2 : kind === 'ostinato' ? 0.35 : 1.3;
          tone(flt, t, d, 'triangle', f, f, 0.003, vol);
          tone(flt, t, d * 0.6, 'sawtooth', f, f, 0.003, vol * (kind === 'harp' ? 0.15 : 0.4));
          break;
        }
        case 'zither': {
          // a guzheng: a bright pluck that bends up into its note
          const flt = ctx.createBiquadFilter(); flt.type = 'lowpass';
          flt.frequency.setValueAtTime(4200, t); flt.frequency.exponentialRampToValueAtTime(900, t + 0.5);
          flt.connect(o);
          const osc = tone(flt, t, 1.8, 'triangle', f * 0.97, f, 0.003, vol * 1.1);
          osc.frequency.setValueAtTime(f * 0.97, t); osc.frequency.exponentialRampToValueAtTime(f, t + 0.12);
          tone(flt, t, 1.0, 'sawtooth', f * 2, f * 2, 0.003, vol * 0.12);
          break;
        }
        case 'sitar': {
          const flt = ctx.createBiquadFilter(); flt.type = 'bandpass'; flt.frequency.value = f * 3; flt.Q.value = 1.2; flt.connect(o);
          const osc = tone(flt, t, 1.6, 'sawtooth', f * 0.985, f, 0.004, vol * 1.6);
          osc.frequency.setValueAtTime(f * 0.985, t); osc.frequency.exponentialRampToValueAtTime(f, t + 0.08);
          noise(o, t, 0.05, 'highpass', 5000, 5000, 1, 0.002, vol * 0.3);
          break;
        }
        case 'flute': {
          const osc = tone(o, t, dur, 'sine', f, f, 0.09, vol);
          vib(t + 0.15, dur, 5.2, f * 0.004).connect(osc.frequency);
          tone(o, t, dur, 'triangle', f * 2, f * 2, 0.1, vol * 0.08);
          noise(o, t, 0.12, 'bandpass', f * 2, f * 2, 4, 0.03, vol * 0.25);
          break;
        }
        case 'horn': {
          const flt = lp(o, 750);
          tone(flt, t, dur, 'sawtooth', f, f, 0.12, vol * 0.8);
          tone(flt, t, dur, 'sawtooth', f * 1.003, f * 1.003, 0.14, vol * 0.5);
          break;
        }
        case 'bell': {
          for (const [k, v, d] of [[1, 1, 3.2], [2.76, 0.35, 1.8], [5.4, 0.15, 0.9]]) tone(o, t, d, 'sine', f * k, f * k, 0.004, vol * v);
          break;
        }
      }
    }
    function pad(t, ms, dur, vol) {
      const flt = lp(layer, night ? 650 : 950);
      for (const m of ms) for (const det of [-0.004, 0.004]) {
        const fr = hz(m) * (1 + det);
        const o = ctx.createOscillator(); o.type = 'sawtooth'; o.frequency.value = fr;
        const g = ctx.createGain();
        g.gain.setValueAtTime(0.0001, t); g.gain.linearRampToValueAtTime(vol, t + dur * 0.35);
        g.gain.setValueAtTime(vol, t + dur * 0.7); g.gain.linearRampToValueAtTime(0.0001, t + dur + 0.4);
        o.connect(g); g.connect(flt); o.start(t); o.stop(t + dur + 0.5);
      }
    }
    function drone(t, dur, vol) {
      for (const m of [theme.root - 12, theme.root - 5]) {
        const o = tone(lp(layer, 500), t, dur, 'sawtooth', hz(m), hz(m), dur * 0.3, vol);
        o.detune.value = rnd(-4, 4);
      }
    }
    function tanpura(t, beat, vol) {
      // Pa, Sa', Sa', Sa: one pluck each half beat
      [7, 12, 12, 0].forEach((iv, k) => {
        const m = theme.root - 12 + iv, f = hz(m);
        const flt = lp(layer, 1800);
        tone(flt, t + k * beat / 2, beat * 2.5, 'sawtooth', f, f, 0.01, vol);
      });
    }
    function drum(t, hit, kind) {
      const o = layer;
      if (kind === 'tabla') {
        if (hit === 1) { const g = tone(o, t, 0.5, 'sine', 95, 70, 0.003, 0.5); g.frequency.setValueAtTime(95, t); g.frequency.linearRampToValueAtTime(110, t + 0.15); }
        else if (hit === 2) tone(o, t, 0.18, 'sine', rnd(380, 420), 360, 0.002, 0.25);
        else noise(o, t, 0.04, 'bandpass', 3200, 3000, 3, 0.001, 0.15);
      } else if (kind === 'deep' || kind === 'deepwar') {
        // a great drum far off down a hall: low, dull, long in the dying
        tone(o, t, 1.1, 'sine', 62, 38, 0.004, 0.55);
        noise(o, t, 0.25, 'lowpass', 260, 90, 1, 0.003, 0.18);
      } else if (kind === 'woodblock') {
        // a hollow knock, high and dry
        tone(o, t, 0.09, 'sine', hit === 1 ? 820 : 1180, hit === 1 ? 760 : 1100, 0.001, 0.28);
        noise(o, t, 0.03, 'bandpass', 2400, 2400, 6, 0.001, 0.08);
      } else if (kind === 'samba') {
        // a surdo's low thud on the beat, a tamborim's tap, the shaker between
        if (hit === 1) tone(o, t, 0.4, 'sine', 70, 50, 0.003, 0.5);
        else if (hit === 2) tone(o, t, 0.07, 'triangle', 640, 600, 0.001, 0.16);
        else noise(o, t, 0.05, 'highpass', 6000, 6000, 1, 0.004, 0.07);
      } else if (kind === 'toms') {
        tone(o, t, 0.28, 'sine', hit === 1 ? 105 : 150, hit === 1 ? 55 : 80, 0.002, hit === 1 ? 0.7 : 0.45);
        noise(o, t, 0.05, 'lowpass', 900, 300, 1, 0.001, 0.2);
      } else {
        tone(o, t, 0.3, 'sine', hit === 1 ? 85 : 120, 60, 0.003, hit === 1 ? 0.45 : 0.25);
        noise(o, t, 0.08, 'bandpass', 1200, 700, 1, 0.002, 0.12);
      }
    }
    // ---- the score, an eighth note at a time
    function schedule() {
      if (!ctx || !theme || !mOn || !layer) return;
      // back from a pause: start afresh rather than catch up
      if (next < ctx.currentTime - 0.5) next = ctx.currentTime + 0.05;
      const beat = 60 / (theme.bpm * (night ? 0.85 : 1));
      const e8 = beat / 2;
      while (next < ctx.currentTime + 0.25) {
        const t = next, bar = Math.floor(step / 8), s8 = step % 8;
        const ch = theme.chords[bar % theme.chords.length];
        if (s8 === 0) {
          if (theme.pad && bar % 1 === 0) pad(t, [midi(ch) - 12, midi(ch + 2) - 12, midi(ch + 4) - 12], e8 * 8, night ? 0.035 : 0.045);
          if (theme.drone && bar % 2 === 0) drone(t, e8 * 16, 0.05);
          if (theme.tanpura) tanpura(t, beat, 0.035);
          // phrases: four bars; the second of each pair often answers the
          // first; now and then a bar's rest
          if (bar % 4 === 0) { phraseNo++; if (phraseNo % 2 === 0) memory = phrase.slice(); else memory = null; phrase = []; }
        }
        if (theme.perc && !(night && theme.perc !== 'toms' && theme.perc !== 'deep' && theme.perc !== 'deepwar')) {
          const p = PERC[theme.perc][s8];
          if (p) drum(t, p, theme.perc);
        }
        // the lead
        if (theme.lead === 'ostinato') {
          voice(t, midi(ch + OSTINATO[s8]) - 12, e8, 'ostinato', 0.22);
          if (s8 === 0 || s8 === 6) voice(t, midi(ch + 4), e8 * 2, 'ostinato', 0.12);
        } else if (phraseNo % 5 !== 4) {
          const idx = step % 32;
          let note = null;
          if (memory && memory[idx] !== undefined && Math.random() < 0.8) note = memory[idx];
          else {
            const strong = s8 === 0 || s8 === 4;
            const dens = theme.dens * (night ? 0.7 : 1) * (strong ? 1.4 : s8 % 2 ? 0.55 : 0.9);
            if (Math.random() < dens) {
              deg += [-2, -1, -1, 0, 1, 1, 2][Math.floor(Math.random() * 7)];
              if (strong && Math.random() < 0.6) { const tones = [ch, ch + 2, ch + 4, ch + 7]; deg = tones.reduce((a, b) => Math.abs(b - deg) < Math.abs(a - deg) ? b : a); }
              deg = Math.max(-2, Math.min(10, deg));
              note = deg;
            } else note = -99;
          }
          phrase[idx] = note;
          if (note !== null && note !== -99) {
            const len = theme.lead === 'flute' || theme.lead === 'horn' ? e8 * (Math.random() < 0.5 ? 2 : 3) : e8 * 2;
            voice(t, midi(note) + (night ? -12 : 0) + (theme.lead === 'bell' ? 12 : 0), len, theme.lead, theme.lead === 'bell' ? 0.12 : 0.16);
          }
        }
        next += e8 * (s8 % 2 ? 0.94 : 1.06); // a little swing
        step++;
      }
    }
    function toggle() {
      mOn = !mOn;
      try { localStorage.setItem(MKEY, mOn ? 'on' : 'off'); } catch (_) {}
      if (bus) bus.gain.setTargetAtTime(mOn ? 0.26 : 0, ctx.currentTime, 0.5);
      if (mOn && ctx) next = ctx.currentTime + 0.1;
      return mOn;
    }
    return { set, toggle, get on() { return mOn; } };
  })();

  function toggle() {
    on = !on;
    store.set(on ? 'on' : 'off');
    if (on) start();
    else if (ctx) ctx.suspend();
    return on;
  }

  // browsers let sound start only from a touch or a key
  const wake = () => start();
  window.addEventListener('pointerdown', wake, { passive: true });
  window.addEventListener('keydown', wake);

  return { play, setAmbience, tick, toggle, toggleMusic: () => Music.toggle(), get on() { return on; }, get music() { return Music.on; } };
})();
