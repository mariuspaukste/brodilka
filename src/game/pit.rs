//! **The Bowl**, at Zhurr (`world/march.rs`): a ring of stakes with sand in
//! it, where Orla One-Ear puts people in with other people, or with a bear.
//!
//! It is twenty gold to go in. There are seven fights, each worse than the
//! last and worth more, and whoever has come out of all seven is champion of
//! the Bowl, and may go in again as one. Nobody is killed: whoever goes
//! down is dragged out by the heels, and pays for it with the stake.
//! Whoever walks out of the gate has lost too. The guards keep out of it.
//!
//! How far one has come is saved; the fight under way is not.
use super::*;
use crate::world::march::{BOWL, BOWL_GATE, PIT_POST};

pub const STAKE: i64 = 20;
const C_BOWL: u32 = 0xffd0a0ff;
/// how long one who is beaten lies there before he is seen to
const LIES: f32 = 2.6;

/// Who one is put in with, for how much, and what is called out.
struct Rung {
    foes: &'static [(&'static str, &'static str)],
    purse: i64,
    cry: &'static str,
}
const LADDER: [Rung; 7] = [
    Rung {
        foes: &[("brigand", "Pell the Unlucky")],
        purse: 45,
        cry:
            "In the sand: PELL! He has lost forty times, and he is still here! Somebody has to be!",
    },
    Rung {
        foes: &[("bonehound", "a bone hound"), ("bonehound", "a bone hound")],
        purse: 75,
        cry: "From under the Ribs: two hounds! There is no meat on them, so they would like some!",
    },
    Rung {
        foes: &[("barbarian", "Hroc of the Boar")],
        purse: 115,
        cry: "Down from the hills: HROC! He came to burn the city, and stayed for the melons!",
    },
    Rung {
        foes: &[("marchbear", "Auntie")],
        purse: 155,
        cry: "You know her! You love her! She has eaten three hats this week! AUNTIE!",
    },
    Rung {
        foes: &[
            ("claysoldier", "a man of clay"),
            ("claysoldier", "a man of clay"),
        ],
        purse: 200,
        cry: "Sent up by the Potter, and not a word out of either: the men of CLAY!",
    },
    Rung {
        foes: &[("orclord", "Ug the Reasonable")],
        purse: 255,
        cry: "He would rather talk about it! He never does! UG... the REASONABLE!",
    },
    Rung {
        foes: &[("pitchampion", "Grona Ironjaw")],
        purse: 420,
        cry: "Stand up for her. STAND UP. The champion of the Bowl: GRONA! IRONJAW!",
    },
];
/// what a champion has for going in again
const AGAIN: i64 = 130;
const SHOUTS: [&str; 10] = [
    "HIT IT!",
    "Not with the FACE!",
    "My GRANDMOTHER fights better!",
    "Behind thee!",
    "Up! Get UP!",
    "Ohhh!",
    "I have money on this!",
    "The OTHER left!",
    "Sit DOWN, I cannot see!",
    "Red! Red! Red!",
];

#[derive(Clone, Debug)]
pub struct Bout {
    pub rung: usize,
    pub foes: Vec<u32>,
    champion: bool,
    shout: f32,
}
#[derive(Default)]
pub struct Pit {
    /// how many of the seven one has come out of
    pub rung: usize,
    pub wins: u32,
    pub bout: Option<Bout>,
    /// who is lying in the sand, and for how long yet
    out: Vec<(u32, f32)>,
}

impl Game {
    pub fn pit_asks(&self, i: usize) -> Vec<(String, String)> {
        let e = &self.ents[i];
        if !matches!(e.k, EK::Npc(V_RAJA)) || e.home != PIT_POST || self.pl.ghost {
            return vec![];
        }
        let ask = |l: String, c: &str| (l, format!("pit:{c}:{}", e.id));
        if self.pit.bout.is_some() {
            return vec![];
        }
        let mut v = vec![match LADDER.get(self.pit.rung) {
            Some(r) => {
                let who = match r.foes[0].0 {
                    "bonehound" => "two bone hounds",
                    "claysoldier" => "two men of clay",
                    "marchbear" => "Auntie, a bear",
                    _ => r.foes[0].1,
                };
                ask(format!("Fight {who}: pay {STAKE}, win {}", r.purse), "in")
            }
            None => ask(format!("Fight again: pay {STAKE}, win {AGAIN}"), "in"),
        }];
        v.push(ask("What are the rules?".into(), "rules"));
        v
    }
    pub(crate) fn pit_cmd(&mut self, what: &str, id: u32) {
        let Some(i) = self.find(id) else { return };
        let cmd = format!("pit:{what}:{id}");
        if !self.pit_asks(i).iter().any(|a| a.1 == cmd)
            || self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 5.0
        {
            return;
        }
        self.win = Win::None;
        self.touch_ui();
        let line = if what == "rules" {
            "Go in on thy feet. Stay in the ring; the gate is for losers. Seven fights, one after another. Win, and thy stake comes back with thee. Nobody is killed, it is bad for trade. That is all of them.".to_string()
        } else if self.pl.riding || self.pl.driving.is_some() {
            "On thine own feet. I shall look after the horse.".to_string()
        } else if self.pl.gold < STAKE {
            format!("{STAKE} gold. Come back when thou hast it, or go and rob somebody. Not here.")
        } else {
            self.pl.gold -= STAKE;
            self.bout_begins();
            let r = &self.pit.bout.as_ref().map_or(0, |b| b.rung);
            LADDER[*r].cry.to_string()
        };
        if let Some(i) = self.find(id) {
            self.ents[i].talk(&line, C_BOWL);
        }
    }

    pub(super) fn bout_begins(&mut self) {
        let champion = self.pit.rung >= LADDER.len();
        let rung = if champion {
            self.rng.range(3, LADDER.len() as i32 - 1) as usize
        } else {
            self.pit.rung
        };
        self.cancel_activity();
        {
            let p = &mut self.ents[0];
            (p.x, p.y) = (BOWL.0 as f32, (BOWL.1 + 3) as f32);
            p.path.clear();
            p.combat.target = 0;
        }
        self.snap_camera();
        self.pl.war = true;
        let n = LADDER[rung].foes.len() as i32;
        let pid = self.ents[0].id;
        let mut foes = vec![];
        for (k, (kind, name)) in LADDER[rung].foes.iter().enumerate() {
            let id = self.nid();
            let (x, y) = (BOWL.0 - (n - 1) + 2 * k as i32, BOWL.1 - 3);
            let m = mon_idx(kind);
            let mut e = Ent::new(id, EK::Mon(m), name.to_string(), x, y, MONS[m].hp);
            // (the guards leave these be)
            e.spawner = script::QUEST_FOE;
            e.look = self.rng.next_u32();
            e.combat.target = pid;
            e.combat.provoked = true;
            e.combat.swing = 1.6;
            self.ents.push(e);
            foes.push(id);
        }
        // (one goes in to fight: at the first of them)
        self.ents[0].combat.target = foes[0];
        self.pl.chase = true;
        self.pit.bout = Some(Bout {
            rung,
            foes,
            champion,
            shout: 1.5,
        });
        self.sfx_me(sfx::S_DRUM);
        self.msg(
            "You go in, and the gate is shut behind you. The sand has been raked.",
            C_LORE,
        );
        self.hud_ver += 1;
    }
    fn bout_ends(&mut self) -> Option<Bout> {
        let b = self.pit.bout.take()?;
        self.despawn(&b.foes);
        self.ents[0].combat.target = 0;
        Some(b)
    }

    /// Somebody is struck down who is not to be killed. True if so.
    pub(super) fn pit_yields(&mut self, i: usize) -> bool {
        let id = self.ents[i].id;
        let Some(b) = self.pit.bout.as_mut().filter(|b| b.foes.contains(&id)) else {
            return false;
        };
        b.foes.retain(|&f| f != id);
        self.pit.out.push((id, LIES));
        let e = &mut self.ents[i];
        e.hp = 1;
        (e.down_t, e.down_total) = (LIES + 1.0, LIES + 1.0);
        e.combat.target = 0;
        e.combat.provoked = false;
        e.path.clear();
        if self.ents[0].combat.target == id {
            let next = self.pit.bout.as_ref().and_then(|b| b.foes.first());
            self.ents[0].combat.target = next.copied().unwrap_or(0);
        }
        self.sfx_at(sfx::S_THUD, i);
        true
    }
    /// One of those in the ring, on their feet or not.
    pub(super) fn in_bout(&self, id: u32) -> bool {
        (self.pit.bout.as_ref()).is_some_and(|b| b.foes.contains(&id))
            || self.pit.out.iter().any(|o| o.0 == id)
    }
    /// One who lies in the sand is not struck again.
    pub(super) fn pit_down(&self, i: usize) -> bool {
        !self.pit.out.is_empty() && self.pit.out.iter().any(|o| o.0 == self.ents[i].id)
    }
    /// The player goes down in the ring: out by the heels, and alive.
    pub(super) fn dragged_out(&mut self) -> bool {
        if self.bout_ends().is_none() {
            return false;
        }
        self.pl.war = false;
        let p = &mut self.ents[0];
        p.hp = (p.mhp / 4).max(1);
        p.combat.poison = 0;
        p.path.clear();
        (p.x, p.y) = (BOWL_GATE.0 as f32, (BOWL_GATE.1 + 2) as f32);
        self.snap_camera();
        self.knock_down(0, 2.4);
        self.sfx_me(sfx::S_THUD);
        self.msg(
            "You wake up outside, on your back, with sand in your ears. You have been dragged out by the heels. The stake is gone.",
            C_WARN,
        );
        self.orla("Next! ... And somebody give this one some water.");
        self.hud_ver += 1;
        self.touch_ui();
        true
    }
    fn orla(&mut self, s: &str) {
        let at = (self.ents.iter())
            .position(|e| matches!(e.k, EK::Npc(V_RAJA)) && e.home == PIT_POST && !e.dead);
        if let Some(i) = at {
            self.ents[i].talk(s, C_BOWL);
        }
    }

    pub(super) fn pit_tick(&mut self, dt: f32) {
        if !self.pit.out.is_empty() {
            for o in &mut self.pit.out {
                o.1 -= dt;
            }
            let gone: Vec<u32> = (self.pit.out.iter())
                .filter(|o| o.1 <= 0.0)
                .map(|o| o.0)
                .collect();
            self.pit.out.retain(|o| o.1 > 0.0);
            self.despawn(&gone);
        }
        let Some(b) = &mut self.pit.bout else { return };
        b.shout -= dt;
        let shout = b.shout <= 0.0;
        if shout {
            b.shout = 1.6 + self.rng.f() * 2.2;
        }
        let ids = b.foes.clone();
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let far = (px - BOWL.0 as f32).hypot(py - BOWL.1 as f32);
        if self.pl.ghost || far > crate::world::march::BOWL_R as f32 + 1.6 {
            self.bout_ends();
            self.pl.war = false;
            self.msg(
                "You are out of the ring, and that is the fight. The stake stays with Orla.",
                C_WARN,
            );
            self.crowd("BOOO!");
            self.touch_ui();
            return;
        }
        if shout {
            let s = *self.rng.pick(&SHOUTS);
            self.crowd(s);
        }
        let left: Vec<u32> = (ids.into_iter())
            .filter(|&f| self.alive(f).is_some())
            .collect();
        if !left.is_empty() {
            if let Some(b) = &mut self.pit.bout {
                b.foes = left;
            }
            return;
        }
        // and that is the last of them
        let Some(b) = self.pit.bout.take() else {
            return;
        };
        self.pl.war = false;
        self.pit.wins += 1;
        let r = &LADDER[b.rung];
        let pay = if b.champion { AGAIN } else { r.purse };
        self.pl.gold += pay + STAKE;
        let fame = if b.champion {
            40
        } else {
            50 + 40 * b.rung as i32
        };
        self.pl.fame = (self.pl.fame + fame).min(15000);
        self.sfx_me(sfx::S_COIN);
        self.msg(
            &format!("The fight is yours. Orla counts out {pay} gold, and your stake."),
            C_GOLD,
        );
        self.crowd("YEEEES!");
        if !b.champion {
            self.pit.rung = b.rung + 1;
            if self.pit.rung == LADDER.len() {
                self.sfx_me(sfx::S_GAIN);
                self.ents[0].talk("*holds up both arms*", C_BOWL);
                self.msg("You are CHAMPION OF THE BOWL.", C_GOOD);
                self.orla("In twenty years I have said this twice. Thou art the champion of my Bowl. The gate is behind thee; go out by it slowly.");
            } else {
                self.orla("Ha! Come and see me when thou canst lift thine arm.");
            }
        }
        self.hud_ver += 1;
        self.touch_ui();
    }
    /// Somebody at the ringside.
    fn crowd(&mut self, s: &str) {
        let near: Vec<usize> = (1..self.ents.len())
            .filter(|&i| {
                let e = &self.ents[i];
                matches!(e.k, EK::Npc(V_FOLK | V_GUARD | V_RAJA))
                    && !e.dead
                    && e.fl == 0
                    && e.dist(BOWL.0 as f32, BOWL.1 as f32) < 14.0
            })
            .collect();
        if !near.is_empty() {
            let i = *self.rng.pick(&near);
            self.ents[i].talk(s, 0xffffffff);
        }
    }

    pub fn pit_line(&self) -> String {
        format!("{} {}", self.pit.rung, self.pit.wins)
    }
    pub fn pit_from(s: &str) -> Pit {
        let mut n = s.split(' ').map(|v| v.parse::<usize>().unwrap_or(0));
        Pit {
            rung: n.next().unwrap_or(0).min(LADDER.len()),
            wins: n.next().unwrap_or(0) as u32,
            ..Default::default()
        }
    }
    /// `bowl [1-8]`: into the ring, at once.
    pub(super) fn pit_console(&mut self, a: &[&str]) -> String {
        if let Some(n) = a.first().and_then(|n| n.parse::<usize>().ok()) {
            self.pit.rung = n.clamp(1, LADDER.len() + 1) - 1;
        }
        self.bout_ends();
        self.bout_begins();
        let b = self.pit.bout.as_ref().map_or(0, |b| b.rung);
        format!("into the ring: {}", LADDER[b].foes[0].1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Rowan", false, 0, "warrior", [0, 0, 0]);
        g.dev_tp(PIT_POST.0, PIT_POST.1 + 1);
        g.update(0.05);
        g
    }
    fn orla(g: &Game) -> usize {
        (g.ents.iter())
            .position(|e| e.home == PIT_POST && matches!(e.k, EK::Npc(V_RAJA)))
            .expect("Orla")
    }

    #[test]
    fn she_takes_twenty_gold_and_one_comes_out_with_more() {
        let mut g = game();
        let i = orla(&g);
        assert!(g.ents[i].name.starts_with("Orla"), "{}", g.ents[i].name);
        let (id, had) = (g.ents[i].id, g.pl.gold);
        for r in &LADDER {
            assert!(r.foes.iter().all(|f| MONS.iter().any(|m| m.id == f.0)));
        }
        g.pit_cmd("in", id);
        assert_eq!(g.pl.gold, had - STAKE);
        assert!(g.map.in_bowl(g.ents[0].tile().0, g.ents[0].tile().1));
        let foe = g.pit.bout.as_ref().unwrap().foes[0];
        // the guards stay out of it
        for _ in 0..60 {
            g.ents[0].hp = g.ents[0].mhp;
            g.update(0.05);
        }
        let f = g.find(foe).expect("a guard has seen to him");
        g.damage(f, 9999, true);
        let there =
            (g.corpses.iter()).any(|c| c.x.abs_diff(BOWL.0) < 9 && c.y.abs_diff(BOWL.1) < 9);
        assert!(!g.ents[f].dead && !there);
        for _ in 0..80 {
            g.update(0.05);
        }
        assert!(g.find(foe).is_none() && g.pit.bout.is_none());
        assert!(g.pl.gold >= had + LADDER[0].purse, "{}", g.pl.gold);
        assert_eq!(Game::pit_from(&g.pit_line()).rung, 1);
    }

    #[test]
    fn nobody_is_killed_in_the_bowl() {
        let mut g = game();
        g.pit.rung = 6;
        g.bout_begins();
        g.damage_player_for_test(9999);
        assert!(!g.pl.ghost && g.ents[0].hp > 0);
        assert!(g.pit.bout.is_none() && g.pit.rung == 6);
        let t = g.ents[0].tile();
        assert!(!g.map.in_bowl(t.0, t.1) && g.map.passable(t.0, t.1));
        // and one who walks off has lost
        g.bout_begins();
        g.dev_tp(176, 1745);
        g.update(0.05);
        assert!(g.pit.bout.is_none());
    }

    #[test]
    fn the_seventh_makes_a_champion() {
        let mut g = game();
        for n in 1..=8 {
            g.bout_begins();
            for f in g.pit.bout.as_ref().unwrap().foes.clone() {
                let i = g.find(f).unwrap();
                g.damage(i, 9999, true);
            }
            g.update(0.05);
            assert!(g.pit.bout.is_none());
            assert_eq!((g.pit.wins, g.pit.rung), (n, n.min(7) as usize));
        }
    }
}
