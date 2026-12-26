//! **The stone at Hargath**, and what is learned under it.
//!
//! Old Durn minds it (`world/march.rs`). Anyone may try to lift it: how high
//! it goes is the strength one has, and what one has learned by trying. To
//! the shin, to the belt; and once it has been over one's head the hill
//! people have something to show one, which is the **fury**: for ten seconds
//! one's arms go half as fast again, and what they hit is hit harder. One
//! also stops looking after oneself. Then one is tired, and must do without
//! for three quarters of a minute.
//!
//! Whoever begins as a barbarian has it from home. It is a button when at
//! war, and the V key.
use super::*;
use crate::sim::Sim;
use crate::world::march::STONE_POST;

/// how long the fury lasts, and how long one is without it after
pub const LASTS: f32 = 10.0;
pub const TIRED: f32 = 45.0;
/// how long the stone is up
pub const HOLD: f32 = 2.8;
/// what is needed to get it over one's head, and what each try is worth
const NEED: i32 = 62;
const KNACK: i32 = 6;
const C_FURY: u32 = 0xff7848ff;

#[derive(Default)]
pub struct Fury {
    pub known: bool,
    pub tries: u32,
    /// the day on which it was last lifted
    pub lifted: i64,
    /// until one has one's breath again
    pub puffed: f32,
    /// the stone is up, for so long yet
    pub aloft: f32,
    pub on: f32,
    pub tired: f32,
}

impl Game {
    pub fn stone_asks(&self, i: usize) -> Vec<(String, String)> {
        let e = &self.ents[i];
        if !matches!(e.k, EK::Npc(V_RAJA)) || e.home != STONE_POST || self.pl.ghost {
            return vec![];
        }
        let ask = |l: &str, c: &str| (l.to_string(), format!("stone:{c}:{}", e.id));
        let mut v = vec![];
        if !self.fury.known {
            v.push(ask("I will lift the stone", "lift"));
        } else if self.fury.lifted != Sim::day(self.time) {
            v.push(ask("I will lift it again, for them to see", "lift"));
        }
        v.push(ask("What is it for?", "why"));
        v
    }
    pub(crate) fn stone_cmd(&mut self, what: &str, id: u32) {
        let Some(i) = self.find(id) else { return };
        let cmd = format!("stone:{what}:{id}");
        if !self.stone_asks(i).iter().any(|a| a.1 == cmd)
            || self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 5.0
        {
            return;
        }
        self.win = Win::None;
        self.touch_ui();
        let line = if what == "why" {
            "It is for lifting. When thou hast had it over thy head, we show thee the fury. Before that thou wouldst only hurt thyself. It is strength, mostly. The rest is trying again."
        } else if self.fury.puffed > 0.0 {
            "Get thy breath first. It is not going anywhere. That is rather the point of it."
        } else {
            self.lift_stone()
        };
        self.ents[i].talk(line, 0xe8d8b8ff);
    }
    fn lift_stone(&mut self) -> &'static str {
        self.cancel_activity();
        let own = self.pl.str_ + KNACK * self.fury.tries as i32;
        let got = own + self.rng.range(0, 16);
        self.fury.tries += 1;
        self.fury.puffed = 12.0;
        if !self.fury.known && got < NEED {
            self.ents[0].talk("Hnnnngh...", 0xffffffff);
            self.sfx_me(sfx::S_THUD);
            let (note, line) = match NEED - got {
                25.. => (
                    "The stone does not know that you are there. But you have found where to put your hands.",
                    "Everybody does that, the first time. It is good for the back. No, it is not.",
                ),
                11.. => (
                    "It comes up as far as your shins, looks about, and goes down again.",
                    "Shins! My sister never got it past the shins, and she was married to a bear.",
                ),
                _ => (
                    "To the belt! And there it stays, and then it does not.",
                    "The BELT. Did you see that? Again. Get thy breath, and again.",
                ),
            };
            self.msg(note, C_LORE);
            return line;
        }
        self.fury.aloft = HOLD;
        self.sfx_me(sfx::S_GAIN);
        self.ents[0].talk("RAAAAAH!", C_FURY);
        let first = !self.fury.known;
        self.fury.known = true;
        self.fury.lifted = Sim::day(self.time);
        self.pl.fame = (self.pl.fame + if first { 150 } else { 15 }).min(15000);
        // whoever is about has seen it
        for k in 1..self.ents.len() {
            let e = &mut self.ents[k];
            if matches!(e.k, EK::Npc(V_FOLK)) && e.fl == 0 && e.dist(48.0, 1718.0) < 9.0 {
                let s = ["Hai!", "HAI!", "Up it goes!", "Mind thy FOOT!"][k % 4];
                e.talk(s, 0xffffffff);
            }
        }
        self.hud_ver += 1;
        if first {
            self.msg("The stone is over your head. Hargath is shouting. That night they show you the FURY.", C_GOOD);
            self.msg(
                "In a fight, press FURY (or the V key): ten seconds of it, and then you are tired.",
                C_LORE,
            );
            "Put it down! Put it DOWN! ... Well. Come here, then, and I shall show thee what it is for."
        } else {
            self.msg("Up it goes, and there is some shouting.", C_GOOD);
            "Showing off, now. Good. That is what it is for in the afternoons."
        }
    }

    /// The button: 0 none, 1 there for the asking, 2 under way, 3 tired.
    pub fn fury_state(&self) -> u8 {
        match () {
            _ if !self.fury.known || self.pl.ghost => 0,
            _ if self.fury.on > 0.0 => 2,
            _ if self.fury.tired > 0.0 => 3,
            _ => 1,
        }
    }
    pub(crate) fn fury_cmd(&mut self) {
        match self.fury_state() {
            0 => self.msg(
                "Thou knowest no fury. They teach it at Hargath, in the Bonemarch, under a stone.",
                C_SYS,
            ),
            1 => {
                self.fury.on = LASTS;
                self.ents[0].talk("RAAAAAH!", C_FURY);
                self.sfx_me(sfx::S_ROAR);
                self.shake = self.shake.max(0.5);
                self.msg("The FURY is on you.", C_GOOD);
            }
            2 => {}
            _ => {
                let n = self.fury.tired.ceil();
                self.msg(
                    &format!("There is none left in you yet. ({n} seconds)"),
                    C_WARN,
                );
            }
        }
        self.hud_ver += 1;
    }
    /// How much faster one strikes, how much harder, and how much more one
    /// takes.
    pub(super) fn furious(&self) -> bool {
        self.fury.on > 0.0
    }
    pub(super) fn fury_tick(&mut self, dt: f32) {
        let f = &mut self.fury;
        if !f.known && f.puffed <= 0.0 {
            return;
        }
        f.puffed = (f.puffed - dt).max(0.0);
        if f.aloft > 0.0 {
            f.aloft -= dt;
            let down = f.aloft <= 0.0;
            self.ents[0].path.clear();
            if down {
                self.shake = 1.0;
                self.sfx_me(sfx::S_THUD);
            }
            return;
        }
        if f.on > 0.0 {
            f.on -= dt;
            if f.on <= 0.0 {
                f.tired = TIRED;
                self.hud_ver += 1;
                self.msg(
                    "It goes out of you, and your arms are your own again.",
                    C_SYS,
                );
            }
        } else if f.tired > 0.0 {
            f.tired -= dt;
            if f.tired <= 0.0 {
                self.hud_ver += 1;
                self.msg(
                    "You have your breath back. The fury is there again.",
                    C_GOOD,
                );
            }
        }
    }
    pub fn fury_line(&self) -> String {
        let f = &self.fury;
        format!("{} {} {}", f.known as u8, f.tries, f.lifted)
    }
    pub fn fury_from(s: &str) -> Fury {
        let mut n = s.split(' ').map(|v| v.parse::<i64>().unwrap_or(0));
        let mut n = || n.next().unwrap_or(0);
        Fury {
            known: n() == 1,
            tries: n().max(0) as u32,
            lifted: n(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_the_stone(tmpl: &str) -> (Game, u32) {
        let mut g = Game::new(42);
        g.create("Rowan", true, 0, tmpl, [0, 0, 0]);
        g.dev_tp(STONE_POST.0, STONE_POST.1 + 1);
        g.update(0.05);
        let id = (g.ents.iter())
            .find(|e| e.home == STONE_POST && matches!(e.k, EK::Npc(V_RAJA)))
            .expect("Old Durn")
            .id;
        (g, id)
    }

    #[test]
    fn anyone_who_goes_on_trying_lifts_it() {
        for tmpl in ["mage", "warrior"] {
            let (mut g, id) = at_the_stone(tmpl);
            let mut n = 0;
            while !g.fury.known {
                g.fury.puffed = 0.0;
                g.stone_cmd("lift", id);
                n += 1;
                assert!(n < 9, "{tmpl}: {n} times");
            }
            assert!(g.fury.aloft > 0.0 && g.fury_state() == 1);
            assert!(Game::fury_from(&g.fury_line()).known);
        }
    }

    #[test]
    fn the_fury_comes_and_goes_and_leaves_one_tired() {
        let (mut g, _) = at_the_stone("barbarian");
        assert_eq!(g.fury_state(), 1);
        g.fury_cmd();
        assert_eq!(g.fury_state(), 2);
        for _ in 0..(LASTS / 0.05) as usize + 4 {
            g.update(0.05);
        }
        assert_eq!(g.fury_state(), 3);
        g.fury_cmd();
        assert_eq!(g.fury_state(), 3);
        for _ in 0..(TIRED / 0.05) as usize + 4 {
            g.update(0.05);
        }
        assert_eq!(g.fury_state(), 1);
    }
}
