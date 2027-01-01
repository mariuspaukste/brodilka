// Brodilka host: loads the Rust/WASM core, replays its draw commands on a
// canvas and renders its UI JSON as HTML windows. No game logic lives here.
'use strict';

const WORLD_SEED = 1997;
// Pagan's 320×200 filled a 4:3 screen, so its pixels stood 20% taller than
// wide; the world is drawn squeezed and stretched back by this much.
const ASPECT = 1.2;
// the save, under the world's own key (see usePack)
let SAVE_KEY = 'brodilka.save.v1';
const $ = (id) => document.getElementById(id);
const canvas = $('c');
const txt = $('txt');
const tctx = txt.getContext('2d');
// The screen is a WebGL canvas that palette-quantizes and upscales the
// low-resolution world buffer; 2D canvas is the fallback.
// Nothing reads the screen back, so its buffer isn't preserved (on phones
// that costs a full-screen copy every frame), and on a phone the low-power
// GPU will do. A laptop may have two GPUs: there the browser picks the one it
// draws the page with, so frames needn't cross from one to the other.
const coarse = !!window.matchMedia && matchMedia('(pointer: coarse)').matches;
const gl = canvas.getContext('webgl', { antialias: false, preserveDrawingBuffer: false, alpha: false, powerPreference: coarse ? 'low-power' : 'default' });
const ctx = gl ? null : canvas.getContext('2d');
const low = document.createElement('canvas');
// The world's canvases. On a computer the art buffer is tiny (about 320x130)
// but takes hundreds of small shapes from many atlases, and setting each up on
// the GPU (dear on Windows, through Direct3D) costs more than painting it: so
// there they are kept in plain memory, which is what `willReadFrequently`
// asks for. All of them or none, as a mix may be copied back and forth every
// frame. `canvas gpu` or `canvas memory` in the console chooses otherwise.
const CANVAS_KEY = 'brodilka.canvas';
const inMemory = lsGet(CANVAS_KEY) ? lsGet(CANVAS_KEY) === 'memory' : !coarse;
const IN_MEMORY = inMemory ? { willReadFrequently: true } : undefined;
const ctx2d = (cv) => cv.getContext('2d', IN_MEMORY);
const lctx = ctx2d(low);
// Safari on an iPhone lets a page's canvases hold only so much memory (224 to
// 384 MB), counts those no longer used until it gets round to collecting them,
// and past that getContext gives null. So a canvas done with is emptied at
// once, and a null context is never drawn on.
function freeCanvas(cv) { if (cv) { cv.width = 0; cv.height = 0; } }
// what can be drawn again when wanted is let go of, to make room
function freeSpare() {
  for (const cv of silhouettes.values()) freeCanvas(cv);
  silhouettes.clear();
  spareChunks.forEach(freeCanvas);
  spareChunks.length = 0;
}
function ctxOrRoom(cv) {
  let g = ctx2d(cv);
  if (!g) { freeSpare(); g = ctx2d(cv); }
  if (!g) console.warn(`no canvas memory left for ${cv.width}x${cv.height}`);
  return g;
}
// drawn on, and never seen, when there is no room for a chunk
const nowhere = ctx2d(document.createElement('canvas'));
const dec = new TextDecoder();
const enc = new TextEncoder();
let ex = null;
let dpr = 1;

// ------------------------------------------------------------------ draw replay
const colCache = new Map();
function col(u) {
  let s = colCache.get(u);
  if (!s) {
    s = `rgba(${u >>> 24},${(u >>> 16) & 255},${(u >>> 8) & 255},${((u & 255) / 255).toFixed(3)})`;
    colCache.set(u, s);
  }
  return s;
}
function rgbA(u, a) { return `rgba(${u >>> 24},${(u >>> 16) & 255},${(u >>> 8) & 255},${a})`; }

// Replays the command buffer. Text is collected into `texts` (when given) so
// it can be drawn sharp on top of the pixelated world.
//
// Zoomed out, a frame holds thousands of ground diamonds and fringes, so runs
// of opaque, un-inked polygons that share one fill are gathered into a single
// path and filled once; a pattern fill that is already set isn't set again.
const patM = new DOMMatrix();
// ground chunks drawn by Rust once and put down every frame (id -> canvas),
// and freed ones kept for reuse
const chunks = new Map();
const spareChunks = [];
function replay(ctx, U, F, S, texts) {
  const n = U.length;
  let i = 0;
  let baseAlpha = 1;
  let inkW = 0, inkC = '#000';
  // fill batching: is the current fill opaque, is a path being gathered
  let opaque = false, batch = false;
  // the pattern fill last set, so a repeat can be skipped
  let pTex = -1, pA = 0, pB = 0, pC = 0, pD = 0, pE = 0, pF = 0;
  const flush = () => { ctx.fill(); batch = false; };
  // stroke batching: a run of plain lines in one stroke style is gathered
  // into a single path and stroked once (roof courses, timbers, grass and
  // stone joints come in runs of hundreds)
  let lbatch = false;
  const lflush = () => { ctx.stroke(); lbatch = false; };
  const ink = () => {
    if (inkW <= 0) return;
    const ss = ctx.strokeStyle, lw = ctx.lineWidth;
    ctx.strokeStyle = inkC; ctx.lineWidth = inkW;
    ctx.stroke();
    ctx.strokeStyle = ss; ctx.lineWidth = lw;
  };
  const base = ctx.getTransform();
  const outer = []; // while drawing into a chunk: the frame's own state
  // the circle of transparency (ops 24..25, `src/render/see.rs`): what is
  // under it is copied before the things in front are drawn, and laid back
  // over them inside the circle, so they fade as one thing. (The copy is as
  // small as the circle, however big the roof: on a phone each change of
  // canvas and each pixel copied is heat.)
  let lens = null, lensSkip = 0;
  ctx.globalAlpha = 1;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  while (i < n) {
    const op = U[i++];
    if (batch && op !== 3 && op !== 14) flush();
    if (lbatch && op !== 7) lflush();
    switch (op) {
      case 1: ctx.fillStyle = col(U[i]); opaque = (U[i++] & 255) === 255; pTex = -1; break;
      case 2: ctx.strokeStyle = col(U[i++]); ctx.lineWidth = F[i++]; break;
      case 3: {
        const k = U[i++];
        if (inkW <= 0 && opaque && baseAlpha >= 1) {
          // one subpath of a shared fill; every subpath wound the same way, so
          // where they overlap the nonzero rule fills rather than cuts a hole
          if (!batch) { ctx.beginPath(); batch = true; }
          let a2 = 0;
          for (let j = 0; j < k; j++) {
            const q = i + j * 2, r = i + ((j + 1) % k) * 2;
            a2 += F[q] * F[r + 1] - F[r] * F[q + 1];
          }
          if (a2 >= 0) {
            ctx.moveTo(F[i], F[i + 1]);
            for (let j = 1; j < k; j++) ctx.lineTo(F[i + j * 2], F[i + j * 2 + 1]);
          } else {
            ctx.moveTo(F[i + (k - 1) * 2], F[i + (k - 1) * 2 + 1]);
            for (let j = k - 2; j >= 0; j--) ctx.lineTo(F[i + j * 2], F[i + j * 2 + 1]);
          }
          ctx.closePath();
          i += k * 2;
          break;
        }
        if (batch) flush();
        ctx.beginPath();
        ctx.moveTo(F[i], F[i + 1]);
        for (let j = 1; j < k; j++) ctx.lineTo(F[i + j * 2], F[i + j * 2 + 1]);
        i += k * 2;
        ctx.closePath(); ctx.fill(); ink();
        break;
      }
      case 4: {
        const k = U[i++];
        ctx.beginPath();
        ctx.moveTo(F[i], F[i + 1]);
        for (let j = 1; j < k; j++) ctx.lineTo(F[i + j * 2], F[i + j * 2 + 1]);
        i += k * 2;
        ctx.stroke();
        break;
      }
      case 5: ctx.beginPath(); ctx.ellipse(F[i], F[i + 1], F[i + 2], F[i + 3], 0, 0, Math.PI * 2); ctx.fill(); ink(); i += 4; break;
      case 6: ctx.fillRect(F[i], F[i + 1], F[i + 2], F[i + 3]); i += 4; break;
      case 7:
        if (!lbatch) { ctx.beginPath(); lbatch = true; }
        ctx.moveTo(F[i], F[i + 1]); ctx.lineTo(F[i + 2], F[i + 3]);
        i += 4;
        break;
      case 8: {
        const x = F[i], y = F[i + 1], size = F[i + 2], align = U[i + 3], off = U[i + 4], len = U[i + 5], outline = U[i + 6];
        i += 7;
        const s = dec.decode(S.subarray(off, off + len));
        if (texts) { texts.push([s, x, y, size, align, outline, ctx.fillStyle, ctx.globalAlpha]); break; }
        ctx.font = `bold ${size.toFixed(1)}px Palatino, Georgia, serif`;
        ctx.textAlign = align === 0 ? 'center' : 'left';
        ctx.textBaseline = 'middle';
        if ((outline & 255) > 0) {
          const fs = ctx.fillStyle;
          ctx.strokeStyle = col(outline); ctx.lineWidth = Math.max(2, size / 4);
          ctx.strokeText(s, x, y);
          ctx.fillStyle = fs;
        }
        ctx.fillText(s, x, y);
        break;
      }
      case 9: baseAlpha = F[i++]; ctx.globalAlpha = Math.min(1, baseAlpha); break;
      case 10: {
        const x = F[i], y = F[i + 1], r0 = F[i + 2], r1 = F[i + 3], a = F[i + 4], c = U[i + 5];
        i += 6;
        const g = ctx.createRadialGradient(x, y, r0, x, y, r1);
        g.addColorStop(0, rgbA(c, 0));
        g.addColorStop(1, rgbA(c, a));
        const fs = ctx.fillStyle;
        ctx.fillStyle = g;
        ctx.fillRect(-4000, -4000, 12000, 12000);
        ctx.fillStyle = fs;
        break;
      }
      case 13: inkC = col(U[i++]); inkW = F[i++]; break;
      case 15: {
        const cv = atlases.get(U[i]);
        const fr = U[i + 1], fw = U[i + 2], fh = U[i + 3], ax = F[i + 4], ay = F[i + 5], x = F[i + 6], y = F[i + 7], sc = F[i + 8], fl = U[i + 9];
        i += 10;
        if (!cv) break;
        const sx = fr & 0xffff, sy = fr >>> 16; // the frame's place, packed by the game
        const ga = ctx.globalAlpha;
        if (fl & 2) ctx.globalAlpha = ga * 0.5;
        // a figure stands on whole art pixels (its left and top edges): drawn
        // wherever its x falls, a walker shivers a pixel against the ground
        const ka = base.a, kd = base.d;
        const top = Math.round((y - ay * sc) * kd) / kd;
        if (fl & 1) {
          // mirrored about x: the base transform, moved to x,y and flipped
          const left = Math.round((x - (fw - ax) * sc) * ka) / ka;
          const xm = left + (fw - ax) * sc;
          ctx.setTransform(-base.a, -base.b, base.c, base.d,
            base.a * xm + base.c * y + base.e, base.d * (top + ay * sc) + base.f);
          ctx.drawImage(cv, sx, sy, fw, fh, -ax * sc, -ay * sc, fw * sc, fh * sc);
          ctx.setTransform(base);
        } else {
          const left = Math.round((x - ax * sc) * ka) / ka;
          ctx.drawImage(cv, sx, sy, fw, fh, left, top, fw * sc, fh * sc);
        }
        ctx.globalAlpha = ga;
        break;
      }
      case 22: {
        // a frame leaning in the wind: sheared about its feet
        const cv = atlases.get(U[i]);
        const fr = U[i + 1], fw = U[i + 2], fh = U[i + 3], ax = F[i + 4], ay = F[i + 5], x = F[i + 6], y = F[i + 7], sc = F[i + 8], fl = U[i + 9], sk = F[i + 10];
        i += 11;
        if (!cv) break;
        const sx = fr & 0xffff, sy = fr >>> 16; // the frame's place, packed by the game
        ctx.setTransform(base);
        ctx.transform(fl & 1 ? -1 : 1, 0, -sk, 1, x, y);
        ctx.drawImage(cv, sx, sy, fw, fh, -ax * sc, -ay * sc, fw * sc, fh * sc);
        ctx.setTransform(base);
        break;
      }
      case 14: {
        const t = U[i], a = F[i + 1], b = F[i + 2], c = F[i + 3], d = F[i + 4], e = F[i + 5], f = F[i + 6];
        i += 7;
        if (t === pTex && a === pA && b === pB && c === pC && d === pD && e === pE && f === pF) break;
        if (batch) flush();
        const p = patterns[t];
        if (p) {
          patM.a = a; patM.b = b; patM.c = c; patM.d = d; patM.e = e; patM.f = f;
          p.setTransform(patM);
          ctx.fillStyle = p;
          opaque = true; // the terrain textures have no see-through pixels
          pTex = t; pA = a; pB = b; pC = c; pD = d; pE = e; pF = f;
        }
        break;
      }
      case 11: ctx.beginPath(); ctx.ellipse(F[i], F[i + 1], F[i + 2], F[i + 3], 0, 0, Math.PI * 2); ctx.stroke(); i += 4; break;
      case 12: {
        const x = F[i], y = F[i + 1], r = F[i + 2], c = U[i + 3];
        i += 4;
        if (!(r > 0)) break;
        const op2 = ctx.globalCompositeOperation;
        ctx.globalCompositeOperation = 'lighter';
        soft(ctx, 0, c, Math.min(1, baseAlpha) * 0.5, x, y, r, r);
        ctx.globalCompositeOperation = op2;
        break;
      }
      case 16: {
        const id = U[i], w = U[i + 1], h = U[i + 2];
        i += 3;
        let cv = chunks.get(id);
        if (!cv) { cv = spareChunks.pop() || document.createElement('canvas'); chunks.set(id, cv); }
        // a resized canvas comes clear; a reused one is cleared, as a roof
        // (unlike the ground) leaves pixels see-through
        outer.push([ctx, baseAlpha, inkW, inkC]);
        if (cv.width !== w || cv.height !== h) { cv.width = w; cv.height = h; ctx = ctxOrRoom(cv) || nowhere; }
        else { ctx = ctxOrRoom(cv) || nowhere; ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.globalCompositeOperation = 'source-over'; ctx.clearRect(0, 0, w, h); }
        ctx.setTransform(base);
        ctx.imageSmoothingEnabled = false;
        ctx.globalAlpha = 1;
        ctx.lineCap = 'round';
        ctx.lineJoin = 'round';
        baseAlpha = 1; inkW = 0; opaque = false; pTex = -1;
        break;
      }
      case 17:
        if (outer.length) {
          ctx.globalCompositeOperation = 'source-over';
          [ctx, baseAlpha, inkW, inkC] = outer.pop();
          opaque = false; pTex = -1;
        }
        break;
      case 18: {
        const cv = chunks.get(U[i]);
        if (cv) ctx.drawImage(cv, F[i + 1], F[i + 2], cv.width / base.a, cv.height / base.d);
        i += 3;
        break;
      }
      case 19: {
        const cv = chunks.get(U[i++]);
        if (cv) { chunks.delete(U[i - 1]); if (spareChunks.length < 64) spareChunks.push(cv); else freeCanvas(cv); }
        break;
      }
      case 21: {
        // a sprite's shadow: its silhouette laid from the feet across the ground
        const cv = silhouette(U[i]);
        const fr = U[i + 1], fw = U[i + 2], fh = U[i + 3], ax = F[i + 4], ay = F[i + 5], x = F[i + 6], y = F[i + 7], sc = F[i + 8], fl = U[i + 9];
        const shx = F[i + 10], shy = F[i + 11], a = F[i + 12];
        i += 13;
        if (!cv) break;
        const sx = fr & 0xffff, sy = fr >>> 16; // the frame's place, packed by the game
        const ga = ctx.globalAlpha;
        ctx.globalAlpha = ga * a;
        ctx.setTransform(base);
        ctx.transform(fl & 1 ? -1 : 1, 0, -shx, -shy, x, y);
        ctx.drawImage(cv, sx, sy, fw, fh, -ax * sc, -ay * sc, fw * sc, fh * sc);
        ctx.setTransform(base);
        ctx.globalAlpha = ga;
        break;
      }
      // 0 lays over, 1 erases, 2 adds light, 3 tints (`Canvas::erase`,
      // `additive`, `multiply`)
      case 20: { const m = U[i++]; ctx.globalCompositeOperation = m === 1 ? 'destination-out' : m === 2 ? 'lighter' : m === 3 ? 'multiply' : 'source-over'; break; }
      case 23: {
        // a soft-edged ellipse: a circle's radial fade, stretched
        const x = F[i], y = F[i + 1], rx = F[i + 2], ry = F[i + 3], c = U[i + 4];
        i += 5;
        if (rx <= 0 || ry <= 0) break;
        soft(ctx, 1, c, ((c & 255) / 255) * ctx.globalAlpha, x, y, rx, ry);
        break;
      }
      case 24: {
        const L = { x: F[i], y: F[i + 1], r: F[i + 2], a: F[i + 3] };
        i += 8;
        // one inside another, or inside a chunk, is drawn plainly
        if (lens || outer.length) { lensSkip++; break; }
        const cx = L.x * base.a + base.e, cy = L.y * base.d + base.f, rr = L.r * base.a;
        const X0 = Math.max(0, Math.floor(cx - rr) - 1), Y0 = Math.max(0, Math.floor(cy - rr) - 1);
        const W = Math.min(ctx.canvas.width, Math.ceil(cx + rr) + 1) - X0, H = Math.min(ctx.canvas.height, Math.ceil(cy + rr) + 1) - Y0;
        const g = W > 0 && H > 0 ? lensLayer(W, H) : null;
        if (!g) { lensSkip++; break; }
        g.drawImage(ctx.canvas, X0, Y0, W, H, 0, 0, W, H);
        lens = { X0, Y0, W, H, paths: lensPaths(cx, cy, rr), a: Math.max(0, Math.min(1, L.a)) };
        break;
      }
      case 25: {
        if (lensSkip > 0) { lensSkip--; break; }
        if (!lens) break;
        const { X0, Y0, W, H, paths, a } = lens, rim = (1 + a) / 2;
        ctx.save();
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        ctx.globalCompositeOperation = 'source-over';
        // the whole circle halfway to the player's strength, then its middle
        // all the way: what is in front shows (1 + a) / 2 at the rim, a within
        ctx.clip(paths[0]);
        ctx.globalAlpha = 1 - rim;
        ctx.drawImage(lensCv, 0, 0, W, H, X0, Y0, W, H);
        ctx.clip(paths[1]);
        ctx.globalAlpha = 1 - a / rim;
        ctx.drawImage(lensCv, 0, 0, W, H, X0, Y0, W, H);
        ctx.restore();
        lens = null;
        break;
      }
      // (the end of one circle and the start of the next, made one)
      case 26: break;
      default:
        console.warn('bad draw op', op, 'at', i - 1);
        if (batch) flush();
        return;
    }
  }
  if (batch) flush();
  if (lbatch) lflush();
  ctx.globalAlpha = 1;
}
// Soft rounds of light, mist and smoke: dozens a frame, in few colours. A
// gradient made afresh for each was a quarter of all the drawing, so each
// colour's is made once, small, at full strength, on one sheet, and put down
// from there at the size and strength wanted.
const SOFT = 64, SOFT_ACROSS = 8;
const softs = new Map();
let softCv = null, softG = null;
function soft(ctx, kind, c, a, x, y, rx, ry) {
  // (to the palette's own fineness: five bits a channel)
  const rgb = (c & 0xf8f8f800) >>> 0, key = rgb + kind;
  let n = softs.get(key);
  if (n === undefined) {
    if (!softCv) { softCv = document.createElement('canvas'); softCv.width = softCv.height = SOFT * SOFT_ACROSS; softG = ctxOrRoom(softCv) || nowhere; }
    if (softs.size >= SOFT_ACROSS * SOFT_ACROSS) softs.clear();
    n = softs.size;
    softs.set(key, n);
    const X = (n % SOFT_ACROSS) * SOFT, Y = Math.floor(n / SOFT_ACROSS) * SOFT, h = SOFT / 2;
    // (a clear pixel all round, so that none bleeds into the next)
    const g = softG.createRadialGradient(X + h, Y + h, 0, X + h, Y + h, h - 1);
    g.addColorStop(0, rgbA(c, 1));
    if (kind) g.addColorStop(0.45, rgbA(c, 0.75));
    g.addColorStop(1, rgbA(c, 0));
    softG.clearRect(X, Y, SOFT, SOFT);
    softG.fillStyle = g;
    softG.fillRect(X, Y, SOFT, SOFT);
  }
  const ga = ctx.globalAlpha, k = SOFT / (SOFT - 2);
  ctx.globalAlpha = Math.max(0, Math.min(1, a));
  ctx.imageSmoothingEnabled = true;
  ctx.drawImage(softCv, (n % SOFT_ACROSS) * SOFT, Math.floor(n / SOFT_ACROSS) * SOFT, SOFT, SOFT, x - rx * k, y - ry * k, rx * 2 * k, ry * 2 * k);
  ctx.imageSmoothingEnabled = false;
  ctx.globalAlpha = ga;
}
// The circle of transparency: the copy of what is under it, and its edge,
// stepped on whole art pixels like everything else, made again only when the
// circle moves.
let lensCv = null, lensG = null, lensKey = '', lensP = null;
function lensLayer(w, h) {
  if (!lensCv) lensCv = document.createElement('canvas');
  if (lensCv.width < w || lensCv.height < h || !lensG) {
    lensCv.width = Math.max(lensCv.width, w); lensCv.height = Math.max(lensCv.height, h);
    lensG = ctxOrRoom(lensCv);
    // (the world's canvas has nothing see-through: each copy covers the last)
    if (lensG) lensG.imageSmoothingEnabled = false;
  }
  return lensG;
}
function lensRing(cx, cy, rr) {
  // a stepped circle: down its right edge row by row, up its left
  const right = [], left = [];
  for (let j = Math.floor(cy - rr); j <= Math.ceil(cy + rr); j++) {
    const dy = j + 0.5 - cy;
    if (Math.abs(dy) >= rr) continue;
    const hw = Math.sqrt(rr * rr - dy * dy);
    const xl = Math.round(cx - hw), xr = Math.round(cx + hw);
    if (xr <= xl) continue;
    right.push([xr, j], [xr, j + 1]);
    left.push([xl, j + 1], [xl, j]);
  }
  return right.concat(left.reverse());
}
function lensPaths(cx, cy, rr) {
  const key = `${Math.round(cx * 4)}|${Math.round(cy * 4)}|${rr.toFixed(1)}`;
  if (key === lensKey) return lensP;
  lensKey = key;
  const path = (pts) => { const p = new Path2D(); if (pts.length) { p.moveTo(pts[0][0], pts[0][1]); for (let k = 1; k < pts.length; k++) p.lineTo(pts[k][0], pts[k][1]); p.closePath(); } return p; };
  lensP = [path(lensRing(cx, cy, rr)), path(lensRing(cx, cy, Math.min(rr - 2, rr * 0.82)))];
  return lensP;
}
// ------------------------------------------------------------------ VGA look
// Textures and the 256-colour palette come from Rust (src/tex.rs).
const patterns = [];
// baked character atlases (id -> canvas), handed over by Rust as they are baked
const atlases = new Map();
// each atlas as one flat shade, for shadows (made when first wanted)
const silhouettes = new Map();
function silhouette(id) {
  let s = silhouettes.get(id);
  if (s) return s;
  const cv = atlases.get(id);
  if (!cv) return null;
  s = document.createElement('canvas');
  s.width = cv.width; s.height = cv.height;
  const g = ctx2d(s);
  if (!g) { freeCanvas(s); return null; } // no room: no shadow
  g.drawImage(cv, 0, 0);
  g.globalCompositeOperation = 'source-in';
  g.fillStyle = '#0a0816';
  g.fillRect(0, 0, s.width, s.height);
  silhouettes.set(id, s);
  return s;
}
function dropAtlas(id) {
  freeCanvas(atlases.get(id)); atlases.delete(id);
  freeCanvas(silhouettes.get(id)); silhouettes.delete(id);
}
// another game is loaded: all that was drawn for the last one goes
function dropDrawn() {
  for (const id of [...atlases.keys()]) dropAtlas(id);
  freeSpare();
  for (const cv of chunks.values()) freeCanvas(cv);
  chunks.clear();
}
function addAtlas(id, w, h, data) {
  dropAtlas(id);
  const cv = document.createElement('canvas');
  cv.width = w; cv.height = h;
  // a view of the bytes, not a copy: putImageData copies them itself
  const px = data instanceof Uint8ClampedArray ? data : new Uint8ClampedArray(data.buffer, data.byteOffset, w * h * 4);
  const g = ctxOrRoom(cv);
  if (!g) { freeCanvas(cv); return; }
  g.putImageData(new ImageData(px, w, h), 0, 0);
  atlases.set(id, cv);
}
window.brodilkaAddAtlas = addAtlas;
function pollAtlases() {
  for (;;) {
    const id = ex.atlas_next();
    if (id < 0) break;
    const w = ex.atlas_w(), h = ex.atlas_h();
    // straight from the wasm memory: put down before anything can grow it
    addAtlas(id, w, h, new Uint8ClampedArray(mem(), ex.atlas_ptr(), w * h * 4));
  }
  for (;;) { const id = ex.atlas_evicted(); if (id < 0) break; dropAtlas(id); }
}
let lut = null;
function initArt(texs, pal) {
  patterns.length = 0;
  for (const t of texs) {
    const cv = document.createElement('canvas');
    cv.width = t.w; cv.height = t.h;
    ctx2d(cv).putImageData(new ImageData(new Uint8ClampedArray(t.data), t.w, t.h), 0, 0);
    patterns.push(lctx.createPattern(cv, 'repeat'));
  }
  // 32x32x32 lookup from RGB to the nearest palette colour, laid out 1024x32
  lut = new Uint8Array(1024 * 32 * 4);
  for (let r = 0; r < 32; r++) for (let g = 0; g < 32; g++) for (let b = 0; b < 32; b++) {
    const R = r * 8 + 4, G = g * 8 + 4, B = b * 8 + 4;
    let best = 0, bd = 1e9;
    for (let k = 0; k < 256; k++) {
      const dr = R - pal[k * 3], dg = G - pal[k * 3 + 1], db = B - pal[k * 3 + 2];
      const d = dr * dr * 3 + dg * dg * 4 + db * db * 2;
      if (d < bd) { bd = d; best = k; }
    }
    const o = (r * 1024 + b * 32 + g) * 4;
    lut[o] = pal[best * 3]; lut[o + 1] = pal[best * 3 + 1]; lut[o + 2] = pal[best * 3 + 2]; lut[o + 3] = 255;
  }
  if (gl) glSetup();
}
window.brodilkaInitArt = initArt;
let glQuant = null, glProg = null, glSrc = null, glLut = null, glBayer = null, glArt = null, glFbo = null, glU = null, glSize = '';
function glShader(type, src) {
  const sh = gl.createShader(type);
  gl.shaderSource(sh, src);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh));
  return sh;
}
function glTex(filter, wrap) {
  const t = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, t);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, wrap);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, wrap);
  return t;
}
function glSetup() {
  const vs = 'attribute vec2 p; void main(){ gl_Position = vec4(p, 0.0, 1.0); }';
  // a light ordered dither, then snap to the 256-colour palette through the
  // LUT. The palette is fitted to the art (src/tex.rs), so flat ground lands
  // on one colour and stays a clean cluster: the dither only shows as a
  // fine checker where a light or shade falls off between two tones.
  // This is done once for each art pixel, into a texture the size of the art
  // buffer (`glArt`), not again for each of the screen's millions.
  const prec = `#ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    `;
  const quant = prec + `uniform sampler2D src; uniform sampler2D lut; uniform sampler2D bay; uniform vec2 size;
    void main(){
      vec2 px = floor(gl_FragCoord.xy);
      vec3 c = texture2D(src, (px + 0.5) / size).rgb * 255.0;
      float o = (texture2D(bay, (px + 0.5) / 4.0).r * 255.0 / 16.0 / 16.0 - 0.47) * 6.0;
      vec3 q = floor(clamp(c + o, 0.0, 255.0) / 8.0);
      gl_FragColor = vec4(texture2D(lut, vec2((q.b * 32.0 + q.g + 0.5) / 1024.0, (q.r + 0.5) / 32.0)).rgb, 1.0);
    }`;
  // Then it is blown up to the screen.
  // Rows are 1.2× taller than columns, so they don't land on whole screen
  // pixels: the last screen pixel of a row blends into the next one.
  // Each screen pixel finds its art pixel from gl_FragCoord in exact steps of
  // `k` (artK across, artK x ASPECT down), the same grid the 2D path and the
  // text overlay use. highp matters: iPhone and iPad GPUs really run mediump
  // as 16-bit floats, too coarse to place a pixel on a 2000+ pixel wide
  // screen, so edges wandered and art pixels came out 6, 7 or 8 wide.
  const fs = prec + `uniform sampler2D art; uniform vec2 size; uniform vec2 k; uniform float top;
    vec3 at(vec2 px){ return texture2D(art, (px + 0.5) / size).rgb; }
    void main(){
      vec2 t = vec2(gl_FragCoord.x, top - gl_FragCoord.y) / k;
      vec2 px = floor(t);
      float d = (fract(t.y) - 0.5) * k.y;
      float edge = k.y * 0.5 - 0.5;
      vec3 c = at(px);
      if (d > edge) c = mix(c, at(px + vec2(0.0, 1.0)), clamp((d - edge) * 0.5, 0.0, 0.5));
      else if (d < -edge) c = mix(c, at(px - vec2(0.0, 1.0)), clamp((-edge - d) * 0.5, 0.0, 0.5));
      gl_FragColor = vec4(c, 1.0);
    }`;
  const program = (frag) => {
    const p = gl.createProgram();
    gl.attachShader(p, glShader(gl.VERTEX_SHADER, vs));
    gl.attachShader(p, glShader(gl.FRAGMENT_SHADER, frag));
    gl.bindAttribLocation(p, 0, 'p');
    gl.linkProgram(p);
    return p;
  };
  glQuant = program(quant);
  glProg = program(fs);
  const buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  glSrc = glTex(gl.NEAREST, gl.CLAMP_TO_EDGE);
  glLut = glTex(gl.NEAREST, gl.CLAMP_TO_EDGE);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1024, 32, 0, gl.RGBA, gl.UNSIGNED_BYTE, lut);
  glBayer = glTex(gl.NEAREST, gl.REPEAT);
  const bay = new Uint8Array([0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map((v) => v * 16));
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.LUMINANCE, 4, 4, 0, gl.LUMINANCE, gl.UNSIGNED_BYTE, bay);
  glArt = glTex(gl.NEAREST, gl.CLAMP_TO_EDGE);
  glFbo = gl.createFramebuffer();
  glSize = '';
  gl.useProgram(glQuant);
  gl.uniform1i(gl.getUniformLocation(glQuant, 'src'), 0);
  gl.uniform1i(gl.getUniformLocation(glQuant, 'lut'), 1);
  gl.uniform1i(gl.getUniformLocation(glQuant, 'bay'), 2);
  gl.useProgram(glProg);
  gl.uniform1i(gl.getUniformLocation(glProg, 'art'), 0);
  glU = { qsize: gl.getUniformLocation(glQuant, 'size'), size: gl.getUniformLocation(glProg, 'size'), k: gl.getUniformLocation(glProg, 'k'), top: gl.getUniformLocation(glProg, 'top') };
}
function glPresent(lw, lh) {
  gl.activeTexture(gl.TEXTURE1);
  gl.bindTexture(gl.TEXTURE_2D, glLut);
  gl.activeTexture(gl.TEXTURE2);
  gl.bindTexture(gl.TEXTURE_2D, glBayer);
  gl.activeTexture(gl.TEXTURE0);
  const fresh = glSize !== `${lw}x${lh}`;
  if (fresh) {
    glSize = `${lw}x${lh}`;
    gl.bindTexture(gl.TEXTURE_2D, glArt);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, lw, lh, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
  }
  gl.bindFramebuffer(gl.FRAMEBUFFER, glFbo);
  if (fresh) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, glArt, 0);
  // the world, art pixel by art pixel, onto the palette
  gl.bindTexture(gl.TEXTURE_2D, glSrc);
  if (fresh) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, low);
  else gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, low);
  gl.viewport(0, 0, lw, lh);
  gl.useProgram(glQuant);
  gl.uniform2f(glU.qsize, lw, lh);
  gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  // and that, blown up, onto the screen
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.bindTexture(gl.TEXTURE_2D, glArt);
  gl.viewport(0, 0, canvas.width, canvas.height);
  gl.useProgram(glProg);
  gl.uniform2f(glU.size, lw, lh);
  gl.uniform2f(glU.k, artK, artK * ASPECT);
  gl.uniform1f(glU.top, canvas.height);
  gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
}
// overhead text is drawn at art resolution with a small pixel-ish font
// ------------------------------------------------------------------ interface art from Rust
let font = null; // { img, adv, tints: Map }
let faces = null; // the sheet of tellers' portraits
function uiImg(i) {
  const w = ex.ui_img_w(i), h = ex.ui_img_h(i);
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(mem(), ex.ui_img_ptr(i), w * h * 4).slice(), w, h), 0, 0);
  return c;
}
function initUiArt() {
  const root = document.documentElement.style;
  const icons = uiImg(0);
  root.setProperty('--icons', `url(${icons.toDataURL()})`);
  root.setProperty('--icons-w', `${icons.width}px`);
  root.setProperty('--icons-h', `${icons.height}px`);
  root.setProperty('--panel', `url(${uiImg(1).toDataURL()})`);
  root.setProperty('--frame', `url(${uiImg(2).toDataURL()})`);
  document.body.classList.add('painted');
  font = { img: uiImg(3), adv: new Uint8Array(mem(), ex.font_adv_ptr(), 95).slice(), tints: new Map() };
  // the tellers' portraits, side by side (bake/faces.rs)
  if (ex.ui_img_count && ex.ui_img_count() > 4) faces = uiImg(4);
  // toolbar icons replace the emoji, in toolbar order
  document.querySelectorAll('#bar button').forEach((b, k) => {
    const sp = b.querySelector('span');
    if (sp) { sp.textContent = ''; sp.appendChild(icon(k)); }
  });
}
function icon(k) {
  const i = document.createElement('i');
  i.className = 'ico';
  i.style.backgroundPosition = `${-(k % 16) * 48}px ${-Math.floor(k / 16) * 48}px`;
  return i;
}
function fontTint(color) {
  let t = font.tints.get(color);
  if (!t) {
    t = document.createElement('canvas');
    t.width = font.img.width; t.height = font.img.height;
    const g = t.getContext('2d');
    g.drawImage(font.img, 0, 0);
    g.globalCompositeOperation = 'source-in';
    g.fillStyle = color;
    g.fillRect(0, 0, t.width, t.height);
    font.tints.set(color, t);
  }
  return t;
}
function fontWidth(s) {
  let w = 0;
  for (let i = 0; i < s.length; i++) {
    const k = s.charCodeAt(i) - 32;
    w += font.adv[k >= 0 && k < 95 ? k : 31];
  }
  return Math.max(0, w - 1);
}
// split `s` at spaces into lines no wider than `max` font pixels
function fontWrap(s, max) {
  if (fontWidth(s) <= max) return [s];
  const out = [];
  let cur = '';
  for (const word of s.split(' ')) {
    const t = cur ? cur + ' ' + word : word;
    if (cur && fontWidth(t) > max) { out.push(cur); cur = word; } else cur = t;
  }
  if (cur) out.push(cur);
  return out;
}
function fontDraw(c, s, x, y, color) {
  const t = fontTint(color);
  for (let i = 0; i < s.length; i++) {
    let k = s.charCodeAt(i) - 32;
    if (k < 0 || k >= 95) k = 31;
    c.drawImage(t, k * 6, 0, 6, 9, x, y, 6, 9);
    x += font.adv[k];
  }
}
function drawTexts(c, texts) {
  c.setTransform(1, 0, 0, 1, 0, 0);
  if (font) {
    const lw = c.canvas.width;
    for (const [str, x, y, size, align, outline, fill, alpha] of texts) {
      c.globalAlpha = alpha;
      const cx = x / pix;
      // centred text over something on screen (speech, names) is wrapped
      // to the screen's width and kept inside its edges
      const keep = align === 0 && cx >= 0 && cx <= lw;
      const lines = keep ? fontWrap(str, lw - 6) : [str];
      for (let li = 0; li < lines.length; li++) {
        const s = lines[li];
        const w = fontWidth(s);
        let X = Math.round(cx - (align === 0 ? w / 2 : 0));
        if (keep) X = Math.max(3, Math.min(lw - 3 - w, X));
        const Y = Math.round(y / pix) - 4 - (lines.length - 1 - li) * 10;
        if ((outline & 255) > 0) {
          const o = col(outline);
          for (const [dx, dy] of [[-1, 0], [1, 0], [0, -1], [0, 1], [1, 1]]) fontDraw(c, s, X + dx, Y + dy, o);
        }
        fontDraw(c, s, X, Y, fill);
      }
    }
    c.globalAlpha = 1;
    return;
  }
  c.textBaseline = 'middle';
  c.lineJoin = 'round';
  for (const [s, x, y, size, align, outline, fill, alpha] of texts) {
    const px = Math.round(Math.max(8, Math.min(10, size / pix * 0.7)));
    c.globalAlpha = alpha;
    c.font = `bold ${px}px "Courier New", Courier, monospace`;
    c.textAlign = align === 0 ? 'center' : 'left';
    const X = Math.round(x / pix), Y = Math.round(y / pix);
    if ((outline & 255) > 0) { c.strokeStyle = col(outline); c.lineWidth = 2; c.strokeText(s, X, Y); }
    c.fillStyle = fill;
    c.fillText(s, X, Y);
  }
  c.globalAlpha = 1;
}
// Low-resolution "VGA" buffer (~320 pixels across), scaled up with nearest-neighbour.
let pix = 1, artK = 1, textsWere = '';
function present(U, F, S) {
  const lw = Math.ceil(canvas.width / artK), lh = Math.ceil(canvas.height / (artK * ASPECT));
  if (low.width !== lw || low.height !== lh) { low.width = lw; low.height = lh; }
  const tkey = `${lw}x${lh}x${artK}x${dpr}`;
  if (txt.dataset.k !== tkey) {
    txt.dataset.k = tkey;
    txt.width = lw; txt.height = lh;
    // the same art grid as the world (it may run a few pixels off the edge)
    txt.style.width = `${(lw * artK) / dpr}px`;
    txt.style.height = `${(lh * artK * ASPECT) / dpr}px`;
  }
  lctx.setTransform(1 / pix, 0, 0, 1 / pix, 0, 0);
  lctx.imageSmoothingEnabled = false;
  const texts = [];
  replay(lctx, U, F, S, texts);
  if (gl && glProg) glPresent(lw, lh);
  else if (ctx) { ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.imageSmoothingEnabled = false; ctx.drawImage(low, 0, 0, lw, lh, 0, 0, lw * artK, lh * artK * ASPECT); }
  // (words that stand as they stood are left alone: this layer lies over the
  // whole screen, and touching it has the browser lay it down afresh)
  const said = fineMouse || !font ? '' : tkey + JSON.stringify(texts);
  if (said && said === textsWere) return;
  textsWere = said;
  tctx.setTransform(1, 0, 0, 1, 0, 0);
  tctx.clearRect(0, 0, lw, lh);
  drawTexts(tctx, texts);
  drawCursor(tctx);
}

// ------------------------------------------------------------------ Pagan's direction cursor
// With a mouse, the pointer is an arrow pointing away from the avatar. Like
// Pagan's, it comes in three lengths: short (careful step), medium (walk) and
// long (run), set by how far the pointer is from the avatar. Each is hand-drawn
// pixel art: an ember broadhead on an ash shaft with bone-and-blood fletching,
// lit from above, outlined in soot and casting a small shadow. While a spell,
// tool or skill waits for a target, the arrow gives way to a smouldering
// reticle, and over the windows the mouse is a small arrow of the same make.
const fineMouse = window.matchMedia && matchMedia('(pointer: fine)').matches;
let mouseAt = null;
let aiming = false;
if (fineMouse) document.body.classList.add('arrowcursor');
const CUR_PAL = {
  a: [255, 170, 70], b: [214, 86, 30], c: [120, 32, 14], y: [255, 226, 140], // ember head
  s: [196, 156, 98], t: [98, 66, 36], // ash shaft and nock
  f: [232, 222, 196], g: [150, 136, 110], r: [200, 40, 32], q: [120, 20, 18], // fletching
};
// pointing east; the tip, the hotspot, is the last pixel of the middle row
const CUR_E = [
  ['ba......', '.baa....', '.baaaa..', 'tcbbbbby', '.cbccc..', '.ccc....', 'cc......'],
  ['......ba......', 'rf.....baa....', '.rff...baaaa..', 'tssssstcbbbbby', '.qgg...cbccc..', 'qg.....ccc....', '......cc......'],
  ['..........ba......', 'rff........baa....', '.rfff......baaaa..', 'tssssssssstcbbbbby', '.qggg......cbccc..', 'qgg........ccc....', '..........cc......'],
];
// pointing south-east; the tip is the bottom-right pixel
const CUR_SE = [
  ['t..ba...', '.s.ba...', '..caa...', 'cccbaa..', 'ccccba..', '...ccby.', '.....cy.', '.......y'],
  ['trr.........', 'qsff........', 'qgsf........', '.ggs........', '....s..ba...', '.....s.ba...', '......caa...', '....cccbaa..', '....ccccba..', '.......ccby.', '.........cy.', '...........y'],
  ['trr...........', 'qsff..........', 'qgsff.........', '.ggs..........', '..g.s.........', '.....s........', '......s..ba...', '.......s.ba...', '........caa...', '......cccbaa..', '......ccccba..', '.........ccby.', '...........cy.', '.............y'],
];
function curParse(rows) {
  const m = new Map();
  rows.forEach((r, y) => [...r].forEach((ch, x) => { if (ch !== '.') m.set(`${x},${y}`, ch); }));
  return m;
}
// turned and mirrored so the light still falls from above
function curMap(m, f) {
  const o = new Map();
  for (const [k, ch] of m) { const [x, y] = k.split(',').map(Number); const [X, Y] = f(x, y); o.set(`${X},${Y}`, ch); }
  return o;
}
const curFlipX = (m) => curMap(m, (x, y) => [-x, y]);
const curFlipY = (m) => curMap(m, (x, y) => [x, -y]);
const curRotN = (m) => curMap(m, (x, y) => [y, -x]);
// a sprite: the art, a soot outline and a shadow; hot is where the art's
// pixel at hx,hy (in the mask's own coordinates) lands in the canvas
function curSprite(m, hx, hy, scale = 1) {
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
  for (const k of m.keys()) {
    const [x, y] = k.split(',').map(Number);
    x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y);
  }
  const w = x1 - x0 + 4, h = y1 - y0 + 4;
  const ox = 1 - x0, oy = 1 - y0;
  const px = new Uint8ClampedArray(w * h * 4);
  const put = (x, y, r, g, b, a) => { const i = ((y + oy) * w + x + ox) * 4; px[i] = r; px[i + 1] = g; px[i + 2] = b; px[i + 3] = a; };
  const edge = new Set();
  for (const k of m.keys()) {
    const [x, y] = k.split(',').map(Number);
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) if (!m.has(`${x + dx},${y + dy}`)) edge.add(`${x + dx},${y + dy}`);
  }
  for (const k of [...m.keys(), ...edge]) { const [x, y] = k.split(',').map(Number); put(x + 1, y + 1, 0, 0, 0, 110); }
  for (const k of edge) { const [x, y] = k.split(',').map(Number); put(x, y, 18, 12, 8, 255); }
  for (const [k, ch] of m) { const [x, y] = k.split(',').map(Number); const p = CUR_PAL[ch]; put(x, y, p[0], p[1], p[2], 255); }
  const cv = document.createElement('canvas');
  cv.width = w * scale; cv.height = h * scale;
  const c = cv.getContext('2d');
  const one = document.createElement('canvas');
  one.width = w; one.height = h;
  one.getContext('2d').putImageData(new ImageData(px, w, h), 0, 0);
  c.imageSmoothingEnabled = false;
  c.drawImage(one, 0, 0, w * scale, h * scale);
  return { cv, hx: hx + ox, hy: hy + oy };
}
function curTip(m, score) {
  let best = null, bs = -Infinity;
  for (const k of m.keys()) { const [x, y] = k.split(',').map(Number); const s = score(x, y); if (s > bs) { bs = s; best = [x, y]; } }
  return best;
}
// CUR_ARROWS[length][direction], directions as atan2 gives them in eighths:
// 0 east, 1 south-east, 2 south … 7 north-east (y runs down)
const CUR_ARROWS = [0, 1, 2].map((len) => {
  const e = curParse(CUR_E[len]), se = curParse(CUR_SE[len]);
  const turns = [e, se, curFlipY(curRotN(e)), curFlipX(se), curFlipX(e), curFlipX(curRotN(se)), curRotN(e), curRotN(se)];
  // the tip is the pixel furthest along each direction
  return turns.map((m, d) => {
    const a = d * Math.PI / 4, ux = Math.cos(a), uy = Math.sin(a);
    const [hx, hy] = curTip(m, (x, y) => x * ux + y * uy + 1e-3 * (y * ux - x * uy));
    return curSprite(m, hx, hy);
  });
});
// the reticle, in two frames: its pins draw in and out
function curReticle(p) {
  const m = new Map();
  for (let y = -9; y <= 9; y++) for (let x = -9; x <= 9; x++) {
    if (Math.abs(Math.hypot(x, y) - 4.5) < 0.5 && Math.min(Math.abs(x), Math.abs(y)) > 0) m.set(`${x},${y}`, x + y < -1 ? 'a' : x + y > 1 ? 'c' : 'b');
  }
  for (const s of [-1, 1]) for (let r = 6 + p; r < 8 + p; r++) {
    const ch = r === 6 + p ? 'y' : 'b';
    m.set(`${s * r},0`, ch); m.set(`0,${s * r}`, ch);
  }
  m.set('0,0', 'y');
  return curSprite(m, 0, 0);
}
const CUR_RETICLE = [curReticle(0), curReticle(1)];
// over the windows: a small north-west arrow, as a CSS cursor (crisp at 1x and 2x)
(function uiCursor() {
  if (!fineMouse) return;
  try {
    const m = curFlipX(curRotN(curParse(CUR_SE[1])));
    const [hx, hy] = curTip(m, (x, y) => -x - y);
    const s1 = curSprite(m, hx, hy, 2), s2 = curSprite(m, hx, hy, 4);
    const u1 = s1.cv.toDataURL(), u2 = s2.cv.toDataURL();
    const X = s1.hx * 2, Y = s1.hy * 2;
    const st = document.createElement('style');
    const sel = 'body.arrowcursor, body.arrowcursor button, body.arrowcursor a, body.arrowcursor [role=button]';
    st.textContent = `${sel} { cursor: url(${u1}) ${X} ${Y}, auto; }\n`
      + `${sel} { cursor: -webkit-image-set(url(${u1}) 1x, url(${u2}) 2x) ${X} ${Y}, auto; }\n`
      + `${sel} { cursor: image-set(url(${u1}) 1x, url(${u2}) 2x) ${X} ${Y}, auto; }\n`
      + 'body.arrowcursor input, body.arrowcursor textarea { cursor: text; }\n'
      + 'body.arrowcursor #c { cursor: none; }';
    document.head.appendChild(st);
  } catch (_) { /* the system's arrow will do */ }
})();
function drawCursor(c) {
  if (Studio.on || !fineMouse || !mouseAt || !ex || !ex.avatar_sx || !$('create').classList.contains('hidden')) return;
  const mx = mouseAt[0], my = mouseAt[1];
  const X = Math.round(mx / pix), Y = Math.round(my / pix);
  c.setTransform(1, 0, 0, 1, 0, 0);
  if (aiming) {
    const s = CUR_RETICLE[Math.floor(performance.now() / 320) % 2];
    c.drawImage(s.cv, X - s.hx, Y - s.hy);
    return;
  }
  const ax = ex.avatar_sx(), ay = ex.avatar_sy();
  const dx = mx - ax, dy = my - ay;
  const d = Math.hypot(dx, dy);
  // eight directions, as the avatar can face
  const dir = ((Math.round(Math.atan2(dy, dx) / (Math.PI / 4)) % 8) + 8) % 8;
  const len = d < 50 ? 0 : d < 140 ? 1 : 2;
  const s = CUR_ARROWS[len][dir];
  c.drawImage(s.cv, X - s.hx, Y - s.hy);
}
window.brodilkaReplay = replay;
window.brodilkaPresent = present;

// ------------------------------------------------------------------ wasm bridge
function mem() { return ex.memory.buffer; }
function readStr(ptr, len) { return dec.decode(new Uint8Array(mem(), ptr, len)); }
function writeIn(s) {
  const b = enc.encode(s);
  new Uint8Array(mem(), ex.inbuf(), b.length).set(b);
  return b.length;
}
function outStr(len) { return readStr(ex.out_ptr(), len); }
// hand a world pack's text to the core: 'pack_check' reads it, 'pack_set' uses it
function packCall(fn, text) {
  const b = enc.encode(text);
  const ptr = ex.pack_buf(b.length);
  new Uint8Array(mem(), ptr, b.length).set(b);
  return JSON.parse(outStr(ex[fn](b.length)));
}
function lsGet(k) { try { return localStorage.getItem(k); } catch (_) { return null; } }
function lsSet(k, v) { try { localStorage.setItem(k, v); return true; } catch (_) { return false; } }
function lsDel(k) { try { localStorage.removeItem(k); } catch (_) { /* storage may be unavailable */ } }

// ------------------------------------------------------------------ the world
// The Waning North is the only world: its pack (web/packs/waning-north.toml)
// is fetched fresh at each start, and the last copy is kept for offline play.
// The tropics, the desert and the Void are realms within it, reached by its
// moongates.
let packInfo = null;
const WORLD_FILE = 'waning-north.toml';
const PACK_CACHE = 'brodilka.pack.cache';
async function packSource() {
  try {
    const r = await fetch('packs/' + WORLD_FILE, { cache: 'no-cache' });
    if (r.ok) { const t = await r.text(); lsSet(PACK_CACHE, t); return t; }
  } catch (_) { /* offline */ }
  return lsGet(PACK_CACHE);
}
async function usePack() {
  const src = await packSource();
  if (src) {
    const r = packCall('pack_set', src);
    if (r.ok) {
      packInfo = r.pack;
      if (r.warnings.length) console.warn('World pack: ' + r.warnings.join('\n'));
    } else console.error('World pack not used: ' + r.error);
  }
  if (!packInfo) packInfo = JSON.parse(outStr(ex.pack_info()));
  if (packInfo.id !== 'brodilka') SAVE_KEY += '.' + packInfo.id;
  document.title = packInfo.subtitle ? `${packInfo.name} — ${packInfo.subtitle}` : packInfo.name;
  // (the logo has the name of our own world in it; another's is written out)
  if (packInfo.name !== 'The Waning North') document.querySelector('.create h1').textContent = packInfo.name;
  document.querySelector('.create .sub').textContent = packInfo.subtitle;
}
// ------------------------------------------------------------ decision server
// The councils of the towns, and the townsfolk near the player, may ask a
// decision server what to do (`server/`, `src/economy/council.rs`,
// `src/game/hearts.rs`). It is asked ahead, so the game never waits for it; and when it does not answer, or its
// day's allowance is used up, it is left alone for a while and the councils
// throw dice, as they do when there is none.
// where it is, for everybody: '' for none. (It answers only the game's own
// page, so a copy run elsewhere does not ask it)
const MIND_AT = location.hostname === 'mariuspaukste.github.io' ? 'https://brodilka.marius-paukshte.workers.dev/' : '';
const MIND_KEY = 'brodilka.mind'; // this device's own: an address, or 'off'
const mind = { until: 0, wait: 0, busy: false, folk: 0, council_hear: 0, hearts_hear: 0, fates_hear: 0, fate: 0, last: '' };
const mindAt = () => { const v = lsGet(MIND_KEY); return v === 'off' ? '' : v || MIND_AT; };
async function mindTick() {
  const at = mindAt();
  if (!at || !ex || !created || mind.busy || document.hidden || Date.now() < mind.until) return;
  // (the councils first; then what is settled once a day, for tomorrow; then,
  // now and then, the townsfolk near by)
  let n = ex.council_ask(), hear = 'council_hear';
  if (!n && ex.fates_ask && Date.now() >= mind.fate) [n, hear] = [ex.fates_ask(), 'fates_hear'];
  if (!n && ex.hearts_ask && Date.now() >= mind.folk) [n, hear] = [ex.hearts_ask(), 'hearts_hear'];
  if (!n) return;
  const body = outStr(n);
  mind.busy = true;
  let until = 0;
  try {
    // (as plain text: a browser need not ask leave first)
    const r = await fetch(at, { method: 'POST', body, headers: { 'Content-Type': 'text/plain' }, credentials: 'omit', signal: AbortSignal.timeout(20000) });
    const a = await r.json();
    // (a server put online before there were questions about people: it still
    // advises the councils)
    if (hear === 'hearts_hear' && r.status === 400) { mind.folk = Date.now() + 36e5; return; }
    if (hear === 'fates_hear' && r.status === 400) { mind.fate = Date.now() + 36e5; return; }
    if (!a.ok) { until = Math.min(+a.until || 0, Date.now() + 864e5); throw new Error(a.why || r.status); }
    // (a person's comes as `71_danger`: which, and in what case)
    // (and what a town would do about its neighbour as `e5`)
    const row = ([t, o]) => `${t.replace('_', ':')}:${Object.entries(o).map(([m, v]) => `${m}=${v}`).join(',')}`;
    const rows = Object.entries(a.towns || a.folk || a.fates || {}).map(row).concat(Object.entries(a.envoys || {}).map((e) => 'e' + row(e)));
    if (rows.length) mind[hear] += ex[hear](writeIn([a.day, ...rows].join(';').slice(0, 9000)));
    [mind.wait, mind.last] = [0, ''];
  } catch (e) {
    mind.last = String(e && e.message || e);
    mind.wait = Math.min(Math.max(10, mind.wait * 2), 120); // minutes: 10, 20, 40, …
    mind.until = until > Date.now() ? until : Date.now() + mind.wait * 60e3;
  } finally { mind.busy = false; }
}
setInterval(mindTick, 5000);
function mindSays() {
  const at = mindAt();
  if (!at) return `mind off: councils and townsfolk go by the dice (mind <address of a decision server>${MIND_AT ? ' | mind on' : ''})`;
  const rest = mind.until > Date.now();
  return `mind on · ${at} · ${rest ? `resting until ${new Date(mind.until).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })} (${mind.last}); the dice decide` : 'ready'} · ${mind.council_hear} councils and ${mind.hearts_hear} people advised, ${mind.fates_hear} fates settled${mind.folk > Date.now() || mind.fate > Date.now() ? ' (the server is an old one, and does not know all the questions)' : ''} (mind off | on | <address>)`;
}
function mindSet(v) {
  if (v === 'off') lsSet(MIND_KEY, 'off');
  else if (v === 'on') { if (lsGet(MIND_KEY) === 'off') lsDel(MIND_KEY); }
  else {
    let u = null;
    try { u = new URL(/^https?:/.test(v) ? v : 'https://' + v); } catch (_) { /* not an address */ }
    if (!u || (u.protocol !== 'https:' && !/^(localhost|127\.0\.0\.1)$/.test(u.hostname))) return '! mind on | off | https://…';
    lsSet(MIND_KEY, u.href);
  }
  Object.assign(mind, { until: 0, wait: 0, last: '' });
  return mindSays();
}
// ------------------------------------------------------------------ see-through
// The circle of transparency about the player (`src/render/see.rs`): its size
// (off, small, medium, large) and how much shows through inside it are kept
// here, on this device. The help window's See-through button steps its size;
// `seethrough` in the console sets either.
const SEE_KEY = 'brodilka.see';
const SEE_SIZES = [0, 1.6, 2.4, 3.4], SEE_NAMES = ['off', 'small', 'medium', 'large'];
let see = (() => {
  try { const v = JSON.parse(lsGet(SEE_KEY)); if (v && v.size >= 0 && v.size < 4 && v.show >= 0 && v.show <= 90) return v; } catch (_) { /* not set */ }
  return { size: 2, show: 30 };
})();
function applySee() { if (ex && ex.set_see) ex.set_see(SEE_SIZES[see.size], see.show / 100); }
function setSee(v) { see = v; lsSet(SEE_KEY, JSON.stringify(see)); applySee(); }
const seeLabel = () => `👁 See-through: ${SEE_NAMES[see.size]}`;
function cmd(s) {
  // the build studio's panel is web/studio.js
  if (s === 'studio') s = 'st:enter';
  if (s === 'seethrough') { setSee({ ...see, size: (see.size + 1) % 4 }); refreshUI(true); return; }
  // sound is the host's own (web/audio.js)
  if (s === 'sound') { if (typeof Sound !== 'undefined') Sound.toggle(); refreshUI(true); return; }
  // naming a pet: the host asks for the name
  if (s.startsWith('petname:')) {
    const n = window.prompt('What wilt thou call thy beast?');
    if (n && n.trim()) cmd(`pet:${s.slice(8)}:name:${n.replace(/[:|]/g, ' ').slice(0, 24)}`);
    return;
  }
  if (s === 'music') { if (typeof Sound !== 'undefined') Sound.toggleMusic(); refreshUI(true); return; }
  // the developer's console is the host's (see below)
  if (s === 'console') { ex.ui_cmd(writeIn('close')); refreshUI(true); conOpen(true); return; }
  ex.ui_cmd(writeIn(s));
  refreshUI(true);
  // a quest looked for: the map, with its star and the player both on it
  if (s.startsWith('seek:') && win.classList.contains('hidden')) {
    openBigMap();
    let star = null;
    try { star = (JSON.parse(outStr(ex.map_marks())).tales || []).at(-1); } catch (_) { /* no star, then */ }
    if (star) {
      const [, x, y] = star, dx = x - bmCx, dy = y - bmCy;
      const s1 = 0.7 * Math.min(window.innerWidth / (Math.abs(dx - dy) + 24), 2 * window.innerHeight / (Math.abs(dx + dy) + 48));
      bmCx = (bmCx + x) / 2; bmCy = (bmCy + y) / 2;
      bmS = Math.min(bmS, s1 * bmc.width / window.innerWidth);
      bmClamp();
      drawBigMap();
    }
  }
}
window.brodilkaCmd = cmd;

// ------------------------------------------------------------------ sizing
function resize() {
  dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = window.innerWidth, h = window.innerHeight;
  canvas.width = Math.round(w * dpr);
  canvas.height = Math.round(h * dpr);
  // shown at exactly the size it is drawn for: 100vw/100vh can differ from
  // innerWidth/innerHeight (Safari's toolbars), and the browser would then
  // resample the whole picture
  canvas.style.width = `${canvas.width / dpr}px`;
  canvas.style.height = `${canvas.height / dpr}px`;
  artK = Math.max(1, Math.round(canvas.width / 320));
  pix = artK / dpr;
  if (ex) { ex.resize(w, h / ASPECT); ex.set_pix(pix); applySee(); }
}
window.addEventListener('resize', resize);

// ------------------------------------------------------------------ minimap / radar
const radar = $('radar');
const rctx = radar.getContext('2d');
const mapCanvas = document.createElement('canvas');
let miniVer = -1;
// the minimap covers the whole map (the land and the Void below it), but
// shows only the realm the player is in; the big map keeps to that realm's
// rows. An older build without map_h was square.
function mapH() { return ex.map_h ? ex.map_h() : ex.map_w(); }
function realmRows() { return ex.realm_y0 ? [ex.realm_y0(), ex.realm_y1()] : [0, mapH()]; }
// and its columns: all of them but in Rome and China, which share their rows
function realmCols() { return ex.realm_x0 ? [ex.realm_x0(), ex.realm_x1()] : [0, ex.map_w()]; }
function buildMinimap() {
  const W = ex.map_w(), H = mapH();
  mapCanvas.width = W; mapCanvas.height = H;
  const data = new Uint8ClampedArray(mem(), ex.mini_ptr(), W * H * 4).slice();
  mapCanvas.getContext('2d').putImageData(new ImageData(data, W, H), 0, 0);
}
function drawRadar() {
  const R = radar.width, s = 2.6, px = ex.px(), py = ex.py();
  rctx.setTransform(1, 0, 0, 1, 0, 0);
  rctx.fillStyle = '#0a1a2a';
  rctx.fillRect(0, 0, R, R);
  // isometric projection matching the game view
  const a = s, b = s / 2, c = -s, d = s / 2;
  rctx.setTransform(a, b, c, d, R / 2 - (a * px + c * py), R / 2 - (b * px + d * py));
  rctx.imageSmoothingEnabled = false;
  rctx.drawImage(mapCanvas, 0, 0);
  const dots = outStr(ex.radar_dots()).split(';');
  for (const dstr of dots) {
    if (!dstr) continue;
    const k = dstr[0];
    const [x, y] = dstr.slice(1).split(',').map(Number);
    rctx.fillStyle = k === 'm' ? '#ff3a2a' : k === 'n' ? '#5aa0ff' : '#e8e0c0';
    if (k === 'q') { rctx.fillStyle = '#ffd040'; rctx.fillRect(x - 1.1, y - 1.1, 2.6, 2.6); continue; }
    rctx.fillRect(x - 0.5, y - 0.5, 1.2, 1.2);
  }
  const cx = ex.corpse_x();
  if (cx >= 0) { rctx.fillStyle = '#ffd040'; rctx.fillRect(cx - 1, ex.corpse_y() - 1, 2.2, 2.2); }
  rctx.setTransform(1, 0, 0, 1, 0, 0);
  rctx.fillStyle = '#fff';
  rctx.beginPath(); rctx.arc(R / 2, R / 2, 4, 0, Math.PI * 2); rctx.fill();
  rctx.strokeStyle = '#000'; rctx.lineWidth = 1.5; rctx.stroke();
}
radar.addEventListener('click', () => openBigMap());

// ------------------------------------------------------------------ the big map
// The whole land, drawn from the minimap the same way round as the game
// (north is up and to the right): pinch or scroll to zoom, drag to look
// about, tap somewhere to walk there.
const bm = $('bigmap'), bmc = $('bmc'), bctx = bmc.getContext('2d');
let bmOpen = false, bmS = 4, bmCx = 80, bmCy = 80;
const bmPtrs = new Map();
let bmPinch = null, bmTap = null;
function bmSize() {
  const d = Math.min(window.devicePixelRatio || 1, 2);
  bmc.width = Math.round(window.innerWidth * d);
  bmc.height = Math.round(window.innerHeight * d);
}
function bmFit() {
  // the realm drawn as a diamond is (W + its rows) wide and half that tall,
  // in tiles
  const [y0, y1] = realmRows(), [x0, x1] = realmCols();
  const S = (x1 - x0) + (y1 - y0);
  return Math.min(bmc.width / S, (2 * bmc.height) / S) * 0.94;
}
function bmClamp() {
  const fit = bmFit();
  bmS = Math.max(fit * 0.9, Math.min(fit * 14, bmS));
  const [y0, y1] = realmRows(), [x0, x1] = realmCols();
  bmCx = Math.max(x0, Math.min(x1, bmCx));
  bmCy = Math.max(y0, Math.min(y1, bmCy));
}
// tile -> screen, and back
function bmOrigin() {
  return [bmc.width / 2 - bmS * (bmCx - bmCy), bmc.height / 2 - (bmS / 2) * (bmCx + bmCy)];
}
function bmToScreen(x, y) { const [e, f] = bmOrigin(); return [bmS * (x - y) + e, (bmS / 2) * (x + y) + f]; }
function bmToTile(X, Y) {
  const [e, f] = bmOrigin();
  const u = (X - e) / bmS, v = ((Y - f) * 2) / bmS;
  return [(u + v) / 2, (v - u) / 2];
}
function openBigMap() {
  if (!created || bmOpen) return;
  bmOpen = true;
  bm.classList.remove('hidden');
  bmSize();
  bmCx = ex.px(); bmCy = ex.py();
  bmS = bmFit() * 3;
  bmClamp();
  drawBigMap();
}
function closeBigMap() { bmOpen = false; bm.classList.add('hidden'); bmPtrs.clear(); bmPinch = null; }
function drawBigMap() {
  if (!bmOpen) return;
  const c = bctx, d = bmc.width / window.innerWidth;
  c.setTransform(1, 0, 0, 1, 0, 0);
  c.fillStyle = '#0a1a2a';
  c.fillRect(0, 0, bmc.width, bmc.height);
  const [e, f] = bmOrigin();
  c.setTransform(bmS, bmS / 2, -bmS, bmS / 2, e, f);
  c.imageSmoothingEnabled = false;
  c.drawImage(mapCanvas, 0, 0);
  c.setTransform(1, 0, 0, 1, 0, 0);
  let marks = null;
  try { marks = JSON.parse(outStr(ex.map_marks())); } catch (_) { return; }
  // folk and creatures near the player, as on the radar
  for (const dstr of outStr(ex.radar_dots()).split(';')) {
    if (!dstr) continue;
    const [x, y] = dstr.slice(1).split(',').map(Number);
    const [X, Y] = bmToScreen(x, y);
    c.fillStyle = dstr[0] === 'q' ? '#ffd040' : dstr[0] === 'm' ? '#ff3a2a' : dstr[0] === 'n' ? '#5aa0ff' : '#e8e0c0';
    c.beginPath(); c.arc(X, Y, Math.max(1.5, bmS * 0.35) , 0, Math.PI * 2); c.fill();
  }
  // where the player is walking to, and their corpse
  if (marks.dest) {
    const [X, Y] = bmToScreen(marks.dest[0], marks.dest[1]);
    c.strokeStyle = '#fff0a0'; c.lineWidth = 2 * d;
    c.beginPath(); c.moveTo(X - 6 * d, Y - 6 * d); c.lineTo(X + 6 * d, Y + 6 * d);
    c.moveTo(X + 6 * d, Y - 6 * d); c.lineTo(X - 6 * d, Y + 6 * d); c.stroke();
  }
  if (marks.corpse) {
    const [X, Y] = bmToScreen(marks.corpse[0], marks.corpse[1]);
    c.fillStyle = '#ffd040'; c.fillRect(X - 3 * d, Y - 3 * d, 6 * d, 6 * d);
  }
  // the moongates: a ring of standing stones about a blue gate (grey while
  // it is shut), named for where it leads, always shown
  for (const [name, x, y, open] of marks.gates || []) {
    const [X, Y] = bmToScreen(x, y);
    const r = Math.max(7 * d, bmS * 1.4);
    c.fillStyle = open ? 'rgba(90,130,255,.35)' : 'rgba(140,150,180,.2)';
    c.beginPath(); c.ellipse(X, Y, r * 1.5, r * 0.85, 0, 0, Math.PI * 2); c.fill();
    c.fillStyle = '#b8b4a8'; c.strokeStyle = '#000'; c.lineWidth = 1 * d;
    for (let k = 0; k < 8; k++) {
      const a = (k / 8) * Math.PI * 2;
      const sx = X + Math.cos(a) * r * 1.2, sy = Y + Math.sin(a) * r * 0.65;
      c.fillRect(sx - 1.2 * d, sy - 3.5 * d, 2.4 * d, 4.5 * d);
      c.strokeRect(sx - 1.2 * d, sy - 3.5 * d, 2.4 * d, 4.5 * d);
    }
    c.fillStyle = open ? '#7aa0ff' : '#6a7088'; c.strokeStyle = open ? '#e8f0ff' : '#2a2e3a'; c.lineWidth = 1.5 * d;
    c.beginPath(); c.ellipse(X, Y - 3 * d, 3.2 * d, 6 * d, 0, 0, Math.PI * 2); c.fill(); c.stroke();
    c.font = `bold ${12 * d}px Georgia, serif`;
    c.textAlign = 'center'; c.textBaseline = 'middle'; c.lineJoin = 'round';
    c.lineWidth = 3 * d; c.strokeStyle = 'rgba(0,0,0,.85)';
    c.strokeText(name, X, Y + r + 8 * d);
    c.fillStyle = open ? '#b8ccff' : '#a8acbc';
    c.fillText(name, X, Y + r + 8 * d);
  }
  // icons: a badge of dark leather with a bronze rim and the icon on it
  const badge = (icon, X, Y, r) => {
    c.fillStyle = 'rgba(26,17,10,.92)'; c.strokeStyle = '#b8903a'; c.lineWidth = 1.5 * d;
    c.beginPath(); c.arc(X, Y, r, 0, Math.PI * 2); c.fill(); c.stroke();
    c.font = `${r * 1.25}px "Apple Color Emoji","Segoe UI Emoji","Noto Color Emoji",sans-serif`;
    c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillStyle = '#fff';
    c.fillText(icon, X, Y + r * 0.08);
  };
  const close = bmS > bmFit() * 2.5;
  // the shops of the towns, by their trades, once zoomed in a little
  if (bmS > bmFit() * 1.6) {
    for (const [icon, x, y] of marks.shops || []) {
      const [X, Y] = bmToScreen(x, y);
      badge(icon, X, Y, 7 * d);
    }
  }
  // the names of places: the great ones always, the small ones close up;
  // those with an icon always show it, their name under it
  c.lineJoin = 'round';
  for (const [name, x, y, major, icon] of marks.pois) {
    const [X, Y] = bmToScreen(x, y);
    let ty = Y;
    if (icon) {
      const r = 10 * d;
      badge(icon, X, Y, r);
      ty = Y + r + 8 * d;
    }
    if (!major && !close) continue;
    c.textAlign = 'center'; c.textBaseline = 'middle';
    c.font = `${major ? 'bold ' : ''}${(major ? 13 : 11) * d}px Georgia, serif`;
    c.lineWidth = 3 * d; c.strokeStyle = 'rgba(0,0,0,.85)';
    c.strokeText(name, X, ty);
    c.fillStyle = major ? '#f0e2b8' : '#d8ccb0';
    c.fillText(name, X, ty);
  }
  // where the tales under way lead: a gold star with its name
  for (const [name, x, y] of marks.tales || []) {
    const [X, Y] = bmToScreen(x, y);
    const r = 7 * d;
    c.beginPath();
    for (let k = 0; k < 10; k++) {
      const a = -Math.PI / 2 + (k * Math.PI) / 5, rr = k % 2 ? r * 0.45 : r;
      c.lineTo(X + Math.cos(a) * rr, Y + Math.sin(a) * rr);
    }
    c.closePath();
    c.fillStyle = '#ffd24a'; c.strokeStyle = '#3a2400'; c.lineWidth = 1.5 * d;
    c.fill(); c.stroke();
    c.font = `italic bold ${11 * d}px Georgia, serif`;
    c.lineWidth = 3 * d; c.strokeStyle = 'rgba(0,0,0,.85)';
    c.strokeText(name, X, Y - r - 7 * d);
    c.fillStyle = '#ffe08a';
    c.fillText(name, X, Y - r - 7 * d);
  }
  // the player
  const [px, py] = bmToScreen(marks.me[0], marks.me[1]);
  c.fillStyle = '#fff'; c.strokeStyle = '#000'; c.lineWidth = 2 * d;
  c.beginPath(); c.arc(px, py, 5 * d, 0, Math.PI * 2); c.fill(); c.stroke();
}
function bmZoomAt(k, X, Y) {
  const [tx, ty] = bmToTile(X, Y);
  bmS *= k;
  bmClamp();
  // keep the tile under the fingers where it was
  const [nx, ny] = bmToTile(X, Y);
  bmCx += tx - nx; bmCy += ty - ny;
  bmClamp();
  drawBigMap();
}
const bmXY = (ev) => { const d = bmc.width / window.innerWidth; return [ev.clientX * d, ev.clientY * d]; };
bmc.addEventListener('pointerdown', (ev) => {
  ev.preventDefault();
  bmc.setPointerCapture(ev.pointerId);
  bmPtrs.set(ev.pointerId, bmXY(ev));
  if (bmPtrs.size === 1) bmTap = { xy: bmXY(ev), t: performance.now(), moved: false };
  else { bmTap = null; bmPinch = null; }
});
bmc.addEventListener('pointermove', (ev) => {
  if (!bmPtrs.has(ev.pointerId)) return;
  const prev = bmPtrs.get(ev.pointerId), cur = bmXY(ev);
  bmPtrs.set(ev.pointerId, cur);
  if (bmPtrs.size === 2) {
    const [a, b] = [...bmPtrs.values()];
    const dist = Math.hypot(a[0] - b[0], a[1] - b[1]);
    const mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
    if (bmPinch) bmZoomAt(dist / bmPinch, mid[0], mid[1]);
    bmPinch = dist;
    return;
  }
  if (bmTap && Math.hypot(cur[0] - bmTap.xy[0], cur[1] - bmTap.xy[1]) > 8 * (bmc.width / window.innerWidth)) bmTap.moved = true;
  if (bmTap && !bmTap.moved) return;
  // drag: move the view with the finger
  const [x0, y0] = bmToTile(prev[0], prev[1]), [x1, y1] = bmToTile(cur[0], cur[1]);
  bmCx -= x1 - x0; bmCy -= y1 - y0;
  bmClamp();
  drawBigMap();
});
function bmUp(ev) {
  if (!bmPtrs.has(ev.pointerId)) return;
  bmPtrs.delete(ev.pointerId);
  if (bmPtrs.size < 2) bmPinch = null;
  if (ev.type === 'pointerup' && bmTap && !bmTap.moved && performance.now() - bmTap.t < 500) {
    const [x, y] = bmToTile(bmTap.xy[0], bmTap.xy[1]);
    const [y0, y1] = realmRows(), [x0, x1] = realmCols();
    if (x >= x0 && y >= y0 && x < x1 && y < y1) {
      cmd(`goto:${Math.round(x)}:${Math.round(y)}`);
      closeBigMap();
    }
  }
  bmTap = null;
}
bmc.addEventListener('pointerup', bmUp);
bmc.addEventListener('pointercancel', bmUp);
bmc.addEventListener('wheel', (ev) => {
  ev.preventDefault();
  const [X, Y] = bmXY(ev);
  bmZoomAt(ev.deltaY < 0 ? 1.15 : 1 / 1.15, X, Y);
}, { passive: false });
$('bmin').onclick = () => bmZoomAt(1.4, bmc.width / 2, bmc.height / 2);
$('bmout').onclick = () => bmZoomAt(1 / 1.4, bmc.width / 2, bmc.height / 2);
$('bmme').onclick = () => { bmCx = ex.px(); bmCy = ex.py(); bmClamp(); drawBigMap(); };
$('bmclose').onclick = closeBigMap;
$('bmplaces').onclick = () => { closeBigMap(); cmd('open:map'); };
$('bmchron').onclick = () => { closeBigMap(); cmd('open:chronicle'); };
window.addEventListener('resize', () => { if (bmOpen) { bmSize(); bmClamp(); drawBigMap(); } });

// ------------------------------------------------------------------ HUD
let hudVer = -1, uiVer = -1, created = false, lastHud = null;
const shownJ = new Set();
function refreshUI(force) {
  if (!ex) return;
  const hv = ex.hud_ver(), uv = ex.ui_ver();
  if (force || hv !== hudVer) { hudVer = hv; renderHud(JSON.parse(outStr(ex.hud_json()))); }
  if (force || uv !== uiVer) { uiVer = uv; renderUI(JSON.parse(outStr(ex.ui_json()))); if (typeof Studio !== 'undefined') Studio.refresh(); }
}
// a quest's scene: the world with bars above and below, and the words there
let sceneWas = '';
function showScene(sc) {
  const key = JSON.stringify(sc || null);
  if (key === sceneWas) return;
  sceneWas = key;
  document.body.classList.toggle('scene', !!sc);
  $('scene').classList.toggle('hidden', !sc);
  const box = $('scwords');
  box.textContent = '';
  if (!sc) { $('scpic').textContent = ''; return; }
  const [who, words, asks, pic, face] = sc;
  // (a plate held up over it: the last stays till another, or none)
  const up = $('scpic'), cv = pic ? plateOf(pic) : null;
  if (up.firstChild !== cv) { up.textContent = ''; if (cv) up.appendChild(cv); }
  // (and whoever speaks, if they have sat for a portrait)
  const by = face ? plateOf(face) : null;
  box.classList.toggle('sat', !!by);
  if (by) { const c = el('canvas'); c.width = by.width; c.height = by.height; c.getContext('2d').drawImage(by, 0, 0); box.appendChild(c); }
  if (who) box.appendChild(el('b', '', who));
  if (words) box.appendChild(el('span', '', words));
  asks.forEach((a, n) => box.appendChild(btn(a, `scene:pick:${n}`)));
}
$('scene').addEventListener('pointerdown', (e) => { if (e.target.tagName !== 'BUTTON') { e.preventDefault(); cmd('scene:next'); } });
$('skip').addEventListener('click', () => cmd('scene:skip'));
// the crow (src/game/crow.rs): where it is, what it looks at, and what is told
// meanwhile. The screen is kept awake: one looks on without touching it.
let crowOn = false, awake = null;
function showCrow(c) {
  if (!!c !== crowOn) {
    crowOn = !!c;
    document.body.classList.toggle('crow', crowOn);
    $('crow').classList.toggle('hidden', !crowOn);
    stayAwake();
  }
  if (!c) return;
  const [at, hour, title, now, know, news, , fast] = c;
  const put = (q, s) => { const e = document.querySelector(q); if (e.textContent !== s) e.textContent = s; };
  put('#crwhere b', at); put('#crwhere span', hour);
  put('#crsaid b', title); put('#crsaid .now', now); put('#crsaid .know', know);
  put('#crnews', news);
  document.querySelector('[data-crow="fast"]').setAttribute('aria-pressed', String(!!fast));
}
async function stayAwake() {
  try {
    if (crowOn && !awake && navigator.wakeLock && document.visibilityState === 'visible') {
      awake = await navigator.wakeLock.request('screen');
      awake.addEventListener('release', () => { awake = null; });
    }
    if (!crowOn && awake) { await awake.release(); awake = null; }
  } catch { awake = null; }
}
document.addEventListener('visibilitychange', stayAwake);
document.querySelectorAll('[data-crow]').forEach((b) => b.addEventListener('click', () => cmd(`crow:${b.dataset.crow}`)));
function renderHud(h) {
  showScene(h.scene);
  showCrow(h.crow);
  lastHud = h;
  created = h.created;
  $('hud').classList.toggle('hidden', !h.created);
  if (!h.created) return;
  isGhost = !!h.ghost;
  $('pname').textContent = h.ghost ? `${h.name} (ghost)` : h.name;
  // Pagan's status lights: red for hit points, blue for mana, shrinking toward zero
  $('hpb').style.height = `${(100 * h.hp / Math.max(1, h.mhp)).toFixed(1)}%`;
  $('hpt').textContent = `${h.hp}/${h.mhp}`;
  $('mpb').style.height = `${(100 * h.mana / Math.max(1, h.mmana)).toFixed(1)}%`;
  $('mpt').textContent = `${h.mana}/${h.mmana}`;
  $('period').textContent = h.period || '';
  if (font) { const g = $('gold'); g.textContent = ''; g.appendChild(icon(11)); g.append(` ${h.gold}`); }
  else $('gold').textContent = `🪙 ${h.gold}`;
  const bw = $('bwar');
  bw.classList.toggle('on', h.war);
  bw.querySelector('small').textContent = h.war ? 'War' : 'Peace';
  $('combat').classList.toggle('hidden', (!h.war && !h.race) || h.ghost);
  $('peace').classList.toggle('hidden', !h.hide && !h.track && !h.sleep);
  $('bsleep').classList.toggle('hidden', !h.sleep);
  $('bhide').classList.toggle('hidden', !h.hide);
  $('bfury').classList.toggle('hidden', !h.fury);
  $('bfury').classList.toggle('on', h.fury === 2);
  $('bfury').classList.toggle('spent', h.fury === 3);
  $('btrack').classList.toggle('hidden', !h.track);
  // the mammoth race: [place, per cent of the way, breath, 0 at the string 1 trots 2 runs 3 blown]
  const rc = h.race;
  $('race').classList.toggle('hidden', !rc);
  document.body.classList.toggle('racing', !!rc);
  $('bkick').textContent = rc ? 'STAMP' : 'KICK';
  $('bhup').classList.toggle('hidden', !rc);
  if (rc) {
    $('rplace').textContent = rc[3] ? ['1st', '2nd', '3rd', '4th'][rc[0] - 1] : 'Ready';
    $('rfar').textContent = `${rc[1]}%`;
    $('rbreath').style.width = `${rc[2]}%`;
    $('race').classList.toggle('low', rc[2] < 25);
    $('bhup').classList.toggle('on', rc[3] === 2);
    $('bhup').classList.toggle('spent', rc[3] === 0 || rc[3] === 3 || rc[2] < 25);
  }
  $('bblock').classList.toggle('on', h.blocking);
  $('bband').querySelector('small').textContent = h.band;
  $('bpot').querySelector('small').textContent = h.pot;
  const bl = $('blamp');
  bl.querySelector('small').textContent = h.lamp === 'none' ? '—' : h.lamp;
  bl.classList.toggle('on', h.lit);
  bl.classList.toggle('dim', h.lamp === 'none' || h.lamp === 'off');
  $('blast').querySelector('small').textContent = h.last ? h.last.split(' ')[0] : 'Last';
  if (h.tgt) {
    $('target').classList.remove('hidden');
    $('tname').textContent = h.tgt.name;
    $('tb').style.width = `${(100 * h.tgt.hp / Math.max(1, h.tgt.mhp)).toFixed(1)}%`;
  } else $('target').classList.add('hidden');
  $('act').classList.toggle('hidden', !h.act);
  $('act').textContent = h.act;
  aiming = !!h.targeting;
  $('banner').classList.toggle('hidden', !h.targeting);
  $('bannertext').textContent = h.targeting ? `🎯 ${h.targeting}: tap a target` : '';
  canvas.style.filter = h.ghost ? 'grayscale(1) brightness(0.9)' : '';
  const j = $('journal');
  for (const [id, text, color] of h.j) {
    if (shownJ.has(id)) continue;
    shownJ.add(id);
    const d = document.createElement('div');
    d.textContent = text;
    d.style.color = color;
    j.appendChild(d);
    setTimeout(() => d.remove(), 9000);
    while (j.children.length > 7) j.firstChild.remove();
  }
}

// ------------------------------------------------------------------ windows
const win = $('win');
function el(tag, cls, text) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
}
function btn(label, c) {
  const b = el('button', '', label);
  b.addEventListener('click', (ev) => { ev.stopPropagation(); cmd(c); });
  return b;
}
// a month of the calendar: thirty days, the moon of each, and what is kept
function monthOf(g) {
  const box = el('div', 'month'), top = el('div', 'mtop');
  const turn = (l, c, say) => { const b = btn(l, c || ''); b.disabled = !c; b.setAttribute('aria-label', say); return b; };
  top.append(turn('\u2039', g.prev, 'The month before'), el('b', '', g.title), turn('\u203a', g.next, 'The month after'));
  const days = el('div', 'mdays');
  for (const [n, moon, marks, f] of g.days) {
    const d = el('div', 'mday' + (f & 1 ? ' today' : '') + (f & 2 ? ' red' : '') + (f & 4 ? ' past' : '') + (marks ? ' fete' : ''));
    d.append(el('span', 'mn', String(n)), el('span', 'mm', moon), el('span', 'mk', marks));
    days.appendChild(d);
  }
  box.append(top, days);
  return box;
}
// a book's plate, painted by the game when the book is first opened
const plates = new Map();
function plateOf(id) {
  if (plates.has(id)) return plates.get(id);
  if (!ex.book_plate) return null;
  const b = new TextEncoder().encode(id);
  const at = ex.pack_buf(b.length);
  new Uint8Array(ex.memory.buffer, at, b.length).set(b);
  const n = ex.book_plate(b.length), w = n & 0xffff, h = n >>> 16;
  if (!n) return null;
  const px = new Uint8ClampedArray(ex.memory.buffer, ex.book_plate_ptr(), w * h * 4).slice();
  const cv = el('canvas', h > w ? 'plate upright' : 'plate');
  cv.width = w; cv.height = h;
  cv.getContext('2d').putImageData(new ImageData(px, w, h), 0, 0);
  plates.set(id, cv);
  return cv;
}
let lastWinKey = '';
let isGhost = false;
function renderUI(u) {
  $('create').classList.toggle('hidden', u.screen !== 'create');
  if (u.screen === 'create') { setupCreate(u); win.classList.add('hidden'); return; }
  const w = u.win;
  // at a pub's Lines table the game itself goes up over the world
  showLines(!!w && w.id === 'lines');
  if (w && w.id === 'lines') { win.classList.add('hidden'); lastWinKey = ''; return; }
  // before the easel in the Library of Velaquara, its pictures
  showLibrary(!!w && w.id === 'library');
  if (w && w.id === 'library') { win.classList.add('hidden'); lastWinKey = ''; return; }
  if (!w) { win.classList.add('hidden'); lastWinKey = ''; return; }
  const scrollKey = w.id + w.title;
  const oldRows = win.querySelector('.rows');
  const scroll = scrollKey === lastWinKey && oldRows ? oldRows.scrollTop : 0;
  lastWinKey = scrollKey;
  win.innerHTML = '';
  win.classList.remove('hidden');
  // conversations float over the world like Pagan's: no frame, replies as red keywords
  win.classList.toggle('talk', w.id === 'ctx' || w.id === 'tale');
  // (a quest's has much to say: on a dark ground, to be read)
  win.classList.toggle('tale', w.id === 'tale');
  // the living hear the line spoken over the speaker's head; a ghost reads it here
  // a book, open: its page, and the plate over it
  win.classList.toggle('book', w.id === 'book');
  win.classList.toggle('spoken', w.id === 'ctx' && !isGhost);
  // a teller's portrait, framed, to the left of the replies, as in the old games
  win.classList.toggle('withface', !!(w.face && faces));
  if (w.face && faces) {
    const [k, fw, fh] = w.face;
    const cv = document.createElement('canvas');
    cv.width = fw; cv.height = fh;
    cv.getContext('2d').drawImage(faces, k * fw, 0, fw, fh, 0, 0, fw, fh);
    cv.className = 'face';
    cv.style.width = `${fw * 3}px`;
    cv.style.height = `${fh * 3}px`;
    win.appendChild(cv);
  }
  const t = el('div', 'wt');
  t.appendChild(el('span', '', w.title));
  const x = el('button', 'x', '✕');
  x.addEventListener('click', () => cmd('close'));
  t.appendChild(x);
  win.appendChild(t);
  if (w.tabs.length) {
    const tabs = el('div', 'tabs');
    for (const [l, c, on] of w.tabs) { const b = btn(l, c); if (on) b.classList.add('on'); tabs.appendChild(b); }
    win.appendChild(tabs);
  }
  if (w.grid) win.appendChild(monthOf(w.grid));
  if (w.plate) { const cv = plateOf(w.plate); if (cv) win.appendChild(cv); }
  if (w.head.length || w.doll) {
    const hd = el('div', 'head');
    // the paperdoll: the hero as the game baked them, in their gear
    if (w.doll && atlases.get(w.doll[0])) {
      const [id, f, fw, fh] = w.doll;
      const src = atlases.get(id);
      const cv = document.createElement('canvas');
      cv.width = fw; cv.height = fh;
      cv.getContext('2d').drawImage(src, f & 0xffff, f >>> 16, fw, fh, 0, 0, fw, fh);
      cv.className = 'doll';
      cv.style.width = `${fw * 3}px`;
      cv.style.height = `${fh * 3 * ASPECT}px`;
      hd.classList.add('withdoll');
      hd.appendChild(cv);
    }
    const lines = el('div', 'lines');
    for (const line of w.head) lines.appendChild(el('div', '', line));
    hd.appendChild(lines);
    win.appendChild(hd);
  }
  if (w.rows.length) {
    const rows = el('div', 'rows');
    for (const r of w.rows) {
      const row = el('div', 'r' + (r.dim ? ' dim' : ''));
      if (font && r.i.startsWith('#')) { const d = el('div', 'ic'); d.appendChild(icon(+r.i.slice(1))); row.appendChild(d); }
      else row.appendChild(el('div', 'ic', r.i));
      const tx = el('div', 'tx');
      tx.appendChild(el('div', '', r.t));
      if (r.s) tx.appendChild(el('div', 's', r.s));
      if (r.bar !== undefined) { const pb = el('div', 'pb'); const i = el('i'); i.style.width = `${(r.bar * 100).toFixed(1)}%`; pb.appendChild(i); tx.appendChild(pb); }
      row.appendChild(tx);
      for (const [l, c] of r.b) row.appendChild(btn(l, c));
      rows.appendChild(row);
    }
    win.appendChild(rows);
    rows.scrollTop = scroll;
  }
  if (w.foot.length) {
    const f = el('div', 'foot');
    for (const [l, c] of w.foot) f.appendChild(btn(c === 'sound' ? (typeof Sound !== 'undefined' && Sound.on ? '🔊 Sound: on' : '🔇 Sound: off')
      : c === 'music' ? (typeof Sound !== 'undefined' && Sound.music ? '🎵 Music: on' : '🎵 Music: off')
      : c === 'seethrough' ? seeLabel() : l, c));
    win.appendChild(f);
  }
}

// ------------------------------------------------------------------ Lines at the pub
// Lines 98 as it is in its own repository (web/lines98/index.html is a copy
// of mariuspaukste/lines-98). Being on the same origin, it is dressed for
// the pub, given a way to leave the table, and has each finished game's
// score reported, from here, without changing the game's own file. It stays
// loaded while you are away from the table, so a game can be picked up again.
const linesBox = $('lines'), linesFrame = $('linesFrame');
// The table is dressed like the rest of the game: pixel art drawn at art
// resolution (balls, slate cells, the bronze frame, the leather panel and the
// game's own bitmap lettering), shown in whole device pixels, `--p` per art
// pixel, so it stays as crisp as the world.
const PUB_CSS = `
body.in-pub { --panel: #3a2a1c; --accent: #e8b84a; --muted: #b8a48a; --text: #f0e4cc; --bg: #1a110a;
  background: #140d08 var(--lpanel, none) repeat; background-size: calc(var(--p) * 64px);
  font-family: Palatino, Georgia, serif; image-rendering: pixelated; padding: calc(var(--p) * 6px) 0; }
body.in-pub h1 { margin: 0 0 calc(var(--p) * 6px); }
body.in-pub .wrap { width: calc(var(--p) * 152px); }
body.in-pub .hud, body.in-pub button, body.in-pub .dialog {
  background: var(--lpanel, none) repeat; background-size: calc(var(--p) * 64px); border-radius: 0; box-shadow: 0 4px 14px rgba(0,0,0,.55);
  border: calc(var(--p) * 4px) solid transparent; border-image: var(--lframe, none) 4 / calc(var(--p) * 4px) stretch; }
body.in-pub .hud { padding: calc(var(--p) * 3px) calc(var(--p) * 5px); margin-bottom: calc(var(--p) * 4px); }
body.in-pub button { padding: calc(var(--p) * 3px) calc(var(--p) * 6px); }
body.in-pub button:hover { filter: brightness(1.2); }
body.in-pub .next { background: rgba(10,6,3,.55); border: 0; border-image: none; box-shadow: inset 0 0 0 var(--p) #0c0806;
  padding: calc(var(--p) * 2px) calc(var(--p) * 4px); gap: calc(var(--p) * 2px); }
body.in-pub .next-balls { gap: var(--p); }
body.in-pub .next .ball { width: calc(var(--p) * 16px); height: calc(var(--p) * 16px); }
body.in-pub .board { padding: 0; gap: 0; aspect-ratio: auto; border-radius: 0; background: #0c0806;
  grid-template-columns: repeat(9, calc(var(--p) * 16px)); grid-auto-rows: calc(var(--p) * 16px);
  border: calc(var(--p) * 4px) solid transparent; border-image: var(--lframe, none) 4 / calc(var(--p) * 4px) stretch;
  box-shadow: 0 8px 24px rgba(0,0,0,.6); }
body.in-pub .cell { border: 0; background: var(--lcell) 0 0 / 100% 100%; }
body.in-pub .cell.path { background-image: var(--lpath); }
body.in-pub .ball { border-radius: 0; box-shadow: none; width: 100%; height: 100%;
  background: center / 100% 100% no-repeat; transition: none; }
${[0, 1, 2, 3, 4, 5, 6].map((k) => `body.in-pub .c${k} { background-image: var(--lb${k}); }
body.in-pub .ball.seed.c${k} { background-image: var(--ls${k}); width: 100%; height: 100%; }`).join('\n')}
body.in-pub .ball.selected { animation: pixhop .5s steps(3) infinite alternate; }
@keyframes pixhop { to { transform: translate(-50%, calc(-50% - var(--p) * 3px)); } }
body.in-pub .ball.pop { animation: pop .3s steps(4) forwards; }
body.in-pub .ball.grow { animation: grow .22s steps(3); }
body.in-pub .controls { gap: calc(var(--p) * 3px); margin-top: calc(var(--p) * 5px); }
body.in-pub .help { font-size: 12px; }
body.in-pub .overlay { background: rgba(20,12,6,.75); }
body.in-pub .dialog { padding: calc(var(--p) * 8px) calc(var(--p) * 10px); min-width: 0; }
body.in-pub .stat .pix { display: block; }
body.in-pub .stat.right .pix { margin-left: auto; }
body.in-pub .sub { display: block; margin: calc(var(--p) * -4px) auto calc(var(--p) * 5px); }
body.in-pub .pix { box-sizing: content-box; color: transparent !important; text-shadow: none !important; font-size: 0 !important; line-height: 0;
  display: inline-block; background-repeat: no-repeat; background-position: center; image-rendering: pixelated; }`;
// stones for the balls, in ramps of the world's palette: blood, moss, Pagan
// blue, gold, violet, verdigris and bone
const BALL_RAMPS = [
  ['#2a0806', '#5e120c', '#9a1a10', '#c8402a', '#f09878'],
  ['#0e1a08', '#24400e', '#3a6a1a', '#6a9a2a', '#c8d878'],
  ['#0a0e2a', '#1a2460', '#2a3c96', '#4a6ad0', '#a8c0f0'],
  ['#2a1a04', '#6a4a10', '#a8842a', '#e0b840', '#f8f0b0'],
  ['#1a0e26', '#3e2458', '#6a4a8a', '#9a72c0', '#e0c8f0'],
  ['#061a1a', '#124444', '#2a7a7a', '#4aaa9a', '#b8f0d8'],
  ['#2a2016', '#5e4e38', '#a09070', '#d0c4a0', '#fffaea'],
];
// a stone of radius r in a 16x16 art-pixel square: stepped light from the
// upper left, a glint, light bounced into the lower rim, and a selective
// outline (a deep shade on the lit side, near-black ink on the shadow side)
function ballArt(ramp, r) {
  const n = 16, c = document.createElement('canvas');
  c.width = n; c.height = n;
  const g = c.getContext('2d'), im = g.createImageData(n, n), d = im.data;
  const hex = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
  const R = ramp.map(hex), ink = [20, 12, 8];
  const L = [-0.5, -0.6, 0.62], ll = Math.hypot(...L);
  const inside = (x, y) => Math.hypot(x + 0.5 - n / 2, y + 0.5 - n / 2) <= r;
  const put = (x, y, rgb) => { const o = (y * n + x) * 4; d[o] = rgb[0]; d[o + 1] = rgb[1]; d[o + 2] = rgb[2]; d[o + 3] = 255; };
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    if (!inside(x, y)) continue;
    const dx = (x + 0.5 - n / 2) / r, dy = (y + 0.5 - n / 2) / r, nz = Math.sqrt(Math.max(0, 1 - dx * dx - dy * dy));
    const dot = (dx * L[0] + dy * L[1] + nz * L[2]) / ll;
    let k = dot < 0.1 ? 0 : dot < 0.42 ? 1 : dot < 0.7 ? 2 : dot < 0.9 ? 3 : 4;
    // light bounced up off the ground into the lower right of the rim
    if (k === 0 && dx + dy > 0.9 && Math.hypot(dx, dy) > 1 - 1.6 / r) k = 1;
    put(x, y, dot > 0.985 ? [255, 250, 235] : R[k]);
  }
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    if (inside(x, y)) continue;
    const lit = inside(x + 1, y) || inside(x, y + 1), dark = inside(x - 1, y) || inside(x, y - 1);
    if (lit) put(x, y, R[1].map((v, i) => v * 0.6 + ink[i] * 0.4));
    else if (dark) put(x, y, ink);
  }
  g.putImageData(im, 0, 0);
  return c.toDataURL();
}
// a worn slate cell, 16x16: a lit top-left lip, a dark lower-right one, grit
function cellArt(base) {
  const n = 16, c = document.createElement('canvas');
  c.width = n; c.height = n;
  const g = c.getContext('2d'), im = g.createImageData(n, n), d = im.data;
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    let k = 1;
    if (x === n - 1 || y === n - 1) k = 0.34;
    else if (x === 0 || y === 0) k = 1.42;
    else if (x === n - 2 || y === n - 2) k = 0.72;
    else {
      const h = Math.sin(x * 12.9898 + y * 78.233) * 43758.5453 % 1;
      const f = h < 0 ? h + 1 : h;
      if (f < 0.06) k = 0.82; else if (f > 0.96) k = 1.14; else if ((x + y) % 7 === 0 && f < 0.3) k = 0.92;
    }
    const o = (y * n + x) * 4;
    d[o] = base[0] * k; d[o + 1] = base[1] * k; d[o + 2] = base[2] * k; d[o + 3] = 255;
  }
  g.putImageData(im, 0, 0);
  return c.toDataURL();
}
// lettering in the game's bitmap font, with a drop of shadow
function pixLetters(el, color, scale, p) {
  if (!font) return;
  const draw = () => {
    const s = el.textContent.trim();
    const w = fontWidth(s) + 2, c = document.createElement('canvas');
    c.width = Math.max(1, w); c.height = 10;
    const g = c.getContext('2d');
    fontDraw(g, s, 1, 1, '#0c0806');
    fontDraw(g, s, 0, 0, color);
    el.classList.add('pix');
    el.style.backgroundImage = `url(${c.toDataURL()})`;
    el.style.backgroundSize = `${c.width * scale * p}px ${c.height * scale * p}px`;
    el.style.width = `${c.width * scale * p}px`;
    el.style.height = `${c.height * scale * p}px`;
  };
  draw();
  if (!el._pix) {
    el._pix = new MutationObserver(() => el._pixDraw());
    el._pix.observe(el, { childList: true, characterData: true, subtree: true });
  }
  el._pixDraw = draw;
}
// art pixels per CSS pixel: whole device pixels, the board as wide as fits
function pubScale(win) {
  const dpr = win.devicePixelRatio || 1;
  const avail = Math.min(win.innerWidth - 16, 560);
  return Math.max(1, Math.floor((avail * dpr) / 152)) / dpr;
}
function dressLines(d) {
  const win = linesFrame.contentWindow, root = d.documentElement.style, top = document.documentElement.style;
  const p = pubScale(win);
  root.setProperty('--p', String(p));
  // the leather panel and bronze frame the game paints for its own windows
  for (const [k, v] of [['--lpanel', '--panel'], ['--lframe', '--frame']]) {
    const u = top.getPropertyValue(v);
    if (u) root.setProperty(k, u);
  }
  if (!d._art) {
    d._art = true;
    BALL_RAMPS.forEach((r, k) => {
      root.setProperty(`--lb${k}`, `url(${ballArt(r, 6.2)})`);
      root.setProperty(`--ls${k}`, `url(${ballArt(r, 2.6)})`);
    });
    root.setProperty('--lcell', `url(${cellArt([74, 69, 62])})`);
    root.setProperty('--lpath', `url(${cellArt([96, 74, 50])})`);
    const h1 = d.querySelector('h1');
    if (h1) {
      h1.textContent = 'LINES 98';
      const sub = d.createElement('div');
      sub.className = 'sub';
      sub.textContent = 'at the pub';
      h1.after(sub);
    }
  }
  const L = (sel, color, scale) => d.querySelectorAll(sel).forEach((el) => pixLetters(el, color, scale, p));
  L('h1', '#e8b84a', 2);
  L('.sub', '#b8a48a', 1);
  L('.stat .label, #hintLabel', '#b8a48a', 1);
  L('#score, #best', '#e85a3a', 2);
  L('.controls button, #again', '#f0e4cc', 1);
  L('.dialog h2', '#e8b84a', 2);
  L('#finalText', '#f0e4cc', 1);
  L('#toast', '#e8b84a', 3);
}
function hookLines() {
  let d;
  try { d = linesFrame.contentDocument; } catch (e) { return; }
  if (!d || !d.body || d.body.classList.contains('in-pub')) return;
  d.body.classList.add('in-pub');
  const st = d.createElement('style'); st.textContent = PUB_CSS; d.head.appendChild(st);
  const leave = d.createElement('button');
  leave.textContent = 'Leave the table';
  leave.addEventListener('click', () => cmd('close'));
  const ctl = d.querySelector('.controls');
  if (ctl) ctl.appendChild(leave);
  // undo's arrow isn't in the bitmap font
  const undo = d.getElementById('undo');
  if (undo) undo.textContent = 'Undo';
  dressLines(d);
  linesFrame.contentWindow.addEventListener('resize', () => dressLines(d));
  d.addEventListener('keydown', (e) => { if (e.key === 'Escape') cmd('close'); });
  // the game-over dialog coming up is a finished game: tell the pub its score
  const over = d.getElementById('over'), score = d.getElementById('score');
  if (!over || !score) return;
  let told = false;
  new MutationObserver(() => {
    const up = over.classList.contains('show');
    if (up && !told) cmd('lines:' + (parseInt(score.textContent, 10) || 0));
    told = up;
  }).observe(over, { attributes: true, attributeFilter: ['class'] });
}
linesFrame.addEventListener('load', hookLines);
function showLines(on) {
  if (on === !linesBox.classList.contains('hidden')) return;
  linesBox.classList.toggle('hidden', !on);
  if (on) {
    if (!linesFrame.getAttribute('src')) linesFrame.src = 'lines98/index.html';
    else hookLines();
    linesFrame.focus();
  }
}

// ------------------------------------------------------------------ the Library of Velaquara
// Its pictures (web/library: a page of its own, reading catalog.json), put
// up over the world like Lines: dressed in the leather panel and bronze
// frame the game paints for its windows, and given a way out.
const libraryBox = $('library'), libraryFrame = $('libraryFrame');
function hookLibrary() {
  let d;
  try { d = libraryFrame.contentDocument; } catch (e) { return; }
  if (!d || !d.body || d.body.classList.contains('in-game')) return;
  d.body.classList.add('in-game');
  const root = d.documentElement.style, top = document.documentElement.style;
  const win = libraryFrame.contentWindow;
  root.setProperty('--p', String(pubScale(win)));
  for (const [k, v] of [['--lpanel', '--panel'], ['--lframe', '--frame']]) {
    const u = top.getPropertyValue(v);
    if (u) root.setProperty(k, u);
  }
  const leave = d.createElement('button');
  leave.textContent = 'Leave the library';
  leave.addEventListener('click', () => cmd('close'));
  const ctl = d.getElementById('controls');
  if (ctl) ctl.appendChild(leave);
  d.addEventListener('keydown', (e) => { if (e.key === 'Escape') cmd('close'); });
}
libraryFrame.addEventListener('load', hookLibrary);
function showLibrary(on) {
  if (on === !libraryBox.classList.contains('hidden')) return;
  libraryBox.classList.toggle('hidden', !on);
  if (on) {
    if (!libraryFrame.getAttribute('src')) libraryFrame.src = 'library/index.html';
    else {
      hookLibrary();
      const w = libraryFrame.contentWindow;
      if (w && w.libraryFit) w.libraryFit();
    }
    libraryFrame.focus();
  }
}

// ------------------------------------------------------------------ character creation
let createReady = false, gender = 'm', hair = 0, tmpl = 'warrior';
function setupCreate(u) {
  if (createReady) return;
  createReady = true;
  const save = lsGet(SAVE_KEY);
  if (save) {
    const m = save.match(/^name=(.*)$/m);
    $('cont').classList.remove('hidden');
    $('contname').textContent = m ? m[1] : 'thy hero';
    $('bcontinue').onclick = () => {
      const ok = ex.load(writeIn(save));
      dropDrawn();
      buildMinimap();
      resize();
      if (!ok) alert('Could not read the save.');
      refreshUI(true);
    };
  }
  const hairs = $('hairs');
  u.hair.forEach((h, k) => {
    const i = el('i' + '');
    i.style.background = h;
    if (k === 0) i.classList.add('sel');
    i.onclick = () => { hair = k; [...hairs.children].forEach((c, j) => c.classList.toggle('sel', j === k)); };
    hairs.appendChild(i);
  });
  document.querySelectorAll('.seg').forEach((b) => b.onclick = () => {
    gender = b.dataset.g;
    document.querySelectorAll('.seg').forEach((c) => c.classList.toggle('sel', c === b));
  });
  const box = $('tmpls');
  const all = [...u.templates, ['custom', 'Custom', 'Pick any three skills.']];
  for (const [id, name, desc] of all) {
    const b = el('button');
    b.appendChild(el('b', '', name));
    b.appendChild(document.createTextNode(desc));
    if (id === tmpl) b.classList.add('sel');
    b.onclick = () => {
      tmpl = id;
      [...box.children].forEach((c) => c.classList.toggle('sel', c === b));
      $('custom').classList.toggle('hidden', id !== 'custom');
    };
    box.appendChild(b);
  }
  ['cs1', 'cs2', 'cs3'].forEach((s, k) => {
    const sel = $(s);
    for (const [id, name] of u.skills) { const o = el('option', '', name); o.value = id; sel.appendChild(o); }
    sel.value = [0, 3, 7][k];
  });
  $('bstart').onclick = () => {
    if (save && !confirm('Start a new character? Thy saved hero will be replaced.')) return;
    const name = ($('cname').value || 'Stranger').replace(/[:\n]/g, '').slice(0, 16);
    let c = `create:${name}:${gender}:${hair}:${tmpl}`;
    if (tmpl === 'custom') c += `:${$('cs1').value}:${$('cs2').value}:${$('cs3').value}`;
    cmd(c);
    saveGame();
  };
}

// ------------------------------------------------------------------ input
const pointers = new Map();
// a touch that began on the world and opened a window ends in a click on
// whatever of the window has come up under the finger: that one is not meant
let onWorld = false;
window.addEventListener('pointerdown', (e) => { onWorld = e.target === canvas; }, true);
win.addEventListener('click', (e) => { if (onWorld && e.detail) { e.stopPropagation(); e.preventDefault(); } }, true);
let pinchD = 0;
function rel(e) { return [e.clientX, e.clientY / ASPECT]; }
// in the build studio the view is moved by two fingers, or by the mouse
// with its middle or right button
let panAt = null;
canvas.addEventListener('pointerdown', (e) => {
  canvas.setPointerCapture(e.pointerId);
  if (Studio.on && e.pointerType === 'mouse' && e.button !== 0) { panAt = rel(e); return; }
  pointers.set(e.pointerId, rel(e));
  if (pointers.size === 1) ex.ptr_down(...rel(e));
  else { ex.ptr_cancel(); pinchD = pinchDist(); }
});
canvas.addEventListener('pointerleave', () => { mouseAt = null; });
canvas.addEventListener('pointermove', (e) => {
  if (e.pointerType === 'mouse') mouseAt = rel(e);
  if (panAt) { const p = rel(e); ex.studio_pan(p[0] - panAt[0], p[1] - panAt[1]); panAt = p; return; }
  if (!pointers.has(e.pointerId)) { if (Studio.on && e.pointerType === 'mouse') ex.studio_hover(...rel(e)); return; }
  const mid = Studio.on && pointers.size === 2 ? pinchMid() : null;
  pointers.set(e.pointerId, rel(e));
  if (mid) { const m = pinchMid(); ex.studio_pan(m[0] - mid[0], m[1] - mid[1]); }
  if (pointers.size === 1) ex.ptr_move(...rel(e));
  else if (pointers.size === 2) {
    const d = pinchDist();
    if (pinchD > 0 && d > 0) ex.zoom(d / pinchD);
    pinchD = d;
  }
});
function up(e) {
  if (panAt && !pointers.has(e.pointerId)) { panAt = null; return; }
  if (!pointers.has(e.pointerId)) return;
  const wasSingle = pointers.size === 1;
  pointers.delete(e.pointerId);
  if (wasSingle) { ex.ptr_up(...rel(e)); refreshUI(); }
}
canvas.addEventListener('pointerup', up);
canvas.addEventListener('pointercancel', (e) => { panAt = null; pointers.delete(e.pointerId); ex.ptr_cancel(); });
canvas.addEventListener('contextmenu', (e) => e.preventDefault());
canvas.addEventListener('wheel', (e) => { e.preventDefault(); ex.zoom(e.deltaY < 0 ? 1.1 : 1 / 1.1); }, { passive: false });
function pinchMid() {
  const p = [...pointers.values()];
  return [(p[0][0] + p[1][0]) / 2, (p[0][1] + p[1][1]) / 2];
}
function pinchDist() {
  const p = [...pointers.values()];
  return p.length < 2 ? 0 : Math.hypot(p[0][0] - p[1][0], p[0][1] - p[1][1]);
}
document.querySelectorAll('[data-cmd]').forEach((b) => b.addEventListener('click', (e) => { e.stopPropagation(); cmd(b.dataset.cmd); }));

// combat buttons: block is held, kick is tapped
const bblock = $('bblock');
let blockHeld = false;
function setBlock(on) { if (blockHeld === on) return; blockHeld = on; cmd(on ? 'block:1' : 'block:0'); }
bblock.addEventListener('pointerdown', (e) => { e.preventDefault(); bblock.setPointerCapture(e.pointerId); setBlock(true); });
['pointerup', 'pointercancel', 'lostpointercapture'].forEach((ev) => bblock.addEventListener(ev, () => setBlock(false)));
$('bfury').addEventListener('pointerdown', (e) => { e.preventDefault(); cmd('fury'); });
$('bhup').addEventListener('pointerdown', (e) => { e.preventDefault(); cmd('hup'); });
$('bkick').addEventListener('pointerdown', (e) => { e.preventDefault(); cmd('kick'); });
$('bhide').addEventListener('pointerdown', (e) => { e.preventDefault(); cmd('hide'); });
$('bsleep').addEventListener('pointerdown', (e) => { e.preventDefault(); cmd('sleep'); });
$('btrack').addEventListener('pointerdown', (e) => { e.preventDefault(); cmd('track'); });
document.querySelectorAll('.bjump').forEach((b) => b.addEventListener('pointerdown', (e) => { e.preventDefault(); cmd('jump'); }));

const typing = (e) => /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName);
let keyBits = 0;
const KEYMAP = { ArrowUp: 1, KeyW: 1, ArrowRight: 2, KeyD: 2, ArrowDown: 4, KeyS: 4, ArrowLeft: 8, KeyA: 8 };
window.addEventListener('keydown', (e) => {
  if (ex && created && e.code === 'Backquote' && e.target !== conIn && !typing(e)) {
    e.preventDefault(); conOpen(!conShown()); return;
  }
  if (!ex || !created || typing(e)) return;
  if (sceneWas !== 'null' && sceneWas) {
    if (e.target.tagName === 'BUTTON' && (e.code === 'Enter' || e.code === 'Space')) return;
    if (e.code === 'Escape') cmd('scene:skip'); else if (e.code === 'Space' || e.code === 'Enter') cmd('scene:next'); else if (/^Digit[1-9]$/.test(e.code)) cmd(`scene:pick:${+e.code[5] - 1}`);
    e.preventDefault();
    return;
  }
  if (crowOn) {
    if (KEYMAP[e.code]) { keyBits |= KEYMAP[e.code]; ex.keys(keyBits); } else if (e.code === 'Escape') cmd('crow:down');
    else if ((e.code === 'Space' || e.code === 'Enter') && e.target.tagName !== 'BUTTON') cmd('crow:next'); else return;
    if (e.target.tagName !== 'BUTTON' || e.code === 'Escape') e.preventDefault();
    return;
  }
  if (Studio.reading || (Studio.on && Studio.key(e))) return;
  if (bmOpen && e.code === 'Escape') { closeBigMap(); return; }
  if (KEYMAP[e.code]) { keyBits |= KEYMAP[e.code]; ex.keys(keyBits); e.preventDefault(); return; }
  if (Studio.on) return;
  const k = e.code;
  if (k === 'Tab') { e.preventDefault(); cmd('war'); }
  else if (k === 'KeyB') cmd('bandage');
  else if (k === 'KeyO') cmd('lamp');
  else if (k === 'KeyN') cmd('sound');
  else if (k === 'KeyU') cmd('music');
  else if (k === 'KeyP' || k === 'KeyI') cmd('toggle:pack');
  else if (k === 'KeyK') cmd('toggle:skills');
  else if (k === 'KeyM') { if (bmOpen) closeBigMap(); else openBigMap(); }
  else if (k === 'KeyL') cmd('toggle:map');
  else if (k === 'KeyC') cmd('toggle:chronicle');
  else if (k === 'KeyJ') cmd('toggle:journal');
  else if (k === 'KeyH') cmd('potion');
  else if (k === 'KeyR') cmd('lastspell');
  else if (k === 'Escape') cmd('escape');
  else if (k === 'Space' && lastHud && lastHud.race) { e.preventDefault(); if (!e.repeat) cmd('hup'); }
  else if (k === 'Space') { e.preventDefault(); if (!e.repeat) setBlock(true); }
  else if (k === 'KeyF') cmd('kick');
  else if (k === 'KeyV') cmd('fury');
  else if (k === 'KeyQ') cmd('jump');
  else if (k === 'KeyE') cmd('ride');
  else if (k === 'KeyX') cmd('hide');
  else if (k === 'KeyT') cmd('track');
  else if (k === 'KeyZ') cmd('sleep');
  else if (/^Digit[1-9]$/.test(k)) cmd(`cast:${+k.slice(5) - 1}`);
});
window.addEventListener('keyup', (e) => {
  if (e.code === 'Space') setBlock(false);
  if (KEYMAP[e.code]) { keyBits &= ~KEYMAP[e.code]; if (ex) ex.keys(keyBits); }
});
window.addEventListener('blur', () => { keyBits = 0; if (ex) { ex.keys(0); setBlock(false); } });

// ------------------------------------------------------------------ console
// The developer's console, as in Quake: ` (backquote) opens and closes it,
// as does Console at the foot of the Help window. Lines go to the core
// (`console` in src/lib.rs, src/game/console.rs); `clear`, `fps`,
// `fpscap` and `canvas` are the host's. Tab (or ⇥) completes, ↑↓ walk the history, kept between
// visits.
const conEl = $('console'), conLog = $('conlog'), conIn = $('conin'), conSugg = $('consugg'), fpsEl = $('fps');
const CON_HIST = 'brodilka.console.history';
let conHist = [];
try { conHist = JSON.parse(lsGet(CON_HIST) || '[]'); } catch (_) { conHist = []; }
let conPos = conHist.length, conGreeted = false, fpsOn = false, fpsN = 0, fpsT = 0;
function conShown() { return !conEl.classList.contains('hidden'); }
function conPrint(text, cls) {
  for (const l of String(text).split('\n')) {
    const d = document.createElement('div');
    const err = l.startsWith('! ');
    d.className = cls || (err ? 'err' : '');
    d.textContent = err ? l.slice(2) : l;
    conLog.appendChild(d);
  }
  while (conLog.childNodes.length > 400) conLog.removeChild(conLog.firstChild);
  conLog.scrollTop = conLog.scrollHeight;
}
function conOpen(on) {
  conEl.classList.toggle('hidden', !on);
  if (!on) { conIn.blur(); conSugg.textContent = ''; return; }
  if (!conGreeted) { conGreeted = true; conPrint('Brodilka console. Type help for the commands.', 'sys'); }
  // all keys come here while it is open: let go of any held
  keyBits = 0; if (ex) ex.keys(0);
  conIn.focus();
  conSuggest();
}
function conRun(line) {
  line = line.trim();
  if (!line) return;
  conPrint('] ' + line, 'cmd');
  if (conHist[conHist.length - 1] !== line) conHist.push(line);
  if (conHist.length > 60) conHist = conHist.slice(-60);
  lsSet(CON_HIST, JSON.stringify(conHist));
  conPos = conHist.length;
  const w = line.split(/\s+/)[0].toLowerCase();
  if (w === 'clear' || w === 'cls') { conLog.textContent = ''; return; }
  if (w === 'fps') { fpsOn = !fpsOn; fpsEl.classList.toggle('hidden', !fpsOn); conPrint('fps ' + (fpsOn ? 'on' : 'off')); if (fpsOn) conPrint(gpuName()); return; }
  if (w === 'canvas') {
    const v = (line.split(/\s+/)[1] || '').toLowerCase();
    if (v === 'gpu' || v === 'memory') { lsSet(CANVAS_KEY, v); conPrint(`canvas ${v}, once the page is reloaded`); }
    else conPrint(`canvas ${inMemory ? 'memory' : 'gpu'} (canvas gpu | canvas memory: where the world is painted)`);
    return;
  }
  if (w === 'seethrough' || w === 'see') {
    const a = line.split(/\s+/).slice(1).map((v) => v.toLowerCase());
    const v = { ...see };
    for (const x of a) {
      const k = SEE_NAMES.indexOf(x);
      if (k >= 0) v.size = k;
      else if (/^\d+%?$/.test(x)) v.show = Math.max(0, Math.min(90, parseInt(x, 10)));
    }
    if (a.length) setSee(v);
    conPrint(`seethrough ${SEE_NAMES[see.size]} ${see.show}% (seethrough off | small | medium | large, and how much shows inside it, 0-90%)`);
    return;
  }
  if (w === 'mind') { const v = line.split(/\s+/)[1]; conPrint(v ? mindSet(v) : mindSays()); return; }
  if (w === 'fpscap') {
    const v = line.split(/\s+/)[1];
    if (v !== undefined) {
      const n = v === 'auto' ? -1 : Math.max(0, Math.min(240, parseInt(v, 10) || 0));
      fpsCap = n; lsSet(FPS_KEY, String(n));
    }
    const shown = fpsCap < 0 ? 'auto (60 moving, 30 at rest, fewer left alone)' : fpsCap || 'off';
    conPrint(`fpscap ${shown} (fpscap auto | 30 | 60 | 0 for no cap; lower runs cooler)`);
    return;
  }
  if (!ex) { conPrint('! the realm is not loaded'); return; }
  if (w === 'studio' || w === 'build') {
    // the plan's file is the host's
    const m = Studio.console((line.split(/\s+/)[1] || '').toLowerCase());
    if (m !== null) { if (m) conPrint(m); return; }
  }
  let out;
  try { out = outStr(ex.console(writeIn(line))); } catch (e) { out = '! ' + e; }
  if (out) conPrint(out);
  refreshUI(true);
}
function conCompletions() {
  if (!ex || !ex.console_complete) return [];
  const r = outStr(ex.console_complete(writeIn(conIn.value)));
  return r ? r.split('\n') : [];
}
// the longest start the ways to finish share
function conCommon(v) {
  let p = v[0];
  for (const s of v) while (!s.startsWith(p)) p = p.slice(0, -1);
  return p;
}
function conComplete() {
  const v = conCompletions();
  if (!v.length) return;
  if (v.length === 1) conIn.value = v[0];
  else {
    const p = conCommon(v);
    if (p.length > conIn.value.length) conIn.value = p;
    else conPrint(v.map((x) => x.trim().split(' ').pop()).join('  '), 'sys');
  }
  conSuggest();
}
// tappable ways to finish the line, for a phone's keyboard without Tab
function conSuggest() {
  conSugg.textContent = '';
  const v = conCompletions().slice(0, 40);
  if (v.length === 1 && v[0].trim() === conIn.value.trim()) return;
  for (const s of v) {
    const b = document.createElement('button');
    b.textContent = s.trim().split(' ').pop();
    b.addEventListener('pointerdown', (e) => { e.preventDefault(); conIn.value = s; conSuggest(); conIn.focus(); });
    conSugg.appendChild(b);
  }
}
function conHistory(d) {
  if (!conHist.length) return;
  conPos = Math.max(0, Math.min(conHist.length, conPos + d));
  conIn.value = conHist[conPos] || '';
  conSuggest();
}
conIn.addEventListener('keydown', (e) => {
  e.stopPropagation();
  if (e.key === 'Enter') { e.preventDefault(); const l = conIn.value; conIn.value = ''; conRun(l); conSuggest(); }
  else if (e.key === 'Tab') { e.preventDefault(); conComplete(); }
  else if (e.key === 'ArrowUp') { e.preventDefault(); conHistory(-1); }
  else if (e.key === 'ArrowDown') { e.preventDefault(); conHistory(1); }
  else if (e.key === 'Escape' || e.code === 'Backquote') { e.preventDefault(); conOpen(false); }
});
conIn.addEventListener('input', conSuggest);
$('contab').addEventListener('pointerdown', (e) => { e.preventDefault(); conComplete(); conIn.focus(); });
$('conhist').addEventListener('pointerdown', (e) => { e.preventDefault(); conHistory(-1); conIn.focus(); });
$('conclose').addEventListener('pointerdown', (e) => { e.preventDefault(); conOpen(false); });
// frames a second, the milliseconds of script one takes, and the screen's rate
let fpsMs = 0;
function fpsTick(now) {
  if (!fpsOn) return;
  fpsN++;
  fpsMs += performance.now() - frameT0;
  if (now - fpsT >= 500) {
    fpsEl.textContent = `${Math.round(fpsN * 1000 / (now - fpsT))} fps · ${(fpsMs / fpsN).toFixed(1)} ms · ${Math.round(1000 / tick)} Hz`;
    fpsN = 0; fpsMs = 0; fpsT = now;
  }
}
// what draws the page: a name with "SwiftShader" or "Basic Render" in it
// means the browser isn't using the graphics card at all
function gpuName() {
  if (!gl) return 'no WebGL: plain 2D canvas';
  const x = gl.getExtension('WEBGL_debug_renderer_info');
  return 'GPU: ' + gl.getParameter(x ? x.UNMASKED_RENDERER_WEBGL : gl.RENDERER);
}

// ------------------------------------------------------------------ saving
// what day it is out here: the celebrations of the game are kept on it too
function handToday() { const d = new Date(); if (ex.today) ex.today(d.getMonth() + 1, d.getDate()); }
// the endings of quests found by any character played here
const FOUND_KEY = 'brodilka.endings';
function handFound() {
  handToday();
  if (!ex.found_hand) return;
  const b = enc.encode(lsGet(FOUND_KEY) || '');
  const at = ex.pack_buf(b.length); // (which may move the memory)
  new Uint8Array(mem(), at, b.length).set(b);
  ex.found_hand(b.length);
}
function keepFound() {
  // (another tab may have found some since)
  handFound();
  const n = ex.found_take ? ex.found_take() : 0;
  if (n > 0) lsSet(FOUND_KEY, outStr(n));
}
function saveGame() {
  if (!ex || !created) return;
  keepFound();
  const n = ex.save();
  if (n > 0) try { localStorage.setItem(SAVE_KEY, outStr(n)); } catch (_) { /* storage may be unavailable */ }
}
setInterval(saveGame, 15000);
document.addEventListener('visibilitychange', () => { if (document.hidden) saveGame(); });
window.addEventListener('pagehide', saveGame);

// ------------------------------------------------------------------ main loop
// Frames drawn per second, about (see `skipFrame`). A phone's screen may refresh 90 or 120
// times a second, and drawing the world that often only heats it. On a
// phone the cap is "auto" by default: 60 while you walk or fight (anything
// less makes walking judder), 30 standing still (where it can't be seen), and
// fewer yet when nobody has touched it for a while and nothing is afoot.
// `fpscap` in the console changes it: auto (-1), a number, or 0 for none.
const FPS_KEY = 'brodilka.fpscap';
let fpsCap = (() => { const v = parseInt(lsGet(FPS_KEY), 10); return Number.isFinite(v) ? v : coarse ? -1 : 60; })();
// the cap this frame: auto follows the game (Rust's `lively`)
const capNow = () => {
  if (fpsCap >= 0) return fpsCap;
  if (ex && ex.lively && ex.lively()) { touched = performance.now(); return 60; }
  // (one who looks on touches nothing, and is there all the same)
  if (crowOn) return 30;
  const idle = performance.now() - touched;
  return idle < 20000 ? 30 : idle < 120000 ? 20 : 12;
};
let touched = performance.now();
// any touch, click or key draws the very next frame, capped or not, so
// the game answers at once
let kicked = false;
const kick = () => { kicked = true; touched = performance.now(); };
window.addEventListener('pointerdown', kick, true);
window.addEventListener('pointerup', kick, true);
window.addEventListener('keydown', kick, true);
window.addEventListener('pointermove', () => { touched = performance.now(); }, true);
let last = performance.now(), frameNo = 0;
// the time between two of the screen's own refreshes, as measured
let tick = 1000 / 60, lastTick = 0;
// Whether to let this refresh go by without drawing.
// A phone draws at most `cap` frames a second. A computer may refresh 75, 90,
// 144 or 165 times a second, which 60 doesn't divide: never going over the
// cap drew every second or third refresh there, 37 to 55 frames a second. So
// it waits only while the next refresh would still keep up with the cap:
// 60 at 60, 120 or 240 Hz, 72 at 144 Hz, 75 at 75 Hz.
function skipFrame(now, cap) {
  const d = now - lastTick;
  lastTick = now;
  if (d > 2 && d < 50) tick += (d - tick) * (d < tick ? 0.1 : 0.03);
  if (kicked || cap <= 0) return false;
  // (a little slack, as the screen's ticks wobble)
  if (coarse) return now - last < 1000 / cap - 2;
  return (Math.round((now - last) / tick) + 1) * tick <= 1000 / cap + 0.7;
}
// After a character is made or continued, the figures in view are baked behind
// the loading screen before play starts. Nothing is drawn meanwhile: nobody
// sees it, and it took longer than the baking. In a crowded town on a slow
// phone there may be a lot of them, so after WARM_MS play starts regardless
// (the player's own figure and the nearest come first) and the rest are baked
// as it goes on.
const WARM_MS = 8000;
let wasCreated = false, warm = null;
// true once play may start
function warmUp(now) {
  if (!warm.t0) { warm.t0 = now; loadShow('Preparing thy figure…', 0); }
  const rem = ex.preload(40);
  pollAtlases();
  if (rem === 0 || now - warm.t0 > WARM_MS) return true;
  warm.max = Math.max(warm.max, rem);
  warm.shown = Math.max(warm.shown, 1 - rem / warm.max);
  loadProgress(warm.shown);
  return false;
}
// The time a frame moves the world on by, in seconds. A frame's own time
// wobbles (17 ms, 15, 18, or 33 then 50 when every other refresh is skipped)
// and a walker moved by it jitters though the frames come evenly. So it is
// rounded to a whole number of the screen's refreshes, and what rounding
// took off or added is carried into the next frame, so the clock keeps time.
let dtCarry = 0;
function smoothDt(ms) {
  if (!(ms > 0) || ms > 250) { dtCarry = 0; return Math.min(0.1, Math.max(0, ms || 0) / 1000); }
  const raw = ms + dtCarry;
  const q = Math.max(1, Math.round(raw / tick)) * tick;
  dtCarry = Math.max(-tick, Math.min(tick, raw - q));
  return Math.min(0.1, q / 1000);
}
let frameT0 = 0; // when this frame's work began
// frames that failed one after another: one bad frame is let go by, but when
// they keep failing the player is told, and why
let failed = 0;
const FAILED_MAX = 30;
function loop(now) {
  // asked for first, so that an error in a frame can't stop the game for good
  requestAnimationFrame(loop);
  if (!warm && skipFrame(now, capNow())) return;
  try {
    frame(now);
    if (failed >= FAILED_MAX) loadDone();
    failed = 0;
  } catch (e) {
    if (failed++ === 0) console.error(e);
    if (warm) { warm = null; loadDone(); }
    if (failed === FAILED_MAX) loadShow(`The realm has faltered: ${e && e.message || e}. Reload the page to go on.`);
  }
}
function frame(now) {
  frameT0 = performance.now();
  kicked = false;
  let dt = smoothDt(now - last);
  last = now;
  if (created && !wasCreated) warm = { max: 1, shown: 0, t0: 0 };
  wasCreated = created;
  const warmed = !!warm;
  if (warm) {
    if (!warmUp(now)) return;
    warm = null;
    dt = 0; // the world stood still meanwhile
  }
  ex.frame(dt);
  if (created && ex.sfx_drain && typeof Sound !== 'undefined') {
    const n = ex.sfx_drain();
    if (n) Sound.play(outStr(n));
    if (frameNo % 20 === 0) { try { Sound.setAmbience(JSON.parse(outStr(ex.ambience()))); } catch (_) {} }
    Sound.tick();
  }
  pollAtlases();
  const U = new Uint32Array(mem(), ex.cmd_ptr(), ex.cmd_len());
  const F = new Float32Array(mem(), ex.cmd_ptr(), ex.cmd_len());
  const S = new Uint8Array(mem(), ex.str_ptr(), ex.str_len());
  present(U, F, S);
  // the first frame is drawn: now it may be seen
  if (warmed) loadDone();
  if (ex.mini_ver && ex.mini_ver() !== miniVer) { miniVer = ex.mini_ver(); buildMinimap(); }
  if (created && (frameNo++ % 3 === 0)) drawRadar();
  if (bmOpen && frameNo % 10 === 0) drawBigMap();
  fpsTick(now);
  refreshUI();
}

// ------------------------------------------------------------------ loading screen
function loadShow(text, p) {
  $('loading').classList.remove('hidden');
  if (text) $('ldtext').textContent = text;
  if (p !== undefined) loadProgress(p);
}
function loadProgress(p) { $('ldfill').style.width = `${(100 * Math.max(0, Math.min(1, p))).toFixed(1)}%`; }
function loadDone() { $('loading').classList.add('hidden'); }
// let the browser paint (the status line, the bar) before more heavy work
const nextPaint = () => new Promise((r) => requestAnimationFrame(() => setTimeout(r, 0)));
// the game, with how far it has come in: a byte count when the server gives one
async function fetchWasm(onp) {
  const res = await fetch('brodilka.wasm', { cache: 'no-cache' });
  if (!res.ok) throw new Error(`brodilka.wasm: ${res.status}`);
  const total = +res.headers.get('content-length') || 0;
  if (!res.body || !total) return res.arrayBuffer();
  const reader = res.body.getReader();
  const parts = [];
  let got = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    parts.push(value);
    got += value.length;
    // a compressed download counts fewer bytes than arrive
    onp(Math.min(1, got / total));
  }
  const out = new Uint8Array(got);
  let o = 0;
  for (const p of parts) { out.set(p, o); o += p.length; }
  return out.buffer;
}
// Bake the shared atlases and every figure in view (Rust's `preload`),
// a slice at a time so the bar moves, from `p0` to `p1` of the bar.
async function bakeAhead(p0, p1) {
  let max = 1, shown = 0;
  for (;;) {
    const rem = ex.preload(40);
    pollAtlases();
    if (rem === 0) break;
    max = Math.max(max, rem);
    shown = Math.max(shown, 1 - rem / max);
    loadProgress(p0 + (p1 - p0) * shown);
    await nextPaint();
  }
  loadProgress(p1);
}

async function boot() {
  loadShow('Fetching the realm…', 0);
  const imports = { env: { js_log: (p, l) => console.error(readStr(p, l)), js_now: () => performance.now() } };
  // always ask whether the game has changed (a cheap check), so a new
  // version is played as soon as it is deployed, not after the cache expires
  const bytes = await fetchWasm((f) => loadProgress(0.3 * f));
  loadShow('Waking the realm…', 0.3);
  await nextPaint();
  const { instance } = await WebAssembly.instantiate(bytes, imports);
  ex = instance.exports;
  await usePack();
  await Studio.load();
  loadShow('Shaping the land…', 0.35);
  await nextPaint();
  ex.init(WORLD_SEED);
  handFound();
  loadShow('Painting the textures…', 0.5);
  await nextPaint();
  const texs = [];
  for (let k = 0; k < ex.tex_count(); k++) {
    const w = ex.tex_w(k), h = ex.tex_h(k);
    texs.push({ w, h, data: new Uint8Array(mem(), ex.tex_ptr(k), w * h * 4).slice() });
  }
  initArt(texs, new Uint8Array(mem(), ex.pal_ptr(), 768).slice());
  if (ex.ui_img_w) initUiArt();
  resize();
  buildMinimap();
  // the props, the great trees and the folk about the start, all baked now
  // rather than in the first seconds of play, which stuttered
  if (ex.preload) {
    loadShow('Carving the folk and the trees…', 0.6);
    await nextPaint();
    await bakeAhead(0.6, 1);
  }
  loadDone();
  refreshUI(true);
  if (ex.studio_gift) Studio.arrive();
  requestAnimationFrame((t) => { last = t; loop(t); });
}
boot().catch((e) => { $('ldtext').textContent = 'Failed to load the realm: ' + e; console.error(e); });
