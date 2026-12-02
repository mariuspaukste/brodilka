//! Camping, as in Ultima Online: use logs from the pack, out of doors, to
//! kindle a campfire on the ground beside the player. It burns about five
//! minutes: it lights the dark round about (and the mist by night), and fish
//! can be cooked over it. The skill decides whether the kindling takes, and
//! rises with use; a log is spent on each fire that takes.
use super::*;

/// Seconds a campfire burns.
pub const BURN: f32 = 300.0;

impl Game {
    pub fn kindle_chance(&self) -> f32 {
        ((self.pl.skills[CAMPING] + 400) as f32 / 700.0).clamp(0.2, 0.97)
    }

    /// Logs used from the pack: a campfire beside the player.
    pub(crate) fn kindle(&mut self) {
        if self.pl.ghost || self.pl.sailing {
            return;
        }
        let (px, py) = self.ents[0].tile();
        if self.ents[0].fl > 0 || self.map.building_at(px, py).is_some() {
            self.msg("Thou canst not light a campfire indoors.", C_WARN);
            return;
        }
        if self.pl.fires.len() >= 2 {
            self.msg("Thou hast fires enough burning.", C_WARN);
            return;
        }
        // a patch of open ground beside the player, the way they face first
        let face = DIRS[self.ents[0].dir8 as usize % 8];
        let mut spots = vec![(px + face.0, py + face.1)];
        spots.extend(DIRS.iter().map(|d| (px + d.0, py + d.1)));
        let spot = spots.into_iter().find(|&(x, y)| {
            self.map.outdoors(x, y)
                && self.map.obj(x, y) == O_NONE
                && matches!(self.map.tile(x, y), T_GRASS | T_DIRT | T_SAND | T_CAVE)
                && !self.map.road[idx(x, y)]
                && !self.map.gates.contains(&(x, y))
                && !self.ents.iter().any(|e| !e.dead && e.tile() == (x, y))
        });
        let Some((x, y)) = spot else {
            self.msg("There is no bare ground here to build a fire on.", C_WARN);
            return;
        };
        let chance = self.kindle_chance();
        self.gain(CAMPING, chance < 0.95);
        if !self.rng.chance(chance) {
            self.msg("You fail to ignite the campfire.", C_WARN);
            return;
        }
        if !self.pl.take(item_idx("logs"), 1) {
            return;
        }
        let i = idx(x, y);
        self.map.o[i] = O_FIRE;
        self.map.reach[i] = false;
        self.pl.fires.push((x, y, BURN));
        self.sfx(sfx::S_CHOP, x as f32, y as f32);
        self.msg(
            "The fire is lit. Cook thy fish over it, and warm thy hands.",
            C_GOOD,
        );
        self.touch_ui();
    }

    /// The campfires burn down.
    pub(crate) fn fire_tick(&mut self, dt: f32) {
        if self.pl.fires.is_empty() {
            return;
        }
        for f in self.pl.fires.iter_mut() {
            f.2 -= dt;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let out: Vec<(i32, i32, f32)> = self
            .pl
            .fires
            .iter()
            .copied()
            .filter(|f| f.2 <= 0.0)
            .collect();
        self.pl.fires.retain(|f| f.2 > 0.0);
        for (x, y, _) in out {
            let i = idx(x, y);
            if self.map.o[i] == O_FIRE {
                self.map.o[i] = O_NONE;
                self.map.reach[i] = true;
            }
            if self.ents[0].dist(x as f32, y as f32) < 12.0 {
                let _ = (px, py);
                self.msg("The campfire burns down to ashes.", C_SYS);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_campfire_lit_cooks_and_burns_out() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "woodsman", [0, 0, 0]);
        // out of the town, on open ground
        let (x, y) = (0..crate::world::N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .filter(|&(_, y)| y > 100 && y < 200)
            .find(|&(x, y)| {
                (-2..=2).all(|d| {
                    g.map.outdoors(x + d, y)
                        && g.map.obj(x + d, y) == O_NONE
                        && g.map.tile(x + d, y) == T_GRASS
                        && !g.map.road[idx(x + d, y)]
                })
            })
            .expect("open grass");
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        g.pl.skills[CAMPING] = 1000;
        g.pl.add(Item::new(item_idx("logs"), 5));
        let logs = g.pl.count(item_idx("logs"));
        for _ in 0..5 {
            if g.pl.fires.is_empty() {
                g.kindle();
            }
        }
        assert_eq!(g.pl.fires.len(), 1);
        // the pack offers each usable thing a button
        for id in ["boat", "deed", "tmap", "f_chair"] {
            g.pl.add(Item::new(item_idx(id), 1));
        }
        g.win = Win::Pack;
        let j = g.ui_json();
        for b in ["Launch", "Build", "Read", "Kindle", "Set down"] {
            assert!(j.contains(b), "a {b} button");
        }
        assert_eq!(g.pl.count(item_idx("logs")), logs - 1);
        assert!(g.near_fire(), "a fire to cook by");
        let (fx, fy, _) = g.pl.fires[0];
        assert_eq!(g.map.obj(fx, fy), O_FIRE);
        g.fire_tick(BURN + 1.0);
        assert_eq!(g.map.obj(fx, fy), O_NONE, "burnt out");
        assert!(g.pl.fires.is_empty());
    }
}
