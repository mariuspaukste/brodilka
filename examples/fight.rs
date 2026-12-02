//! Dev tool: set each template down by a monster site, attack the nearest
//! creature and keep fighting; report chases that never come to blows.
use brodilka::data::MONS;
use brodilka::game::{Game, EK};

fn main() {
    let tmpls = [
        "warrior",
        "mage",
        "ranger",
        "tamer",
        "bard",
        "rogue",
        "blacksmith",
    ];
    let mut stuck = 0;
    let mut fights = 0;
    let mut overlaps: Vec<String> = vec![];
    for (k, t) in tmpls.iter().enumerate() {
        let mut g = Game::new(1997 + k as u32);
        g.create("F", false, 0, t, [0, 0, 0]);
        let sites: Vec<(usize, i32, i32)> = g.spawners.iter().map(|s| (s.mon, s.x, s.y)).collect();
        for (si, &(mon, sx, sy)) in sites.iter().enumerate().step_by(3) {
            let d = &MONS[mon];
            if d.passive || d.domestic {
                continue;
            }
            // stand a few tiles off the site, on open ground
            let mut spot = None;
            for r in 1..8 {
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (x, y) = (sx + 4 + dx, sy + 4 + dy);
                        if spot.is_none()
                            && brodilka::world::inb(x, y)
                            && g.map.passable(x, y)
                            && g.map.reach[brodilka::world::idx(x, y)]
                            && !g.ents.iter().skip(1).any(|e| !e.dead && e.tile() == (x, y))
                        {
                            spot = Some((x, y));
                        }
                    }
                }
            }
            let Some((px, py)) = spot else { continue };
            g.pl.ghost = false;
            g.ents[0].hp = g.ents[0].mhp;
            g.ents[0].x = px as f32;
            g.ents[0].y = py as f32;
            g.ents[0].fl = 0;
            g.ents[0].path.clear();
            g.ents[0].down_t = 0.0;
            for _ in 0..2 {
                g.update(0.05);
            }
            let (x0, y0) = (g.ents[0].x, g.ents[0].y);
            let Some(ti) = (1..g.ents.len())
                .filter(|&i| !g.ents[i].dead && matches!(g.ents[i].k, EK::Mon(m) if !MONS[m].passive && !MONS[m].domestic) && g.ents[i].pet == 0 && g.ents[i].dist(x0, y0) < 14.0)
                .min_by(|&a, &b| g.ents[a].dist(x0, y0).total_cmp(&g.ents[b].dist(x0, y0)))
            else {
                continue;
            };
            fights += 1;
            let tid = g.ents[ti].id;
            let name = g.ents[ti].name.clone();
            g.enter_war();
            g.ents[0].combat.target = tid;
            g.pl.chase = true;
            g.pl.repath_t = 0.0;
            let hp0 = g.ents[ti].hp;
            let mut hurt = false;
            let mut t = 0.0;
            while t < 40.0 {
                g.ents[0].hp = g.ents[0].mhp;
                g.ents[0].mana = g.ents[0].mmana;
                g.update(0.05);
                t += 0.05;
                let (px, py) = (g.ents[0].x, g.ents[0].y);
                for e in g.ents.iter().skip(1) {
                    if !e.dead
                        && e.dist(px, py) < 0.45
                        && matches!(e.k, EK::Mon(m) if !MONS[m].flies)
                        && e.pet == 0
                    {
                        overlaps.push(format!(
                            "{} on the player at {:.1},{:.1} (moving {})",
                            e.name,
                            px,
                            py,
                            !e.path.is_empty()
                        ));
                    }
                }
                match g.find(tid) {
                    Some(i) if !g.ents[i].dead => {
                        if g.ents[i].hp < hp0 {
                            hurt = true;
                        }
                    }
                    _ => {
                        hurt = true;
                        break;
                    }
                }
                if g.ents[0].combat.target != tid {
                    break;
                }
            }
            if !hurt && g.ents[0].combat.target == tid {
                stuck += 1;
                let i = g.find(tid).unwrap();
                let (mx, my) = g.ents[i].tile();
                let (qx, qy) = g.ents[0].tile();
                println!(
                    "{t}: site {si} {name} at {mx},{my} (tile {} obj {} fl {}), player at {qx},{qy} fl {}, dist {:.1}, path {}, journal {:?}",
                    g.map.tile(mx, my), g.map.obj(mx, my), g.ents[i].fl, g.ents[0].fl,
                    g.ents[i].dist(g.ents[0].x, g.ents[0].y), g.ents[0].path.len(),
                    g.journal.back().map(|j| j.1.clone())
                );
                println!("   template {}, swing {:.2}, action {:?}, blocking {}, war {}, target {} vs {tid}, atk anim {:.2}", tmpls[k], g.ents[0].combat.swing, std::mem::discriminant(&g.pl.action), g.pl.blocking, g.pl.war, g.ents[0].combat.target, g.ents[0].anim.atk);
                let n = g.journal.len();
                for j in g.journal.iter().skip(n.saturating_sub(8)) {
                    println!("   | {}", j.1);
                }
                let i = g.find(tid).unwrap();
                println!(
                    "   orc hp {}/{} (was {hp0}), weapon {:?}",
                    g.ents[i].hp,
                    g.ents[i].mhp,
                    g.pl.weapon.as_ref().map(|w| w.def().id)
                );
            }
        }
    }
    println!("{stuck} of {fights} fights never came to blows");
    println!("{} frames with a creature on the player", overlaps.len());
    overlaps.dedup();
    for o in overlaps.iter().take(12) {
        println!("  {o}");
    }
}
