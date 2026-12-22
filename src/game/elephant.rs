//! The elephants of the southern lowlands (`world/elephants.rs` places their
//! herds, `bake/elephant.rs` draws them).
//!
//! A herd keeps to its stretch of open grass: a tusked bull, cows and a
//! calf. They amble about, and every little while one stops to feed, its
//! trunk tearing up grass and lifting it to its mouth. Left be, they leave
//! the player be.
//!
//! Come too close to a calf, or crowd the bull, and the nearest of the
//! grown ones turns to face the player, ears spread and trunk raised, and
//! trumpets a warning. Back off and it lets the matter go; stay, and it
//! charges. Strike any one of them and the whole herd comes on, the calf
//! squealing and running from the fight. A herd's fury lasts until the
//! player is well away from it.
//!
//! Slaying an elephant costs karma and weakens no site of the wild
//! (`data::gentle_wild`). A bull's tusks come away with it: ivory, which
//! only the bone-peddler buys.
use super::*;

/// A herd's kinds, kept in the low bits of an elephant's `look`.
pub const BULL: u32 = 0;
pub const COW: u32 = 1;
pub const CALF: u32 = 2;

/// how near the player may come to a calf, or to the bull, before the herd
/// warns them off
const CROWD_CALF: f32 = 2.6;
const CROWD_BULL: f32 = 1.6;
/// seconds of warning before it charges
const WARN: f32 = 3.5;
/// how far the herd's fury follows the player
const FURY_REACH: f32 = 14.0;
/// how far from its home ground it will chase
const FURY_HOME: f32 = 24.0;

/// Which of a herd an elephant is, from its look.
pub fn kind_of(look: u32) -> u32 {
    match look % 4 {
        0 => BULL,
        2 => CALF,
        _ => COW,
    }
}

/// What an elephant of this kind is called.
pub fn name_of(kind: u32) -> &'static str {
    match kind {
        BULL => "a bull elephant",
        CALF => "an elephant calf",
        _ => "an elephant cow",
    }
}

impl Game {
    fn is_elephant(&self, j: usize) -> bool {
        matches!(self.ents[j].k, EK::Mon(m) if MONS[m].id == "elephant")
            && !self.ents[j].dead
            && self.ents[j].tame() == 0
    }

    /// The rest of i's herd, alive: from the same spawner, and near.
    fn herd_of(&self, i: usize) -> Vec<usize> {
        let sp = self.ents[i].spawner;
        let (x, y) = (self.ents[i].x, self.ents[i].y);
        (1..self.ents.len())
            .filter(|&j| {
                j != i
                    && self.is_elephant(j)
                    && self.ents[j].spawner == sp
                    && self.ents[j].pet == 0
                    && self.ents[j].dist(x, y) < 16.0
            })
            .collect()
    }

    /// Which kind the next elephant of spawner `si` should be, so that a
    /// herd has its bull, and its calf, before more cows.
    pub(super) fn next_of_herd(&self, si: usize) -> u32 {
        let (mut bull, mut calf) = (false, false);
        for e in &self.ents {
            if !e.dead
                && e.spawner == si as i32
                && matches!(e.k, EK::Mon(m) if MONS[m].id == "elephant")
            {
                match kind_of(e.look) {
                    BULL => bull = true,
                    CALF => calf = true,
                    _ => {}
                }
            }
        }
        if !bull {
            BULL
        } else if !calf {
            CALF
        } else {
            COW
        }
    }

    /// The herd turns on the player: each grown one that is not already
    /// raging; the calves run.
    fn rouse_herd(&mut self, i: usize) {
        let pid = self.ents[0].id;
        let mut roused = false;
        for j in self.herd_of(i) {
            let e = &mut self.ents[j];
            if e.combat.provoked {
                continue;
            }
            e.combat.provoked = true;
            e.combat.target = pid;
            e.busy_t = 0.0;
            e.notice_t = 0.0;
            // (it needs no trumpet of its own)
            e.running = true;
            e.path.clear();
            roused = true;
        }
        if roused {
            self.msg("The herd turns on thee!", C_WARN);
        }
    }

    pub(super) fn elephant_tick(&mut self, i: usize, mi: usize, pd: f32, dt: f32) {
        let pid = self.ents[0].id;
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let kind = kind_of(self.ents[i].look);
        let away = self.pl.ghost || self.pl.hidden;
        let (hx, hy) = self.ents[i].home;
        let home_d = self.ents[i].dist(hx as f32, hy as f32);

        // in its fury
        if self.ents[i].combat.provoked {
            if away || pd > FURY_REACH || home_d > FURY_HOME {
                // the player is gone: it lets the matter go
                let e = &mut self.ents[i];
                e.combat.provoked = false;
                e.combat.target = 0;
                e.running = false;
                e.notice_t = 0.0;
                e.path.clear();
                e.ai_t = 2.0;
                return;
            }
            if !self.ents[i].running {
                // the first of it: a trumpet, and the herd comes
                self.ents[i].running = true;
                self.ents[i].busy_t = 0.0;
                self.ents[i].path.clear();
                if kind == CALF {
                    self.ents[i].talk("*squeals*", 0xe0d0c8ff);
                } else {
                    self.ents[i].talk("*trumpets in fury*", 0xff9040ff);
                }
                self.sfx_at(sfx::S_TRUMPET, i);
                self.rouse_herd(i);
            }
            if kind == CALF {
                // a calf runs from the fight
                self.ents[i].combat.target = 0;
                if self.ents[i].path.is_empty() {
                    if let Some(s) = self.greedy_step(i, px, py, true) {
                        self.ents[i].path.push(s);
                    }
                }
                return;
            }
            self.ents[i].combat.target = pid;
            self.face_player(i);
            self.close_in_and_strike(i, mi, pd);
            return;
        }
        self.ents[i].running = false;

        // warning the player off its calf, or the bull
        if kind != CALF {
            let crowding = !away && self.crowds_herd(i);
            let e = &mut self.ents[i];
            if crowding {
                if e.notice_t <= 0.0 {
                    e.notice_t = 0.01;
                    e.busy_t = 0.0;
                    e.path.clear();
                    e.combat.target = pid;
                    e.talk("*spreads its ears and trumpets a warning*", 0xffc060ff);
                    self.sfx_at(sfx::S_TRUMPET, i);
                } else {
                    e.notice_t += dt;
                    e.path.clear();
                }
                self.face_player(i);
                if self.ents[i].notice_t >= WARN {
                    // the player would not go: it charges
                    self.ents[i].combat.provoked = true;
                }
                return;
            }
            if e.notice_t > 0.0 {
                // they have backed off; it watches them a moment longer
                e.notice_t = (e.notice_t - dt * 2.0).max(0.0);
                if e.notice_t > 0.0 {
                    self.face_player(i);
                    return;
                }
                e.combat.target = 0;
            }
        }

        // at its meal
        if self.ents[i].busy_t > 0.0 {
            self.ents[i].busy_t -= dt;
            if self.ents[i].busy_t <= 0.0 {
                self.ents[i].busy_t = 0.0;
                self.ents[i].ai_t = 3.0 + self.rng.f() * 6.0;
            } else if pd < 10.0 && self.rng.chance(0.002) {
                self.ents[i].talk("*rumbles*", 0xc8c0b8ff);
            }
            return;
        }
        // now and then it stops to feed; a calf keeps near the others
        if self.ents[i].ai_t <= 0.0 && self.ents[i].path.is_empty() {
            if self.rng.chance(0.35) {
                self.ents[i].busy_t = 6.0 + self.rng.f() * 8.0;
                return;
            }
            if kind == CALF {
                if let Some(&j) = self
                    .herd_of(i)
                    .iter()
                    .filter(|&&j| kind_of(self.ents[j].look) != CALF)
                    .min_by(|&&a, &&b| {
                        let (x, y) = (self.ents[i].x, self.ents[i].y);
                        self.ents[a].dist(x, y).total_cmp(&self.ents[b].dist(x, y))
                    })
                {
                    let (mx, my) = (self.ents[j].x, self.ents[j].y);
                    if self.ents[i].dist(mx, my) > 2.5 {
                        self.ents[i].ai_t = 1.0 + self.rng.f();
                        if let Some(s) = self.greedy_step(i, mx, my, false) {
                            self.ents[i].path.push(s);
                        }
                        return;
                    }
                }
            }
        }
        self.wander(i);
    }

    /// Is the player crowding i's herd: too near one of its calves, or the
    /// bull? Only the grown one nearest the player minds.
    fn crowds_herd(&self, i: usize) -> bool {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let herd = self.herd_of(i);
        let near = |j: usize| {
            let lim = match kind_of(self.ents[j].look) {
                CALF => CROWD_CALF,
                BULL => CROWD_BULL,
                _ => return false,
            };
            self.ents[j].dist(px, py) < lim
        };
        if !near(i) && !herd.iter().any(|&j| near(j)) {
            return false;
        }
        let me = self.ents[i].dist(px, py);
        herd.iter()
            .filter(|&&j| kind_of(self.ents[j].look) != CALF)
            .all(|&j| self.ents[j].dist(px, py) >= me)
    }

    /// What a slain elephant leaves: a bull's tusks.
    pub(super) fn elephant_spoils(&mut self, i: usize) -> Vec<Item> {
        let is = matches!(self.ents[i].k, EK::Mon(m) if MONS[m].id == "elephant");
        if is && kind_of(self.ents[i].look) == BULL {
            vec![Item::new(item_idx("ivory"), 2)]
        } else {
            vec![]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game with the player just outside the herd nearest the tropics'
    /// way in, and that herd's elephants.
    fn at_a_herd() -> (Game, Vec<u32>) {
        let mut g = Game::new(1997);
        g.create("Watcher", false, 0, "warrior", [0, 0, 0]);
        // only the realm the player is in lives
        let (x, y) = g.map.way_in(crate::world::R_TROPICS);
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32 + 3.0;
        g.update(1.0 / 30.0);
        let i = g
            .ents
            .iter()
            .position(|e| matches!(e.k, EK::Mon(m) if MONS[m].id == "elephant") && e.spawner >= 0)
            .expect("no elephants");
        let sp = g.ents[i].spawner;
        let herd: Vec<u32> = g
            .ents
            .iter()
            .filter(|e| !e.dead && e.spawner == sp)
            .map(|e| e.id)
            .collect();
        (g, herd)
    }

    #[test]
    fn a_herd_has_its_bull_cows_and_a_calf() {
        let (g, herd) = at_a_herd();
        let kinds: Vec<u32> = herd
            .iter()
            .map(|&id| kind_of(g.ents[g.find(id).unwrap()].look))
            .collect();
        assert!(herd.len() >= 3, "{kinds:?}");
        assert_eq!(kinds.iter().filter(|&&k| k == BULL).count(), 1, "{kinds:?}");
        assert_eq!(kinds.iter().filter(|&&k| k == CALF).count(), 1, "{kinds:?}");
        assert!(kinds.contains(&COW), "{kinds:?}");
        for &id in &herd {
            let e = &g.ents[g.find(id).unwrap()];
            assert_eq!(e.name, name_of(kind_of(e.look)));
        }
        // the calf is the weakest, the bull the strongest
        let hp = |k: u32| {
            herd.iter()
                .map(|&id| &g.ents[g.find(id).unwrap()])
                .find(|e| kind_of(e.look) == k)
                .unwrap()
                .mhp
        };
        assert!(hp(CALF) < hp(COW) && hp(COW) < hp(BULL));
    }

    #[test]
    fn left_be_a_herd_feeds_and_leaves_the_player_be() {
        let (mut g, herd) = at_a_herd();
        let i = g.find(herd[0]).unwrap();
        // the player stands well off, at peace
        let (hx, hy) = g.ents[i].home;
        g.ents[0].x = hx as f32 + 9.0;
        g.ents[0].y = hy as f32;
        let hp = g.ents[0].hp;
        let mut fed = false;
        for _ in 0..30 * 90 {
            g.ents[0].x = hx as f32 + 9.0;
            g.ents[0].y = hy as f32;
            g.update(1.0 / 30.0);
            for &id in &herd {
                if let Some(j) = g.find(id) {
                    fed |= g.ents[j].busy_t > 0.0;
                    assert!(!g.ents[j].combat.provoked);
                }
            }
        }
        assert!(fed, "no elephant stopped to feed");
        assert!(g.ents[0].hp >= hp);
    }

    #[test]
    fn struck_the_whole_herd_comes_on_and_the_calf_runs() {
        let (mut g, herd) = at_a_herd();
        let ix: Vec<usize> = herd.iter().map(|&id| g.find(id).unwrap()).collect();
        let cow = *ix
            .iter()
            .find(|&&j| kind_of(g.ents[j].look) == COW)
            .unwrap();
        let calf = *ix
            .iter()
            .find(|&&j| kind_of(g.ents[j].look) == CALF)
            .unwrap();
        // gather them about the player, then strike a cow
        let (cx, cy) = (g.ents[cow].x, g.ents[cow].y);
        g.ents[0].x = cx + 1.0;
        g.ents[0].y = cy;
        for (k, &j) in ix.iter().enumerate() {
            g.ents[j].x = cx - (k % 2) as f32;
            g.ents[j].y = cy + (k / 2) as f32 - 1.0;
            g.ents[j].path.clear();
        }
        g.damage(cow, 1, true);
        let d0 = g.ents[calf].dist(g.ents[0].x, g.ents[0].y);
        // (the herd can kill a fresh hand outright: keep them standing)
        g.dev.god = true;
        // (the first blows may miss)
        for k in 0..30 * 12 {
            g.update(1.0 / 30.0);
            if k > 120 && herd.contains(&g.last_foe.0) {
                break;
            }
        }
        for &j in &ix {
            assert!(g.ents[j].combat.provoked, "{} not roused", g.ents[j].name);
        }
        // (a blow that lands marks who struck last)
        assert!(herd.contains(&g.last_foe.0), "the herd never struck");
        assert_eq!(g.ents[calf].combat.target, 0);
        assert!(g.ents[calf].dist(g.ents[0].x, g.ents[0].y) > d0);
        // the player gets well away: the herd lets it go
        g.ents[0].x += 30.0;
        g.pl.hidden = true;
        for _ in 0..10 {
            g.update(1.0 / 30.0);
        }
        for &j in &ix {
            assert!(!g.ents[j].combat.provoked);
        }
    }

    #[test]
    fn crowding_the_calf_brings_a_warning_and_then_a_charge() {
        let (mut g, herd) = at_a_herd();
        let ix: Vec<usize> = herd.iter().map(|&id| g.find(id).unwrap()).collect();
        let calf = *ix
            .iter()
            .find(|&&j| kind_of(g.ents[j].look) == CALF)
            .unwrap();
        let mut warned = false;
        for _ in 0..30 * 8 {
            // the player keeps right by the calf
            g.ents[0].x = g.ents[calf].x + 1.0;
            g.ents[0].y = g.ents[calf].y;
            g.update(1.0 / 30.0);
            warned |= ix.iter().any(|&j| g.ents[j].notice_t > 0.0);
        }
        assert!(warned, "no warning");
        assert!(
            ix.iter().any(|&j| g.ents[j].combat.provoked),
            "warned and ignored, none charged"
        );
    }

    #[test]
    fn a_slain_bull_leaves_ivory_and_costs_karma() {
        let (mut g, herd) = at_a_herd();
        let i = herd
            .iter()
            .map(|&id| g.find(id).unwrap())
            .find(|&j| kind_of(g.ents[j].look) == BULL)
            .unwrap();
        let k = g.pl.karma;
        let before: Vec<f32> = g.sim.sites.iter().map(|s| s.strength).collect();
        let hp = g.ents[i].hp;
        g.damage(i, hp + 1, true);
        assert!(g.pl.karma < k);
        let after: Vec<f32> = g.sim.sites.iter().map(|s| s.strength).collect();
        assert_eq!(before, after);
        let ivory = item_idx("ivory");
        let c = g.corpses.last().unwrap();
        assert!(c.items.iter().any(|it| it.id == ivory && it.qty == 2));
    }
}
