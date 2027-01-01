//! Brodilka — an Ultima Online-flavoured sandbox RPG.
//! All game logic lives in Rust; the browser host (web/main.js) only replays
//! draw commands on a canvas and renders HTML windows from JSON.
pub mod bake;
pub mod data;
pub mod economy;
pub mod fates;
pub mod game;
pub mod lua;
pub mod pack;
pub mod powers;
pub mod render;
mod rng;
pub mod save;
pub mod sim;
pub mod tex;
pub mod ui;
pub mod uiart;
pub mod world;

use game::Game;

static mut GAME: Option<Game> = None;
static mut INBUF: [u8; 1 << 16] = [0; 1 << 16];
static mut OUT: String = String::new();

fn g() -> &'static mut Game {
    unsafe { (&mut *(&raw mut GAME)).as_mut().expect("init() not called") }
}
fn out(s: String) -> usize {
    unsafe {
        *(&raw mut OUT) = s;
        (&*(&raw const OUT)).len()
    }
}
fn input(len: usize) -> String {
    unsafe {
        let b = &(&*(&raw const INBUF))[..len.min(1 << 16)];
        String::from_utf8_lossy(b).into_owned()
    }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn js_log(p: *const u8, l: usize);
    fn js_now() -> f64;
}
/// a clock in milliseconds, for keeping work inside a frame
pub fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        js_now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::OnceLock;
        use std::time::Instant;
        static T0: OnceLock<Instant> = OnceLock::new();
        T0.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
    }
}
pub fn log(s: &str) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        js_log(s.as_ptr(), s.len())
    }
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{s}");
}

#[no_mangle]
pub extern "C" fn init(seed: u32) {
    std::panic::set_hook(Box::new(|i| log(&format!("panic: {i}"))));
    let (w, h, zm, pix) = unsafe {
        (&*(&raw const GAME))
            .as_ref()
            .map(|g| (g.w, g.h, g.zoom_mul, g.pix))
            .unwrap_or((800.0, 600.0, 1.0, 1.0))
    };
    // a world pack may fix the seed, so its places always lie where it says
    let seed = pack::get().seed.unwrap_or(seed);
    let mut game = Game::new(seed);
    game.w = w;
    game.h = h;
    game.zoom_mul = zm;
    game.pix = pix;
    game.apply_zoom();
    unsafe {
        *(&raw mut GAME) = Some(game);
    }
}
#[no_mangle]
pub extern "C" fn resize(w: f32, h: f32) {
    let g = g();
    g.w = w;
    g.h = h;
    g.apply_zoom();
}
/// CSS pixels per art pixel used by the host's low-resolution buffer
#[no_mangle]
pub extern "C" fn set_pix(p: f32) {
    let g = g();
    g.pix = p.max(0.25);
    g.apply_zoom();
}
#[no_mangle]
pub extern "C" fn frame(dt: f32) {
    let g = g();
    g.update(dt.clamp(0.0, 0.1));
    g.render();
}
#[no_mangle]
pub extern "C" fn cmd_ptr() -> *const u32 {
    g().cmds.cmd.as_ptr()
}
#[no_mangle]
pub extern "C" fn cmd_len() -> usize {
    g().cmds.cmd.len()
}
#[no_mangle]
pub extern "C" fn str_ptr() -> *const u8 {
    g().cmds.strs.as_ptr()
}
#[no_mangle]
pub extern "C" fn str_len() -> usize {
    g().cmds.strs.len()
}
#[no_mangle]
pub extern "C" fn ptr_down(x: f32, y: f32) {
    let g = g();
    if g.in_scene() {
        return;
    }
    if g.studio.on {
        return g.studio_down(x, y);
    }
    g.ptr_down = true;
    g.ptr_t = 0.0;
    g.ptr_x0 = x;
    g.ptr_y0 = y;
    g.ptr_x = x;
    g.ptr_y = y;
    g.steering = false;
}
#[no_mangle]
pub extern "C" fn ptr_move(x: f32, y: f32) {
    let g = g();
    if g.studio.on {
        return g.studio_move(x, y);
    }
    g.ptr_x = x;
    g.ptr_y = y;
}
#[no_mangle]
pub extern "C" fn ptr_up(x: f32, y: f32) {
    let g = g();
    if g.studio.on {
        return g.studio_up(x, y);
    }
    if g.crow_on() {
        g.crow_tap(x, y);
    } else if g.ptr_down && !g.steering {
        g.tap(x, y);
    }
    g.ptr_down = false;
    g.steering = false;
    g.touch_ui();
}
#[no_mangle]
pub extern "C" fn ptr_cancel() {
    let g = g();
    g.studio_cancel();
    g.ptr_down = false;
    g.steering = false;
}
/// bit 1 up, 2 right, 4 down, 8 left
#[no_mangle]
pub extern "C" fn keys(bits: u32) {
    g().keys = bits as u8;
}
#[no_mangle]
pub extern "C" fn zoom(f: f32) {
    g().zoom_by(f);
}
#[no_mangle]
pub extern "C" fn inbuf() -> *mut u8 {
    unsafe { (&mut *(&raw mut INBUF)).as_mut_ptr() }
}
#[no_mangle]
pub extern "C" fn ui_cmd(len: usize) {
    let s = input(len);
    g().ui_cmd(&s);
}
/// Run a line typed into the developer's console (`game/console.rs`); its
/// output is read back with `out_ptr`.
#[no_mangle]
pub extern "C" fn console(len: usize) -> usize {
    let s = input(len);
    out(g().console(&s))
}
/// Ways to finish a console line, one to a line, read with `out_ptr`.
#[no_mangle]
pub extern "C" fn console_complete(len: usize) -> usize {
    let s = input(len);
    out(g().console_complete(&s).join("\n"))
}
#[no_mangle]
pub extern "C" fn hud_ver() -> u32 {
    g().hud_ver
}
#[no_mangle]
pub extern "C" fn ui_ver() -> u32 {
    g().ui_ver
}
#[no_mangle]
pub extern "C" fn hud_json() -> usize {
    out(g().hud_json())
}
#[no_mangle]
pub extern "C" fn ui_json() -> usize {
    out(g().ui_json())
}
#[no_mangle]
pub extern "C" fn out_ptr() -> *const u8 {
    unsafe { (&*(&raw const OUT)).as_ptr() }
}
#[no_mangle]
pub extern "C" fn save() -> usize {
    let g = g();
    if !g.created {
        return 0;
    }
    out(g.save())
}
/// Load a save from the input buffer; recreates the world with the saved seed.
#[no_mangle]
pub extern "C" fn load(len: usize) -> u32 {
    let s = input(len);
    let seed = save::save_seed(&s).unwrap_or(g().seed);
    init(seed);
    g().load(&s) as u32
}
#[no_mangle]
pub extern "C" fn mini_ptr() -> *const u8 {
    g().mini.as_ptr()
}
/// bumped when the minimap changed (the Shadow moving): redraw the radar
#[no_mangle]
pub extern "C" fn mini_ver() -> u32 {
    g().mini_ver
}
#[no_mangle]
pub extern "C" fn map_w() -> i32 {
    world::W
}
#[no_mangle]
pub extern "C" fn map_h() -> i32 {
    // the minimap covers the whole map, but shows only the player's realm
    world::H
}
/// the rows of the realm the player is in, first and one past the last:
/// the big map keeps to them
#[no_mangle]
pub extern "C" fn realm_y0() -> i32 {
    let g = g();
    g.map.realm_rows(g.view_realm()).0
}
#[no_mangle]
pub extern "C" fn realm_y1() -> i32 {
    let g = g();
    g.map.realm_rows(g.view_realm()).1
}
/// the columns of the realm the player is in, first and one past the last:
/// Rome and China share their rows, each with half of them
#[no_mangle]
pub extern "C" fn realm_x0() -> i32 {
    let g = g();
    g.map.realm_cols(g.view_realm()).0
}
#[no_mangle]
pub extern "C" fn realm_x1() -> i32 {
    let g = g();
    g.map.realm_cols(g.view_realm()).1
}
#[no_mangle]
pub extern "C" fn px() -> f32 {
    g().ents[0].x
}
#[no_mangle]
pub extern "C" fn py() -> f32 {
    g().ents[0].y
}
/// the avatar's chest on screen, in the game's (squeezed) screen units
#[no_mangle]
pub extern "C" fn avatar_sx() -> f32 {
    let g = g();
    g.scr_h(g.ents[0].x, g.ents[0].y, g.ents[0].anim.vz).0
}
#[no_mangle]
pub extern "C" fn avatar_sy() -> f32 {
    let g = g();
    g.scr_h(g.ents[0].x, g.ents[0].y, g.ents[0].anim.vz).1 - 20.0 * render::ZS * g.zoom
}
/// -1 when no player corpse exists
#[no_mangle]
pub extern "C" fn corpse_x() -> f32 {
    g().corpses
        .iter()
        .find(|c| c.player)
        .map(|c| c.x as f32)
        .unwrap_or(-1.0)
}
#[no_mangle]
pub extern "C" fn corpse_y() -> f32 {
    g().corpses
        .iter()
        .find(|c| c.player)
        .map(|c| c.y as f32)
        .unwrap_or(-1.0)
}
/// number of hostile monsters near the player, for the radar (packed list in OUT)
#[no_mangle]
pub extern "C" fn radar_dots() -> usize {
    let g = g();
    let (px, py) = (g.ents[0].x, g.ents[0].y);
    let mut s = String::new();
    let realm = g.view_realm();
    for e in g.ents.iter().skip(1) {
        let (tx, ty) = e.tile();
        if e.dead
            || g.tales.away.contains(&e.id)
            || e.dist(px, py) > 40.0
            || g.map.realm(tx, ty) != realm
        {
            continue;
        }
        let k = match e.k {
            // the player's own beasts show as friends
            game::EK::Mon(_) if e.pet > 0 => 'n',
            game::EK::Mon(m) if data::MONS[m].passive => 'a',
            game::EK::Mon(_) => 'm',
            _ => 'n',
        };
        s.push_str(&format!("{}{:.1},{:.1};", k, e.x, e.y));
    }
    // (what is to be come to, of a night: `game/watch.rs`)
    for (x, y) in g.night_marks() {
        s.push_str(&format!("q{x},{y};"));
    }
    out(s)
}

/// The sounds heard since last asked, "kind,dx,dy;..." in OUT
/// (`game/sfx.rs`; the host makes them, `web/audio.js`).
#[no_mangle]
pub extern "C" fn sfx_drain() -> usize {
    out(g().drain_sfx())
}
/// What the air sounds like where the player stands, JSON in OUT.
#[no_mangle]
pub extern "C" fn ambience() -> usize {
    out(g().ambience_json())
}

/// The big map's icon for a place of note, by its own (untranslated) name.
pub fn poi_icon(name: &str) -> Option<&'static str> {
    Some(match name {
        "Library of Velaquara" | "Library" => "\u{1f4da}",
        "Pub" | "Duskhold Pub" => "\u{1f37a}",
        "Village inn" => "\u{1f6cf}\u{fe0f}",
        "The Powder Yard" => "\u{1f4a5}",
        "The Proving Ground" => "\u{1f3c1}",
        "Roma station" | "Chang'an station" => "\u{1f682}",
        "Harbour" => "\u{2693}",
        "Lighthouse" => "\u{1f6a8}",
        "Market" | "Saltmarket" | "Souq" => "\u{2696}\u{fe0f}",
        "Stables" => "\u{1f40e}",
        "Elephant yard" => "\u{1f418}",
        "Dragon Lair" => "\u{1f409}",
        "Graveyard" | "Crypt stair" | "Undercroft" => "\u{1f480}",
        "Orc Camp" | "Barbarian camp" | "Troll Hills" => "\u{2694}\u{fe0f}",
        "Legion camp" | "Nomad camp" => "\u{26fa}",
        "Mines" | "Dwarf gate" => "\u{26cf}\u{fe0f}",
        "Great forge" => "\u{2692}\u{fe0f}",
        "Mill" => "\u{1f33e}",
        "Castle" | "Maidenburg" | "Castle Morvaine" | "Gloamhold" | "Palace"
        | "Governor's Palace" | "Emperor's palace" | "Kamal Mahal" | "King's hall"
        | "Imperial City" => "\u{1f3f0}",
        "Temple of the Tides"
        | "Temple of Jupiter"
        | "Sun temple"
        | "Great temple"
        | "Pagoda"
        | "Forum" => "\u{1f3db}\u{fe0f}",
        "Colosseum" => "\u{1f3df}\u{fe0f}",
        "Old chapel" | "Cathedral" | "The Drowned Chapel" | "Greyveil Abbey" => "\u{26ea}",
        "Baths" => "\u{2668}\u{fe0f}",
        "Oasis" => "\u{1f334}",
        "Bandstand" => "\u{1f3b5}",
        "Mirror Basin" => "\u{26f2}",
        "Qayl's tower" | "The Pit of Flame" => "\u{1f525}",
        _ => return None,
    })
}

/// The big map's icon for a shop, by its keeper (the inn by its style).
pub fn shop_icon(vendor: usize, style: u8) -> Option<&'static str> {
    use data::*;
    Some(match (vendor, style) {
        (V_SMITH, _) => "\u{2692}\u{fe0f}",
        (V_MAGE, _) => "\u{1f52e}",
        (V_PROV, 2) => "\u{1f6cf}\u{fe0f}",
        (V_PROV, _) => "\u{1f392}",
        (V_HEALER, _) => "\u{2695}\u{fe0f}",
        (V_BANKER, _) => "\u{1f4b0}",
        (V_BARKEEP, _) => "\u{1f37a}",
        (V_LIBRARIAN, _) => "\u{1f4da}",
        (V_STABLE, _) => "\u{1f40e}",
        (V_ALCHEMIST, _) => "\u{2697}\u{fe0f}",
        _ => return None,
    })
}

/// What the big map shows besides the land: the places of note in the
/// player's realm (named as the world pack names them, the larger ones
/// marked, each with its icon if it has one), its shops (an icon for each
/// keeper's trade), its moongates (where each leads, and whether it is open), where
/// the player is, the way they are walking and their corpse. JSON in OUT.
#[no_mangle]
pub extern "C" fn map_marks() -> usize {
    let g = g();
    const MAJOR: [&str; 25] = [
        "Dzimba",
        "The Smoke that Sings",
        "Zafaran",
        "Milh",
        "Hajar",
        "Hrafnvik",
        "Roma",
        "Chang'an",
        "The Great Wall",
        "Suryagarh",
        "Kanakpur",
        "Karak Dhum",
        "Elf valley",
        "Elf wood",
        "Elf haven",
        "Eastern range",
        "Southern range",
        "Town",
        "Duskhold",
        "Village",
        "Graveyard",
        "Orc Camp",
        "Troll Hills",
        "Dragon Lair",
        "West river",
    ];
    let realm = g.view_realm();
    let here = |x: i32, y: i32| g.map.realm(x, y) == realm;
    let pois: Vec<String> = g
        .map
        .pois
        .iter()
        .filter(|&&(n, x, y)| here(x, y) && !n.starts_with("Moongate"))
        .map(|&(n, x, y)| {
            format!(
                "[{},{},{},{},{}]",
                ui::esc(&pack::t(n)),
                x,
                y,
                (MAJOR.contains(&n) || n == "East river") as u8,
                poi_icon(n).map_or("null".into(), ui::esc)
            )
        })
        .collect();
    // the shops, but not one a place of note stands for already
    let marked = |b: &world::Building| {
        g.map.pois.iter().any(|&(n, x, y)| {
            poi_icon(n).is_some() && x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h
        })
    };
    let shops: Vec<String> = g
        .map
        .buildings
        .iter()
        .filter(|b| b.part_of.is_none() && here(b.x + b.w / 2, b.y + b.h / 2) && !marked(b))
        .filter_map(|b| {
            shop_icon(b.vendor, b.style)
                .map(|i| format!("[{},{},{}]", ui::esc(i), b.x + b.w / 2, b.y + b.h / 2))
        })
        .collect();
    let p = &g.ents[0];
    let dest = match g.dest {
        Some((x, y)) => format!("[{x},{y}]"),
        None => "null".into(),
    };
    let corpse = match g.corpses.iter().find(|c| c.player && here(c.x, c.y)) {
        Some(c) => format!("[{},{}]", c.x, c.y),
        None => "null".into(),
    };
    let gates: Vec<String> = g
        .map
        .gates
        .iter()
        .enumerate()
        .filter(|&(_, &(x, y))| here(x, y))
        .map(|(k, &(x, y))| {
            format!(
                "[{},{},{},{}]",
                ui::esc(&pack::t(world::gate_name(g.map.gate_leads_to(k)))),
                x,
                y,
                g.gate_open(k) as u8
            )
        })
        .collect();
    // where the tales under way lead (`game/quests.rs`)
    // (and the player's house, among them)
    let home = g
        .house_gate()
        .map(|(x, y)| (pack::t("Thy house").to_string(), x, y))
        .into_iter()
        // and the haunt of the player's bane
        .chain(g.nemesis.as_ref().map(|n| {
            (
                format!("{} ({})", n.name, pack::t("thy bane")),
                n.haunt.0,
                n.haunt.1,
            )
        }));
    let tales: Vec<String> = g
        .tale_marks()
        .into_iter()
        .chain(home)
        .filter(|&(_, x, y)| here(x, y))
        .map(|(n, x, y)| format!("[{},{},{}]", ui::esc(&n), x, y))
        .collect();
    out(format!(
        "{{\"pois\":[{}],\"shops\":[{}],\"gates\":[{}],\"tales\":[{}],\"me\":[{:.2},{:.2}],\"dest\":{},\"corpse\":{}}}",
        pois.join(","),
        shops.join(","),
        gates.join(","),
        tales.join(","),
        p.x,
        p.y,
        dest,
        corpse
    ))
}

// ---------------------------------------------------------------- world packs
static mut PACK_BUF: Vec<u8> = Vec::new();
/// Room for a world pack's text of `len` bytes; the host writes it there.
#[no_mangle]
pub extern "C" fn pack_buf(len: usize) -> *mut u8 {
    unsafe {
        let b = &mut *(&raw mut PACK_BUF);
        *b = vec![0; len];
        b.as_mut_ptr()
    }
}
fn pack_text(len: usize) -> String {
    unsafe {
        let b = &*(&raw const PACK_BUF);
        String::from_utf8_lossy(&b[..len.min(b.len())]).into_owned()
    }
}
fn pack_report(r: Result<pack::Pack, String>) -> String {
    match r {
        Ok(p) => {
            let w: Vec<String> = data::pack_warnings(&p).iter().map(|s| ui::esc(s)).collect();
            format!(
                "{{\"ok\":true,\"pack\":{},\"warnings\":[{}]}}",
                p.info_json(),
                w.join(",")
            )
        }
        Err(e) => format!("{{\"ok\":false,\"error\":{}}}", ui::esc(&e)),
    }
}
/// Read the pack in the pack buffer without using it: a JSON report in OUT.
#[no_mangle]
pub extern "C" fn pack_check(len: usize) -> usize {
    out(pack_report(pack::Pack::parse(&pack_text(len))))
}
/// Put the pack in the pack buffer in play. Call before `init`: the game's
/// tables are built from it once. A JSON report in OUT.
#[no_mangle]
pub extern "C" fn pack_set(len: usize) -> usize {
    let src = pack_text(len);
    let rep = pack_report(pack::Pack::parse(&src));
    if let Err(e) = pack::set(&src) {
        return out(format!("{{\"ok\":false,\"error\":{}}}", ui::esc(&e)));
    }
    out(rep)
}
/// The pack in play, as JSON in OUT.
#[no_mangle]
pub extern "C" fn pack_info() -> usize {
    out(pack::get().info_json())
}

// ---------------------------------------------------------------- the build studio
/// Hand over the plan in the pack buffer (`pack_buf`), before `init`:
/// `mine` 0 the world's own (web/studio/plan.txt), 1 the one this player has
/// made. Gives what could not be read, a line each, in OUT.
#[no_mangle]
pub extern "C" fn studio_load(len: usize, mine: u32) -> usize {
    out(game::studio::hand_plan(&pack_text(len), mine != 0))
}
/// What the decision server is to be asked for the councils that sit
/// tomorrow (`economy/council.rs`), in OUT: 0 when there is nothing to ask.
#[no_mangle]
pub extern "C" fn council_ask() -> usize {
    let g = g();
    if !g.created {
        return 0;
    }
    g.sim.economy.ask().map_or(0, out)
}
/// Its answer (in the input buffer): how many councils it is for.
#[no_mangle]
pub extern "C" fn council_hear(len: usize) -> usize {
    let s = input(len);
    g().sim.economy.hear(&s)
}
/// The same of the townsfolk near the player (`game/hearts.rs`).
#[no_mangle]
pub extern "C" fn hearts_ask() -> usize {
    let g = g();
    if !g.created {
        return 0;
    }
    g.hearts_ask().map_or(0, out)
}
#[no_mangle]
pub extern "C" fn hearts_hear(len: usize) -> usize {
    let s = input(len);
    g().hearts_hear(&s)
}
/// The same of what is settled once a day (`game/fates.rs`).
#[no_mangle]
pub extern "C" fn fates_ask() -> usize {
    let g = g();
    if !g.created {
        return 0;
    }
    g.fates_ask().map_or(0, out)
}
#[no_mangle]
pub extern "C" fn fates_hear(len: usize) -> usize {
    let s = input(len);
    g().fates_hear(&s)
}
/// The month and the day it is where the player sits (`game/fetes.rs`).
#[no_mangle]
pub extern "C" fn today(month: u32, day: u32) {
    game::fetes::hand_today(month as i32, day as i32);
}
/// The endings found, of all the characters played here: as the page kept
/// them (in the pack buffer), and, when there are new ones, to keep (in OUT).
#[no_mangle]
pub extern "C" fn found_hand(len: usize) {
    game::script::ledger::hand_found(&pack_text(len));
}
#[no_mangle]
pub extern "C" fn found_take() -> usize {
    game::script::ledger::take_found().map_or(0, out)
}
/// The plan made here: this player's own part (`all` 0), to be kept, or
/// with the world's own under it (1), to be handed on. In OUT.
#[no_mangle]
pub extern "C" fn studio_plan(all: u32) -> usize {
    out(g().studio_text(all != 0))
}
static mut FIGURE: Vec<u8> = Vec::new();
/// Someone as the text in the pack buffer has them (a plan's `folk` line):
/// their figure, at `studio_figure_ptr`; its width + height * 65536, or 0.
#[no_mangle]
pub extern "C" fn studio_figure(len: usize) -> u32 {
    let Some((w, h, px)) = g().studio_figure(&pack_text(len)) else {
        return 0;
    };
    unsafe { *(&raw mut FIGURE) = px };
    w as u32 | (h as u32) << 16
}
#[no_mangle]
pub extern "C" fn studio_figure_ptr() -> *const u8 {
    unsafe { (*(&raw const FIGURE)).as_ptr() }
}
/// The plate of the book named in the pack buffer, at `book_plate_ptr`; its
/// width + height * 65536, or 0.
#[no_mangle]
pub extern "C" fn book_plate(len: usize) -> u32 {
    use bake::plates::{plate, size};
    let id = pack_text(len);
    let Some(px) = plate(&id) else {
        return 0;
    };
    let (w, h) = size(&id);
    unsafe { *(&raw mut FIGURE) = px };
    w as u32 | (h as u32) << 16
}
#[no_mangle]
pub extern "C" fn book_plate_ptr() -> *const u8 {
    studio_figure_ptr()
}
/// Every item there is, JSON in OUT.
#[no_mangle]
pub extern "C" fn studio_items() -> usize {
    out(game::studio::items_json())
}
/// Quest `id` as the plan has it, text in OUT.
#[no_mangle]
pub extern "C" fn studio_quest(id: u32) -> usize {
    out(g().quest_text(id as u16))
}
/// Quest `id` with its people, to be handed to somebody (`game/studio/gift.rs`),
/// in OUT; or `! ` and why it cannot be.
#[no_mangle]
pub extern "C" fn studio_give(id: u32) -> usize {
    out(g()
        .give_quest(id as u16)
        .unwrap_or_else(|e| format!("! {e}")))
}
/// What the quest in the pack buffer is, that somebody has handed over: JSON
/// in OUT. Nothing is changed by looking.
#[no_mangle]
pub extern "C" fn studio_gift(len: usize) -> usize {
    out(g().gift_json(&pack_text(len)))
}
/// Take it, `instead` of the player's own of that title or beside it; in OUT
/// why it could not be, or nothing.
#[no_mangle]
pub extern "C" fn studio_gift_take(len: usize, instead: u32) -> usize {
    out(g()
        .take_gift(&pack_text(len), instead != 0)
        .err()
        .unwrap_or_default())
}
/// The books of the towns for the studio's *Trade* tab, JSON in OUT.
#[no_mangle]
pub extern "C" fn studio_trade() -> usize {
    out(g().trade_json())
}
/// What is wrong with the script (`form` 0) or the form's text in the pack
/// buffer, in OUT; with `form` 2, the script the form makes.
#[no_mangle]
pub extern "C" fn studio_check(len: usize, form: u32) -> usize {
    out(game::script::form::look(&pack_text(len), form))
}
/// Picture `id` drawn in the studio, as text in OUT.
#[no_mangle]
pub extern "C" fn studio_art(id: u32) -> usize {
    out(g().art_text(id as u8))
}
/// The piece of the world copied, as text in OUT (empty: none).
#[no_mangle]
pub extern "C" fn studio_piece() -> usize {
    out(g().clip_text())
}
/// Take up what is in the pack buffer, a piece to set down or a picture just
/// drawn: 1 if it could be.
#[no_mangle]
pub extern "C" fn studio_take(len: usize) -> u32 {
    g().studio_take(&pack_text(len)) as u32
}
/// How the studio stands, JSON in OUT.
#[no_mangle]
pub extern "C" fn studio_json() -> usize {
    out(g().studio_json())
}
/// All there is to build with, JSON in OUT.
#[no_mangle]
pub extern "C" fn studio_catalog() -> usize {
    out(game::studio::catalog_json())
}
/// Draw item `n` of the catalogue, feet at (80, 140), into the thumbnail's
/// own command buffer; gives its length.
#[no_mangle]
pub extern "C" fn studio_thumb(n: usize) -> usize {
    let g = g();
    g.studio_thumb(n);
    g.studio.thumb.cmd.len()
}
#[no_mangle]
pub extern "C" fn thumb_ptr() -> *const u32 {
    g().studio.thumb.cmd.as_ptr()
}
/// Move the studio's view by so much of the screen.
#[no_mangle]
pub extern "C" fn studio_pan(dx: f32, dy: f32) {
    g().studio_pan(dx, dy);
}
/// The mouse is over (x, y), no button held.
#[no_mangle]
pub extern "C" fn studio_hover(x: f32, y: f32) {
    g().studio_hover(x, y);
}

// ---------------------------------------------------------------- art assets
static ART: std::sync::OnceLock<(Vec<tex::Texture>, Vec<u8>)> = std::sync::OnceLock::new();
fn art() -> &'static (Vec<tex::Texture>, Vec<u8>) {
    ART.get_or_init(|| (tex::textures(), tex::palette()))
}
#[no_mangle]
pub extern "C" fn tex_count() -> usize {
    art().0.len()
}
#[no_mangle]
pub extern "C" fn tex_w(i: usize) -> usize {
    art().0[i].w
}
#[no_mangle]
pub extern "C" fn tex_h(i: usize) -> usize {
    art().0[i].h
}
#[no_mangle]
pub extern "C" fn tex_ptr(i: usize) -> *const u8 {
    art().0[i].rgba.as_ptr()
}
/// 256 RGB triples
#[no_mangle]
pub extern "C" fn pal_ptr() -> *const u8 {
    art().1.as_ptr()
}

// ---------------------------------------------------------------- interface art
/// 0 icon sheet, 1 leather panel, 2 bronze frame, 3 pixel font; plus font advances
struct UiArt {
    imgs: Vec<(Vec<u8>, usize, usize)>,
    adv: Vec<u8>,
}
static UI_ART: std::sync::OnceLock<UiArt> = std::sync::OnceLock::new();
fn ui_art() -> &'static UiArt {
    UI_ART.get_or_init(|| {
        let icons = bake::icons::bake_icons(|n| {
            data::ITEMS
                .iter()
                .find(|d| d.id == n)
                .map(|d| d.color)
                .unwrap_or(0x9a9a9aff)
        });
        let (frgba, fw, fh, adv) = uiart::font();
        UiArt {
            imgs: vec![
                (icons.rgba, icons.w, icons.h),
                uiart::panel(),
                uiart::frame(),
                (frgba, fw, fh),
                bake::faces::bake_faces(),
            ],
            adv,
        }
    })
}
/// how many interface images there are: icons, panel, frame, font, faces
#[no_mangle]
pub extern "C" fn ui_img_count() -> usize {
    ui_art().imgs.len()
}
#[no_mangle]
pub extern "C" fn ui_img_w(i: usize) -> usize {
    ui_art().imgs[i].1
}
#[no_mangle]
pub extern "C" fn ui_img_h(i: usize) -> usize {
    ui_art().imgs[i].2
}
#[no_mangle]
pub extern "C" fn ui_img_ptr(i: usize) -> *const u8 {
    ui_art().imgs[i].0.as_ptr()
}
/// advance widths of the 95 printable ASCII glyphs
#[no_mangle]
pub extern "C" fn font_adv_ptr() -> *const u8 {
    ui_art().adv.as_ptr()
}

// ---------------------------------------------------------------- baked sprites
/// 1 while the player is on the move or fighting: the host draws more
/// frames a second then (see `fpscap` in web/main.js).
#[no_mangle]
pub extern "C" fn lively() -> u32 {
    g().lively() as u32
}

/// Bake ahead for up to `ms` milliseconds (the loading screen): returns the
/// work left, 0 when everything in view is baked. See `Game::preload`.
#[no_mangle]
pub extern "C" fn preload(ms: f64) -> u32 {
    g().preload(ms)
}
// ---------------------------------------------------------------- baked sprites
/// Hand the next freshly baked atlas to the host: returns its id or -1.
#[no_mangle]
pub extern "C" fn atlas_next() -> i32 {
    let g = g();
    g.sprites.current = g.sprites.pending.pop_front();
    g.sprites
        .current
        .as_ref()
        .map(|(id, _)| *id as i32)
        .unwrap_or(-1)
}
#[no_mangle]
pub extern "C" fn atlas_ptr() -> *const u8 {
    g().sprites
        .current
        .as_ref()
        .map(|(_, a)| a.rgba.as_ptr())
        .unwrap_or(std::ptr::null())
}
#[no_mangle]
pub extern "C" fn atlas_w() -> usize {
    g().sprites.current.as_ref().map(|(_, a)| a.w).unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn atlas_h() -> usize {
    g().sprites.current.as_ref().map(|(_, a)| a.h).unwrap_or(0)
}
/// An atlas the host may drop: its id or -1.
#[no_mangle]
pub extern "C" fn atlas_evicted() -> i32 {
    g().sprites
        .evicted
        .pop_front()
        .map(|i| i as i32)
        .unwrap_or(-1)
}

/// The circle of transparency about the player (`render/see.rs`): its
/// radius in tiles (0 for none) and how much of what stands in front shows
/// inside it, 0..1. The host keeps the setting.
#[no_mangle]
pub extern "C" fn set_see(r: f32, a: f32) {
    render::set_see(r, a);
}
