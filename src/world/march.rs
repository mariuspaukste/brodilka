//! **The Bonemarch**, the land where the giants lay down: grey hills in the
//! north, with pines and wolves; the Red Steppe, with ribs standing out of
//! it that a road goes under; and in the south-west a black marsh, with
//! something in it that was a city before there were people to build one.
//!
//! - **Hargath**, the hold of the Boar clan, up in the hills: longhouses
//!   within a fence of stakes, a totem, and in the middle a round stone.
//!   Whoever can lift the stone is listened to (`game/fury.rs`).
//! - **Zhurr**, the red city, on the steppe: walls the colour of old brick,
//!   everything for sale, and in the middle of it **the Bowl**, where one
//!   may be paid for not being killed (`game/pit.rs`).
//! - **The Jaw**, an inn at the crossroads, under a skull that it has never
//!   been able to find the rest of.
//! - **Ummat**, the ruins in the marsh. The steps are waist-high.
//! - **The Kiln**, in the south-east, where Ishkeva the Potter makes men out
//!   of clay, because the other sort argue.
//!
//! One comes there by a moongate in the north-east of the North. Made after
//! the rest of the world from its own stream of chance, in rows that nothing
//! else used.
use super::*;
use crate::bake::wilds as art;
use crate::bake::P_MARCH;

/// the band of rows the realm lies in, first and one past the last
pub const MAR_Y0: i32 = 1684;
pub const MAR_END: i32 = 1824;
type Rect = (i32, i32, i32, i32);
pub const HARGATH: Rect = (28, 1700, 40, 34);
pub const ZHURR: Rect = (166, 1724, 48, 44);
pub const JAW: Rect = (100, 1744, 28, 18);
pub const UMMAT: Rect = (30, 1778, 46, 34);
pub const KILN: Rect = (182, 1786, 34, 26);
/// the Bowl, at Zhurr: its middle, and how far its ring is from it
pub const BOWL: (i32, i32) = (190, 1745);
pub const BOWL_R: i32 = 5;
/// the way into it
pub const BOWL_GATE: (i32, i32) = (190, 1751);
/// the stone at Hargath that is there to be lifted
pub const STONE: (i32, i32) = (48, 1718);
/// where Orla stands, who has the Bowl; and Old Durn, who minds the stone
pub const PIT_POST: (i32, i32) = (193, 1754);
pub const STONE_POST: (i32, i32) = (50, 1716);

/// Ulfa Long-Rope, who minds the mammoths, by their yard outside the gate;
/// and where they stand (`game/mammoth.rs`)
pub const MAM_POST: (i32, i32) = (73, 1716);
pub const HERD: [(i32, i32); 3] = [(75, 1712), (79, 1714), (78, 1709)];

/// Ivo Half-Price, who has the string and the slate; and between which
/// columns the race is run (`game/race.rs`)
pub const RACE_POST: (i32, i32) = (75, 1721);
pub const RACE_FROM: i32 = 70;
pub const RACE_TO: i32 = 165;

/// The pictures of `bake/march.rs`, by their place after `P_MARCH`.
pub const M_RIB: usize = 0;
pub const M_SKULL: usize = 1;
pub const M_SPINE: usize = 2;
pub const M_TOTEM: usize = 3;
pub const M_RACK: usize = 4;
pub const M_HIDE: usize = 5;
pub const M_STONE: usize = 6;
pub const M_DRUM: usize = 7;
pub const M_CAGE: usize = 8;
pub const M_CLAY: usize = 9;
pub const M_SHARDS: usize = 10;
pub const M_HANDS: usize = 11;
pub const M_BLOCK: usize = 12;
pub const M_FACE: usize = 13;
pub const M_TRIPOD: usize = 14;
pub const M_BANNER: usize = 15;
pub const M_SPIT: usize = 16;
pub const M_STAKES: usize = 17;
pub const M_BENCH: usize = 18;
pub const M_STAIR: usize = 19;
/// (`bake::P_RACE`) a pole with pennants, and a table for bets
pub const M_POLE: usize = crate::bake::P_RACE - P_MARCH;
pub const M_BETS: usize = M_POLE + 1;

impl Map {
    /// In the Bonemarch.
    pub fn in_march(&self, x: i32, y: i32) -> bool {
        inb(x, y) && (tomb::TOMB_END..MAR_END).contains(&y)
    }
    /// Which part of it: 0 the grey hills, 1 the Red Steppe, 2 the marsh.
    pub fn march_part(&self, x: i32, y: i32) -> u8 {
        let n = (vnoise(x as f32 / 11.0, y as f32 / 11.0, 0x3a7) - 0.5) * 16.0;
        if (y as f32) < 1734.0 - (x as f32 - 60.0).max(0.0) * 0.13 + n {
            0
        } else if y as f32 + n > 1766.0 + (x as f32 - 84.0).max(0.0) * 1.2 {
            2
        } else {
            1
        }
    }
    /// Within the ring at Zhurr, where the guards do not interfere.
    pub fn in_bowl(&self, x: i32, y: i32) -> bool {
        let (cx, cy) = BOWL;
        ((x - cx) as f32).hypot((y - cy) as f32) < BOWL_R as f32 + 0.4
    }

    /// Make the Bonemarch, and the way to it.
    pub(super) fn march(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x626f_6e65);
        let first = self.buildings.len();
        let doors0 = self.doors.len();
        let mut elev = vec![0f32; N];
        self.march_ground(&mut elev, seed, &mut rng);
        for r in [HARGATH, ZHURR, JAW, UMMAT, KILN] {
            self.level_out(&mut elev, r.0, r.1, r.2, r.3, 2);
            for y in r.1..r.1 + r.3 {
                for x in r.0..r.0 + r.2 {
                    let i = idx(x, y);
                    self.t[i] = T_DIRT;
                    self.o[i] = O_NONE;
                }
            }
        }
        for r in [HARGATH, ZHURR, JAW] {
            self.empire_towns.push((r.0, r.1, r.0 + r.2, r.1 + r.3));
        }
        // the roads: from Hargath down to the Jaw, on to Zhurr, and one that
        // goes south from there and is not much used
        for (a, b, k) in [
            ((67, 1718), (100, 1753), 0xb1),
            ((127, 1753), (166, 1745), 0xb2),
            ((190, 1767), (198, 1787), 0xb3),
            ((108, 1761), (75, 1792), 0xb4),
        ] {
            for (x, y) in self.carve_road(a, b, seed ^ k) {
                for (dx, dy) in [(0, 0), (1, 0), (0, 1)] {
                    let i = idx(x + dx, y + dy);
                    elev[i] = elev[i].clamp(0.39, 0.44);
                }
            }
        }
        self.hargath();
        self.zhurr();
        self.jaw();
        self.ummat(&mut rng);
        self.kiln();
        self.terrace(&elev, tomb::TOMB_END, MAR_END);
        for r in [HARGATH, ZHURR, JAW, UMMAT, KILN] {
            for y in r.1 - 1..r.1 + r.3 + 1 {
                for x in r.0 - 1..r.0 + r.2 + 1 {
                    self.lv[idx(x, y)] = 0;
                    self.ramp[idx(x, y)] = false;
                }
            }
        }
        self.terrace_finish(tomb::TOMB_END, MAR_END);
        self.march_wild(&mut rng);
        self.thin_walls_from(first);
        let shut: Vec<usize> = self.doors[doors0..].to_vec();
        for &i in &shut {
            self.door[i] = 1.0;
        }
        let mid = (107, 1753);
        self.join_reach_rows(&[mid], tomb::TOMB_END, MAR_END);
        let a = self.gate_spot((206, 60), R_NORTH);
        self.clear_ring(a);
        let b = self.gate_spot((112, 1772), R_MARCH);
        self.clear_ring(b);
        self.gates.push(a);
        self.gates.push(b);
        self.join_reach_rows(&[mid, b], tomb::TOMB_END, MAR_END);
        for &i in &shut {
            self.door[i] = 0.0;
        }
        for k in self.gates.len() - 2..self.gates.len() {
            let (x, y) = self.gates[k];
            self.pois.push((gate_name(self.gate_leads_to(k)), x, y));
        }
        for (n, x, y) in [
            ("Hargath", STONE.0, STONE.1 + 2),
            ("Zhurr", 178, 1745),
            ("The Bowl", BOWL_GATE.0, BOWL_GATE.1 + 1),
            ("The Jaw", 113, 1754),
            ("Ummat", UMMAT.0 + 23, UMMAT.1 + 17),
            ("The Kiln", KILN.0 + 16, KILN.1 + 4),
            ("The Ribs", 146, 1752),
        ] {
            self.pois.push((n, x, y));
        }
    }

    fn march_ground(&mut self, elev: &mut [f32], seed: u32, rng: &mut Rng) {
        let s = seed ^ 0x626f;
        for y in tomb::TOMB_END..MAR_END {
            for x in 0..W {
                let i = idx(x, y);
                self.shade[i] = (hash(x, y, s ^ 0x55) * 255.0) as u8;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.road[i] = false;
                self.ramp[i] = false;
                self.res[i] = 12;
                self.lv[i] = 0;
                if y < MAR_Y0 {
                    self.t[i] = T_VOID;
                    continue;
                }
                let part = self.march_part(x, y);
                let f = fbm(x as f32 / 17.0, y as f32 / 17.0, s ^ 0x31);
                let e = match part {
                    0 => (0.42 + (f - 0.42) * 0.9).clamp(0.38, 0.66),
                    1 => (0.4 + (f - 0.45) * 0.3).clamp(0.375, 0.47),
                    // black pools, and what lies between them
                    _ => {
                        let pool = fbm(x as f32 / 8.0 + 9.0, y as f32 / 8.0, s ^ 0x47);
                        if pool > 0.57 {
                            0.2
                        } else {
                            0.385
                        }
                    }
                };
                elev[i] = e;
                self.t[i] = if e < 0.33 { T_WATER } else { T_GRASS };
                if self.t[i] != T_GRASS {
                    continue;
                }
                let r = rng.f();
                let dense = fbm(x as f32 / 10.0 + 40.0, y as f32 / 10.0, s ^ 0x77);
                self.o[i] = match part {
                    0 if r < if dense > 0.5 { 0.3 } else { 0.05 } => O_TREE,
                    0 if r > 0.985 => O_BOULDER,
                    0 if r > 0.95 => O_BUSH,
                    1 if r < 0.004 => O_TREE,
                    1 if r > 0.994 => O_BOULDER,
                    1 if r > 0.975 => O_BUSH,
                    2 if r < 0.16 => O_TREE,
                    2 if r > 0.95 => O_MUSHROOM,
                    2 if r > 0.9 => O_BUSH,
                    _ => O_NONE,
                };
                // the steppe is red where the grass has worn through
                if part == 1 && fbm(x as f32 / 7.0, y as f32 / 7.0, s ^ 0x99) > 0.52 {
                    self.t[i] = T_DIRT;
                    if self.o[i] == O_BUSH {
                        self.o[i] = O_NONE;
                    }
                }
            }
        }
        for (pts, w) in [
            (&[(0, 1686), (70, 1684), (150, 1688), (239, 1685)][..], 11.0),
            (&[(0, 1822), (120, 1823), (239, 1822)][..], 7.0),
            (&[(0, 1680), (1, 1750), (0, 1823)][..], 9.0),
            (&[(239, 1680), (238, 1750), (239, 1823)][..], 9.0),
            (&[(84, 1700), (120, 1712), (150, 1704)][..], 6.0),
        ] {
            self.range(elev, pts, w, s ^ 0xa1);
        }
    }

    /// Set down picture `k` of the march's.
    fn m_put(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        self.o[i] = O_PROP;
        self.style[i] = PAGE_TWO | if turn { FACE_S } else { 0 };
        self.res[i] = (P_MARCH + k - 256) as u8;
    }
    fn m_great(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        self.o[i] = O_PROP;
        self.style[i] = nyanza::SHEET_WILD | if turn { FACE_S } else { 0 };
        self.res[i] = nyanza::GREAT_WILD + k as u8;
    }
    fn m_try(&mut self, x: i32, y: i32, k: usize, turn: bool) -> bool {
        let i = idx(x, y);
        let free = self.o[i] == O_NONE
            && !self.road[i]
            && self.building_at(x, y).is_none()
            && matches!(self.t[i], T_GRASS | T_DIRT | T_SAND | T_COBBLE)
            && !self.npcs.iter().any(|n| (n.1, n.2) == (x, y));
        if free {
            self.m_put(x, y, k, turn);
        }
        free
    }
    fn m_path(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, t: u8) {
        for y in y0..y1 {
            for x in x0..x1 {
                let i = idx(x, y);
                if self.t[i] != T_FLOOR && self.o[i] != O_WALL {
                    self.t[i] = t;
                    self.o[i] = O_NONE;
                    self.style[i] = 0;
                    self.road[i] = true;
                }
            }
        }
    }

    /// The hold of the Boar.
    fn hargath(&mut self) {
        let (x0, y0, w, h) = HARGATH;
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        self.m_path(x0 + 2, y0 + 17, x0 + w + 1, y0 + 19, T_DIRT);
        self.m_path(x0 + 19, y0 + 9, x0 + 21, y0 + h - 2, T_DIRT);
        // stakes, all the way round; one gate, and it is to the east
        for x in x0..x0 + w {
            for y in [y0, y0 + h - 1] {
                self.m_put(x, y, M_STAKES, true);
            }
        }
        for y in y0 + 1..y0 + h - 1 {
            for x in [x0, x0 + w - 1] {
                if !self.road[idx(x, y)] {
                    self.m_put(x, y, M_STAKES, false);
                }
            }
        }
        // the hall, and whoever holds it
        let (hx, hy) = p(16, 2);
        self.emp_home(hx, hy, WALL_LONGHOUSE, 0);
        if let Some(b) = self.buildings.last_mut() {
            b.vendor = V_RAJA;
        }
        self.npcs.pop();
        self.compose.pop();
        let (x, y) = p(20, 9);
        self.npcs.push((V_RAJA, x, y));
        for (dx, dy, v) in [
            (3, 3, V_SMITH),
            (29, 3, V_HEALER),
            (3, 22, V_BARKEEP),
            (30, 22, V_PROV),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_shop(x, y, WALL_LONGHOUSE, v);
        }
        for (dx, dy) in [(3, 10), (29, 10), (11, 25), (22, 25)] {
            let (x, y) = p(dx, dy);
            self.emp_home(x, y, WALL_LONGHOUSE, 0);
        }
        // the stone, and room to be watched in
        for y in STONE.1 - 2..=STONE.1 + 2 {
            for x in STONE.0 - 3..=STONE.0 + 3 {
                let i = idx(x, y);
                self.o[i] = O_NONE;
                self.t[i] = T_DIRT;
            }
        }
        self.m_put(STONE.0, STONE.1, M_STONE, false);
        for (dx, dy, k, turn) in [
            (14, 9, M_TOTEM, false),
            (25, 9, M_TOTEM, true),
            (17, 14, M_DRUM, false),
            (23, 14, M_BENCH, false),
            (23, 21, M_BENCH, true),
            (16, 21, M_BENCH, false),
            (12, 7, M_RACK, true),
            (27, 7, M_RACK, true),
            (13, 20, M_SPIT, false),
            (26, 14, M_HIDE, false),
            (27, 15, M_HIDE, false),
            (12, 14, M_HIDE, true),
            (37, 15, M_BANNER, false),
            (37, 20, M_BANNER, false),
            (2, 16, M_SKULL, false),
            (36, 30, M_HIDE, true),
            (11, 30, M_RACK, true),
        ] {
            let (x, y) = p(dx, dy);
            self.m_try(x, y, k, turn);
        }
        // (round the second they have their feasts: `game/revel.rs`)
        for (dx, dy) in [(15, 21), (26, 19)] {
            let (x, y) = p(dx, dy);
            self.emp_put(x, y, O_FIRE, 0);
        }
        for (dx, dy) in [
            (17, 18),
            (23, 17),
            (18, 22),
            (24, 23),
            (12, 18),
            (30, 18),
            (9, 20),
            (22, 12),
            (15, 12),
            (28, 20),
        ] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        self.npcs.push((V_RAJA, STONE_POST.0, STONE_POST.1));
        // the mammoths' yard, outside the gate: they would not go through it
        for y in 1706..=1717 {
            for x in 71..=82 {
                let i = idx(x, y);
                let r = ((x - 76) as f32 / 6.4).hypot((y - 1711) as f32 / 6.2);
                if r < 1.0 && self.t[i] != T_WATER && !self.road[i] {
                    self.o[i] = O_NONE;
                    self.t[i] = if r < 0.75 { T_DIRT } else { T_GRASS };
                }
            }
        }
        for (x, y, k, turn) in [
            (71, 1714, M_BANNER, false),
            (72, 1708, M_TOTEM, false),
            (75, 1706, M_HIDE, false),
            (81, 1708, M_RACK, true),
            (82, 1712, M_BENCH, true),
        ] {
            self.m_try(x, y, k, turn);
        }
        self.npcs.push((V_RAJA, MAM_POST.0, MAM_POST.1));
        // where the race begins, and who has the string
        for (x, y) in [RACE_POST, (76, 1722), (73, 1720), (67, 1724), (76, 1721)] {
            let i = idx(x, y);
            if !self.road[i] && self.t[i] != T_WATER {
                self.o[i] = O_NONE;
            }
        }
        self.m_try(76, 1722, M_BETS, false);
        self.m_try(73, 1720, M_POLE, false);
        self.m_try(67, 1724, M_POLE, true);
        self.npcs.push((V_RAJA, RACE_POST.0, RACE_POST.1));
        for (dx, dy) in [(36, 16), (36, 20), (18, 11), (22, 10)] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_GUARD, x, y));
        }
    }

    /// The red city, and the Bowl in the middle of it.
    fn zhurr(&mut self) {
        let (x0, y0, w, h) = ZHURR;
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        self.m_path(x0 - 1, y0 + 20, x0 + w - 2, y0 + 23, T_COBBLE);
        self.m_path(x0 + 23, y0 + 27, x0 + 26, y0 + h + 1, T_COBBLE);
        self.m_path(x0 + 15, y0 + 12, x0 + 34, y0 + 31, T_COBBLE);
        for x in x0..x0 + w {
            for y in [y0, y0 + h - 1] {
                let i = idx(x, y);
                if !self.road[i] {
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_REDROCK;
                }
            }
        }
        for y in y0..y0 + h {
            for x in [x0, x0 + w - 1] {
                let i = idx(x, y);
                if !self.road[i] {
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_REDROCK;
                }
            }
        }
        for (dx, dy, v) in [
            (3, 3, V_SMITH),
            (13, 3, V_MAGE),
            (27, 3, V_BANKER),
            (37, 3, V_PROV),
            (3, 12, V_BARKEEP),
            (37, 12, V_HEALER),
            (3, 26, V_PROV),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_shop(x, y, WALL_REDROCK, v);
        }
        for (dx, dy) in [(37, 26), (3, 34), (13, 34), (29, 34), (38, 34)] {
            let (x, y) = p(dx, dy);
            self.emp_home(x, y, WALL_REDROCK, 0);
        }
        // the Bowl: a ring of stakes, sand in it, a gate, and benches
        let (cx, cy) = BOWL;
        for y in cy - 9..=cy + 9 {
            for x in cx - 9..=cx + 9 {
                let d = ((x - cx) as f32).hypot((y - cy) as f32);
                let i = idx(x, y);
                if d < BOWL_R as f32 + 0.4 {
                    self.t[i] = T_SAND;
                    self.o[i] = O_NONE;
                    self.road[i] = false;
                } else if DIRS.iter().any(|q| self.in_bowl(x + q.0, y + q.1)) {
                    self.t[i] = T_SAND;
                    self.m_put(x, y, M_STAKES, (x - cx).abs() < (y - cy).abs());
                }
            }
        }
        let (gx, gy) = BOWL_GATE;
        self.o[idx(gx, gy)] = O_NONE;
        self.style[idx(gx, gy)] = 0;
        for (dx, dy) in [
            (-8, -3),
            (-8, 3),
            (8, -3),
            (8, 3),
            (-4, -8),
            (4, -8),
            (-5, 8),
            (5, 8),
        ] {
            self.o[idx(cx + dx, cy + dy)] = O_NONE;
            self.m_put(cx + dx, cy + dy, M_BENCH, dx.abs() < dy.abs());
        }
        for (dx, dy, k, turn) in [
            (18, 15, M_TRIPOD, false),
            (30, 15, M_TRIPOD, false),
            (18, 27, M_TRIPOD, false),
            (30, 27, M_TRIPOD, false),
            (21, 29, M_BANNER, false),
            (27, 29, M_BANNER, true),
            (34, 24, M_CAGE, false),
            (35, 25, M_CAGE, true),
            (13, 25, M_CAGE, false),
            (12, 10, M_RACK, true),
            (22, 10, M_DRUM, false),
            (36, 10, M_RACK, true),
            (12, 31, M_HIDE, false),
            (21, 35, M_SKULL, false),
            (28, 30, M_CLAY, false),
            (2, 19, M_BANNER, false),
            (2, 24, M_BANNER, false),
        ] {
            let (x, y) = p(dx, dy);
            let i = idx(x, y);
            if self.o[i] == O_NONE && self.building_at(x, y).is_none() {
                self.m_put(x, y, k, turn);
            }
        }
        for (dx, dy) in [
            (15, 20),
            (33, 21),
            (22, 13),
            (26, 13),
            (18, 29),
            (30, 28),
            (8, 21),
            (40, 21),
            (24, 34),
            (14, 23),
            (34, 18),
            (12, 21),
            (24, 12),
            (22, 30),
        ] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        self.npcs.push((V_RAJA, PIT_POST.0, PIT_POST.1));
        for (dx, dy) in [(1, 19), (1, 23), (22, 41), (26, 41), (22, 28)] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_GUARD, x, y));
        }
    }

    /// The inn at the crossroads.
    fn jaw(&mut self) {
        let (x0, y0, w, _) = JAW;
        self.m_path(x0 - 1, y0 + 8, x0 + w + 1, y0 + 11, T_DIRT);
        self.m_path(x0 + 7, y0 + 11, x0 + 9, y0 + 18, T_DIRT);
        self.emp_shop(x0 + 3, y0 + 1, WALL_REDROCK, V_BARKEEP);
        self.emp_shop(x0 + 18, y0 + 1, WALL_REDROCK, V_PROV);
        self.m_great(x0 + 14, y0 + 14, art::VG_JAW, false);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)] {
            let i = idx(x0 + 14 + dx, y0 + 14 + dy);
            self.o[i] = O_PART;
            self.style[i] = 0;
        }
        for (dx, dy, k, turn) in [
            (12, 3, M_SPIT, false),
            (15, 5, M_BENCH, false),
            (22, 14, M_TRIPOD, false),
            (4, 13, M_CAGE, false),
            (25, 13, M_BANNER, false),
            (3, 16, M_SPINE, false),
        ] {
            self.m_try(x0 + dx, y0 + dy, k, turn);
        }
        for (dx, dy) in [(10, 9), (17, 9), (22, 11), (6, 12)] {
            self.npcs.push((V_FOLK, x0 + dx, y0 + dy));
        }
        self.npcs.push((V_GUARD, x0 + 2, y0 + 11));
    }

    /// What was a city. Whoever built it had longer legs.
    fn ummat(&mut self, rng: &mut Rng) {
        let (x0, y0, w, h) = UMMAT;
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = idx(x, y);
                let broken = hash(x, y, 0x0bad) < 0.24;
                self.t[i] = if broken { T_GRASS } else { T_COBBLE };
                self.road[i] = false;
            }
        }
        // walls of blocks, that have come down here and there
        for (ax, ay, bx, by) in [
            (2, 2, 44, 2),
            (2, 31, 44, 31),
            (2, 2, 2, 31),
            (43, 2, 43, 31),
            (12, 9, 12, 25),
            (32, 9, 32, 25),
            (12, 9, 32, 9),
            (12, 25, 32, 25),
        ] {
            let n: i32 = (bx - ax).max(by - ay);
            for k in 0..=n {
                let (dx, dy) = (ax + (bx - ax) * k / n, ay + (by - ay) * k / n);
                // (a way in, in the middle of every one of them)
                let gap = (k - n / 2).abs() <= 1 || rng.chance(0.28);
                if !gap {
                    self.m_put(x0 + dx, y0 + dy, M_BLOCK, bx > ax);
                }
            }
        }
        for (dx, dy, k) in [
            (7, 6, M_FACE),
            (38, 6, M_FACE),
            (7, 27, M_FACE),
            (38, 27, M_FACE),
            (17, 14, M_STAIR),
            (27, 14, M_STAIR),
            (17, 21, M_TRIPOD),
            (27, 21, M_TRIPOD),
            (22, 5, M_SKULL),
            (5, 16, M_SPINE),
            (40, 18, M_CAGE),
        ] {
            self.o[idx(x0 + dx, y0 + dy)] = O_NONE;
            self.m_put(x0 + dx, y0 + dy, k, dx > 22);
        }
        // and the one who is still sitting there
        let (cx, cy) = (x0 + 22, y0 + 15);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let i = idx(cx + dx, cy + dy);
                self.o[i] = O_PART;
                self.style[i] = 0;
            }
        }
        self.m_great(cx, cy, art::VG_SITTER, false);
    }

    /// Where the men of clay are fired.
    fn kiln(&mut self) {
        let (x0, y0, w, h) = KILN;
        self.m_path(x0 + 15, y0, x0 + 18, y0 + h - 10, T_COBBLE);
        // the chimney of it, and its mouth
        let (cx, cy) = (x0 + 16, y0 + h - 7);
        for dy in -2..=1 {
            for dx in -2..=2 {
                let i = idx(cx + dx, cy + dy);
                self.o[i] = O_PART;
                self.style[i] = 0;
            }
        }
        // somebody to sell the pots; and to see to it that they are pots
        self.npcs.push((V_PROV, KILN.0 + 19, KILN.1 + 21));
        self.m_great(cx, cy, art::VG_KILN, false);
        // rows of them, facing the road; not all of them only stand there
        for row in 0..3 {
            for k in 0..5 {
                for side in [-1, 1] {
                    let x = x0 + 16 + side * (4 + row * 3);
                    let y = y0 + 4 + k * 3;
                    let what = if (row * 5 + k) % 7 == 3 {
                        M_SHARDS
                    } else {
                        M_CLAY
                    };
                    self.m_try(x, y, what, side > 0);
                }
            }
        }
        for (dx, dy, k) in [
            (9, 20, M_HANDS),
            (24, 20, M_HANDS),
            (7, 22, M_SHARDS),
            (27, 21, M_SHARDS),
            (12, 22, M_TRIPOD),
            (21, 22, M_TRIPOD),
            (4, 3, M_BANNER),
            (w - 5, 3, M_BANNER),
        ] {
            self.m_try(x0 + dx, y0 + dy, k, dx > 16);
        }
    }

    /// What lies about in it, and what lives there.
    fn march_wild(&mut self, rng: &mut Rng) {
        // room for four mammoths abreast, where the race begins
        for y in 1716..1750 {
            for x in 68..98 {
                let i = idx(x, y);
                let near = (-3..=3).any(|dy| (-3..=3).any(|dx| self.road[idx(x + dx, y + dy)]));
                if near && matches!(self.o[i], O_TREE | O_BUSH | O_BOULDER) {
                    self.o[i] = O_NONE;
                }
            }
        }
        // the Ribs: pairs of them, over the road from the Jaw to Zhurr
        let way: Vec<i32> = (134..162)
            .map(|x| (1736..1766).find(|&y| self.road[idx(x, y)]).unwrap_or(1750))
            .collect();
        for (n, x) in (134..162).enumerate().step_by(5) {
            let y = way[n];
            for (dy, turn) in [(-3, false), (4, true)] {
                let i = idx(x, y + dy);
                if !self.road[i] && self.t[i] != T_WATER {
                    let k = if turn { art::VG_RIB2 } else { art::VG_RIB };
                    self.m_great(x, y + dy, k, true);
                }
            }
        }
        // the poles where it ends
        for (x, y, turn) in [(163, 1743, false), (163, 1753, true)] {
            self.m_try(x, y, M_POLE, turn);
        }
        // bones, where giants lay down
        for _ in 0..900 {
            let (x, y) = (rng.range(12, W - 12), rng.range(MAR_Y0 + 14, MAR_END - 10));
            let i = idx(x, y);
            let town = self.guarded(x, y)
                || [UMMAT, KILN].iter().any(|r| {
                    (r.0 - 2..r.0 + r.2 + 2).contains(&x) && (r.1 - 2..r.1 + r.3 + 2).contains(&y)
                });
            if town
                || self.o[i] != O_NONE
                || self.road[i]
                || !matches!(self.t[i], T_GRASS | T_DIRT)
                || DIRS.iter().any(|d| self.road[idx(x + d.0, y + d.1)])
            {
                continue;
            }
            let r = rng.f();
            match self.march_part(x, y) {
                1 if r < 0.12 => self.m_put(x, y, M_RIB, r < 0.06),
                1 if r < 0.17 => self.m_put(x, y, M_SPINE, r < 0.14),
                1 if r < 0.185 => self.m_put(x, y, M_SKULL, r < 0.178),
                0 if r < 0.03 => self.m_put(x, y, M_RIB, r < 0.015),
                2 if r < 0.05 => self.m_put(x, y, M_BLOCK, r < 0.025),
                2 if r < 0.07 => self.m_put(x, y, M_FACE, r < 0.06),
                _ => {}
            }
        }
        self.spawns.extend([
            ("mammoth", 120, 1732, 9, 3),
            ("mammoth", 150, 1742, 9, 3),
            ("wolf", 92, 1696, 10, 4),
            ("wolf", 128, 1722, 9, 4),
            ("wolf", 20, 1744, 8, 3),
            ("marchbear", 116, 1700, 8, 2),
            ("marchbear", 196, 1702, 9, 2),
            ("bonehound", 144, 1770, 10, 5),
            ("bonehound", 90, 1764, 8, 3),
            ("bonehound", 222, 1744, 6, 3),
            ("bonehound", 168, 1784, 8, 4),
            ("orc", 214, 1716, 7, 3),
            ("mireape", 24, 1770, 7, 3),
            ("mireape", 84, 1806, 8, 3),
            ("mireape", 53, 1804, 7, 3),
            ("stonewight", 47, 1787, 6, 3),
            ("stonewight", 57, 1799, 6, 3),
            ("claysoldier", 166, 1772, 6, 3),
            ("claysoldier", 222, 1772, 6, 4),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bonemarch_can_be_come_to_and_walked_about_in() {
        for seed in [1, 42, 1997, 7, 640] {
            let mut m = generate(seed);
            let n = m.gates.len();
            let (a, b) = (m.gates[n - 2], m.gates[n - 1]);
            assert_eq!(
                (m.realm(a.0, a.1), m.realm(b.0, b.1)),
                (R_NORTH, R_MARCH),
                "seed {seed}"
            );
            for d in m.doors.clone() {
                m.door[d] = 1.0;
            }
            let mut n = 0;
            for (v, x, y) in m.npcs.clone() {
                let home = (m.building_at(x, y)).is_some_and(|b| m.buildings[b].vendor == V_FOLK);
                if m.realm(x, y) == R_MARCH && !home {
                    n += 1;
                    assert!(
                        m.passable(x, y) && m.reach[idx(x, y)],
                        "seed {seed}: {v} at {x},{y}"
                    );
                }
            }
            assert!(n > 45, "{n} of them");
            // into the ring, to the stone, among the ruins, to the kiln
            for (x, y) in [
                BOWL,
                BOWL_GATE,
                (STONE.0, STONE.1 + 1),
                (UMMAT.0 + 22, UMMAT.1 + 19),
                (KILN.0 + 16, KILN.1 + 6),
                (113, 1754),
            ] {
                assert!(
                    m.find_path_as(b.0 + 1, b.1 + 1, x, y, 1, PERSON).is_some(),
                    "seed {seed}: no way to {x},{y}"
                );
            }
            // the ring has one way in, and that is the gate
            m.o[idx(BOWL_GATE.0, BOWL_GATE.1)] = O_WALL;
            assert!(m
                .find_path_as(BOWL.0, BOWL.1, 176, 1745, 1, PERSON)
                .is_none());
            let parts: std::collections::HashSet<u8> = (MAR_Y0..MAR_END)
                .flat_map(|y| (0..W).map(move |x| (x, y)))
                .map(|(x, y)| m.march_part(x, y))
                .collect();
            assert_eq!(parts.len(), 3);
        }
    }
}
