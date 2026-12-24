//! The desert: the dry lands south of the tropics, where the land now runs
//! on past the old southern shore.
//!
//! Past a belt of thinning scrub the ground turns to sand (wind-rippled
//! dunes, `TEX_DUNE`) and, where it lies higher, to stony desert pavement
//! (`TEX_HAMADA`) that rises in flat-topped mesas between ledges. Lakes
//! that lay here are dry pans; the hills are bare rock with no snow on
//! them. Dead trees, scrub, boulders and old bones stand about, and there
//! is one **oasis**, a spring-fed pool ringed with grass and date palms.
//!
//! **Shabwa**, the stone city, stands on the sand in the west, after the
//! old cities of the Yemeni highlands: a wall of stone and mud brick with
//! round towers and two gates; inside, tower houses of dressed brown stone
//! three to six storeys high, banded and window-framed in white gypsum
//! under coloured fanlights, with flat roofs behind white parapets; the
//! Qayl's tower tallest of all at the head of the city; a cistern in the
//! square, the souq round it, and date palms in the yards. A road comes
//! down to it from Suryagarh's south gate, and another runs out of the east
//! gate to the oasis.
//!
//! Like the tropics, it all draws on its own stream of chance, so the north
//! of a seed's world comes out as it always has.

use super::*;

/// the corner and size of Shabwa (walls included)
pub const SHABWA: (i32, i32, i32, i32) = (50, 346, 44, 32);
/// the middle of the oasis pool
pub const OASIS: (i32, i32) = (112, 360);
/// a tree's style in the desert: a date palm (any other there is dead)
pub const PALM: u8 = 3;

/// an upper storey of a tower house: its store room
const STORE: &[(i32, i32, bool, u8)] = ROOM_STORE;
/// a family's rooms
pub(super) const ROOMS_UP: &[(i32, i32, bool, u8)] = ROOM_FLAT;
const LIVING: &[(i32, i32, bool, u8)] = ROOM_FLAT;
/// the mafraj at the top of the house: the room for guests and the view,
/// low seats round the walls, a water pipe on its stand, a lamp
const MAFRAJ: &[(i32, i32, bool, u8)] = &[
    (2, 1, true, O_STOOL),
    (3, 1, true, O_STOOL),
    (4, 1, true, O_CANDLES),
    (1, 3, false, O_STOOL),
    (1, 4, false, O_STOOL),
    (4, 3, false, O_TABLE),
    (6, 4, false, O_PLANT),
];

impl Map {
    /// The row where the desert begins in column `x` (the land's end where
    /// there is none).
    pub fn desert_y(&self, x: i32) -> i32 {
        if self.desert_line.is_empty() {
            LAND_H
        } else {
            self.desert_line[x.clamp(0, W - 1) as usize]
        }
    }

    /// Is this tile in the desert?
    pub fn in_desert(&self, x: i32, y: i32) -> bool {
        (!self.desert_line.is_empty() && y >= self.desert_y(x) && y < LAND_H) || self.in_erg(x, y)
    }

    /// In Shabwa (with a margin): guarded ground.
    pub fn in_shabwa(&self, x: i32, y: i32) -> bool {
        let (x0, y0, x1, y1) = self.shabwa;
        x1 > x0 && x >= x0 - 3 && y >= y0 - 3 && x < x1 + 3 && y < y1 + 3
    }

    /// Lay out the desert: where it begins, its sand, stone and dry pans,
    /// the oasis, Shabwa and the roads to them.
    pub(super) fn desert(&mut self, elev: &mut [f32], seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x00de_5e27);
        // the line: a little south of where the old shore ran, ragged
        self.desert_line = (0..W)
            .map(|x| {
                (TROPIC_H as f32 + 4.0 + (vnoise(x as f32 / 9.0, 1.7, seed ^ 0xd5) - 0.5) * 12.0)
                    as i32
            })
            .collect();
        for y in TROPIC_H - 16..LAND_H {
            for x in 0..W {
                let i = idx(x, y);
                let dy = self.desert_y(x);
                if y < dy {
                    // the jungle thins to dry scrub before the sand
                    if y >= dy - 8 && self.t[i] == T_GRASS && self.o[i] == O_TREE && rng.f() < 0.7 {
                        self.o[i] = if rng.f() < 0.3 { O_BUSH } else { O_NONE };
                    }
                    continue;
                }
                // the sea along the land's edges stays; lakes inland are dry
                let edge = x.min(W - 1 - x).min(LAND_H - 1 - y);
                if self.t[i] == T_WATER {
                    if edge > 15 {
                        self.t[i] = T_SAND;
                        elev[i] = elev[i].max(0.37);
                        self.o[i] = O_NONE;
                    }
                    continue;
                }
                if self.t[i] == T_GRASS {
                    // stony pavement where the ground lies higher, sand below
                    self.t[i] = if elev[i] > 0.55 { T_DIRT } else { T_SAND };
                }
                if self.road[i] {
                    continue;
                }
                let stony = self.t[i] == T_DIRT;
                let r = rng.f();
                self.o[i] = match self.t[i] {
                    T_SAND | T_DIRT => {
                        if r < if stony { 0.03 } else { 0.006 } {
                            O_BOULDER
                        } else if r < 0.045 {
                            O_BUSH
                        } else if r < 0.05 {
                            O_BONES
                        } else if r < 0.058 {
                            O_TREE
                        } else {
                            O_NONE
                        }
                    }
                    _ => self.o[i],
                };
                if self.o[i] == O_TREE {
                    // a thorn tree, long dead
                    self.style[i] = 1;
                }
            }
        }
        self.oasis(elev, &mut rng);
        self.shabwa_city(elev, &mut rng);
        // levelling out round the city left grass: it is sand, as all the
        // desert is but the oasis
        for y in TROPIC_H..LAND_H {
            for x in 0..W {
                let i = idx(x, y);
                let near_oasis = (x - OASIS.0).abs() <= 14 && (y - OASIS.1).abs() <= 10;
                if self.in_desert(x, y) && self.t[i] == T_GRASS && !near_oasis {
                    self.t[i] = T_SAND;
                }
            }
        }
        // the roads: down from Suryagarh's sea gate, and out to the oasis
        let (sx, sy, _, sh) = super::south::SURYA;
        let (x0, y0, w, h) = SHABWA;
        let north_gate = (x0 + w / 2 - 1, y0 - 1);
        let road = self.carve_road((sx + 22, sy + sh), north_gate, seed ^ 61);
        self.road_post(&road);
        let east_gate = (x0 + w, y0 + 17);
        self.carve_road(east_gate, (OASIS.0 - 8, OASIS.1), seed ^ 62);
        let _ = h;
        self.dress_desert(seed);
        self.pois.push(("Desert", 150, 360));
    }

    /// The oasis: a pool fed from below, a ring of grass round it, date
    /// palms crowding its banks.
    fn oasis(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (cx, cy) = OASIS;
        for y in cy - 9..=cy + 9 {
            for x in cx - 13..=cx + 13 {
                if !inb(x, y) {
                    continue;
                }
                let i = idx(x, y);
                let wob = (vnoise(x as f32 / 3.0, y as f32 / 3.0, 0x0a5) - 0.5) * 0.4;
                let d = ((x - cx) as f32 / 6.0).powi(2) + ((y - cy) as f32 / 3.5).powi(2) + wob;
                if d > 4.2 {
                    continue;
                }
                self.o[i] = O_NONE;
                self.road[i] = false;
                self.ramp[i] = false;
                if d < 1.0 {
                    self.t[i] = T_WATER;
                    elev[i] = 0.3;
                } else {
                    self.t[i] = T_GRASS;
                    elev[i] = 0.4;
                    if d < 3.6 && rng.f() < 0.4 {
                        self.o[i] = O_TREE;
                        self.style[i] = PALM;
                        self.res[i] = 12;
                    } else if rng.f() < 0.06 {
                        self.o[i] = O_BUSH;
                    }
                }
            }
        }
        self.pois.push(("Oasis", cx, cy));
    }

    /// A run of the city's wall from a to b (inclusive), along x or y.
    pub(super) fn city_wall(&mut self, a: (i32, i32), b: (i32, i32)) {
        for y in a.1.min(b.1)..=a.1.max(b.1) {
            for x in a.0.min(b.0)..=a.0.max(b.0) {
                if inb(x, y) && self.style[idx(x, y)] != WALL_MUDTOWER {
                    let i = idx(x, y);
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_MUDWALL;
                }
            }
        }
    }

    /// One of the wall's round towers, n×n.
    pub(super) fn city_tower(&mut self, x: i32, y: i32, n: i32) {
        for ty in y..y + n {
            for tx in x..x + n {
                if inb(tx, ty) {
                    let i = idx(tx, ty);
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_MUDTOWER;
                }
            }
        }
    }

    /// A tower house that is a home, not a shop: no sign or wares outside,
    /// a family's things inside, one of them at home.
    fn home(&mut self, bx: i32, by: i32) {
        for y in by..by + 6 {
            for x in bx..bx + 8 {
                let edge = x == bx || x == bx + 7 || y == by || y == by + 5;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = WALL_TOWERHOUSE;
            }
        }
        self.set_door(bx + 3, by + 5);
        self.set_door(bx + 4, by + 5);
        for (x, y, south, o) in [
            (bx + 1, by + 1, true, O_SACKS),
            (bx + 2, by + 1, true, O_JARS),
            (bx + 1, by + 3, false, O_HEARTH),
            (bx + 6, by + 3, false, O_TABLE),
            (bx + 6, by + 4, true, O_STOOL),
            (bx + 5, by + 1, true, O_CHEST),
        ] {
            let i = idx(x, y);
            self.o[i] = o;
            if south {
                self.style[i] |= FACE_S;
            }
        }
        self.buildings.push(Building {
            x: bx,
            y: by,
            w: 8,
            h: 6,
            vendor: V_FOLK,
            style: WALL_TOWERHOUSE,
            floors: vec![],
            part_of: None,
        });
        self.npcs.push((V_FOLK, bx + 3, by + 2));
        self.compose_ground(bx, by, R_HOME);
    }

    /// Shabwa: the stone city of the desert.
    fn shabwa_city(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (x0, y0, w, h) = SHABWA;
        let (xe, ye) = (x0 + w - 1, y0 + h - 1);
        self.level_out(elev, x0, y0, w, h, 3);
        for y in y0..=ye {
            for x in x0..=xe {
                let i = idx(x, y);
                self.t[i] = T_DIRT;
                self.o[i] = O_NONE;
                self.road[i] = false;
            }
        }
        // the wall, with gates north (to Suryagarh) and east (to the oasis),
        // round towers at the corners, beside the gates and along the sides
        let (ng, eg) = (x0 + w / 2 - 1, y0 + 17);
        self.city_wall((x0, y0), (ng - 1, y0));
        self.city_wall((ng + 2, y0), (xe, y0));
        self.city_wall((x0, ye), (xe, ye));
        self.city_wall((x0, y0), (x0, ye));
        self.city_wall((xe, y0), (xe, eg - 1));
        self.city_wall((xe, eg + 2), (xe, ye));
        for (tx, ty) in [(x0, y0), (xe - 2, y0), (x0, ye - 2), (xe - 2, ye - 2)] {
            self.city_tower(tx, ty, 3);
        }
        for (tx, ty) in [
            (ng - 2, y0),
            (ng + 2, y0),
            (xe - 1, eg - 2),
            (xe - 1, eg + 2),
            (x0, y0 + 14),
            (x0 + 14, ye - 1),
            (x0 + 30, ye - 1),
        ] {
            self.city_tower(tx, ty, 2);
        }
        // the streets: down from the north gate to the square, the square,
        // and on out to the east gate
        self.street((ng, y0 + 1), (ng, y0 + 15), 2);
        self.street((x0 + 12, y0 + 16), (x0 + 31, y0 + 16), 5);
        self.street((x0 + 32, eg), (xe - 1, eg), 2);
        // the cistern in the square, lamps at its corners
        self.tank(x0 + 19, y0 + 17, 6, 3);

        // the tower houses: the trades in the lower rows, homes between,
        // the Qayl's tower at the head of the city
        let tall = |rng: &mut Rng, n: i32| -> Vec<&'static [(i32, i32, bool, u8)]> {
            let mut f: Vec<&'static [(i32, i32, bool, u8)]> = vec![STORE];
            f.extend(std::iter::repeat_n(LIVING, rng.range(0, n) as usize));
            f.push(MAFRAJ);
            f
        };
        // the top row, under the north wall
        self.building(x0 + 2, y0 + 1, WALL_TOWERHOUSE, V_SMITH);
        self.add_floors(x0 + 2, y0 + 1, &[STORE, LIVING]);
        self.building(x0 + 11, y0 + 1, WALL_TOWERHOUSE, V_PROV);
        let f = tall(rng, 2);
        self.add_floors(x0 + 11, y0 + 1, &f);
        self.building(x0 + 25, y0 + 1, WALL_TOWERHOUSE, V_HEALER);
        self.add_floors(x0 + 25, y0 + 1, &[LIVING, MAFRAJ]);
        self.home(x0 + 34, y0 + 1);
        let f = tall(rng, 3);
        self.add_floors(x0 + 34, y0 + 1, &f);
        // the middle row
        self.building(x0 + 2, y0 + 9, WALL_TOWERHOUSE, V_MAGE);
        self.add_floors(x0 + 2, y0 + 9, &[STUDY, LIVING, MAFRAJ]);
        for bx in [x0 + 11, x0 + 25, x0 + 34] {
            self.home(bx, y0 + 9);
            let f = tall(rng, 3);
            self.add_floors(bx, y0 + 9, &f);
        }
        // the bottom row: the caravanserai, the Qayl's tower, the moneychanger
        self.building(x0 + 2, y0 + 22, WALL_TOWERHOUSE, V_BARKEEP);
        self.add_floors(x0 + 2, y0 + 22, &[INN_ROOMS, INN_ROOMS, MAFRAJ]);
        self.keep_styled(x0 + 16, y0 + 22, V_RAJA, WALL_TOWERHOUSE);
        self.add_floors(x0 + 16, y0 + 22, &[LIVING, STUDY, LIVING, MAFRAJ, MAFRAJ]);
        self.building(x0 + 33, y0 + 22, WALL_TOWERHOUSE, V_BANKER);
        self.add_floors(x0 + 33, y0 + 22, &[STORE, LIVING, MAFRAJ]);

        // the souq: six stalls round the square under striped awnings,
        // each keeper at the end of the counter (spices, bread, cloth and
        // the apothecary's simples), sacks and jars of wares between them,
        // a cart unloading
        self.souq = (x0 + 11, y0 + 15, x0 + 37, y0 + 22);
        for (k, (dx, dy)) in [(13, 16), (16, 16), (27, 16), (13, 20), (28, 20), (31, 20)]
            .into_iter()
            .enumerate()
        {
            let kind = [0u8, 1, 3, 5, 0, 3][k];
            for sx in [dx, dx + 1] {
                let i = idx(x0 + sx, y0 + dy);
                self.o[i] = O_STALL;
                self.style[i] = kind;
                self.road[i] = false;
                self.stalls.push((x0 + sx, y0 + dy + 1));
            }
            self.npcs.push((V_STALL, x0 + dx - 1, y0 + dy));
        }
        for (dx, dy, o) in [
            (30, 16, O_SACKS),
            (31, 16, O_JARS),
            (18, 21, O_JARS),
            (26, 21, O_SACKS),
            (36, 16, O_CRATE),
            (37, 20, O_SACKS),
            (38, 20, O_JARS),
        ] {
            self.set_o(x0 + dx, y0 + dy, o);
        }
        self.place(x0 + 35, y0 + 21, O_CART, true);
        for (dx, dy) in [
            (ng - x0 - 1, 8),
            (ng - x0 + 2, 8),
            (40, 15),
            (11, 17),
            (11, 20),
            (33, 21),
            (21, 28),
            (24, 28),
            (8, 21),
        ] {
            self.set_o(x0 + dx, y0 + dy, O_LAMP);
        }
        // wells in the yards, where the women come for water
        for (dx, dy) in [(9, 8), (33, 8), (12, 24)] {
            if self.o[idx(x0 + dx, y0 + dy)] == O_NONE {
                self.set_o(x0 + dx, y0 + dy, O_WELL);
            }
        }
        // date palms in the yards
        for _ in 0..60 {
            let (x, y) = (x0 + rng.range(2, w - 3), y0 + rng.range(2, h - 3));
            let crowded = (-1..=1).any(|dy| {
                (-1..=1).any(|dx| matches!(self.obj(x + dx, y + dy), O_WALL | O_DOOR | O_SIGN))
            });
            let i = idx(x, y);
            if !crowded && self.o[i] == O_NONE && self.t[i] == T_DIRT && !self.road[i] {
                self.o[i] = O_TREE;
                self.style[i] = PALM;
                self.res[i] = 12;
            }
        }

        for (dx, dy) in [
            (ng - x0, 1),
            (ng - x0 + 1, 1),
            (w - 3, eg - y0),
            (w - 3, eg - y0 + 1),
            (14, 18),
            (30, 18),
        ] {
            self.npcs.push((V_GUARD, x0 + dx, y0 + dy));
        }
        // the city's people: shoppers in the souq, and folk about the
        // streets, the wells and the yards
        for (dx, dy) in [
            (15, 17),
            (18, 20),
            (26, 17),
            (28, 19),
            (21, 18),
            (24, 18),
            (32, 18),
            (14, 19),
            (36, 17),
            (21, 12),
            (9, 18),
            (10, 9),
            (32, 9),
            (13, 25),
            (5, 21),
            (38, 21),
            (21, 4),
            (30, 29),
        ] {
            self.npcs.push((V_FOLK, x0 + dx, y0 + dy));
        }
        self.shabwa = (x0, y0, x0 + w, y0 + h);
        self.pois.push(("Shabwa", x0 + w / 2, y0 + h / 2));
        self.pois.push(("Qayl's tower", x0 + 22, y0 + 25));
        self.pois.push(("Souq", x0 + 22, y0 + 18));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desert_lies_south_of_the_tropics_with_its_city_and_oasis() {
        let m = generate(1997);
        // the desert begins past the old shore and runs to the land's end
        assert!(m.in_desert(60, 390) && !m.in_desert(60, 300));
        assert!(!m.tropic(60, 390) && m.tropic(60, 300));
        // mostly sand and stony pavement, no lakes inland
        let (mut sand, mut wet) = (0, 0);
        for y in 330..380 {
            for x in 20..220 {
                match m.tile(x, y) {
                    T_SAND | T_DIRT => sand += 1,
                    T_WATER if !(OASIS.0 - 8..=OASIS.0 + 8).contains(&x) => wet += 1,
                    _ => {}
                }
            }
        }
        assert!(sand > 6000, "{sand}");
        assert!(wet < 200, "{wet}");
        // Shabwa: tower houses several storeys high, a wall, a guarded inside
        let (x0, y0, w, h) = SHABWA;
        let towers: Vec<&Building> = m
            .buildings
            .iter()
            .filter(|b| b.style == WALL_TOWERHOUSE)
            .collect();
        assert!(towers.len() >= 10, "{}", towers.len());
        assert!(towers.iter().all(|b| b.storeys() >= 3));
        assert!(towers.iter().any(|b| b.storeys() >= 6), "the Qayl's tower");
        assert!(m.guarded(x0 + w / 2, y0 + h / 2));
        assert_eq!(m.obj(x0 + 5, y0), O_WALL);
        // the north gate is open, and the city can be walked to from the
        // town where the game begins
        assert!(m.reach[idx(x0 + w / 2 - 1, y0)]);
        assert!(m.reach[idx(x0 + w / 2, y0 + 15)]);
        assert!(m.reach[idx(x0 + 14, y0 + 18)], "the square");
        // the oasis: water ringed with palms
        assert_eq!(m.tile(OASIS.0, OASIS.1), T_WATER);
        let palms = (OASIS.1 - 6..OASIS.1 + 6)
            .flat_map(|y| (OASIS.0 - 12..OASIS.0 + 12).map(move |x| (x, y)))
            .filter(|&(x, y)| m.obj(x, y) == O_TREE && m.style[idx(x, y)] & 0x7f == PALM)
            .count();
        assert!(palms >= 6, "{palms}");
    }
}
