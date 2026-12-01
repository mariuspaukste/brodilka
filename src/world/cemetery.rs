//! Hollowmere: a cemetery south-east of the town, between its south road
//! and the dragon's hills, by a dark little mere.
//!
//! - **The cemetery**: iron railings round rows of headstones and crosses,
//!   dead yews, a weeping statue or two, skulls turned up by the spade, and
//!   iron candle-stands lit on the older graves. An iron gate on the south
//!   side opens onto a lane down to the road; beasts can't open it, so
//!   nothing of the wild wanders in.
//! - **The old chapel** at the back: soot-black gothic stone (`WALL_GOTHIC`),
//!   buttressed, with tall pointed windows under a steep slate roof and a
//!   spire. Its altar is long cold; an old mage (`V_OLDMAGE`) lives in it
//!   among his books, skulls and candles, sells rare reagents and the great
//!   scrolls, and keeps the dead in their graves.
//!
//! Everything here draws on its own stream of chance, so the rest of a
//! seed's world comes out as it always has.

use super::*;

/// the cemetery's corner and size, its railings included
pub const HOLLOW: (i32, i32, i32, i32) = (111, 97, 21, 18);

/// the chapel's corner (from the cemetery's) and its size
const CHAPEL: (i32, i32, i32, i32) = (9, 1, 10, 8);

impl Map {
    /// Inside Hollowmere's railings.
    pub fn in_hollow(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = HOLLOW;
        x >= x0 && y >= y0 && x < x0 + w && y < y0 + h
    }

    /// Hollowmere: the cemetery, its chapel and old mage, and the lane to it.
    pub(super) fn cemetery(&mut self, elev: &mut [f32], seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x6a7e_0b0e);
        let (x0, y0, w, h) = HOLLOW;
        let (x1, y1) = (x0 + w - 1, y0 + h - 1);

        // ---- the ground: level, bare earth and rank grass, nothing standing
        for y in y0 - 1..=y1 + 1 {
            for x in x0 - 1..=x1 + 1 {
                if !inb(x, y) {
                    continue;
                }
                let i = idx(x, y);
                self.t[i] = if rng.f() < 0.45 { T_DIRT } else { T_GRASS };
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.road[i] = false;
                self.ramp[i] = false;
                elev[i] = 0.5;
            }
        }

        // ---- the railings, and the gate on the south side
        let gate = x0 + 5;
        for x in x0..=x1 {
            for y in [y0, y1] {
                self.set_o(x, y, O_FENCE);
            }
        }
        for y in y0..=y1 {
            for x in [x0, x1] {
                self.set_o(x, y, O_FENCE);
            }
        }
        for gx in [gate - 1, gate] {
            self.set_o(gx, y1, O_NONE);
            self.set_door(gx, y1);
        }

        // ---- the chapel
        let (cx, cy, cw, ch) = CHAPEL;
        let (bx, by) = (x0 + cx, y0 + cy);
        self.chapel(bx, by, cw, ch);
        let door = bx + cw / 2 - 1;

        // ---- the path: cobbles from the gate north, then east to the
        // chapel's door, a lantern either side of its step
        let path = |x: i32, y: i32| {
            ((x == gate - 1 || x == gate) && y > y0 + 10 && y < y1)
                || ((y == y0 + 10 || y == y0 + 11) && x >= gate - 1 && x <= door + 1)
                || ((x == door || x == door + 1) && y > by + ch - 1 && y <= y0 + 11)
        };
        for y in y0 + 1..y1 {
            for x in x0 + 1..x1 {
                if path(x, y) {
                    self.t[idx(x, y)] = T_COBBLE;
                }
            }
        }
        self.set_o(door - 1, by + ch, O_LAMP);
        self.set_o(door + 2, by + ch, O_LAMP);

        // ---- the graves: rows west of the chapel and across the south,
        // clear of the path and a step off the chapel's walls
        let near_chapel =
            |x: i32, y: i32| x >= bx - 1 && x <= bx + cw && y >= by - 1 && y <= by + ch;
        let mut plots = vec![];
        for y in (y0 + 2..y1 - 1).step_by(2) {
            for x in (x0 + 2..x1 - 1).step_by(2) {
                if !path(x, y) && !path(x, y + 1) && !path(x + 1, y) && !near_chapel(x, y) {
                    plots.push((x, y));
                }
            }
        }
        for &(x, y) in &plots {
            let r = rng.f();
            let o = if r < 0.07 {
                // a dead yew
                self.style[idx(x, y)] = 1;
                O_TREE
            } else if r < 0.12 {
                O_STATUE
            } else if r < 0.2 {
                O_CANDLES
            } else if r < 0.24 {
                O_SKULLS
            } else if r < 0.3 {
                O_NONE
            } else {
                O_GRAVE
            };
            self.set_o(x, y, o);
        }
        // bones turned up between the rows, a dead tree or two in the corners
        for _ in 0..6 {
            let (x, y) = (rng.range(x0 + 1, x1 - 1), rng.range(y0 + 1, y1 - 1));
            if self.obj(x, y) == O_NONE && !path(x, y) && !near_chapel(x, y) {
                self.set_o(x, y, O_BONES);
            }
        }
        for (x, y) in [(x0 + 1, y0 + 1), (x1 - 1, y1 - 1)] {
            self.set_o(x, y, O_TREE);
            self.style[idx(x, y)] = 1;
        }

        // ---- outside: a lamp either side of the gate, crooked dead trees
        // about the railings, and the lane down to the road south of the town
        for x in [gate - 2, gate + 1] {
            self.set_o(x, y1 + 1, O_LAMP);
        }
        for y in y0 - 4..=y1 + 4 {
            for x in x0 - 4..=x1 + 4 {
                if !inb(x, y) || self.in_hollow(x, y) {
                    continue;
                }
                let i = idx(x, y);
                if self.o[i] == O_TREE {
                    self.style[i] = 1;
                }
            }
        }
        let lane = (gate, y1 + 1);
        let road = self
            .roads
            .iter()
            .find(|r| r.to == "lair")
            .and_then(|r| {
                r.tiles
                    .iter()
                    .copied()
                    .min_by_key(|&(x, y)| (x - lane.0).pow(2) + (y - lane.1).pow(2))
            })
            .unwrap_or((106, 117));
        self.carve_road((lane.0, lane.1 + 1), road, seed ^ 71);
        for gx in [gate - 1, gate] {
            let i = idx(gx, y1 + 1);
            self.road[i] = true;
            self.t[i] = T_DIRT;
        }

        self.pois.push(("Hollowmere", x0 + w / 2, y0 + h / 2));
        self.pois.push(("Old chapel", bx + cw / 2, by + ch / 2));
    }

    /// The old chapel: a nave of gothic stone `w`×`h` with its door in the
    /// middle of the south wall. The altar stands at the back under the old
    /// saint's statue between candles; the old mage has filled the rest
    /// with his books, skulls, jars and brews, and sleeps in a corner.
    fn chapel(&mut self, bx: i32, by: i32, w: i32, h: i32) {
        for y in by..by + h {
            for x in bx..bx + w {
                let edge = x == bx || x == bx + w - 1 || y == by || y == by + h - 1;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = WALL_GOTHIC;
            }
        }
        let door = bx + w / 2 - 1;
        self.set_door(door, by + h - 1);
        self.set_door(door + 1, by + h - 1);
        let back = |x: i32| (bx + x, by + 1, true);
        let side = |y: i32| (bx + 1, by + y, false);
        let right = |y: i32| (bx + w - 2, by + y, false);
        let items = [
            // the altar: the saint between candles, facing the door
            (back(4), O_STATUE),
            (back(3), O_CANDLES),
            (back(6), O_CANDLES),
            // the mage's books and things
            (back(1), O_SHELF),
            (back(2), O_SHELF),
            (back(5), O_SKULLS),
            (back(7), O_BED),
            (back(8), O_HERBS),
            (side(3), O_DESK),
            (side(4), O_ORRERY),
            (side(5), O_SHELF),
            (right(3), O_CHEST),
            (right(4), O_CAULDRON),
            (right(5), O_JARS),
            // candle-stands down the aisle
            ((door - 2, by + 4, false), O_CANDLES),
            ((door + 3, by + 4, false), O_CANDLES),
        ];
        for ((x, y, south), o) in items {
            self.place(x, y, o, south);
        }
        self.buildings.push(Building {
            x: bx,
            y: by,
            w,
            h,
            vendor: V_OLDMAGE,
            style: WALL_GOTHIC,
            floors: vec![],
            part_of: None,
        });
        self.npcs.push((V_OLDMAGE, door, by + 3));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cemetery is railed in with its graves, the chapel stands in it
    /// with the old mage at home, and both can be walked to from the town
    /// through the gate.
    #[test]
    fn hollowmere_is_railed_in_and_reachable() {
        for seed in [1409u32, 7, 99, 1997] {
            let mut m = generate(seed);
            let (x0, y0, w, h) = HOLLOW;
            assert!(m.pois.iter().any(|p| p.0 == "Hollowmere"));
            // railings all round but for the gate
            let gates = (x0..x0 + w)
                .filter(|&x| m.obj(x, y0 + h - 1) == O_DOOR)
                .count();
            assert_eq!(gates, 2, "seed {seed}");
            for x in x0..x0 + w {
                assert_eq!(m.obj(x, y0), O_FENCE, "seed {seed}: {x}");
            }
            for y in y0..y0 + h {
                assert_eq!(m.obj(x0, y), O_FENCE, "seed {seed}: {y}");
                assert_eq!(m.obj(x0 + w - 1, y), O_FENCE, "seed {seed}: {y}");
            }
            let graves = (y0..y0 + h)
                .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
                .filter(|&(x, y)| m.obj(x, y) == O_GRAVE)
                .count();
            assert!(graves >= 20, "seed {seed}: only {graves} graves");
            // the chapel, and its old mage at home in it
            let b = m
                .buildings
                .iter()
                .find(|b| b.style == WALL_GOTHIC)
                .expect("chapel");
            assert!(m.in_hollow(b.x, b.y) && m.in_hollow(b.x + b.w - 1, b.y + b.h - 1));
            let (_, mx, my) = *m.npcs.iter().find(|n| n.0 == V_OLDMAGE).expect("mage");
            assert!(b.contains(mx, my) && m.passable(mx, my));
            // walk there from the town: through the gate and the chapel door
            let (sx, sy) = m.start;
            assert!(
                m.find_path_as(sx, sy, mx, my, 1, PERSON).is_some(),
                "seed {seed}: the old mage is cut off"
            );
            // nothing of the wild spawns inside
            assert!(m.spawns.iter().all(|s| !m.in_hollow(s.1, s.2)));
        }
    }
}
