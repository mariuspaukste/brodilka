//! The two empires: Rome in the west and China in the east, realms of their
//! own in a band of the map beyond Dolgrim, side by side and parted by a
//! seam of the Void down the middle. Nothing joins them to the rest but the
//! moongates: one from the far west of the North to Rome, one from beyond
//! the eastern range to China, and one to each from the crossroads in the
//! Void.
//!
//! **The Roman Empire**: a warm land of dry grass, cypresses, umbrella pines
//! and olive trees, the sea to the west and south, the Alps along the north
//! and the Apennines down the east. The Tiber comes down out of the hills,
//! round the north of the city and out to the western sea.
//!
//! - **Roma**: a wall of red brick with square towers and three gates;
//!   the cardo and the decumanus crossing in the **Forum**, paved and lined
//!   with columns, statues and a fountain; the Temple of Jupiter and the
//!   Basilica at its head; the Emperor's palace of white marble on the hill
//!   in the north-east, its gardens of cypress; the **Colosseum**, a ring of
//!   travertine arches on arches round a floor of sand; the baths; tabernae,
//!   the smith, the augur, the medicus and tall insulae under red tiles.
//! - **The aqueduct**, striding on its arches from the hills to the city.
//! - **The legion's camp**, a palisade square of tents east of the city.
//! - **The Via Appia** south to a villa among its vineyards and olives.
//! - Barbarians camped in the dark woods under the Alps; brigands in the
//!   southern hills; wolves.
//!
//! **The Chinese Empire**: green and wet, pines, plum and cherry, bamboo,
//! the sea to the east and south, mountains in the west, the Wei river
//! through the plain to the sea, and the karst peaks standing up out of the
//! south like teeth.
//!
//! - **Chang'an**: a square wall of grey brick, gates in three sides, two
//!   great avenues crossing; the **Imperial City** at the north, red walls
//!   round the Emperor's hall under yellow glazed tiles, stone lions at its
//!   gate; the **pagoda** in the south-east, storey on storey, a temple
//!   beside it; courtyard houses of white walls and grey tiles with the
//!   eaves swept up; the tea house; the markets; a garden pond; red lanterns.
//! - **The Great Wall** across the north, watchtowers along it and one
//!   gate, **the Jade Gate**, its garrison guarding it; beyond, the steppe,
//!   and the nomads' camp.
//! - Pandas in a bamboo grove in the western hills, tigers in the southern
//!   woods, bandits in the hills, wolves on the steppe.
//!
//! All of it is made after the rest of the world from its own stream of
//! chance, in rows nothing else used, so a seed's world is otherwise
//! unchanged.
use super::*;

/// the band of rows the empires lie in, first and one past the last (the
/// two rows above the first are the gulf between them and Dolgrim)
pub const EMP_Y0: i32 = 604;
pub const EMP_Y1: i32 = 756;
/// one past the empires' last row (Velaquara's band begins after it)
pub const EMP_END: i32 = 760;
/// the column where China begins: Rome lies west of it
pub const EMP_SPLIT: i32 = 120;
/// Roma, walls included: x, y, w, h
pub const ROMA: (i32, i32, i32, i32) = (34, 654, 52, 46);
/// Chang'an, walls included
pub const CHANGAN: (i32, i32, i32, i32) = (156, 652, 56, 48);
/// the legion's camp east of Roma
pub const CASTRA: (i32, i32, i32, i32) = (90, 704, 14, 12);
/// the column of the Great Wall's one gate, and the row it runs about
pub const JADE_GATE: i32 = 186;
const WALL_ROW: i32 = 630;
/// a tree's style in the empires: 0 as it grows; these are planted: an
/// olive in its grove, a cypress along a road
pub const OLIVE: u8 = 4;
pub const CYPRESS: u8 = 5;

/// a Roman family's rooms upstairs
const CENACULA: &[(i32, i32, bool, u8)] = &[
    (2, 1, true, O_CHEST),
    (3, 1, true, O_WARDROBE),
    (1, 3, false, O_BED),
    (1, 4, false, O_BED),
    (5, 3, false, O_TABLE),
    (5, 4, true, O_STOOL),
    (6, 4, false, O_JARS),
];
/// the shrine storeys of the pagoda: the image at the back between candles
const SHRINE: &[(i32, i32, bool, u8)] = &[
    (3, 1, true, O_STATUE),
    (2, 1, true, O_CANDLES),
    (4, 1, true, O_CANDLES),
    (5, 4, false, O_JARS),
];

impl Map {
    /// Ground the empires' guards keep: Roma, the camp, Chang'an, the
    /// Jade Gate.
    pub fn in_empire_town(&self, x: i32, y: i32) -> bool {
        self.empire_towns
            .iter()
            .any(|&(x0, y0, x1, y1)| x >= x0 - 3 && y >= y0 - 3 && x < x1 + 3 && y < y1 + 3)
    }

    /// In Roma (with a margin).
    pub fn in_roma(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = ROMA;
        x >= x0 - 3 && y >= y0 - 3 && x < x0 + w + 3 && y < y0 + h + 3
    }

    /// In Chang'an (with a margin).
    pub fn in_changan(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = CHANGAN;
        x >= x0 - 3 && y >= y0 - 3 && x < x0 + w + 3 && y < y0 + h + 3
    }

    /// In the Roman Empire's land.
    pub fn roman(&self, x: i32, y: i32) -> bool {
        inb(x, y) && y >= EMP_Y0 - 2 && y < EMP_END && x < EMP_SPLIT
    }

    /// In the Chinese Empire's land.
    pub fn chinese(&self, x: i32, y: i32) -> bool {
        inb(x, y) && y >= EMP_Y0 - 2 && y < EMP_END && x >= EMP_SPLIT
    }

    /// Make the empires.
    pub(super) fn empires(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x0e3b_12e5);
        let first = self.buildings.len();
        let doors0 = self.doors.len();
        let mut elev = vec![0f32; N];
        self.empire_ground(&mut elev, seed, true);
        self.empire_ground(&mut elev, seed, false);
        self.rome(&mut elev, &mut rng, seed);
        self.china(&mut elev, &mut rng, seed);
        // and the railway between them (`world/railway.rs`)
        let line = self.railway(&mut elev);
        // the terraces, the cities and camps flat
        self.terrace(&elev, EMP_Y0 - 2, EMP_END);
        let flats = self.empire_towns.clone();
        for (x0, y0, x1, y1) in flats {
            for y in y0 - 3..y1 + 3 {
                for x in x0 - 3..x1 + 3 {
                    if inb(x, y) && !matches!(self.t[idx(x, y)], T_WATER | T_MOUNT | T_VOID) {
                        self.lv[idx(x, y)] = 1;
                    }
                }
            }
        }
        let shrines: Vec<(i32, i32)> = self
            .ankhs
            .iter()
            .copied()
            .filter(|&(_, y)| (EMP_Y0..EMP_END).contains(&y))
            .collect();
        for (ax, ay) in shrines {
            let l = self.lv[idx(ax, ay)];
            for y in ay - 2..=ay + 2 {
                for x in ax - 2..=ax + 2 {
                    if inb(x, y) && !matches!(self.t[idx(x, y)], T_WATER | T_MOUNT | T_VOID) {
                        self.lv[idx(x, y)] = l;
                    }
                }
            }
        }
        // the line and its platforms lie level, at the foot of the land
        for &(x, y) in &line {
            self.lv[idx(x, y)] = 0;
        }
        // the stations are kept as the towns are
        for (x0, y0, x1, y1) in [(89, 668, 99, 674), (144, 680, 154, 686)] {
            self.empire_towns.push((x0, y0, x1, y1));
        }
        self.terrace_finish(EMP_Y0 - 2, EMP_END);
        self.thin_walls_from(first);
        // what the cities' folk can walk to, so the gates find ground
        let seeds = self.empire_seeds();
        let shut: Vec<usize> = self.doors[doors0..].to_vec();
        for &i in &shut {
            self.door[i] = 1.0;
        }
        self.join_reach_rows(&seeds, EMP_Y0 - 2, EMP_END);
        self.empire_gates();
        let mut seeds = self.empire_seeds();
        seeds.extend(
            self.gates[14..]
                .iter()
                .copied()
                .filter(|&(_, y)| (EMP_Y0..EMP_END).contains(&y)),
        );
        self.join_reach_rows(&seeds, EMP_Y0 - 2, EMP_END);
        for &i in &shut {
            self.door[i] = 0.0;
        }
    }

    /// Where the empires are walked from: each capital's middle.
    fn empire_seeds(&self) -> Vec<(i32, i32)> {
        let (rx, ry, rw, _) = ROMA;
        let (cx, cy, cw, _) = CHANGAN;
        vec![(rx + rw / 2, ry + 23), (cx + cw / 2, cy + 30)]
    }

    /// The lie of one empire's land: its height from noise, falling to the
    /// sea along two sides and rising into mountains along the other two,
    /// flattened round its places; then grass, sand, water and rock, and
    /// what grows.
    fn empire_ground(&mut self, elev: &mut [f32], seed: u32, rome: bool) {
        let (x0, x1) = if rome {
            (0, EMP_SPLIT - 3)
        } else {
            (EMP_SPLIT + 3, W)
        };
        let s = seed ^ if rome { 0x0052_6f6d } else { 0x0043_6869 };
        let mut rng = Rng::new(s as u64);
        let flat: Vec<((i32, i32), f32)> = if rome {
            let (rx, ry, rw, rh) = ROMA;
            vec![
                ((rx + rw / 2, ry + rh / 2), 34.0),
                ((CASTRA.0 + 7, CASTRA.1 + 6), 12.0),
                ((84, 728), 12.0),
                ((22, 622), 10.0),
                ((64, 628), 10.0),
            ]
        } else {
            let (cx, cy, cw, ch) = CHANGAN;
            vec![
                ((cx + cw / 2, cy + ch / 2), 36.0),
                ((JADE_GATE, WALL_ROW), 12.0),
                ((JADE_GATE + 4, 617), 10.0),
                ((142, 672), 10.0),
            ]
        };
        for y in EMP_Y0..EMP_Y1 {
            for x in x0..x1 {
                let i = idx(x, y);
                // (Rome's lies a little higher: less of it under water)
                let mut e =
                    fbm(x as f32 / 24.0, y as f32 / 24.0, s) + if rome { 0.05 } else { 0.0 };
                // the sea: Rome's west and south, China's east and south
                let sea = if rome {
                    x.min(EMP_Y1 - 1 - y)
                } else {
                    (x1 - 1 - x).min(EMP_Y1 - 1 - y)
                } as f32;
                if sea < 12.0 {
                    e -= (12.0 - sea) * 0.05;
                }
                for &((px, py), r) in &flat {
                    let d = (((x - px).pow(2) + (y - py).pow(2)) as f32).sqrt();
                    if d < r {
                        let t = ((r - d) / (r * 0.4)).min(1.0);
                        e += (0.5 - e) * t;
                    }
                }
                elev[i] = e;
                self.shade[i] = (hash(x, y, s ^ 0x55) * 255.0) as u8;
                let mo = fbm(x as f32 / 18.0 + 50.0, y as f32 / 18.0 + 50.0, s ^ 0x77);
                self.t[i] = if e < 0.33 {
                    T_WATER
                } else if e < 0.36 {
                    T_SAND
                } else if e < 0.69 {
                    T_GRASS
                } else {
                    T_MOUNT
                };
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.res[i] = 12;
                if self.t[i] != T_GRASS {
                    continue;
                }
                let r = rng.f();
                // Rome's land is dry: trees in stands where it is wetter,
                // scattered elsewhere; China's is green and wooded
                let (wood, lone) = if rome { (0.24, 0.02) } else { (0.42, 0.035) };
                self.o[i] = if mo > 0.56 && r < wood {
                    O_TREE
                } else if r < lone {
                    O_TREE
                } else if r < lone + 0.025 {
                    O_BUSH
                } else if r < lone + 0.04 {
                    O_FLOWERS
                } else {
                    O_NONE
                };
                if mo < 0.35 && rng.f() < if rome { 0.12 } else { 0.04 } {
                    self.t[i] = T_DIRT;
                }
            }
        }
        // the mountains along the two landward sides
        if rome {
            self.range(
                elev,
                &[(2, 612), (40, 608), (80, 611), (114, 609)],
                12.0,
                s ^ 0xa1,
            );
            self.range(
                elev,
                &[(113, 612), (110, 660), (112, 700), (110, 750)],
                9.0,
                s ^ 0xa2,
            );
        } else {
            self.range(
                elev,
                &[(EMP_SPLIT + 4, 606), (124, 650), (126, 700), (124, 752)],
                10.0,
                s ^ 0xa3,
            );
            self.range(elev, &[(126, 605), (180, 604), (236, 606)], 5.0, s ^ 0xa4);
        }
    }

    /// a run of wall from a to b (inclusive), along x or y, on paving
    fn emp_wall(&mut self, a: (i32, i32), b: (i32, i32), style: u8) {
        for y in a.1.min(b.1)..=a.1.max(b.1) {
            for x in a.0.min(b.0)..=a.0.max(b.0) {
                if !inb(x, y) {
                    continue;
                }
                let i = idx(x, y);
                if self.o[i] == O_WALL && self.style[i] != style {
                    continue;
                }
                self.t[i] = T_COBBLE;
                self.o[i] = O_WALL;
                self.style[i] = style;
                self.road[i] = false;
            }
        }
    }

    /// a square tower of n×n wall tiles
    fn emp_tower(&mut self, x: i32, y: i32, n: i32, style: u8) {
        for ty in y..y + n {
            for tx in x..x + n {
                if inb(tx, ty) {
                    let i = idx(tx, ty);
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_WALL;
                    self.style[i] = style;
                    self.road[i] = false;
                }
            }
        }
    }

    /// A walled city's ring: its walls, a 2-wide gate in the middle of each
    /// side asked for (n, s, w, e), towers at the corners and beside the
    /// gates and along the sides every `every` tiles.
    #[allow(clippy::too_many_arguments)]
    fn ring_wall(
        &mut self,
        (x0, y0, w, h): (i32, i32, i32, i32),
        gates: [bool; 4],
        wall: u8,
        tower: u8,
        every: i32,
    ) -> [(i32, i32); 4] {
        let (xe, ye) = (x0 + w - 1, y0 + h - 1);
        let (gx, gy) = (x0 + w / 2 - 1, y0 + h / 2 - 1);
        let sides = [
            ((x0, y0), (xe, y0), gates[0], true),
            ((x0, ye), (xe, ye), gates[1], true),
            ((x0, y0), (x0, ye), gates[2], false),
            ((xe, y0), (xe, ye), gates[3], false),
        ];
        for (a, b, gate, along_x) in sides {
            if !gate {
                self.emp_wall(a, b, wall);
            } else if along_x {
                self.emp_wall(a, (gx - 1, b.1), wall);
                self.emp_wall((gx + 2, a.1), b, wall);
            } else {
                self.emp_wall(a, (a.0, gy - 1), wall);
                self.emp_wall((a.0, gy + 2), b, wall);
            }
        }
        for (tx, ty) in [(x0, y0), (xe - 1, y0), (x0, ye - 1), (xe - 1, ye - 1)] {
            self.emp_tower(tx, ty, 2, tower);
        }
        // beside the gates
        if gates[0] {
            self.emp_tower(gx - 2, y0, 2, tower);
            self.emp_tower(gx + 2, y0, 2, tower);
        }
        if gates[1] {
            self.emp_tower(gx - 2, ye - 1, 2, tower);
            self.emp_tower(gx + 2, ye - 1, 2, tower);
        }
        if gates[2] {
            self.emp_tower(x0, gy - 2, 2, tower);
            self.emp_tower(x0, gy + 2, 2, tower);
        }
        if gates[3] {
            self.emp_tower(xe - 1, gy - 2, 2, tower);
            self.emp_tower(xe - 1, gy + 2, 2, tower);
        }
        // and along the sides, clear of the gates
        let mut k = every;
        while k < w - every / 2 {
            if (x0 + k - gx).abs() > 4 {
                self.emp_tower(x0 + k, y0, 2, tower);
                self.emp_tower(x0 + k, ye - 1, 2, tower);
            }
            k += every;
        }
        let mut k = every;
        while k < h - every / 2 {
            if (y0 + k - gy).abs() > 4 {
                self.emp_tower(x0, y0 + k, 2, tower);
                self.emp_tower(xe - 1, y0 + k, 2, tower);
            }
            k += every;
        }
        // where each gate opens: north, south, west, east
        [(gx, y0), (gx, ye), (x0, gy), (xe, gy)]
    }

    /// A house that is a home, not a shop: no sign or wares outside, a
    /// family's things inside, one of them at home; `up` storeys above.
    fn emp_home(&mut self, bx: i32, by: i32, style: u8, up: usize) {
        for y in by..by + 6 {
            for x in bx..bx + 8 {
                let edge = x == bx || x == bx + 7 || y == by || y == by + 5;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = style;
            }
        }
        self.set_door(bx + 3, by + 5);
        self.set_door(bx + 4, by + 5);
        for (x, y, south, o) in [
            (bx + 1, by + 3, false, O_HEARTH),
            (bx + 5, by + 1, true, O_CHEST),
            (bx + 2, by + 1, true, O_JARS),
            (bx + 6, by + 3, false, O_TABLE),
            (bx + 6, by + 4, true, O_STOOL),
            (bx + 1, by + 4, false, O_PLANT),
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
            style,
            floors: vec![],
            part_of: None,
        });
        self.npcs.push((V_FOLK, bx + 3, by + 2));
        if up > 0 {
            let rooms = vec![CENACULA; up];
            self.add_floors(bx, by, &rooms);
        }
    }

    /// A shop: as the land's, but with only its sign before the door (the
    /// streets here are narrow, and a barrel would shut the way).
    fn emp_shop(&mut self, bx: i32, by: i32, style: u8, vendor: usize) {
        self.building(bx, by, style, vendor);
        for dx in [1, 2, 6] {
            let i = idx(bx + dx, by + 6);
            if matches!(self.o[i], O_BARREL | O_CRATE | O_SACKS) {
                self.o[i] = O_NONE;
            }
        }
    }

    /// Put `o` on bare ground at (x, y) (with `style`), if nothing is there.
    fn emp_put(&mut self, x: i32, y: i32, o: u8, style: u8) {
        if !inb(x, y) {
            return;
        }
        let i = idx(x, y);
        if self.o[i] == O_NONE && !self.road[i] && !matches!(self.t[i], T_WATER | T_MOUNT | T_VOID)
        {
            self.o[i] = o;
            self.style[i] = style;
            self.res[i] = 12;
        }
    }

    /// Clear and pave a rectangle (x0, y0, w, h) with `t`.
    fn emp_pave(&mut self, x0: i32, y0: i32, w: i32, h: i32, t: u8) {
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                if inb(x, y) && self.o[idx(x, y)] != O_WALL {
                    let i = idx(x, y);
                    self.t[i] = t;
                    self.o[i] = O_NONE;
                    self.road[i] = false;
                }
            }
        }
    }

    /// An ankh shrine on a little paved square.
    fn emp_shrine(&mut self, ax: i32, ay: i32) {
        for y in ay - 1..=ay + 1 {
            for x in ax - 1..=ax + 1 {
                self.set(x, y, T_COBBLE, O_NONE);
            }
        }
        self.set_o(ax, ay, O_ANKH);
        self.ankhs.push((ax, ay));
    }

    /// A camp in the wild: trodden earth, tents round a fire, bones.
    fn emp_camp(&mut self, cx: i32, cy: i32, r: i32, rng: &mut Rng) {
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                let d = (((x - cx).pow(2) + (y - cy).pow(2)) as f32).sqrt();
                if d < r as f32 && inb(x, y) && !matches!(self.t[idx(x, y)], T_WATER | T_VOID) {
                    self.set(x, y, T_DIRT, O_NONE);
                }
            }
        }
        self.set_o(cx, cy, O_FIRE);
        for (dx, dy) in [(-4, -2), (3, -3), (4, 2), (-2, 4), (-5, 2)] {
            self.set_o(cx + dx, cy + dy, O_TENT);
        }
        for _ in 0..5 {
            let (x, y) = (cx + rng.range(-r + 1, r - 1), cy + rng.range(-r + 1, r - 1));
            if self.obj(x, y) == O_NONE && (x, y) != (cx, cy) {
                self.set_o(x, y, if rng.f() < 0.5 { O_BONES } else { O_SACKS });
            }
        }
    }

    // ------------------------------------------------------------ Rome

    fn rome(&mut self, elev: &mut [f32], rng: &mut Rng, seed: u32) {
        // the Tiber: down out of the hills, round the north of the city
        // and away west to the sea
        self.carve_river(
            &[
                (106, 618),
                (90, 632),
                (66, 640),
                (40, 644),
                (26, 660),
                (20, 690),
                (12, 716),
                (-4, 728),
            ],
            seed ^ 0x7ebe,
        );
        self.roma(elev, rng);
        let (x0, y0, w, h) = ROMA;
        let (ng, sg, eg) = (
            (x0 + w / 2 - 1, y0),
            (x0 + w / 2 - 1, y0 + h - 1),
            (x0 + w - 1, y0 + 22),
        );
        // the roads: north over the Tiber to where the gate from the North
        // stands; the Via Appia south to the villa; east to the camp
        let north = self.carve_road((ng.0, ng.1 - 1), (64, 626), seed ^ 0x501);
        self.road_post(&north);
        let appia = self.carve_road((sg.0, sg.1 + 1), (84, 734), seed ^ 0x502);
        self.road_post(&appia);
        self.carve_road((eg.0 + 1, eg.1), (CASTRA.0 + 7, CASTRA.1 - 1), seed ^ 0x503);
        // cypresses along the roads near the city
        for (k, &(x, y)) in north.iter().chain(appia.iter()).enumerate() {
            if k % 3 == 0 {
                for (dx, dy) in [(-2, 0), (3, 1)] {
                    let (px, py) = (x + dx, y + dy);
                    if !self.in_roma(px, py) && self.tile(px, py) == T_GRASS {
                        self.emp_put(px, py, O_TREE, CYPRESS);
                    }
                }
            }
        }
        self.castra(elev);
        self.villa(elev, rng);
        self.aqueduct();
        // the wild: barbarians camped in the woods under the Alps, brigands
        // in the southern hills
        self.emp_camp(22, 622, 6, rng);
        self.pois.push(("Barbarian camp", 22, 622));
        // shrines beside the roads
        for road in [&appia, &north] {
            let (x, y) = road[road.len() * 2 / 3];
            self.emp_shrine(x + 3, y);
        }
        self.spawns.extend([
            ("barbarian", 22, 622, 7, 5),
            ("wolf", 44, 618, 10, 3),
            ("wolf", 100, 640, 10, 3),
            ("brigand", 36, 736, 9, 4),
            ("brigand", 96, 742, 8, 2),
            ("rabbit", 80, 650, 10, 4),
            ("rabbit", 30, 700, 10, 4),
            ("horse", 96, 680, 9, 3),
            ("pigeon", x0 + 25, y0 + 21, 5, 8),
            ("dog", x0 + 25, y0 + 30, 6, 2),
            ("cat", x0 + 12, y0 + 30, 6, 2),
            ("cat", x0 + 38, y0 + 18, 5, 2),
            ("hen", x0 + 10, y0 + 40, 4, 3),
        ]);
        self.pois.push(("Roman Empire", 30, 690));
        self.pois.push(("Tiber", 40, 646));
        self.pois.push(("Alps", 60, 608));
        self.pois.push(("Apennines", 112, 690));
    }

    /// Roma.
    fn roma(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (x0, y0, w, h) = ROMA;
        self.level_out(elev, x0, y0, w, h, 3);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = idx(x, y);
                self.t[i] = T_GRASS;
                self.o[i] = O_NONE;
            }
        }
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        let [ng, sg, _, eg] = self.ring_wall(
            ROMA,
            [true, true, false, true],
            WALL_ROMWALL,
            WALL_ROMTOWER,
            11,
        );
        // the cardo from gate to gate, the decumanus out of the east gate
        self.street((ng.0, y0 + 1), (ng.0, y0 + h - 2), 2);
        self.street((x0 + 1, eg.1), (x0 + w - 2, eg.1), 2);
        // the Forum, paved, about the crossing
        let (fx, fy) = p(14, 14);
        self.emp_pave(fx, fy, 24, 15, T_COBBLE);
        for y in fy..fy + 15 {
            for x in fx..fx + 24 {
                self.road[idx(x, y)] = true;
            }
        }
        // colonnades down its sides, statues at the corners, a fountain
        for k in 0..7 {
            let y = fy + 1 + k * 2;
            if (y - eg.1).abs() > 1 {
                self.o[idx(fx, y)] = O_PILLAR;
                self.style[idx(fx, y)] = 2;
                self.o[idx(fx + 23, y)] = O_PILLAR;
                self.style[idx(fx + 23, y)] = 2;
            }
        }
        for (x, y) in [
            (fx + 3, fy + 2),
            (fx + 20, fy + 2),
            (fx + 3, fy + 12),
            (fx + 20, fy + 12),
        ] {
            self.o[idx(x, y)] = O_STATUE;
        }
        for (x, y) in [
            (fx + 7, fy + 5),
            (fx + 8, fy + 5),
            (fx + 7, fy + 6),
            (fx + 8, fy + 6),
        ] {
            self.o[idx(x, y)] = O_FOUNTAIN;
        }
        for (x, y) in [(fx + 16, fy + 5), (fx + 6, fy + 11), (fx + 17, fy + 11)] {
            self.o[idx(x, y)] = O_LAMP;
        }
        // the Temple of Jupiter and the Basilica at the Forum's head
        let (tx, ty) = p(14, 8);
        self.emp_shop(tx, ty, WALL_MARBLE, V_HEALER);
        let (bx, by) = p(28, 8);
        self.emp_shop(bx, by, WALL_MARBLE, V_BANKER);
        for (x, y) in [(tx - 1, ty + 5), (tx + 8, ty + 5), (bx - 1, by + 5)] {
            self.o[idx(x, y)] = O_PILLAR;
            self.style[idx(x, y)] = 2;
        }
        // the Emperor's palace on its hill, gardens of cypress about it
        let (kx, ky) = p(37, 2);
        self.keep_styled(kx, ky, V_RAJA, WALL_MARBLE);
        for (x, y) in [(kx + 12, ky + 8)] {
            self.o[idx(x, y)] = O_PILLAR;
            self.style[idx(x, y)] = 2;
        }
        for (dx, dy) in [(50, 11), (49, 1), (44, 12), (40, 12)] {
            let (x, y) = p(dx, dy);
            self.emp_put(x, y, O_TREE, CYPRESS);
        }
        // the trades: the smith, the augur and the mercator in the west, the
        // medicus by the palace, the taberna south of the Forum
        self.emp_shop(x0 + 3, y0 + 1, WALL_ROMAN, V_SMITH);
        self.emp_shop(x0 + 3, y0 + 8, WALL_ROMAN, V_MAGE);
        self.add_floors(x0 + 3, y0 + 8, &[CENACULA]);
        self.emp_shop(x0 + 3, y0 + 15, WALL_ROMAN, V_PROV);
        self.add_floors(x0 + 3, y0 + 15, &[CENACULA]);
        self.emp_shop(x0 + 14, y0 + 31, WALL_ROMAN, V_BARKEEP);
        self.add_floors(x0 + 14, y0 + 31, &[CENACULA, CENACULA]);
        // the insulae: three and four storeys of homes
        for (dx, dy, up) in [
            (11, 1, 3),
            (28, 1, 3),
            (3, 24, 2),
            (3, 31, 3),
            (3, 38, 1),
            (14, 38, 2),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_home(x, y, WALL_ROMAN, up);
        }
        // the baths: a great pool, lamps at its corners
        let (px, py) = p(40, 14);
        self.tank(px, py, 7, 4);
        self.pois.push(("Baths", px + 3, py + 2));
        // the Colosseum in the south-east
        self.colosseum(x0 + 40, y0 + 37, 9, 7);
        // lamps along the streets, trees in the yards
        for k in 0..6 {
            let y = y0 + 3 + k * 7;
            if (y - eg.1).abs() > 2 && !(fy..fy + 15).contains(&y) {
                self.emp_put(ng.0 - 1, y, O_LAMP, 0);
                self.emp_put(ng.0 + 2, y, O_LAMP, 0);
            }
        }
        for _ in 0..40 {
            let (x, y) = (x0 + rng.range(2, w - 3), y0 + rng.range(2, h - 3));
            let crowded = (-1..=1).any(|dy| {
                (-1..=1).any(|dx| matches!(self.obj(x + dx, y + dy), O_WALL | O_DOOR | O_SIGN))
            });
            if !crowded && self.tile(x, y) == T_GRASS {
                let k = if rng.f() < 0.5 { CYPRESS } else { 0 };
                self.emp_put(x, y, O_TREE, k);
            }
        }
        // guards at the gates, on the Forum and at the palace; folk about
        for (x, y) in [
            (ng.0, ng.1 + 1),
            (ng.0 + 1, ng.1 + 1),
            (sg.0, sg.1 - 1),
            (sg.0 + 1, sg.1 - 1),
            (eg.0 - 1, eg.1),
            (eg.0 - 1, eg.1 + 1),
            (fx + 12, fy + 3),
            (kx + 5, ky + 9),
            (kx + 7, ky + 9),
        ] {
            self.npcs.push((V_GUARD, x, y));
        }
        for (dx, dy) in [(4, 4), (11, 4), (19, 9), (6, 11), (16, 8), (8, 18), (18, 4)] {
            self.npcs.push((V_FOLK, fx + dx, fy + dy));
        }
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        self.pois.push(("Roma", x0 + w / 2, y0 + h / 2));
        self.pois.push(("Forum", fx + 12, fy + 7));
        self.pois.push(("Temple of Jupiter", tx + 4, ty + 3));
        self.pois.push(("Emperor's palace", kx + 6, ky + 4));
        self.pois.push(("Colosseum", x0 + 40, y0 + 37));
        let _ = sg;
    }

    /// The Colosseum: an oval ring of travertine arches about (cx, cy),
    /// radii rx and ry, round a floor of sand, an entrance at each end of
    /// each axis.
    fn colosseum(&mut self, cx: i32, cy: i32, rx: i32, ry: i32) {
        for y in cy - ry..=cy + ry {
            for x in cx - rx..=cx + rx {
                let (fx, fy) = (
                    (x - cx) as f32 / (rx as f32 + 0.5),
                    (y - cy) as f32 / (ry as f32 + 0.5),
                );
                let d = fx * fx + fy * fy;
                if d > 1.0 {
                    continue;
                }
                let i = idx(x, y);
                self.o[i] = O_NONE;
                self.road[i] = false;
                // the ring: the outermost tiles of the oval
                let outer = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                    let (gx, gy) = (
                        (x + dx - cx) as f32 / (rx as f32 + 0.5),
                        (y + dy - cy) as f32 / (ry as f32 + 0.5),
                    );
                    gx * gx + gy * gy > 1.0
                });
                let gate = (x - cx).abs() <= 1 && (y - cy).abs() >= ry - 1
                    || (y - cy).abs() <= 0 && (x - cx).abs() >= rx - 1;
                if outer && !gate {
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_ARENA;
                } else {
                    self.t[i] = if outer { T_COBBLE } else { T_SAND };
                }
            }
        }
        // a gladiator or two at practice, and the crowd's guards
        self.npcs.push((V_GUARD, cx, cy + ry));
        self.npcs.push((V_FOLK, cx - 2, cy));
        self.npcs.push((V_FOLK, cx + 3, cy - 1));
    }

    /// The aqueduct: arches striding from the springs in the hills to the
    /// city's north-east corner, broken where the roads pass under.
    fn aqueduct(&mut self) {
        let (x0, y0, w, _) = ROMA;
        let (ax, ay) = (x0 + w, y0 + 3);
        let (bx, by) = (106, 646);
        let mut prev = (bx, by);
        let n = (bx - ax).abs().max((by - ay).abs());
        for k in 0..=n {
            let x = bx + (ax - bx) * k / n;
            let y = by + (ay - by) * k / n;
            // step along x, then along y, so the run is unbroken
            for (px, py) in [(x, prev.1), (x, y)] {
                if !inb(px, py) || self.in_roma(px, py) && px < x0 + w {
                    continue;
                }
                let i = idx(px, py);
                if self.road[i] || matches!(self.t[i], T_WATER | T_BRIDGE | T_MOUNT) {
                    continue;
                }
                self.t[i] = T_COBBLE;
                self.o[i] = O_WALL;
                self.style[i] = WALL_AQUEDUCT;
            }
            prev = (x, y);
        }
        self.pois.push(("Aqueduct", (ax + bx) / 2, (ay + by) / 2));
    }

    /// The legion's camp: a palisade square, tents in rows, the standards
    /// and the commander's tent, a fire, legionaries.
    fn castra(&mut self, elev: &mut [f32]) {
        let (x0, y0, w, h) = CASTRA;
        self.level_out(elev, x0, y0, w, h, 2);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let edge = x == x0 || y == y0 || x == x0 + w - 1 || y == y0 + h - 1;
                let gate = (x - (x0 + w / 2)).abs() <= 1 && (y == y0 || y == y0 + h - 1);
                self.set(x, y, T_DIRT, if edge && !gate { O_FENCE } else { O_NONE });
            }
        }
        for row in [y0 + 3, y0 + 7] {
            for x in (x0 + 2..x0 + w - 2).step_by(3) {
                if (x - (x0 + w / 2)).abs() > 1 {
                    self.set_o(x, row, O_TENT);
                }
            }
        }
        self.set_o(x0 + w / 2, y0 + 5, O_FIRE);
        self.set_o(x0 + 2, y0 + 10, O_RACK);
        self.set_o(x0 + w - 3, y0 + 10, O_ARMOUR);
        self.set_o(x0 + w - 3, y0 + 1, O_BARREL);
        for (dx, dy) in [
            (w / 2 - 1, 1),
            (w / 2 + 1, 1),
            (w / 2, h - 2),
            (3, 5),
            (w - 4, 5),
            (w / 2 - 2, 9),
        ] {
            self.npcs.push((V_GUARD, x0 + dx, y0 + dy));
        }
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        self.pois.push(("Legion camp", x0 + w / 2, y0 + h / 2));
    }

    /// A villa among its vineyards and olive groves, at the Via Appia's end.
    fn villa(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (vx, vy) = (80, 722);
        self.level_out(elev, vx - 10, vy - 8, 26, 20, 1);
        self.emp_home(vx, vy, WALL_ROMAN, 1);
        // the vineyard west of the house, the olives east
        for row in 0..5 {
            let y = vy - 6 + row * 2;
            for x in vx - 9..vx - 2 {
                self.emp_put(x, y, O_VINE, 0);
            }
        }
        for y in (vy - 6..vy + 10).step_by(3) {
            for x in (vx + 10..vx + 16).step_by(2) {
                if rng.f() < 0.85 {
                    self.emp_put(x, y, O_TREE, OLIVE);
                }
            }
        }
        self.spawns.extend([
            ("sheep", vx + 4, vy + 10, 4, 4),
            ("pig", vx - 4, vy + 9, 3, 2),
        ]);
        self.pois.push(("Villa", vx + 4, vy + 3));
    }

    // ------------------------------------------------------------ China

    fn china(&mut self, elev: &mut [f32], rng: &mut Rng, seed: u32) {
        // the Wei: out of the western mountains, under the city's south
        // wall and away east to the sea
        self.carve_river(
            &[
                (130, 688),
                (146, 708),
                (170, 712),
                (196, 708),
                (214, 716),
                (230, 712),
                (244, 718),
            ],
            seed ^ 0x3e1,
        );
        self.changan(elev, rng);
        let (x0, y0, w, h) = CHANGAN;
        let (wg, sg) = ((x0, y0 + h / 2 - 1), (x0 + w / 2 - 1, y0 + h - 1));
        // the Great Wall across the north, the Jade Gate in it
        self.great_wall(elev, seed);
        // the roads: from the west gate out to where the gate from the
        // North stands, and on north to the Jade Gate; south over the Wei
        let west = self.carve_road((wg.0 - 1, wg.1), (142, 672), seed ^ 0x601);
        self.road_post(&west);
        // (round the city's north-west corner, not through it)
        self.carve_road((142, 670), (146, 642), seed ^ 0x605);
        let north = self.carve_road((146, 642), (JADE_GATE, WALL_ROW + 2), seed ^ 0x602);
        self.road_post(&north);
        self.carve_road(
            (JADE_GATE, WALL_ROW - 2),
            (JADE_GATE + 2, 618),
            seed ^ 0x603,
        );
        let south = self.carve_road((sg.0, sg.1 + 1), (182, 738), seed ^ 0x604);
        self.road_post(&south);
        // the steppe beyond the Wall: open grass, few trees
        for y in EMP_Y0..WALL_ROW - 1 {
            for x in EMP_SPLIT..W {
                let i = idx(x, y);
                if self.o[i] == O_TREE && hash(x, y, seed ^ 0x57e) < 0.9 {
                    self.o[i] = if hash(x, y, seed ^ 0x57f) < 0.2 {
                        O_BUSH
                    } else {
                        O_NONE
                    };
                }
            }
        }
        // the nomads' camp of round tents on the steppe
        self.emp_camp(JADE_GATE + 4, 617, 5, rng);
        self.pois.push(("Nomad camp", JADE_GATE + 4, 617));
        // a bamboo grove in the western hills, and its pandas
        self.emp_bamboo(140, 734, 7, seed);
        // the karst peaks in the south-east
        let mut krng = Rng::new(seed as u64 ^ 0x6a25);
        let mut peaks: Vec<(i32, i32)> = vec![];
        for _ in 0..60 {
            let (cx, cy) = (krng.range(194, 230), krng.range(720, 744));
            // each a tooth of its own, standing apart
            if peaks.len() >= 16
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
                    if (x - cx).pow(2) + (y - cy).pow(2) <= r * r + 1
                        && inb(x, y)
                        && self.t[idx(x, y)] == T_GRASS
                        && !self.road[idx(x, y)]
                    {
                        let i = idx(x, y);
                        self.t[i] = T_MOUNT;
                        self.o[i] = O_NONE;
                        elev[i] = 0.72;
                    }
                }
            }
        }
        // plum and cherry, pine: the trees round the city are cherry in
        // the gardens; the rest grow as they will (drawn by the realm)
        for road in [&south, &north] {
            let (x, y) = road[road.len() / 3];
            self.emp_shrine(x + 3, y);
        }
        self.spawns.extend([
            ("nomad", JADE_GATE + 4, 617, 7, 5),
            ("wolf", 150, 614, 10, 3),
            ("wolf", 226, 616, 9, 2),
            ("bandit", 140, 746, 8, 4),
            ("bandit", 232, 690, 7, 2),
            ("tiger", 214, 744, 10, 2),
            ("tiger", 136, 712, 8, 1),
            ("rabbit", 200, 640, 10, 4),
            ("rabbit", 160, 720, 10, 4),
            ("horse", 210, 616, 10, 4),
            ("pigeon", x0 + w / 2, y0 + 24, 5, 8),
            ("dog", x0 + 12, y0 + 30, 6, 2),
            ("cat", x0 + 40, y0 + 24, 6, 2),
            ("cat", x0 + 12, y0 + 10, 5, 2),
            ("hen", x0 + 6, y0 + 42, 4, 3),
        ]);
        self.pois.push(("Chinese Empire", 210, 690));
        self.pois.push(("Wei river", 190, 710));
        self.pois.push(("Karst peaks", 212, 732));
    }

    /// Chang'an.
    fn changan(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (x0, y0, w, h) = CHANGAN;
        self.level_out(elev, x0, y0, w, h, 3);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = idx(x, y);
                self.t[i] = T_GRASS;
                self.o[i] = O_NONE;
            }
        }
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
        for (x, y) in [
            (ax, iy + ih + 1),
            (ax + 1, iy + ih + 1),
            (kx + 4, ky + 9),
            (kx + 7, ky + 9),
            (ix + 3, iy + 10),
            (ix + iw - 4, iy + 10),
        ] {
            self.npcs.push((V_GUARD, x, y));
        }
        for (x, y) in [(ix + 1, iy + 7), (ix + iw - 2, iy + 7)] {
            self.emp_put(x, y, O_TREE, 0);
        }
        // the trades in courtyard houses: the west quarter
        self.emp_shop(x0 + 3, y0 + 2, WALL_CHINA, V_SMITH);
        self.emp_shop(x0 + 3, y0 + 9, WALL_CHINA, V_MAGE);
        self.add_floors(x0 + 3, y0 + 9, &[CENACULA]);
        self.emp_shop(x0 + 3, y0 + 16, WALL_CHINA, V_PROV);
        self.emp_shop(x0 + 11, y0 + 25, WALL_CHINA, V_BARKEEP);
        self.add_floors(x0 + 11, y0 + 25, &[CENACULA]);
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
            (31, 32, 1),
            (31, 39, 0),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_home(x, y, WALL_CHINA, up);
        }
        // the pagoda and its temple in the south-east
        let (gx, gy) = p(44, 30);
        self.pagoda(gx, gy, 7);
        self.emp_shop(x0 + 44, y0 + 39, WALL_CHPALACE, V_HEALER);
        // the garden pond, cherries round it
        let (qx, qy) = p(42, 10);
        self.tank(qx, qy, 7, 4);
        for (dx, dy) in [(-1, 5), (7, 5), (3, 6), (-1, -1)] {
            self.emp_put(qx + dx, qy + dy, O_TREE, 0);
        }
        // the west market's wares, the east market's
        for (dx, dy, o) in [
            (20, 20, O_SACKS),
            (21, 20, O_JARS),
            (23, 20, O_CRATE),
            (20, 27, O_JARS),
            (22, 27, O_SACKS),
            (33, 20, O_SACKS),
            (34, 20, O_CRATE),
            (36, 27, O_JARS),
            (38, 27, O_SACKS),
        ] {
            let (x, y) = p(dx, dy);
            self.emp_put(x, y, o, 0);
        }
        let (cx, cy) = p(25, 28);
        self.place(cx, cy, O_CART, true);
        // red lanterns along the avenues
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
            let (x, y) = (x0 + rng.range(2, w - 3), y0 + rng.range(18, h - 3));
            let crowded = (-1..=1).any(|dy| {
                (-1..=1).any(|dx| matches!(self.obj(x + dx, y + dy), O_WALL | O_DOOR | O_SIGN))
            });
            if !crowded && self.tile(x, y) == T_GRASS {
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
        for (dx, dy) in [
            (22, 22),
            (33, 26),
            (26, 33),
            (16, 23),
            (40, 24),
            (29, 40),
            (20, 30),
        ] {
            self.npcs.push((V_FOLK, x0 + dx, y0 + dy));
        }
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        self.pois.push(("Chang'an", x0 + w / 2, y0 + h / 2));
        self.pois.push(("Imperial City", ax, iy + 7));
        self.pois.push(("Pagoda", gx + 3, gy + 3));
    }

    /// A pagoda: a square hall 7×7, `storeys` high, an image on every floor.
    fn pagoda(&mut self, bx: i32, by: i32, storeys: usize) {
        let n = 7;
        for y in by..by + n {
            for x in bx..bx + n {
                let edge = x == bx || x == bx + n - 1 || y == by || y == by + n - 1;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = WALL_PAGODA;
            }
        }
        self.set_door(bx + 3, by + n - 1);
        for (x, y, o) in [
            (bx + 3, by + 1, O_STATUE),
            (bx + 2, by + 1, O_CANDLES),
            (bx + 4, by + 1, O_CANDLES),
            (bx + 1, by + 4, O_JARS),
        ] {
            let i = idx(x, y);
            self.o[i] = o;
            self.style[i] |= FACE_S;
        }
        self.buildings.push(Building {
            x: bx,
            y: by,
            w: n,
            h: n,
            vendor: V_FOLK,
            style: WALL_PAGODA,
            floors: vec![],
            part_of: None,
        });
        let rooms = vec![SHRINE; storeys - 1];
        self.add_floors(bx, by, &rooms);
        self.npcs.push((V_FOLK, bx + 3, by + 3));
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
        for x in EMP_SPLIT + 3..W {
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
            if (x - EMP_SPLIT) % 15 == 7 && (x - JADE_GATE).abs() > 5 {
                for (dx, dy) in [(0, -1), (1, -1), (0, 0), (1, 0)] {
                    let (tx, ty) = (x + dx, y + dy);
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
        for (x, to) in [
            (JADE_GATE - 6, row(JADE_GATE - 6)),
            (JADE_GATE + 6, row(JADE_GATE + 6)),
        ] {
            self.emp_wall((x, gy.min(to)), (x, gy.max(to)), WALL_GREATWALL);
        }
        for x in [JADE_GATE - 7, JADE_GATE + 7] {
            let y = row(x);
            self.emp_wall((x, gy.min(y)), (x, gy.max(y)), WALL_GREATWALL);
        }
        for (dx, dy) in [(-1, 2), (2, 2), (-4, 3), (4, 3)] {
            self.npcs.push((V_GUARD, JADE_GATE + dx, gy + dy));
        }
        self.set_o(JADE_GATE - 5, gy + 3, O_LAMP);
        self.set_o(JADE_GATE + 5, gy + 3, O_LAMP);
        self.set_o(JADE_GATE + 4, gy + 4, O_RACK);
        self.empire_towns
            .push((JADE_GATE - 6, gy - 1, JADE_GATE + 7, gy + 5));
        self.pois.push(("The Great Wall", 150, WALL_ROW));
        self.pois.push(("Jade Gate", JADE_GATE, gy));
    }

    /// A grove of bamboo about (cx, cy), radius r, and a pair of pandas.
    fn emp_bamboo(&mut self, cx: i32, cy: i32, r: i32, seed: u32) {
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                if !inb(x, y) {
                    continue;
                }
                let i = idx(x, y);
                if !matches!(self.t[i], T_GRASS | T_DIRT) || self.road[i] {
                    continue;
                }
                let d = (((x - cx).pow(2) + (y - cy).pow(2)) as f32).sqrt();
                let edge =
                    r as f32 * (0.7 + 0.4 * fbm(x as f32 / 4.0, y as f32 / 4.0, seed ^ 0xBA));
                if d >= edge {
                    continue;
                }
                let k = (1.0 - d / edge).clamp(0.0, 1.0);
                self.t[i] = T_GRASS;
                self.o[i] = if hash(x, y, seed ^ 0xB01) < 0.3 + 0.5 * k {
                    O_BAMBOO
                } else {
                    O_NONE
                };
                self.res[i] = 12;
            }
        }
        self.spawns.push(("panda", cx, cy, r - 2, 2));
        self.pois.push(("Bamboo grove", cx, cy));
    }

    // ------------------------------------------------------------ the gates

    /// The gates: the North to Rome from its far west, the North to China
    /// from beyond the eastern range, and the Void's crossroads to each.
    fn empire_gates(&mut self) {
        let pairs = [
            ((R_NORTH, (16, 150)), (R_ROME, (64, 624))),
            ((R_NORTH, (224, 84)), (R_CHINA, (140, 668))),
        ];
        let first = self.gates.len();
        for ((ra, na), (rb, nb)) in pairs {
            let a = self.gate_spot(na, ra);
            self.clear_ring(a);
            let b = self.gate_spot(nb, rb);
            self.clear_ring(b);
            self.gates.push(a);
            self.gates.push(b);
        }
        // the crossroads: west on the Isle of the Gate for Rome, east for
        // China, paved out to from its middle
        let (hx, hy) = (self.isles[0].x, self.isles[0].y);
        for (r, dx, near) in [(R_ROME, -7, (40, 724)), (R_CHINA, 7, (204, 724))] {
            let v = (hx + dx, hy);
            let steps = dx.abs();
            for j in 0..=steps {
                let x = hx + dx.signum() * j;
                for yy in hy - 1..=hy + 1 {
                    self.ground_void(x, yy);
                    let i = idx(x, yy);
                    if !matches!(self.o[i], O_MOONGATE | O_ANKH) {
                        self.o[i] = O_NONE;
                    }
                    self.reach[i] = true;
                }
            }
            for yy in v.1 - 1..=v.1 + 1 {
                for xx in v.0 - 1..=v.0 + 1 {
                    self.ground_void(xx, yy);
                    self.o[idx(xx, yy)] = O_NONE;
                    self.reach[idx(xx, yy)] = true;
                }
            }
            self.o[idx(v.0, v.1)] = O_MOONGATE;
            let land = self.gate_spot(near, r);
            self.clear_ring(land);
            self.gates.push(v);
            self.gates.push(land);
        }
        for k in first..self.gates.len() {
            let (x, y) = self.gates[k];
            self.pois.push((gate_name(self.gate_leads_to(k)), x, y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rome_and_china_are_realms_with_their_capitals_and_gates() {
        for seed in [1, 42, 1997] {
            let mut m = generate(seed);
            assert_eq!(m.gates.len(), 26, "seed {seed}");
            let want = [
                (R_NORTH, R_ROME),
                (R_NORTH, R_CHINA),
                (R_VOID, R_ROME),
                (R_VOID, R_CHINA),
            ];
            for (p, &(ra, rb)) in want.iter().enumerate() {
                let (a, b) = (m.gates[14 + 2 * p], m.gates[15 + 2 * p]);
                assert_eq!(
                    (m.realm(a.0, a.1), m.realm(b.0, b.1)),
                    (ra, rb),
                    "seed {seed}"
                );
                for g in [a, b] {
                    assert_eq!(m.obj(g.0, g.1), O_MOONGATE);
                    assert!(m.reach[idx(g.0, g.1)], "seed {seed}: {g:?}");
                }
            }
            // Rome's gate from the North is a walk from Roma's forum, and
            // China's from Chang'an's avenue; and nothing walks from one
            // empire into the other
            let (rx, ry, rw, _) = ROMA;
            let g = m.gates[15];
            assert!(
                m.find_path(g.0, g.1 + 1, rx + rw / 2, ry + 22, 1).is_some(),
                "seed {seed}: Roma from its gate"
            );
            let (cx, cy, cw, _) = CHANGAN;
            let g = m.gates[17];
            assert!(
                m.find_path(g.0, g.1 + 1, cx + cw / 2, cy + 30, 1).is_some(),
                "seed {seed}: Chang'an from its gate"
            );
            // the crossroads' gates are a walk from the Void's way in
            let home = m.gates[1];
            for k in [18, 20] {
                let v = m.gates[k];
                assert!(
                    m.find_path(home.0, home.1 + 1, v.0, v.1, 0).is_some(),
                    "seed {seed}: crossroads gate {k}"
                );
            }
            // past the Jade Gate, the steppe
            assert!(
                m.find_path(cx + cw / 2, cy + 30, JADE_GATE, WALL_ROW - 6, 1)
                    .is_some(),
                "seed {seed}: through the Jade Gate"
            );
            for y in EMP_Y0 - 2..EMP_END {
                for x in 0..W {
                    if !m.passable(x, y) {
                        continue;
                    }
                    let r = m.realm(x, y);
                    for &(dx, dy) in DIRS.iter() {
                        let (nx, ny) = (x + dx, y + dy);
                        if inb(nx, ny) && m.can_step(x, y, dx, dy) {
                            assert_eq!(m.realm(nx, ny), r, "seed {seed}: {x},{y}");
                        }
                    }
                }
            }
            // the cities stand whole: walls, the Colosseum, the pagoda
            assert!(m.guarded(rx + rw / 2, ry + 22) && m.guarded(cx + cw / 2, cy + 30));
            assert!(m
                .buildings
                .iter()
                .any(|b| b.style == WALL_PAGODA && b.storeys() >= 6));
            assert!(
                (0..N)
                    .filter(|&i| m.o[i] == O_WALL && m.style[i] == WALL_ARENA)
                    .count()
                    > 20
            );
            assert!(
                (0..N)
                    .filter(|&i| m.o[i] == O_WALL && m.style[i] == WALL_GREATWALL)
                    .count()
                    > 80
            );
            assert!(m.npcs.iter().filter(|n| n.0 == V_RAJA).count() >= 2);
            for b in m
                .buildings
                .iter()
                .filter(|b| (EMP_Y0..EMP_END).contains(&b.y))
            {
                for y in b.y..b.y + b.h {
                    for x in b.x..b.x + b.w {
                        assert_ne!(m.tile(x, y), T_VOID, "seed {seed}: building at {x},{y}");
                    }
                }
                // every door can be walked up to
                let door = (b.x..b.x + b.w)
                    .any(|x| m.obj(x, b.y + b.h - 1) == O_DOOR && m.reach[idx(x, b.y + b.h)]);
                assert!(
                    door,
                    "seed {seed}: the house at {},{} is shut off",
                    b.x, b.y
                );
            }
        }
    }
}
