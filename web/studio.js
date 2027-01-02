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
    if (fn === 'studio_figure') return ex.studio_figure(b.length);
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
    if (!ex || s.saved === kept) return true;
    kept = s.saved;
    const text = outStr(ex.studio_plan(0));
    // (a world begun again from a save starts from the plan as it is now)
    big('studio_load', text, 1);
    if (lsSet(PLAN_KEY, text)) return true;
    say('This browser has no room to keep the plan. Export it before leaving.', true);
    return false;
  }
  window.addEventListener('pagehide', keep);
  document.addEventListener('visibilitychange', () => { if (document.hidden) keep(); });

  // a file handed on: by the phone's own way of sharing, or saved
  async function sendFile(name, text) {
    const file = new File([text], name, { type: 'text/plain' });
    if (coarse && navigator.canShare && navigator.canShare({ files: [file] })) {
      try { await navigator.share({ files: [file] }); return 'shared'; } catch (e) { if (e.name === 'AbortError') return 'not shared'; }
    }
    const a = mk('a');
    a.href = URL.createObjectURL(file);
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
    return 'saved';
  }
  function readFile(fn) {
    const f = mk('input');
    f.type = 'file';
    f.accept = '.txt,text/plain';
    f.addEventListener('change', async () => { if (f.files[0]) fn(await f.files[0].text()); });
    f.click();
  }
  async function exportPlan() {
    const how = await sendFile('plan.txt', outStr(ex.studio_plan(1)));
    return how === 'saved' ? 'plan.txt saved; in the repository it goes to web/studio/plan.txt' : `plan ${how}`;
  }
  function importPlan() {
    readFile((text) => {
      // (a single quest is added to what there is)
      if (isGift(text)) { Scroll.gift(text); return; }
      if (!/^plan 1\b/m.test(text)) { say('That file is not a plan.', true); return; }
      if (!confirm('Use this plan in place of thine own? The world is made again with it.')) return;
      replacePlan(text);
    });
  }

  // ---------------------------------------------------------- quests handed on
  // A quest and its people (src/game/studio/gift.rs) go as a file, or packed
  // into a link to this page, after the #: that part is never sent to a server.
  const GIFT = 'quest=', GIFT_MOST = 400000, LINK_MOST = 4000;
  const isGift = (t) => /^\s*brodilka quest 1\s*$/m.test(t.slice(0, 200));
  async function through(bytes, how, most) {
    const r = new Blob([bytes]).stream().pipeThrough(how).getReader(), parts = [];
    for (let n = 0; ;) {
      const { done, value } = await r.read();
      if (done) return new Uint8Array(await new Blob(parts).arrayBuffer());
      n += value.length;
      // (a small link can hold a very long nothing)
      if (n > most) { r.cancel(); throw new Error('too long'); }
      parts.push(value);
    }
  }
  async function linkOf(text) {
    if (typeof CompressionStream === 'undefined') return null;
    const b = await through(enc.encode(text), new CompressionStream('deflate'), GIFT_MOST);
    const c = btoa(Array.from(b, (v) => String.fromCharCode(v)).join('')).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
    return `${location.origin}${location.pathname}#${GIFT}${c}`;
  }
  // what such a link holds; null: it is none, '': it cannot be read
  async function linkRead(s) {
    const m = s.match(/#quest=([\w-]*)/);
    if (!m) return null;
    try {
      const b = Uint8Array.from(atob(m[1].replace(/-/g, '+').replace(/_/g, '/')), (c) => c.charCodeAt(0));
      return new TextDecoder().decode(await through(b, new DecompressionStream('deflate'), GIFT_MOST));
    } catch (_) { return ''; }
  }
  // the page was opened by such a link: what it is, before anything is done
  async function arrive() {
    const text = await linkRead(location.hash);
    if (text === null) return;
    // (once: not again each time the page is loaded)
    history.replaceState(null, '', location.pathname + location.search);
    Scroll.gift(text);
  }
  window.addEventListener('hashchange', () => { if (ex && ex.studio_gift) arrive(); });
  const bringIn = () => openSheet([
    ['From a link', 'paste one that somebody sent', async () => {
      const t = window.prompt('Paste the link here.');
      if (!t || !t.trim()) return;
      const text = await linkRead(t);
      if (text === null) say('There is no quest in that link.', true); else Scroll.gift(text);
    }],
    ['From a file', 'a quest that somebody saved', () => readFile((text) => Scroll.gift(text))],
  ]);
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
    ['look', '✋', 'Look', 'Drag to look about; tap someone to give them a name (V)'],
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
    const HINT = { look: 'Drag to look about. Tap someone to give them a name, words and a day.', spot: 'Tap the place.', pick: 'Tap a thing to build with it.', move: 'Drag a thing, or someone, to where it is to be.', copy: 'Drag over what to copy; whole houses come too.', paste: 'Tap where to set it down.' };
    if (s.tool === 'paste') {
      opts.append(btn('⟳ Turn it', () => st('turn'), '', 'Turn the piece (R)'), btn('Keep this piece', keepPiece, '', 'Keep it under Pieces, to use again'));
    }
    if (s.tool === 'spot') opts.append(btn('Cancel', () => spotDone(null)));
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
    for (const c of ['Recent', ...cats, 'Pieces', 'Drawn', 'Quests', 'Trade']) {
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
    const key = tab + find + (tab === 'Shops' ? s.shop : '') + (tab === 'Drawn' ? s.artn : '') + (tab === 'Quests' ? JSON.stringify([s.quests, s.people]) : '') + (tab === 'Trade' ? `${s.saved}/${s.note && s.note[0]}` : '');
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
    if (!find && tab === 'Quests') {
      items.append(card('New quest', false, () => Scroll.quest(null), mk('div', 'pic plus', '+')));
      items.append(card('Bring one in', false, bringIn, mk('div', 'pic plus', '✉')));
      for (const q of s.quests) {
        const pic = mk('div', 'pic plus', '📜');
        pic.append(mk('span', 'sttag', ['new', 'begun', 'done'][q.how]));
        items.append(card(q.title, false, () => Scroll.quest(q), pic));
      }
      for (const [n, x, y] of s.people) items.append(card(n, false, () => { st('tool:look'); st(`look:${x}:${y}`); say(`Tap ${n} to change them.`); }, mk('div', 'pic plus', '🧍')));
      if (!s.people.length) items.append(mk('p', 'stempty', 'A quest wants people: set someone down from Folk, then tap them with Look to give them a name.'));
      return;
    }
    if (!find && tab === 'Trade') {
      const b = JSON.parse(outStr(ex.studio_trade()));
      items.append(card('All the towns', false, () => Scroll.trade(), mk('div', 'pic plus', '📖')));
      if (b.room) items.append(card('Found a market', false, foundMarket, mk('div', 'pic plus', '+')));
      for (const t of b.towns) {
        const pic = mk('div', 'pic plus', t.new ? '⛺' : '🏘'), bad = t.bad.some((x) => x[4]);
        pic.append(mk('span', 'sttag', bad ? 'trouble' : t.purse >= 160 ? 'rich' : t.purse < 0 ? 'in debt' : `${t.people}%`));
        items.append(card(t.name, false, () => Scroll.trade(t.t), pic));
      }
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

  // a market town where there was none: where, and what it is called
  function foundMarket() {
    pickSpot(([x, y]) => {
      const name = window.prompt('What is the new market town called?', '');
      if (name && name.trim()) st(`trade:found:${x}:${y}:${name.replace(/[\n|:]/g, ' ').trim().slice(0, 30)}`);
      refreshUI(true);
    });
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
    ['Quests', 'what the people of the world want done', () => { tab = 'Quests'; find = ''; renderTabs(); renderItems(true); }],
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
      if (what === 'spot' || what === 'person') {
        setTimeout(() => { st('unsaid'); if (what === 'spot') spotDone([x, y, now]); else Scroll.person(x, now); });
        return;
      }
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
    if (Easel.on || Scroll.on) return true;
    if (e.altKey) return false;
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
    else if (k === 'Escape') { if (s.tool === 'spot') spotDone(null); else if (sheet) closeSheet(); else st('tool:look'); }
    else return false;
    e.preventDefault();
    return true;
  }

  // a place chosen in the world, for what is being filled in
  let spotFor = null;
  function pickSpot(fn) { spotFor = fn; Scroll.hide(true); st('tool:spot'); say('Tap the place.'); }
  function spotDone(at) {
    const fn = spotFor;
    spotFor = null;
    st('tool:look');
    if (!fn) return;
    Scroll.hide(false);
    if (at) fn(at);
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

  // ---------------------------------------------------------------- people and quests
  // Someone in the world made a person of, and a quest filled in on a form
  // or written in Lua (src/game/script.rs plays them; script/form.rs makes
  // the form's Lua, so a form can be gone on with by hand).
  const Scroll = (() => {
    const E = $('scroll');
    let on = false, itemList = null, checkT = 0;
    const field = (label, el, hint) => {
      const f = mk('div', 'scf'), id = 'sc' + (field.n = (field.n || 0) + 1);
      const l = mk(el.id !== undefined && /INPUT|TEXTAREA|SELECT/.test(el.tagName) ? 'label' : 'span', '', label);
      if (l.tagName === 'LABEL') { el.id = id; l.htmlFor = id; }
      f.append(l, el);
      if (hint) f.append(mk('small', '', hint));
      return f;
    };
    // (a bar parts one field from the next in the plan)
    const clean = (t) => t.replace(/[\r\n|]+/g, ' ').trim();
    const input = (v, set, ph, max = 200) => {
      const e = mk('input');
      e.value = v || ''; e.placeholder = ph || ''; e.maxLength = max;
      e.addEventListener('input', () => set(clean(e.value)));
      return e;
    };
    const area = (v, set, ph, rows = 2) => {
      const e = mk('textarea');
      e.value = v || ''; e.placeholder = ph || ''; e.rows = rows; e.maxLength = 600;
      e.addEventListener('input', () => set(clean(e.value)));
      return e;
    };
    const count = (v, set, ph) => {
      const e = input(v, set, ph, 6);
      e.inputMode = 'numeric';
      e.addEventListener('input', () => { const t = e.value.replace(/[^\d-]/g, ''); if (t !== e.value) e.value = t; set(t); });
      return e;
    };
    const pick = (list, v, set, label) => choose(list, v, set, label);
    const itemsAll = () => itemList || (itemList = JSON.parse(outStr(ex.studio_items())).sort((a, b) => a[1].localeCompare(b[1])));
    const beasts = () => cat.filter((t) => t.cat === 'Beasts').map((t) => [t.id, t.name]).sort((a, b) => a[1].localeCompare(b[1]));
    const trades = () => cat.filter((t) => t.cat === 'Folk').map((t) => [t.id, t.name]);

    function show(title, body, foot, cls) {
      on = true;
      E.textContent = '';
      const b = mk('div', 'scbody' + (cls ? ' ' + cls : ''));
      b.append(...body);
      const f = mk('div', 'scfoot');
      f.append(...foot);
      E.append(mk('h2', '', title), b, f);
      E.classList.remove('hidden');
    }
    function close() { on = false; clearTimeout(checkT); E.classList.add('hidden'); E.textContent = ''; }
    function hide(y) { if (E.textContent) { on = !y; E.classList.toggle('hidden', y); } }
    // drawn again where it was scrolled to
    const again = (draw) => { const b = E.querySelector('.scbody'), y = b ? b.scrollTop : 0; draw(); E.querySelector('.scbody').scrollTop = y; };
    function placeBtn(at, set, draw, none) {
      return btn(at ? `📍 ${at[2] || `${at[0]}, ${at[1]}`}` : none || '📍 Choose on the map', () => pickSpot((p) => { set(p); again(draw); }), at ? 'on' : '');
    }

    // ---- someone
    const ROBES = [['', 'Whatever their trade wears'], ['e8ecf8', 'White robe'], ['9cb4d8', 'Pale blue robe'], ['2c4a8c', 'Deep blue robe'], ['6a3a8c', 'Violet robe'], ['9c2c30', 'Red robe'], ['c87830', 'Saffron robe'], ['3c7a4c', 'Green robe'], ['7a5a3c', 'Brown robe'], ['24242c', 'Black robe']];
    const HAIRS = [['', 'Their own'], ['f0ecdc', 'White'], ['c8d8f4', 'Silver'], ['e8c468', 'Fair'], ['c8582c', 'Red'], ['6a4428', 'Brown'], ['1c181c', 'Black'], ['8c8c94', 'Grey']];
    // the painted portraits (`bake/portraits.rs`)
    const PAINTED = [['', 'None'], ['quiteria', 'Inspector, grey curls'], ['quiteria-b', 'Inspector, blue eyes'], ['quiteria-c', 'Inspector, black curls'],
      ['ines', 'Red hair, freckles'], ['ines-b', 'Black hair, a red bow'], ['ines-c', 'Brown curls, a gold bow'],
      ['couto', 'Stout, a waxed moustache'], ['couto-b', 'Lean, a thin beard'], ['couto-c', 'A silver beard'], ['beatriz', 'A widow, in black lace'], ['caio', 'An apprentice, with goggles'], ['luz', 'An old doctor, in spectacles'],
      ['tito', 'A lutenist, a feathered hat'], ['nilza', 'A ferrywoman, a straw hat'], ['nimlothiel', 'An elf, crowned with gold leaves'], ['istiriel', 'An elf, crowned with stars'],
      ['telemmar', 'An elven shipwright'], ['ailinel', 'An elf by the well, at night'], ['silme', 'The moon, in the water'],
      ['aelindra', 'An elven lady, and chessmen'], ['liriel', 'A young elf, with daisies'], ['faelar', 'An elf of the guard, in a winged helm'],
      ['mirewen', 'An elven lady, and lamps'], ['ithwen', 'An elf who sews, with pins'], ['caelion', 'An elven painter, by night'],
      ['savitri', 'An old dancer, by moonlight'], ['kamala', 'A temple dancer'], ['phulmati', 'A garland-seller'], ['nandu', 'A boatman, in a turban'],
      ['revati', 'A keeper of the sundial'], ['govind', 'A drummer'], ['mohan', 'An old player, as a king'], ['mallappa', 'A blind stone-cutter'],
      ['noor', 'A lady of the Hall of Mirrors'], ['shen', 'An apothecary, and drawers'], ['violante', 'An alchemist, with one eyebrow'], ['marrable', 'A goodwife, and a pot'],
      ['quill', 'An old man, lately blown up'], ['zubaida', 'A lady among spices'], ['pomponia', 'A Roman lady, and phials'],
      ['jabir', 'A man with a still'], ['nyokabi', 'A herb-wife, and a frog'], ['amabel', 'A lady in a doctor’s hat'], ['tobit', 'A carter, and a barrel'], ['moss', 'An old wizard, and a heron'], ['kamakshi', 'An old nurse, in a green veil'],
      ['fathom', 'A pirate captain'], ['sujavani', 'Empress Sujavani'], ['vanth', 'Emperor Vanth'], ['profile', 'The Empress, in a book'],
      ['throne', 'The Empress, on her lotus'], ['poster', 'The Empress, on a poster'], ['elephant', 'The Empress, on an elephant']];
    function person(id, text) {
      const line = text.split('\n').find((l) => l.startsWith('folk ')) || '';
      const [head, name = '', day = '', ...says] = line.slice(5).split(' | ');
      const [who, x, y, fl] = head.trim().split(' ');
      const p = {
        trade: +who.slice(4), name: name.trim(),
        says: says.map((t) => t.trim()).filter((t) => t && t[0] !== '$'),
        face: +((says.find((t) => t.startsWith('$face ')) || '').slice(6)) || 0,
        dress: (says.find((t) => t.startsWith('$dress ')) || '').slice(7).split(' ').concat('', '').slice(0, 2).map((c) => c.replace('-', '')),
        portrait: (says.find((t) => t.startsWith('$portrait ')) || '').slice(10).trim(),
        // (what is only written by hand is kept as it was)
        rest: says.map((t) => t.trim()).filter((t) => /^\$(as|size) /.test(t)),
        sells: (says.find((t) => t.startsWith('$sells ')) || '').slice(7).split(',').map((t) => t.trim()).filter(Boolean),
        day: day.split(',').map((d) => d.trim().split(' ').map(Number)).filter((d) => d.length === 3),
      };
      const dress = () => (p.dress.some(Boolean) ? ` | $dress ${p.dress.map((c) => c || '-').join(' ')}` : '');
      // a colour not on the list (written by hand) is kept
      const shades = (l, c) => (!c || l.some((o) => o[0] === c) ? l : [...l, [c, `#${c}`]]);
      // how they look, as the game draws them
      let figT = 0;
      const cv = mk('canvas');
      function figure() {
        const n = big('studio_figure', `folk npc:${p.trade} ${x} ${y} 0 | ${p.name} |  | $face ${p.face}${dress()}\n`);
        const w = n & 0xffff, h = n >>> 16;
        cv.hidden = !n;
        if (!n) return;
        const d = new Uint8ClampedArray(mem(), ex.studio_figure_ptr(), w * h * 4).slice();
        cv.width = w; cv.height = h;
        cv.style.width = `${w * 2}px`; cv.style.height = `${h * 2 * ASPECT}px`;
        cv.getContext('2d').putImageData(new ImageData(d, w, h), 0, 0);
      }
      const faceRow = () => {
        const r = mk('div', 'scfig');
        r.append(cv, step(`Face ${p.face + 1}`, p.face, 0, 40, (v) => { p.face = v; again(draw); }));
        figure();
        return r;
      };
      const portraitRow = () => {
        const r = mk('div', 'scfig');
        const at = mk('div', 'scport');
        const look = () => { at.textContent = ''; const c = p.portrait && plateOf(`portrait:${p.portrait}`); if (c) { const d = mk('canvas'); d.width = c.width; d.height = c.height; d.getContext('2d').drawImage(c, 0, 0); at.append(d); } };
        r.append(pick(PAINTED, p.portrait, (v) => { p.portrait = v; look(); }, 'Portrait'), at);
        look();
        return r;
      };
      const draw = () => {
        const list = trades();
        if (!list.some((t) => t[0] === p.trade)) list.unshift([p.trade, 'As they are']);
        const words = mk('textarea');
        words.rows = 4; words.value = p.says.join('\n'); words.placeholder = 'A line each. None: whatever their trade says.';
        words.addEventListener('input', () => { p.says = words.value.split('\n').map(clean).filter(Boolean).slice(0, 12); });
        const wares = mk('div', 'scf');
        p.sells.forEach((it, i) => {
          const r = mk('div', 'scr');
          r.append(pick([['', 'Choose…'], ...itemsAll().filter((t) => t[2])], it, (v) => { p.sells[i] = v; }, 'What they sell'), btn('✕', () => { p.sells.splice(i, 1); again(draw); }, '', 'Take this out'));
          wares.append(r);
        });
        if (p.sells.length < 16) wares.append(btn('+ An item to sell', () => { p.sells.push(''); again(draw); }));
        const days = mk('div', 'scf');
        p.day.sort((a, b) => a[0] - b[0]);
        p.day.forEach((d, i) => {
          const r = mk('div', 'scr');
          r.append(pick([...Array(24).keys()].map((h) => [h, `From ${String(h).padStart(2, '0')}:00`]), d[0], (v) => { d[0] = +v; }, 'From which hour'),
            placeBtn([d[1], d[2], d[3]], (at) => { [d[1], d[2], d[3]] = at; }, draw),
            btn('✕', () => { p.day.splice(i, 1); again(draw); }, '', 'Take this out'));
          days.append(r);
        });
        if (p.day.length < 8) {
          days.append(btn(p.day.length ? '+ And then' : '+ Somewhere to be', () => pickSpot((at) => {
            const used = new Set(p.day.map((d) => d[0]));
            const h = [8, 18, 21, 12, 6, 15, 10, 20].find((h) => !used.has(h)) ?? 0;
            p.day.push([h, ...at]);
            again(draw);
          })));
        }
        show(p.name || 'Someone', [
          field('Name', input(p.name, (v) => { p.name = v; clearTimeout(figT); figT = setTimeout(figure, 250); }, 'Marta', 40)),
          field('Who they are', pick(list, p.trade, (v) => { p.trade = +v; figure(); }, 'Trade'), 'Their clothes, and what they buy and sell.'),
          field('Their face', faceRow(), 'Every name has its own; there are others for each.'),
          field('Their robe', pick(shades(ROBES, p.dress[0]), p.dress[0], (v) => { p.dress[0] = v; figure(); }, 'Robe')),
          field('Their hair', pick(shades(HAIRS, p.dress[1]), p.dress[1], (v) => { p.dress[1] = v; figure(); }, 'Hair')),
          field('Their portrait', portraitRow(), 'Painted, and shown when they speak in a quest.'),
          field('What they say', words),
          field('Their day', days, p.day.length ? 'They walk from each place to the next at its hour. Only on the ground floor.' : 'With none, they stay about where they stand.'),
          field('Their own wares', wares, p.sells.length ? 'At the usual prices.' : 'With none, they sell what their trade does, if anything.'),
        ], [
          btn('Cancel', close),
          btn('A quest from them', () => { if (keepIt()) quest(null, p.name); }),
          btn('Keep it', () => { if (keepIt()) say(`${p.name || 'They'} will be so from now on.`); }, 'go'),
        ]);
      };
      const keepIt = () => {
        const line = `person ${id}\nfolk npc:${p.trade} ${x} ${y} ${fl} | ${p.name} | ${p.day.map((d) => d.slice(0, 3).join(' ')).join(', ')}${p.says.map((t) => ' | ' + t).join('')}${p.face ? ` | $face ${p.face}` : ''}${dress()}${p.rest.map((t) => ' | ' + t).join('')}${p.portrait ? ` | $portrait ${p.portrait}` : ''}${p.sells.some(Boolean) ? ` | $sells ${p.sells.filter(Boolean).join(',')}` : ''}\n`;
        const ok = big('studio_take_', line);
        refreshUI(true);
        if (ok) close();
        else noteHere();
        return ok;
      };
      draw();
    }
    // what the game had to say about it, where it can be read
    function noteHere(text, good) {
      const t = text || (s.note && s.note[1]) || 'That could not be kept.';
      let o = E.querySelector('.scsay');
      if (!o) { o = mk('div', 'scsay'); E.insertBefore(o, E.querySelector('.scfoot')); }
      o.className = 'scsay' + (t === OK || good ? '' : ' bad');
      o.textContent = t;
    }
    const OK = 'Nothing wrong with it that can be seen from here.';

    // ---- a quest
    const KINDS = [
      ['slay', 'Slay creatures'], ['find', 'Find a thing'], ['go', 'Go somewhere'], ['use', 'Touch a thing'], ['scene', 'Watch a scene'],
      ['talk', 'Speak with someone'], ['bring', 'Bring items'],
    ];
    const at2 = (t) => { const v = (t || '').trim().split(' ').map(Number); return v.length === 2 && v.every(Number.isFinite) && t.trim() ? v : null; };
    function readQuest(text) {
      const q = { id: 0, title: '', lua: '', isForm: false, form: {}, steps: [], items: [] };
      for (const l of text.split('\n')) {
        const [w] = l.split(' ', 1), rest = l.slice(w.length + 1);
        if (w === 'quest') { q.id = +rest.split(' ')[0]; q.title = rest.replace(/^\d+ ?/, ''); }
        else if (w === 'lua') q.lua += rest + '\n';
        else if (w === 'form') {
          q.isForm = true;
          const [k] = rest.split(' ', 1), v = rest.slice(k.length + 1);
          if (k === 'step') {
            const [kind, ...f] = v.split('|').map((t) => t.trim());
            const [a = '', b = '', c = '', d = '', e = ''] = f;
            q.steps.push(kind === 'slay' ? { kind, what: a, n: b, at: at2(c), name: d, journal: e }
              : kind === 'find' ? { kind, thing: a, at: at2(b), journal: c }
              : kind === 'go' || kind === 'use' || kind === 'scene' ? { kind, at: at2(a), words: b, journal: c }
              : kind === 'talk' ? { kind, who: a, words: b, journal: c }
              : { kind: 'bring', item: a, n: b, who: c, words: d, journal: e });
          } else if (k === 'item') { const m = v.match(/^(.*) (\d+)$/); q.items.push(m ? [m[1], m[2]] : [v, '1']); } else q.form[k] = v;
        }
      }
      return q;
    }
    function writeQuest(q) {
      let o = `quest ${q.id} ${q.title || 'A quest'}\n`;
      if (!q.isForm) return o + q.lua.replace(/\s+$/, '').split('\n').map((l) => `lua ${l}`.trimEnd() + '\n').join('');
      for (const k of ['giver', 'place', 'hello', 'accept', 'refuse', 'meanwhile', 'thanks', 'close', 'end', 'gold', 'fame', 'karma']) if (q.form[k]) o += `form ${k} ${q.form[k]}\n`;
      for (const [id, n] of q.items) if (id) o += `form item ${id} ${n || 1}\n`;
      const at = (p) => p ? `${p[0]} ${p[1]}` : '';
      for (const t of q.steps) {
        const f = t.kind === 'slay' ? [t.what, t.n || 1, at(t.at), t.name, t.journal]
          : t.kind === 'find' ? [t.thing, at(t.at), t.journal]
          : t.kind === 'go' || t.kind === 'use' || t.kind === 'scene' ? [at(t.at), t.words, t.journal]
          : t.kind === 'talk' ? [t.who, t.words, t.journal]
          : [t.item, t.n || 1, t.who, t.words, t.journal];
        o += `form step ${t.kind}|${f.map((v) => v || '').join('|')}\n`;
      }
      // (a form with nothing in it is a form yet)
      return o.includes('\nform ') ? o : o + 'form gold 0\n';
    }

    function quest(entry, giver) {
      if (entry) {
        const q = readQuest(outStr(ex.studio_quest(entry.id)));
        q.how = entry.how; q.old = true; q.was = writeQuest(q);
        return q.isForm ? formQuest(q) : luaQuest(q);
      }
      if (s.quests.length >= 200) { say('There is room for two hundred quests, and all are taken.', true); return; }
      const id = Math.max(0, ...s.quests.map((q) => q.id)) + 1;
      const start = (q) => ({ id, title: '', lua: '', isForm: true, form: { giver: giver || (s.people[0] || [''])[0] }, steps: [{ kind: 'slay' }], items: [], how: 0, ...q });
      if (giver) return formQuest(start());
      openSheet([
        ['Fill in a form', 'someone asks for something, and gives a reward; no code', () => formQuest(start())],
        ['Write it in Lua', 'whatever thou canst think of; begins with a small example', () => luaQuest(start({ isForm: false, title: 'A new quest', lua: example() }))],
      ]);
    }
    const example = () => {
      const who = (s.people[0] || ['Marta'])[0];
      return `-- ${who} has lost a locket. Press "Help" for all there is.
local friend = person ${JSON.stringify(who)}
local place = friend:spot()   -- "Place" puts in one from the map

friend:topic("Ask what is wrong", function()
  if done() then
    say "I shall never forget thy kindness."
  elseif has "the locket" then
    take "the locket"
    say "My locket! Here, take this."
    give("gold", 100)
    finish "${who} has the locket again."
  elseif begun() then
    say "Hast thou found it?"
  else
    say "I have lost my locket, not far from here."
    if choose("I will look for it", "I cannot help thee") == 1 then
      journal "Find the locket."
      lay("the locket", spot(place.x + 6, place.y))
      mark("the locket", spot(place.x + 6, place.y))
    end
  end
end)

on.found("the locket", function()
  journal "Take the locket back to ${who}."
  mark(${JSON.stringify(who)}, friend:spot())
end)
`;
    };

    function footFor(q, draw, keepIt) {
      const f = [btn('Cancel', close)];
      if (q.old) {
        f.push(btn('Delete', () => { if (confirm(`Delete ${q.title || 'this quest'}?`)) { st('unquest:' + q.id); close(); } }));
        if (ex.studio_give) f.push(btn('Share', () => {
          if (writeQuest(q) !== q.was) { noteHere('It has been changed. Keep it first, then share it.'); return; }
          give(q, () => again(draw));
        }));
        if (q.how) f.push(btn('Begin it again', () => { if (confirm('Forget how far thou art in it, so it can be played from the start?')) { st('afresh:' + q.id); q.how = 0; again(draw); } }));
      }
      f.push(btn('Keep it', keepIt, 'go'));
      return f;
    }
    function keepQuest(q) {
      const ok = big('studio_take_', writeQuest(q));
      refreshUI(true);
      if (!ok) { noteHere(); return; }
      close();
      tab = 'Quests'; find = ''; renderTabs(); renderItems(true);
      say(`Kept. Press Done to play it.`);
    }

    // ---- handed to somebody else, or by them
    const para = (...t) => { const d = mk('div', 'scf'); for (const l of t) if (l) d.append(mk('span', '', l)); return d; };
    async function give(q, back) {
      const text = outStr(ex.studio_give(q.id));
      if (text.startsWith('! ')) { noteHere(text.slice(2)); return; }
      const link = await linkOf(text);
      const who = JSON.parse(big('studio_gift', text)).people.map((p) => p[0]);
      const long = !link || link.length > LINK_MOST;
      const file = `${q.title.replace(/[^\p{L}\p{N} _-]+/gu, '').trim() || 'quest'}.txt`;
      show(`Share ${q.title}`, [
        para(who.length ? `With it go the people of thine who are in it: ${who.join(', ')}.` : 'Nobody of thine is in it, so it goes alone.',
          'What thou hast built or changed in the land does not go with it. If the quest needs that, export the plan instead.'),
        long ? para(link ? 'It is too long for a link, which many a messenger would cut. Send it as a file.' : 'This browser cannot make a link of it. Send it as a file.')
          : para('Whoever opens the link is shown what it is, and asked before anything is added.'),
      ], [
        btn('‹ Back', back),
        btn('Save a file', async () => { const how = await sendFile(file, text); noteHere(how === 'saved' ? `${file} saved. It is brought in under Quests, “Bring one in”.` : `The file was ${how}.`, true); }, long ? 'go' : ''),
        ...(long ? [] : [btn('Send a link', async () => {
          if (coarse && navigator.share) {
            try { await navigator.share({ title: `${q.title}, a quest for Brodilka`, url: link }); noteHere('The link was shared.', true); return; } catch (e) { if (e.name === 'AbortError') return; }
          }
          try { await navigator.clipboard.writeText(link); noteHere('The link is copied.', true); } catch (_) { window.prompt('Copy the link:', link); }
        }, 'go')]),
      ]);
    }
    function gift(text) {
      closeSheet();
      let a;
      try { a = text ? JSON.parse(big('studio_gift', text)) : { ok: false, why: 'A part of that link was lost on the way. Ask for it again, or for a file.' }; } catch (_) { a = { ok: false, why: 'That quest cannot be read.' }; }
      if (!a.ok) { show('A quest from somebody', [para(a.why)], [btn('Close', close, 'go')]); return; }
      const [stay, come] = [a.people.filter((p) => p[1]), a.people.filter((p) => !p[1])].map((l) => l.map((p) => p[0]).join(', '));
      const take = (instead) => {
        const bad = big('studio_gift_take', text, instead);
        if (bad) { noteHere(bad); return; }
        refreshUI(true);
        const kept = keep();
        if (s.on) { tab = 'Quests'; find = ''; renderTabs(); renderItems(true); }
        show(a.title, [para(`It is in thy world now, for every character played in this browser.`,
          s.on ? 'Press Done in the studio to play it.' : 'The list of quests, in the journal, says where it begins.',
          kept ? '' : 'But this browser has no room to keep it: it will be gone when the page is shut.')], [btn('Good', close, 'go')]);
      };
      show('A quest from somebody', [
        mk('b', '', a.title),
        para(come && `With it come: ${come}.`, a.art ? `And ${a.art === 1 ? 'a picture' : `${a.art} pictures`} drawn for it.` : '',
          stay && `Here already, and to have their part in it as they are: ${stay}.`),
        para(a.here === 2 ? 'Thou hast this very quest already.' : a.here === 1 ? 'Thou hast made a quest of this title thyself, or taken one before.' : 'Nothing that thou hast built or made is changed. It can be taken out again in the studio, under Quests.',
          a.lua && a.here < 2 ? 'It is written as a script. It can do what it likes in the game (give gold, or set wolves on thee), and nothing outside it.' : ''),
        ...(a.bad ? [para(`Something is wrong with it: ${a.bad}`)] : []),
      ], a.here === 2 ? [btn('Close', close, 'go')] : [
        btn('No, thank thee', close),
        ...(a.here === 1 ? [btn('In place of mine', () => take(1))] : []),
        btn(a.here === 1 ? 'Keep both' : 'Add it', () => take(0), 'go'),
      ]);
    }

    function formQuest(q) {
      const F = q.form;
      const draw = () => {
        const names = s.people.map(([n]) => [n, n]);
        const people = (v, none) => { const l = [['', none], ...names]; if (v && !names.some((n) => n[0] === v)) l.push([v, v]); return l; };
        const things = [['', 'Choose…'], ...q.steps.filter((t) => t.kind === 'find' && t.thing).map((t) => [t.thing, `${t.thing} (found)`]), ...itemsAll()];
        const step = (t, i) => {
          const box = mk('div', 'scstep'), head = mk('div', 'scr');
          head.append(mk('b', '', `${i + 1}.`), pick(KINDS, t.kind, (v) => { q.steps[i] = { kind: v, at: t.at, journal: t.journal }; again(draw); }, 'What is to be done'));
          if (i) head.append(btn('↑', () => { q.steps.splice(i - 1, 0, ...q.steps.splice(i, 1)); again(draw); }, '', 'Earlier'));
          if (q.steps.length > 1) head.append(btn('✕', () => { q.steps.splice(i, 1); again(draw); }, '', 'Take this step out'));
          box.append(head);
          const row = (...e) => { const r = mk('div', 'scr'); r.append(...e); box.append(r); };
          const small = (label, el) => { const f = field(label, el); f.classList.add('n'); return f; };
          const where = (none) => placeBtn(t.at, (p) => { t.at = p; }, draw, none);
          if (t.kind === 'slay') {
            row(field('Which', pick([['', 'Choose…'], ...beasts()], t.what || '', (v) => { t.what = v; }, 'Which creature')), small('How many', count(t.n || '1', (v) => { t.n = v; })));
            const f = field('Where', where('Anywhere · choose a place'), t.at ? 'They are there once this step begins, and not before.' : 'Choose a place, and a band of them will be there.');
            box.append(f);
            if (t.at) {
              f.append(btn('Anywhere instead', () => { t.at = null; again(draw); }));
              box.append(field('What they are called', input(t.name, (v) => { t.name = v; }, 'Grak the Cruel', 40), 'May be left empty.'));
            }
          } else if (t.kind === 'find') {
            box.append(field('What', input(t.thing, (v) => { t.thing = v; }, 'Marta’s locket', 40)), field('Where it lies', where()));
          } else if (t.kind === 'go') {
            box.append(field('Where', where()), field('What is told on coming there', area(t.words, (v) => { t.words = v; }, 'It is very quiet here.')));
          } else if (t.kind === 'use') {
            box.append(field('Which', where(), 'A lever, a grave, a statue: whatever stands there, or the ground itself. The player taps it.'), field('What is told then', area(t.words, (v) => { t.words = v; }, 'Somewhere below, a stone door grinds open.')));
          } else if (t.kind === 'scene') {
            const said = mk('textarea');
            said.rows = 5; said.maxLength = 2000; said.value = (t.words || '').split('//').map((l) => l.trim()).join('\n');
            said.placeholder = 'Marta: Look, there!\nHero: I see nothing.\nA cold wind comes off the water.';
            said.addEventListener('input', () => { t.words = said.value.split('\n').map(clean).filter(Boolean).join(' // '); });
            box.append(field('What is looked at', where('Whoever plays · choose a place')), field('What is said', said, 'A line each. Begin it with the name of whoever says it and a colon; Hero is the player; with no name it is only told.'));
          } else if (t.kind === 'talk') {
            box.append(field('With whom', pick(people(t.who, 'Choose…'), t.who || '', (v) => { t.who = v; }, 'With whom')), field('What they say', area(t.words, (v) => { t.words = v; })));
          } else {
            row(field('What', pick(things, t.item || '', (v) => { t.item = v; }, 'Which item')), small('How many', count(t.n || '1', (v) => { t.n = v; })));
            box.append(field('To whom', pick(people(t.who, 'Whoever gave the quest'), t.who || '', (v) => { t.who = v; }, 'To whom')), field('What they say', area(t.words, (v) => { t.words = v; })));
          }
          box.append(field('In the journal', input(t.journal, (v) => { t.journal = v; }, 'Left empty, it is written for thee')));
          return box;
        };
        const steps = mk('div', 'scf');
        steps.style.gap = '10px';
        steps.append(...q.steps.map(step), btn('+ And then', () => { q.steps.push({ kind: 'go' }); again(draw); }));
        const yes = mk('div', 'scr'), pay = mk('div', 'scr'), gifts = mk('div', 'scf');
        yes.append(field('To agree', input(F.accept, (v) => { F.accept = v; }, 'I will see to it.', 60)), field('To refuse', input(F.refuse, (v) => { F.refuse = v; }, 'Not now.', 60)));
        for (const [k, n] of [['gold', 'Gold'], ['fame', 'Fame'], ['karma', 'Karma']]) pay.append(field(n, count(F[k], (v) => { F[k] = v; }, '0')));
        q.items.forEach((it, i) => {
          const r = mk('div', 'scr');
          const n = count(it[1], (v) => { it[1] = v; });
          n.classList.add('n'); n.setAttribute('aria-label', 'How many');
          r.append(pick([['', 'Choose…'], ...itemsAll()], it[0], (v) => { it[0] = v; }, 'Which item'), n, btn('✕', () => { q.items.splice(i, 1); again(draw); }, '', 'Take this out'));
          gifts.append(r);
        });
        if (q.items.length < 6) gifts.append(btn('+ An item', () => { q.items.push(['', '1']); again(draw); }));
        show(q.old ? q.title : 'A new quest', [
          field('Its title', input(q.title, (v) => { q.title = v; }, 'The Miller’s Cat', 60)),
          field('Who gives it', pick(people(F.giver, 'Choose…'), F.giver || '', (v) => { F.giver = v; }, 'Who gives it'),
            names.length ? '' : 'No one has a name yet. Set someone down from Folk, tap them with Look, and name them.'),
          field('Where they are to be found', input(F.place, (v) => { F.place = v; }, 'by the mill, in Hollowbrook'), 'For the list of quests in the journal. Left empty, it says the nearest place that has a name.'),
          field('What they ask', area(F.hello, (v) => { F.hello = v; }, '"My cat is gone, and the wolves are out…"', 3)),
          yes,
          field('What is to be done, in order', steps),
          field('What they say while it is not', area(F.meanwhile, (v) => { F.meanwhile = v; }, '"Is it done? I count on thee."')),
          field('When the last step is done', pick([['', 'It is told to whoever gave the quest'], ['yes', 'The quest is over there and then']], F.close || '', (v) => { F.close = v; }, 'How it ends')),
          field('What they say when it is', area(F.thanks, (v) => { F.thanks = v; }, '"I knew I could trust thee."')),
          pay,
          field('And gives', gifts),
          field('The journal’s last word', input(F.end, (v) => { F.end = v; }, 'It is done, and thou hast thy reward.')),
          btn('Go on with it in Lua', () => {
            const code = big('studio_check', writeQuest(q), 2);
            if (code.startsWith('-- It wants') || code.startsWith('-- Step')) { noteHere(code.slice(3)); return; }
            if (confirm('This turns the form into a script, which can do much more, but cannot be made a form again. Go on?')) luaQuest({ ...q, isForm: false, lua: code });
          }),
        ], footFor(q, draw, () => {
          const bad = big('studio_check', writeQuest(q), 1);
          if (bad) { noteHere(bad); return; }
          keepQuest(q);
        }));
      };
      draw();
    }

    // ---- by hand
    const SNIPS = [
      ['A conversation', 'person("NAME"):topic("Ask about it", function()\n  say "Words."\n  if choose("Yes", "No") == 1 then\n    say "Good."\n  end\nend)\n'],
      ['Creatures, and what follows', 'foes("orc", 5, spot(X, Y), "Grak\'s band")\non.slain("Grak\'s band", function()\n  if foes_left("Grak\'s band") == 0 then\n    journal "They are dead. Go back."\n  end\nend)\n'],
      ['For the list of quests', 'about("NAME", "by the mill, in Hollowbrook",\n  "What it is about, in a line or two.",\n  "good=What this ending is called", "bad=What that one is called")\n-- and, where it is over: finish("The last word.", "good")\n'],
      ['When the player comes near', 'on.reach(spot(X, Y), 4, function()\n  tell "It is cold here."\nend)\n'],
      ['A thing to find', 'lay("a rusty key", spot(X, Y))\non.found("a rusty key", function()\n  journal "I wonder what it opens."\nend)\n'],
      ['A lever, and what it opens', 'on.use(spot(X, Y), function()\n  if stage() == 0 then\n    stage(1)\n    sound "creak"\n    tell "The gate grinds open."\n    clear(spot(X, Y))\n  end\nend)\n'],
      ['At an hour', 'on.hour(22, function()\n  sound "bell"\nend)\n'],
      ['Again and again', 'every(10, function()\n  person("NAME"):say "Fresh bread!"\nend)\n'],
      ['A scene', 'scene(function()\n  local p = person "NAME"\n  camera(p:spot())\n  p:face(hero)\n  p:say "Come with me."\n  p:walk(spot(X, Y))\n  camera(spot(X, Y))\n  p:say "Here it is."\n  camera()\n  p:back()\nend)\n'],
    ];
    function luaQuest(q) {
      const ta = mk('textarea'), nums = mk('div', 'scnum'), code = mk('div', 'sccode');
      for (const [k, v] of [['autocapitalize', 'off'], ['autocorrect', 'off'], ['autocomplete', 'off'], ['spellcheck', 'false'], ['wrap', 'off'], ['aria-label', 'The script']]) ta.setAttribute(k, v);
      ta.value = q.lua;
      const number = () => { const n = ta.value.split('\n').length; if (nums.dataset.n !== String(n)) { nums.dataset.n = n; nums.style.whiteSpace = 'pre'; nums.textContent = Array.from({ length: n }, (_, i) => i + 1).join('\n') + '\n\n'; } nums.scrollTop = ta.scrollTop; };
      const checked = () => { noteHere(big('studio_check', ta.value, 0) || OK); return E.querySelector('.scsay').textContent === OK; };
      const changed = () => {
        // (a phone's keyboard curls quotation marks, which Lua cannot read)
        if (/[“”„‘’]/.test(ta.value)) { const a = ta.selectionStart; ta.value = ta.value.replace(/[“”„]/g, '"').replace(/[‘’]/g, "'"); ta.setSelectionRange(a, a); }
        q.lua = ta.value;
        number();
        clearTimeout(checkT);
        checkT = setTimeout(() => { if (on) checked(); }, 700);
      };
      const put = (t) => { const a = ta.selectionStart; ta.setRangeText(t, a, ta.selectionEnd, 'end'); changed(); ta.focus(); };
      ta.addEventListener('input', changed);
      ta.addEventListener('scroll', () => { nums.scrollTop = ta.scrollTop; });
      ta.addEventListener('keydown', (e) => {
        if (e.key === 'Tab' && !e.shiftKey) { e.preventDefault(); put('  '); }
        if (e.key === 'Enter' && !e.isComposing) {
          // the next line begins under this one, or further in after a `then`
          const l = ta.value.slice(0, ta.selectionStart).split('\n').pop();
          const more = /(\b(then|do|else|repeat)|\bfunction\b[^()]*\([^()]*\))\s*$/.test(l) ? '  ' : '';
          e.preventDefault(); put('\n' + l.match(/^\s*/)[0] + more);
        }
      });
      code.append(nums, ta);
      const draw = () => {
        const bar = mk('div', 'scr');
        const snip = choose([['', '+ Insert…'], ...SNIPS.map(([n], i) => [i, n])], '', (v) => { if (v !== '') put(SNIPS[v][1].replace(/NAME/g, (s.people[0] || ['Marta'])[0])); snip.value = ''; }, 'Put in a piece to change');
        bar.append(snip, btn('📍 Place', () => { const a = ta.selectionStart; pickSpot(([x, y]) => { ta.setSelectionRange(a, a); put(`spot(${x}, ${y})`); }); }, '', 'Put in a place from the map'), btn('Help', () => help(q)));
        show(q.old ? q.title : 'A new quest', [input(q.title, (v) => { q.title = v; }, 'Its title', 60), bar, code], footFor(q, draw, () => {
          if (!checked() && !confirm('Something is wrong with it, as is said below. Keep it even so?')) return;
          keepQuest(q);
        }), 'lua');
        checked();
        number();
      };
      draw();
    }
    const HELP = [
      ['How it goes', [
        ['', 'The whole script is run once when the world begins. In it, say what is to happen when. The words after a function may stand without brackets: say "Hello".'],
        ['stage()  stage(2)', 'How far the quest is: a number, 0 at first, kept with the game. The second sets it.'],
        ['keep.anything = 5', 'What is put in keep (numbers, words, true or false) is kept with the game too. Other variables begin afresh each time.'],
      ]],
      ['Talking', [
        ['person("Marta"):topic("Ask of the cat", function() … end)', 'Adds something to speak of with her. In place of the words may stand a function that gives them, or nil when it is not to be spoken of.'],
        ['say "Words."', 'What they say, in a conversation.'],
        ['choose("Yes", "No")', 'Lets the player choose; gives 1, 2 … and the words chosen.'],
        ['p:say "Hey!"   p:go(spot(x, y))   p:back()   p:spot()', 'Someone calls out, walks somewhere, goes back to their day; where they are. (p is a person.)'],
      ]],
      ['The quest', [
        ['journal "Find the cat."', 'Begins it, and says in the journal what is to be done now.'],
        ['mark("the well", spot(x, y))   unmark()', 'A mark on the map.'],
        ['finish "The cat is home."', 'It is over, with the journal’s last word.'],
        ['begun()   done()   done("Another quest")', 'Is it under way; is it over; is that one over.'],
        ['kept("Another quest", "ending")', 'What that one has put in its keep, so that one quest can follow on from another.'],
        ['again()', 'As if never heard of, to be done once more.'],
      ]],
      ['Things', [
        ['give("gold", 50)   give("healpotion", 2)', 'Items by their name or id. A name the game does not know is a thing of the quest’s own: give "the locket".'],
        ['has("bread")   has("bread", 3)   take("bread", 3)', 'How many the player has (false for none); as many as that?; take them, true if there were enough.'],
        ['lay("the locket", spot(x, y))   on.found("the locket", function() … end)', 'Something to be found, that glints where it lies.'],
        ['p:regard()   p:think(15)', 'What someone thinks of the player, -100 to 100, as the whole town keeps it; and have them think better or worse.'],
        ['hero:hen(true)   hero:hen(false)', 'The player is a hen; and is not.'],
        ['fame(20)   karma(-50)   heal()   hurt(10)   skill("swords")', 'What becomes of the player, and how good they are at something.'],
      ]],
      ['Creatures', [
        ['foes("orc", 5, spot(x, y), "Grak’s band")', 'Sets them down, and minds how many are left. One alone bears the name given.'],
        ['foes_left("Grak’s band")   befriend("Grak’s band")', 'How many are left; send them off.'],
        ['on.slain("Grak’s band", function() … end)', 'When one is slain: by band, by kind ("orc"), or any at all with only the function.'],
      ]],
      ['Places and time', [
        ['spot(141, 118)   place("Hollowmere")', 'A place by numbers, or by its name on the map.'],
        ['player()', 'The player: .x .y .name .hp .fame .karma'],
        ['near(place, 4)   on.reach(place, 4, function() … end)', 'Is the player within so many steps; when they come there.'],
        ['hour()   night()   on.hour(22, function() … end)   on.morning(…)   on.dusk(…)', 'The clock, 0 to 24.'],
        ['fete("midwinter")', 'Where one of the year’s celebrations is kept today, and nil when it is not: lamps, lanterns, carnival, maypole, midsummer, harvest or midwinter.'],
        ['till(20)', 'The hours pass, all at once, till eight in the evening.'],
        ['after(5, function() … end)   every(10, function() … end)   wait(3)', 'In so many seconds; again and again; stop here so long (not in a conversation).'],
        ['tell "A cold wind."   sound "bell"   weather "storm"   teleport(place)', 'Words to the player; a sound (bell, coin, creak, groan, growl, roar, shriek, moan, shout, drum, lute, trumpet, whistle, boom, glass, thud, wind, spell, splash); the weather; the player elsewhere.'],
      ]],
      ['Scenes', [
        ['scene(function() … end)', 'The view and the people are the script’s for a while; the player looks on, and nothing hunts them. In it each thing below waits until it is over. The player can tap on through the words, or skip to the end. Set stage() before it begins.'],
        ['camera(place)   camera()', 'The view glides there; and back to the player.'],
        ['p:walk(place)   hero:walk(place)', 'Someone, or the player (hero), walks there. p stays until p:back().'],
        ['p:say "Words."   hero:say "Words."   say "Night falls."', 'Words below the view: someone’s, the player’s, or no one’s.'],
        ['p:hide()   p:show()', 'Out of sight, till shown again (not only in scenes).'],
        ['p:face(hero)   p:act "strike"', 'Turns to someone or a place; acts: strike, hurt, fall. A house on hen’s legs can sit, and rise.'],
        ['grumholm(spot(187, 5))   grumholm()', 'The island that walks comes up out of open water there, and sits; and goes again.'],
        ['fade(1)   fade(0, 3)   wait(2)   shake()', 'To black, and back in three seconds; a pause; the ground shakes.'],
        ['choose("Yes", "No")', 'Works in a scene too.'],
      ]],
      ['Changing the land', [
        ['on.use(place, function() … end)', 'When the player taps what stands there, and has walked to it.'],
        ['build("Fountain", place)   build("Oak", place, true)', 'Sets down a thing by its name in the studio, or a picture of thine own by its name; true turns it.'],
        ['clear(place)   ground("Bridge", place, place2)', 'Takes away what stands there; makes the ground so, all the way from one place to the other.'],
        ['', 'What a quest changes is kept with the game, is not in the studio, and is as before when the quest is begun again.'],
      ]],
      ['When it goes wrong', [
        ['', 'A mistake is told in the game with its line. In the console: quest shows how each stands, quest log what print("…") wrote, quest stage <title> <n> sets how far it is, quest reset <title> begins it again, and lua <code> runs a line at once.'],
      ]],
    ];
    function help(q) {
      const d = mk('div', 'schelp');
      for (const [h, list] of HELP) {
        d.append(mk('h3', '', h));
        const dl = mk('dl');
        dl.style.margin = '0';
        for (const [c, t] of list) { if (c) { const dt = mk('dt'); dt.append(mk('code', '', c)); dl.append(dt); } dl.append(mk('dd', '', t)); }
        d.append(dl);
      }
      show('What a quest can do', [d], [btn('Back to the script', () => luaQuest(q), 'go')]);
    }

    window.addEventListener('keydown', (e) => { if (on && e.code === 'Escape' && !/INPUT|TEXTAREA|SELECT/.test(e.target.tagName)) { close(); e.preventDefault(); } });
    // ---- the towns' trade (src/game/studio/ledger.rs)
    const LANDS = ['China', 'Over the sea', 'The North', 'The tropics', 'The desert', 'Rome', 'Hrimland', 'The Burning Sea', 'Nyanza', 'The elves'];
    let goodsNew = [];
    function trade(t) {
      const b = JSON.parse(outStr(ex.studio_trade())), here = b.towns.find((o) => o.t === t);
      // what is done is seen at once, and what the game said of it
      const go = (c, quiet) => {
        const n = s.note && s.note[0];
        st('trade:' + c);
        refreshUI(true);
        again(() => trade(t));
        const bad = s.note && /cannot|can be no|already/.test(s.note[1]);
        if (s.note && s.note[0] !== n && (!quiet || bad)) noteHere('', !bad);
      };
      const by = (v) => (v < 5 ? 0.5 : v < 20 ? 1 : 5);
      const less = (v) => Math.max(0, +(v - (v > 20 ? 5 : v > 5 ? 1 : 0.5)).toFixed(2));
      // a number to be made less or more of
      const dial = (label, v, set, fmt) => {
        const w = mk('div', 'scdial');
        const a = btn('−', () => set(less(v)), '', `${label}: less`), c = btn('+', () => set(+(v + by(v)).toFixed(2)), '', `${label}: more`);
        a.disabled = v <= 0;
        const m = mk('span');
        m.append(mk('small', '', label), mk('b', '', fmt ? fmt(v) : String(v)));
        w.append(a, m, c);
        return w;
      };
      const daysRow = () => {
        const r = mk('div', 'scr even');
        for (const n of [1, 10, 100]) r.append(btn(`${n} day${n > 1 ? 's' : ''} on`, () => go(`days:${n}`)));
        return r;
      };
      if (!here) {
        const list = mk('div', 'scf');
        for (let l = 0; l < LANDS.length; l++) {
          const of = b.towns.filter((o) => o.land === l);
          if (!of.length) continue;
          list.append(mk('b', 'schead', LANDS[l]));
          for (const o of of) {
            const k = btn('', () => { goodsNew = []; trade(o.t); }, 'scrow');
            const makes = o.goods.map((g, i) => [g[0], b.goods[i]]).filter((g) => g[0] > 0).sort((p, q) => q[0] - p[0]).slice(0, 4).map((g) => g[1]);
            k.append(mk('b', '', o.name), mk('small', '', `${makes.length ? 'makes ' + makes.join(', ') : 'makes nothing'}${o.bad.filter((x) => x[4]).map((x) => ` · ${x[3]}`).join('')}`));
            list.append(k);
          }
        }
        const often = [['never', 'Never'], ['30', 'Seldom'], ['10', 'As the world has it'], ['5', 'Often'], ['2', 'All the time']];
        const now = b.every ? String(b.every) : 'never';
        if (!often.some((o) => o[0] === now)) often.push([now, `One in ${now} days`]);
        show('The books of the towns', [
          field('Towns', list),
          field('How often things go wrong', pick(often, now, (v) => go(`set:trouble=${v}`, true), 'How often things go wrong'), 'Droughts, bandits, storms: in each part of the world, as the days go by.'),
          field('See how it goes', daysRow(), 'The towns’ days only: the sun stays where it is.'),
        ], [
          ...(b.mine ? [btn('All as it was', () => { if (confirm('Give up every change to the trade? (It can be undone.)')) go('plain', true); })] : []),
          btn('All is well', () => go('calm'), '', 'Put an end to every trouble'),
          btn('Done', close, 'go'),
        ]);
        return;
      }
      const goods = mk('div', 'scf');
      b.goods.forEach((name, i) => {
        const [cap, want, price, store, made, short, mine] = here.goods[i];
        if (!cap && !want && !goodsNew.includes(i)) return;
        const c = mk('div', 'scgood' + (mine && !here.new ? ' mine' : '')), h = mk('div', 'scr');
        // (what nobody in that part of the world makes is not missed)
        const none = !b.towns.some((o) => [0, 0, 1, 2, 2, 2][o.land] === [0, 0, 1, 2, 2, 2][here.land] && o.goods[i][0] > 0);
        const word = none ? 'not made in these parts' : price > 140 ? 'very dear' : price > 112 ? 'dear' : price < 70 ? 'very cheap' : price < 90 ? 'cheap' : 'fair';
        h.append(mk('b', '', name), mk('small', none ? '' : price > 112 || short > 5 ? 'dear' : price < 90 ? 'cheap' : '', !none && short > 5 ? `${short}% short` : word), mk('small', '', `${store} in store`));
        const r = mk('div', 'scr even');
        r.append(dial('Can make', cap, (v) => go(`set:make ${here.word} ${b.words[i]}=${v}`, true)), dial('People want', want, (v) => go(`set:want ${here.word} ${b.words[i]}=${v}`, true)));
        c.append(h, r);
        if (mine && !here.new) c.append(btn('As it was', () => { st(`trade:set:make ${here.word} ${b.words[i]}=`); go(`set:want ${here.word} ${b.words[i]}=`, true); }, 'small'));
        goods.append(c);
      });
      const others = b.goods.map((n, i) => [i, n]).filter(([i]) => !here.goods[i][0] && !here.goods[i][1] && !goodsNew.includes(i));
      if (others.length) goods.append(pick([['', '+ Another good…'], ...others], '', (v) => { if (v !== '') { goodsNew.push(+v); again(() => trade(t)); } }, 'Another good'));
      const roads = mk('div', 'scf');
      for (const [o, freight, days, shut, mine] of here.roads) {
        const other = b.towns.find((q) => q.t === o), key = `road ${here.word} ${other.word}`;
        const c = mk('div', 'scgood' + (mine ? ' mine' : '')), h = mk('div', 'scr');
        h.append(mk('b', '', `To ${other.name}`), mk('small', shut ? 'dear' : '', !days ? 'no road' : shut ? 'shut just now' : 'open'),
          days ? btn('Close it', () => go(`set:${key}=none`, true)) : btn('Open it', () => {
            // (as it was, if there was one)
            st(`trade:set:${key}=`);
            const now = JSON.parse(outStr(ex.studio_trade())).towns.find((q) => q.t === t).roads.find((r) => r[0] === o);
            if (now[2]) { refreshUI(true); again(() => trade(t)); } else go(`set:${key}=0.1 2`, true);
          }));
        c.append(h);
        if (days) {
          const r = mk('div', 'scr even');
          const dd = (v) => go(`set:${key}=${freight} ${v}`, true), ff = (v) => go(`set:${key}=${v.toFixed(3)} ${days}`, true);
          const w = mk('div', 'scdial'), a = btn('−', () => dd(days - 1), '', 'Fewer days'), p = btn('+', () => dd(days + 1), '', 'More days');
          a.disabled = days <= 1; p.disabled = days >= 20;
          const m = mk('span'); m.append(mk('small', '', 'Days'), mk('b', '', String(days))); w.append(a, m, p);
          const x = mk('div', 'scdial'), y = btn('−', () => ff(Math.max(0, freight - 0.02)), '', 'Cheaper freight'), z = btn('+', () => ff(Math.min(2, freight + 0.02)), '', 'Dearer freight');
          y.disabled = freight <= 0;
          const q = mk('span'); q.append(mk('small', '', 'Freight'), mk('b', '', `${Math.round(freight * 100)}`)); x.append(y, q, z);
          r.append(w, x);
          c.append(r);
        }
        roads.append(c);
      }
      const bad = mk('div', 'scf');
      for (const [k, p, q, name, left] of here.bad) {
        const r = mk('div', 'scr mid');
        r.append(mk('span', left ? 'dear' : '', left ? `${name} · ${left} days more` : name), btn(left ? 'End it' : 'Begin', () => go(`trouble:${k}:${p}:${q}`)));
        bad.append(r);
      }
      show(here.name, [
        field('People', dial('Can do so much work', here.hands, (v) => go(`set:hands ${here.word}=${Math.max(5, v)}`, true)), `${here.new ? `${here.grown ? `${here.grown} ${here.grown === 1 ? 'family has' : 'families have'} come since it was founded. ` : ''}It draws families, and builds them houses, while it is fed and trade is lively; in bad times they leave. ${here.grown < 5 ? 'At five it gets a market place, at ten a landmark. ' : here.grown < 10 ? 'At ten it gets a landmark. ' : ''}` : `${here.people}% of those there would be in good times live here now. `}What is made needs hands: with too few, less is made.`),
        field('Purse', mk('b', here.purse >= 160 ? 'cheap' : here.purse < 40 ? 'dear' : '', `${here.gold.toLocaleString('en')} gold${here.gold < 0 ? ', which it owes' : ''} · ${here.purse >= 160 ? 'rich' : here.purse < 0 ? 'in debt' : here.purse < 40 ? 'poor' : 'neither rich nor poor'}`), 'What it sells to other towns brings gold in, and what it buys takes it out. A rich town buys more, and dearer; a poor one buys less, and sells cheap.'),
        field('Goods', goods, 'A day’s work and a day’s wants. Making silk, carts, glass and the rest uses up other goods.'),
        field('Roads', here.roads.length ? roads : mk('small', '', 'There is no other town to go to by land.')),
        field('What can go wrong', here.bad.length ? bad : mk('small', '', 'Nothing much.'), here.bad.length ? 'This is of your game, not of the plan.' : ''),
        field('See how it goes', daysRow()),
      ], [
        btn('‹ Towns', () => trade()),
        btn('Go there', () => { close(); st(`look:${here.x}:${here.y}`); }),
        ...(here.new ? [btn('Give it up', () => { if (confirm(`Strike ${here.name} from the books? (What is built there stays.)`)) { st(`trade:unfound:${t}`); refreshUI(true); trade(); } })] : []),
        btn('Done', close, 'go'),
      ]);
    }

    return { person, quest, trade, gift, hide, close, get on() { return on; } };
  })();

  return { load, refresh, key, keep, arrive, console: console_, get on() { return s.on; }, get reading() { return Scroll.on; } };
})();
