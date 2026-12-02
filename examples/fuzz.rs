//! Dev tool: play the game at random and look for trouble: panics, and
//! broken invariants (a creature in a wall, a NaN position, hit points over
//! the maximum, a save that does not load back).
//! cargo run --release --example fuzz -- [seconds per run] [runs]
use brodilka::game::{Game, EK};
use brodilka::world::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct R(u64);
impl R {
    fn n(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, k: usize) -> usize {
        (self.n() % k.max(1) as u64) as usize
    }
    fn f(&mut self) -> f32 {
        (self.n() % 10_000) as f32 / 10_000.0
    }
}

/// the (label, command) pairs of the window's buttons
fn buttons(j: &str) -> Vec<String> {
    let b = j.as_bytes();
    let mut out = vec![];
    let read = |mut i: usize| -> Option<(String, usize)> {
        if b.get(i) != Some(&b'"') {
            return None;
        }
        i += 1;
        let mut s = String::new();
        while i < b.len() {
            match b[i] {
                b'\\' => {
                    s.push(b[i + 1] as char);
                    i += 2;
                }
                b'"' => return Some((s, i + 1)),
                c => {
                    s.push(c as char);
                    i += 1;
                }
            }
        }
        None
    };
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b'[' && b[i + 1] == b'"' {
            if let Some((_, e)) = read(i + 1) {
                if b.get(e) == Some(&b',') {
                    if let Some((c, e2)) = read(e + 1) {
                        if b.get(e2) == Some(&b']') {
                            out.push(c);
                            i = e2;
                            continue;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    out
}

const WINS: &[&str] = &[
    "pack",
    "skills",
    "spells",
    "paperdoll",
    "journal",
    "help",
    "map",
    "chronicle",
    "bank",
];
const TEMPLATES: &[&str] = &[
    "warrior",
    "mage",
    "blacksmith",
    "woodsman",
    "tamer",
    "ranger",
    "bard",
    "rogue",
    "custom",
];

fn check(g: &Game, t: f32, seen: &mut std::collections::HashSet<String>) {
    let mut bad = |s: String| {
        let key: String = s.split(" at ").next().unwrap_or("").to_string();
        if seen.insert(key) {
            println!("  [{t:.0}s] {s}");
        }
    };
    let p = &g.ents[0];
    if !p.x.is_finite() || !p.y.is_finite() || !inb(p.x.round() as i32, p.y.round() as i32) {
        bad(format!("player position broken at {} {}", p.x, p.y));
    }
    {
        let (x, y) = (p.x.round() as i32, p.y.round() as i32);
        if inb(x, y)
            && p.fl == 0
            && !g.pl.sailing
            && !g.map.passable(x, y)
            && !g.pl.ghost
            && g.map.tile(x, y) != T_MOUNT
            && g.map.obj(x, y) != O_STAIRS
        {
            bad(format!(
                "player inside {} (obj {}) at {x},{y}",
                g.map.tile(x, y),
                g.map.obj(x, y)
            ));
        }
        if inb(x, y) && g.pl.sailing && g.map.tile(x, y) != T_WATER {
            bad(format!("player sailing on land at {x},{y}"));
        }
    }
    if p.hp > p.mhp {
        bad(format!("player hp {} over max {}", p.hp, p.mhp));
    }
    if p.mana > p.mmana || p.mana < 0 {
        bad(format!("player mana {} of {}", p.mana, p.mmana));
    }
    if g.pl.gold < 0 {
        bad(format!("gold below nothing: {}", g.pl.gold));
    }
    for it in &g.pl.pack {
        if it.qty == 0 {
            bad(format!("an empty stack of {} in the pack", it.def().id));
        }
    }
    for e in g.ents.iter().skip(1) {
        if e.dead {
            continue;
        }
        if !e.x.is_finite() || !e.y.is_finite() {
            bad(format!("{} has a NaN position", e.name));
            continue;
        }
        let (x, y) = (e.x.round() as i32, e.y.round() as i32);
        if !inb(x, y) {
            bad(format!("{} off the map at {x},{y}", e.name));
            continue;
        }
        let swims = matches!(e.k, EK::Mon(m) if brodilka::data::MONS[m].swims);
        if matches!(e.k, EK::Mon(m) if brodilka::data::MONS[m].flies) {
            continue;
        }
        if e.fl == 0 && !swims && !g.map.passable(x, y) && g.map.tile(x, y) != T_WATER {
            bad(format!(
                "{} stands in {} (obj {}) at {x},{y}",
                e.name,
                g.map.tile(x, y),
                g.map.obj(x, y)
            ));
        }
        if e.fl == 0
            && !swims
            && g.map.tile(x, y) == T_WATER
            && !matches!(e.k, EK::Mon(m) if matches!(brodilka::data::MONS[m].id, "cthulhu" | "deepone" | "crab"))
        {
            bad(format!("{} stands in the water at {x},{y}", e.name));
        }
        if swims && g.map.tile(x, y) != T_WATER {
            bad(format!("{} swims on dry land at {x},{y}", e.name));
        }
        if e.hp > e.mhp && e.mhp > 0 {
            bad(format!(
                "{} hp {} over max {} at {x},{y}",
                e.name, e.hp, e.mhp
            ));
        }
    }
}

fn main() {
    let mut a = std::env::args().skip(1);
    let secs: f32 = a.next().and_then(|s| s.parse().ok()).unwrap_or(600.0);
    let runs: u64 = a.next().and_then(|s| s.parse().ok()).unwrap_or(6);
    std::panic::set_hook(Box::new(|_| {}));
    for run in 0..runs {
        let seed = [1997u32, 7, 42, 31337, 2024, 555, 9, 77][run as usize % 8];
        let tmpl = TEMPLATES[run as usize % TEMPLATES.len()];
        let mut r = R(0x9e37_79b9_7f4a_7c15 ^ (run + 1) * 0x1234_5678_9abc);
        println!("run {run}: seed {seed}, {tmpl}");
        let mut g = Game::new(seed);
        g.w = 800.0;
        g.h = 600.0;
        g.apply_zoom();
        g.create("Fuzz", run % 2 == 0, 0, tmpl, [5, 8, 11]);
        g.pl.gold = 5000;
        let mut seen = std::collections::HashSet::new();
        // id -> (x, y, seconds with a path but no movement)
        let mut still: std::collections::HashMap<u32, (f32, f32, f32)> = Default::default();
        let mut peak = (0usize, 0usize, 0usize);
        let mut said: std::collections::HashMap<String, (u32, f32)> = Default::default();
        let mut last_j = g.journal.back().map(|j| j.0).unwrap_or(0);
        let mut t = 0.0f32;
        let mut last = String::new();
        let dt = 0.05;
        while t < secs {
            let step = catch_unwind(AssertUnwindSafe(|| {
                let roll = r.below(1000);
                let what: String;
                if roll < 25 {
                    let (x, y) = (r.f() * 800.0, r.f() * 600.0);
                    g.tap(x, y);
                    what = format!("tap {x:.0},{y:.0}");
                } else if roll < 45 {
                    let j = g.ui_json();
                    let bs = buttons(&j);
                    if bs.is_empty() {
                        let w = WINS[r.below(WINS.len())];
                        g.ui_cmd(&format!("open:{w}"));
                        what = format!("open:{w}");
                    } else {
                        let c = bs[r.below(bs.len())].clone();
                        g.ui_cmd(&c);
                        what = c;
                    }
                } else if roll < 52 {
                    let n = g.pl.pack.len();
                    if n > 0 {
                        let k = r.below(n);
                        what = format!("use:{k} ({})", g.pl.pack[k].def().id);
                        g.ui_cmd(&format!("use:{k}"));
                    } else {
                        what = "nothing".into();
                    }
                } else if roll < 60 {
                    g.keys = [0u8, 1, 2, 4, 8, 3, 6, 12, 9][r.below(9)];
                    what = format!("keys {}", g.keys);
                } else if roll < 62 {
                    // somewhere else in the world: a reachable tile
                    let mut to = None;
                    for _ in 0..200 {
                        let (x, y) = (r.below(W as usize) as i32, r.below(H as usize) as i32);
                        if g.map.passable(x, y) && g.map.reach[idx(x, y)] {
                            to = Some((x, y));
                            break;
                        }
                    }
                    if let Some((x, y)) = to {
                        g.cancel_activity();
                        g.pl.sailing = false;
                        g.ents[0].x = x as f32;
                        g.ents[0].y = y as f32;
                        g.ents[0].fl = 0;
                        g.ents[0].path.clear();
                        g.snap_camera();
                    }
                    what = format!("teleport {to:?}");
                } else if roll < 63 {
                    let (x, y) = (r.below(W as usize) as i32, r.below(H as usize) as i32);
                    g.ui_cmd(&format!("goto:{x}:{y}"));
                    what = format!("goto {x},{y}");
                } else if roll < 64 {
                    for c in [
                        "war",
                        "block",
                        "kick",
                        "bandage",
                        "potion",
                        "lastspell",
                        "lamp",
                        "dig",
                        "ride",
                        "fetchhorse",
                    ] {
                        if r.below(6) == 0 {
                            g.ui_cmd(c);
                        }
                    }
                    what = "verbs".into();
                } else if roll < 65 {
                    let s = g.save();
                    let mut h = Game::new(seed);
                    if !h.load(&s) {
                        println!("  [{t:.0}s] a save did not load back");
                    } else {
                        let (a, b) = (&g.pl, &h.pl);
                        let pack = |p: &brodilka::game::Pl| {
                            let mut v: Vec<(usize, u32)> =
                                p.pack.iter().map(|i| (i.id, i.qty)).collect();
                            v.sort();
                            v
                        };
                        if a.gold != b.gold
                            || a.skills != b.skills
                            || pack(a) != pack(b)
                            || a.ghost != b.ghost
                            || g.quests.save_line() != h.quests.save_line()
                        {
                            println!("  [{t:.0}s] the save drifted: gold {} vs {}, ghost {} vs {}, packs equal {}, skills equal {}, quests {} vs {}",
                                a.gold, b.gold, a.ghost, b.ghost, pack(a) == pack(b), a.skills == b.skills, g.quests.save_line(), h.quests.save_line());
                        }
                        let (p, q) = (&g.ents[0], &h.ents[0]);
                        if (p.x - q.x).abs() > 1.5 || (p.y - q.y).abs() > 1.5 {
                            println!(
                                "  [{t:.0}s] loaded at {:.1},{:.1}, saved at {:.1},{:.1}",
                                q.x, q.y, p.x, p.y
                            );
                        }
                    }
                    what = "save/load".into();
                } else {
                    what = String::new();
                }
                g.update(dt);
                if r.below(200) == 0 {
                    g.sprites.budget = 3;
                    g.render();
                }
                let _ = g.hud_json();
                what
            }));
            match step {
                Ok(w) => {
                    if !w.is_empty() {
                        last = w;
                    }
                }
                Err(e) => {
                    let msg = e
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                        .unwrap_or_default();
                    let p = &g.ents[0];
                    println!(
                        "  PANIC at {t:.1}s after '{last}': {msg} (player at {:.1},{:.1} realm {})",
                        p.x,
                        p.y,
                        g.map.realm(p.x as i32, p.y as i32)
                    );
                    break;
                }
            }
            check(&g, t, &mut seen);
            for j in g.journal.iter() {
                if j.0 > last_j {
                    // numbers vary: count the shape of the line
                    let key: String =
                        j.1.chars()
                            .map(|c| if c.is_ascii_digit() { '#' } else { c })
                            .collect();
                    let e = said.entry(key).or_insert((0, t));
                    e.0 += 1;
                }
            }
            last_j = g.journal.back().map(|j| j.0).unwrap_or(last_j);
            // anything that wants to walk but has not moved in 30 seconds
            if (t / dt) as i64 % 20 == 0 {
                let mut now = std::collections::HashMap::new();
                for e in g.ents.iter() {
                    let p0 = &g.ents[0];
                    if e.dead
                        || e.path.is_empty()
                        || e.down_t > 0.0
                        || g.map.realm(e.x as i32, e.y as i32)
                            != g.map.realm(p0.x as i32, p0.y as i32)
                        || e.dist(p0.x, p0.y) > 40.0
                    {
                        continue;
                    }
                    let prev = still.get(&e.id).copied();
                    let s = match prev {
                        Some((x, y, s)) if (x - e.x).abs() < 0.05 && (y - e.y).abs() < 0.05 => {
                            s + 1.0
                        }
                        _ => 0.0,
                    };
                    if s >= 30.0 && seen.insert(format!("stuck {}", e.name)) {
                        println!(
                            "  [{t:.0}s] {} stuck 30s at {:.1},{:.1} with a path to {:?}",
                            e.name,
                            e.x,
                            e.y,
                            e.path.last()
                        );
                    }
                    now.insert(e.id, (e.x, e.y, s));
                }
                still = now;
                peak = (
                    peak.0.max(g.ents.len()),
                    peak.1.max(g.corpses.len()),
                    peak.2.max(g.fx.len()),
                );
            }
            t += dt;
        }
        let p = &g.ents[0];
        println!("  peak: {} ents, {} corpses, {} fx", peak.0, peak.1, peak.2);
        let mut top: Vec<_> = said.into_iter().collect();
        top.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
        for (k, (n, _)) in top.iter().take(6) {
            println!("    {n}x {k}");
        }
        println!(
            "  done: hp {}/{}, gold {}, {} ents, ghost {}, at {:.0},{:.0}",
            p.hp,
            p.mhp,
            g.pl.gold,
            g.ents.len(),
            g.pl.ghost,
            p.x,
            p.y
        );
        let _ = EK::Player;
    }
}
