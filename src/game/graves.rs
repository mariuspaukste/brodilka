//! Grave-robbing: a pickaxe used beside a grave breaks it open.
//!
//! - **When**: only after dark in Hollowmere (by day the old mage is at his
//!   door), at any hour in the old graveyard of the wild.
//! - **What lies there**: as often as not only bones; else a few coins
//!   pressed into a dead hand, a gem, or old arms with a virtue in them,
//!   which off the dead are as likely as not cursed (`curse.rs`). Under the
//!   red moon the graves give up more.
//! - **What it costs**: karma, every time; and the dead do not always lie
//!   still while they are robbed (the likelier under the red moon).
//! - A grave once opened is a hole for a week.
//! - **The revenant**: rob three graves or more in a week and no bed is
//!   safe. Asleep under a roof (an inn, your own house), you may wake in the
//!   black of night to the smell of earth: one of the dead has come for what
//!   was taken, and it is standing at the foot of the bed.
use super::*;
use crate::sim::Sim;

/// days a robbed grave stays empty
pub const EMPTY_DAYS: i64 = 7;
/// karma each robbing costs
pub const ROB_KARMA: i32 = 40;

/// What a grave gives up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Find {
    Bones,
    Coins,
    Gem,
    Arms,
    Risen,
}

impl Game {
    /// The grave beside the player, if there is one.
    pub fn grave_near(&self) -> Option<(i32, i32)> {
        let (x, y) = self.ents[0].tile();
        (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
            .find(|&(gx, gy)| self.map.obj(gx, gy) == O_GRAVE)
    }

    /// Opened lately, and still empty.
    fn grave_empty(&self, at: (i32, i32)) -> bool {
        let day = Sim::day(self.time);
        self.robbed
            .iter()
            .any(|&(x, y, d)| (x, y) == at && day - d < EMPTY_DAYS)
    }

    /// What a grave gives up, at random (the red moon gives more, and
    /// wakes more).
    fn grave_find(&mut self) -> Find {
        let red = self.blood_moon();
        let w = [
            (Find::Bones, if red { 2.0 } else { 3.5 }),
            (Find::Coins, 2.5),
            (Find::Gem, 1.0),
            (Find::Arms, if red { 1.6 } else { 0.9 }),
            (
                Find::Risen,
                if red { 2.8 } else { 1.6 }
                    * self.dead_kinship()
                    * if self.dusted() { 0.2 } else { 1.0 },
            ),
        ];
        let total: f32 = w.iter().map(|e| e.1).sum();
        let mut r = self.rng.f() * total;
        for (f, k) in w {
            if r < k {
                return f;
            }
            r -= k;
        }
        Find::Bones
    }

    /// The pickaxe used by a grave.
    pub(crate) fn rob_grave(&mut self) {
        let Some(at) = self.grave_near() else {
            return;
        };
        if self.map.in_hollow(at.0, at.1) && !self.evening() {
            self.msg(
                "Not in the light of day, with the old mage watching from the chapel door.",
                C_WARN,
            );
            return;
        }
        if self.grave_empty(at) {
            self.msg(
                "This one has been opened already. There is nothing left in it but the cold.",
                C_SYS,
            );
            return;
        }
        let day = Sim::day(self.time);
        self.robbed.retain(|&(_, _, d)| day - d < EMPTY_DAYS);
        self.robbed.push((at.0, at.1, day));
        self.sfx_me(sfx::S_MINE);
        self.gain(MINING, true);
        self.pl.karma = (self.pl.karma - ROB_KARMA).max(-15000);
        self.msg(
            "You break the sod and dig down to the box, and prise the lid.",
            C_SYS,
        );
        self.msg("You have lost some karma.", C_WARN);
        match self.grave_find() {
            Find::Bones => {
                self.msg("Only bones, and the smell.", C_SYS);
                self.catch_rot(0.08);
            }
            Find::Coins => {
                let g = self.rng.range(15, 90) as i64 * if self.blood_moon() { 2 } else { 1 };
                self.pl.gold += g;
                self.sfx_me(sfx::S_COIN);
                self.msg(
                    &format!("{g} gold pressed into a dead hand. It does not let go easily."),
                    C_GOLD,
                );
            }
            Find::Gem => {
                let id = *self.rng.pick(&GEMS);
                let it = Item::new(item_idx(id), 1);
                let name = it.label();
                self.pl.add(it);
                self.msg(&format!("A {name} where an eye was."), C_GOLD);
            }
            Find::Arms => {
                let mut it = self.magic_item(3);
                self.maybe_curse(&mut it, true);
                let name = it.label();
                self.pl.add(it);
                self.msg(
                    &format!("Laid on the breast of the dead: a {name}. It is cold to the touch."),
                    C_GOLD,
                );
            }
            Find::Risen => {
                let who = if self.rng.chance(0.6) {
                    "skeleton"
                } else {
                    "zombie"
                };
                let n = self.rng.range(1, 2);
                if self.night_spawn(who, n, 1, 3) > 0 {
                    self.sfx_me(sfx::S_GROAN);
                    self.msg(
                        "A hand closes on thy wrist from the box. The dead do not care to be robbed!",
                        C_WARN,
                    );
                    self.catch_rot(0.25);
                } else {
                    self.msg("Only bones, and the smell.", C_SYS);
                }
            }
        }
        if self.pl.karma < -2000 && self.rng.chance(0.3) {
            self.msg(
                "The dead know thy face now. Thou art becoming the kind of thing they whisper of.",
                C_LORE,
            );
        }
        self.touch_ui();
    }

    /// Graves robbed in the last week.
    pub fn graves_robbed(&self) -> usize {
        let day = Sim::day(self.time);
        self.robbed
            .iter()
            .filter(|&&(_, _, d)| day - d < EMPTY_DAYS)
            .count()
    }

    /// Asleep under a roof: does a revenant come? (Three graves robbed in
    /// the week, and then more likely the more.)
    pub(super) fn revenant_comes(&mut self) -> bool {
        let n = self.graves_robbed();
        if n < 3 || self.dusted() {
            return false;
        }
        let chance = (0.25 + 0.08 * (n - 3) as f32).min(0.6) * self.dead_kinship().max(0.3);
        self.rng.chance(chance)
    }

    /// The dead come for what was taken: one stands at the foot of the bed.
    pub(super) fn revenant(&mut self) {
        let (x, y) = self.ents[0].tile();
        let fl = self.ents[0].fl;
        let spot = [
            (1, 0),
            (0, 1),
            (-1, 0),
            (0, -1),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ]
        .iter()
        .map(|&(dx, dy)| (x + dx, y + dy))
        .find(|&(sx, sy)| {
            self.map.passable(sx, sy) && !self.ents.iter().any(|e| !e.dead && e.tile() == (sx, sy))
        })
        .unwrap_or((x, y));
        let mi = mon_idx(if self.rng.chance(0.5) {
            "zombie"
        } else {
            "skeleton"
        });
        let d = &MONS[mi];
        let id = self.nid();
        let mut e = Ent::new(id, EK::Mon(mi), "a revenant".into(), spot.0, spot.1, d.hp);
        e.mhp = d.hp * 3 / 2;
        e.hp = e.mhp;
        e.fl = fl;
        e.home = spot;
        e.spawner = -1;
        e.combat.target = self.ents[0].id;
        self.ents.push(e);
        self.night_folk.push(id);
        self.sfx_me(sfx::S_GROAN);
        self.msg(
            "Thou wakest in the black of night to a smell of turned earth. Something stands at the foot of thy bed. The dead want back what was taken.",
            C_WARN,
        );
    }

    /// The robbed graves, for the save: x,y,day;...
    pub fn robbed_line(&self) -> String {
        self.robbed
            .iter()
            .map(|(x, y, d)| format!("{x},{y},{d}"))
            .collect::<Vec<_>>()
            .join(";")
    }
    pub fn load_robbed(v: &str) -> Vec<(i32, i32, i64)> {
        v.split(';')
            .filter_map(|r| {
                let f: Vec<i64> = r.split(',').filter_map(|n| n.parse().ok()).collect();
                (f.len() == 3).then(|| (f[0] as i32, f[1] as i32, f[2]))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DAY;

    fn days(n: f32) -> f32 {
        n * DAY
    }

    fn by_a_grave(g: &mut Game, hollow: bool) -> (i32, i32) {
        let at = (0..crate::world::N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .find(|&(x, y)| {
                g.map.obj(x, y) == O_GRAVE
                    && g.map.in_hollow(x, y) == hollow
                    && g.map.passable(x + 1, y)
            })
            .expect("a grave");
        g.ents[0].x = (at.0 + 1) as f32;
        g.ents[0].y = at.1 as f32;
        at
    }

    #[test]
    fn graves_give_up_their_dead_for_karma_and_stay_empty() {
        let mut g = Game::new(1997);
        g.create("Crow", false, 0, "woodsman", [0, 0, 0]);
        // Hollowmere by day: the old mage is watching
        g.time = (Sim::day(g.time) as f32 + 0.2) * DAY;
        by_a_grave(&mut g, true);
        let karma = g.pl.karma;
        g.rob_grave();
        assert_eq!(g.pl.karma, karma, "not by day in Hollowmere");
        // by night it opens
        g.time = (Sim::day(g.time) as f32 + 0.7) * DAY;
        g.rob_grave();
        assert_eq!(g.pl.karma, karma - ROB_KARMA);
        // and once opened, it is empty for a week
        g.rob_grave();
        assert_eq!(g.pl.karma, karma - ROB_KARMA);
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.robbed.len(), 1);
        g.time += days(EMPTY_DAYS as f32);
        g.rob_grave();
        assert_eq!(g.pl.karma, karma - 2 * ROB_KARMA);
        // three in the week, and the dead come to the bed
        g.robbed = (0..4).map(|k| (k, 0, Sim::day(g.time))).collect();
        assert_eq!(g.graves_robbed(), 4);
        let n0 = g.ents.len();
        g.revenant();
        assert_eq!(g.ents.len(), n0 + 1);
        assert_eq!(g.ents.last().unwrap().name, "a revenant");
        let comes = (0..400).filter(|_| g.revenant_comes()).count();
        assert!(comes > 60 && comes < 250, "{comes}");
        g.robbed.truncate(2);
        assert!(!(0..100).any(|_| g.revenant_comes()));
        // every kind of find turns up
        let mut seen = std::collections::HashSet::new();
        for _ in 0..400 {
            seen.insert(format!("{:?}", g.grave_find()));
        }
        assert_eq!(seen.len(), 5);
    }
}
