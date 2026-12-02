//! Dev tool: walk the player to random reachable places with the big map's
//! "goto", and report journeys that never arrive.
use brodilka::game::Game;
use brodilka::world::*;
fn main() {
    let mut fails = 0;
    let mut trips = 0;
    for seed in [1997u32, 7, 42] {
        let mut g = Game::new(seed);
        g.create("T", false, 0, "tamer", [0, 0, 0]);
        // a pet wolf at heel
        let mi = brodilka::data::mon_idx("wolf");
        let nid = g.nid();
        let (x, y) = g.ents[0].tile();
        let mut e = brodilka::game::Ent::new(
            nid,
            brodilka::game::EK::Mon(mi),
            "Fang".into(),
            x + 1,
            y,
            60,
        );
        e.pet = 1;
        e.loyal = 100.0;
        g.ents.push(e);
        let mut lost = 0;
        g.pl.ghost = false;
        let mut s = 0x2545F4914F6CDD1Du64 ^ seed as u64;
        let mut rnd = |k: i32| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s % k as u64) as i32
        };
        for _ in 0..25 {
            let _ = lost;
            let (px, py) = g.ents[0].tile();
            let realm = g.map.realm(px, py);
            // a reachable place in the same realm, 20 to 80 tiles off
            let mut to = None;
            for _ in 0..2000 {
                let (x, y) = (px + rnd(161) - 80, py + rnd(161) - 80);
                let d = (x - px).abs().max((y - py).abs());
                if inb(x, y)
                    && d >= 20
                    && g.map.realm(x, y) == realm
                    && g.map.passable(x, y)
                    && g.map.reach[idx(x, y)]
                {
                    to = Some((x, y));
                    break;
                }
            }
            let Some((x, y)) = to else { continue };
            trips += 1;
            g.ents[0].hp = g.ents[0].mhp;
            g.ui_cmd(&format!("goto:{x}:{y}"));
            let mut t = 0.0;
            let mut arrived = false;
            while t < 240.0 {
                g.ents[0].hp = g.ents[0].mhp;
                g.pl.war = false;
                g.update(0.05);
                t += 0.05;
                let p = &g.ents[0];
                if (p.x - x as f32).abs() <= 1.5 && (p.y - y as f32).abs() <= 1.5 {
                    arrived = true;
                    break;
                }
                if p.path.is_empty() && g.pl.held.is_empty() && p.down_t <= 0.0 && t > 1.0 {
                    break;
                }
            }
            // give the pet a few seconds to come up
            for _ in 0..160 {
                g.ents[0].hp = g.ents[0].mhp;
                g.update(0.05);
            }
            if let Some(i) = g.find(nid) {
                g.ents[i].loyal = 100.0;
                g.ents[i].hp = g.ents[i].mhp;
                if arrived && g.ents[i].dist(g.ents[0].x, g.ents[0].y) > 8.0 {
                    lost += 1;
                    let (wx, wy) = g.ents[i].tile();
                    let e = &g.ents[i];
                    println!("seed {seed}: the pet is left behind at {wx},{wy} (tile {} obj {} pass {} reach {} path {} next {:?} target {} fl {}), the player at {x},{y}", g.map.tile(wx, wy), g.map.obj(wx, wy), g.map.passable(wx, wy), g.map.reach[idx(wx, wy)], e.path.len(), e.path.first(), e.combat.target, e.fl);
                }
            } else {
                println!("seed {seed}: the pet is gone");
            }
            if !arrived {
                fails += 1;
                let p = &g.ents[0];
                println!(
                    "seed {seed}: from {px},{py} to {x},{y} (realm {realm}): stopped at {:.1},{:.1} after {t:.0}s, path {} left, target {} down {:.1} chase {} journal: {:?}",
                    p.x, p.y, p.path.len(), p.combat.target, p.down_t, g.pl.chase,

                    g.journal.back().map(|j| j.1.clone())
                );
                for e in g.ents.iter().skip(1) {
                    if !e.dead && e.dist(p.x, p.y) < 2.5 {
                        println!(
                            "      near: {} at {:.1},{:.1} path {:?}",
                            e.name,
                            e.x,
                            e.y,
                            e.path.first()
                        );
                    }
                }
                if let Some(&(nx, ny)) = p.path.first() {
                    println!(
                        "      next {nx},{ny}: tile {} obj {} passable {}",
                        g.map.tile(nx, ny),
                        g.map.obj(nx, ny),
                        g.map.passable(nx, ny)
                    );
                }
                let n = g.journal.len();
                for j in g.journal.iter().skip(n.saturating_sub(6)) {
                    println!("      | {}", j.1);
                }
            }
        }
    }
    println!("{fails} of {trips} journeys failed");
}
