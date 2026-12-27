//! The beasts of Nyanza (`world/nyanza.rs`), and how they live.
//!
//! Those that graze keep together, drifting about their own ground with
//! their heads down; early and late in the day the whole herd goes down to
//! the water to drink. They keep an eye on whoever comes: walk, and one may
//! come fairly near; run, and they are gone, and when one goes they all go.
//!
//! **Lions** lie in the shade the day through. Toward evening they get up,
//! and when they are hungry they choose somebody. What they bring down they
//! eat, and then lie down again. **Hippos** and **crocodiles** keep to the
//! water, the first because it is cool and the second because everyone must
//! drink. **Flamingos** stand about the shallows, and go up together.
//!
//! The great ones (elephants, buffalo, rhinos, the silver-backed gorilla)
//! run from nobody. Come too close, and they come closer.
use super::*;
use crate::bake::wilds::row_of;
use std::collections::HashMap;

/// the day's hours for drinking (the day begins at six in the morning)
const DRINK: [(f32, f32); 2] = [(0.02, 0.12), (0.46, 0.56)];

#[derive(Default)]
pub struct Safari {
    /// where each herd goes to drink, by its spawner
    water: HashMap<i32, Option<(i32, i32)>>,
    /// until when each hunter has eaten, by its id
    fed: HashMap<u32, f32>,
    /// the beasts that are at a kill or lie down, and until when
    still: HashMap<u32, f32>,
}

/// Whose temper is short: how near is too near, by day and by night.
fn temper(id: &str) -> Option<(f32, f32)> {
    Some(match id {
        "lion" | "lioness" => (2.4, 6.0),
        "hippo" => (2.6, 2.6),
        "crocodile" => (3.4, 3.4),
        "rhino" => (3.2, 2.6),
        "buffalo" => (2.3, 2.3),
        "tembo" => (2.7, 2.7),
        "gorilla" => (2.3, 2.0),
        // the Bonemarch's: two that would sooner be left alone, and two that
        // would not
        "marchbear" => (3.0, 3.0),
        "mammoth" => (2.8, 2.8),
        "bonehound" => (5.0, 8.0),
        "mireape" => (4.2, 5.5),
        _ => return None,
    })
}
fn hunts(id: &str) -> bool {
    matches!(id, "lion" | "lioness")
}
fn prey(id: &str) -> bool {
    matches!(id, "zebra" | "impala")
}

impl Game {
    /// Which row of the wilds' sheet a creature has, if it is of them.
    pub fn wild_row(&self, e: &Ent) -> Option<usize> {
        // (or the look of one: a quest's `$as lion`)
        // (one that is kept is a figure of its own, `game/mammoth.rs`)
        if e.tame() != 0 {
            return None;
        }
        match e.guise.map_or(e.k, EK::Mon) {
            EK::Mon(m) => row_of(MONS[m].id),
            _ => None,
        }
    }
    /// Is it lying down?
    pub fn wild_lies(&self, e: &Ent) -> bool {
        // (an old lion who has something to say says it lying down)
        let old = e.guise.is_some_and(|m| hunts(MONS[m].id));
        e.path.is_empty() && (old || self.safari.still.contains_key(&e.id))
    }
    /// Has it its head down, to graze or to drink? (Now and then it looks
    /// about.)
    pub fn wild_grazes(&self, e: &Ent) -> bool {
        e.guise.is_none()
            && e.path.is_empty()
            && (self.clock * 0.13 + e.id as f32 * 0.37).fract() < 0.62
    }

    /// One beast's moment. False when it has a quarrel with the player, and
    /// goes about it as any creature does (`mon_tick`).
    pub(super) fn safari_tick(&mut self, i: usize, mi: usize, pd: f32, dt: f32) -> bool {
        let d = &MONS[mi];
        let id = self.ents[i].id;
        let pid = self.ents[0].id;
        let clock = self.clock;
        self.ents[i].busy_t -= dt;
        // in the air: on, and down
        if d.flies {
            let up = !self.ents[i].path.is_empty() && self.ents[i].running;
            let e = &mut self.ents[i];
            e.anim.air = (e.anim.air + if up { dt * 2.4 } else { -dt * 1.6 }).clamp(0.0, 1.0);
            if up {
                self.move_ent(i, 5.0, dt);
                return true;
            }
            self.ents[i].running = false;
        }
        if let Some((day, night)) = temper(d.id) {
            let near = if self.is_night() { night } else { day };
            let there = !self.pl.ghost && !self.pl.hidden;
            let (px, py) = self.ents[0].tile();
            let cross = self.ents[i].combat.provoked
                || self.ents[i].combat.target == pid
                || (there
                    && pd < near
                    && !self.map.guarded(px, py)
                    && self.fed_enough(id, d.id, pd));
            if cross {
                if self.ents[i].combat.target != pid && there && pd < 14.0 {
                    self.ents[i].combat.target = pid;
                    let say = match d.id {
                        "lion" | "lioness" => "*roars*",
                        "tembo" => "*trumpets*",
                        "gorilla" => "*beats its chest*",
                        "mammoth" => "*trumpets*",
                        "marchbear" => "*rears up*",
                        "bonehound" => "*clatters*",
                        "mireape" => "*howls*",
                        "crocodile" => "*lunges*",
                        _ => "*snorts, and charges*",
                    };
                    self.ents[i].talk(say, 0xffb080ff);
                    if hunts(d.id) {
                        self.sfx_at(sfx::S_ROAR, i);
                    }
                }
                self.safari.still.remove(&id);
                self.ents[i].running = true;
                return false;
            }
        }
        // its way so far, then what next (a look about it now and then even
        // on the way)
        self.ents[i].ai_t -= dt;
        let beat = |t: f32| (t * 3.0 + id as f32 * 0.618).floor();
        let look = beat(clock) != beat(clock - dt);
        if d.swims {
            self.ents[i].running = false;
            self.move_ent(i, d.mv * 0.55, dt);
            self.wander(i);
            return true;
        }
        if hunts(d.id) {
            let pace = if self.ents[i].running { 2.15 } else { 0.7 };
            self.move_ent(i, d.mv * pace, dt);
            if look || self.ents[i].path.is_empty() {
                self.lion_day(i, pd);
            }
            return true;
        }
        let pace = if self.ents[i].running { 2.0 } else { 0.45 };
        self.move_ent(i, d.mv * pace, dt);
        if look && temper(d.id).is_none() {
            if let Some((fx, fy)) = self.alarm(i, d.id, pd) {
                self.bolt(i, fx, fy);
                return true;
            }
        }
        if self.ents[i].path.is_empty() {
            self.ents[i].running = false;
            self.graze_on(i);
        }
        true
    }

    /// Would it trouble itself? (A lion that has eaten needs a closer look.)
    fn fed_enough(&self, id: u32, kind: &str, pd: f32) -> bool {
        !hunts(kind) || pd < 1.8 || self.safari.fed.get(&id).is_none_or(|&t| t < self.clock)
    }

    /// What a grazing beast is afraid of now, and where that is.
    fn alarm(&self, i: usize, kind: &str, pd: f32) -> Option<(f32, f32)> {
        let e = &self.ents[i];
        let p = &self.ents[0];
        if !self.pl.ghost && !self.pl.hidden {
            let loud = p.running || self.pl.riding || self.pl.war;
            let reach = match (loud && !p.path.is_empty(), kind) {
                (true, "giraffe") => 4.0,
                (true, _) => 6.5,
                (_, "giraffe") => 1.6,
                (_, "flamingo") => 2.6,
                _ => 3.0,
            };
            if pd < reach || e.combat.provoked {
                return Some((p.x, p.y));
            }
        }
        for o in &self.ents {
            if (o.x - e.x).abs() > 8.0 || (o.y - e.y).abs() > 8.0 || o.dead || o.id == e.id {
                continue;
            }
            let EK::Mon(m) = o.k else { continue };
            let far = o.dist(e.x, e.y);
            let id = MONS[m].id;
            if hunts(id)
                && !self.safari.still.contains_key(&o.id)
                && far < if o.running { 7.5 } else { 3.5 }
            {
                return Some((o.x, o.y));
            }
            // one goes, and they all go
            if id == kind && o.running && !o.path.is_empty() && far < 4.0 {
                let &(tx, ty) = o.path.last()?;
                return Some((2.0 * o.x - tx as f32, 2.0 * o.y - ty as f32));
            }
        }
        None
    }

    /// Off, away from (fx, fy): a bird into the air.
    fn bolt(&mut self, i: usize, fx: f32, fy: f32) {
        self.ents[i].combat.provoked = false;
        let (x, y) = self.ents[i].tile();
        let (ex, ey) = (self.ents[i].x, self.ents[i].y);
        let a = (ey - fy).atan2(ex - fx);
        let flies = self.ents[i].mon().is_some_and(|m| m.flies);
        if !flies {
            if self.ents[i].running && self.ents[i].path.len() > 1 {
                return;
            }
            // some way, in a line that opens as they scatter
            let a = a + (self.rng.f() - 0.5) * 0.9;
            let (gx, gy) = (ex + a.cos() * 14.0, ey + a.sin() * 14.0);
            let mut path = vec![];
            let (mut cx, mut cy) = (x, y);
            for _ in 0..7 {
                let best = (DIRS.iter())
                    .filter(|&&(dx, dy)| {
                        self.map.can_step(cx, cy, dx, dy) && !self.map.guarded(cx + dx, cy + dy)
                    })
                    .map(|&(dx, dy)| (cx + dx, cy + dy))
                    .filter(|n| !path.contains(n))
                    .min_by(|p, q| {
                        let f = |n: &(i32, i32)| (n.0 as f32 - gx).hypot(n.1 as f32 - gy);
                        f(p).total_cmp(&f(q))
                    });
                let Some(n) = best else { break };
                path.push(n);
                (cx, cy) = n;
            }
            let e = &mut self.ents[i];
            if !path.is_empty() {
                e.path = path;
                e.running = true;
            }
            return;
        }
        for k in 0..12 {
            let a = a + (self.rng.f() - 0.5) * (0.6 + k as f32 * 0.3);
            let far = 9.0 + self.rng.f() * 7.0;
            let to = (
                (ex + a.cos() * far).round() as i32,
                (ey + a.sin() * far).round() as i32,
            );
            if !self.map.passable(to.0, to.1)
                || !self.map.reach[idx(to.0, to.1)]
                || !self.by_water(to.0, to.1, 3)
            {
                continue;
            }
            let (mut cx, mut cy) = (x, y);
            let mut path = vec![];
            while (cx, cy) != to {
                cx += (to.0 - cx).signum();
                cy += (to.1 - cy).signum();
                path.push((cx, cy));
            }
            let e = &mut self.ents[i];
            // (wherever they come down is home)
            e.home = to;
            e.path = path;
            e.running = true;
            return;
        }
    }

    fn by_water(&self, x: i32, y: i32, r: i32) -> bool {
        (-r..=r).any(|dy| (-r..=r).any(|dx| self.map.tile(x + dx, y + dy) == T_WATER))
    }

    /// Where a herd goes to drink: the nearest shore to its ground.
    fn water_of(&mut self, i: usize) -> Option<(i32, i32)> {
        let e = &self.ents[i];
        let (key, home) = (e.spawner, e.home);
        if let Some(&w) = self.safari.water.get(&key) {
            return w;
        }
        let mut best = None;
        for r in (2..36).step_by(2) {
            for k in 0..24 {
                let a = k as f32 / 24.0 * std::f32::consts::TAU;
                let (x, y) = (
                    home.0 + (a.cos() * r as f32) as i32,
                    home.1 + (a.sin() * r as f32) as i32,
                );
                if best.is_none()
                    && self.map.passable(x, y)
                    && self.map.reach[idx(x, y)]
                    && !self.map.guarded(x, y)
                    && self.map.tile(x, y) != T_BRIDGE
                    && self.by_water(x, y, 2)
                {
                    best = Some((x, y));
                }
            }
        }
        self.safari.water.insert(key, best);
        best
    }

    /// Nothing is the matter: a few steps after the others, and eat.
    fn graze_on(&mut self, i: usize) {
        if self.ents[i].ai_t > 0.0 {
            return;
        }
        let h = self.hour();
        let thirsty = DRINK.iter().any(|&(a, b)| (a..b).contains(&h));
        let (home, id) = (self.ents[i].home, self.ents[i].id);
        let bird = self.ents[i].mon().is_some_and(|m| m.flies);
        let at = if thirsty && !bird {
            self.water_of(i).unwrap_or(home)
        } else {
            home
        };
        // the herd's ground moves about a little as the day goes, and each
        // has its own place in it
        let slow = (self.time / 40.0).floor();
        let a = id as f32 * 2.4 + slow * 0.31;
        let r = 1.0 + (id % 5) as f32 * if bird { 0.6 } else { 0.95 };
        let sway = (slow * 0.7 + home.0 as f32).sin() * if thirsty { 0.5 } else { 4.0 };
        let to = (
            at.0 as f32 + a.cos() * r + sway,
            at.1 as f32 + a.sin() * r - sway * 0.6,
        );
        let far = self.ents[i].dist(to.0, to.1);
        if far > 1.6 {
            if let Some(s) = self.greedy_step(i, to.0, to.1, false) {
                if !self.map.guarded(s.0, s.1) {
                    self.ents[i].path.push(s);
                    // (a long way to go is gone at a walk, without stopping)
                    self.ents[i].ai_t = if far > 6.0 { 0.0 } else { self.rng.f() * 2.0 };
                    return;
                }
            }
        }
        self.ents[i].ai_t = 2.0 + self.rng.f() * 5.0;
        if self.rng.chance(0.3) {
            self.ents[i].dir8 = self.rng.range(0, 7) as u8;
        }
    }

    /// A lion's: sleep, choose, run, eat.
    fn lion_day(&mut self, i: usize, pd: f32) {
        let (id, now) = (self.ents[i].id, self.clock);
        if let Some(&until) = self.safari.still.get(&id) {
            if now < until {
                self.ents[i].path.truncate(1);
                self.ents[i].running = false;
                return;
            }
            self.safari.still.remove(&id);
        }
        let hungry = self.safari.fed.get(&id).is_none_or(|&t| t < now);
        let h = self.hour();
        let awake = h < 0.08 || h > 0.42;
        // after somebody
        if self.ents[i].chase != 0 {
            let game = (self.find(self.ents[i].chase)).filter(|&j| !self.ents[j].dead);
            if let (Some(j), true) = (game, self.ents[i].busy_t > 0.0) {
                let (tx, ty) = (self.ents[j].x, self.ents[j].y);
                let far = self.ents[i].dist(tx, ty);
                if far < 1.45 {
                    let name = self.ents[j].name.clone();
                    self.kill_mon(j, false);
                    self.ents[i].chase = 0;
                    self.ents[i].path.truncate(1);
                    if pd < 13.0 {
                        let me = cap(&self.ents[i].name);
                        self.msg(&format!("{me} brings down {name}."), C_SYS);
                        self.sfx_at(sfx::S_ROAR, i);
                    }
                    // the others of the pride come to it as well
                    let (x, y) = (self.ents[i].x, self.ents[i].y);
                    let pride: Vec<u32> = (self.ents.iter())
                        .filter(|e| {
                            !e.dead && e.mon().is_some_and(|m| hunts(m.id)) && e.dist(x, y) < 14.0
                        })
                        .map(|e| e.id)
                        .collect();
                    for p in pride {
                        self.safari
                            .fed
                            .insert(p, now + 260.0 + (p % 7) as f32 * 8.0);
                    }
                    self.safari.still.insert(id, now + 45.0);
                    return;
                }
                // low through the grass, until it is near enough to run
                self.ents[i].running = far < 6.5;
                if self.ents[i].path.is_empty() {
                    if let Some(s) = self.greedy_step(i, tx, ty, false) {
                        self.ents[i].path.push(s);
                    }
                }
                return;
            }
            self.ents[i].chase = 0;
            self.ents[i].running = false;
            // (it got away; there will be another)
            self.safari.fed.insert(id, now + 30.0);
            return;
        }
        if awake && hungry {
            let (x, y) = (self.ents[i].x, self.ents[i].y);
            let pick = (self.ents.iter())
                .filter(|e| !e.dead && e.mon().is_some_and(|m| prey(m.id)) && e.dist(x, y) < 17.0)
                .min_by(|a, b| a.dist(x, y).total_cmp(&b.dist(x, y)))
                .map(|e| e.id);
            if let Some(p) = pick {
                self.ents[i].chase = p;
                self.ents[i].busy_t = 22.0;
                return;
            }
        }
        if !self.ents[i].path.is_empty() {
            return;
        }
        self.ents[i].running = false;
        let home = self.ents[i].home;
        if self.ents[i].dist(home.0 as f32, home.1 as f32) > 5.0 || awake {
            self.graze_on(i);
        } else {
            self.safari
                .still
                .insert(id, now + 25.0 + self.rng.f() * 40.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_the_grass(id: &str) -> (Game, usize) {
        let mut g = Game::new(640);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let i = (g.ents.iter())
            .position(|e| e.mon().is_some_and(|m| m.id == id))
            .unwrap_or_else(|| panic!("no {id}"));
        (g, i)
    }

    #[test]
    fn every_beast_of_the_wilds_is_about() {
        let (g, _) = on_the_grass("zebra");
        for k in (crate::bake::wilds::KINDS.iter().copied()).filter(|k| !k.is_empty()) {
            let n = (g.ents.iter())
                .filter(|e| e.mon().is_some_and(|m| m.id == k))
                .count();
            assert!(n >= 1, "{k}: {n}");
            assert!(g
                .look_for(
                    g.ents
                        .iter()
                        .position(|e| e.mon().is_some_and(|m| m.id == k))
                        .unwrap()
                )
                .is_none());
        }
    }

    #[test]
    fn a_herd_runs_from_one_who_runs_at_it() {
        let (mut g, i) = on_the_grass("impala");
        let (x, y) = g.ents[i].tile();
        g.dev_tp(x + 2, y);
        let before = g.ents[i].dist(g.ents[0].x, g.ents[0].y);
        for _ in 0..90 {
            g.ents[i].turn = 1.0 / 30.0;
            g.clock += 1.0 / 30.0;
            let pd = g.ents[i].dist(g.ents[0].x, g.ents[0].y);
            let EK::Mon(m) = g.ents[i].k else { panic!() };
            assert!(g.safari_tick(i, m, pd, 1.0 / 30.0));
        }
        let after = g.ents[i].dist(g.ents[0].x, g.ents[0].y);
        assert!(after > before + 1.0, "{before} to {after}");
    }

    #[test]
    fn a_hungry_lion_brings_one_down_and_then_has_had_enough() {
        let (mut g, l) = on_the_grass("lioness");
        let z = (g.ents.iter())
            .position(|e| e.mon().is_some_and(|m| m.id == "zebra"))
            .unwrap();
        let (x, y) = g.ents[l].tile();
        g.time = crate::sim::DAY * 0.7;
        let spot = (DIRS.iter())
            .map(|&(dx, dy)| (x + dx, y + dy))
            .find(|&(x, y)| g.map.passable(x, y))
            .unwrap();
        (g.ents[z].x, g.ents[z].y) = (spot.0 as f32, spot.1 as f32);
        let (zid, lid) = (g.ents[z].id, g.ents[l].id);
        for _ in 0..200 {
            let l = g.find(lid).unwrap();
            g.clock += 0.1;
            let EK::Mon(m) = g.ents[l].k else { panic!() };
            g.safari_tick(l, m, 99.0, 0.1);
        }
        assert!(g.find(zid).is_none_or(|j| g.ents[j].dead), "it got away");
        assert!(g.safari.fed[&lid] > g.clock);
    }
}
