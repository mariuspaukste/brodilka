//! Dev tool: how each newcomer fares, one against one in the open, with
//! what a guard may send them after: `duel [rounds]`. For each creature the
//! share of fights won, and what it cost in hit points.
use brodilka::data::{item_idx, MONS};
use brodilka::game::{Game, EK};
use brodilka::world::{idx, O_NONE, T_GRASS};

const DT: f32 = 1.0 / 20.0;

fn main() {
    let rounds: u32 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(12);
    let who = ["warrior", "ranger", "rogue", "mage"];
    println!("{:12} {}", "", who.map(|w| format!("{w:>18}")).join(""));
    for m in [
        "mongbat",
        "wolf",
        "jackal",
        "slime",
        "skeleton",
        "zombie",
        "orc",
        "brigand",
        "scorpion",
        "orcarcher",
        "spider",
        "barbarian",
        "bandit",
        "tiger",
        "troll",
    ] {
        let Some(mon) = MONS.iter().position(|d| d.id == m) else {
            continue;
        };
        let mut row = format!("{m:12} ");
        for w in who {
            let (mut won, mut lost_hp, mut time) = (0, 0.0, 0.0);
            let mut g = Game::new(640);
            for r in 0..rounds {
                g.create("Duel", false, 0, w, [0, 0, 0]);
                // a bare field in the north, at noon
                let (cx, cy) = (120, 100);
                for y in cy - 12..=cy + 12 {
                    for x in cx - 12..=cx + 12 {
                        g.map.t[idx(x, y)] = T_GRASS;
                        g.map.o[idx(x, y)] = O_NONE;
                        g.map.lv[idx(x, y)] = 0;
                    }
                }
                g.ents.truncate(1);
                g.spawners.clear();
                g.time = brodilka::sim::DAY * (0.3 + r as f32 * 0.001);
                (g.ents[0].x, g.ents[0].y) = (cx as f32, cy as f32);
                g.ents[0].path.clear();
                g.console(&format!("spawn {m}"));
                let Some(i) = g
                    .ents
                    .iter()
                    .position(|e| matches!(e.k, EK::Mon(k) if k == mon))
                else {
                    row += "  (none)";
                    break;
                };
                (g.ents[i].x, g.ents[i].y) = (cx as f32 + 5.0, cy as f32);
                let id = g.ents[i].id;
                g.enter_war();
                g.ents[0].combat.target = id;
                g.pl.chase = true;
                let had = g.ents[0].mhp;
                let mut t = 0.0;
                while t < 90.0 {
                    g.update(DT);
                    t += DT;
                    if g.pl.ghost {
                        break;
                    }
                    if g.ents[0].hp * 2 < had && t % 4.0 < DT && g.pl.count(item_idx("bandage")) > 0
                    {
                        g.bandage();
                    }
                    if g.find(id).is_none_or(|i| g.ents[i].dead) {
                        won += 1;
                        lost_hp += (had - g.ents[0].hp) as f32 / had as f32;
                        break;
                    }
                    g.ents[0].combat.target = id;
                    g.pl.chase = true;
                }
                time += t;
            }
            row += &format!(
                "{:6}% -{:2.0}% {:3.0}s ",
                won * 100 / rounds,
                100.0 * lost_hp / won.max(1) as f32,
                time / rounds as f32
            );
        }
        println!("{row}");
    }
}
