//! Dev tool: sail at random on open water and check the boat and the sea
//! serpents behave: the boat keeps to the water, serpents too.
use brodilka::data::MONS;
use brodilka::game::{Game, EK};
use brodilka::world::*;
fn main() {
    for seed in [1997u32, 7, 42] {
        let mut g = Game::new(seed);
        g.create("S", false, 0, "ranger", [0, 0, 0]);
        let mut s = 0x9E3779B97F4A7C15u64 ^ seed as u64;
        let mut rnd = |k: i32| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s % k.max(1) as u64) as i32
        };
        // open water
        let mut sea = vec![];
        for y in 0..H {
            for x in 0..W {
                if (-2..=2).all(|d: i32| {
                    (-2..=2).all(|e: i32| inb(x + d, y + e) && g.map.tile(x + d, y + e) == T_WATER)
                }) && g.map.realm(x, y) <= 2
                {
                    sea.push((x, y));
                }
            }
        }
        let (mut bad, mut serp, mut trips) = (0, 0, 0);
        for _ in 0..30 {
            let (x, y) = sea[rnd(sea.len() as i32) as usize];
            g.pl.sailing = true;
            g.ents[0].x = x as f32;
            g.ents[0].y = y as f32;
            g.ents[0].path.clear();
            let (gx, gy) = sea[rnd(sea.len() as i32) as usize];
            if g.map.realm(gx, gy) != g.map.realm(x, y) {
                continue;
            }
            trips += 1;
            g.ui_cmd(&format!("goto:{gx}:{gy}"));
            for _ in 0..1200 {
                g.ents[0].hp = g.ents[0].mhp;
                g.update(0.05);
                let (px, py) = g.ents[0].tile();
                if g.pl.sailing && g.map.tile(px, py) != T_WATER {
                    bad += 1;
                    println!("seed {seed}: the boat on land at {px},{py}");
                    break;
                }
                for e in g.ents.iter() {
                    if !e.dead && matches!(e.k, EK::Mon(m) if MONS[m].swims) {
                        let (ex, ey) = e.tile();
                        if g.map.tile(ex, ey) != T_WATER {
                            serp += 1;
                            println!("seed {seed}: a serpent on land at {ex},{ey}");
                        }
                    }
                }
            }
        }
        let n = g
            .ents
            .iter()
            .filter(|e| !e.dead && matches!(e.k, EK::Mon(m) if MONS[m].swims))
            .count();
        println!("seed {seed}: {trips} trips, {bad} boat-on-land, {serp} serpent-on-land frames, {n} serpents about");
    }
}
