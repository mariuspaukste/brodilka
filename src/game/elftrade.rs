//! What the elves will take instead of gold.
//!
//! They sell as anybody does (`economy.rs`), and are paid in gold like
//! anybody; but they do not think much of it. Whoever keeps the shop in
//! Starfall Vale, Amberwood or Swanhaven would sooner have
//!
//! - a **song**, once a day, if one has a lute or a drum and can play it;
//! - a **favour**: some small thing from far off that they have been talking
//!   about, another each day;
//! - or a **tale**: any quest one has seen the end of (`game/script.rs`), told
//!   once to the elves, who will all have heard it by morning.
//!
//! What they give comes off their own shelves, and what they are given goes
//! on them. It is kept with the player (`elves` in the save).
use super::*;
use crate::economy::{self, good_of, land_of, ELVES};
use crate::sim::Sim;

/// how many tales are offered at once
const OFFERED: usize = 4;

/// What they are curious about: the thing, how many, what they give for it
/// and how many, and why.
type Favour = (&'static str, u32, &'static str, u32, &'static str);
const FAVOURS: [Favour; 9] = [
    ("coconut", 1, "starglass", 1, "We have heard that there is a nut with milk in it. We have been discussing it since the spring."),
    ("gingerbread", 2, "moonpetal", 2, "Is it so, that there is a bread in the shape of a man; and that one begins with the head? We should like to see which end we begin with."),
    ("ale", 6, "moonpetal", 2, "Six of the brown ones, please, that the dwarves drink. It is for a wager. I am told that I shall be able to fly."),
    ("mooncake", 1, "moonpetal", 1, "Somebody in the east has made a cake of the moon. We are not angry. We only want to see if it is a good likeness."),
    ("amber", 2, "moonsilver", 1, "There is somebody in amber who is older than we are. We should like to apologise to it."),
    ("mask", 1, "starglass", 1, "There is to be a dance; and we all know one another's faces. It has been nine hundred years."),
    ("emberspice", 4, "starglass", 1, "I had a pinch of a red dust once, that made me see next Thursday. I left my hat there."),
    ("tea", 4, "starglass", 1, "Those little bricks, that one drinks. The last one we built with. It was a very small wall; but it was so refreshing in the rain."),
    ("salt", 5, "moonpetal", 2, "The sea is full of it, I know. But that is the sea's."),
];
/// What is said to a tale.
const HEARD: [&str; 6] = [
    "Nobody speaks for some time. \"And they really did that?\" says the elf. \"In one LIFE?\"",
    "They have you go back and do the middle again. Somebody up in the tree has begun to cry; and is told to do it more quietly.",
    "\"I knew his grandfather,\" says the elf, at the end. It is not clear whose.",
    "They laugh in the wrong place. It is a very good place, now that you come to look at it.",
    "\"That will want a harp,\" says the elf. You can see that it has already got one, somewhere behind the eyes.",
    "\"It is so short,\" says the elf. \"All of yours are. That is what is so good about them.\"",
];

/// What the player has already had of them: the day of the last song and the
/// last favour in each of the three towns (0 for never), and the tales told.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Elves {
    sung: [i64; 3],
    favour: [i64; 3],
    told: Vec<u16>,
}
impl Elves {
    pub fn save(&self) -> String {
        let row = |v: &[i64; 3]| v.map(|n| n.to_string()).join(",");
        let told: Vec<String> = self.told.iter().map(|n| n.to_string()).collect();
        format!(
            "{};{};{}",
            row(&self.sung),
            row(&self.favour),
            told.join(",")
        )
    }
    pub fn load_line(s: &str) -> Elves {
        let mut p = s.split(';');
        let mut row = || {
            let mut v = [0; 3];
            for (a, b) in v.iter_mut().zip(p.next().unwrap_or("").split(',')) {
                *a = b.parse().unwrap_or(0);
            }
            v
        };
        let (sung, favour) = (row(), row());
        let told = p.next().unwrap_or("").split(',');
        Elves {
            sung,
            favour,
            told: told.filter_map(|n| n.parse().ok()).take(2000).collect(),
        }
    }
}

impl Game {
    /// Which of the elves' towns this one keeps the shop of.
    fn elf_shop(&self, i: usize) -> Option<usize> {
        let (x, y) = self.ents[i].home;
        matches!(self.ents[i].k, EK::Npc(V_PROV)).then_some(())?;
        self.map
            .trade_town(x, y)
            .filter(|&t| t < economy::FOUNDED && land_of(t) == ELVES)
    }
    /// What they would like today.
    fn elf_favour(&self, t: usize) -> &'static Favour {
        let day = Sim::day(self.time);
        &FAVOURS
            [(day * 4 + (t - economy::VALE) as i64 * 3).rem_euclid(FAVOURS.len() as i64) as usize]
    }
    /// The tales they have not had, the latest first: which, and its title.
    fn elf_tales(&self) -> Vec<(u16, String)> {
        (self.tales_done().into_iter())
            .filter(|q| !self.pl.elves.told.contains(&q.0))
            .take(OFFERED)
            .collect()
    }

    /// What an elf who keeps a shop says of all this, and what may be offered.
    pub fn elf_talk(&self, i: usize) -> (Vec<String>, Vec<(String, String)>) {
        let Some(t) = self.elf_shop(i) else {
            return (vec![], vec![]);
        };
        let (id, k, day) = (self.ents[i].id, t - economy::VALE, Sim::day(self.time) + 1);
        let mut lines = vec![
            "\"We take gold, since everybody brings it. But one cannot DO anything with it.\""
                .to_string(),
        ];
        let mut asks = vec![];
        if self.pl.elves.favour[k] != day {
            let &(what, n, _, _, why) = self.elf_favour(t);
            lines.push(format!("\"{why}\""));
            if self.pl.count(item_idx(what)) >= n {
                asks.push((
                    format!("Give them {}", Item::new(item_idx(what), n).label()),
                    format!("elf:favour:{id}"),
                ));
            }
        }
        if self.pl.elves.sung[k] != day && self.instrument().is_some() {
            asks.push(("Play them a song".into(), format!("elf:song:{id}")));
        }
        let tales = self.elf_tales();
        if !tales.is_empty() {
            lines.push("\"Hast thou a story? A true one. We shall know.\"".into());
        }
        for (q, title) in tales {
            asks.push((
                format!("Tell them \"{title}\""),
                format!("elf:tale:{id}:{q}"),
            ));
        }
        (lines, asks)
    }

    /// Something of theirs, off their own shelves.
    fn elf_gives(&mut self, t: usize, what: &str, n: u32) {
        let ix = item_idx(what);
        self.pl.add(Item::new(ix, n));
        if let Some((g, size)) = good_of(&ITEMS[ix]) {
            let s = &mut self.sim.economy.towns[t].store[g];
            *s = (*s - size * n as f32).max(0.0);
        }
        self.msg(
            &format!("They give thee {}.", Item::new(ix, n).label()),
            C_GOOD,
        );
    }

    pub(crate) fn elf_cmd(&mut self, what: &str, id: u32, q: u16) {
        let Some(i) = self.alive(id) else { return };
        let Some(t) = self.elf_shop(i) else { return };
        let (x, y) = (self.ents[i].x, self.ents[i].y);
        if self.pl.ghost || self.ents[0].dist(x, y) > 6.0 {
            self.msg("Thou art too far away.", C_WARN);
            return;
        }
        let (k, day) = (t - economy::VALE, Sim::day(self.time) + 1);
        match what {
            "favour" if self.pl.elves.favour[k] != day => {
                let &(want, n, back, m, _) = self.elf_favour(t);
                if !self.pl.take(item_idx(want), n) {
                    return;
                }
                self.pl.elves.favour[k] = day;
                if let Some((g, size)) = good_of(&ITEMS[item_idx(want)]) {
                    self.sim.economy.towns[t].store[g] += size * n as f32;
                }
                self.msg("The elf turns it over, and holds it up to the light; and calls to the others to come and see.", C_LORE);
                self.elf_gives(t, back, m);
                self.pl.karma = (self.pl.karma + 20).min(15000);
            }
            "song" if self.pl.elves.sung[k] != day => {
                let Some(on) = self.instrument() else { return };
                self.pl.elves.sung[k] = day;
                self.sfx_me(if on == "drum" {
                    sfx::S_DRUM
                } else {
                    sfx::S_LUTE
                });
                let chance = self.play_chance();
                self.gain(MUSIC, chance < 0.95);
                if !self.rng.chance(chance) {
                    self.msg("Thou playest; and there is a silence. \"That was very brave,\" says the elf. \"Come and try it again tomorrow.\"", C_WARN);
                } else if self.pl.skills[MUSIC] >= 700 {
                    self.msg("Thou playest. About half way through somebody begins to sing under it, out of sight, in no language at all; and stops one note after thee.", C_LORE);
                    self.elf_gives(t, "starglass", 1);
                } else {
                    self.msg("Thou playest. \"We had that tune once,\" says the elf. \"It was longer. Thou hast kept the good part.\"", C_LORE);
                    self.elf_gives(t, "moonpetal", 1);
                }
            }
            "tale" if self.elf_tales().iter().any(|a| a.0 == q) => {
                self.pl.elves.told.push(q);
                self.msg(HEARD[(q as usize * 5 + k) % HEARD.len()], C_LORE);
                self.elf_gives(t, "starglass", 1);
                self.pl.fame += 40;
                self.pl.karma = (self.pl.karma + 30).min(15000);
            }
            _ => return,
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{HAVEN, VALE, WOOD};

    fn before(g: &mut Game, t: usize) -> usize {
        let i = (0..g.ents.len())
            .find(|&i| g.elf_shop(i) == Some(t))
            .expect("somebody keeps the shop");
        let (x, y) = (g.ents[i].x, g.ents[i].y);
        (g.ents[0].x, g.ents[0].y) = (x, y + 1.0);
        i
    }

    #[test]
    fn a_song_a_favour_and_a_tale_are_as_good_as_gold() {
        // (with the quests that come with the game, to have tales to tell)
        let plan = include_str!("../../web/studio/plan.txt");
        assert_eq!(studio::hand_plan(plan, false), "");
        let mut g = Game::new(640);
        studio::hand_plan("", false);
        g.create("Teller", false, 0, "warrior", [0, 0, 0]);
        g.update(1.0 / 30.0);
        g.pl.pack.clear();
        for f in &FAVOURS {
            // (they are never the losers by it, nor the player)
            let worth = |id: &str, n: u32| ITEMS[item_idx(id)].price as i64 * n as i64;
            assert!(worth(f.2, f.3) > worth(f.0, f.1), "{}", f.0);
        }
        for t in [VALE, WOOD, HAVEN] {
            let i = before(&mut g, t);
            let id = g.ents[i].id;
            let gold = g.pl.gold;
            let (lines, asks) = g.elf_talk(i);
            assert!(lines.len() == 2 && asks.is_empty(), "{lines:?} {asks:?}");
            let &(what, n, back, m, _) = g.elf_favour(t);
            let had = g.pl.count(item_idx(back));
            g.pl.add(Item::new(item_idx(what), n));
            let (_, asks) = g.elf_talk(i);
            g.ui_cmd(&asks[0].1);
            g.ui_cmd(&asks[0].1);
            assert_eq!(g.pl.count(item_idx(back)), had + m);
            assert_eq!(g.pl.count(item_idx(what)), 0);
            // a song, once a day
            g.pl.add(Item::new(item_idx("lute"), 1));
            g.pl.skills[MUSIC] = 1000;
            let ask = format!("elf:song:{id}");
            assert!(g.elf_talk(i).1.iter().any(|a| a.1 == ask));
            g.ui_cmd(&ask);
            assert!(!g.elf_talk(i).1.iter().any(|a| a.1 == ask));
            g.pl.pack.retain(|it| it.def().id != "lute");
            assert_eq!(g.pl.gold, gold);
        }
        // a tale is told to all of them at once
        g.tale_ended(25);
        let i = before(&mut g, VALE);
        let id = g.ents[i].id;
        let star = g.pl.count(item_idx("starglass"));
        assert!(g.elf_talk(i).1.iter().any(|a| a.1.ends_with(":25")));
        g.ui_cmd(&format!("elf:tale:{id}:25"));
        g.ui_cmd(&format!("elf:tale:{id}:26"));
        assert_eq!(g.pl.count(item_idx("starglass")), star + 1);
        let i = before(&mut g, WOOD);
        assert!(g.elf_talk(i).1.is_empty());
        // and it is kept
        assert_eq!(Elves::load_line(&g.pl.elves.save()), g.pl.elves);
        let mut h = Game::new(640);
        assert!(h.load(&g.save()));
        assert_eq!(h.pl.elves, g.pl.elves);
        assert_eq!(Elves::load_line("x;;,"), Elves::default());
    }
}
