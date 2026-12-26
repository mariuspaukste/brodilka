//! **Nyanza**, the land of the great lake, far south of the Burning Sea: a
//! lake so wide that its farther shore is only a colour, jungle down its
//! western side, and to the east the grass, with thorn trees and baobabs on
//! it, and more beasts than anyone has counted (`game/safari.rs`).
//!
//! - **Dzimba**, the city of stone, on the eastern grass: round thatched
//!   houses within walls of granite laid without mortar, a chevron along the
//!   top of them; within the great enclosure a tower to which nobody has
//!   ever found a door, and birds of soapstone on pillars.
//! - **Samaki**, a fishing village at the jungle's edge, and **Kisiwa**,
//!   another, on an island out in the lake, at the end of a very long
//!   footbridge.
//! - **The Smoke that Sings**, in the north, where the river comes over the
//!   cliffs. It is heard first, and next seen as a cloud, and then one is
//!   wet.
//!
//! One comes there with a caravan from Hajar's east gate, or by a moongate
//! in the far south of the Burning Sea. Made after the rest of the world
//! from its own stream of chance, in rows nothing else used.
use super::*;
use crate::bake::wilds as art;

/// the band of rows the realm lies in, first and one past the last
pub const NYA_Y0: i32 = 1456;
pub const NYA_END: i32 = 1616;
type Rect = (i32, i32, i32, i32);
pub const DZIMBA: Rect = (176, 1496, 46, 37);
pub const SAMAKI: Rect = (26, 1530, 26, 22);
pub const KISIWA: Rect = (101, 1519, 22, 16);
/// the lake: its middle, and how far it reaches either way
pub const LAKE: (f32, f32, f32, f32) = (110.0, 1530.0, 54.0, 31.0);
/// the falls: the columns the water comes down in, and the row it falls to
pub const FALLS: (i32, i32, i32) = (104, 116, 1478);
/// a tile whose thing is on the sheet of the wilds (`bake/wilds.rs`): a
/// style bit; `res` says which (from `GREAT_WILD` on, the great ones)
pub const SHEET_WILD: u8 = 8;
pub const GREAT_WILD: u8 = 240;

impl Map {
    /// In Nyanza (water and all).
    pub fn in_nyanza(&self, x: i32, y: i32) -> bool {
        inb(x, y) && (erg::ERG_END..NYA_END).contains(&y)
    }
    /// In its jungle, in the west.
    pub fn nyanza_jungle(&self, x: i32, y: i32) -> bool {
        self.in_nyanza(x, y)
            && (x as f32) < 60.0 + (vnoise(x as f32 / 9.0, y as f32 / 9.0, 0x77) - 0.5) * 26.0
    }

    /// Make Nyanza, and the ways to it.
    pub(super) fn nyanza(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x6e79_616e);
        let first = self.buildings.len();
        let doors0 = self.doors.len();
        let mut elev = vec![0f32; N];
        self.nyanza_ground(&mut elev, seed, &mut rng);
        for r in [DZIMBA, SAMAKI, KISIWA] {
            self.level_out(&mut elev, r.0, r.1, r.2, r.3, 1);
            for y in r.1..r.1 + r.3 {
                for x in r.0..r.0 + r.2 {
                    let i = idx(x, y);
                    self.t[i] = T_DIRT;
                    self.o[i] = O_NONE;
                }
            }
            self.empire_towns.push((r.0, r.1, r.0 + r.2, r.1 + r.3));
        }
        self.dzimba();
        self.samaki();
        self.kisiwa();
        self.terrace(&elev, erg::ERG_END, NYA_END);
        for r in [DZIMBA, SAMAKI, KISIWA] {
            for y in r.1 - 1..r.1 + r.3 + 1 {
                for x in r.0 - 1..r.0 + r.2 + 1 {
                    self.lv[idx(x, y)] = 0;
                    self.ramp[idx(x, y)] = false;
                }
            }
        }
        self.terrace_finish(erg::ERG_END, NYA_END);
        self.nyanza_wild(&mut rng);
        self.thin_walls_from(first);
        let shut: Vec<usize> = self.doors[doors0..].to_vec();
        for &i in &shut {
            self.door[i] = 1.0;
        }
        let mid = (DZIMBA.0 + DZIMBA.2 / 2, DZIMBA.1 + DZIMBA.3 / 2);
        self.join_reach_rows(&[mid], erg::ERG_END, NYA_END);
        let a = self.gate_spot((176, 1428), R_ERG);
        self.clear_ring(a);
        let b = self.gate_spot((160, 1484), R_NYANZA);
        self.clear_ring(b);
        self.gates.push(a);
        self.gates.push(b);
        self.join_reach_rows(&[mid, b], erg::ERG_END, NYA_END);
        for &i in &shut {
            self.door[i] = 0.0;
        }
        for k in self.gates.len() - 2..self.gates.len() {
            let (x, y) = self.gates[k];
            self.pois.push((gate_name(self.gate_leads_to(k)), x, y));
        }
        // the caravan: outside Hajar's east gate, and Dzimba's west one
        let (hx, hy, hw, _) = erg::HAJAR;
        for (k, near) in [
            (4, (hx + hw + 1, hy + 15)),
            (5, (DZIMBA.0 - 2, DZIMBA.1 + 15)),
        ] {
            if let Some((x, y)) = self.wayside(near) {
                self.npcs.push((V_FOLK, x, y));
                self.ferry[k] = (x, y);
            }
        }
        for (n, x, y) in [
            ("Dzimba", mid.0, mid.1),
            ("Samaki", SAMAKI.0 + 13, SAMAKI.1 + 11),
            ("Kisiwa", KISIWA.0 + 11, KISIWA.1 + 10),
            ("The Smoke that Sings", 122, FALLS.2 + 3),
            ("The Great Lake", 158, 1548),
            ("The Grass", 186, 1564),
        ] {
            self.pois.push((n, x, y));
        }
    }

    /// The nearest place to stand and wait, off the road.
    pub(super) fn wayside(&self, near: (i32, i32)) -> Option<(i32, i32)> {
        (0..9i32)
            .flat_map(|d| (-d..=d).flat_map(move |dy| (-d..=d).map(move |dx| (dx, dy))))
            .map(|(dx, dy)| (near.0 + dx, near.1 + dy))
            .find(|&(x, y)| {
                self.passable(x, y)
                    && self.reach[idx(x, y)]
                    && self.building_at(x, y).is_none()
                    && !self.road[idx(x, y)]
            })
    }

    fn nyanza_ground(&mut self, elev: &mut [f32], seed: u32, rng: &mut Rng) {
        let s = seed ^ 0x6e79;
        for y in erg::ERG_END..NYA_END {
            for x in 0..W {
                let i = idx(x, y);
                self.shade[i] = (hash(x, y, s ^ 0x55) * 255.0) as u8;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.road[i] = false;
                self.ramp[i] = false;
                self.res[i] = 12;
                self.lv[i] = 0;
                if y < NYA_Y0 {
                    self.t[i] = T_VOID;
                    continue;
                }
                let (lx, ly, rx, ry) = LAKE;
                let wob = (fbm(x as f32 / 13.0, y as f32 / 13.0, s ^ 0x1a) - 0.5) * 0.5;
                let lake = ((x as f32 - lx) / rx).hypot((y as f32 - ly) / ry) + wob;
                let (kx, ky, kw, kh) = KISIWA;
                let isle = ((x - kx - kw / 2) as f32 / 15.0).hypot((y - ky - kh / 2) as f32 / 11.5)
                    + wob * 0.6;
                let bend = ((y - FALLS.2) as f32 * 0.21).sin() * 3.0;
                let river = (y >= FALLS.2 - 3 && y < 1506)
                    && ((x - (FALLS.0 + FALLS.1) / 2) as f32 - bend).abs() < 6.6;
                let wet = (lake < 1.0 && isle > 1.0) || river;
                let e = if wet {
                    0.2
                } else if lake < 1.06 && isle > 0.88 {
                    0.345
                } else {
                    // the ground rises, very gently, away from the lake
                    (0.385
                        + (fbm(x as f32 / 20.0, y as f32 / 20.0, s ^ 0x31) - 0.42)
                            * 0.34
                            * (lake - 1.0).clamp(0.0, 1.0))
                    .clamp(0.375, 0.6)
                };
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
                let r = rng.f();
                let dense = fbm(x as f32 / 10.0 + 40.0, y as f32 / 10.0, s ^ 0x77);
                self.o[i] = if self.nyanza_jungle(x, y) {
                    if r < if dense > 0.42 { 0.36 } else { 0.1 } {
                        O_TREE
                    } else if r < 0.46 {
                        O_BUSH
                    } else if r < 0.49 {
                        O_FLOWERS
                    } else {
                        O_NONE
                    }
                } else if r < if dense > 0.56 { 0.06 } else { 0.008 } {
                    O_TREE
                } else if r < 0.075 {
                    O_BUSH
                } else if r > 0.996 {
                    O_BOULDER
                } else {
                    O_NONE
                };
                // bare earth, where many feet go
                if !self.nyanza_jungle(x, y) && fbm(x as f32 / 7.0, y as f32 / 7.0, s ^ 0x99) > 0.66
                {
                    self.t[i] = T_DIRT;
                    self.o[i] = O_NONE;
                }
            }
        }
        for (pts, w) in [
            (&[(0, 1458), (120, 1457), (239, 1458)][..], 9.0),
            (&[(0, 1614), (120, 1615), (239, 1614)][..], 8.0),
            (&[(0, 1450), (1, 1530), (0, 1616)][..], 8.0),
            (&[(239, 1450), (238, 1530), (239, 1616)][..], 8.0),
        ] {
            self.range(elev, pts, w, s ^ 0xa1);
        }
        // the cliffs that the river comes over
        for y in NYA_Y0..FALLS.2 {
            for x in FALLS.0 - 18..=FALLS.1 + 18 {
                let edge = (x - FALLS.0)
                    .max(0)
                    .min(FALLS.1 - x + 18)
                    .min(x - FALLS.0 + 18);
                let ragged = (hash(x / 2, 3, s) * 4.0) as i32 + if edge < 6 { 4 } else { 0 };
                let mouth = (FALLS.0 - 2..=FALLS.1 + 2).contains(&x);
                if mouth || y < FALLS.2 - ragged {
                    let i = idx(x, y);
                    self.t[i] = T_MOUNT;
                    self.o[i] = O_NONE;
                    elev[i] = 0.75;
                }
            }
        }
    }

    /// Set down picture `k` of the wilds' sheet.
    fn z_put(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        let soft = matches!(
            k,
            art::V_TALLGRASS | art::V_REEDS | art::V_LILIES | art::V_FISHMAT
        );
        self.o[i] = if soft { O_PROP_SOFT } else { O_PROP };
        self.style[i] = SHEET_WILD | if turn { FACE_S } else { 0 };
        self.res[i] = k as u8;
    }
    fn z_great(&mut self, x: i32, y: i32, k: usize) {
        self.z_put(x, y, k + GREAT_WILD as usize, false);
    }
    fn z_try(&mut self, x: i32, y: i32, k: usize, turn: bool) -> bool {
        let i = idx(x, y);
        let free = self.o[i] == O_NONE
            && !self.road[i]
            && self.building_at(x, y).is_none()
            && matches!(self.t[i], T_GRASS | T_DIRT | T_SAND)
            && !self.npcs.iter().any(|n| (n.1, n.2) == (x, y));
        if free {
            self.z_put(x, y, k, turn);
        }
        free
    }
    fn n_path(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0..y1 {
            for x in x0..x1 {
                let i = idx(x, y);
                if self.t[i] != T_FLOOR {
                    self.t[i] = T_DIRT;
                    self.o[i] = O_NONE;
                    self.road[i] = true;
                }
            }
        }
    }

    /// The city of stone.
    fn dzimba(&mut self) {
        let (x0, y0, w, h) = DZIMBA;
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        self.n_path(x0 - 1, y0 + 17, x0 + w + 1, y0 + 20);
        self.n_path(x0 + 21, y0 + 17, x0 + 24, y0 + h + 1);
        // the outer wall, gates west, east and south
        for x in x0..x0 + w {
            for y in [y0, y0 + h - 1] {
                if !self.road[idx(x, y)] {
                    self.z_put(x, y, art::V_STONES, true);
                }
            }
        }
        for y in y0 + 1..y0 + h - 1 {
            for x in [x0, x0 + w - 1] {
                if !self.road[idx(x, y)] {
                    self.z_put(x, y, art::V_STONES, false);
                }
            }
        }
        // the king's kraal, outside the south gate, for his white cows
        // (`web/studio/plan.txt`: *The Trial of the Lion*)
        let (kx, ky) = p(24, 42);
        for y in ky - 3..=ky + 3 {
            for x in kx - 5..=kx + 5 {
                let i = idx(x, y);
                self.o[i] = O_NONE;
                self.style[i] = 0;
                let edge = (y - ky).abs() == 3 || (x - kx).abs() == 5;
                if edge && (x, y) != (kx, ky - 3) {
                    self.o[i] = O_FENCE;
                }
            }
        }
        // the great enclosure, in the north-east: a ring, a way in at its
        // foot, the tower, the birds, the king's house
        let (cx, cy) = p(34, 8);
        // (every tile outside it that touches it: so there is no way through
        // but the gate)
        let within = |x: i32, y: i32| ((x - cx) as f32 / 9.7).hypot((y - cy) as f32 / 6.7) < 1.0;
        for y in cy - 8..=cy + 8 {
            for x in cx - 11..=cx + 11 {
                let edge =
                    !within(x, y) && (-1..=1).any(|dy| (-1..=1).any(|dx| within(x + dx, y + dy)));
                if edge && !(y > cy && (x - cx).abs() <= 1) && y > y0 && x < x0 + w - 1 {
                    self.z_put(x, y, art::V_STONES, false);
                }
            }
        }
        let (kx, ky) = p(29, 3);
        self.emp_home(kx, ky, WALL_THATCH, 0);
        if let Some(b) = self.buildings.last_mut() {
            b.vendor = V_RAJA;
        }
        self.npcs.pop();
        self.compose.pop();
        self.npcs.push((V_RAJA, cx - 1, cy + 3));
        let (tx, ty) = p(40, 8);
        self.z_great(tx, ty, art::VG_TOWER);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let i = idx(tx + dx, ty + dy);
            self.o[i] = O_PART;
            self.style[i] = 0;
        }
        for (dx, dy) in [(28, 11), (32, 11), (36, 11), (39, 11), (38, 3), (41, 5)] {
            let (x, y) = p(dx, dy);
            self.z_try(x, y, art::V_BIRD, dx % 2 == 0);
        }
        for (dx, dy, v) in [
            (3, 2, V_SMITH),
            (13, 2, V_PROV),
            (3, 10, V_HEALER),
            (13, 10, V_MAGE),
            (3, 22, V_BARKEEP),
            (12, 22, V_BANKER),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_shop(x, y, WALL_THATCH, v);
        }
        for (dx, dy) in [(27, 21), (36, 21), (27, 28), (36, 28), (3, 29), (12, 29)] {
            let (x, y) = p(dx, dy);
            self.emp_home(x, y, WALL_THATCH, 0);
        }
        for (dx, dy, k, turn) in [
            (24, 3, art::V_GRANARY, false),
            (24, 6, art::V_GRANARY, false),
            (22, 14, art::V_POTS, false),
            (12, 16, art::V_LOOM, true),
            (2, 16, art::V_BASKETS, false),
            (20, 21, art::V_MASK, false),
            (25, 21, art::V_MASK, false),
            (44, 15, art::V_BASKETS, false),
            (28, 16, art::V_POTS, false),
            (40, 16, art::V_LOOM, true),
            (25, 27, art::V_GRANARY, false),
            (20, 28, art::V_POTS, false),
            (44, 27, art::V_ALOE, false),
            (2, 21, art::V_ALOE, false),
            (18, 9, art::V_ALOE, false),
        ] {
            let (x, y) = p(dx, dy);
            self.z_try(x, y, k, turn);
        }
        for (dx, dy) in [
            (22, 18),
            (10, 18),
            (30, 18),
            (38, 18),
            (22, 25),
            (34, 14),
            (6, 18),
            (23, 31),
            (42, 18),
            (16, 17),
        ] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        for (dx, dy) in [(1, 17), (44, 19), (33, 16), (35, 16), (22, 34)] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_GUARD, x, y));
        }
    }

    /// The village at the jungle's edge.
    fn samaki(&mut self) {
        let (x0, y0, w, _) = SAMAKI;
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        self.n_path(x0 + 2, y0 + 9, x0 + w, y0 + 12);
        for (dx, dy, v) in [
            (2, 2, V_PROV),
            (13, 2, V_FOLK),
            (2, 14, V_FOLK),
            (13, 14, V_HEALER),
        ] {
            let (x, y) = p(dx, dy);
            if v == V_FOLK {
                self.emp_home(x, y, WALL_THATCH, 0);
            } else {
                self.emp_shop(x, y, WALL_THATCH, v);
            }
        }
        // down to the water, a jetty, and out along it
        for x in x0 + w..x0 + w + 40 {
            let i = idx(x, y0 + 10);
            if self.t[i] == T_WATER && self.t[idx(x + 5, y0 + 10)] == T_WATER {
                for yy in y0 + 10..y0 + 12 {
                    for xx in x - 1..x + 6 {
                        let i = idx(xx, yy);
                        self.t[i] = T_BRIDGE;
                        self.o[i] = O_NONE;
                        self.road[i] = true;
                    }
                }
                for (dx, dy) in [(1, -2), (3, 3), (5, -3)] {
                    if self.t[idx(x + dx, y0 + 10 + dy)] == T_WATER {
                        self.z_put(x + dx, y0 + 10 + dy, art::V_DUGOUT, dx % 2 == 0);
                    }
                }
                break;
            }
            self.n_path(x, y0 + 9, x + 1, y0 + 12);
        }
        for (dx, dy, k, turn) in [
            (22, 7, art::V_FISHMAT, false),
            (24, 7, art::V_FISHMAT, false),
            (22, 13, art::V_FISHMAT, true),
            (24, 14, art::V_BASKETS, false),
            (11, 7, art::V_GRANARY, false),
            (22, 4, art::V_MASK, false),
            (11, 14, art::V_POTS, false),
            (23, 18, art::V_GRANARY, false),
        ] {
            let (x, y) = p(dx, dy);
            self.z_try(x, y, k, turn);
        }
        for (dx, dy) in [(10, 10), (18, 10), (23, 10), (14, 11), (21, 9)] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        let (x, y) = p(4, 10);
        self.npcs.push((V_GUARD, x, y));
    }

    /// The village on its island, and the footbridge to it.
    fn kisiwa(&mut self) {
        let (x0, y0, w, h) = KISIWA;
        self.n_path(x0 + 10, y0 + 2, x0 + 12, y0 + h);
        for (dx, dy) in [(1, 1), (13, 1), (1, 9), (13, 9)] {
            self.emp_home(x0 + dx, y0 + dy, WALL_THATCH, 0);
        }
        for (dx, dy, k, turn) in [
            (10, 0, art::V_MASK, true),
            (9, 7, art::V_FISHMAT, false),
            (12, 7, art::V_BASKETS, false),
            (4, 8, art::V_POTS, false),
            (17, 8, art::V_FISHMAT, true),
            (21, 7, art::V_GRANARY, false),
        ] {
            self.z_try(x0 + dx, y0 + dy, k, turn);
        }
        let mut y = y0 + h;
        while y < NYA_END - 12 && self.t[idx(x0 + 10, y)] != T_WATER {
            self.n_path(x0 + 10, y, x0 + 12, y + 1);
            y += 1;
        }
        // (from there to the southern shore, however far that is)
        while y < NYA_END - 12 && (0..3).any(|d| self.t[idx(x0 + 10, y + d)] == T_WATER) {
            for x in x0 + 10..x0 + 12 {
                let i = idx(x, y);
                self.t[i] = T_BRIDGE;
                self.o[i] = O_NONE;
                self.road[i] = true;
            }
            y += 1;
        }
        for (dx, dy) in [(11, 5), (10, 12), (12, 15), (6, 8), (15, 8)] {
            self.npcs.push((V_FOLK, x0 + dx, y0 + dy));
        }
        let _ = w;
    }

    /// What grows and lies about, and who lives there.
    fn nyanza_wild(&mut self, rng: &mut Rng) {
        // baobabs, well apart
        let mut giants: Vec<(i32, i32)> = vec![];
        for _ in 0..900 {
            if giants.len() >= 16 {
                break;
            }
            let (x, y) = (rng.range(70, W - 14), rng.range(NYA_Y0 + 14, NYA_END - 12));
            let room = (-3..=3).all(|dy| {
                (-3..=3).all(|dx| {
                    let i = idx(x + dx, y + dy);
                    matches!(self.t[i], T_GRASS | T_DIRT)
                        && !self.road[i]
                        && self.lv[i] == self.lv[idx(x, y)]
                })
            });
            if !room
                || self.guarded(x, y)
                || self.nyanza_jungle(x, y)
                || giants
                    .iter()
                    .any(|g| (g.0 - x).abs() + (g.1 - y).abs() < 22)
            {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let i = idx(x + dx, y + dy);
                    self.o[i] = O_PART;
                    self.style[i] = 0;
                }
            }
            self.z_great(x, y, art::VG_BAOBAB);
            giants.push((x, y));
        }
        // the shore's reeds and lilies; grass, ant-hills, aloes
        for y in NYA_Y0 + 4..NYA_END - 4 {
            for x in 4..W - 4 {
                let i = idx(x, y);
                if self.o[i] != O_NONE || self.road[i] || self.guarded(x, y) {
                    continue;
                }
                let r = rng.f();
                let shore =
                    |m: &Map, t: u8| DIRS.iter().any(|&(dx, dy)| m.tile(x + dx, y + dy) == t);
                match self.t[i] {
                    T_WATER if r < 0.2 && (shore(self, T_SAND) || shore(self, T_GRASS)) => {
                        let k = if r < 0.09 {
                            art::V_REEDS
                        } else if r < 0.14 {
                            art::V_PAPYRUS
                        } else {
                            art::V_LILIES
                        };
                        self.z_put(x, y, k, r * 90.0 % 1.0 < 0.5);
                    }
                    T_GRASS if !self.nyanza_jungle(x, y) => {
                        let k = match r {
                            r if r < 0.045 => art::V_TALLGRASS,
                            r if r < 0.049 => art::V_TERMITES,
                            r if r < 0.053 => art::V_ALOE,
                            _ => continue,
                        };
                        self.z_put(x, y, k, r * 900.0 % 1.0 < 0.5);
                    }
                    _ => {}
                }
            }
        }
        // where the beasts sit in court, by the king's kraal: nothing grows
        for y in DZIMBA.1 + 36..=DZIMBA.1 + 47 {
            for x in DZIMBA.0 + 4..=DZIMBA.0 + 18 {
                let i = idx(x, y);
                if self.t[i] != T_WATER && self.o[i] != O_WALL {
                    self.o[i] = O_NONE;
                    self.style[i] = 0;
                }
            }
        }
        // (two of the herdsman's watch-fires, so that one can see them)
        for (dx, dy) in [(9, 41), (15, 44)] {
            let i = idx(DZIMBA.0 + dx, DZIMBA.1 + dy);
            self.o[i] = O_PROP;
            self.style[i] = PAGE_TWO;
            self.res[i] = (crate::bake::P_NORSE + 11 - 256) as u8;
        }
        // the herds
        self.spawns.extend([
            ("zebra", 188, 1562, 9, 8),
            ("zebra", 160, 1592, 8, 6),
            ("impala", 200, 1552, 8, 9),
            ("impala", 150, 1578, 8, 8),
            ("impala", 146, 1488, 7, 6),
            ("giraffe", 176, 1574, 10, 4),
            ("giraffe", 214, 1580, 8, 3),
            ("buffalo", 204, 1594, 8, 7),
            ("rhino", 222, 1552, 7, 2),
            ("rhino", 134, 1594, 7, 2),
            ("tembo", 170, 1552, 8, 5),
            ("tembo", 90, 1584, 9, 4),
            ("lion", 192, 1580, 6, 1),
            ("lioness", 192, 1580, 7, 3),
            ("lion", 152, 1604, 5, 1),
            ("lioness", 152, 1602, 6, 2),
            ("hippo", 150, 1534, 9, 5),
            ("hippo", 80, 1552, 9, 4),
            ("crocodile", 68, 1520, 9, 3),
            ("crocodile", 140, 1550, 9, 3),
            ("crocodile", 110, 1494, 8, 2),
            ("flamingo", 158, 1540, 9, 12),
            ("flamingo", 96, 1564, 9, 10),
            ("gorilla", 30, 1500, 8, 5),
            ("gorilla", 36, 1580, 8, 4),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nyanza_is_a_land_about_a_lake_and_all_of_its_people_can_be_walked_to() {
        for seed in [1, 42, 1997, 7, 640] {
            let mut m = generate(seed);
            let n = m.gates.len() - 2;
            let (a, b) = (m.gates[n - 2], m.gates[n - 1]);
            assert_eq!((m.realm(a.0, a.1), m.realm(b.0, b.1)), (R_ERG, R_NYANZA));
            for (k, r) in [(4, R_ERG), (5, R_NYANZA)] {
                let (x, y) = m.ferry[k];
                assert!(
                    m.realm(x, y) == r && m.reach[idx(x, y)],
                    "seed {seed}: caravan {k}"
                );
            }
            for d in m.doors.clone() {
                m.door[d] = 1.0;
            }
            for (v, x, y) in m.npcs.clone() {
                let home = (m.building_at(x, y)).is_some_and(|b| m.buildings[b].vendor == V_FOLK);
                if m.realm(x, y) == R_NYANZA && !home {
                    assert!(
                        m.passable(x, y) && m.reach[idx(x, y)],
                        "seed {seed}: {v} at {x},{y}"
                    );
                }
            }
            let mut wet = 0;
            for y in NYA_Y0..NYA_END {
                for x in 0..W {
                    wet += (m.tile(x, y) == T_WATER) as i32;
                }
            }
            assert!(wet > 3600, "seed {seed}: {wet} of water");
        }
    }
}
