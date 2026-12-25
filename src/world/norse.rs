//! **Hrimland**, north of the North: a land of fjord and snow, over the sea
//! that the North's own coast looks out on.
//!
//! A deep fjord comes in from the sea at its south and winds up between two
//! ranges to a head among pine woods; an arm of it reaches away to the east.
//! Hot springs steam in the snow, ice drifts on the water, and on a clear
//! night the lights stand over all of it.
//!
//! - **Hrafnvik**, the Ravens' Bay, on the fjord's east bank: a harbour town
//!   of timber halls under turf, inside a fence of logs. The jarl's mead hall
//!   at the head of its green, piers with longships at them, a shipyard with
//!   another on the stocks, racks of fish drying in the wind.
//! - the road goes on north about the head of the fjord to the western woods,
//!   and east along the arm to the high country.
//!
//! - and beyond the arm of the fjord **Skarvik**, under its cliff, and at the
//!   end of the western road the **Howes** (`skarvik.rs`).
//!
//! There are two ways there: a moongate (from the North's far coast, up on
//! the snow above the town), and the longship that lies at a jetty on the
//! North's northern shore and crosses in two nights (`game/ferry.rs`).
//!
//! Made after the rest of the world from its own stream of chance, in rows
//! nothing else used, so a seed's world is otherwise unchanged.
use super::*;
use crate::bake::P_NORSE;

/// the band of rows the realm lies in, first and one past the last (the rows
/// between China's last and the first are the gulf)
pub const NOR_Y0: i32 = 1156;
pub const NOR_END: i32 = 1300;
/// Hrafnvik: x, y, width, height
pub const HRAFNVIK: (i32, i32, i32, i32) = (118, 1186, 54, 42);
/// the mead hall, from the town's corner: x, y, width, height
const HALL: (i32, i32, i32, i32) = (27, 3, 16, 9);
/// the fjord, from the sea to its head, and its eastern arm
const FJORD: [(i32, i32); 8] = [
    (116, 1310),
    (112, 1282),
    (126, 1264),
    (122, 1246),
    (108, 1234),
    (108, 1190),
    (100, 1178),
    (88, 1172),
];
const ARM: [(i32, i32); 4] = [(124, 1256), (150, 1248), (178, 1252), (198, 1240)];
/// where the hot springs come up
const SPRINGS: [(i32, i32); 5] = [
    (148, 1174),
    (60, 1200),
    (190, 1212),
    (82, 1262),
    (206, 1270),
];

/// what of `bake::P_NORSE` one can walk through or over
fn soft(k: usize) -> bool {
    matches!(k, 10 | 24..=27)
}

impl Map {
    /// In Hrimland (sea and all).
    pub fn in_norse(&self, _x: i32, y: i32) -> bool {
        (china::CH_END..NOR_END).contains(&y)
    }
    /// In Hrafnvik (with a margin).
    pub fn in_hrafnvik(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = HRAFNVIK;
        x >= x0 - 12 && y >= y0 - 3 && x < x0 + w + 3 && y < y0 + h + 3
    }
    /// Is the snow on this ground the whole year round?
    pub fn ever_snow(&self, x: i32, y: i32) -> bool {
        self.level(x, y) >= 2 || y < 1182
    }

    /// Make Hrimland, and the way to it.
    pub(super) fn norse(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x4872_696d);
        let first = self.buildings.len();
        let doors0 = self.doors.len();
        let mut elev = vec![0f32; N];
        self.norse_ground(&mut elev, seed, &mut rng);
        self.hrafnvik(&mut elev, &mut rng);
        self.skarvik(&mut elev, &mut rng);
        self.howes(&mut elev);
        self.norse_roads();
        self.skarvik_road();
        self.terrace(&elev, china::CH_END, NOR_END);
        let (tx, ty, tw, th) = HRAFNVIK;
        for y in ty - 3..ty + th + 3 {
            for x in tx - 3..tx + tw + 3 {
                self.lv[idx(x, y)] = 0;
                self.ramp[idx(x, y)] = false;
            }
        }
        self.skarvik_cliff();
        self.howes_level();
        self.terrace_finish(china::CH_END, NOR_END);
        self.norse_wild(&mut rng, seed);
        self.thin_walls_from(first);
        let shut: Vec<usize> = self.doors[doors0..].to_vec();
        for &i in &shut {
            self.door[i] = 1.0;
        }
        let green = (tx + HALL.0 + 8, ty + 16);
        self.join_reach_rows(&[green], china::CH_END, NOR_END);
        self.howes_dead();
        // the gate: from the North's far coast, to the snow above the town
        let a = self.gate_spot((206, 40), R_NORTH);
        self.clear_ring(a);
        let b = self.gate_spot((tx + 20, ty - 9), R_NORSE);
        self.clear_ring(b);
        for g in [a, b] {
            self.gates.push(g);
        }
        self.join_reach_rows(&[green, b], china::CH_END, NOR_END);
        for &i in &shut {
            self.door[i] = 0.0;
        }
        for k in self.gates.len() - 2..self.gates.len() {
            let (x, y) = self.gates[k];
            self.pois.push((gate_name(self.gate_leads_to(k)), x, y));
        }
        self.north_jetty();
        self.pois.push(("Hrafnvik", tx + 26, ty + 18));
        self.pois
            .push(("The Mead Hall", tx + HALL.0 + 8, ty + HALL.1 + 5));
        self.pois.push(("The Shipyard", tx + 9, ty + 36));
        self.pois.push(("Ravenfjord", 110, 1250));
        self.pois
            .push(("Hot Springs", SPRINGS[0].0, SPRINGS[0].1 + 2));
        self.skarvik_places();
    }

    fn norse_ground(&mut self, elev: &mut [f32], seed: u32, rng: &mut Rng) {
        let s = seed ^ 0x6872_696d;
        for y in china::CH_END..NOR_END {
            for x in 0..W {
                let i = idx(x, y);
                self.shade[i] = (hash(x, y, s ^ 0x55) * 255.0) as u8;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.road[i] = false;
                self.ramp[i] = false;
                self.res[i] = 12;
                self.lv[i] = 0;
                if y < NOR_Y0 {
                    self.t[i] = T_VOID;
                    continue;
                }
                let mut e = 0.4 + (fbm(x as f32 / 22.0, y as f32 / 22.0, s) - 0.4) * 0.62;
                // the sea: south, and either side
                let sea = x.min(W - 1 - x).min(NOR_END - 8 - y) as f32
                    + (vnoise(x as f32 / 7.0, y as f32 / 7.0, s ^ 3) - 0.5) * 9.0;
                if sea < 13.0 {
                    e -= (13.0 - sea) * 0.045;
                }
                e = e.min(0.67);
                // the fjord, steep-sided
                let to = |pts: &[(i32, i32)]| {
                    pts.windows(2)
                        .map(|w| seg_dist(x as f32, y as f32, w[0], w[1]))
                        .fold(f32::MAX, f32::min)
                };
                let wob = (vnoise(x as f32 / 5.0, y as f32 / 5.0, s ^ 7) - 0.5) * 3.0;
                let mouth = ((y - 1240) as f32 * 0.09).clamp(0.0, 6.0);
                let d = (to(&FJORD) - 9.0 - mouth).min(to(&ARM) - 4.0) + wob;
                if d < 0.0 {
                    e = 0.2;
                } else if d < 2.0 && sea > 13.0 {
                    e = e.clamp(0.345, 0.5);
                } else {
                    e = e.max(0.37 + (d * 0.004).min(0.04) - if sea < 13.0 { 0.2 } else { 0.0 });
                }
                elev[i] = e;
                self.t[i] = if e < 0.33 {
                    T_WATER
                } else if e < 0.355 {
                    T_SAND
                } else {
                    T_GRASS
                };
                if self.t[i] != T_GRASS {
                    continue;
                }
                let wood = fbm(x as f32 / 15.0 + 70.0, y as f32 / 15.0 + 9.0, s ^ 0x77);
                let r = rng.f();
                self.o[i] = if (wood > 0.5 && r < 0.34) || r < 0.025 {
                    O_TREE
                } else if r < 0.05 {
                    O_BUSH
                } else if r > 0.985 {
                    O_BOULDER
                } else {
                    O_NONE
                };
            }
        }
        // the ranges either side of the fjord, and the ice at the world's end
        for (pts, w) in [
            (&[(4, 1160), (70, 1158), (150, 1160), (236, 1158)][..], 9.0),
            (&[(74, 1282), (66, 1250), (78, 1224), (74, 1206)][..], 11.0),
            (&[(150, 1284), (170, 1270), (196, 1276)][..], 10.0),
            (&[(196, 1222), (214, 1200), (208, 1178)][..], 11.0),
            (&[(34, 1190), (28, 1216)][..], 9.0),
        ] {
            self.range(elev, pts, w, s ^ 0xa1);
        }
        // (nothing grows out of a hot spring, or stands over it)
        for (cx, cy) in SPRINGS {
            for y in cy - 4..=cy + 4 {
                for x in cx - 5..=cx + 5 {
                    let i = idx(x, y);
                    let d = ((x - cx) as f32 / 1.4).hypot((y - cy) as f32);
                    if d < 3.6 {
                        self.t[i] = T_GRASS;
                        self.o[i] = O_NONE;
                        elev[i] = 0.4;
                    }
                }
            }
        }
    }

    /// Set down picture `k` of the land's own.
    pub(super) fn n_put(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        let all = P_NORSE + k - 256;
        self.o[i] = if soft(k) { O_PROP_SOFT } else { O_PROP };
        self.style[i] = PAGE_TWO | if turn { FACE_S } else { 0 };
        self.res[i] = all as u8;
    }
    /// ...if there is nothing on the ground there.
    pub(super) fn n_try(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        if self.o[i] == O_NONE
            && !self.road[i]
            && matches!(self.t[i], T_GRASS | T_DIRT | T_SAND)
            && !self.npcs.iter().any(|n| (n.1, n.2) == (x, y))
        {
            self.n_put(x, y, k, turn);
        }
    }
    /// A longship, its stern at (x, y) and its bow four tiles on, along x or
    /// (turned) along y.
    fn longship(&mut self, x: i32, y: i32, turn: bool) {
        for (j, k) in [3usize, 1, 2, 1, 0].into_iter().enumerate() {
            let j = j as i32;
            let (x, y) = if turn { (x, y + j) } else { (x + j, y) };
            self.n_put(x, y, k, turn);
        }
    }
    pub(super) fn n_pier(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = idx(x, y);
                self.t[i] = T_BRIDGE;
                self.o[i] = O_NONE;
                self.road[i] = true;
                self.lv[i] = 0;
                self.ramp[i] = false;
            }
        }
    }
    pub(super) fn n_road(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0.min(y1)..=y0.max(y1) {
            for x in x0.min(x1)..=x0.max(x1) {
                let i = idx(x, y);
                if !matches!(self.t[i], T_FLOOR | T_BRIDGE) {
                    self.t[i] = T_DIRT;
                    self.o[i] = O_NONE;
                    self.road[i] = true;
                }
            }
        }
    }

    fn hrafnvik(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (x0, y0, w, h) = HRAFNVIK;
        self.level_out(elev, x0, y0, w, h, 3);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = idx(x, y);
                self.t[i] = T_GRASS;
                self.o[i] = O_NONE;
                self.road[i] = false;
            }
        }
        // (the water comes right up to the quay)
        for y in y0..y0 + h {
            for x in x0 - 12..x0 {
                let i = idx(x, y);
                self.t[i] = T_WATER;
                self.o[i] = O_NONE;
                elev[i] = 0.2;
            }
        }
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        // the quay, the long street, the lanes
        self.n_road(x0, y0 + 1, x0 + 2, y0 + h - 2);
        self.n_road(x0 + 3, y0 + 19, x0 + w + 2, y0 + 21);
        self.n_road(x0 + 23, y0 - 3, x0 + 25, y0 + 40);
        self.n_road(x0 + 3, y0 + 10, x0 + 22, y0 + 10);
        self.n_road(x0 + 3, y0 + 30, x0 + 50, y0 + 30);
        self.n_road(x0 + 26, y0 + 40, x0 + 50, y0 + 40);
        // the green before the hall
        self.n_road(x0 + 33, y0 + 12, x0 + 37, y0 + 18);
        for (dx, dy, v) in [
            (5, 3, V_SMITH),
            (14, 3, V_PROV),
            (5, 12, V_HEALER),
            (14, 12, V_MAGE),
            (27, 23, V_BARKEEP),
            (45, 12, V_BANKER),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_shop(x, y, WALL_LONGHOUSE, v);
        }
        for (dx, dy) in [
            (5, 23),
            (14, 23),
            (36, 23),
            (45, 23),
            (27, 33),
            (36, 33),
            (45, 33),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_home(x, y, WALL_LONGHOUSE, 0);
        }
        self.mead_hall(x0 + HALL.0, y0 + HALL.1);
        // before the hall: a stone with the jarl's father on it, fires,
        // carved posts by the door, the raven banners
        for (dx, dy, k, turn) in [
            (30, 15, 5, false),
            (32, 13, 7, true),
            (38, 13, 7, true),
            (32, 17, 11, false),
            (38, 17, 11, false),
            (29, 13, 28, false),
            (41, 13, 28, false),
            (41, 16, 12, false),
            // the lanes' own fires
            (26, 22, 11, false),
            (22, 11, 11, false),
            (22, 29, 11, false),
            (3, 18, 11, false),
            (3, 31, 11, false),
            (51, 18, 11, false),
            (44, 31, 11, false),
            // the quay's things: nets, fish, sledges
            (3, 2, 4, true),
            (3, 5, 4, true),
            (3, 8, 4, true),
            (3, 13, 14, true),
            (3, 16, 14, true),
            (3, 24, 4, true),
            (3, 27, 14, true),
            (13, 17, 12, false),
            (42, 28, 12, true),
            (13, 28, 12, false),
        ] {
            let (x, y) = p(dx, dy);
            if self.o[idx(x, y)] == O_NONE {
                self.n_put(x, y, k, turn);
            }
        }
        // the way up from the water, under the jaws of a whale
        let (x, y) = p(4, 20);
        self.n_put(x, y, 10, false);
        // the piers, a longship at each
        for (dy, long) in [(7, 8), (20, 10), (32, 8)] {
            self.n_pier(x0 - long, y0 + dy, x0 - 1, y0 + dy + 1);
            self.longship(x0 - 8, y0 + dy + 4, false);
        }
        // the shipyard: one on the stocks, another only keel and timbers
        for (j, k) in [13usize, 13, 13].into_iter().enumerate() {
            let (x, y) = p(7 + j as i32, 34);
            self.n_put(x, y, k, false);
        }
        self.longship(x0 + 6, y0 + 38, false);
        for (dx, dy, o) in [
            (13, 33, O_WOODPILE),
            (15, 33, O_WOODPILE),
            (17, 33, O_WOODPILE),
            (13, 36, O_BARREL),
            (14, 38, O_CRATE),
            (19, 36, O_WOODPILE),
            (12, 8, O_BARREL),
            (41, 38, O_WOODPILE),
            (32, 29, O_BARREL),
            (50, 29, O_WOODPILE),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_put(x, y, o, 0);
        }
        // the fence of logs on the landward sides, open where the ways go out
        let shut = |m: &mut Map, x: i32, y: i32, turn: bool| {
            let i = idx(x, y);
            if !m.road[i] && m.o[i] == O_NONE {
                m.n_put(x, y, 9, turn);
            }
        };
        for x in x0 + 3..x0 + w {
            shut(self, x, y0, true);
            shut(self, x, y0 + h - 1, true);
        }
        for y in y0..y0 + h {
            shut(self, x0 + w - 1, y, false);
        }
        // its people
        for (dx, dy) in [
            (34, 14),
            (36, 16),
            (24, 20),
            (10, 20),
            (2, 6),
            (1, 21),
            (2, 28),
            (30, 20),
            (42, 20),
            (12, 10),
            (24, 30),
            (40, 30),
            (11, 36),
            (5, 36),
        ] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        for (dx, dy) in [(24, 1), (50, 20), (33, 12), (37, 12), (2, 14)] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_GUARD, x, y));
        }
        // whoever takes the ship across
        let (x, y) = p(-2, 21);
        self.npcs.push((V_FOLK, x, y));
        self.ferry[1] = (x, y);
        // a tree or two between the houses
        for _ in 0..26 {
            let (x, y) = p(rng.range(4, w - 3), rng.range(2, h - 3));
            let near = (-1..=1).any(|dy| {
                (-1..=1).any(|dx| {
                    let i = idx(x + dx, y + dy);
                    self.road[i] || self.t[i] == T_FLOOR || self.o[i] != O_NONE
                })
            });
            if !near && !self.npcs.iter().any(|n| (n.1, n.2) == (x, y)) {
                self.o[idx(x, y)] = O_TREE;
            }
        }
    }

    /// The mead hall: one long room, a fire down the middle of it, tables
    /// either side, and the high seat at the back.
    fn mead_hall(&mut self, bx: i32, by: i32) {
        let (_, _, w, h) = HALL;
        for y in by..by + h {
            for x in bx..bx + w {
                let edge = x == bx || x == bx + w - 1 || y == by || y == by + h - 1;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = WALL_LONGHOUSE;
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
            style: WALL_LONGHOUSE,
            floors: vec![],
            part_of: None,
        });
        // the high seat, its back to the wall; the fires; the tables
        self.n_put(mid, by + 1, 29, true);
        for x in [mid - 4, mid - 3, mid + 2, mid + 3] {
            self.n_put(x, by + 4, 30, false);
        }
        for y in [by + 3, by + 6] {
            for x in [mid - 5, mid - 4, mid - 3, mid + 2, mid + 3, mid + 4] {
                self.n_put(x, y, 31, true);
            }
        }
        for (x, y, o, south) in [
            (bx + 1, by + 1, O_BARREL, true),
            (bx + 2, by + 1, O_BARREL, true),
            (bx + 3, by + 1, O_RACK, true),
            (mid - 2, by + 1, O_CANDLES, true),
            (mid + 2, by + 1, O_CANDLES, true),
            (bx + w - 4, by + 1, O_ARMOUR, true),
            (bx + w - 3, by + 1, O_CHEST, true),
            (bx + w - 2, by + 1, O_CHEST, true),
            (bx + 1, by + 3, O_BARREL, false),
            (bx + 1, by + 5, O_RACK, false),
        ] {
            let i = idx(x, y);
            self.o[i] = o;
            if south {
                self.style[i] |= FACE_S;
            }
        }
        self.npcs.push((V_RAJA, mid, by + 2));
        self.npcs.push((V_MINSTREL, mid - 1, by + 5));
        for (x, y) in [
            (bx + 5, by + 2),
            (bx + 11, by + 5),
            (bx + 4, by + 5),
            (bx + 12, by + 2),
        ] {
            self.npcs.push((V_FOLK, x, y));
        }
    }

    /// The ways out of the town: north about the fjord's head and away to
    /// the west, and east to the high country.
    fn norse_roads(&mut self) {
        let (x0, y0, w, _) = HRAFNVIK;
        let mut path = |pts: &[(i32, i32)]| {
            for s in pts.windows(2) {
                let n = (s[1].0 - s[0].0).abs().max((s[1].1 - s[0].1).abs()).max(1);
                for j in 0..=n {
                    let x = s[0].0 + (s[1].0 - s[0].0) * j / n;
                    let y = s[0].1 + (s[1].1 - s[0].1) * j / n;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let i = idx(x + dx, y + dy);
                        if matches!(self.t[i], T_VOID | T_BRIDGE) {
                            continue;
                        }
                        self.t[i] = if self.t[i] == T_WATER {
                            T_BRIDGE
                        } else {
                            T_DIRT
                        };
                        self.o[i] = O_NONE;
                        self.road[i] = true;
                    }
                }
            }
        };
        path(&[
            (x0 + 24, y0 - 3),
            (x0 + 22, y0 - 8),
            (118, 1171),
            (96, 1168),
            (74, 1170),
            (58, 1184),
            (52, 1206),
            (48, 1230),
        ]);
        path(&[
            (x0 + w + 2, y0 + 20),
            (180, 1210),
            (186, 1226),
            (200, 1230),
            (222, 1222),
        ]);
    }

    /// The wild places: springs, ice, beasts, stones, and what hunts there.
    fn norse_wild(&mut self, rng: &mut Rng, seed: u32) {
        for (n, (cx, cy)) in SPRINGS.into_iter().enumerate() {
            // one level all about it, and the pool a bean's shape
            let l = self.lv[idx(cx, cy)];
            for y in cy - 3..=cy + 3 {
                for x in cx - 4..=cx + 4 {
                    let i = idx(x, y);
                    if matches!(self.t[i], T_MOUNT | T_WATER) {
                        continue;
                    }
                    self.lv[i] = l;
                    self.ramp[i] = false;
                }
            }
            for (dx, dy) in [
                (-1, 0),
                (0, 0),
                (1, 0),
                (2, 0),
                (0, 1),
                (1, 1),
                (-1, -1),
                (0, -1),
            ] {
                let i = idx(cx + dx, cy + dy);
                self.t[i] = T_WATER;
                self.o[i] = O_NONE;
            }
            self.n_put(cx, cy, 24, false);
            self.n_put(cx + 1, cy + 1, 24, true);
            for (dx, dy) in [(-3, 0), (3, 1), (-2, 2), (3, -2), (-2, -2), (1, 3)] {
                if (n as i32 + dx + dy) % 3 != 0 {
                    self.emp_put(cx + dx, cy + dy, O_BOULDER, 0);
                }
            }
        }
        // ice on the water, thinner towards the town
        for y in NOR_Y0..NOR_END - 1 {
            for x in 1..W - 1 {
                let i = idx(x, y);
                if self.t[i] != T_WATER
                    || self.o[i] != O_NONE
                    || self.in_hrafnvik(x, y)
                    || self.in_skarvik(x, y)
                {
                    continue;
                }
                let r = hash(x, y, seed ^ 0x1ce);
                let pack = fbm(x as f32 / 9.0, y as f32 / 9.0, seed ^ 0x1cf);
                if r < if pack > 0.55 { 0.16 } else { 0.015 } {
                    let k = match (r * 7919.0) as usize % 9 {
                        0 => 17,
                        1..=4 => 15,
                        _ => 16,
                    };
                    self.n_put(x, y, k, r * 40.0 % 1.0 < 0.5);
                }
            }
        }
        // reindeer in the open, walrus on the strand
        let (mut herds, mut hauled) = (0, 0);
        for _ in 0..4000 {
            if herds >= 9 && hauled >= 5 {
                break;
            }
            let (x, y) = (rng.range(8, W - 8), rng.range(NOR_Y0 + 8, NOR_END - 8));
            if self.guarded(x, y) || self.o[idx(x, y)] != O_NONE {
                continue;
            }
            let (many, kinds) = match self.t[idx(x, y)] {
                T_GRASS if herds < 9 => {
                    herds += 1;
                    (6, [21, 22, 21])
                }
                T_SAND if hauled < 5 => {
                    hauled += 1;
                    (4, [23, 23, 23])
                }
                _ => continue,
            };
            for j in 0..many {
                let (dx, dy) = (rng.range(-4, 4), rng.range(-4, 4));
                self.n_try(x + dx, y + dy, kinds[j % 3], rng.chance(0.5));
            }
        }
        // stones by the roads, where somebody wished to be remembered
        for (x, y, k) in [
            (147, 1180, 5),
            (112, 1167, 6),
            (61, 1182, 5),
            (178, 1207, 6),
            (203, 1228, 5),
        ] {
            'near: for d in 0..5i32 {
                for dy in -d..=d {
                    for dx in -d..=d {
                        let i = idx(x + dx, y + dy);
                        if self.o[i] == O_NONE && !self.road[i] && self.t[i] == T_GRASS {
                            self.n_put(x + dx, y + dy, k, dx % 2 == 0);
                            break 'near;
                        }
                    }
                }
            }
        }
        self.spawns.extend([
            ("wolf", 60, 1196, 12, 4),
            ("wolf", 146, 1168, 8, 2),
            ("wolf", 186, 1236, 10, 3),
            ("wolf", 40, 1254, 12, 3),
            ("troll", 222, 1214, 9, 2),
            ("troll", 54, 1174, 8, 1),
            ("skeleton", 212, 1250, 9, 3),
        ]);
    }

    /// The North's side of the crossing: a jetty on its northern shore, the
    /// ship beside it, and somebody waiting.
    fn north_jetty(&mut self) {
        let ok = |m: &Map, x: i32, y: i32| {
            (-3..=5).all(|dx| (1..=7).all(|dy| m.tile(x + dx, y - dy) == T_WATER))
                && (0..=1).all(|dx| {
                    let i = idx(x + dx, y);
                    m.reach[i] && m.lv[i] == 0 && m.passable(x + dx, y) && !m.guarded(x + dx, y)
                })
        };
        let mut best = None;
        for x in 24..W - 8 {
            let Some(y) = (9..90).find(|&y| self.tile(x, y) != T_WATER) else {
                continue;
            };
            if ok(self, x, y) {
                let far = (x - 200).abs();
                if best.is_none_or(|(f, _, _)| far < f) {
                    best = Some((far, x, y));
                }
            }
        }
        let Some((_, x, y)) = best else {
            return;
        };
        self.n_pier(x, y - 5, x + 1, y - 1);
        for yy in y - 5..y {
            for xx in x..=x + 1 {
                self.reach[idx(xx, yy)] = true;
                // (it leads nowhere by land: no road, to those who walk them)
                self.road[idx(xx, yy)] = false;
            }
        }
        self.longship(x + 4, y - 7, true);
        self.n_put(x - 1, y, 11, false);
        self.npcs.push((V_FOLK, x, y - 3));
        self.ferry[0] = (x, y - 3);
        self.pois.push(("The North Jetty", x, y));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hrimland_is_reached_by_its_gate_and_its_ship_and_walked_from_end_to_end() {
        for seed in [1, 42, 1997, 7, 640] {
            let mut m = generate(seed);
            let n = m.gates.len() - 4;
            let (a, b) = (m.gates[n - 2], m.gates[n - 1]);
            assert_eq!((m.realm(a.0, a.1), m.realm(b.0, b.1)), (R_NORTH, R_NORSE));
            for (k, r) in [R_NORTH, R_NORSE].into_iter().enumerate() {
                let (x, y) = m.ferry[k];
                assert_eq!(m.realm(x, y), r, "seed {seed}: no jetty");
                assert!((x, y) != (0, 0), "seed {seed}: no jetty");
                assert!(m.passable(x, y) && m.reach[idx(x, y)], "seed {seed}");
                assert!(m.npcs.contains(&(V_FOLK, x, y)));
            }
            // the ship from the North is walked to from the town
            for d in m.doors.clone() {
                m.door[d] = 1.0;
            }
            let (x, y) = m.ferry[0];
            assert!(
                m.find_path(m.start.0, m.start.1, x, y, 1).is_some(),
                "seed {seed}"
            );
            // everyone in the land can get to the hall
            let (hx, hy) = (HRAFNVIK.0 + HALL.0 + 8, HRAFNVIK.1 + HALL.1 + 6);
            assert_eq!(m.realm(hx, hy), R_NORSE);
            for (v, x, y) in m.npcs.clone() {
                // (at home, a room's wall may have been put where one stood)
                let home = (m.building_at(x, y)).is_some_and(|b| m.buildings[b].vendor == V_FOLK);
                if m.realm(x, y) == R_NORSE && !home {
                    assert!(
                        m.passable(x, y) && m.reach[idx(x, y)],
                        "seed {seed}: {v} at {x},{y}"
                    );
                    assert!(
                        m.find_path(x, y, hx, hy, 0).is_some(),
                        "seed {seed}: {x},{y}"
                    );
                }
            }
            // and most of the land is there to be walked
            let (mut land, mut got) = (0, 0);
            for y in NOR_Y0..NOR_END {
                for x in 0..W {
                    if !matches!(m.tile(x, y), T_WATER | T_MOUNT | T_VOID) && m.passable(x, y) {
                        land += 1;
                        got += m.reach[idx(x, y)] as i32;
                    }
                }
            }
            assert!(
                land > 9000 && got * 10 > land * 8,
                "seed {seed}: {got} of {land}"
            );
        }
    }
}
