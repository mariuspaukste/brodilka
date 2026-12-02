//! Sea serpents: out on open water, away from any shore, the player in a
//! boat may draw one up. It breaks the water a little way off and comes at
//! the boat; it swims and cannot leave the water, and once the player is
//! ashore and gone it sinks back into the deep.
use super::*;

/// the spawner mark of a serpent (no site of the wild owns them)
pub const SERPENT: i32 = -20;

impl Game {
    /// Open water about (x, y): nothing but sea within `r`.
    fn open_sea(&self, x: i32, y: i32, r: i32) -> bool {
        (-r..=r).all(|dy| {
            (-r..=r).all(|dx| inb(x + dx, y + dy) && self.map.tile(x + dx, y + dy) == T_WATER)
        })
    }

    pub(crate) fn serpent_tick(&mut self, dt: f32) {
        // ashore: those left behind sink back into the deep
        if !self.pl.sailing {
            let (px, py) = (self.ents[0].x, self.ents[0].y);
            for e in self.ents.iter_mut().skip(1) {
                if e.spawner == SERPENT && !e.dead && e.dist(px, py) > 18.0 {
                    e.dead = true;
                }
            }
            return;
        }
        self.pl.serpent_t -= dt;
        if self.pl.serpent_t > 0.0 {
            return;
        }
        self.pl.serpent_t = 30.0 + self.rng.f() * 40.0;
        let (px, py) = self.ents[0].tile();
        let realm = self.map.realm(px, py);
        let n = self
            .ents
            .iter()
            .filter(|e| e.spawner == SERPENT && !e.dead)
            .count();
        if n >= 2 || realm == R_VOID || !self.open_sea(px, py, 3) || !self.rng.chance(0.5) {
            return;
        }
        let mut spots = vec![];
        for _ in 0..80 {
            let (x, y) = (px + self.rng.range(-10, 11), py + self.rng.range(-10, 11));
            let d = (x - px).abs().max((y - py).abs());
            if (6..=10).contains(&d) && self.map.realm(x, y) == realm && self.open_sea(x, y, 1) {
                spots.push((x, y));
            }
        }
        let Some(&at) = (!spots.is_empty()).then(|| self.rng.pick(&spots)) else {
            return;
        };
        let mi = mon_idx("seaserpent");
        let id = self.nid();
        let mut e = Ent::new(
            id,
            EK::Mon(mi),
            MONS[mi].name.to_string(),
            at.0,
            at.1,
            MONS[mi].hp,
        );
        e.spawner = SERPENT;
        e.combat.target = self.ents[0].id;
        e.combat.provoked = true;
        self.ents.push(e);
        self.sfx(sfx::S_HISS, at.0 as f32, at.1 as f32);
        self.msg(
            &format!(
                "Something long and dark breaks the water to the {}!",
                self.compass_to(at)
            ),
            C_WARN,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serpents_rise_on_open_water_and_sink_when_left() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        // somewhere well out at sea in the North
        let mut sea = None;
        'f: for y in 0..H {
            for x in 0..W {
                if g.map.realm(x, y) == R_NORTH && g.open_sea(x, y, 5) {
                    sea = Some((x, y));
                    break 'f;
                }
            }
        }
        let (x, y) = sea.expect("open sea");
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        g.pl.sailing = true;
        for _ in 0..40 {
            g.pl.serpent_t = 0.0;
            g.serpent_tick(0.1);
        }
        let s: Vec<usize> = (0..g.ents.len())
            .filter(|&i| g.ents[i].spawner == SERPENT)
            .collect();
        assert!(!s.is_empty(), "a serpent rises");
        assert!(s.len() <= 2);
        let i = s[0];
        let (ex, ey) = g.ents[i].tile();
        assert_eq!(g.map.tile(ex, ey), T_WATER);
        // it swims: it may only take to the water
        let w = g.walker(i);
        assert!(w.sail);
        // ashore and away, it sinks
        g.pl.sailing = false;
        g.ents[0].x = g.map.start.0 as f32;
        g.ents[0].y = g.map.start.1 as f32;
        g.serpent_tick(0.1);
        assert!(g.ents[i].dead);
    }
}
