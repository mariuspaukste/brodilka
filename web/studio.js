// The build studio's panel (src/game/studio.rs does the building; `studio` in
// the console, or Build at the foot of the Help window, opens it). This draws
// the tools and the catalogue, sends `st:` commands, keeps the plan in this
// browser, and has the small editor for drawing pictures of one's own.
'use strict';

const Studio = (() => {
  const PLAN_KEY = 'brodilka.studio.plan';
  // pieces of the world copied and kept: [name, w, h, text]; and the names
  // of the things last built with
  const PIECES_KEY = 'brodilka.studio.pieces', RECENT_KEY = 'brodilka.studio.recent';
  const list = (k) => { try { const v = JSON.parse(lsGet(k)); return Array.isArray(v) ? v : []; } catch (_) { return []; } };
  let pieces = list(PIECES_KEY), recent = list(RECENT_KEY), find = '';
  let s = { on: false, saved: 0 }; // the studio as the game last told it
  let cat = null, cats = [], tab = null, palette = null;
  let kept = 0, keepT = 0, noteN = 0, noteT = 0;
  const thumbs = new Map();

  const mk = (tag, cls, text) => {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  };
  const btn = (text, fn, cls, title) => {
    const b = mk('button', cls, text);
    if (title) { b.title = title; b.setAttribute('aria-label', title); }
    b.addEventListener('click', (e) => { e.stopPropagation(); fn(b); });
    return b;
  };
  const st = (c) => cmd('st:' + c);
  const big = (fn, text, arg) => {
    // (longer than the command buffer may hold: through the pack's)
    const b = enc.encode(text);
    const ptr = ex.pack_buf(b.length);
    new Uint8Array(mem(), ptr, b.length).set(b);
    if (fn === 'studio_take_') return ex.studio_take(b.length); // (tells if it could)
    return outStr(ex[fn](b.length, arg));
  };

  // ---------------------------------------------------------------- the plan
  // before the world is made: the plan it comes with, and this player's
  async function load() {
    if (!ex.studio_load) return;
    try {
      const r = await fetch('studio/plan.txt', { cache: 'no-cache' });
      if (r.ok) { const bad = big('studio_load', await r.text(), 0); if (bad) console.warn('studio/plan.txt: ' + bad); }
    } catch (_) { /* offline: the world without it */ }
    const mine = lsGet(PLAN_KEY);
    if (mine) { const bad = big('studio_load', mine, 1); if (bad) console.warn('the plan kept here: ' + bad); }
  }
  function keep() {
    clearTimeout(keepT); keepT = 0;
    if (!ex || s.saved === kept) return;
    kept = s.saved;
    const text = outStr(ex.studio_plan(0));
    // (a world begun again from a save starts from the plan as it is now)
    big('studio_load', text, 1);
    if (!lsSet(PLAN_KEY, text)) say('This browser has no room to keep the plan. Export it before leaving.', true);
  }
  window.addEventListener('pagehide', keep);
  document.addEventListener('visibilitychange', () => { if (document.hidden) keep(); });

  async function exportPlan() {
    const text = outStr(ex.studio_plan(1));
    const file = new File([text], 'plan.txt', { type: 'text/plain' });
    if (coarse && navigator.canShare && navigator.canShare({ files: [file] })) {
      try { await navigator.share({ files: [file] }); return 'plan shared'; } catch (e) { if (e.name === 'AbortError') return 'not shared'; }
    }
    const a = mk('a');
    a.href = URL.createObjectURL(file);
    a.download = 'plan.txt';
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
    return 'plan.txt saved; in the repository it goes to web/studio/plan.txt';
  }
  function importPlan() {
    const f = mk('input');
    f.type = 'file';
    f.accept = '.txt,text/plain';
    f.addEventListener('change', async () => {
      if (!f.files[0]) return;
      const text = await f.files[0].text();
      if (!/^plan 1\b/m.test(text)) { say('That file is not a plan.', true); return; }
      if (!confirm('Use this plan in place of thine own? The world is made again with it.')) return;
      replacePlan(text);
    });
    f.click();
  }
  function replacePlan(text) {
    saveGame();
    clearTimeout(keepT);
    s.saved = kept;
    if (text) { if (!lsSet(PLAN_KEY, text)) { say('This browser has no room for that plan.', true); return; } } else lsDel(PLAN_KEY);
    location.reload();
  }
  function resetPlan() {
    if (confirm('Throw away all thou hast built and drawn in the studio? This cannot be undone.')) replacePlan('');
  }
  // the console's `studio export` and so on; null: the game's own to answer
  function console_(word) {
    if (word === 'export') { exportPlan().then((m) => conPrint(m)); return ''; }
    if (word === 'import') { importPlan(); return 'choose a plan.txt'; }
    if (word === 'reset') { resetPlan(); return ''; }
    return null;
  }

  // ---------------------------------------------------------------- pictures
  // an item drawn by the game, its feet at (80, 140), in a canvas of its own
  const T = 200;
  function drawn(n) {
    const len = ex.studio_thumb(n);
    const cv = mk('canvas');
    cv.width = 160; cv.height = T;
    const g = cv.getContext('2d', { willReadFrequently: true });
    g.imageSmoothingEnabled = false;
    if (len) replay(g, new Uint32Array(mem(), ex.thumb_ptr(), len), new Float32Array(mem(), ex.thumb_ptr(), len), new Uint8Array(0), []);
    const d = g.getImageData(0, 0, 160, T).data;
    let x0 = 160, y0 = T, x1 = -1, y1 = -1;
    for (let y = 0; y < T; y++) for (let x = 0; x < 160; x++) {
      if (d[(y * 160 + x) * 4 + 3] > 40) { x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
    }
    return { cv, d, x0, y0, x1, y1, empty: x1 < 0 };
  }
  const SIZE = 52;
  function fit(src, x, y, w, h) {
    const r = Math.min(window.devicePixelRatio || 1, 2);
    const c = mk('canvas', 'pic');
    c.width = c.height = SIZE * r;
    const g = c.getContext('2d');
    const k = Math.min(c.width / w, c.height / (h * ASPECT), 1.5 * r);
    g.imageSmoothingEnabled = k < 1;
    g.imageSmoothingQuality = 'high';
    g.drawImage(src, x, y, w, h, (c.width - w * k) / 2, (c.height - h * k * ASPECT) / 2, w * k, h * k * ASPECT);
    return c;
  }
  function thumb(n) {
    const key = cat[n].cat === 'Shops' ? `${n}/${s.shop}` : n;
    if (!thumbs.has(key)) {
      const p = drawn(n);
      thumbs.set(key, p.empty ? null : fit(p.cv, p.x0, p.y0, p.x1 - p.x0 + 1, p.y1 - p.y0 + 1));
    }
    return thumbs.get(key);
  }
  // a canvas can be in one place only
  function copyOf(c) {
    const o = mk('canvas', 'pic');
    o.width = c.width; o.height = c.height;
    o.getContext('2d').drawImage(c, 0, 0);
    return o;
  }

  // ---------------------------------------------------------------- the panel
  const root = $('studio');
  const top = mk('div', 'sttop'), note = mk('div', 'stnote hidden'), bot = mk('div', 'stbot');
  const tools = mk('div', 'strow sttools'), opts = mk('div', 'strow stopts');
  const tabs = mk('div', 'strow sttabs'), items = mk('div', 'stitems');
  bot.append(tools, opts, tabs, items);
  root.append(top, note, bot);
  note.setAttribute('role', 'status');

  function say(text, warn) {
    note.textContent = text;
    note.classList.remove('hidden');
    note.classList.toggle('warn', !!warn);
    clearTimeout(noteT);
    noteT = setTimeout(() => note.classList.add('hidden'), 4200);
  }

  const TOOLS = [
    ['look', '✋', 'Look', 'Drag to look about (V)'],
    ['item', '🔨', 'Build', 'Build with what is chosen below (B)'],
    ['erase', '🧽', 'Erase', 'Take things away (E)'],
    ['move', '✥', 'Move', 'Drag a thing, or someone, elsewhere (M)'],
    ['pick', '💧', 'Pick', 'Tap a thing to build with it (P)'],
    ['copy', '⬚', 'Copy', 'Drag over a piece of the world to copy it (C)'],
    ['paste', '📋', 'Paste', 'Set down what was copied'],
  ];
  function renderTools() {
    tools.textContent = '';
    for (const [id, ic, name, title] of TOOLS) {
      if (id === 'paste' && !s.clip) continue;
      const b = btn('', () => st('tool:' + id), s.tool === id ? 'on' : '', title);
      b.setAttribute('aria-pressed', s.tool === id);
      b.append(mk('span', '', ic), mk('small', '', name));
      tools.append(b);
    }
  }
  function renderTop() {
    top.textContent = '';
    const u = btn('↶', () => st('undo'), '', 'Undo (Z)'), r = btn('↷', () => st('redo'), '', 'Do again (Shift+Z)');
    u.disabled = !s.undo; r.disabled = !s.redo;
    const fl = mk('span', 'stfl');
    const down = btn('▼', () => st('floor:down'), '', 'A storey down (Page Down)');
    down.disabled = !s.fl;
    fl.append(down, mk('b', '', s.fl ? `Floor ${s.fl}` : 'Ground'), btn('▲', () => st('floor:up'), '', 'A storey up, in the house in the middle of the view (Page Up)'));
    const roofs = btn('Roofs', () => st('roofs'), s.roofs ? 'on' : '', 'Show or lift the roofs');
    const light = btn(s.dusk ? '🌙' : '☀️', () => st('light'), '', s.dusk ? 'By the hour’s own light' : 'By noon’s light');
    const more = btn('⋯', () => menu(), '', 'The plan, and drawing');
    const done = btn('Done', () => leaveMenu(), 'go', 'Shut the studio');
    top.append(u, r, fl, roofs, light, more, done);
  }
  const step = (label, v, lo, hi, fn) => {
    const w = mk('span', 'stfl');
    const a = btn('−', () => fn(v - 1), '', 'Less'), b = btn('+', () => fn(v + 1), '', 'More');
    a.disabled = v <= lo; b.disabled = v >= hi;
    w.append(a, mk('b', '', label), b);
    return w;
  };
  const choose = (list, v, fn, title) => {
    const e = mk('select');
    e.title = title; e.setAttribute('aria-label', title);
    for (const [id, name] of list) { const o = mk('option', '', name); o.value = id; e.append(o); }
    e.value = String(v);
    e.addEventListener('change', () => fn(e.value));
    return e;
  };
  function renderOpts() {
    opts.textContent = '';
    const it = s.item >= 0 ? cat[s.item] : null;
    const act = s.tool === 'item' ? it : null;
    const name = s.art >= 0 ? (s.arts.find((a) => a.id === s.art) || {}).name : it && it.name;
    const HINT = { look: 'Drag to look about; pinch to zoom.', pick: 'Tap a thing to build with it.', move: 'Drag a thing, or someone, to where it is to be.', copy: 'Drag over what to copy; whole houses come too.', paste: 'Tap where to set it down.' };
    if (s.tool === 'paste') {
      opts.append(btn('⟳ Turn it', () => st('turn'), '', 'Turn the piece (R)'), btn('Keep this piece', keepPiece, '', 'Keep it under Pieces, to use again'));
    }
    if (HINT[s.tool]) { opts.append(mk('i', '', HINT[s.tool])); return; }
    if (act && act.cat === 'Houses') opts.append(mk('i', '', 'Drag it out:'));
    else if (s.tool === 'item') opts.append(mk('b', 'stname', name || ''));
    else opts.append(mk('i', '', s.area ? 'Drag over what to clear.' : 'Tap or stroke.'));
    // (a picture that lies flat or is walked through can be painted with)
    const brush = s.tool === 'erase' || (act && act.way === 0) || (s.tool === 'item' && s.art >= 0 && !(s.arts.find((a) => a.id === s.art) || { solid: true }).solid);
    if (act && act.cat === 'Houses') {
      opts.append(step(`${s.up + 1} storey${s.up ? 's' : ''}`, s.up, 0, 4, (v) => st('up:' + v)));
      opts.append(choose(s.kinds.map(([k, n]) => [k, k ? `Furnished: ${n}` : 'Bare rooms']), s.kind, (v) => st('kind:' + v), 'How a new house is furnished'));
      opts.append(mk('i', '', '(Tap a standing house to change its walls.)'));
    }
    if (act && act.cat === 'Shops') {
      opts.append(choose(s.styles, s.shop, (v) => st('shop:' + v), 'The shop’s walls'));
      opts.append(mk('i', '', 'Tap where its door is to be.'));
    }
    if ((act && act.turn) || (s.tool === 'item' && s.art >= 0) || (act && /Inner wall|Archway/.test(act.name))) opts.append(btn(s.turned ? '⟲ Faces left' : '⟳ Faces right', () => st('turn'), '', 'Turn it (R)'));
    if (brush && !s.area) opts.append(step(`Brush ${s.size}`, s.size, 1, 5, (v) => st('size:' + v)));
    if (act && act.cat === 'Nature' && act.way === 0 && (s.area || s.size > 1)) opts.append(step(`${s.dens}%`, s.dens / 10, 1, 10, (v) => st('dens:' + v * 10)));
    if (brush || (act && act.way === 1)) opts.append(btn(act && act.way === 1 ? 'All round' : 'Area', () => st('area'), s.area ? 'on' : '', 'Drag over a rectangle instead'));
    if (act && act.way === 1 && !s.area) opts.append(mk('i', '', 'Drag a line.'));
    if (act && act.cat === 'Alter' && act.way === 3) opts.append(mk('i', '', act.name === 'Door' ? 'Tap a house’s edge.' : 'Tap a house.'));
    if (act && act.cat === 'Beasts') {
      opts.append(step(s.den > 1 ? `A den of ${s.den}` : 'Just one', s.den, 1, 12, (v) => st('den:' + v)));
      opts.append(mk('i', '', s.den > 1 ? 'The slain are replaced in a minute or two.' : 'More, for a den that fills again.'));
    }
    if (act && act.cat === 'Quarters') opts.append(mk('i', '', 'Drag it out, 12 to 48 tiles a side.'));
    if (act && act.way === 2 && act.cat === 'Furniture') opts.append(mk('i', '', 'Drag it out on a floor.'));
  }
  function renderTabs() {
    tabs.textContent = '';
    const box = mk('input', 'stfind');
    box.type = 'search'; box.placeholder = 'Find…'; box.value = find; box.setAttribute('aria-label', 'Find a thing to build with');
    box.addEventListener('input', () => { find = box.value; renderItems(true); });
    box.addEventListener('keydown', (e) => { e.stopPropagation(); if (e.key === 'Escape') { find = ''; box.blur(); renderTabs(); renderItems(true); } });
    // (typing goes on while the panel is drawn again)
    if (tabs.dataset.typing === '1') setTimeout(() => { box.focus(); box.setSelectionRange(find.length, find.length); });
    box.addEventListener('focus', () => { tabs.dataset.typing = '1'; });
    box.addEventListener('blur', () => { if (box.isConnected) tabs.dataset.typing = ''; });
    tabs.append(box);
    for (const c of ['Recent', ...cats, 'Pieces', 'Drawn']) {
      if (c === 'Recent' && !recent.length) continue;
      const b = btn(c, () => { tab = c; find = ''; renderTabs(); renderItems(true); }, c === tab ? 'on' : '');
      b.setAttribute('aria-pressed', c === tab);
      tabs.append(b);
      if (c === tab) setTimeout(() => b.scrollIntoView({ block: 'nearest', inline: 'nearest' }));
    }
  }
  let shownTab = '';
  // the pictures come a few at a time, so a tab opens at once
  let queue = [], working = false;
  function work() {
    const t0 = performance.now();
    while (queue.length && performance.now() - t0 < 8) {
      const [n, slot] = queue.shift();
      if (!slot.isConnected) continue;
      const c = thumb(n);
      if (c) slot.replaceWith(copyOf(c));
    }
    working = queue.length > 0;
    if (working) setTimeout(work, 16);
  }
  function card(name, on, fn, pic) {
    const b = btn('', fn, 'stcard' + (on ? ' on' : ''), name);
    b.setAttribute('aria-pressed', on);
    if (pic) b.append(pic);
    b.append(mk('small', '', name));
    return b;
  }
  function keepPiece() {
    const text = outStr(ex.studio_piece());
    const m = text.match(/^place (\d+) (\d+) /m);
    if (!m) return;
    const name = window.prompt('What is this piece called?', `Piece ${pieces.length + 1}`);
    if (name === null) return;
    pieces.push([name.trim().slice(0, 30) || 'A piece', +m[1] + 1, +m[2] + 1, text]);
    if (!lsSet(PIECES_KEY, JSON.stringify(pieces))) { pieces.pop(); say('This browser has no room to keep it.', true); return; }
    tab = 'Pieces'; renderTabs(); renderItems(true);
    say('Kept, under Pieces.');
  }
  // a piece from above: its ground, houses and trees by colour
  const MAP = ['#2a5582', '#cdb882', '#5b8a38', '#86684a', '#9a9488', '#a8492c', '#6e675c', '#7a5432', '#40382f', '#111', '#8a80a8'];
  function pieceMap(p) {
    const c = mk('canvas');
    c.width = p[1]; c.height = p[2];
    const g = c.getContext('2d');
    for (const l of p[3].split('\n')) {
      if (!l.startsWith('row ')) continue;
      const [, y, x0, ...cells] = l.split(' ');
      let x = +x0;
      for (const e of cells) {
        const [cell, n] = e.split('*'), [t, o] = cell.split('.').map(Number);
        g.fillStyle = o === 2 ? '#5a4a3a' : o === 1 || o === 110 ? '#2e5a22' : MAP[t] || '#000';
        g.fillRect(x, +y, +n || 1, 1);
        x += +n || 1;
      }
    }
    // as the game shows it: a corner at the top
    const w = p[1] + p[2], o = mk('canvas');
    o.width = w * 3; o.height = Math.ceil(w * 1.5);
    const h = o.getContext('2d');
    h.imageSmoothingEnabled = false;
    h.setTransform(3, 1.5, -3, 1.5, p[2] * 3, 0);
    h.drawImage(c, 0, 0);
    return o;
  }
  function pieceCard(p) {
    const c = pieceMap(p);
    return card(`${p[0]} (${p[1]} × ${p[2]})`, false, () => openSheet([
      ['Set it down', 'then tap in the world', () => { if (!big('studio_take_', p[3])) say('That piece cannot be read.', true); refreshUI(true); }],
      ['Forget it', 'what was built with it stays', () => { if (confirm(`Forget ${p[0]}?`)) { pieces = pieces.filter((q) => q !== p); lsSet(PIECES_KEY, JSON.stringify(pieces)); renderItems(true); } }],
    ]), fit(c, 0, 0, c.width, c.height));
  }
  function used(n) {
    const name = `${cat[n].cat}/${cat[n].name}`;
    if (recent[0] === name) return;
    recent = [name, ...recent.filter((r) => r !== name)].slice(0, 16);
    lsSet(RECENT_KEY, JSON.stringify(recent));
  }
  function renderItems(force) {
    const key = tab + find + (tab === 'Shops' ? s.shop : '') + (tab === 'Drawn' ? s.artn : '');
    if (!force && key === shownTab) {
      [...items.children].forEach((b) => { const on = b.dataset.k === (s.art >= 0 ? 'a' + s.art : 'i' + s.item); b.classList.toggle('on', on); b.setAttribute('aria-pressed', on); });
      return;
    }
    shownTab = key;
    items.textContent = '';
    queue = [];
    if (!find && tab === 'Pieces') {
      for (const p of pieces) items.append(pieceCard(p));
      if (!pieces.length) items.append(mk('p', 'stempty', 'Copy a part of the world, then press “Keep this piece”, and it is here to use again.'));
      return;
    }
    if (!find && tab === 'Drawn') {
      items.append(card('Draw a new one', false, () => Easel.open(null), mk('div', 'pic plus', '+')));
      for (const a of s.arts) {
        const p = readArt(outStr(ex.studio_art(a.id))), c = artCanvas(p);
        const pic = mk('div', 'pic');
        pic.append(fit(c, 0, 0, p.w, p.h));
        if (p.frames.length > 1) pic.append(mk('span', 'sttag', `${p.frames.length} frames`));
        const b = card(a.name, a.id === s.art, () => st('art:' + a.id), pic);
        b.dataset.k = 'a' + a.id;
        items.append(b);
        if (a.id === s.art) items.append(card('Redraw it', false, () => Easel.open(a), mk('div', 'pic plus', '✎')));
      }
      return;
    }
    const q = find.trim().toLowerCase();
    let shown = cat.map((t, n) => n);
    if (q) shown = shown.filter((n) => `${cat[n].name} ${cat[n].cat}`.toLowerCase().includes(q)).slice(0, 60);
    else if (tab === 'Recent') shown = recent.map((r) => cat.findIndex((t) => `${t.cat}/${t.name}` === r)).filter((n) => n >= 0);
    else shown = shown.filter((n) => cat[n].cat === tab);
    if (!shown.length) items.append(mk('p', 'stempty', 'Nothing by that name.'));
    shown.forEach((n) => {
      const t = cat[n];
      const slot = t.pic ? mk('div', 'pic') : null;
      const b = card(t.name, s.art < 0 && n === s.item, () => { used(n); st('item:' + n); }, slot);
      if (!t.pic) b.classList.add('word');
      b.dataset.k = 'i' + n;
      items.append(b);
      if (slot) queue.push([n, slot]);
    });
    items.scrollLeft = 0;
    if (!working) { working = true; setTimeout(work, 0); }
  }

  // small sheets over the panel
  let sheet = null;
  function closeSheet() { if (sheet) { sheet.remove(); sheet = null; } }
  function openSheet(list) {
    closeSheet();
    sheet = mk('div', 'stsheet');
    const box = mk('div', 'gump');
    for (const [name, sub, fn] of list) {
      const b = btn('', () => { closeSheet(); fn(); });
      b.append(mk('b', '', name), mk('small', '', sub));
      box.append(b);
    }
    sheet.append(box);
    sheet.addEventListener('click', closeSheet);
    root.append(sheet);
    box.querySelector('button').focus();
  }
  // the named places, those of one's own first
  function goTo() {
    const all = outStr(ex.console_complete(writeIn('tp '))).split('\n').map((l) => l.replace(/^tp /, '').trim()).filter((n) => n && n !== 'gate');
    closeSheet();
    sheet = mk('div', 'stsheet');
    const box = mk('div', 'gump'), q = mk('input'), out = mk('div', 'stplaces');
    q.type = 'search'; q.placeholder = 'Go to…'; q.setAttribute('aria-label', 'Go to a place');
    const draw = () => {
      out.textContent = '';
      for (const n of [...new Set(all)].filter((n) => n.toLowerCase().includes(q.value.trim().toLowerCase()))) {
        out.append(btn(n, () => { closeSheet(); const r = outStr(ex.console(writeIn('tp ' + n))); if (r.startsWith('!')) say(r.slice(2), true); refreshUI(true); }));
      }
    };
    q.addEventListener('input', draw);
    q.addEventListener('keydown', (e) => { e.stopPropagation(); if (e.key === 'Escape') closeSheet(); else if (e.key === 'Enter' && out.firstChild) out.firstChild.click(); });
    draw();
    box.append(q, out);
    box.addEventListener('click', (e) => e.stopPropagation());
    sheet.append(box);
    sheet.addEventListener('click', closeSheet);
    root.append(sheet);
    if (!coarse) q.focus();
  }
  const menu = () => openSheet([
    ['Go to a place', 'a town, a realm, or one thou hast named (G)', goTo],
    ['Draw a picture', 'pixel art of thine own, to set down in the world', () => Easel.open(null)],
    ['Export the plan', 'everything built, as plan.txt', () => exportPlan().then((m) => say(m))],
    ['Import a plan', 'in place of the one here', importPlan],
    ['Start over', 'throw away what was built in this browser', resetPlan],
  ]);
  const leaveMenu = () => openSheet([
    ['Walk here', 'go on playing where the view is', () => st('leave:here')],
    ['Go back', 'to where thou stoodst before', () => st('leave')],
  ]);

  // the game has something to tell
  let was = '';
  function refresh() {
    if (!ex || !ex.studio_json) return;
    const j = outStr(ex.studio_json());
    if (j === was) return;
    was = j;
    const before = s.on;
    s = JSON.parse(j);
    if (s.saved !== kept && !keepT) keepT = setTimeout(keep, 700);
    if (s.on !== before) {
      document.body.classList.toggle('studio', s.on);
      root.classList.toggle('hidden', !s.on);
      if (s.on) { conOpen(false); tab = tab || 'Ground'; thumbs.clear(); shownTab = ''; } else { closeSheet(); keep(); }
    }
    if (!s.on) return;
    if (!cat) {
      cat = JSON.parse(outStr(ex.studio_catalog()));
      for (const t of cat) if (!cats.includes(t.cat)) cats.push(t.cat);
    }
    // what was picked up out of the world shows its own tab
    const at = s.art >= 0 ? 'Drawn' : cat[s.item].cat;
    if (s.tool === 'item' && lastPick !== `${s.item}/${s.art}`) { if (lastPick && at !== tab && tab !== 'Recent' && !find) tab = at; lastPick = `${s.item}/${s.art}`; }
    renderTop(); renderTools(); renderOpts(); renderTabs(); renderItems(false);
    cover();
    if (s.note[0] !== noteN) { noteN = s.note[0]; if (s.note[1]) say(s.note[1]); }
    if (s.ask) {
      const [what, x, y, now] = s.ask;
      // (after this frame's work, not in the midst of it)
      setTimeout(() => {
        const a = window.prompt(what === 'sign' ? 'What does the sign say?' : 'What is this place called? (It is written on the map.)', now);
        if (a === null) st('unsaid'); else st(`say:${what}:${x}:${y}:${a.replace(/\n/g, ' ')}`);
      });
    }
  }
  let lastPick = '';
  // how much of the world the panel hides, for the game to look at the rest
  let covered = '';
  function cover() {
    const side = matchMedia('(min-width: 800px)').matches;
    const c = `${(top.offsetHeight / ASPECT).toFixed(1)}:${side ? 0 : (bot.offsetHeight / ASPECT).toFixed(1)}:${side ? bot.offsetWidth : 0}`;
    if (c !== covered) { covered = c; setTimeout(() => { if (s.on) st('cover:' + c); }); }
  }
  window.addEventListener('resize', () => { if (s.on) cover(); });

  function key(e) {
    if (Easel.on || e.altKey) return Easel.on;
    const k = e.code;
    if (k === 'KeyZ') st(e.shiftKey ? 'redo' : 'undo');
    else if (k === 'KeyY') st('redo');
    else if (e.ctrlKey || e.metaKey) return false;
    else if (k === 'KeyV') st('tool:look');
    else if (k === 'KeyB') st('tool:item');
    else if (k === 'KeyE') st('tool:erase');
    else if (k === 'KeyP') st('tool:pick');
    else if (k === 'KeyM') st('tool:move');
    else if (k === 'KeyG') goTo();
    else if (k === 'Slash') tabs.querySelector('input').focus();
    else if (k === 'KeyC') st('tool:copy');
    else if (k === 'KeyR') st('turn');
    else if (k === 'BracketLeft') st('size:' + (s.size - 1));
    else if (k === 'BracketRight') st('size:' + (s.size + 1));
    else if (k === 'PageUp') st('floor:up');
    else if (k === 'PageDown') st('floor:down');
    else if (k === 'Escape') { if (sheet) closeSheet(); else st('tool:look'); }
    else return false;
    e.preventDefault();
    return true;
  }

  // ---------------------------------------------------------------- drawing
  // A picture is a grid of the game's own 256 colours (-1: see-through).
  function pal() {
    if (!palette) palette = new Uint8Array(mem(), ex.pal_ptr(), 768).slice();
    return palette;
  }
  function readArt(text) {
    const l = text.trim().split('\n');
    const [, id, w, h, foot, manner, ...name] = l[0].split(' ');
    const [kind, ...how] = manner.split(':'), glow = how[how.length - 1] === 'glow';
    const n = how.length - glow ? +how[0] : 1, fps = how.length - glow ? +how[1] : 6;
    const px = [];
    for (const r of l.slice(1)) { const t = r.slice(3); for (let i = 0; i < t.length; i += 2) px.push(t[i] === '.' ? -1 : parseInt(t.substr(i, 2), 16)); }
    const one = w * h, frames = Array.from({ length: n }, (_, i) => px.slice(i * one, (i + 1) * one));
    return { id: +id, w: +w, h: +h, foot: +foot, kind, glow, fps, name: name.join(' '), frames, at: 0, px: frames[0] };
  }
  function writeArt(p) {
    let o = `art ${p.id} ${p.w} ${p.h} ${p.foot} ${p.kind}${p.frames.length > 1 ? `:${p.frames.length}:${p.fps}` : ''}${p.glow ? ':glow' : ''} ${p.name}\n`;
    for (const px of p.frames) for (let y = 0; y < p.h; y++) o += 'px ' + px.slice(y * p.w, (y + 1) * p.w).map((c) => c < 0 ? '..' : c.toString(16).padStart(2, '0')).join('') + '\n';
    return o;
  }
  function artCanvas(p, px = p.px) {
    const c = mk('canvas');
    c.width = p.w; c.height = p.h;
    const d = new ImageData(p.w, p.h), P = pal();
    px.forEach((v, i) => { if (v >= 0) { d.data[i * 4] = P[v * 3]; d.data[i * 4 + 1] = P[v * 3 + 1]; d.data[i * 4 + 2] = P[v * 3 + 2]; d.data[i * 4 + 3] = 255; } });
    c.getContext('2d').putImageData(d, 0, 0);
    return c;
  }
  function nearest(r, g, b) {
    const P = pal();
    let best = 0, bd = 1e9;
    for (let k = 0; k < 256; k++) {
      const dr = P[k * 3] - r, dg = P[k * 3 + 1] - g, db = P[k * 3 + 2] - b;
      const d = dr * dr * 2 + dg * dg * 4 + db * db * 3;
      if (d < bd) { bd = d; best = k; }
    }
    return best;
  }

  const Easel = (() => {
    const E = $('easel');
    let p = null, col_ = 1, tool = 'pen', mirror = false, back = [], fwd = [], on = false, drag = null, fresh = true, ghost = true, playing = false, playT = 0;
    const FRAMES = 8;
    const SIZES = [[16, 16], [32, 32], [48, 48], [64, 32], [64, 64], [64, 96], [96, 96], [128, 128]];
    const KINDS = [['solid', 'Stands, and blocks the way'], ['soft', 'Stands, and is walked through'], ['flat', 'Lies on the ground']];
    const cv = mk('canvas', 'eacv');
    const g = cv.getContext('2d');
    const head = mk('div', 'strow eahead'), bar = mk('div', 'strow eabar'), strip = mk('div', 'strow eastrip'), swatches = mk('div', 'eapal'), stage = mk('div', 'eastage'), foot = mk('div', 'strow eafoot');
    stage.append(cv);
    E.append(head, stage, strip, bar, swatches, foot);

    const blank = (w, h) => { const px = new Array(w * h).fill(-1); return { id: 0, w, h, foot: 6, kind: 'solid', glow: false, fps: 6, name: '', frames: [px], at: 0, px }; };
    // look at frame `i`
    const turnTo = (i) => { p.at = (i + p.frames.length) % p.frames.length; p.px = p.frames[p.at]; };
    const copyAll = (q) => { const frames = q.frames.map((f) => f.slice()); return { ...q, frames, px: frames[q.at] }; };
    function open(a) {
      p = a ? readArt(outStr(ex.studio_art(a.id))) : blank(32, 32);
      playing = false;
      if (!a) {
        const used = new Set(s.arts.map((x) => x.id));
        p.id = [...Array(200).keys()].find((k) => !used.has(k));
        if (p.id === undefined) { say('There is room for two hundred pictures, and all are taken.', true); return; }
      }
      fresh = !a || !a.mine;
      back = []; fwd = [];
      col_ = a ? Math.max(0, p.px.find((v) => v >= 0) ?? 1) : nearest(200, 150, 90);
      on = true;
      E.classList.remove('hidden');
      render();
    }
    function close() { on = false; playing = false; E.classList.add('hidden'); }
    const snap = () => { back.push(copyAll(p)); if (back.length > 60) back.shift(); fwd = []; };
    function resizeTo(w, h) {
      snap();
      // about its feet
      const dx = Math.floor((w - p.w) / 2), dy = h - p.h;
      const frames = p.frames.map((old) => {
        const px = new Array(w * h).fill(-1);
        for (let y = 0; y < p.h; y++) for (let x = 0; x < p.w; x++) {
          const X = x + dx, Y = y + dy;
          if (X >= 0 && Y >= 0 && X < w && Y < h) px[Y * w + X] = old[y * p.w + x];
        }
        return px;
      });
      p = { ...p, w, h, frames, px: frames[p.at], foot: Math.min(p.foot, h) };
      render();
    }
    // begin from a thing the game has: its own pixels, to be changed
    function from(n) {
      const d = drawn(+n);
      if (d.empty) return;
      snap();
      // even, so its feet stay in the middle
      const half = Math.min(64, Math.max(80 - d.x0, d.x1 + 1 - 80));
      const w = half * 2, y1 = Math.min(T, d.y1 + 1), y0 = Math.max(d.y0, y1 - 128), h = y1 - y0;
      const px = [], seen = new Map();
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        const X = 80 - half + x, i = ((y + y0) * 160 + X) * 4;
        if (X < 0 || X >= 160 || d.d[i + 3] < 128) { px.push(-1); continue; }
        const k = (d.d[i] << 16) | (d.d[i + 1] << 8) | d.d[i + 2];
        if (!seen.has(k)) seen.set(k, nearest(d.d[i], d.d[i + 1], d.d[i + 2]));
        px.push(seen.get(k));
      }
      p = { ...p, w, h, frames: [px], at: 0, px, foot: Math.max(0, Math.min(h, y1 - 140)), name: p.name || cat[n].name };
      render();
    }

    let k = 8;
    function paint() {
      const r = stage.getBoundingClientRect();
      const d = Math.min(window.devicePixelRatio || 1, 2);
      // the game's pixels stand a fifth taller than wide
      k = Math.max(2, Math.floor(Math.min((r.width - 12) / p.w, (r.height - 12) / (p.h * ASPECT))));
      const kh = k * ASPECT;
      cv.style.width = `${p.w * k}px`; cv.style.height = `${p.h * kh}px`;
      cv.width = p.w * k * d; cv.height = p.h * kh * d;
      g.setTransform(d, 0, 0, d, 0, 0);
      for (let y = 0; y < p.h; y++) for (let x = 0; x < p.w; x++) {
        g.fillStyle = (x + y) & 1 ? '#3a352c' : '#322d25';
        g.fillRect(x * k, y * kh, k, kh);
      }
      // the tile it stands on
      const cx = p.w / 2 * k, cy = (p.kind === 'flat' ? p.h / 2 : p.h - p.foot) * kh;
      const tile = (fill) => {
        g.beginPath(); g.moveTo(cx, cy - 16 * kh); g.lineTo(cx + 32 * k, cy); g.lineTo(cx, cy + 16 * kh); g.lineTo(cx - 32 * k, cy); g.closePath();
        if (fill) { g.fillStyle = 'rgba(120,150,90,.22)'; g.fill(); } else { g.strokeStyle = 'rgba(240,226,184,.5)'; g.lineWidth = 1; g.stroke(); }
      };
      tile(true);
      g.imageSmoothingEnabled = false;
      // the frame before, faintly, to draw the next by
      if (ghost && !playing && p.frames.length > 1) {
        g.globalAlpha = 0.3;
        g.drawImage(artCanvas(p, p.frames[(p.at + p.frames.length - 1) % p.frames.length]), 0, 0, p.w * k, p.h * kh);
        g.globalAlpha = 1;
      }
      g.drawImage(artCanvas(p), 0, 0, p.w * k, p.h * kh);
      if (k >= 6) {
        g.strokeStyle = 'rgba(0,0,0,.18)'; g.lineWidth = 1;
        g.beginPath();
        for (let x = 1; x < p.w; x++) { g.moveTo(x * k + .5, 0); g.lineTo(x * k + .5, p.h * kh); }
        for (let y = 1; y < p.h; y++) { g.moveTo(0, y * kh + .5); g.lineTo(p.w * k, y * kh + .5); }
        g.stroke();
      }
      tile(false);
      if (mirror) { g.strokeStyle = 'rgba(255,210,90,.6)'; g.beginPath(); g.moveTo(cx, 0); g.lineTo(cx, p.h * kh); g.stroke(); }
    }
    function play() {
      clearTimeout(playT);
      if (!on || !playing) return;
      turnTo(p.at + 1);
      paint();
      playT = setTimeout(play, 1000 / p.fps);
    }
    // the frames it moves through
    function frames() {
      strip.textContent = '';
      const n = p.frames.length;
      const add = btn(n > 1 ? '+ Frame' : 'Make it move', () => { snap(); playing = false; p.frames.splice(p.at + 1, 0, p.px.slice()); turnTo(p.at + 1); render(); }, '', 'A frame more, begun from this one');
      add.disabled = n >= FRAMES;
      if (n > 1) {
        strip.append(btn(playing ? '■ Stop' : '▶ Play', () => { playing = !playing; render(); play(); }, playing ? 'on' : ''));
        p.frames.forEach((f, i) => {
          const b = btn('', () => { playing = false; turnTo(i); render(); }, 'eaframe' + (!playing && i === p.at ? ' on' : ''), `Frame ${i + 1}`);
          b.append(artCanvas(p, f));
          strip.append(b);
        });
      }
      strip.append(add);
      if (n > 1) {
        strip.append(btn('− Frame', () => { snap(); playing = false; p.frames.splice(p.at, 1); turnTo(Math.min(p.at, p.frames.length - 1)); render(); }, '', 'Take this frame out'));
        strip.append(step(`${p.fps} a second`, p.fps, 1, 15, (v) => { snap(); p.fps = v; render(); }));
        strip.append(btn('Ghost', () => { ghost = !ghost; render(); }, ghost ? 'on' : '', 'Show the frame before, faintly'));
      }
      strip.append(btn('Gives light', () => { snap(); p.glow = !p.glow; render(); }, p.glow ? 'on' : '', 'It lights what is about it, in the colour of its brightest pixels'));
    }
    function render() {
      frames();
      head.textContent = '';
      const name = mk('input');
      name.value = p.name; name.placeholder = 'Its name'; name.maxLength = 40; name.setAttribute('aria-label', 'Name');
      name.addEventListener('input', () => { p.name = name.value; });
      name.addEventListener('keydown', (e) => e.stopPropagation());
      head.append(name);
      const sizes = SIZES.some(([w, h]) => w === p.w && h === p.h) ? SIZES : [[p.w, p.h], ...SIZES];
      head.append(choose(sizes.map(([w, h]) => [`${w}x${h}`, `${w} × ${h}`]), `${p.w}x${p.h}`, (v) => { const [w, h] = v.split('x').map(Number); resizeTo(w, h); }, 'Size in pixels'));
      head.append(choose(KINDS, p.kind, (v) => { snap(); p.kind = v; render(); }, 'How it is in the world'));
      head.append(choose([['', 'Start from…'], ...cat.map((t, n) => [n, t.name]).filter(([n]) => cat[n].pic && cat[n].way !== 2 && cat[n].cat !== 'Ground')], '', (v) => { if (v !== '') from(v); }, 'Start from a thing the game has'));
      bar.textContent = '';
      for (const [id, n] of [['pen', 'Pen'], ['rub', 'Rub out'], ['fill', 'Fill'], ['pick', 'Pick colour'], ['move', 'Move']]) bar.append(btn(n, () => { tool = id; render(); }, tool === id ? 'on' : ''));
      bar.append(btn('Mirror', () => { mirror = !mirror; render(); }, mirror ? 'on' : '', 'Draw both halves at once'));
      const u = btn('↶', () => { if (back.length) { fwd.push(p); p = back.pop(); render(); } }, '', 'Undo'), r = btn('↷', () => { if (fwd.length) { back.push(p); p = fwd.pop(); render(); } }, '', 'Do again');
      u.disabled = !back.length; r.disabled = !fwd.length;
      bar.append(u, r);
      if (p.kind !== 'flat') bar.append(step(`Stands at ${p.foot}`, p.foot, 0, Math.min(p.h, 40), (v) => { snap(); p.foot = v; render(); }));
      colours();
      foot.textContent = '';
      foot.append(btn('Cancel', close));
      if (!fresh) foot.append(btn('Delete', () => { if (confirm(`Delete ${p.name || 'this picture'}? Where it stands in the world it will be gone.`)) { st('undraw:' + p.id); close(); } }));
      foot.append(btn('Keep it', () => {
        if (p.frames.every((f) => f.every((v) => v < 0))) { say('Draw something first.', true); return; }
        p.name = p.name.trim() || 'A picture';
        const kept_ = big('studio_take_', writeArt(p));
        refreshUI(true);
        if (!kept_) return;
        tab = 'Drawn'; renderTabs(); renderItems(true);
        close();
        say('Tap in the world to set it down.');
      }, 'go'));
      paint();
    }
    let order = null;
    function colours() {
      const P = pal();
      if (!order) {
        // by hue, then light, so a shade's neighbours are by it
        const hsl = (i) => {
          const r = P[i * 3] / 255, gg = P[i * 3 + 1] / 255, b = P[i * 3 + 2] / 255, M = Math.max(r, gg, b), m = Math.min(r, gg, b), d = M - m;
          let h = 0;
          if (d) h = M === r ? ((gg - b) / d + 6) % 6 : M === gg ? (b - r) / d + 2 : (r - gg) / d + 4;
          return [M && d / M > 0.18 ? 1 + Math.round(h * 2) : 0, M + m];
        };
        const key = new Map([...Array(256).keys()].map((i) => [i, hsl(i)]));
        const seen = new Set();
        order = [...key.keys()].filter((i) => { const c = `${P[i * 3]},${P[i * 3 + 1]},${P[i * 3 + 2]}`; if (seen.has(c)) return false; seen.add(c); return true; })
          .sort((a, b) => key.get(a)[0] - key.get(b)[0] || key.get(a)[1] - key.get(b)[1]);
      }
      if (!swatches.childNodes.length) {
        for (const i of order) {
          const b = btn('', () => { col_ = i; if (tool !== 'fill') tool = 'pen'; render(); });
          b.style.background = `rgb(${P[i * 3]},${P[i * 3 + 1]},${P[i * 3 + 2]})`;
          b.dataset.c = i;
          b.setAttribute('aria-label', `Colour ${i}`);
          swatches.append(b);
        }
      }
      [...swatches.children].forEach((b) => b.classList.toggle('on', +b.dataset.c === col_));
    }
    const cell = (e) => { const r = cv.getBoundingClientRect(); return [Math.floor((e.clientX - r.left) / r.width * p.w), Math.floor((e.clientY - r.top) / r.height * p.h)]; };
    function put(x, y, v) {
      if (x < 0 || y < 0 || x >= p.w || y >= p.h) return;
      p.px[y * p.w + x] = v;
      if (mirror) p.px[y * p.w + p.w - 1 - x] = v;
    }
    function flood(x, y, v) {
      const from_ = p.px[y * p.w + x];
      if (from_ === v) return;
      const todo = [[x, y]];
      while (todo.length) {
        const [a, b] = todo.pop();
        if (a < 0 || b < 0 || a >= p.w || b >= p.h || p.px[b * p.w + a] !== from_) continue;
        p.px[b * p.w + a] = v;
        todo.push([a + 1, b], [a - 1, b], [a, b + 1], [a, b - 1]);
      }
    }
    cv.addEventListener('pointerdown', (e) => {
      e.preventDefault();
      if (playing) { playing = false; render(); return; }
      const [x, y] = cell(e);
      if (x < 0 || y < 0 || x >= p.w || y >= p.h) return;
      if (tool === 'pick') { const v = p.px[y * p.w + x]; if (v >= 0) { col_ = v; tool = 'pen'; render(); } return; }
      snap();
      if (tool === 'fill') { flood(x, y, col_); render(); return; }
      cv.setPointerCapture(e.pointerId);
      drag = { x, y, px: p.px.slice() }; // (to move from)
      if (tool !== 'move') put(x, y, tool === 'pen' ? col_ : -1);
      paint();
    });
    cv.addEventListener('pointermove', (e) => {
      if (!drag) return;
      const [x, y] = cell(e);
      if (x === drag.x && y === drag.y) return;
      if (tool === 'move') {
        const dx = x - drag.x, dy = y - drag.y;
        for (let b = 0; b < p.h; b++) for (let a = 0; a < p.w; a++) {
          const A = a - dx, B = b - dy;
          p.px[b * p.w + a] = A >= 0 && B >= 0 && A < p.w && B < p.h ? drag.px[B * p.w + A] : -1;
        }
        paint();
        return;
      }
      const n = Math.max(Math.abs(x - drag.x), Math.abs(y - drag.y));
      for (let i = 1; i <= n; i++) put(Math.round(drag.x + (x - drag.x) * i / n), Math.round(drag.y + (y - drag.y) * i / n), tool === 'pen' ? col_ : -1);
      drag.x = x; drag.y = y;
      paint();
    });
    const end = () => { if (drag) { drag = null; render(); } };
    cv.addEventListener('pointerup', end);
    cv.addEventListener('pointercancel', end);
    window.addEventListener('resize', () => { if (on) paint(); });
    window.addEventListener('keydown', (e) => {
      if (!on || e.target.tagName === 'INPUT') return;
      if (e.code === 'KeyZ') { const l = e.shiftKey ? [fwd, back] : [back, fwd]; if (l[0].length) { l[1].push(p); p = l[0].pop(); render(); } } else if (e.code === 'Escape') close();
      else return;
      e.preventDefault();
    });
    return { open, close, get on() { return on; } };
  })();

  return { load, refresh, key, keep, console: console_, get on() { return s.on; } };
})();
