//! **The Sundered Sea**, which is mostly sea: a night and a day from the
//! North's jetty, and no moongate opens on it.
//!
//! - **The Lotus Isle**, in the east: white marble, lotus tanks and palms,
//!   and in the hall at the end of its path **Sujavani**, Empress of the
//!   Lotus Throne (`crate::powers`).
//! - **Reckoning**, in the west, on a grey island where nothing is planted
//!   that has not been entered: the city of **Ozmar Vanth**, Emperor of the
//!   Counted.
//! - **Port Sorrow**, between them, belongs to whoever is there: the pirates
//!   of the Splinters, and their captain, Bettany Fathom. What is taken at
//!   sea is sold on its quay.
//! - **Halcyon**, to the south: a village of people who were on their way to
//!   somewhere else when their ship was taken, and liked it here.
//! - **The Locker**, where the pirates put those who may be worth something.
//! - Reefs, a wreck or two, and those who went down with them.
//!
//! One goes from isle to isle in a boat of one's own, or with a boatman.
use super::*;
use crate::bake::P_ISLE;

/// the band of rows the realm lies in, first and one past the last
pub const ISL_Y0: i32 = 1828;
pub const ISL_END: i32 = 1968;
type Rect = (i32, i32, i32, i32);
pub const SORROW: Rect = (98, 1868, 44, 30);
pub const LOTUS: Rect = (180, 1852, 38, 34);
pub const RECKONING: Rect = (20, 1854, 40, 34);
pub const HALCYON: Rect = (62, 1932, 26, 18);
pub const LOCKER: Rect = (150, 1932, 18, 14);
/// where those stand whom one comes to see
pub const EMPRESS_POST: (i32, i32) = (199, 1856);
pub const VANTH_POST: (i32, i32) = (40, 1858);
pub const FATHOM_POST: (i32, i32) = (120, 1873);
pub const FENCE_POST: (i32, i32) = (128, 1888);
pub const ELDER_POST: (i32, i32) = (75, 1938);
/// the cage in the Locker, and who is nearest its bars
pub const CAGE_POST: (i32, i32) = (159, 1936);
/// the quays of Port Sorrow, the Lotus Isle, Reckoning and Halcyon: each with
/// its boatman (the first of them has the ship to the North as well)
pub const DOCKS: [(i32, i32); 6] = [
    (120, 1902),
    (199, 1890),
    (40, 1892),
    (75, 1954),
    // (no quay at these: he keeps to the shallows)
    (163, 1948),
    (201, 1932),
];
/// the water-clock of the Lotus Isle
pub const CLOCK: (i32, i32) = (193, 1876);

/// The pictures of `bake/isles.rs`, by their place after `P_ISLE`.
pub const I_THRONE: usize = 0;
pub const I_DESK: usize = 1;
pub const I_FLAG: usize = 2;
pub const I_LOTUSFLAG: usize = 3;
pub const I_TALLYFLAG: usize = 4;
pub const I_LOOT: usize = 5;
pub const I_CANNON: usize = 6;
pub const I_CLOCK: usize = 7;
pub const I_LOTUS: usize = 8;
pub const I_LEDGERS: usize = 9;
pub const I_HAMMOCK: usize = 10;
pub const I_FIGURE: usize = 11;
/// a ship, in lengths of a tile: stern, waist, bow; and her mast, black
/// sailed or white
pub const I_STERN: usize = 12;
pub const I_WAIST: usize = 13;
pub const I_BOW: usize = 14;
pub const I_MAST: usize = 15;
pub const I_MASTW: usize = 16;
pub const I_HERON: usize = 17;

/// The isles: middle, how far across and down, and how ragged.
const ISLES: [(f32, f32, f32, f32, f32); 12] = [
    (120.0, 1884.0, 34.0, 25.0, 0.34),
    (199.0, 1869.0, 28.0, 26.0, 0.2),
    (40.0, 1871.0, 29.0, 26.0, 0.26),
    (75.0, 1941.0, 20.0, 15.0, 0.34),
    (159.0, 1939.0, 14.0, 12.0, 0.26),
    // the Teeth, and what is on them
    (74.0, 1842.0, 9.0, 6.0, 0.6),
    (158.0, 1844.0, 8.0, 6.0, 0.6),
    (118.0, 1926.0, 7.0, 5.0, 0.6),
    (206.0, 1928.0, 15.0, 11.0, 0.42),
    (24.0, 1928.0, 13.0, 10.0, 0.42),
    (118.0, 1950.0, 11.0, 7.0, 0.5),
    (222.0, 1952.0, 7.0, 6.0, 0.5),
];

impl Map {
    /// In the Sundered Sea.
    pub fn in_isles(&self, x: i32, y: i32) -> bool {
        inb(x, y) && (march::MAR_END..ISL_END).contains(&y)
    }
    /// Whose waters: 0 nobody's, 1 the Empress's, 2 the Emperor's.
    pub fn isle_part(&self, x: i32, y: i32) -> u8 {
        match (x, y) {
            (160.., ..1912) => 1,
            (..78, ..1912) => 2,
            _ => 0,
        }
    }

    pub(super) fn isles(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x5355_4e44);
        let first = self.buildings.len();
        let doors0 = self.doors.len();
        self.isle_ground(seed, &mut rng);
        for r in [SORROW, LOTUS, RECKONING, HALCYON, LOCKER] {
            for y in r.1..r.1 + r.3 {
                for x in r.0..r.0 + r.2 {
                    let i = idx(x, y);
                    let grey = r == RECKONING || r == LOCKER;
                    self.t[i] = if grey {
                        T_DIRT
                    } else if r == SORROW {
                        T_SAND
                    } else {
                        T_GRASS
                    };
                    self.o[i] = O_NONE;
                }
            }
        }
        for r in [SORROW, LOTUS, RECKONING, HALCYON] {
            self.empire_towns.push((r.0, r.1, r.0 + r.2, r.1 + r.3));
        }
        self.port_sorrow(&mut rng);
        self.lotus_isle();
        self.reckoning();
        self.halcyon(&mut rng);
        self.locker();
        self.isle_wild(&mut rng);
        self.thin_walls_from(first);
        let shut: Vec<usize> = self.doors[doors0..].to_vec();
        for &i in &shut {
            self.door[i] = 1.0;
        }
        for (x, y) in [DOCKS[4], DOCKS[5]] {
            for (dx, dy) in [(0, 0), (0, -1), (-1, 0), (1, 0), (-1, -1), (1, -1)] {
                let i = idx(x + dx, y + dy);
                (self.t[i], self.o[i], self.style[i]) = (T_SAND, O_NONE, 0);
            }
            self.npcs.push((V_FOLK, x, y));
        }
        // (nobody stands in a wall: they move over)
        for k in 0..self.npcs.len() {
            let (_, x, y) = self.npcs[k];
            if !self.in_isles(x, y) || self.passable(x, y) {
                continue;
            }
            let near =
                (1..5).flat_map(|r| (-r..=r).flat_map(move |a| [(a, r), (a, -r), (r, a), (-r, a)]));
            let free = near.map(|(a, b)| (x + a, y + b)).find(|&(a, b)| {
                self.passable(a, b)
                    && self.tile(a, b) != T_WATER
                    && self.building_at(a, b).is_none()
                    && !self.npcs.iter().any(|n| (n.1, n.2) == (a, b))
            });
            if let Some((a, b)) = free {
                (self.npcs[k].1, self.npcs[k].2) = (a, b);
            }
        }
        let mut seeds = DOCKS.to_vec();
        seeds.extend([
            (159, 1947),
            (206, 1928),
            (24, 1928),
            (118, 1950),
            (74, 1842),
            (158, 1844),
            (118, 1926),
        ]);
        seeds.retain(|&(x, y)| self.passable(x, y));
        self.join_reach_rows(&seeds, march::MAR_END, ISL_END);
        for &i in &shut {
            self.door[i] = 0.0;
        }
        self.ferry[7] = DOCKS[0];
        self.sorrow_jetty();
        for (n, x, y) in [
            ("Port Sorrow", 120, 1884),
            ("The Lotus Isle", 199, 1880),
            ("Reckoning", 40, 1880),
            ("Halcyon", 75, 1944),
            ("The Locker", 159, 1947),
            ("The Teeth", 74, 1842),
            ("The Drowned Men", 206, 1928),
        ] {
            self.pois.push((n, x, y));
        }
    }

    fn isle_ground(&mut self, seed: u32, rng: &mut Rng) {
        let s = seed ^ 0x15ea;
        for y in march::MAR_END..ISL_END {
            for x in 0..W {
                let i = idx(x, y);
                self.shade[i] = (hash(x, y, s ^ 0x55) * 255.0) as u8;
                (self.o[i], self.style[i], self.lv[i]) = (O_NONE, 0, 0);
                (self.road[i], self.ramp[i]) = (false, false);
                self.res[i] = 12;
                if y < ISL_Y0 {
                    self.t[i] = T_VOID;
                    continue;
                }
                let n = fbm(x as f32 / 9.0, y as f32 / 9.0, s ^ 0x31) - 0.5;
                let e = ISLES
                    .iter()
                    .map(|&(cx, cy, rx, ry, rag)| {
                        let d = ((x as f32 - cx) / rx).hypot((y as f32 - cy) / ry);
                        1.0 - d + n * rag * 2.4
                    })
                    .fold(f32::MIN, f32::max);
                let edge = !(3..W - 3).contains(&x) || y > ISL_END - 4 || y < ISL_Y0 + 3;
                let part = self.isle_part(x, y);
                self.t[i] = match e {
                    _ if edge => T_WATER,
                    ..0.0 => T_WATER,
                    ..0.17 if part != 2 => T_SAND,
                    _ => T_GRASS,
                };
                if self.t[i] != T_GRASS {
                    continue;
                }
                let r = rng.f();
                self.o[i] = match part {
                    1 if r < 0.1 => O_TREE,
                    1 if r > 0.9 => O_FLOWERS,
                    1 if r > 0.86 => O_BUSH,
                    2 if r < 0.07 => O_TREE,
                    2 if r > 0.95 => O_BOULDER,
                    0 if r < 0.2 => O_TREE,
                    0 if r > 0.9 => O_BUSH,
                    0 if r > 0.985 => O_BOULDER,
                    _ => O_NONE,
                };
            }
        }
    }

    fn i_put(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        self.o[i] = O_PROP;
        self.style[i] = PAGE_TWO | if turn { FACE_S } else { 0 };
        self.res[i] = (P_ISLE + k - 256) as u8;
    }
    fn i_try(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        if self.o[i] == O_NONE
            && self.building_at(x, y).is_none()
            && !matches!(self.t[i], T_WATER | T_VOID)
            && !self.npcs.iter().any(|n| (n.1, n.2) == (x, y))
        {
            self.i_put(x, y, k, turn);
        }
    }
    fn i_path(&mut self, (x0, y0, x1, y1): (i32, i32, i32, i32), t: u8) {
        for y in y0..y1 {
            for x in x0..x1 {
                let i = idx(x, y);
                if self.t[i] != T_FLOOR && self.o[i] != O_WALL {
                    (self.t[i], self.o[i], self.style[i]) = (t, O_NONE, 0);
                    self.road[i] = true;
                }
            }
        }
    }
    /// A ship at her moorings, bow to the east (or, turned, to the south).
    fn i_ship(&mut self, x: i32, y: i32, turn: bool, white: bool) {
        let mast = if white { I_MASTW } else { I_MAST };
        for (j, k) in [I_STERN, I_WAIST, mast, I_WAIST, I_BOW]
            .into_iter()
            .enumerate()
        {
            let j = j as i32;
            let (x, y) = if turn { (x, y + j) } else { (x + j, y) };
            if self.tile(x, y) == T_WATER {
                self.i_put(x, y, k, turn);
            }
        }
    }
    /// One great room, with a door of two leaves to the south.
    fn i_hall(&mut self, (bx, by, w, h): Rect, style: u8) {
        for y in by..by + h {
            for x in bx..bx + w {
                let edge = x == bx || x == bx + w - 1 || y == by || y == by + h - 1;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = style;
                self.road[i] = false;
            }
        }
        let mid = bx + w / 2;
        self.set_door(mid - 1, by + h - 1);
        self.set_door(mid, by + h - 1);
        self.buildings.push(Building {
            x: bx,
            y: by,
            w,
            h,
            vendor: V_RAJA,
            style,
            floors: vec![],
            part_of: None,
        });
    }
    fn i_things(&mut self, v: &[(i32, i32, u8, bool)]) {
        for &(x, y, o, south) in v {
            let i = idx(x, y);
            self.o[i] = o;
            if south {
                self.style[i] |= FACE_S;
            }
        }
    }
    /// A quay out into the water from (x, y) on the shore, to the south, and
    /// a boatman at its end.
    fn i_quay(&mut self, k: usize, from: i32) {
        let (x, y) = DOCKS[k];
        self.n_pier(x, from, x + 1, y + 1);
        self.npcs.push((V_FOLK, x, y));
    }

    fn port_sorrow(&mut self, rng: &mut Rng) {
        let (x0, y0, w, h) = SORROW;
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        self.i_path((x0 + 2, y0 + 14, x0 + w - 2, y0 + 16), T_DIRT);
        self.i_path((x0 + 21, y0 + 9, x0 + 24, y0 + h), T_DIRT);
        // the great cabin, that was a ship's once, and is still arranged like one
        self.i_hall((x0 + 14, y0, 17, 9), WALL_RORBU);
        let (fx, fy) = FATHOM_POST;
        self.i_things(&[(fx, fy - 2, O_TABLE, true)]);
        self.i_put(fx - 5, fy - 3, I_LOOT, true);
        self.i_put(fx + 6, fy - 3, I_LOOT, true);
        self.i_put(fx - 6, fy, I_HAMMOCK, false);
        self.i_put(fx + 7, fy, I_FIGURE, false);
        self.i_things(&[
            (fx - 3, fy - 4, O_BARREL, true),
            (fx - 2, fy - 4, O_BARREL, true),
            (fx + 2, fy - 4, O_CHEST, true),
            (fx + 3, fy - 4, O_RACK, true),
            (fx - 6, fy + 2, O_BARREL, false),
        ]);
        self.npcs.push((V_RAJA, fx, fy));
        for (dx, dy) in [(-3, 1), (4, -1), (3, 2)] {
            self.npcs.push((V_FOLK, fx + dx, fy + dy));
        }
        for (dx, dy, v) in [
            (2, 5, V_BARKEEP),
            (34, 5, V_SMITH),
            (2, 18, V_HEALER),
            (34, 18, V_PROV),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_shop(x, y, [WALL_RORBU, WALL_CROOK][(dx / 34) as usize], v);
        }
        for (dx, dy) in [(12, 18), (26, 10)] {
            let (x, y) = p(dx, dy);
            if dy == 18 {
                self.emp_home(x, y, WALL_CROOK, 0);
            }
        }
        // the quay's market, where all of it was somebody's
        self.npcs.push((V_RAJA, FENCE_POST.0, FENCE_POST.1));
        for (x, y, k, turn) in [
            (FENCE_POST.0 + 1, FENCE_POST.1 - 1, I_LOOT, false),
            (FENCE_POST.0 - 1, FENCE_POST.1 - 1, I_LOOT, true),
            (FENCE_POST.0 + 2, FENCE_POST.1 + 1, I_LOOT, true),
            (x0 + 19, y0 + 10, I_FLAG, false),
            (x0 + 25, y0 + 10, I_FLAG, true),
            (x0 + 19, y0 + h - 1, I_CANNON, true),
            (x0 + 26, y0 + h - 1, I_CANNON, true),
            (x0 + 12, y0 + h - 1, I_CANNON, true),
            (x0 + 17, y0 + 17, I_HAMMOCK, true),
            (x0 + 11, y0 + 11, I_FIGURE, true),
        ] {
            self.i_try(x, y, k, turn);
        }
        for (dx, dy, o) in [
            (16, 13, O_BARREL),
            (17, 13, O_BARREL),
            (27, 13, O_CRATE),
            (28, 17, O_CRATE),
            (20, 26, O_BARREL),
            (13, 12, O_FIRE),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_put(x, y, o, 0);
        }
        for (dx, dy) in [
            (18, 14),
            (25, 15),
            (30, 14),
            (12, 15),
            (22, 20),
            (23, 25),
            (8, 14),
            (36, 15),
            (15, 13),
            (28, 20),
        ] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        for (dx, dy) in [(20, 28), (25, 28), (3, 15), (40, 14)] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_GUARD, x, y));
        }
        self.i_quay(0, y0 + h - 1);
        self.i_ship(DOCKS[0].0 + 3, DOCKS[0].1 + 1, false, false);
        self.i_ship(DOCKS[0].0 - 8, DOCKS[0].1 + 3, false, false);
        for _ in 0..14 {
            let (x, y) = p(rng.range(1, w - 2), rng.range(1, h - 2));
            let i = idx(x, y);
            if self.o[i] == O_NONE
                && !self.road[i]
                && self.building_at(x, y).is_none()
                && !self
                    .npcs
                    .iter()
                    .any(|n| (n.1 - x).abs() + (n.2 - y).abs() < 2)
            {
                self.o[i] = O_TREE;
            }
        }
    }

    fn lotus_isle(&mut self) {
        let (x0, y0, w, h) = LOTUS;
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        let (sx, sy) = EMPRESS_POST;
        self.i_path((x0 + 17, y0 + 11, x0 + 22, y0 + h + 1), T_COBBLE);
        self.i_path((x0 + 2, y0 + 19, x0 + w - 2, y0 + 22), T_COBBLE);
        // the hall of the Lotus Throne
        self.i_hall((sx - 10, y0 - 1, 21, 12), WALL_MARBLE);
        self.i_put(sx, sy - 3, I_THRONE, true);
        for (dx, dy) in [(-3, -3), (3, -3), (-9, -1), (9, -1)] {
            self.i_put(sx + dx, sy + dy, I_LOTUSFLAG, dy == -3);
        }
        for (dx, dy) in [(-6, 0), (6, 0), (-6, 4), (6, 4)] {
            self.i_put(sx + dx, sy + dy, I_LOTUS, false);
        }
        self.i_things(&[
            (sx - 5, sy - 4, O_CANDLES, true),
            (sx + 5, sy - 4, O_CANDLES, true),
            (sx - 8, sy - 4, O_JARS, true),
            (sx + 8, sy - 4, O_JARS, true),
            (sx - 9, sy + 3, O_PLANT, false),
            (sx + 9, sy + 3, O_PLANT, false),
        ]);
        self.npcs.push((V_RAJA, sx, sy));
        for (dx, dy) in [(-3, 1), (3, 1), (-4, 5), (4, 4)] {
            self.npcs.push((V_FOLK, sx + dx, sy + dy));
        }
        for (dx, dy) in [(-2, 6), (2, 6)] {
            self.npcs.push((V_GUARD, sx + dx, sy + dy));
        }
        // two tanks, with lotus on them
        for tx in [x0 + 4, x0 + 26] {
            for y in y0 + 13..y0 + 18 {
                for x in tx..tx + 8 {
                    let i = idx(x, y);
                    let rim = x == tx || x == tx + 7 || y == y0 + 13 || y == y0 + 17;
                    (self.t[i], self.o[i]) = (if rim { T_COBBLE } else { T_WATER }, O_NONE);
                }
            }
            for (dx, dy) in [(2, 1), (5, 2), (3, 3)] {
                self.i_put(tx + dx, y0 + 13 + dy, I_LOTUS, dx == 5);
            }
        }
        for (dx, dy, v) in [(2, 24, V_HEALER), (28, 24, V_PROV), (0, 4, V_LIBRARIAN)] {
            let (x, y) = p(dx, dy);
            self.emp_shop(x, y - if dy == 4 { 1 } else { 0 }, WALL_MANDAPA, v);
        }
        let (x, y) = p(31, 3);
        self.emp_home(x, y, WALL_MANDAPA, 0);
        for (dx, dy, k) in [
            (15, 12, I_LOTUSFLAG),
            (23, 12, I_LOTUSFLAG),
            (15, 23, I_LOTUSFLAG),
            (23, 23, I_LOTUSFLAG),
        ] {
            let (x, y) = p(dx, dy);
            self.i_try(x, y, k, dx == 23);
        }
        for (dx, dy) in [
            (12, 15),
            (24, 15),
            (24, 27),
            (12, 31),
            (26, 32),
            (1, 11),
            (36, 11),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_put(x, y, O_TREE, 0);
        }
        for k in 0..60 {
            let (x, y) = p(1 + k * 7 % (w - 2), 12 + k * 5 % (h - 13));
            self.emp_put(x, y, O_FLOWERS, 0);
        }
        for (dx, dy) in [
            (19, 14),
            (13, 20),
            (25, 20),
            (18, 24),
            (21, 29),
            (7, 20),
            (32, 20),
            (20, 18),
        ] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        for (dx, dy) in [(16, 32), (23, 32), (16, 12), (22, 12)] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_GUARD, x, y));
        }
        self.i_put(CLOCK.0, CLOCK.1, I_CLOCK, true);
        self.i_quay(1, y0 + h - 1);
        self.i_ship(DOCKS[1].0 + 3, DOCKS[1].1 + 1, false, true);
        self.i_ship(DOCKS[1].0 - 9, DOCKS[1].1 + 1, false, true);
    }

    fn reckoning(&mut self) {
        let (x0, y0, w, h) = RECKONING;
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        let (vx, vy) = VANTH_POST;
        self.i_path((x0 + 18, y0 + 11, x0 + 23, y0 + h + 1), T_COBBLE);
        self.i_path((x0 + 1, y0 + 20, x0 + w - 1, y0 + 23), T_COBBLE);
        // the Counting House
        self.i_hall((vx - 11, y0 - 1, 23, 12), WALL_GOTHIC);
        self.i_put(vx, vy - 2, I_DESK, true);
        for dx in [-10, -9, -8, -6, -5, 5, 6, 8, 9, 10] {
            self.i_put(vx + dx, vy - 4, I_LEDGERS, true);
        }
        for dy in [-1, 1, 3] {
            self.i_put(vx - 10, vy + dy, I_LEDGERS, false);
        }
        for (dx, dy) in [(-3, -4), (3, -4)] {
            self.i_put(vx + dx, vy + dy, I_TALLYFLAG, true);
        }
        self.i_things(&[
            (vx - 5, vy + 1, O_TABLE, true),
            (vx + 5, vy + 1, O_TABLE, true),
            (vx - 5, vy + 4, O_TABLE, true),
            (vx + 5, vy + 4, O_TABLE, true),
            (vx + 10, vy + 1, O_CANDLES, false),
        ]);
        self.npcs.push((V_RAJA, vx, vy));
        for (dx, dy) in [(-5, 2), (5, 2), (-5, 5), (5, 5)] {
            self.npcs.push((V_FOLK, vx + dx, vy + dy));
        }
        for (dx, dy) in [(-2, 6), (2, 6)] {
            self.npcs.push((V_GUARD, vx + dx, vy + dy));
        }
        for (dx, dy, v) in [(0, 5, V_BANKER), (33, 5, V_SMITH), (2, 24, V_PROV)] {
            let (x, y) = p(dx, dy);
            self.emp_shop(x, y, WALL_GOTHIC, v);
        }
        // (all of one size; it saves asking)
        for (dx, dy) in [(12, 25), (25, 25), (33, 25)] {
            let (x, y) = p(dx, dy - 0);
            if dx + 8 <= w {
                self.emp_home(x, y, WALL_GOTHIC, 0);
            }
        }
        for (dx, dy) in [(16, 13), (24, 13), (16, 18), (24, 18)] {
            let (x, y) = p(dx, dy);
            self.i_try(x, y, I_TALLYFLAG, dx == 24);
        }
        for (dx, dy) in [(5, 16), (10, 16), (28, 16), (33, 16)] {
            let (x, y) = p(dx, dy);
            self.emp_put(x, y, O_TREE, 0);
        }
        for (dx, dy) in [
            (19, 16),
            (12, 21),
            (27, 21),
            (20, 24),
            (21, 30),
            (7, 21),
            (33, 21),
            (22, 18),
        ] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        for (dx, dy) in [(17, 32), (23, 32), (17, 12), (23, 12), (1, 19), (38, 19)] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_GUARD, x, y));
        }
        let _ = h;
        self.i_quay(2, y0 + h - 1);
        self.i_ship(DOCKS[2].0 + 3, DOCKS[2].1 + 1, false, false);
    }

    fn halcyon(&mut self, rng: &mut Rng) {
        let (x0, y0, w, h) = HALCYON;
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        self.i_path((x0 + 12, y0 + 7, x0 + 14, y0 + h + 1), T_DIRT);
        for (dx, dy) in [(1, 1), (16, 1), (1, 10), (17, 10)] {
            let (x, y) = p(dx, dy);
            self.emp_home(x, y, WALL_THATCH, 0);
        }
        self.npcs.push((V_RAJA, ELDER_POST.0, ELDER_POST.1));
        for (dx, dy, k, turn) in [
            (10, 8, I_HAMMOCK, false),
            (15, 9, I_FIGURE, false),
            (10, 16, I_HAMMOCK, true),
        ] {
            let (x, y) = p(dx, dy);
            self.i_try(x, y, k, turn);
        }
        let (x, y) = p(14, 5);
        self.emp_put(x, y, O_FIRE, 0);
        for (dx, dy) in [(11, 10), (14, 11), (12, 14), (10, 5), (15, 7), (11, 16)] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        for _ in 0..9 {
            let (x, y) = p(rng.range(0, w - 1), rng.range(0, h - 1));
            let i = idx(x, y);
            if self.o[i] == O_NONE
                && !self.road[i]
                && self.building_at(x, y).is_none()
                && !self.npcs.iter().any(|n| (n.1, n.2) == (x, y))
            {
                self.o[i] = O_TREE;
            }
        }
        self.i_quay(3, y0 + h - 1);
    }

    /// Four walls, one way in, and a cage; and those who sit by it.
    fn locker(&mut self) {
        let (x0, y0, w, h) = LOCKER;
        for x in x0..x0 + w {
            for y in [y0, y0 + h - 1] {
                if (x - CAGE_POST.0).abs() > 1 || y == y0 {
                    let i = idx(x, y);
                    (self.o[i], self.style[i]) = (O_WALL, WALL_FORT);
                }
            }
        }
        for y in y0..y0 + h {
            for x in [x0, x0 + w - 1] {
                let i = idx(x, y);
                (self.o[i], self.style[i]) = (O_WALL, WALL_FORT);
            }
        }
        let (cx, cy) = CAGE_POST;
        for (dx, dy, k, turn) in [
            (-4, 5, I_FLAG, false),
            (4, 5, I_FLAG, true),
            (-6, 1, I_LOOT, false),
            (6, 2, I_CANNON, false),
        ] {
            self.i_try(cx + dx, cy + dy, k, turn);
        }
        // (the cages are Zhurr's make)
        for dx in [-2, 2] {
            let i = idx(cx + dx, cy - 1);
            self.o[i] = O_PROP;
            self.style[i] = PAGE_TWO;
            self.res[i] = (crate::bake::P_MARCH + march::M_CAGE - 256) as u8;
        }
        self.emp_put(cx - 5, cy + 4, O_FIRE, 0);
        self.spawns.push(("corsair", cx, cy + 3, 5, 4));
        self.spawns.push(("corsairmate", cx + 3, cy + 2, 2, 1));
    }

    fn isle_wild(&mut self, rng: &mut Rng) {
        for (x, y) in [(202, 1930), (20, 1930), (116, 1949), (158, 1845)] {
            for (dx, k) in [(0, I_FIGURE), (3, I_LOOT)] {
                let near = (0..5).flat_map(|d| [(x + dx + d, y), (x + dx - d, y + 1)]);
                if let Some((a, b)) = near
                    .into_iter()
                    .find(|&(a, b)| self.tile(a, b) != T_WATER && self.passable(a, b))
                {
                    self.i_put(a, b, k, rng.f() < 0.5);
                }
            }
        }
        self.i_ship(210, 1941, true, false);
        self.spawns.extend([
            ("skeleton", 206, 1928, 9, 6),
            ("draugr", 208, 1926, 4, 1),
            ("crab", 24, 1928, 9, 5),
            ("corsair", 118, 1950, 7, 4),
            ("crab", 98, 1900, 7, 3),
            ("corsair", 74, 1842, 6, 3),
            ("crab", 158, 1844, 6, 3),
        ]);
    }

    /// The North's side: beside the longship's jetty, one who knows a man.
    fn sorrow_jetty(&mut self) {
        let (x, y) = self.ferry[0];
        if (x, y) == (0, 0) {
            return;
        }
        self.npcs.push((V_FOLK, x + 1, y + 1));
        self.ferry[6] = (x + 1, y + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_isles_can_be_landed_on_and_their_halls_walked_into() {
        for seed in [1, 42, 1997, 7, 640] {
            let mut m = generate(seed);
            for (k, &(x, y)) in DOCKS.iter().enumerate() {
                assert!(
                    m.passable(x, y) && m.realm(x, y) == R_ISLES,
                    "seed {seed} dock {k}"
                );
                let to = [
                    FATHOM_POST,
                    EMPRESS_POST,
                    VANTH_POST,
                    ELDER_POST,
                    CAGE_POST,
                    (206, 1928),
                ][k];
                assert!(
                    m.find_path_as(x, y, to.0, to.1, 1, PERSON).is_some(),
                    "seed {seed}: no way up from dock {k}"
                );
            }
            assert!(
                m.find_path_as(159, 1947, CAGE_POST.0, CAGE_POST.1, 1, PERSON)
                    .is_some(),
                "seed {seed}: the Locker"
            );
            for k in [6, 7] {
                let (x, y) = m.ferry[k];
                assert!(
                    m.passable(x, y) && m.reach[idx(x, y)],
                    "seed {seed} ferry {k}"
                );
                assert_eq!(m.realm(x, y), [R_NORTH, R_ISLES][k - 6]);
            }
            assert_eq!(m.way_in(R_ISLES), m.ferry[7]);
            for n in m.npcs.iter().filter(|n| m.in_isles(n.1, n.2)) {
                assert!(
                    m.passable(n.1, n.2),
                    "seed {seed}: {n:?} stands in something"
                );
            }
            // no house stands in another
            let v: Vec<_> = (m.buildings.iter())
                .filter(|b| m.in_isles(b.x, b.y))
                .collect();
            for (k, a) in v.iter().enumerate() {
                for b in &v[..k] {
                    let apart = a.x + a.w <= b.x
                        || b.x + b.w <= a.x
                        || a.y + a.h <= b.y
                        || b.y + b.h <= a.y;
                    assert!(apart, "{},{} and {},{}", a.x, a.y, b.x, b.y);
                }
            }
            // it is mostly sea
            let sea = (idx(0, ISL_Y0)..N).filter(|&i| m.t[i] == T_WATER).count();
            assert!(sea * 10 > (N - idx(0, ISL_Y0)) * 6, "{sea}");
        }
    }
}
