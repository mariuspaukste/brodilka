// CI smoke test for the real wasm build: boots the module in Node, plays a
// little, opens every window, validates the draw buffer, and round-trips a save.
import fs from 'node:fs';

const bytes = fs.readFileSync(process.argv[2] || 'dist/brodilka.wasm');
const dec = new TextDecoder(), enc = new TextEncoder();
let ex;
const { instance } = await WebAssembly.instantiate(bytes, {
  env: {
    js_log: (p, l) => console.error('wasm:', dec.decode(new Uint8Array(ex.memory.buffer, p, l))),
    js_now: () => performance.now(),
  },
});
ex = instance.exports;
const out = (n) => dec.decode(new Uint8Array(ex.memory.buffer, ex.out_ptr(), n));
const input = (s) => { const b = enc.encode(s); new Uint8Array(ex.memory.buffer, ex.inbuf(), b.length).set(b); return b.length; };
const cmd = (s) => ex.ui_cmd(input(s));
const fail = (m) => { console.error('SMOKE FAIL:', m); process.exit(1); };

function checkDraw() {
  const n = ex.cmd_len();
  const U = new Uint32Array(ex.memory.buffer, ex.cmd_ptr(), n);
  const sizes = { 1: 1, 2: 2, 6: 4, 5: 4, 7: 4, 8: 7, 9: 1, 10: 6, 11: 4, 12: 4, 13: 2, 14: 7, 15: 10, 16: 3, 17: 0, 18: 3, 19: 1, 20: 1, 21: 13, 22: 11, 23: 5, 24: 8, 25: 0, 26: 0 };
  let i = 0, ops = 0;
  while (i < n) {
    const op = U[i++];
    if (op === 3 || op === 4) { i += 1 + U[i] * 2; } else if (sizes[op] !== undefined) { i += sizes[op]; } else fail(`bad op ${op} at ${i - 1}`);
    ops++;
  }
  if (i !== n) fail('draw buffer misaligned');
  return ops;
}

ex.init(1997);
if (ex.tex_count() !== 46) fail('textures: ' + ex.tex_count());
// interface art: icon sheet, panel, frame, font, tellers' portraits, glyph advances
if (ex.ui_img_count() !== 5) fail('ui art count');
for (let i = 0; i < 5; i++) if (!(ex.ui_img_w(i) > 0 && ex.ui_img_h(i) > 0)) fail('ui art ' + i);
{
  const w = ex.ui_img_w(0), h = ex.ui_img_h(0);
  const px = new Uint8Array(ex.memory.buffer, ex.ui_img_ptr(0), w * h * 4);
  let opaque = 0;
  for (let i = 3; i < px.length; i += 4) if (px[i]) opaque++;
  if (opaque < 20000) fail('icons look empty: ' + opaque);
  const adv = new Uint8Array(ex.memory.buffer, ex.font_adv_ptr(), 95);
  if (adv[33] < 4) fail('font advances');
}
ex.set_pix(4 / 3);
ex.resize(390, 650);
// the loading screen's baking ahead (Game::preload) comes to an end
{
  let calls = 0;
  while (ex.preload(50) > 0) if (++calls > 2000) fail('preload never finishes');
  if (ex.atlas_next() < 0) fail('preload baked nothing');
  while (ex.atlas_next() >= 0);
}
ex.frame(0.016);
if (JSON.parse(out(ex.ui_json())).screen !== 'create') fail('expected create screen');
let baked = 0;
for (const t of ['warrior', 'mage', 'blacksmith', 'woodsman', 'tamer', 'ranger', 'bard', 'rogue']) {
  ex.init(1997);
  cmd(`create:Smoke:f:2:${t}`);
  let heard = 0;
  for (let k = 0; k < 400; k++) {
    ex.frame(1 / 30);
    // the sounds and the air (web/audio.js plays them)
    const sn = ex.sfx_drain();
    if (sn) heard += out(sn).split(';').filter((x) => x.split(',').length === 3).length;
    if (k % 50 === 0 && typeof JSON.parse(out(ex.ambience())).dark !== 'number') fail('ambience');
    while (ex.atlas_next() >= 0) { if (ex.atlas_w() * ex.atlas_h() === 0) fail('empty atlas'); baked++; }
    if (k % 40 === 0) { ex.ptr_down(200 + (k % 120), 560); ex.ptr_up(200 + (k % 120), 560); }
    if (k % 97 === 0) { cmd('war'); cmd('bandage'); cmd('cast:0'); cmd('kick'); cmd('block:1'); cmd('ride'); cmd('lamp'); }
    if (k % 97 === 20) cmd('block:0');
  }
  const hud = JSON.parse(out(ex.hud_json()));
  if (!hud.created || hud.name !== 'Smoke') fail('hud after create');
  for (const w of ['pack', 'skills', 'spells', 'paperdoll', 'journal', 'help', 'map', 'chronicle']) {
    cmd(`open:${w}`);
    const u = JSON.parse(out(ex.ui_json()));
    if (!u.win || !Array.isArray(u.win.rows)) fail(`window ${w}`);
  }
  cmd('close');
  // the big map: the North's eight moongates, and the realm's rows
  const mk = JSON.parse(out(ex.map_marks()));
  if (!Array.isArray(mk.gates) || mk.gates.length !== 8) fail('map gates: ' + JSON.stringify(mk.gates));
  if (!(ex.realm_y0() === 0 && ex.realm_y1() > 200 && ex.realm_y1() < 260)) fail('realm rows');
  const ops = checkDraw();
  const n = ex.save();
  const save = out(n);
  ex.load(input(save));
  ex.frame(0.016);
  const hud2 = JSON.parse(out(ex.hud_json()));
  if (hud2.name !== 'Smoke') fail('save/load');
  if (heard === 0) fail('no sounds heard');
  console.log(`${t}: ok, ${heard} sounds, ${ops} draw ops, hp ${hud.hp}/${hud.mhp}, save ${n} bytes`);
}
if (baked === 0) fail('no sprites baked');
// world packs: read one, and refuse to swap packs once the world is built
{
  const pk = (fn, s) => { const b = enc.encode(s); new Uint8Array(ex.memory.buffer, ex.pack_buf(b.length), b.length).set(b); return JSON.parse(out(ex[fn](b.length))); };
  const r = pk('pack_check', '[pack]\nid = "smoke"\nname = "Smoke Wórld"\n[mon.wolf]\nname = "a warg"\n[mon.nope]\nname = "x"\n');
  if (!r.ok || r.pack.name !== 'Smoke Wórld' || r.warnings.length !== 1) fail('pack_check: ' + JSON.stringify(r));
  if (pk('pack_check', '[pack]\nname = "no id"\n').ok) fail('pack_check accepted a pack with no id');
  if (pk('pack_set', '[pack]\nid = "late"\n').ok) fail('pack_set after init');
  if (JSON.parse(out(ex.pack_info())).id !== 'brodilka') fail('pack_info');
}
// the developer's console: help, a command that changes the game, completion
{
  const con = (s) => out(ex.console(input(s)));
  if (!con('help').includes('spawn')) fail('console help');
  if (con('gold 777').startsWith('!') || JSON.parse(out(ex.hud_json())).gold !== 777) fail('console gold');
  if (!con('nonsense').startsWith('!')) fail('console error');
  if (!out(ex.console_complete(input('wea'))).startsWith('weather')) fail('console completion');
}
// the build studio: open it, paint a tile, undo it, read the plan back
{
  const con = (s) => out(ex.console(input(s)));
  const st = () => JSON.parse(out(ex.studio_json()));
  if (con('studio').startsWith('!') || !st().on) fail('studio does not open');
  const cat = JSON.parse(out(ex.studio_catalog()));
  if (cat.length < 200) fail('studio catalogue: ' + cat.length);
  for (let n = 0; n < cat.length; n++) if ((ex.studio_thumb(n) > 0) !== cat[n].pic) fail('studio picture: ' + cat[n].name);
  cmd('st:item:' + cat.findIndex((c) => c.name === 'Sand'));
  // on the first open ground there is (which the seed decides)
  for (let k = 0; k < 40 && st().undo === 0; k++) {
    if (con(`tp ${60 + (k % 8) * 15} ${60 + Math.floor(k / 8) * 25}`).startsWith('!')) continue;
    ex.ptr_down(195, 325); ex.ptr_up(195, 325);
    ex.frame(0.016);
  }
  if (st().undo !== 1 || !out(ex.studio_plan(0)).includes('\nrow ')) fail('studio stroke');
  cmd('st:item:' + cat.findIndex((c) => c.name === 'Roman quarter'));
  if (st().way !== 2) fail('studio quarter');
  {
    const t = enc.encode('art 1 2 1 0 solid:2:4:glow A spark\npx ff..\npx ..ff\n');
    new Uint8Array(ex.memory.buffer, ex.pack_buf(t.length), t.length).set(t);
    if (!ex.studio_take(t.length) || !out(ex.studio_art(1)).includes(':2:4:glow')) fail('studio picture kept');
    ex.frame(0.016);
  }
  cmd('st:undo');
  if (out(ex.studio_plan(0)).includes('\nrow ')) fail('studio undo');
  const b = enc.encode('plan 1\nrow 5 5 2.0.0.1.0.9.0\nnonsense\n');
  new Uint8Array(ex.memory.buffer, ex.pack_buf(b.length), b.length).set(b);
  if (!out(ex.studio_load(b.length, 1)).includes('nonsense')) fail('studio plan');
  // a quest in Lua is kept, checked and played; one with a mistake says so
  const pack = (t) => { const e = enc.encode(t); new Uint8Array(ex.memory.buffer, ex.pack_buf(e.length), e.length).set(e); return e.length; };
  if (JSON.parse(out(ex.studio_items())).length < 50) fail('studio items');
  {
    const trade = () => JSON.parse(out(ex.studio_trade()));
    cmd('st:trade:set:make town grain=70');
    if (trade().towns.length < 14 || trade().towns.find((t) => t.word === 'town').goods[0][0] !== 70) fail('studio trade');
    cmd('st:undo');
    if (trade().mine) fail('studio trade undone');
  }
  if (!out(ex.studio_check(pack('local x = 1\ngve(x)'), 0)).startsWith('line 2')) fail('quest check');
  if (!ex.studio_take(pack('quest 1 A Trial\nlua journal("Begun by " .. player().name)\nlua every(0.2, function() stage(stage() + 1) end)'))) fail('quest kept');
  if (!out(ex.studio_quest(1)).includes('lua every')) fail('quest text');
  // handed to somebody: looked at, taken, and what is no quest turned away
  {
    const t = out(ex.studio_give(1));
    if (!t.startsWith('brodilka quest 1\n') || JSON.parse(out(ex.studio_gift(pack(t)))).here !== 2) fail('quest given');
    if (JSON.parse(out(ex.studio_gift(pack('brodilka quest 1\nraze 1 1 4 4\nquest 1 A\nlua x = 1')))).ok) fail('quest that razes');
    const other = t.replace('A Trial', 'Another');
    if (out(ex.studio_gift_take(pack(other), 0)) || JSON.parse(out(ex.studio_gift(pack(other)))).here !== 2) fail('quest taken');
    cmd('st:undo');
  }
  cmd('st:leave');
  if (st().on) fail('studio does not shut');
  for (let i = 0; i < 40; i++) ex.frame(0.05);
  if (!/A Trial: under way, stage \d/.test(con('quest'))) fail('quest played: ' + con('quest'));
  if (con('lua return ("a,b"):gsub(",", ";"), 2^10') !== 'a;b\n1024') fail('lua: ' + con('lua return ("a,b"):gsub(",", ";"), 2^10'));
  // (the page's stack is small: what goes too deep must be told of, not trap)
  if (!out(ex.studio_check(pack('return ' + '('.repeat(5000) + '1'), 0)).includes('too deep')) fail('lua nested');
  if (!con('lua local t = {} setmetatable(t, {__index = function(t, k) return t[k .. "x"] end}) return t.a').includes('calls within calls')) fail('lua in itself');
  if (!con('lua return (("a"):rep(400)):find(("(a"):rep(150) .. (")"):rep(150) .. "b")').length) fail('lua pattern');
  if (!con('lua while true do end').includes('ran too long')) fail('lua without end');
  // a scene takes the view, and gives it back when skipped
  con('lua scene(function() camera(player()) hero:say "Hm." fade(1) wait(30) camera() end)');
  for (let i = 0; i < 10; i++) ex.frame(0.05);
  if (!out(ex.hud_json()).includes('"Hm."')) fail('scene words');
  cmd('scene:skip');
  for (let i = 0; i < 40; i++) ex.frame(0.05);
  if (!out(ex.hud_json()).includes('"scene":null')) fail('scene skipped');
  const fig = ex.studio_figure(pack('folk npc:4 100 100 0 | Marta'));
  if (!(fig & 0xffff) || !new Uint8Array(ex.memory.buffer, ex.studio_figure_ptr(), (fig & 0xffff) * (fig >>> 16) * 4).some((v) => v)) fail('figure');
  con('quest reset');
}
console.log(`atlases baked: ${baked}`);
console.log('SMOKE OK');
