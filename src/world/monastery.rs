//! Greyveil Abbey, high in the southern range east of the old pass: a
//! cloister walled in by the mountain, where monks in grey shrouds keep
//! their silences and say strange things when they speak, and keep the
//! vineyards on the sunny slope below, and make a red wine there (some of
//! them rather too fond of it).
//!
//! - **The church** on the cloister's north side: soot-dark gothic stone,
//!   a spire, an altar between candles and benches down its aisle.
//! - **The cellar** beside it, where the cellarer sells the abbey's wine.
//! - **The cloister garth**: a well and herb beds in the middle, the
//!   wine barrels stacked by the gate.
//! - **The vineyards** on the terraces below the gate, rows of vines on
//!   their stakes, and a lane winding down to the road over the pass.
//!
//! Everything here draws on its own stream of chance, so the rest of a
//! seed's world comes out as it always has.

use super::*;

/// the cloister's floor: corner and size (the rock round it not included)
pub const ABBEY: (i32, i32, i32, i32) = (128, 181, 22, 12);
/// the vineyards on the slope below it: x0, y0, x1, y1
const VINES: (i32, i32, i32, i32) = (121, 197, 147, 205);

impl Map {
    /// In the abbey or its vineyards: guarded ground (the monks keep it,
    /// and nothing wild comes there).
    pub fn in_abbey(&self, x: i32, y: i32) -> bool {
        let (x0, y0, x1, y1) = self.abbey;
        x >= x0 && y >= y0 && x < x1 && y < y1
    }

    /// Greyveil Abbey: the cloister and its buildings, the monks, the
    /// vineyards and the lane down to the pass road.
    pub(super) fn monastery(&mut self, elev: &mut [f32], seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0xab_be7);
        let (x0, y0, w, h) = ABBEY;
        let (x1, y1) = (x0 + w, y0 + h);
        let gate = x0 + 11;

        // ---- the mountain closes round it, but for the gate
        for y in y0 - 6..y1 + 5 {
            for x in x0 - 6..x1 + 6 {
                if !inb(x, y) {
                    continue;
                }
                let dx = if x < x0 { x0 - x } else { (x - x1 + 1).max(0) };
                let dy = if y < y0 { y0 - y } else { (y - y1 + 1).max(0) };
                if dx == 0 && dy == 0 {
                    continue;
                }
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                let thick = 3.0 + vnoise(x as f32 / 3.0, y as f32 / 3.0, seed ^ 0xab) * 2.0;
                let i = idx(x, y);
                let gateway = y >= y1 && (gate - 1..=gate + 1).contains(&x);
                if d < thick && !gateway && !self.road[i] {
                    self.t[i] = T_MOUNT;
                    self.o[i] = O_NONE;
                    self.style[i] = 0;
                    elev[i] = elev[i].max(0.82);
                }
            }
        }
        // ---- the cloister: flagged walks round a green garth, high and level
        self.hew(elev, x0, y0, x1, y1, T_COBBLE, 0.67, false);
        self.hew(elev, x0 + 6, y0 + 8, x1 - 6, y1 - 1, T_GRASS, 0.67, false);
        // the way out, stepping down through the rock to the vineyards
        self.hew(elev, gate - 1, y1, gate + 2, y1 + 3, T_COBBLE, 0.6, true);

        // ---- the church, the cellar, the dormitory
        self.abbey_church(x0, y0, 12, 7);
        self.building(x0 + 13, y0, WALL_ABBEY, V_CELLARER);
        // the cellar's barrels and racks inside
        for (lx, ly) in [(1, 1), (2, 1), (1, 2)] {
            self.set_o(x0 + 13 + lx, y0 + ly, O_BARREL);
        }
        // the garth: a well and beds of herbs, flowers about it
        self.set_o(x0 + 11, y0 + 9, O_WELL);
        for (lx, ly, o) in [
            (7, 9, O_HERBS),
            (15, 9, O_HERBS),
            (8, 10, O_FLOWERS),
            (14, 10, O_FLOWERS),
            (9, 8, O_PLANT),
            (13, 8, O_PLANT),
        ] {
            self.set_o(x0 + lx, y0 + ly, o);
        }
        // the wine laid up by the gate, a cart for the barrels, candles
        for (lx, ly, o) in [
            (1, 9, O_BARREL),
            (2, 9, O_BARREL),
            (1, 10, O_BARREL),
            (3, 10, O_BARREL),
            (1, 11, O_BARREL),
            (2, 11, O_CRATE),
            (20, 9, O_BARREL),
            (20, 10, O_BARREL),
            (19, 11, O_SACKS),
            (5, 8, O_CANDLES),
            (17, 8, O_CANDLES),
        ] {
            self.set_o(x0 + lx, y0 + ly, o);
        }
        self.place(x0 + 4, y0 + 11, O_CART, true);
        // braziers either side of the gate
        self.set_o(gate - 2, y1 - 1, O_LAMP);
        self.set_o(gate + 2, y1 - 1, O_LAMP);

        // ---- the monks: in the cloister walks and the garth; two who have
        // been at the wine, by the barrels
        for (lx, ly) in [(6, 8), (16, 8), (10, 11), (12, 7), (18, 11)] {
            self.npcs.push((V_MONK, x0 + lx, y0 + ly));
        }
        for (lx, ly) in [(3, 9), (19, 10)] {
            self.npcs.push((V_DRUNKMONK, x0 + lx, y0 + ly));
        }
        self.npcs.push((V_CELLARER, x0 + 17, y0 + 3));

        // ---- the vineyards: rows of vines on the terraced slope below,
        // a gap through each for the lane and every few stakes to pass
        let (vx0, vy0, vx1, vy1) = VINES;
        for y in vy0..vy1 {
            for x in vx0..vx1 {
                let i = idx(x, y);
                if !inb(x, y) || self.t[i] == T_WATER || self.t[i] == T_MOUNT || self.road[i] {
                    continue;
                }
                // the slope falls away south from the gate in terraces
                elev[i] = elev[i].clamp(0.46, 0.6) - (y - vy0) as f32 * 0.004;
                let row = (y - vy0) % 2 == 1;
                let gap = (x - gate).abs() <= 1 || (x - vx0) % 9 == 4;
                if row && !gap {
                    self.t[i] = T_DIRT;
                    self.o[i] = O_VINE;
                    self.style[i] = (rng.range(0, 7) as u8) << 2;
                } else {
                    self.t[i] = T_GRASS;
                    if matches!(self.o[i], O_TREE | O_BUSH | O_BOULDER) {
                        self.o[i] = O_NONE;
                    }
                }
            }
        }
        // the lane down through the vines, and on to the road over the pass
        let lane = self.carve_road((gate, y1 + 2), (gate, vy1), seed ^ 0xab1);
        let pass = self
            .roads
            .iter()
            .flat_map(|r| r.tiles.iter().copied())
            .filter(|&(x, y)| (190..215).contains(&y) && (100..125).contains(&x))
            .min_by_key(|&(x, y)| (x - gate).pow(2) + (y - vy1).pow(2))
            .unwrap_or((118, 202));
        let _ = lane;
        self.carve_road((gate, vy1), pass, seed ^ 0xab2);
        // the vines stand clear of the lanes
        for i in 0..LAND_N {
            if self.road[i] && self.o[i] == O_VINE {
                self.o[i] = O_NONE;
            }
        }

        self.abbey = (vx0 - 1, y0 - 1, x1 + 1, vy1 + 1);
        self.pois.push(("Greyveil Abbey", gate, y0 + 9));
        self.pois.push(("The abbey's vineyards", gate - 8, vy0 + 3));
    }

    /// The abbey church: soot-dark gothic stone under a spire, the altar
    /// with its image between candles at the east end, benches down the
    /// aisle, a lectern and an old chest of books.
    fn abbey_church(&mut self, bx: i32, by: i32, w: i32, h: i32) {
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
        let items = [
            (back(5), O_STATUE),
            (back(4), O_CANDLES),
            (back(7), O_CANDLES),
            (back(1), O_SHELF),
            (back(10), O_HERBS),
            ((bx + 1, by + 3, false), O_DESK),
            ((bx + w - 2, by + 3, false), O_CHEST),
            ((bx + 2, by + 4, false), O_STOOL),
            ((bx + 3, by + 4, false), O_STOOL),
            ((bx + 8, by + 4, false), O_STOOL),
            ((bx + 9, by + 4, false), O_STOOL),
            ((bx + 2, by + 3, false), O_STOOL),
            ((bx + 9, by + 3, false), O_STOOL),
        ];
        for ((x, y, south), o) in items {
            self.place(x, y, o, south);
        }
        self.buildings.push(Building {
            x: bx,
            y: by,
            w,
            h,
            vendor: V_MONK,
            style: WALL_GOTHIC,
            floors: vec![],
            part_of: None,
        });
        // the abbot's lot: one who keeps to the altar
        self.npcs.push((V_MONK, door + 1, by + 2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The abbey stands walled in by the mountain, its monks at home, its
    /// vines below, and it can be walked to from the town.
    #[test]
    fn greyveil_abbey_stands_in_the_mountains_with_its_vineyards() {
        for seed in [1409u32, 7, 1997] {
            let mut m = generate(seed);
            let (x0, y0, w, h) = ABBEY;
            assert!(m.pois.iter().any(|p| p.0 == "Greyveil Abbey"));
            // high up: on the topmost level, rock behind it
            assert_eq!(m.level(x0 + 11, y0 + 9), 3, "seed {seed}");
            for x in x0..x0 + w {
                assert_eq!(m.tile(x, y0 - 1), T_MOUNT, "seed {seed}: rock at {x}");
            }
            let monks = m.npcs.iter().filter(|n| n.0 == V_MONK).count();
            let drunk = m.npcs.iter().filter(|n| n.0 == V_DRUNKMONK).count();
            assert!(monks >= 5 && drunk >= 2);
            let vines = (0..LAND_N).filter(|&i| m.o[i] == O_VINE).count();
            assert!(vines > 40, "seed {seed}: {vines} vines");
            let (_, cx, cy) = *m.npcs.iter().find(|n| n.0 == V_CELLARER).unwrap();
            let (sx, sy) = m.start;
            assert!(
                m.find_path_as(sx, sy, cx, cy, 1, PERSON).is_some(),
                "seed {seed}: the cellarer is cut off"
            );
            assert!(m.guarded(x0 + 11, y0 + 9) && m.guarded(x0 + 8, y0 + h + 9));
            assert!(m.spawns.iter().all(|s| !m.in_abbey(s.1, s.2)));
        }
    }
}
