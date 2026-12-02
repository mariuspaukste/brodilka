//! The Undercroft: what lies under Gloamhold's hatch. A realm of its own in
//! the dark band below the land, never lit by sun or moon: halls hewn from
//! the rock and joined by passages, walled in black granite, where the dead
//! and the spiders and worse keep house, and old strongboxes wait to be
//! found. The castle's hatch leads down to its first hall and a hatch there
//! leads back up (`game/under.rs`).
//!
//! It is made after the rest of the world from its own stream of chance,
//! in rows the land never used, so a seed's world is otherwise unchanged.
use super::*;

/// the rows it spans, first and one past the last (clear of the Void's
/// starry margin above row 420)
pub const UNDER_Y0: i32 = 401;
pub const UNDER_Y1: i32 = 419;

impl Map {
    /// In the Undercroft.
    pub fn in_under(&self, x: i32, y: i32) -> bool {
        inb(x, y) && (UNDER_Y0..UNDER_Y1).contains(&y)
    }

    /// Hew the Undercroft: halls in a chain from west to east, each joined
    /// to the next by a passage; its hatch in the first; spawners, and the
    /// places of its strongboxes.
    pub(super) fn undercroft(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x0dd_c0ff);
        let mut halls: Vec<(i32, i32, i32, i32)> = vec![];
        let mut x = 6;
        while x < W - 14 {
            let w = rng.range(6, 12);
            let h = rng.range(4, 9);
            let y = rng.range(UNDER_Y0 + 2, UNDER_Y1 - 2 - h);
            halls.push((x, y, w, h));
            x += w + rng.range(4, 9);
        }
        for &(x, y, w, h) in &halls {
            self.under_floor(x, y, x + w, y + h);
        }
        for k in 1..halls.len() {
            let (ax, ay, aw, ah) = halls[k - 1];
            let (bx, by, _, bh) = halls[k];
            let (sy, ey) = (ay + ah / 2, by + bh / 2);
            let mx = ax + aw + rng.range(1, 3);
            // east along the first's middle, then up or down, then on east
            self.under_floor(ax + aw - 1, sy, mx + 1, sy + 2);
            self.under_floor(mx, sy.min(ey), mx + 2, sy.max(ey) + 2);
            self.under_floor(mx, ey, bx + 1, ey + 2);
        }
        // granite round every floor
        for y in UNDER_Y0 - 1..=UNDER_Y1 {
            for x in 0..W {
                let i = idx(x, y);
                if self.t[i] != T_VOID {
                    continue;
                }
                let by_floor = DIRS
                    .iter()
                    .chain([(1, 1), (-1, -1), (1, -1), (-1, 1)].iter())
                    .any(|&(dx, dy)| inb(x + dx, y + dy) && self.t[idx(x + dx, y + dy)] == T_CAVE);
                if by_floor {
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_DWARF;
                }
            }
        }
        // its hatch, in the first hall's far corner
        let (hx, hy, _, _) = halls[0];
        let hatch = (hx + 1, hy + 1);
        self.o[idx(hatch.0, hatch.1)] = O_HATCH;
        self.under_hatch = hatch;
        // its dwellers: the dead, spiders, slimes, a troll or two, and in
        // the far halls a lich
        let n = halls.len();
        for (k, &(x, y, w, h)) in halls.iter().enumerate().skip(1) {
            let c = (x + w / 2, y + h / 2);
            let r = w.max(h) / 2 + 1;
            let mon = match (k * 7 + rng.range(0, 5) as usize) % 6 {
                0 | 1 => "skeleton",
                2 => "zombie",
                3 => "spider",
                4 => "slime",
                _ => "troll",
            };
            self.spawns.push((mon, c.0, c.1, r, 2 + (k % 2)));
            if k + 3 >= n {
                self.spawns.push(("lich", c.0, c.1, r, 1));
            }
            // a strongbox now and then, in a corner
            if k % 3 == 2 {
                self.under_chests.push((x + w - 2, y + 1));
            }
            // bones and skulls about
            for _ in 0..2 {
                let (bx, by) = (x + rng.range(1, w - 1), y + rng.range(1, h - 1));
                let i = idx(bx, by);
                if self.o[i] == O_NONE {
                    self.o[i] = if rng.chance(0.5) { O_BONES } else { O_SKULLS };
                }
            }
        }
        self.pois.push(("Undercroft", hatch.0 + 3, hatch.1 + 2));
        // and at its far end, a stair up into the old graveyard's crypt
        let (lx, ly, lw, _) = *halls.last().unwrap();
        let below = (lx + lw - 2, ly + 1);
        self.o[idx(below.0, below.1)] = O_HATCH;
        let grave = (124, 32);
        let above = (0..12)
            .flat_map(|r| (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]))
            .map(|(dx, dy)| (grave.0 + dx, grave.1 + dy))
            .find(|&(x, y)| {
                inb(x, y)
                    && self.realm(x, y) == R_NORTH
                    && self.o[idx(x, y)] == O_NONE
                    && self.passable(x, y)
                    && self.reach[idx(x, y)]
                    && [(1, 0), (0, 1)]
                        .iter()
                        .all(|&(dx, dy)| self.passable(x + dx, y + dy))
            })
            .unwrap_or(grave);
        self.o[idx(above.0, above.1)] = O_HATCH;
        self.crypt = (above, below);
        self.pois.push(("Crypt stair", above.0, above.1));
        for i in 0..N {
            let (x, y) = ((i % W as usize) as i32, (i / W as usize) as i32);
            if self.in_under(x, y) && self.t[i] == T_CAVE {
                self.reach[i] = !blocks(self.o[i]) || self.o[i] == O_HATCH;
            }
        }
    }

    fn under_floor(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0.max(UNDER_Y0)..y1.min(UNDER_Y1) {
            for x in x0.max(1)..x1.min(W - 1) {
                let i = idx(x, y);
                self.t[i] = T_CAVE;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.lv[i] = 0;
                self.ramp[i] = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_undercroft_is_hewn_and_walkable_from_its_hatch() {
        let mut m = generate(1997);
        let h = m.under_hatch;
        assert!(m.in_under(h.0, h.1));
        assert_eq!(m.obj(h.0, h.1), O_HATCH);
        assert_eq!(m.realm(h.0, h.1), R_UNDER);
        // every hall is reached from the hatch
        let w = Walker {
            fl: 0,
            doors: true,
            stairs: false,
            climb: false,
            sail: false,
        };
        let far = (0..N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .filter(|&(x, y)| m.in_under(x, y) && m.t[idx(x, y)] == T_CAVE && m.passable(x, y))
            .max_by_key(|p| p.0)
            .unwrap();
        assert!(far.0 > W / 2, "it runs east");
        assert!(m.find_path_as(h.0 + 1, h.1, far.0, far.1, 0, w).is_some());
        assert!(m.spawns.iter().any(|s| m.in_under(s.1, s.2)));
        assert!(!m.under_chests.is_empty());
        // the crypt stair: on the land by the graveyard, and in the last hall
        let (up, down) = m.crypt;
        assert_eq!(m.obj(up.0, up.1), O_HATCH);
        assert_eq!(m.realm(up.0, up.1), R_NORTH);
        assert_eq!(m.obj(down.0, down.1), O_HATCH);
        assert!(m
            .find_path_as(h.0 + 1, h.1, down.0 - 1, down.1, 1, w)
            .is_some());
    }
}
