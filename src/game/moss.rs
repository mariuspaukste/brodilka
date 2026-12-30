//! **Bellwether Moss**, who is only passing through. Some mornings she is in
//! Hollowbrook, by the water, with a kettle, and a heron called Mister
//! Pennyfeather; and by night she is not, and nobody has seen her go.
//!
//! She is a wizard, though she would say that she is a gardener. There is tea.
//! She knows what the Emperor and the Empress will do next (`powers.rs`),
//! because it is written on the inside of the lid; she has a riddle; and she
//! can do one thing with leaves. If the halflings have been counted, she has
//! a word with the tallyman, and then he goes home to his mother.
use super::*;
use crate::economy::VILLAGE;
use crate::powers::{COUNTED, NOBODY};
use crate::sim::Sim;

/// one morning in so many
const DAYS: f32 = 0.38;
type Riddle = (&'static str, [&'static str; 3], usize);
const RIDDLES: [Riddle; 5] = [
    ("\"What has a bed and does not sleep in it, and a mouth, and has never said a word to me?\"", ["A lazy man", "A river", "A grave"], 1),
    ("\"The more of them thou takest, the more thou leavest behind.\"", ["Footsteps", "Biscuits", "Friends"], 0),
    ("\"It is thine. Everybody else uses it more.\"", ["Thy purse", "Thy time", "Thy name"], 2),
    ("\"I break if thou sayest what I am.\"", ["Silence", "An egg", "A promise"], 0),
    ("\"It goes up the hill and down the hill, and has not moved since I was a girl.\"", ["A goat", "The road", "The wind"], 1),
];

#[derive(Default)]
pub struct Moss {
    pub ents: Vec<u32>,
    /// the last days on which there was tea, a riddle and a wonder
    tea: i64,
    riddle: i64,
    leaves: i64,
    /// from the console: here today, whatever the day
    pub here: i64,
    asked: bool,
    say: Option<String>,
    look_t: f32,
    /// the good of the tea, for so many seconds yet
    pub warm: f32,
}

impl Game {
    pub fn moss_day(&self, day: i64) -> bool {
        day == self.moss.here - 1
            || crate::world::hash(day as i32, 0x3055, self.seed ^ 0x4242) < DAYS
    }
    pub fn is_moss(&self, id: u32) -> bool {
        self.moss.ents.first() == Some(&id)
    }
    pub(super) fn moss_prop(&self, id: u32) -> Option<usize> {
        (self.moss.ents.get(1) == Some(&id))
            .then_some(5 << 8 | (crate::bake::P_ISLE + crate::world::isles::I_HERON - 256))
    }
    pub(super) fn moss_tick(&mut self, dt: f32) {
        if self.moss.warm > 0.0 {
            self.moss.warm -= dt;
            let p = &mut self.ents[0];
            if (self.moss.warm / 2.0).floor() != ((self.moss.warm + dt) / 2.0).floor()
                && p.hp > 0
                && p.hp < p.mhp
            {
                p.hp += 1;
                self.hud_ver += 1;
            }
        }
        self.moss.look_t -= dt;
        if self.moss.look_t > 0.0 {
            return;
        }
        self.moss.look_t = 1.0;
        let (x0, y0, x1, y1) = self.map.village;
        let (mx, my) = ((x0 + x1) / 2, (y0 + y1) / 2);
        let near = self.ents[0].dist(mx as f32, my as f32) < 30.0;
        let day = Sim::day(self.time);
        let on = near && !self.is_night() && self.moss_day(day);
        let out = !self.moss.ents.is_empty();
        // (a money-changer has put his table on the heron: they move along)
        let trade = |g: &Game, x: i32, y: i32| {
            let near = |e: &Ent| g.in_street(e.id) && e.dist(x as f32, y as f32) < 4.0;
            g.ents.iter().any(near)
        };
        let moved = on && out && {
            let at = self.find(self.moss.ents[0]).map(|i| self.ents[i].tile());
            at.is_some_and(|(x, y)| trade(self, x, y))
        };
        if moved {
            let ids = std::mem::take(&mut self.moss.ents);
            self.despawn(&ids);
        } else if on == out {
            return;
        }
        if out && !moved {
            let ids = std::mem::take(&mut self.moss.ents);
            self.despawn(&ids);
            self.moss.say = None;
            if near {
                self.msg(
                    "Where the old woman was, there is a ring in the grass, and it is still warm.",
                    C_LORE,
                );
            }
            return;
        }
        // by the water, if there is any; with room for a heron
        let wet = |g: &Game, x: i32, y: i32| {
            (-2..=2).any(|a| (-2..=2).any(|b| g.map.tile(x + a, y + b) == crate::world::T_WATER))
        };
        let free = |g: &Game, x: i32, y: i32| {
            g.map.passable(x, y)
                && g.map.obj(x, y) == crate::world::O_NONE
                && g.map.tile(x, y) != crate::world::T_WATER
                && g.map.building_at(x, y).is_none()
                && !g.occupied(x, y, usize::MAX)
                && g.map.reach[crate::world::idx(x, y)]
        };
        let mut best: Option<(i32, (i32, i32))> = None;
        for y in y0..y1 {
            for x in x0..x1 {
                if free(self, x, y) && free(self, x + 1, y) && !trade(self, x, y) {
                    let d = (x - mx).abs() + (y - my).abs() + if wet(self, x, y) { 0 } else { 30 };
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, (x, y)));
                    }
                }
            }
        }
        let Some((_, (x, y))) = best else { return };
        for (k, nm) in ["Bellwether Moss", "Mister Pennyfeather"]
            .into_iter()
            .enumerate()
        {
            let id = self.nid();
            let mut e = Ent::new(id, EK::Npc(V_FOLK), nm.into(), x + k as i32, y, 99);
            e.dir8 = 3;
            e.anim.vdir = 3;
            self.ents.push(e);
            self.moss.ents.push(id);
        }
        if moved {
            return;
        }
        self.msg("There is a stranger in Hollowbrook, boiling a kettle by herself; or not quite by herself: there is a heron.", C_LORE);
        if self.sim.powers.sway[VILLAGE] == COUNTED {
            self.sim.powers.sway[VILLAGE] = NOBODY;
            self.news("The tallyman of Hollowbrook had tea with an old woman this morning. He has given back his pen, and gone home to his mother.".into(), C_GOOD);
        }
    }

    pub fn moss_talk(&self, i: usize) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let id = self.ents[i].id;
        if self.moss.ents.get(1) == Some(&id) {
            return Some((
                vec![
                    "He looks at you with one eye; and then, to be fair to you, with the other."
                        .into(),
                ],
                vec![],
            ));
        }
        if !self.is_moss(id) {
            return None;
        }
        let day = Sim::day(self.time) + 1;
        let ask = |l: &str, c: &str| (l.to_string(), format!("moss:{c}:{id}"));
        let lines = vec![self.moss.say.clone().unwrap_or_else(|| "\"There thou art. I had begun to put the sugar away. Sit, sit; not there, that is Mister Pennyfeather's. Bellwether Moss. I am only passing through; I have been passing through here since before the hill.\"".into())];
        if self.moss.asked {
            let r = &RIDDLES[self.riddle_of()];
            let asks = (0..3).map(|k| ask(r.1[k], &format!("say{k}"))).collect();
            return Some((lines, asks));
        }
        let mut asks = vec![];
        if self.moss.tea != day {
            asks.push(ask("Is there tea?", "tea"));
        }
        asks.push(ask("What will the two thrones do next?", "war"));
        if self.moss.riddle != day {
            asks.push(ask("Ask me a riddle", "riddle"));
        }
        if self.moss.leaves != day {
            asks.push(ask("Do something with leaves", "leaves"));
        }
        asks.push(ask("Art thou a wizard?", "who"));
        Some((lines, asks))
    }
    fn riddle_of(&self) -> usize {
        (Sim::day(self.time).rem_euclid(RIDDLES.len() as i64)) as usize
    }
    pub(crate) fn moss_cmd(&mut self, what: &str, id: u32) {
        let Some(i) = self.find(id) else { return };
        let cmd = format!("moss:{what}:{id}");
        let may = self
            .moss_talk(i)
            .is_some_and(|t| t.1.iter().any(|a| a.1 == cmd));
        if !may || self.pl.ghost || self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 6.0 {
            return;
        }
        let day = Sim::day(self.time) + 1;
        let s: String = match what {
            "tea" => {
                self.moss.tea = day;
                self.moss.warm = 240.0;
                let p = &mut self.ents[0];
                (p.hp, p.mana) = (p.mhp, p.mmana);
                self.hud_ver += 1;
                self.msg("It tastes of a kitchen that you had forgotten. You are quite well; and you will go on being well for a while.", C_GOOD);
                "\"Drink it while it is hot. One should do most things while they are hot. Not all. I shall not say which.\"".into()
            }
            "war" => {
                let f = self.sim.powers.foresee(&self.sim.economy);
                self.sim.powers.swear(&self.sim.economy);
                format!("She lifts the lid of the kettle, and reads what is written on the inside of it. \"{}. Hm. It is badly spelt. Thou couldst do something about that, if thou wert quick. Or thou couldst have a biscuit. The world is held up by people who did the one after the other.\"", f.replace('"', "'").trim_end_matches('.'))
            }
            "riddle" => {
                self.moss.asked = true;
                RIDDLES[self.riddle_of()].0.into()
            }
            "leaves" => {
                self.moss.leaves = day;
                self.spell_fx(FX_PETALS, i, i, 0, true);
                self.spell_fx(FX_PETALS, 0, 0, 0, true);
                self.sfx_me(sfx::S_GAIN);
                "She takes a handful of dead leaves out of a pocket, and breathes on them, and they get up, all of them, and remember being butterflies. \"They never were,\" she says. \"But it is no use telling them.\"".into()
            }
            "who" => "\"I am a gardener. It is only that I do not always start with seeds. I knew them both, thou knowest: her when she fell out of a mango tree, and him when he still laughed. He had a NICE laugh. He wrote down how often.\"".into(),
            _ => {
                let k = what.trim_start_matches("say").parse().unwrap_or(9);
                self.moss.asked = false;
                self.moss.riddle = day;
                if k == RIDDLES[self.riddle_of()].2 {
                    let id = *self.rng.pick(&["sapphire", "ruby", "moonpetal", "nightpotion"]);
                    let ix = try_item_idx(id).unwrap_or_else(|| item_idx("sapphire"));
                    let it = Item::new(ix, 1);
                    let what = it.label();
                    self.pl.add(it);
                    self.sfx_me(sfx::S_GAIN);
                    self.msg(&format!("She goes through eleven pockets, and gives you {what}."), C_GOLD);
                    "\"Yes! Oh, well done. Mister Pennyfeather said that thou wouldst not. He owes me a fish.\"".into()
                } else {
                    "\"No; but I like it better than the right one. I shall use it on somebody.\"".into()
                }
            }
        };
        self.moss.say = Some(s);
        self.touch_ui();
    }
    /// `moss`: she is in Hollowbrook today.
    pub(super) fn moss_console(&mut self) -> String {
        self.moss.here = Sim::day(self.time) + 1;
        if self.is_night() {
            return "! she only comes by day (time noon)".into();
        }
        let (x0, y0, x1, y1) = self.map.village;
        self.dev_tp((x0 + x1) / 2, (y0 + y1) / 2);
        self.moss.look_t = 0.0;
        self.moss_tick(0.1);
        if let Some(i) = self.moss.ents.first().and_then(|&id| self.find(id)) {
            let (x, y) = self.ents[i].tile();
            self.dev_tp(x, y + 2);
        }
        "she is by the water, with a kettle".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn she_comes_some_mornings_and_is_gone_by_night() {
        let mut g = Game::new(1997);
        g.create("Guest", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        let n = (0..200).filter(|&d| g.moss_day(d)).count();
        assert!((50..110).contains(&n), "{n}");
        g.time = crate::sim::DAY * 3.2;
        g.sim.powers.sway[VILLAGE] = COUNTED;
        assert!(g.moss_console().starts_with("she"));
        g.update(1.0 / 30.0);
        assert_eq!((g.moss.ents.len(), g.sim.powers.sway[VILLAGE]), (2, NOBODY));
        let id = g.moss.ents[0];
        assert!(
            g.moss_prop(g.moss.ents[1]).is_some()
                && g.look_for(g.find(id).unwrap()).unwrap().sash != 0
        );
        g.ents[0].hp = 5;
        for c in ["tea", "war", "leaves", "who", "riddle"] {
            let was = g.moss.say.clone();
            g.ui_cmd(&format!("moss:{c}:{id}"));
            assert_ne!(g.moss.say, was, "{c}");
        }
        assert_eq!(g.ents[0].hp, g.ents[0].mhp);
        let right = RIDDLES[g.riddle_of()].2;
        let had = g.pl.pack.iter().map(|i| i.qty).sum::<u32>();
        g.ui_cmd(&format!("moss:say{right}:{id}"));
        assert_eq!(g.pl.pack.iter().map(|i| i.qty).sum::<u32>(), had + 1);
        assert!(!g
            .moss_talk(g.find(id).unwrap())
            .unwrap()
            .1
            .iter()
            .any(|a| a.1.contains("tea") || a.1.contains("riddle")));
        g.time = crate::sim::DAY * 3.8;
        for _ in 0..40 {
            g.update(1.0 / 30.0);
        }
        assert!(g.moss.ents.is_empty());
    }
}
