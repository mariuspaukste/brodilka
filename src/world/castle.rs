//! Gloamhold: a small castle in a clearing of the deep wood north of the
//! elves' golden trees, a short lane off their road.
//!
//! A ring of battlemented curtain wall with a round of towers at its
//! corners and a gatehouse on the east; inside, a keep where the castellan
//! sits in the hall, and a courtyard kept just so: a tidy garden before the
//! keep, a feast laid out on a long table with nobody at it, candles lit in
//! broad day, a row of statues all facing the gate, a well that is not for
//! water.
//!
//! Its folk (`V_ODDFOLK`) all look alike, stand about smiling, turn to
//! watch whoever comes in, and say things that are not right. Nobody keeps
//! the peace here, and the wood's beasts can walk in at the gate.
//!
//! Everything here draws on its own stream of chance, so the rest of a
//! seed's world comes out as it always has.

use super::*;

/// the castle's corner and size, its walls included
/// where the hatch lies in the keep's floor, from the castle's corner
pub const HATCH: (i32, i32) = (5, 7);
pub const GLOAM: (i32, i32, i32, i32) = (171, 162, 20, 16);

impl Map {
    /// On a round tower (one of `turrets`).
    pub fn in_turret(&self, x: i32, y: i32) -> bool {
        self.turrets
            .iter()
            .any(|&(tx, ty, n)| x >= tx && y >= ty && x < tx + n && y < ty + n)
    }

    /// Within Gloamhold's walls.
    pub fn in_gloam(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = GLOAM;
        x >= x0 && y >= y0 && x < x0 + w && y < y0 + h
    }

    /// Gloamhold: the clearing, the walls and towers, the keep, the
    /// courtyard and its folk, and the lane to the road.
    pub(super) fn gloamhold(&mut self, elev: &mut [f32], seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x0610_a3d0);
        let (x0, y0, w, h) = GLOAM;
        let (x1, y1) = (x0 + w - 1, y0 + h - 1);
        // the gate's rows on the east wall
        let gy = y0 + 9;

        // ---- the clearing: level ground under the castle, the wood cut
        // back raggedly a few steps round it
        for y in y0 - 6..=y1 + 6 {
            for x in x0 - 6..=x1 + 6 {
                if !inb(x, y) || self.in_elf(x, y) {
                    continue;
                }
                let i = idx(x, y);
                let d = (x0 - x).max(x - x1).max(y0 - y).max(y - y1);
                if d <= 1 {
                    self.t[i] = if d <= 0 { T_DIRT } else { T_GRASS };
                    self.o[i] = O_NONE;
                    self.style[i] = 0;
                    self.road[i] = false;
                    self.ramp[i] = false;
                    elev[i] = 0.5;
                } else if matches!(self.o[i], O_TREE | O_BUSH | O_BOULDER)
                    && (d <= 3 || rng.f() < 0.5 - d as f32 * 0.07)
                {
                    self.o[i] = if d > 2 && rng.f() < 0.3 {
                        O_MUSHROOM
                    } else {
                        O_NONE
                    };
                }
            }
        }
        // the courtyard: trodden earth and grass
        for y in y0 + 1..y1 {
            for x in x0 + 1..x1 {
                self.t[idx(x, y)] = if rng.f() < 0.55 { T_GRASS } else { T_DIRT };
            }
        }

        // ---- the walls: the curtain with a gap for the gate, a tower at
        // each corner, a pair of towers over the gate
        self.castle_wall((x0, y0), (x1, y0));
        self.castle_wall((x0, y1), (x1, y1));
        self.castle_wall((x0, y0), (x0, y1));
        self.castle_wall((x1, y0), (x1, gy - 1));
        self.castle_wall((x1, gy + 2), (x1, y1));
        // (round, under conical roofs: `render/castle.rs` draws them whole)
        for (tx, ty) in [(x0, y0), (x1 - 2, y0), (x0, y1 - 2), (x1 - 2, y1 - 2)] {
            self.tower(tx, ty, 3);
        }
        for (tx, ty) in [(x1 - 1, gy - 2), (x1 - 1, gy + 2)] {
            self.tower(tx, ty, 2);
        }
        for y in gy..gy + 2 {
            self.t[idx(x1, y)] = T_COBBLE;
        }

        // ---- the keep, its back to the north wall, the castellan in its hall
        let (kx, ky) = (x0 + 4, y0 + 1);
        // (in tower stone: it stands taller than the curtain walls)
        self.keep_styled(kx, ky, V_CASTELLAN, WALL_TOWER);
        let kdoor = kx + 6;
        // and in the hall's far corner, a hatch in the floor
        let (hx, hy) = HATCH;
        if self.o[idx(x0 + hx, y0 + hy)] == O_NONE {
            self.o[idx(x0 + hx, y0 + hy)] = O_HATCH;
        }

        // ---- the path: cobbles in from the gate to the keep's step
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

        // ---- the courtyard, kept just so
        let things: [(i32, i32, u8); 21] = [
            // a tidy garden either side of the keep's step
            (kx + 1, gy, O_FLOWERS),
            (kx + 2, gy, O_FLOWERS),
            (kx + 3, gy, O_FLOWERS),
            (kx + 8, gy, O_FLOWERS),
            (kx + 9, gy, O_FLOWERS),
            (kx + 10, gy, O_FLOWERS),
            // candles burning in broad day round the feast
            (x0 + 2, gy + 2, O_CANDLES),
            (x0 + 10, y1 - 1, O_CANDLES),
            (x0 + 2, y1 - 3, O_CANDLES),
            // the statues, all facing the gate
            (x0 + 12, gy + 3, O_STATUE),
            (x0 + 14, gy + 3, O_STATUE),
            (x0 + 16, gy + 3, O_STATUE),
            // the well that is not for water
            (x0 + 15, y1 - 1, O_WELL),
            // stores against the walls
            (x0 + 1, y0 + 4, O_BARREL),
            (x0 + 1, y0 + 5, O_BARREL),
            (x0 + 1, y0 + 6, O_CRATE),
            (x1 - 1, y0 + 4, O_SACKS),
            (x1 - 1, y0 + 5, O_CRATE),
            // lamps inside the gate, and one by the feast
            (x1 - 2, gy - 1, O_LAMP),
            (x1 - 2, gy + 2, O_LAMP),
            (x0 + 1, gy + 1, O_LAMP),
        ];
        for (x, y, o) in things {
            self.set_o(x, y, o);
        }
        // the feast: two long tables, chairs either side, and nobody eating
        for tx in [x0 + 4, x0 + 8] {
            let ty = gy + 4;
            self.place(tx, ty, O_LONGTABLE, false);
            for k in 0..2 {
                self.place(tx - 1, ty - k, O_CHAIR, false);
                self.place(tx + 1, ty - k, O_CHAIR, true);
            }
        }

        // ---- the folk: standing about the courtyard, and two in the keep
        let folk = [
            (x0 + 2, gy),
            (x0 + 6, gy + 2),
            (x0 + 11, y1 - 2),
            (x0 + 15, gy + 1),
            (x0 + 3, y1 - 1),
            (x0 + 13, y1 - 1),
            (kdoor, ky + 5),
            (kx + 9, ky + 4),
        ];
        for (x, y) in folk {
            if self.obj(x, y) == O_NONE {
                self.npcs.push((V_ODDFOLK, x, y));
            }
        }

        // ---- outside: a lamp either side of the gate, and the lane east to
        // the nearest road
        self.set_o(x1 + 1, gy - 1, O_LAMP);
        self.set_o(x1 + 1, gy + 2, O_LAMP);
        let lane = (x1 + 1, gy);
        let road = self
            .roads
            .iter()
            .flat_map(|r| r.tiles.iter().copied())
            .filter(|&(x, y)| x > x1 + 2 && !self.in_elf(x, y))
            .min_by_key(|&(x, y)| (x - lane.0).pow(2) + (y - lane.1).pow(2))
            .unwrap_or((199, gy));
        self.carve_road(lane, road, seed ^ 81);
        for y in gy..gy + 2 {
            let i = idx(x1 + 1, y);
            self.road[i] = true;
            self.o[i] = O_NONE;
        }

        self.pois.push(("Gloamhold", x0 + w / 2, y0 + h / 2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The castle stands walled in the North's deep wood, its gate opens on
    /// a lane to the road, the castellan is in the keep and the folk in the
    /// courtyard, and all can be walked to from the town.
    #[test]
    fn gloamhold_stands_in_the_wood_and_is_reachable() {
        for seed in [1409u32, 7, 99, 1997] {
            let mut m = generate(seed);
            let (x0, y0, w, h) = GLOAM;
            assert!(m.pois.iter().any(|p| p.0 == "Gloamhold"));
            assert_eq!(m.realm(x0, y0 + h), R_NORTH, "seed {seed}");
            // walled all round but for the gate
            for x in x0..x0 + w {
                assert_eq!(m.obj(x, y0), O_WALL, "seed {seed}: {x}");
                assert_eq!(m.obj(x, y0 + h - 1), O_WALL, "seed {seed}: {x}");
            }
            let gaps = (y0..y0 + h)
                .filter(|&y| m.obj(x0 + w - 1, y) != O_WALL)
                .count();
            assert_eq!(gaps, 2, "seed {seed}");
            // trees all about it
            let trees = (y0 - 14..y0 + h + 14)
                .flat_map(|y| (x0 - 14..x0 + w + 14).map(move |x| (x, y)))
                .filter(|&(x, y)| inb(x, y) && m.obj(x, y) == O_TREE)
                .count();
            assert!(trees > 100, "seed {seed}: only {trees} trees");
            let (_, cx, cy) = *m
                .npcs
                .iter()
                .find(|n| n.0 == V_CASTELLAN)
                .expect("castellan");
            assert!(m.in_gloam(cx, cy) && m.obj(cx, cy - 1) == O_THRONE);
            let folk: Vec<_> = m
                .npcs
                .iter()
                .filter(|n| n.0 == V_ODDFOLK)
                .copied()
                .collect();
            assert!(folk.len() >= 6, "seed {seed}");
            let (sx, sy) = m.start;
            assert!(
                m.find_path_as(sx, sy, cx, cy, 1, PERSON).is_some(),
                "seed {seed}: the castellan is cut off"
            );
            for (_, fx, fy) in folk {
                assert!(m.in_gloam(fx, fy) && m.passable(fx, fy));
                assert!(
                    m.find_path_as(sx, sy, fx, fy, 0, PERSON).is_some(),
                    "seed {seed}: folk at {fx},{fy} cut off"
                );
            }
            assert!(!m.guarded(x0 + w / 2, y0 + h / 2));
            // no road the travellers follow runs through it
            assert!(m
                .roads
                .iter()
                .all(|r| r.tiles.iter().all(|&(x, y)| !m.in_gloam(x, y))));
            assert!(m.spawns.iter().all(|s| !m.in_gloam(s.1, s.2)));
        }
    }
}
