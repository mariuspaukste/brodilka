//! **Ostia**, the port of Rome, where the sea comes in under the southern
//! hills: a mole with a lighthouse at the end of it, a quay with a crane
//! and the great ships in from Kanakpur with pepper and cotton
//! (`economy.rs`), granaries, a cook-shop, sailors of every nation. The road
//! from Roma comes down to it past the villa's vineyards.
use super::warm::SHEET_WARM;
use super::*;
use crate::bake::warm as art;

/// x, y, w, h: the quay is its south side
pub const OSTIA: (i32, i32, i32, i32) = (76, 735, 34, 14);
/// where its ships lie
pub const BERTH: (i32, i32) = (90, 752);

impl Map {
    pub(super) fn ostia(&mut self, elev: &mut [f32], seed: u32) {
        let (x0, y0, w, h) = OSTIA;
        let (xe, ye) = (x0 + w - 1, y0 + h - 1);
        // the ground, and the harbour dug out before it
        for y in y0..EMP_ROWS {
            for x in x0 - 10..=xe + 9 {
                let i = idx(x, y);
                if y > ye {
                    if self.t[i] != T_VOID {
                        self.t[i] = T_WATER;
                        self.o[i] = O_NONE;
                        self.road[i] = false;
                        elev[i] = 0.2;
                    }
                } else if x >= x0 && x <= xe {
                    self.t[i] = T_GRASS;
                    self.o[i] = O_NONE;
                    elev[i] = 0.5;
                } else if y > ye - 3 && self.t[i] != T_VOID {
                    self.t[i] = T_SAND;
                    self.o[i] = O_NONE;
                    elev[i] = 0.4;
                }
            }
        }
        // the street behind the quay, the quay, the mole
        self.street((x0, y0 + 8), (xe, y0 + 8), 2);
        self.emp_pave(x0, y0 + 10, w, 4, T_COBBLE);
        let mole = x0 + 27;
        for y in ye + 1..ye + 8 {
            for x in mole..mole + 3 {
                self.set(x, y, T_COBBLE, O_NONE);
                self.road[idx(x, y)] = false;
            }
        }
        // the mercator, the tavern, the shipwright's smithy, the granary's
        // clerks upstairs
        self.emp_shop(x0 + 1, y0 + 1, WALL_ROMAN, V_PROV);
        self.emp_shop(x0 + 10, y0 + 1, WALL_ROMAN, V_BARKEEP);
        self.add_floors(x0 + 10, y0 + 1, &[super::desert::ROOMS_UP]);
        self.emp_home(x0 + 18, y0 + 1, WALL_ROMAN, 3);
        self.emp_shop(x0 + 26, y0 + 1, WALL_ROMAN, V_SMITH);
        for (x, y) in [
            (x0 + 9, y0 + 7),
            (x0 + 33, y0 + 7),
            (x0 + 6, y0 + 10),
            (x0 + 22, y0 + 10),
        ] {
            self.emp_put(x, y, O_LAMP, 0);
        }
        // the quay: a crane, jars and sacks, the grain being measured
        self.w_great(
            x0 + 18,
            y0 + 12,
            art::WG_CRANE,
            false,
            &[(0, 0), (-1, 0), (0, -1), (-1, -1)],
        );
        self.w_great(
            mole + 1,
            ye + 6,
            art::WG_PHAROS,
            false,
            &[
                (0, 0),
                (-1, 0),
                (1, 0),
                (0, -1),
                (-1, -1),
                (1, -1),
                (0, 1),
                (-1, 1),
                (1, 1),
            ],
        );
        for (dx, dy, k, turn) in [
            (2, 11, art::W_AMPHORAE, false),
            (5, 11, art::W_AMPHORAE, true),
            (9, 12, art::W_MODIUS, false),
            (11, 11, art::W_MODIUS, true),
            (14, 12, art::W_AMPHORAE, false),
            (24, 11, art::W_ROMSTALL + 1, true),
            (30, 11, art::W_ROMSTALL + 1, false),
            (32, 12, art::W_AMPHORAE, true),
            (25, 7, art::W_THERMO, true),
            (8, 7, art::W_ROMSTALL, true),
            (17, 7, art::W_HERM, true),
        ] {
            self.w_put(x0 + dx, y0 + dy, k, turn);
        }
        for (dx, dy, o) in [
            (3, 13, O_CRATE),
            (4, 13, O_CRATE),
            (12, 13, O_BARREL),
            (21, 13, O_SACKS),
            (31, 13, O_CRATE),
        ] {
            self.emp_put(x0 + dx, y0 + dy, o, 0);
        }
        // boats drawn up on the sand
        for (x, y) in [(x0 - 4, ye + 2), (xe + 4, ye + 2)] {
            if self.tile(x, y) == T_WATER {
                let i = idx(x, y);
                self.o[i] = O_PROP;
                self.style[i] = SHEET_WARM;
                self.res[i] = art::W_RIVERBOAT as u8;
            }
        }
        for (dx, dy) in [(1, 9), (xe - x0 - 1, 9), (mole - x0 + 1, 13)] {
            self.npcs.push((V_GUARD, x0 + dx, y0 + dy));
        }
        for (dx, dy) in [
            (7, 11),
            (10, 13),
            (15, 11),
            (21, 11),
            (27, 12),
            (13, 8),
            (22, 9),
            (29, 9),
            (mole - x0 + 1, 16),
        ] {
            self.npcs.push((V_FOLK, x0 + dx, y0 + dy));
        }
        self.spawns.extend([
            ("cat", x0 + 10, y0 + 11, 5, 2),
            ("pigeon", x0 + 11, y0 + 12, 4, 6),
            ("dog", x0 + 24, y0 + 9, 5, 1),
            ("crab", x0 - 5, ye - 1, 3, 2),
        ]);
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        self.empire_towns.push((mole, ye - 2, mole + 3, ye + 8));
        self.pois.push(("Ostia", x0 + 16, y0 + 9));
        self.pois.push(("Lighthouse", mole + 1, ye + 3));
        // the road, round the vineyards, from Roma's south gate
        let (rx, ry, rw, rh) = super::empires::ROMA;
        let sg = (rx + rw / 2 - 1, ry + rh);
        let mut way = self.carve_road(sg, (66, 716), seed ^ 0x511);
        way.extend(self.carve_road((66, 716), (67, 737), seed ^ 0x512));
        way.extend(self.carve_road((67, 737), (x0 - 1, y0 + 8), seed ^ 0x513));
        self.road_post(&way);
    }
}
const EMP_ROWS: i32 = super::empires::EMP_END - 1;
