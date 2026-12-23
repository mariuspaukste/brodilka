//! The Chinese Empire, a realm of its own in the last band of the map: from
//! the Gobi and the Great Wall in the north down over two great rivers to
//! the warm sea. Nothing joins it to the rest but the moongates.
//!
//! From north to south:
//!
//! - **the steppe and the Gobi**: open grass, the nomads' round tents, and in
//!   the north-west the dunes, with **Crescent Moon Spring** in them;
//! - **the Great Wall** from the western mountains to the sea, one gate in
//!   it, **the Jade Gate**;
//! - **Chang'an**, the capital: grey walls, two avenues, the Imperial City,
//!   the pagoda, the terracotta watch, the examination hall;
//! - **the Yellow River**, and south of it the hills, with **Jingdezhen**, the
//!   kiln town, its dragon kilns climbing the slope; the tea gardens; and in
//!   the east **the karst**, a drowned country of stone teeth;
//! - **the Grand Canal** between the two rivers;
//! - **the Long River**, and at its mouth **Suzhou**, the city of water:
//!   white walls and black tiles along canals, humped bridges, the Garden of
//!   the Humble Clerk;
//! - in the south-west **the Yellow Mountains**, the **Cloud Monastery** up
//!   among the bent pines, and the **Great Buddha** below it; rice in steps
//!   down to the plain; the round earthen houses of the hill folk;
//! - **Quanzhou** on the southern sea, the port of the whole world: red brick
//!   and swallowtail roofs, junks at the quays, twin stone pagodas, the
//!   foreigners' quarter and the lighthouse.
//!
//! Its land is drawn from its own stream of chance, so nothing else of a
//! seed's world hangs on it.
use super::empires::{CYPRESS, OLIVE};
use super::vela::{VELA_END, VELA_Y0};
use super::*;

/// the band of rows it lies in, first and one past the last
pub const CH_Y0: i32 = 912;
pub const CH_Y1: i32 = 1148;
/// one past the last row of the realm (and of the map)
pub const CH_END: i32 = 1152;
/// where China was before it had a band of its own: what is marked there,
/// in an old save or a studio plan, has moved by this much
pub const MOVED: (i32, i32) = (-66, 326);

/// Chang'an, walls included: x, y, w, h
pub const CHANGAN: (i32, i32, i32, i32) = (90, 978, 56, 48);
/// the kiln town
pub const JINGDEZHEN: (i32, i32, i32, i32) = (66, 1050, 32, 24);
/// the city of water
pub const SUZHOU: (i32, i32, i32, i32) = (166, 1092, 54, 44);
/// the port
pub const QUANZHOU: (i32, i32, i32, i32) = (94, 1104, 50, 34);
/// the monastery in the Yellow Mountains
/// the towns that trade, as in `economy::TOWN_NAMES`
const TRADE_TOWNS: [(i32, i32, i32, i32); 5] =
    [CHANGAN, SUZHOU, JINGDEZHEN, QUANZHOU, (6, 770, 224, 120)];
/// in Velaquara, the quay by the harbour, and where its ships lie
const VELA_QUAY: (i32, i32) = (227, 846);
const VELA_BERTH: (i32, i32) = (234, 847);
pub const CLOUDS: (i32, i32, i32, i32) = (24, 1096, 18, 16);
/// the column of the Great Wall's one gate, and the row it runs about
pub const JADE_GATE: i32 = 120;
const WALL_ROW: i32 = 956;

/// style bits of an `O_PROP` that say which sheet its picture is on
/// (`bake/china.rs`): the small, the great
pub const SHEET_CHINA: u8 = 1;
pub const SHEET_GREAT: u8 = 2;

/// A place marked on the map as it was, before China moved.
pub fn moved(x: i32, y: i32) -> (i32, i32) {
    if x >= empires::EMP_SPLIT && (empires::EMP_Y0 - 2..empires::EMP_END).contains(&y) {
        ((x + MOVED.0).clamp(1, W - 2), y + MOVED.1)
    } else {
        (x, y)
    }
}

use crate::bake::china as art;

impl Map {
    /// In the Chinese Empire's land.
    pub fn chinese(&self, x: i32, y: i32) -> bool {
        inb(x, y) && y >= CH_Y0 - 2
    }
    /// In one of its cities (with a margin).
    pub fn in_changan(&self, x: i32, y: i32) -> bool {
        near(CHANGAN, x, y, 3)
    }
    pub fn in_suzhou(&self, x: i32, y: i32) -> bool {
        near(SUZHOU, x, y, 1)
    }
    pub fn in_quanzhou(&self, x: i32, y: i32) -> bool {
        near(QUANZHOU, x, y, 1)
    }
    /// The city whose market a place in China goes by (its number in
    /// `economy::TOWN_NAMES`): the nearest, and not too far away.
    pub fn trade_town(&self, x: i32, y: i32) -> Option<usize> {
        if self.in_vela(x, y) {
            return Some(crate::economy::VELA);
        }
        (0..4)
            .map(|t| (self.city_away(t, x, y), t))
            .min()
            .filter(|&(d, _)| d <= 40 && self.chinese(x, y))
            .map(|(_, t)| t)
    }
    /// Where the towns trade with one another, and it is kept account of:
    /// China, and Velaquara over the sea.
    pub fn trade_land(&self, x: i32, y: i32) -> bool {
        self.chinese(x, y) || self.in_vela(x, y)
    }
    /// How many tiles a place is outside a city (by its number, as above).
    pub fn city_away(&self, t: usize, x: i32, y: i32) -> i32 {
        let (x0, y0, w, h) = TRADE_TOWNS[t];
        let dx = (x0 - x).max(x - (x0 + w - 1)).max(0);
        let dy = (y0 - y).max(y - (y0 + h - 1)).max(0);
        dx.max(dy)
    }
    /// And the middle of one.
    pub fn city_mid(&self, t: usize) -> (i32, i32) {
        if t == crate::economy::VELA {
            return VELA_QUAY;
        }
        let (x, y, w, h) = TRADE_TOWNS[t];
        (x + w / 2, y + h / 2)
    }
    /// The way goods go from one city to another (numbers as in
    /// `economy::TOWN_NAMES`), square to the streets and by the roads where
    /// there are any; or by water, for those that send by boat.
    pub fn goods_way(&self, from: usize, to: usize, water: bool) -> Vec<(i32, i32)> {
        let (a, b) = (self.city_mid(from), self.city_mid(to));
        self.way_between((CH_Y0, CH_Y1), a, b, water)
    }
    /// The way of the ships between Quanzhou and Velaquara: out to the edge
    /// of the one sea, and from the edge of the other in to the harbour. The
    /// open sea between is not on any map.
    pub fn sea_way(&self) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
        // (a berth of their own, along the quay from the junks')
        let (x, y) = self.city_mid(crate::economy::PORT);
        let port = (x - 13, y + 14);
        (
            self.way_between((CH_Y0, CH_Y1), port, (W - 2, CH_Y1 - 30), true),
            self.way_between((VELA_Y0, VELA_END), (W - 2, VELA_END - 3), VELA_BERTH, true),
        )
    }
    /// The cheapest way between the open places nearest to two others, in a
    /// band of rows.
    fn way_between(
        &self,
        (y0, y1): (i32, i32),
        from: (i32, i32),
        to: (i32, i32),
        water: bool,
    ) -> Vec<(i32, i32)> {
        let n = (W * (y1 - y0)) as usize;
        let ix = |x: i32, y: i32| ((y - y0) * W + x) as usize;
        let open = |x: i32, y: i32| {
            if x < 1 || y < y0 + 1 || x >= W - 1 || y >= y1 - 1 {
                return false;
            }
            let i = idx(x, y);
            if water {
                self.t[i] == T_BRIDGE || self.t[i] == T_WATER && !blocks(self.o[i])
            } else {
                self.passable(x, y) && self.reach[i] && self.building_at(x, y).is_none()
            }
        };
        // out from where it starts, cheapest first
        let mut cost = vec![u32::MAX; n];
        let mut back = vec![usize::MAX; n];
        let mut heap = std::collections::BinaryHeap::new();
        // (the sea and all that runs into it is one water)
        let sea = || {
            let mut seen = vec![false; n];
            let mut next: Vec<(i32, i32)> = ((y0 + y1) / 2..y1 - 1)
                .map(|y| (W - 2, y))
                .filter(|&(x, y)| open(x, y))
                .collect();
            while let Some((x, y)) = next.pop() {
                if !open(x, y) || std::mem::replace(&mut seen[ix(x, y)], true) {
                    continue;
                }
                next.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
            seen
        };
        let seen = if water { sea() } else { vec![] };
        let near = |(cx, cy): (i32, i32)| {
            let mut best = None;
            for y in (cy - 40).max(y0 + 1)..(cy + 40).min(y1 - 1) {
                for x in (cx - 40).max(1)..(cx + 40).min(W - 1) {
                    if open(x, y) && (water && seen[ix(x, y)] || !water && self.road[idx(x, y)]) {
                        let d = (x - cx).pow(2) + (y - cy).pow(2);
                        if best.is_none_or(|(b, _)| d < b) {
                            best = Some((d, (x, y)));
                        }
                    }
                }
            }
            best.map(|(_, p)| p)
        };
        let (Some(a), Some(b)) = (near(from), near(to)) else {
            return vec![];
        };
        cost[ix(a.0, a.1)] = 0;
        heap.push(std::cmp::Reverse((0u32, a)));
        while let Some(std::cmp::Reverse((c, (x, y)))) = heap.pop() {
            if (x, y) == b {
                break;
            }
            if c > cost[ix(x, y)] {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if (dx, dy) == (0, 0) || !open(nx, ny) || !open(nx, y) || !open(x, ny) {
                        continue;
                    }
                    if !water && !self.edges_clear(x, y, dx, dy, 0) {
                        continue;
                    }
                    // off the road is slow going; a boat keeps off the banks
                    let rough = if water {
                        (-1..=1).any(|v| (-1..=1).any(|u| !open(nx + u, ny + v)))
                    } else {
                        !self.road[idx(nx, ny)] && self.t[idx(nx, ny)] != T_COBBLE
                    };
                    let step = if dx != 0 && dy != 0 { 14 } else { 10 };
                    let nc = c + if rough { step * 3 } else { step };
                    if nc < cost[ix(nx, ny)] {
                        cost[ix(nx, ny)] = nc;
                        back[ix(nx, ny)] = ix(x, y);
                        heap.push(std::cmp::Reverse((nc, (nx, ny))));
                    }
                }
            }
        }
        let mut k = ix(b.0, b.1);
        if cost[k] == u32::MAX {
            return vec![];
        }
        let mut way = vec![b];
        while back[k] != usize::MAX {
            k = back[k];
            way.push((k as i32 % W, k as i32 / W + y0));
        }
        way.reverse();
        way
    }
    /// The dunes of its north-west.
    pub fn in_gobi(&self, x: i32, y: i32) -> bool {
        self.chinese(x, y) && y < WALL_ROW - 6 && x < 62
    }

    /// Make China.
    pub(super) fn china(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0xc417_a5e1);
        let first = self.buildings.len();
        let doors0 = self.doors.len();
        let towns0 = self.empire_towns.len();
        let ankhs0 = self.ankhs.len();
        for y in CH_Y0 - 4..CH_END {
            for x in 0..W {
                let i = idx(x, y);
                self.t[i] = if y < CH_Y0 { T_VOID } else { T_WATER };
                self.o[i] = O_NONE;
            }
        }
        let mut elev = vec![0f32; N];
        self.china_ground(&mut elev, seed);
        self.china_waters(seed);
        self.changan(&mut elev, &mut rng);
        self.great_wall(&mut elev, seed);
        self.jingdezhen(&mut elev, &mut rng);
        self.suzhou(&mut elev, &mut rng);
        self.quanzhou(&mut elev, &mut rng);
        self.yellow_mountains(&mut elev, seed);
        self.china_roads(seed);
        self.china_country(&mut elev, &mut rng, seed);
        // the terraces, the towns flat
        self.terrace(&elev, CH_Y0 - 2, CH_END);
        let mut flats: Vec<(i32, i32, i32, i32)> = self.empire_towns[towns0..].to_vec();
        for &(ax, ay) in &self.ankhs[ankhs0..] {
            flats.push((ax, ay, ax + 1, ay + 1));
        }
        flats.extend([
            CRESCENT,
            (JADE_GATE + 1, 940, JADE_GATE + 8, 947),
            TULOU_LAND,
        ]);
        for (x0, y0, x1, y1) in flats {
            for y in y0 - 2..y1 + 2 {
                for x in x0 - 2..x1 + 2 {
                    if inb(x, y) && !matches!(self.t[idx(x, y)], T_WATER | T_MOUNT | T_VOID) {
                        self.lv[idx(x, y)] = if (x0, y0) == (CLOUDS.0, CLOUDS.1) {
                            3
                        } else {
                            1
                        };
                    }
                }
            }
        }
        self.rice_levels();
        // the quays of Suzhou and Quanzhou stand a step over the water, and
        // their bridges with them
        self.terrace_finish(CH_Y0 - 2, CH_END);
        self.china_bridges();
        self.thin_walls_from(first);
        let shut: Vec<usize> = self.doors[doors0..].to_vec();
        for &i in &shut {
            self.door[i] = 1.0;
        }
        self.join_reach_rows(&self.china_seeds(), CH_Y0 - 2, CH_END);
        for &i in &shut {
            self.door[i] = 0.0;
        }
    }
    /// Its gates once set down, what can be walked to is marked again.
    pub(super) fn china_reach(&mut self) {
        let mut seeds = self.china_seeds();
        seeds.extend(self.gates[14..].iter().filter(|g| g.1 >= CH_Y0).copied());
        self.join_reach_rows(&seeds, CH_Y0 - 2, CH_END);
    }
    fn china_seeds(&self) -> Vec<(i32, i32)> {
        let (cx, cy, cw, _) = CHANGAN;
        vec![(cx + cw / 2, cy + 30)]
    }

    /// The lie of the land.
    fn china_ground(&mut self, elev: &mut [f32], seed: u32) {
        let s = seed ^ 0x0043_6869;
        let mut rng = Rng::new(s as u64);
        let mid = |r: (i32, i32, i32, i32)| (r.0 + r.2 / 2, r.1 + r.3 / 2);
        let flat: [((i32, i32), f32); 14] = [
            (mid(CHANGAN), 38.0),
            (mid(JINGDEZHEN), 22.0),
            (mid(SUZHOU), 34.0),
            (mid(QUANZHOU), 32.0),
            (mid(CLOUDS), 16.0),
            ((JADE_GATE, WALL_ROW), 13.0),
            ((JADE_GATE + 4, 943), 10.0),
            ((76, 998), 12.0),
            ((30, 932), 18.0),
            ((130, 1064), 14.0),
            ((66, 1108), 16.0),
            ((78, 1126), 12.0),
            ((206, 1010), 14.0),
            ((44, 1050), 10.0),
        ];
        for y in CH_Y0..CH_Y1 {
            for x in 0..W {
                let i = idx(x, y);
                let mut e = fbm(x as f32 / 26.0, y as f32 / 26.0, s) + 0.03;
                let sea = (W - 1 - x).min((CH_Y1 - 1 - y) * 2) as f32;
                if sea < 14.0 {
                    e -= (14.0 - sea) * 0.045;
                }
                for &((px, py), r) in &flat {
                    let d = (((x - px).pow(2) + (y - py).pow(2)) as f32).sqrt();
                    if d < r {
                        e += (0.5 - e) * ((r - d) / (r * 0.4)).min(1.0);
                    }
                }
                elev[i] = e;
                self.shade[i] = (hash(x, y, s ^ 0x55) * 255.0) as u8;
                let mo = fbm(x as f32 / 18.0 + 50.0, y as f32 / 18.0 + 50.0, s ^ 0x77);
                // the Gobi: sand, its edge ragged
                let dry = (WALL_ROW - 8 - y) as f32 * 0.9
                    + (58 - x) as f32
                    + (fbm(x as f32 / 7.0, y as f32 / 7.0, s ^ 0x91) - 0.5) * 34.0;
                let gobi = y < WALL_ROW - 6 && x < 62 && dry > 18.0;
                self.t[i] = if e < 0.32 && !gobi {
                    T_WATER
                } else if e < 0.35 || gobi && e < 0.69 {
                    T_SAND
                } else if e < 0.7 {
                    T_GRASS
                } else {
                    T_MOUNT
                };
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.res[i] = 12;
                if gobi && hash(x, y, s ^ 0x93) < 0.012 {
                    self.o[i] = O_BONES;
                }
                if self.t[i] != T_GRASS {
                    continue;
                }
                let r = rng.f();
                // the steppe is bare; the south is thick with trees
                let steppe = y < WALL_ROW;
                let wood = if steppe { 0.03 } else { 0.4 };
                self.o[i] = if mo > 0.55 && r < wood || r < if steppe { 0.006 } else { 0.035 } {
                    O_TREE
                } else if r < 0.06 {
                    O_BUSH
                } else if r < 0.08 {
                    O_FLOWERS
                } else {
                    O_NONE
                };
                if mo < 0.34 && rng.f() < 0.05 {
                    self.t[i] = T_DIRT;
                }
            }
        }
        // the western mountains, the northern, and the Yellow Mountains
        self.range(
            elev,
            &[(3, 958), (6, 990), (4, 1030), (8, 1064)],
            9.0,
            s ^ 0xa3,
        );
        self.range(elev, &[(66, 913), (140, 912), (236, 914)], 5.0, s ^ 0xa4);
        self.range(
            elev,
            &[(12, 1086), (8, 1104), (16, 1124), (36, 1128)],
            11.0,
            s ^ 0xa5,
        );
        self.range(
            elev,
            &[(20, 1086), (38, 1084), (50, 1096), (50, 1112)],
            8.0,
            s ^ 0xa6,
        );
    }

    /// The Yellow River, the Long River and the Grand Canal.
    fn china_waters(&mut self, seed: u32) {
        self.carve_river(
            &[
                (14, 1006),
                (40, 1010),
                (62, 1018),
                (80, 1034),
                (104, 1038),
                (130, 1034),
                (150, 1042),
                (176, 1036),
                (206, 1044),
                (242, 1038),
            ],
            seed ^ 0x3e1,
        );
        self.carve_river(
            &[
                (16, 1076),
                (42, 1082),
                (70, 1084),
                (100, 1080),
                (130, 1086),
                (156, 1080),
                (190, 1084),
                (242, 1078),
            ],
            seed ^ 0x3e2,
        );
        for y in 1040..1104 {
            for x in GRAND..GRAND + 3 {
                let i = idx(x, y);
                self.t[i] = T_WATER;
                self.o[i] = O_NONE;
            }
            // stone along it, and a towpath
            for x in [GRAND - 1, GRAND + 3] {
                let i = idx(x, y);
                if self.t[i] != T_WATER && self.t[i] != T_BRIDGE {
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_NONE;
                }
            }
            if y % 5 == 0 {
                for (x, v) in [(GRAND - 3, 0), (GRAND + 5, 1)] {
                    self.c_put(x, y, art::C_WILLOW + v, false);
                }
            }
        }
        for y in [1050, 1066, 1090] {
            self.c_bridge(GRAND - 1, y, GRAND + 3, y + 1);
        }
        for y in [1046, 1059, 1073] {
            self.o[idx(GRAND + 1, y)] = O_PROP;
            self.style[idx(GRAND + 1, y)] = SHEET_CHINA | FACE_S;
            self.res[idx(GRAND + 1, y)] = art::C_SAMPAN as u8;
        }
        self.pois.push(("Yellow River", 60, 1018));
        self.pois.push(("Long River", 90, 1082));
        self.pois.push(("Grand Canal", GRAND + 1, 1060));
    }

    // ------------------------------------------------------------- helpers

    /// Set down picture `k` of China's small sheet on bare ground; `solid`
    /// things stand in the way.
    fn c_set(&mut self, x: i32, y: i32, k: usize, solid: bool, turn: bool) {
        let i = idx(x, y);
        self.o[i] = if solid { O_PROP } else { O_PROP_SOFT };
        self.style[i] = SHEET_CHINA | if turn { FACE_S } else { 0 };
        self.res[i] = k as u8;
    }
    fn c_put(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        if inb(x, y) && !self.npcs.iter().any(|n| (n.1, n.2) == (x, y)) {
            let i = idx(x, y);
            if self.o[i] == O_NONE
                && !self.road[i]
                && !matches!(self.t[i], T_WATER | T_MOUNT | T_VOID | T_FLOOR | T_BRIDGE)
            {
                let soft = matches!(k, art::C_PADDY..=9 | art::C_LANTERNS | art::C_MOONGATE);
                self.c_set(x, y, k, !soft, turn);
            }
        }
    }
    /// One of the great ones, at (x, y), whatever stood there; what else of
    /// the ground it covers is shut (`part`: tiles from it).
    fn c_great(&mut self, x: i32, y: i32, k: usize, turn: bool, part: &[(i32, i32)]) {
        let i = idx(x, y);
        self.o[i] = if part.is_empty() { O_PROP_SOFT } else { O_PROP };
        self.style[i] = SHEET_GREAT | if turn { FACE_S } else { 0 };
        self.res[i] = k as u8;
        for &(dx, dy) in part {
            let (dx, dy) = if turn { (dy, dx) } else { (dx, dy) };
            if inb(x + dx, y + dy) {
                let j = idx(x + dx, y + dy);
                self.o[j] = O_PART;
                self.style[j] = 0;
            }
        }
    }
    /// A bridge over water: boards for now, stone once the levels are set.
    fn c_bridge(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = idx(x, y);
                self.t[i] = T_BRIDGE;
                self.o[i] = O_NONE;
                self.road[i] = true;
            }
        }
    }
    /// The cities' bridges are of stone, and level with the streets.
    fn china_bridges(&mut self) {
        for r in [SUZHOU, QUANZHOU] {
            for y in r.1 - 2..(r.1 + r.3 + 10).min(CH_END) {
                for x in r.0 - 2..r.0 + r.2 + 2 {
                    let i = idx(x, y);
                    if self.t[i] == T_BRIDGE {
                        self.t[i] = T_COBBLE;
                        self.lv[i] = 1;
                        self.ramp[i] = false;
                    }
                }
            }
        }
    }
    fn clear_town(&mut self, elev: &mut [f32], r: (i32, i32, i32, i32), t: u8) {
        let (x0, y0, w, h) = r;
        self.level_out(elev, x0, y0, w, h, 3);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = idx(x, y);
                self.t[i] = t;
                self.o[i] = O_NONE;
                self.road[i] = false;
            }
        }
    }
    fn folk_at(&mut self, x0: i32, y0: i32, v: usize, spots: &[(i32, i32)]) {
        for &(dx, dy) in spots {
            self.npcs.push((v, x0 + dx, y0 + dy));
        }
    }

    // ----------------------------------------------------------- Chang'an

    fn changan(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (x0, y0, w, h) = CHANGAN;
        self.clear_town(elev, CHANGAN, T_GRASS);
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        let [_, sg, wg, eg] = self.ring_wall(
            CHANGAN,
            [false, true, true, true],
            WALL_GREATWALL,
            WALL_GREATTOWER,
            12,
        );
        // the avenues: south from the Imperial City's gate, west to east
        let ax = sg.0;
        self.street((ax, y0 + 17), (ax, y0 + h - 2), 2);
        self.street((x0 + 1, wg.1), (x0 + w - 2, eg.1), 2);
        // the Imperial City: red walls round the Emperor's hall
        let (ix, iy) = p(20, 2);
        let (iw, ih) = (17, 15);
        for y in iy..iy + ih {
            for x in ix..ix + iw {
                self.set(x, y, T_COBBLE, O_NONE);
            }
        }
        self.emp_wall((ix, iy), (ix + iw - 1, iy), WALL_CHPALACE);
        self.emp_wall((ix, iy), (ix, iy + ih - 1), WALL_CHPALACE);
        self.emp_wall((ix + iw - 1, iy), (ix + iw - 1, iy + ih - 1), WALL_CHPALACE);
        self.emp_wall((ix, iy + ih - 1), (ax - 1, iy + ih - 1), WALL_CHPALACE);
        self.emp_wall(
            (ax + 2, iy + ih - 1),
            (ix + iw - 1, iy + ih - 1),
            WALL_CHPALACE,
        );
        let (kx, ky) = (ax - 5, iy + 2);
        self.keep_styled(kx, ky, V_RAJA, WALL_CHPALACE);
        self.street((ax, ky + 8), (ax, iy + ih - 1), 2);
        // stone lions at its gate, lanterns, guards
        for x in [ax - 1, ax + 2] {
            self.o[idx(x, iy + ih)] = O_STATUE;
            self.style[idx(x, iy + ih)] = 2;
        }
        for (x, y) in [
            (ix + 1, iy + 12),
            (ix + iw - 2, iy + 12),
            (ix + 1, iy + 1),
            (ix + iw - 2, iy + 1),
        ] {
            self.o[idx(x, y)] = O_LAMP;
        }
        self.c_set(ix + 4, iy + 11, art::C_DING, true, false);
        self.c_set(ix + iw - 5, iy + 11, art::C_DING, true, false);
        // the terracotta watch, down both sides of the court
        for k in 0..3 {
            self.c_set(ix + 1, iy + 3 + k * 2, art::C_WARRIOR, true, false);
            self.c_set(ix + iw - 2, iy + 3 + k * 2, art::C_WARRIOR, true, true);
        }
        for (x, y) in [
            (ax, iy + ih + 1),
            (ax + 1, iy + ih + 1),
            (kx + 4, ky + 9),
            (kx + 7, ky + 9),
            (ix + 3, iy + 12),
            (ix + iw - 4, iy + 12),
        ] {
            self.npcs.push((V_GUARD, x, y));
        }
        // the trades in courtyard houses: the west quarter
        self.emp_shop(x0 + 3, y0 + 2, WALL_CHINA, V_SMITH);
        self.emp_shop(x0 + 3, y0 + 9, WALL_CHINA, V_MAGE);
        self.add_floors(x0 + 3, y0 + 9, &[ROOM_FLAT]);
        self.emp_shop(x0 + 3, y0 + 16, WALL_CHINA, V_PROV);
        self.emp_shop(x0 + 11, y0 + 25, WALL_CHINA, V_BARKEEP);
        self.add_floors(x0 + 11, y0 + 25, &[ROOM_FLAT]);
        self.emp_shop(x0 + 11, y0 + 16, WALL_CHINA, V_BANKER);
        self.emp_shop(x0 + 40, y0 + 16, WALL_CHINA, V_HEALER);
        // homes
        for (dx, dy, up) in [
            (11, 2, 0),
            (11, 9, 1),
            (3, 32, 0),
            (3, 39, 1),
            (11, 33, 0),
            (38, 2, 1),
            (46, 2, 0),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_home(x, y, WALL_CHINA, up);
        }
        // the examination hall, a drum and a bell before it
        self.emp_shop(x0 + 31, y0 + 32, WALL_CHPALACE, V_LIBRARIAN);
        self.c_put(x0 + 39, y0 + 38, art::C_DRUM, false);
        self.c_put(x0 + 29, y0 + 38, art::C_BELL, false);
        // the pagoda and its temple in the south-east
        let (gx, gy) = p(44, 30);
        self.pagoda(gx, gy, 7);
        self.emp_shop(x0 + 44, y0 + 39, WALL_CHPALACE, V_HEALER);
        self.c_put(gx + 1, gy + 8, art::C_DING, false);
        // the garden pond, willows and cherries round it
        let (qx, qy) = p(42, 10);
        self.tank(qx, qy, 7, 4);
        for (dx, dy) in [(2, 1), (4, 2)] {
            self.c_set(qx + dx, qy + dy, art::C_LOTUS, false, false);
        }
        self.c_put(qx - 1, qy + 5, art::C_WILLOW, false);
        self.c_put(qx + 8, qy + 1, art::C_WILLOW + 1, false);
        self.c_put(qx + 3, qy - 1, art::C_SCHOLAR, false);
        for (dx, dy) in [(7, 5), (-2, 1)] {
            self.emp_put(qx + dx, qy + dy, O_TREE, 0);
        }
        // the markets, east and west of the avenue
        for (dx, dy, k, turn) in [
            (20, 20, art::C_STALL, false),
            (23, 20, art::C_STALL + 1, false),
            (34, 20, art::C_STALL + 1, true),
            (37, 27, art::C_STALL, true),
            (21, 27, art::C_PORCELAIN, false),
            (36, 20, art::C_VASE, false),
            (24, 27, art::C_CAMEL, false),
            (38, 24, art::C_SEDAN, true),
        ] {
            let (x, y) = p(dx, dy);
            self.c_put(x, y, k, turn);
        }
        for (dx, dy, o) in [(33, 27, O_SACKS), (34, 27, O_JARS), (20, 24, O_SACKS)] {
            let (x, y) = p(dx, dy);
            self.emp_put(x, y, o, 0);
        }
        // an arch over the avenue each side of the crossing, red lanterns
        self.c_great(ax, wg.1 + 5, art::G_PAIFANG, true, &[]);
        self.c_great(x0 + w - 9, wg.1, art::G_PAIFANG, false, &[]);
        for k in 0..6 {
            let y = y0 + 19 + k * 5;
            if (y - wg.1).abs() > 2 {
                self.emp_put(ax - 1, y, O_LAMP, 0);
                self.emp_put(ax + 2, y, O_LAMP, 0);
            }
        }
        for k in 0..7 {
            let x = x0 + 4 + k * 8;
            if (x - ax).abs() > 2 {
                self.emp_put(x, wg.1 - 1, O_LAMP, 0);
            }
        }
        for _ in 0..30 {
            let (dx, dy) = (rng.range(2, w - 3), rng.range(18, h - 3));
            let (x, y) = (x0 + dx, y0 + dy);
            // (clear of the markets, and of the hall's steps)
            let open = (19..30).contains(&dy) || dy > 36 && (26..43).contains(&dx);
            if !open && !self.crowded(x, y) && self.tile(x, y) == T_GRASS {
                self.emp_put(x, y, O_TREE, 0);
            }
        }
        // guards at the gates, folk about the avenues
        for (x, y) in [
            (sg.0, sg.1 - 1),
            (sg.0 + 1, sg.1 - 1),
            (wg.0 + 1, wg.1),
            (wg.0 + 1, wg.1 + 1),
            (eg.0 - 1, eg.1),
            (eg.0 - 1, eg.1 + 1),
        ] {
            self.npcs.push((V_GUARD, x, y));
        }
        self.folk_at(
            x0,
            y0,
            V_FOLK,
            &[
                (22, 22),
                (33, 26),
                (26, 33),
                (16, 23),
                (40, 24),
                (29, 41),
                (20, 30),
                (36, 23),
                (30, 24),
            ],
        );
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        self.pois.push(("Chang'an", x0 + w / 2, y0 + h / 2));
        self.pois.push(("Imperial City", ax, iy + 7));
        self.pois.push(("Pagoda", gx + 3, gy + 3));
        self.pois.push(("Examination Hall", x0 + 35, y0 + 35));
    }
    fn crowded(&self, x: i32, y: i32) -> bool {
        (-1..=1).any(|dy| {
            (-1..=1).any(|dx| matches!(self.obj(x + dx, y + dy), O_WALL | O_DOOR | O_SIGN))
        })
    }

    // ---------------------------------------------------------- Jingdezhen

    /// The kiln town: three dragon kilns, the potters' houses, clay, wood and
    /// a wheel in the stream.
    fn jingdezhen(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (x0, y0, w, h) = JINGDEZHEN;
        self.clear_town(elev, JINGDEZHEN, T_GRASS);
        self.street((x0 + 1, y0 + 12), (x0 + w - 2, y0 + 12), 2);
        self.street((x0 + 15, y0 + 1), (x0 + 15, y0 + h - 2), 2);
        for (dx, dy, v) in [(1, 14, V_SMITH), (18, 14, V_BARKEEP), (22, 2, V_PROV)] {
            self.emp_shop(x0 + dx, y0 + dy, WALL_CHINA, v);
        }
        self.emp_home(x0 + 1, y0 + 2, WALL_CHINA, 1);
        // the kilns, their long backs to the west
        let long: Vec<(i32, i32)> = (-2..=2)
            .flat_map(|x| [(x, 0), (x, 1)])
            .filter(|&p| p != (0, 0))
            .collect();
        for (dx, dy) in [(19, 9), (4, 9), (12, 20)] {
            let (x, y) = (x0 + dx, y0 + dy);
            for (px, py) in long.iter().chain([&(0, 0)]) {
                let i = idx(x + px, y + py);
                self.t[i] = T_DIRT;
                self.road[i] = false;
            }
            self.c_great(x, y, art::G_KILN, false, &long);
        }
        for (dx, dy, k, turn) in [
            (10, 11, art::C_PORCELAIN, false),
            (13, 11, art::C_VASE, false),
            (22, 11, art::C_PORCELAIN, true),
            (25, 11, art::C_PORCELAIN, false),
            (13, 15, art::C_VASE, false),
            (28, 12, art::C_BANNER, false),
            (30, 9, art::C_WHEEL, false),
            (17, 6, art::C_MAPLE, false),
            (12, 4, art::C_CLOUDPINE, false),
        ] {
            self.c_put(x0 + dx, y0 + dy, k, turn);
        }
        for (dx, dy, o) in [
            (9, 14, O_WOODPILE),
            (10, 15, O_WOODPILE),
            (12, 8, O_WOODPILE),
            (13, 1, O_WOODPILE),
            (17, 10, O_JARS),
            (18, 22, O_JARS),
            (17, 14, O_LAMP),
            (14, 7, O_LAMP),
        ] {
            self.emp_put(x0 + dx, y0 + dy, o, 0);
        }
        // the clay pits
        for _ in 0..26 {
            let (x, y) = (x0 + rng.range(1, 8), y0 + rng.range(20, h - 2));
            if self.o[idx(x, y)] == O_NONE {
                self.t[idx(x, y)] = T_DIRT;
            }
        }
        self.folk_at(
            x0,
            y0,
            V_FOLK,
            &[(8, 12), (14, 16), (21, 13), (27, 12), (16, 3)],
        );
        self.folk_at(x0, y0, V_GUARD, &[(1, 12), (w - 2, 13)]);
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        self.pois.push(("Jingdezhen", x0 + w / 2, y0 + h / 2));
    }

    // -------------------------------------------------------------- Suzhou

    fn suzhou(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (x0, y0, w, h) = SUZHOU;
        self.clear_town(elev, SUZHOU, T_GRASS);
        // the canals, two across and two down, stone quays along them
        let (cols, rows) = ([15, 38], [13, 29]);
        for y in 0..h {
            for x in 0..w {
                let i = idx(x0 + x, y0 + y);
                let wet = cols.iter().any(|c| (0..2).contains(&(x - c)))
                    || rows.iter().any(|r| (0..2).contains(&(y - r)));
                let quay = cols.iter().any(|c| (-1..3).contains(&(x - c)))
                    || rows.iter().any(|r| (-1..3).contains(&(y - r)));
                if wet {
                    self.t[i] = T_WATER;
                } else if quay {
                    self.t[i] = T_COBBLE;
                    self.road[i] = true;
                }
            }
        }
        // the Grand Canal's water comes in at the north-west
        for x in GRAND..x0 + 16 {
            for y in [y0 + 13, y0 + 14] {
                let i = idx(x, y);
                self.t[i] = T_WATER;
                self.o[i] = O_NONE;
            }
        }
        // the bridges: one over each reach
        for c in cols {
            for y in [6, 21, 36] {
                self.c_bridge(x0 + c - 1, y0 + y, x0 + c + 2, y0 + y + 1);
                self.c_set(x0 + c - 1, y0 + y - 1, art::C_STONELAMP, true, false);
            }
        }
        for r in rows {
            for x in [7, 27, 46] {
                self.c_bridge(x0 + x, y0 + r - 1, x0 + x + 1, y0 + r + 2);
                self.c_set(x0 + x - 1, y0 + r + 2, art::C_STONELAMP, true, false);
            }
        }
        // boats on the water
        for (dx, dy, turn) in [
            (15, 3, true),
            (15, 26, true),
            (38, 10, true),
            (39, 33, true),
            (22, 13, false),
            (33, 29, false),
            (3, 29, false),
            (50, 14, false),
        ] {
            self.c_set(x0 + dx, y0 + dy, art::C_SAMPAN, true, turn);
        }
        // houses, white under black tiles
        for (dx, dy, up) in [
            (4, 2, 1),
            (1, 21, 0),
            (43, 17, 1),
            (43, 34, 0),
            (4, 35, 1),
            (28, 34, 0),
        ] {
            self.emp_home(x0 + dx, y0 + dy, WALL_JIANGNAN, up);
        }
        for (dx, dy, v, up) in [
            (19, 2, V_PROV, 1),
            (28, 2, V_BANKER, 0),
            (43, 2, V_BARKEEP, 1),
            (19, 34, V_MAGE, 1),
        ] {
            self.emp_shop(x0 + dx, y0 + dy, WALL_JIANGNAN, v);
            if up > 0 {
                self.add_floors(x0 + dx, y0 + dy, &[ROOM_FLAT]);
            }
        }
        // the Garden of the Humble Clerk, in the middle of it all: a wall
        // with a round door, a lotus pond, rocks, a pavilion
        let (gx, gy) = (x0 + 18, y0 + 17);
        for y in gy..gy + 11 {
            for x in gx..gx + 19 {
                let i = idx(x, y);
                self.t[i] = T_GRASS;
                self.o[i] = O_NONE;
                self.road[i] = false;
                let (ex, ey) = ((x - gx - 6) as f32 / 5.4, (y - gy - 6) as f32 / 3.3);
                if ex * ex + ey * ey < 1.0 {
                    self.t[i] = T_WATER;
                }
            }
        }
        self.emp_wall((gx, gy), (gx + 18, gy), WALL_JIANGNAN);
        self.emp_wall((gx, gy), (gx, gy + 10), WALL_JIANGNAN);
        self.emp_wall((gx + 18, gy), (gx + 18, gy + 3), WALL_JIANGNAN);
        self.emp_wall((gx + 18, gy + 7), (gx + 18, gy + 10), WALL_JIANGNAN);
        for y in gy + 4..gy + 7 {
            let i = idx(gx + 18, y);
            self.t[i] = T_COBBLE;
            self.o[i] = O_NONE;
        }
        self.c_set(gx + 18, gy + 5, art::C_MOONGATE, false, false);
        for (dx, dy) in [(3, 6), (5, 4), (8, 7), (6, 8), (9, 5)] {
            self.c_set(gx + dx, gy + dy, art::C_LOTUS, false, false);
        }
        let round: Vec<(i32, i32)> = vec![];
        self.c_great(gx + 14, gy + 3, art::G_PAVILION, false, &round);
        for (dx, dy, k) in [
            (2, 2, art::C_WILLOW),
            (12, 8, art::C_WILLOW + 1),
            (10, 2, art::C_SCHOLAR),
            (2, 10, art::C_SCHOLAR),
            (16, 9, art::C_MAPLE),
            (6, 1, art::C_CLOUDPINE),
            (13, 6, art::C_STONELAMP),
        ] {
            self.c_put(gx + dx, gy + dy, k, false);
        }
        // the silk market, along the south quay of the middle
        for (dx, dy, k, turn) in [
            (2, 18, art::C_SILK, false),
            (6, 18, art::C_SILK + 1, false),
            (10, 25, art::C_SILK, true),
            (12, 19, art::C_STALL, false),
            (41, 25, art::C_STALL, true),
            (51, 26, art::C_SILK + 1, false),
            (42, 9, art::C_WILLOW, false),
            (13, 11, art::C_WILLOW + 1, false),
            (13, 32, art::C_WILLOW, false),
            (36, 11, art::C_WILLOW, false),
            (36, 32, art::C_WILLOW + 1, false),
            (52, 32, art::C_WILLOW, false),
            (51, 11, art::C_MAPLE, false),
            (25, 42, art::C_MAPLE, false),
            (2, 33, art::C_SCHOLAR, false),
            (41, 41, art::C_CLOUDPINE, false),
            (35, 32, art::C_LANTERNS, false),
            (13, 2, art::C_LANTERNS, false),
        ] {
            self.c_put(x0 + dx, y0 + dy, k, turn);
        }
        for _ in 0..22 {
            let (x, y) = (x0 + rng.range(1, w - 2), y0 + rng.range(1, h - 2));
            if !self.crowded(x, y) && self.tile(x, y) == T_GRASS {
                self.emp_put(x, y, if rng.f() < 0.6 { O_TREE } else { O_FLOWERS }, 0);
            }
        }
        for (dx, dy) in [
            (12, 12),
            (17, 12),
            (36, 15),
            (41, 28),
            (12, 28),
            (17, 31),
            (36, 28),
        ] {
            let i = idx(x0 + dx, y0 + dy);
            if self.t[i] == T_COBBLE && self.o[i] == O_NONE {
                self.o[i] = O_LAMP;
            }
        }
        self.folk_at(
            x0,
            y0,
            V_FOLK,
            &[
                (11, 12),
                (24, 12),
                (33, 15),
                (45, 12),
                (13, 24),
                (30, 28),
                (47, 28),
                (22, 31),
                (40, 20),
                (31, 25),
            ],
        );
        self.folk_at(x0, y0, V_GUARD, &[(14, 6), (17, 36), (41, 21), (28, 12)]);
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        self.spawns.extend([
            ("cat", x0 + 20, y0 + 12, 6, 2),
            ("dog", x0 + 44, y0 + 30, 6, 1),
            ("pigeon", x0 + 30, y0 + 28, 5, 6),
        ]);
        self.pois.push(("Suzhou", x0 + w / 2, y0 + 8));
        self.pois
            .push(("Garden of the Humble Clerk", gx + 9, gy + 5));
    }

    // ------------------------------------------------------------ Quanzhou

    fn quanzhou(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (x0, y0, w, h) = QUANZHOU;
        self.clear_town(elev, QUANZHOU, T_GRASS);
        let (xe, ye) = (x0 + w - 1, y0 + h - 1);
        // walled on three sides; the fourth is the sea
        let (ng, wgy) = (x0 + 24, y0 + 15);
        for (a, b) in [
            ((x0, y0), (ng - 1, y0)),
            ((ng + 2, y0), (xe, y0)),
            ((x0, y0), (x0, wgy - 1)),
            ((x0, wgy + 2), (x0, ye - 4)),
            ((xe, y0), (xe, ye - 4)),
        ] {
            self.emp_wall(a, b, WALL_GREATWALL);
        }
        for (x, y) in [
            (x0, y0),
            (xe - 1, y0),
            (ng - 2, y0),
            (ng + 2, y0),
            (x0, ye - 5),
            (xe - 1, ye - 5),
        ] {
            self.emp_tower(x, y, 2, WALL_GREATTOWER);
        }
        self.street((ng, y0), (ng, ye), 2);
        self.street((x0, wgy), (xe - 1, wgy), 2);
        // the quay, the whole length of the town, and the piers
        for y in ye - 3..=ye + 1 {
            for x in x0 - 2..=xe + 2 {
                let i = idx(x, y);
                self.t[i] = T_COBBLE;
                self.o[i] = O_NONE;
                self.road[i] = true;
            }
        }
        for y in ye + 2..CH_END - 1 {
            for x in x0 - 6..=xe + 8 {
                let i = idx(x, y);
                self.t[i] = T_WATER;
                self.o[i] = O_NONE;
            }
        }
        for px in [x0 + 8, x0 + 24, x0 + 41] {
            self.c_bridge(px, ye + 1, px + 1, ye + 8);
            self.o[idx(px, ye + 8)] = O_LAMP;
        }
        let hull: Vec<(i32, i32)> = (-2..=2).filter(|&k| k != 0).map(|k| (k, 0)).collect();
        for (dx, dy, turn) in [(14, 5, false), (32, 7, true), (46, 4, false), (2, 7, true)] {
            self.c_great(x0 + dx, ye + dy, art::G_JUNK, turn, &hull);
        }
        for (dx, dy) in [(20, 3), (37, 4), (6, 4)] {
            self.c_set(x0 + dx, ye + dy, art::C_SAMPAN, true, dx % 2 == 0);
        }
        // red brick, and roofs like swallows' tails
        for (dx, dy, v, up) in [
            (3, 2, V_SMITH, 0),
            (13, 2, V_PROV, 1),
            (28, 2, V_BANKER, 0),
            (13, 18, V_BARKEEP, 1),
        ] {
            self.emp_shop(x0 + dx, y0 + dy, WALL_MINNAN, v);
            if up > 0 {
                self.add_floors(x0 + dx, y0 + dy, &[ROOM_FLAT]);
            }
        }
        for (dx, dy, up) in [(3, 9, 0), (13, 9, 1), (3, 18, 1)] {
            self.emp_home(x0 + dx, y0 + dy, WALL_MINNAN, up);
        }
        // the twin pagodas of stone, and the temple between their shadows
        self.pagoda(x0 + 38, y0 + 1, 5);
        self.pagoda(x0 + 28, y0 + 18, 5);
        self.emp_shop(x0 + 38, y0 + 18, WALL_CHPALACE, V_HEALER);
        // the foreigners' quarter: houses such as they had at home
        self.emp_home(x0 + 28, y0 + 9, WALL_HAVELI, 0);
        self.emp_home(x0 + 39, y0 + 9, WALL_TOWERHOUSE, 2);
        for (dx, dy, k, turn) in [
            (6, 26, art::C_PORCELAIN, false),
            (9, 26, art::C_PORCELAIN, true),
            (18, 26, art::C_STALL, false),
            (21, 26, art::C_STALL + 1, false),
            (31, 26, art::C_STALL + 1, false),
            (34, 26, art::C_SILK, false),
            (38, 26, art::C_CAMEL, false),
            (42, 26, art::C_VASE, false),
            (22, 14, art::C_BANNER, false),
            (27, 14, art::C_BANNER, false),
            (37, 24, art::C_DING, false),
            (22, 24, art::C_LANTERNS, true),
            (47, 26, art::C_SEDAN, false),
        ] {
            self.c_put(x0 + dx, y0 + dy, k, turn);
        }
        for (dx, dy, o) in [
            (4, 28, O_CRATE),
            (5, 28, O_SACKS),
            (12, 28, O_BARREL),
            (15, 28, O_CRATE),
            (28, 28, O_SACKS),
            (29, 28, O_CRATE),
            (40, 28, O_CRATE),
            (44, 28, O_JARS),
        ] {
            self.emp_put(x0 + dx, y0 + dy, o, 0);
        }
        self.c_great(ng, y0 + 4, art::G_PAIFANG, true, &[]);
        // the light at the end of the mole
        let lx = xe + 6;
        for y in ye - 1..=ye + 5 {
            for x in lx - 1..=lx + 1 {
                let i = idx(x, y);
                self.t[i] = T_COBBLE;
                self.o[i] = O_NONE;
                self.road[i] = true;
            }
        }
        for x in xe + 2..lx {
            for y in [ye - 1, ye] {
                self.t[idx(x, y)] = T_COBBLE;
                self.o[idx(x, y)] = O_NONE;
                self.road[idx(x, y)] = true;
            }
        }
        self.o[idx(lx, ye + 4)] = O_LIGHTHOUSE;
        for k in 0..6 {
            let x = x0 + 3 + k * 9;
            let i = idx(x, ye - 3);
            if self.o[i] == O_NONE {
                self.o[i] = O_LAMP;
            }
        }
        for _ in 0..14 {
            let (x, y) = (x0 + rng.range(2, w - 3), y0 + rng.range(2, h - 8));
            if !self.crowded(x, y) && self.tile(x, y) == T_GRASS {
                self.emp_put(x, y, O_TREE, 0);
            }
        }
        self.folk_at(
            x0,
            y0,
            V_FOLK,
            &[
                (10, 15),
                (20, 16),
                (33, 15),
                (43, 16),
                (8, 31),
                (17, 31),
                (27, 30),
                (36, 31),
                (45, 30),
                (24, 22),
                (24, 38),
            ],
        );
        self.folk_at(
            x0,
            y0,
            V_GUARD,
            &[(24, 1), (25, 1), (1, 15), (1, 16), (23, 31), (47, 31)],
        );
        self.empire_towns.push((x0 - 2, y0, xe + 8, ye + 9));
        self.spawns.extend([
            ("cat", x0 + 14, ye - 1, 7, 3),
            ("pigeon", x0 + 25, y0 + 28, 5, 7),
            ("dog", x0 + 30, y0 + 16, 6, 1),
        ]);
        self.pois.push(("Quanzhou", x0 + w / 2, y0 + h / 2));
        self.pois.push(("Harbour", x0 + 26, ye + 3));
    }

    // -------------------------------------------------- the Yellow Mountains

    /// The Cloud Monastery on its shelf, the way up to it, the Great Buddha
    /// at the foot, and pines bent by the wind.
    fn yellow_mountains(&mut self, elev: &mut [f32], seed: u32) {
        let (x0, y0, w, h) = CLOUDS;
        self.level_out(elev, x0, y0, w, h, 2);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = idx(x, y);
                self.t[i] = T_GRASS;
                self.o[i] = O_NONE;
                elev[i] = 0.66;
            }
        }
        self.emp_pave(x0 + 2, y0 + 7, w - 4, 4, T_COBBLE);
        self.emp_shop(x0 + 1, y0 + 1, WALL_CHPALACE, V_HEALER);
        self.pagoda(x0 + 10, y0, 6);
        self.c_put(x0 + 8, y0 + 9, art::C_BELL, false);
        self.c_put(x0 + 4, y0 + 9, art::C_DING, false);
        self.c_put(x0 + 14, y0 + 9, art::C_STELE, false);
        for (dx, dy) in [(1, 12), (6, 13), (12, 13), (16, 11), (9, 0), (0, 8)] {
            self.c_put(x0 + dx, y0 + dy, art::C_CLOUDPINE, dx % 2 == 0);
        }
        self.folk_at(x0, y0, V_FOLK, &[(6, 8), (11, 10), (3, 12)]);
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        // the steps down, eastward out of the mountains
        let way = self.carve_road((x0 + w - 1, y0 + 9), (60, 1106), seed ^ 0x611);
        for &(x, y) in &way {
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, -1), (-1, 0)] {
                let i = idx(x + dx, y + dy);
                if self.t[i] == T_MOUNT {
                    self.t[i] = T_DIRT;
                    self.road[i] = true;
                    elev[i] = elev[i].min(0.66);
                }
            }
        }
        // pines wherever the rock leaves them a foothold
        for y in 1080..1132 {
            for x in 1..62 {
                let i = idx(x, y);
                if self.o[i] == O_TREE && self.t[i] == T_GRASS && hash(x, y, seed ^ 0x615) < 0.6 {
                    self.c_set(x, y, art::C_CLOUDPINE, true, hash(x, y, seed) < 0.5);
                }
            }
        }
        self.pois.push(("Yellow Mountains", 14, 1106));
        self.pois.push(("Cloud Monastery", x0 + 8, y0 + 9));
    }

    // ------------------------------------------------------------ the roads

    fn china_roads(&mut self, seed: u32) {
        let (x0, y0, w, h) = CHANGAN;
        let (wg, eg, sg) = (
            (x0 - 1, y0 + h / 2 - 1),
            (x0 + w, y0 + h / 2 - 1),
            (x0 + w / 2 - 1, y0 + h),
        );
        let legs: [&[(i32, i32)]; 9] = [
            // west from the capital to where the gate from the North stands,
            // and round to the Jade Gate; the old road on into the sands
            &[wg, (78, 998)],
            &[(76, 998), (80, 968), (JADE_GATE, WALL_ROW + 3)],
            &[
                (JADE_GATE, WALL_ROW - 2),
                (JADE_GATE - 14, 942),
                (66, 944),
                (40, 940),
            ],
            // south over the river to the kilns, and on over the Long River
            // to the port
            &[sg, (118, 1044), (JINGDEZHEN.0 + 33, JINGDEZHEN.1 + 12)],
            &[
                (118, 1044),
                (120, 1066),
                (118, 1090),
                (QUANZHOU.0 + 24, QUANZHOU.1 - 1),
            ],
            // east and down the canal to Suzhou
            &[
                eg,
                (166, 1010),
                (GRAND + 6, 1034),
                (GRAND + 6, 1076),
                (SUZHOU.0 + 7, SUZHOU.1 - 1),
            ],
            // between the port and the city of water
            &[
                (QUANZHOU.0 + 25, QUANZHOU.1 - 3),
                (150, 1104),
                (SUZHOU.0 - 1, SUZHOU.1 + 21),
            ],
            // to the mountains, by the rice
            &[(QUANZHOU.0 - 1, QUANZHOU.1 + 15), (84, 1116), (60, 1106)],
            &[
                (JINGDEZHEN.0 - 1, JINGDEZHEN.1 + 12),
                (54, 1072),
                (58, 1092),
                (60, 1106),
            ],
        ];
        for (k, leg) in legs.iter().enumerate() {
            let mut road = vec![];
            for (j, p) in leg.windows(2).enumerate() {
                road.extend(self.carve_road(p[0], p[1], seed ^ 0x601 ^ (k * 8 + j) as u32));
            }
            if matches!(k, 1 | 4 | 6) {
                let (x, y) = road[road.len() / 3];
                self.emp_shrine(x + 3, y);
            }
            // an arch where each road leaves a city, a lamp now and then
            for (n, &(x, y)) in road.iter().enumerate() {
                if n % 17 == 9 {
                    self.c_put(x + 2, y + 1, art::C_STONELAMP, false);
                }
            }
            if matches!(k, 1 | 3 | 5 | 7) {
                self.road_post(&road);
            }
        }
    }

    // --------------------------------------------------------- the country

    fn china_country(&mut self, elev: &mut [f32], rng: &mut Rng, seed: u32) {
        // the nomads on the steppe
        self.emp_camp(JADE_GATE + 4, 943, 5, rng);
        self.pois.push(("Nomad camp", JADE_GATE + 4, 943));
        // Crescent Moon Spring in the dunes: water the shape of the young
        // moon, reeds, willows, a pavilion
        let (cx, cy) = (30, 932);
        for y in cy - 9..=cy + 9 {
            for x in cx - 10..=cx + 10 {
                let i = idx(x, y);
                let d = ((x - cx) as f32).hypot((y - cy) as f32);
                let inner = ((x - cx - 2) as f32).hypot((y - cy + 3) as f32);
                if d > 9.5 {
                    continue;
                }
                self.o[i] = O_NONE;
                self.road[i] = false;
                self.t[i] = if d < 6.6 && inner > 5.6 {
                    T_WATER
                } else if d < 7.8 && inner > 4.2 {
                    T_GRASS
                } else {
                    T_SAND
                };
                elev[i] = 0.42;
            }
        }
        self.c_great(cx + 2, cy - 2, art::G_PAVILION, false, &[]);
        for (dx, dy, k) in [
            (-7, 2, art::C_WILLOW),
            (6, 5, art::C_WILLOW + 1),
            (-2, 7, art::C_WILLOW),
            (6, 0, art::C_CAMEL),
            (8, 1, art::C_CAMEL),
            (-1, 1, art::C_STONELAMP),
        ] {
            self.c_put(cx + dx, cy + dy, k, dx > 6);
        }
        for (dx, dy) in [(-5, 1), (-3, 4), (3, 6)] {
            let i = idx(cx + dx, cy + dy);
            if self.t[i] == T_WATER {
                self.c_set(cx + dx, cy + dy, art::C_LOTUS, false, false);
            }
        }
        self.pois.push(("Crescent Moon Spring", cx, cy));
        self.pois.push(("Gobi", 46, 922));
        // the tea gardens, in rows along the slope
        let bare = |m: &Map, x: i32, y: i32| {
            let i = idx(x, y);
            !m.road[i] && m.out_of_town(x, y) && matches!(m.t[i], T_GRASS | T_DIRT)
        };
        for y in (1052..1076).step_by(2) {
            for x in 124..148 {
                let d = ((x - 136) as f32 / 12.0).hypot((y - 1064) as f32 / 12.0);
                if d < 1.0 && bare(self, x, y) && x % 8 != 3 {
                    self.o[idx(x, y)] = O_NONE;
                    self.c_put(x, y, art::C_TEA, false);
                }
                if d < 1.0 && bare(self, x, y + 1) {
                    self.o[idx(x, y + 1)] = O_NONE;
                }
            }
        }
        self.folk_at(136, 1064, V_FOLK, &[(-5, 1), (3, -3), (6, 5)]);
        self.pois.push(("Tea gardens", 136, 1064));
        // the rice, step below step
        for y in RICE.1..RICE.3 {
            for x in RICE.0..RICE.2 {
                if !bare(self, x, y) {
                    continue;
                }
                let i = idx(x, y);
                self.o[i] = O_NONE;
                self.t[i] = T_DIRT;
                // (brims left between the fields to walk on)
                let step = rice_step(x, y);
                if rice_step(x + 1, y) == step
                    && rice_step(x, y + 1) == step
                    && (x + y / 3) % 7 != 0
                {
                    let ripe = [0, 1, 2, 1][((x / 7 + step) % 4) as usize] as usize;
                    self.c_put(x, y, art::C_PADDY + ripe, false);
                }
            }
        }
        for (x, y) in [(70, 1099), (78, 1110), (64, 1112)] {
            let i = idx(x, y);
            if !self.road[i] && self.t[i] != T_WATER {
                self.c_set(x, y, art::C_BUFFALO, true, x > 72);
            }
        }
        self.folk_at(70, 1104, V_FOLK, &[(0, 0), (7, 3), (-5, 5)]);
        self.pois.push(("Rice terraces", 70, 1104));
        // the round earthen houses
        for &(x, y, r) in &TULOU {
            self.tulou(elev, x, y, r);
        }
        self.pois.push(("Earthen houses", TULOU[0].0, TULOU[0].1));
        // the Great Buddha, on the river's bank under the mountains
        let (bx, by) = (46, 1074);
        self.level_out(elev, bx - 4, by - 4, 9, 9, 1);
        let seat: Vec<(i32, i32)> = (-1..=1)
            .flat_map(|x| (-1..=1).map(move |y| (x, y)))
            .filter(|&q| q != (0, 0))
            .collect();
        self.c_great(bx, by, art::G_BUDDHA, false, &seat);
        self.c_put(bx + 3, by, art::C_DING, false);
        self.c_put(bx + 3, by - 2, art::C_CLOUDPINE, false);
        self.c_put(bx + 3, by + 3, art::C_CLOUDPINE, true);
        self.pois.push(("Great Buddha", bx, by));
        // bamboo and its pandas in the western hills
        self.emp_bamboo(30, 1052, 8, seed);
        // the karst: teeth of stone standing in the water
        let mut krng = Rng::new(seed as u64 ^ 0x6a25);
        for y in 1048..1074 {
            for x in 184..230 {
                let i = idx(x, y);
                let d = ((x - 207) as f32 / 23.0).hypot((y - 1061) as f32 / 13.0);
                let n = vnoise(x as f32 / 5.0, y as f32 / 5.0, seed ^ 0x6a24);
                if d < 0.95 && n < 0.42 && !self.road[i] {
                    self.t[i] = T_WATER;
                    self.o[i] = O_NONE;
                }
            }
        }
        let mut peaks: Vec<(i32, i32)> = vec![];
        for _ in 0..160 {
            let (cx, cy) = (krng.range(187, 227), krng.range(1050, 1071));
            if peaks.len() >= 26
                || peaks
                    .iter()
                    .any(|&(px, py)| (px - cx).abs().max((py - cy).abs()) < 5)
            {
                continue;
            }
            peaks.push((cx, cy));
            let r = krng.range(1, 2);
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    let i = idx(x, y);
                    if (x - cx).pow(2) + (y - cy).pow(2) <= r * r + 1 && !self.road[i] {
                        self.t[i] = T_MOUNT;
                        self.o[i] = O_NONE;
                        elev[i] = 0.72;
                    }
                }
            }
        }
        self.pois.push(("The karst", 207, 1061));
        // maples in the hills of the east, willows by the rivers
        for y in WALL_ROW..CH_Y1 {
            for x in 0..W {
                let i = idx(x, y);
                if self.o[i] != O_TREE || self.style[i] == OLIVE || self.style[i] == CYPRESS {
                    continue;
                }
                let h = hash(x, y, seed ^ 0x57f);
                let wet = (-2..=2)
                    .any(|d| self.tile(x + d, y) == T_WATER || self.tile(x, y + d) == T_WATER);
                if wet && h < 0.5 {
                    self.c_set(x, y, art::C_WILLOW + (h < 0.25) as usize, true, h < 0.12);
                } else if x > 150 && y < 1036 && h < 0.3 {
                    self.c_set(x, y, art::C_MAPLE, true, h < 0.15);
                }
            }
        }
        self.spawns.extend([
            ("nomad", JADE_GATE + 4, 943, 7, 5),
            ("nomad", 60, 926, 8, 3),
            ("wolf", 90, 936, 10, 3),
            ("wolf", 190, 934, 10, 3),
            ("horse", 150, 938, 10, 5),
            ("camel", 40, 936, 7, 4),
            ("scorpion", 18, 922, 8, 2),
            ("bandit", 206, 1010, 8, 4),
            ("bandit", 56, 1036, 7, 3),
            ("bandit", 150, 1120, 6, 2),
            ("tiger", 24, 1062, 9, 2),
            ("tiger", 200, 1024, 9, 1),
            ("rabbit", 134, 970, 10, 4),
            ("rabbit", 120, 1052, 10, 4),
            ("monkey", 40, 1092, 8, 3),
            ("pigeon", CHANGAN.0 + 28, CHANGAN.1 + 24, 5, 8),
            ("dog", CHANGAN.0 + 12, CHANGAN.1 + 30, 6, 2),
            ("cat", CHANGAN.0 + 40, CHANGAN.1 + 24, 6, 2),
            ("cat", CHANGAN.0 + 12, CHANGAN.1 + 10, 5, 2),
            ("hen", CHANGAN.0 + 6, CHANGAN.1 + 42, 4, 3),
            ("hen", 80, 1122, 5, 4),
            ("pig", 74, 1128, 5, 3),
        ]);
        self.pois.push(("Chinese Empire", 190, 990));
    }
    fn out_of_town(&self, x: i32, y: i32) -> bool {
        !self
            .empire_towns
            .iter()
            .any(|t| x >= t.0 && y >= t.1 && x < t.2 && y < t.3)
    }

    /// A round house of beaten earth, a village in itself: one door, a court
    /// with a well.
    fn tulou(&mut self, elev: &mut [f32], cx: i32, cy: i32, r: i32) {
        self.level_out(elev, cx - r, cy - r, 2 * r + 1, 2 * r + 2, 1);
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                let d = ((x - cx) as f32).hypot((y - cy) as f32);
                if d > r as f32 + 0.3 {
                    continue;
                }
                let i = idx(x, y);
                self.t[i] = T_DIRT;
                self.o[i] = O_NONE;
                self.road[i] = false;
                if d > r as f32 - 0.85 && !(y > cy && x == cx) {
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_TULOU;
                }
            }
        }
        self.set_o(cx, cy, O_WELL);
        self.emp_put(cx - 2, cy - 1, O_JARS, 0);
        self.emp_put(cx + 2, cy - 1, O_TABLE, 0);
        self.emp_put(cx + 2, cy, O_STOOL, 0);
        self.emp_put(cx - 2, cy + 1, O_SACKS, 0);
        self.emp_put(cx - 1, cy + r + 1, O_LAMP, 0);
        self.folk_at(cx, cy, V_FOLK, &[(1, 1), (-1, 2)]);
    }

    /// The rice goes down the hill in steps.
    fn rice_levels(&mut self) {
        for y in RICE.1..RICE.3 {
            for x in RICE.0..RICE.2 {
                let i = idx(x, y);
                if matches!(self.t[i], T_DIRT | T_GRASS) {
                    self.lv[i] = (3 - rice_step(x, y)).clamp(0, 3) as u8;
                }
            }
        }
    }

    /// The Great Wall: from the western mountains to the sea, following
    /// the lie of the land, a watchtower every so often, and one gate.
    fn great_wall(&mut self, elev: &mut [f32], seed: u32) {
        let row = |x: i32| {
            WALL_ROW
                + ((x as f32 / 9.0).sin() * 3.0
                    + (vnoise(x as f32 / 5.0, 0.5, seed ^ 0x6a11) - 0.5) * 4.0)
                    .round() as i32
        };
        let mut prev: Option<i32> = None;
        for x in 1..W {
            let y = row(x);
            if (x - JADE_GATE).abs() <= 2 {
                prev = None;
                continue;
            }
            let ys: Vec<i32> = match prev {
                Some(p) => (p.min(y)..=p.max(y)).collect(),
                None => vec![y],
            };
            for yy in ys {
                let i = idx(x, yy);
                if matches!(self.t[i], T_WATER | T_MOUNT | T_VOID | T_BRIDGE) {
                    continue;
                }
                self.t[i] = T_COBBLE;
                self.o[i] = O_WALL;
                self.style[i] = WALL_GREATWALL;
                self.road[i] = false;
                elev[i] = elev[i].max(0.45);
            }
            if x % 15 == 7 && (x - JADE_GATE).abs() > 5 {
                for (dx, dy) in [(0, -1), (1, -1), (0, 0), (1, 0)] {
                    let (tx, ty) = (x + dx, y + dy);
                    if !inb(tx, ty) {
                        continue;
                    }
                    let i = idx(tx, ty);
                    if !matches!(self.t[i], T_WATER | T_MOUNT | T_VOID) {
                        self.t[i] = T_COBBLE;
                        self.o[i] = O_WALL;
                        self.style[i] = WALL_GREATTOWER;
                    }
                }
            }
            prev = Some(y);
        }
        // the Jade Gate: towers either side, the garrison's ground before it
        let gy = row(JADE_GATE);
        self.level_out(elev, JADE_GATE - 6, gy - 3, 13, 8, 0);
        for x in JADE_GATE - 6..=JADE_GATE + 6 {
            for y in gy - 3..gy + 5 {
                let i = idx(x, y);
                if self.o[i] == O_WALL {
                    self.o[i] = O_NONE;
                }
            }
        }
        self.emp_wall((JADE_GATE - 6, gy), (JADE_GATE - 2, gy), WALL_GREATWALL);
        self.emp_wall((JADE_GATE + 3, gy), (JADE_GATE + 6, gy), WALL_GREATWALL);
        self.emp_tower(JADE_GATE - 3, gy - 1, 2, WALL_GREATTOWER);
        self.emp_tower(JADE_GATE + 2, gy - 1, 2, WALL_GREATTOWER);
        // and join the stubs to the wall either side
        for x in [JADE_GATE - 7, JADE_GATE - 6, JADE_GATE + 6, JADE_GATE + 7] {
            let y = row(x);
            self.emp_wall((x, gy.min(y)), (x, gy.max(y)), WALL_GREATWALL);
        }
        for (dx, dy) in [(-1, 2), (2, 2), (-4, 3), (4, 3)] {
            self.npcs.push((V_GUARD, JADE_GATE + dx, gy + dy));
        }
        self.set_o(JADE_GATE - 5, gy + 3, O_LAMP);
        self.set_o(JADE_GATE + 5, gy + 3, O_LAMP);
        self.set_o(JADE_GATE + 4, gy + 4, O_RACK);
        self.c_put(JADE_GATE - 4, gy + 1, art::C_DRUM, false);
        self.c_put(JADE_GATE + 5, gy + 1, art::C_BANNER, false);
        self.empire_towns
            .push((JADE_GATE - 6, gy - 1, JADE_GATE + 7, gy + 5));
        self.pois.push(("The Great Wall", 170, WALL_ROW));
        self.pois.push(("Jade Gate", JADE_GATE, gy));
    }
}

/// the Grand Canal's first column
const GRAND: i32 = 158;
/// the rice: x0, y0, x1, y1
const RICE: (i32, i32, i32, i32) = (62, 1094, 84, 1116);
/// the round houses: their middles, and how wide
const TULOU: [(i32, i32, i32); 3] = [(68, 1126, 5), (80, 1130, 4), (56, 1134, 4)];
const TULOU_LAND: (i32, i32, i32, i32) = (52, 1120, 86, 1138);
const CRESCENT: (i32, i32, i32, i32) = (22, 924, 40, 941);

/// which step of the rice (x, y) is on, 0 the highest: the brims curve
fn rice_step(x: i32, y: i32) -> i32 {
    let bend = (x as f32 * 0.35).sin() * 1.6 + (x as f32 * 0.13).cos() * 1.4;
    ((y - RICE.1) as f32 + bend).max(0.0) as i32 / 6
}
fn near(r: (i32, i32, i32, i32), x: i32, y: i32, by: i32) -> bool {
    x >= r.0 - by && y >= r.1 - by && x < r.0 + r.2 + by && y < r.1 + r.3 + by
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn china_is_a_land_of_cities_all_walked_to_from_its_gate() {
        for seed in [1, 42, 1997, 640] {
            let mut m = generate(seed);
            let g = m.gates[17];
            assert_eq!(m.realm(g.0, g.1), R_CHINA);
            let mid = |r: (i32, i32, i32, i32)| (r.0 + r.2 / 2, r.1 + r.3 / 2);
            for (name, (x, y)) in [
                ("Chang'an", (CHANGAN.0 + 28, CHANGAN.1 + 30)),
                ("Jingdezhen", mid(JINGDEZHEN)),
                ("Suzhou", (SUZHOU.0 + 27, SUZHOU.1 + 12)),
                ("its garden", (SUZHOU.0 + 34, SUZHOU.1 + 24)),
                ("Quanzhou", (QUANZHOU.0 + 24, QUANZHOU.1 + 15)),
                ("the pier's end", (QUANZHOU.0 + 25, QUANZHOU.1 + 40)),
                ("Cloud Monastery", (CLOUDS.0 + 8, CLOUDS.1 + 10)),
                ("the spring", (30, 930)),
                ("the steppe", (JADE_GATE, WALL_ROW - 6)),
                ("the rice", (72, 1105)),
                ("the round house", (TULOU[0].0 + 1, TULOU[0].1 + 2)),
                ("the Buddha", (49, 1075)),
            ] {
                assert!(
                    m.find_path(g.0, g.1 + 1, x, y, 2).is_some(),
                    "seed {seed}: no way to {name} at {x}, {y}"
                );
            }
            // every house can be walked up to
            for b in m.buildings.iter().filter(|b| b.y >= CH_Y0) {
                let door = (b.x..b.x + b.w)
                    .any(|x| m.obj(x, b.y + b.h - 1) == O_DOOR && m.reach[idx(x, b.y + b.h)]);
                assert!(door, "seed {seed}: {},{} is shut off", b.x, b.y);
            }
            // its people stand on ground, and can get about
            for &(v, x, y) in m.npcs.iter().filter(|n| n.2 >= CH_Y0) {
                assert!(
                    m.passable(x, y) || m.building_at(x, y).is_some(),
                    "seed {seed}: {v} at {x},{y}"
                );
            }
            for r in [CHANGAN, SUZHOU, QUANZHOU, JINGDEZHEN] {
                let (x, y) = mid(r);
                assert!(m.guarded(x, y));
            }
        }
    }

    #[test]
    fn ships_find_the_open_sea_from_either_port() {
        for seed in [1, 42, 1997, 640] {
            let m = generate(seed);
            let (a, b) = m.sea_way();
            for (w, port) in [(&a, a.first()), (&b, b.last())] {
                assert!((12..200).contains(&w.len()), "{seed}: {}", w.len());
                // a quay is near enough to hail them from
                let &(px, py) = port.unwrap();
                let quay = (-3..=3).any(|dy| {
                    (-3..=3)
                        .any(|dx| m.passable(px + dx, py + dy) && m.reach[idx(px + dx, py + dy)])
                });
                assert!(quay, "{seed}: no quay by {px} {py}");
            }
            assert!(a.last().unwrap().0 > W - 5 && b.first().unwrap().0 > W - 5);
        }
    }

    #[test]
    fn goods_go_between_the_cities_by_road_and_by_water() {
        for seed in [1, 42, 1997, 640] {
            let m = generate(seed);
            for (a, b) in [(0, 2), (0, 3), (1, 2), (2, 3)] {
                let w = m.goods_way(a, b, false);
                assert!((40..330).contains(&w.len()), "{seed} {a} {b}: {}", w.len());
                let on = w.iter().filter(|&&(x, y)| m.road[idx(x, y)]).count();
                assert!(on * 3 > w.len(), "{seed} {a} {b}: {on} of {}", w.len());
            }
            for (a, b) in [(0, 1), (1, 3)] {
                let w = m.goods_way(a, b, true);
                assert!((30..330).contains(&w.len()), "{seed} {a} {b}: {}", w.len());
            }
        }
    }

    #[test]
    fn what_was_marked_in_the_old_china_has_moved_with_it() {
        // Chang'an's old middle is its new one
        assert_eq!(moved(184, 676), (118, 1002));
        assert_eq!(moved(60, 676), (60, 676));
        assert_eq!(moved(184, 800), (184, 800));
    }
}
