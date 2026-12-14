//! Castle Morvaine: the vampire's castle on a dead heath south of the town,
//! between the farms and the dragon's hills.
//!
//! A curtain wall of black stone with round towers under black slate, a
//! gatehouse on the east; inside, the keep where Count Vharos keeps his
//! throne, and a courtyard gone to ruin: a little graveyard of his get, dead
//! trees, bones and skulls in the grass, candles burning for no one, two
//! gargoyles watching the path, and a well that is not for water. Nobody
//! keeps the peace here. The heath about it is dead, its trees bare.
//!
//! Its own stream of chance, so the rest of a seed's world comes out as it
//! always has.

use super::*;

/// the castle's corner and size, its walls included
pub const MORV: (i32, i32, i32, i32) = (94, 138, 24, 20);
/// where the Count stands before his throne, from the castle's corner
pub const THRONE: (i32, i32) = (9, 3);

impl Map {
    /// Within Morvaine's walls.
    pub fn in_morv(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = MORV;
        x >= x0 && y >= y0 && x < x0 + w && y < y0 + h
    }

    /// On the dead heath about it (the walls and a few steps round).
    pub fn near_morv(&self, x: i32, y: i32, r: i32) -> bool {
        let (x0, y0, w, h) = MORV;
        x >= x0 - r && y >= y0 - r && x < x0 + w + r && y < y0 + h + r
    }

    /// Castle Morvaine: the heath, the walls and towers, the keep, the
    /// ruined courtyard, and the lane to the road.
    pub(super) fn morvaine(&mut self, elev: &mut [f32], seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x0d4a_c11a);
        let (x0, y0, w, h) = MORV;
        let (x1, y1) = (x0 + w - 1, y0 + h - 1);
        let gy = y0 + 9;

        // ---- the heath: level dead ground under the castle, the trees about
        // it bare, the land cleared raggedly a few steps round
        for y in y0 - 7..=y1 + 7 {
            for x in x0 - 7..=x1 + 7 {
                if !inb(x, y) {
                    continue;
                }
                let i = idx(x, y);
                let d = (x0 - x).max(x - x1).max(y0 - y).max(y - y1);
                if d <= 1 {
                    self.t[i] = if d <= 0 || rng.f() < 0.5 {
                        T_DIRT
                    } else {
                        T_GRASS
                    };
                    self.o[i] = O_NONE;
                    self.style[i] = 0;
                    self.road[i] = false;
                    self.ramp[i] = false;
                    elev[i] = 0.5;
                } else {
                    if self.t[i] == T_WATER || self.t[i] == T_MOUNT {
                        self.t[i] = T_DIRT;
                        self.o[i] = O_NONE;
                        elev[i] = 0.5;
                    }
                    if matches!(self.o[i], O_TREE | O_BUSH)
                        && (d <= 3 || rng.f() < 0.6 - d as f32 * 0.06)
                    {
                        self.o[i] = if rng.f() < 0.25 { O_BONES } else { O_NONE };
                    }
                    if self.o[i] == O_TREE {
                        // bare and dead
                        self.style[i] = 1;
                    }
                    if self.t[i] == T_GRASS && rng.f() < 0.45 {
                        self.t[i] = T_DIRT;
                    }
                }
            }
        }
        // a few dead trees standing on the heath
        for _ in 0..10 {
            let (x, y) = (rng.range(x0 - 6, x1 + 6), rng.range(y0 - 6, y1 + 6));
            let d = (x0 - x).max(x - x1).max(y0 - y).max(y - y1);
            if d >= 3 && inb(x, y) && self.o[idx(x, y)] == O_NONE && !self.road[idx(x, y)] {
                self.o[idx(x, y)] = O_TREE;
                self.style[idx(x, y)] = 1;
            }
        }
        // the courtyard: bare earth and a little dead grass
        for y in y0 + 1..y1 {
            for x in x0 + 1..x1 {
                self.t[idx(x, y)] = if rng.f() < 0.3 { T_GRASS } else { T_DIRT };
            }
        }

        // ---- the walls, the towers, the gatehouse on the east
        self.castle_wall((x0, y0), (x1, y0));
        self.castle_wall((x0, y1), (x1, y1));
        self.castle_wall((x0, y0), (x0, y1));
        self.castle_wall((x1, y0), (x1, gy - 1));
        self.castle_wall((x1, gy + 2), (x1, y1));
        for (tx, ty) in [(x0, y0), (x1 - 2, y0), (x0, y1 - 2), (x1 - 2, y1 - 2)] {
            self.tower(tx, ty, 3);
        }
        for (tx, ty) in [(x1 - 1, gy - 2), (x1 - 1, gy + 2)] {
            self.tower(tx, ty, 2);
        }
        for y in gy..gy + 2 {
            self.t[idx(x1, y)] = T_COBBLE;
        }

        // ---- the keep, its back to the north wall: the Count's hall (he is
        // no NPC: `game/vampire.rs` raises him before his throne)
        let (kx, ky) = (x0 + 4, y0 + 1);
        self.keep_styled(kx, ky, V_CASTELLAN, WALL_TOWER);
        self.npcs.pop();
        let kdoor = kx + 6;

        // ---- the path from the gate to the keep's step
        let mut path = vec![];
        for x in kdoor - 1..x1 {
            path.push((x, gy + 1));
        }
        for x in [kdoor - 1, kdoor, x1 - 3, x1 - 2, x1 - 1] {
            path.push((x, gy));
        }
        for (x, y) in path {
            let i = idx(x, y);
            if self.o[i] == O_NONE && self.t[i] != T_FLOOR {
                self.t[i] = T_COBBLE;
            }
        }

        // ---- the courtyard gone to ruin: the graveyard of his get south of
        // the path, candles for no one, bones, the gargoyles, the well
        for row in [gy + 4, gy + 6, gy + 8] {
            for x in (x0 + 2..x0 + 14).step_by(2) {
                if row < y1 && self.obj(x, row) == O_NONE {
                    let o = if rng.f() < 0.12 { O_SKULLS } else { O_GRAVE };
                    self.set_o(x, row, o);
                }
            }
        }
        let things: [(i32, i32, u8); 14] = [
            (x0 + 1, gy + 3, O_CANDLES),
            (x0 + 14, gy + 7, O_CANDLES),
            (x0 + 7, y1 - 1, O_CANDLES),
            (x1 - 5, gy + 3, O_STATUE),
            (x1 - 8, gy + 3, O_STATUE),
            (x1 - 3, y1 - 3, O_WELL),
            (x0 + 1, y0 + 4, O_CAULDRON),
            (x0 + 1, y0 + 6, O_BONES),
            (x1 - 1, y0 + 4, O_SKULLS),
            (x1 - 1, y0 + 6, O_BARREL),
            (x1 - 6, y1 - 1, O_BONES),
            (x1 - 2, gy - 1, O_LAMP),
            (x1 - 2, gy + 2, O_LAMP),
            (x0 + 16, y1 - 2, O_BONES),
        ];
        for (x, y, o) in things {
            self.set_o(x, y, o);
        }
        for (x, y) in [(x0 + 1, y1 - 1), (x1 - 4, y0 + 5)] {
            if self.obj(x, y) == O_NONE {
                self.set_o(x, y, O_TREE);
                self.style[idx(x, y)] = 1;
            }
        }

        // ---- outside: lamps either side of the gate, and the lane east to
        // the nearest road
        self.set_o(x1 + 1, gy - 1, O_LAMP);
        self.set_o(x1 + 1, gy + 2, O_LAMP);
        let lane = (x1 + 1, gy);
        let road = self
            .roads
            .iter()
            .flat_map(|r| r.tiles.iter().copied())
            .filter(|&(x, y)| !self.near_morv(x, y, 2) && self.realm(x, y) == R_NORTH)
            .min_by_key(|&(x, y)| (x - lane.0).pow(2) + (y - lane.1).pow(2))
            .unwrap_or((128, gy));
        self.carve_road(lane, road, seed ^ 0x6d);
        for y in gy..gy + 2 {
            let i = idx(x1 + 1, y);
            self.road[i] = true;
            self.o[i] = O_NONE;
        }

        self.pois.push(("Castle Morvaine", x0 + w / 2, y0 + h / 2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The castle stands walled on its heath, its gate opens on a lane to
    /// the road, its courtyard and its keep can be walked to from the town.
    #[test]
    fn morvaine_stands_on_its_heath_and_is_reachable() {
        for seed in [1409u32, 7, 99, 1997] {
            let mut m = generate(seed);
            let (x0, y0, w, h) = MORV;
            assert!(m.pois.iter().any(|p| p.0 == "Castle Morvaine"));
            assert_eq!(m.realm(x0, y0), R_NORTH, "seed {seed}");
            for x in x0..x0 + w {
                assert_eq!(m.obj(x, y0), O_WALL, "seed {seed}: {x}");
                assert_eq!(m.obj(x, y0 + h - 1), O_WALL, "seed {seed}: {x}");
            }
            let gaps = (y0..y0 + h)
                .filter(|&y| m.obj(x0 + w - 1, y) != O_WALL)
                .count();
            assert_eq!(gaps, 2, "seed {seed}");
            let (tx, ty) = (x0 + THRONE.0, y0 + THRONE.1);
            assert!(m.passable(tx, ty), "seed {seed}: before the throne");
            assert_eq!(m.obj(tx, ty - 1), O_THRONE, "seed {seed}");
            let (sx, sy) = m.start;
            assert!(
                m.find_path_as(sx, sy, tx, ty, 0, PERSON).is_some(),
                "seed {seed}: the throne is cut off"
            );
            let graves = (y0..y0 + h)
                .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
                .filter(|&(x, y)| m.obj(x, y) == O_GRAVE)
                .count();
            assert!(graves >= 10, "seed {seed}: {graves} graves");
            assert!(!m.guarded(x0 + w / 2, y0 + h / 2));
            assert!(m
                .roads
                .iter()
                .all(|r| r.tiles.iter().all(|&(x, y)| !m.in_morv(x, y))));
            // nothing else built over it
            assert!(m
                .buildings
                .iter()
                .filter(|b| m.in_morv(b.x, b.y))
                .all(|b| b.style == WALL_TOWER));
        }
    }
}
