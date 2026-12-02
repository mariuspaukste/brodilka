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
  let amb = null, ambState = null, nextCricket = 0, nextBird = 0, nextThunder = 0;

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
  ];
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
    if (!ctx || !amb) return;
    const outside = a.in ? 0.3 : 1;
    const voidy = a.realm === 3;
    const rain = a.w === 1 ? a.wk : a.w === 2 ? a.wk * 1.4 : 0;
    let wind = voidy ? 0 : 0.05 + (a.w === 2 ? 0.25 * a.wk : 0) + (a.w === 4 ? 0.14 * a.wk : 0) + (a.realm === 2 ? 0.08 : 0);
    if (a.ghost) wind += 0.06;
    level(amb.wind, wind * outside);
    level(amb.rain, rain * 0.16 * outside);
    level(amb.water, a.water * 0.14 * outside);
    level(amb.hum, voidy ? 0.07 : 0);
    // the wind's voice wanders a little
    amb.wind.f.frequency.setTargetAtTime(rnd(260, 520), ctx.currentTime, 1.5);
  }

  // crickets, birds and thunder, scattered through time
  function tick() {
    if (!ctx || !on || !ambState) return;
    const a = ambState, now = ctx.currentTime;
    const land = a.realm !== 3, out = !a.in;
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

  return { play, setAmbience, tick, toggle, get on() { return on; } };
})();
