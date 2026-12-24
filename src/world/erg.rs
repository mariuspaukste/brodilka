//! **The Burning Sea**, the deep of the desert, beyond where the old
//! desert's roads give out: sand to every side, dune behind dune, islands of
//! bare rock standing up out of it, and under the sand the **worms**
//! (`game/worm.rs`), and the spice that comes up where they have turned.
//!
//! Three cities:
//!
//! - **Zafaran**, in the west, walled, its houses mud under pointed domes:
//!   the spice market, where all of it is weighed.
//! - **Milh**, in the east on a white pan, built of what it sells: every
//!   house is salt.
//! - **Hajar**, in the south at the foot of the red cliffs, its great halls
//!   cut into the face of them.
//!
//! And three peoples who have none, in their tents:
//!
//! - the **Azraq**, the blue-veiled, whose caravans go between the cities;
//! - the **Banu Tabl**, the People of the Drum, who know what lulls a worm;
//! - the **Banu Zujaj**, the Glass People, who live among the spires that
//!   lightning leaves in the sand, and travel only by night.
//!
//! Between them stand the **Three Kings**, pyramids older than any of the
//! cities, with a sphinx before them that nobody will own to having built.
//!
//! The way there is with a caravan from Shabwa's east gate, or by moongate.
//! Made after the rest of the world from its own stream of chance, in rows
//! nothing else used.
use super::*;
use crate::bake::P_ERG;

/// the band of rows the realm lies in, first and one past the last
pub const ERG_Y0: i32 = 1304;
pub const ERG_END: i32 = 1452;
type Rect = (i32, i32, i32, i32);
/// the cities: x, y, width, height
pub const ZAFARAN: Rect = (26, 1334, 50, 38);
pub const MILH: Rect = (174, 1320, 50, 38);
pub const HAJAR: Rect = (98, 1404, 50, 38);
/// the camps of the three peoples
pub const AZRAQ: Rect = (112, 1328, 20, 16);
pub const TABL: Rect = (40, 1412, 20, 16);
pub const ZUJAJ: Rect = (190, 1398, 20, 16);
/// each of them, in the order that `erg_place` tells them
pub const PLACES: [Rect; 6] = [ZAFARAN, MILH, HAJAR, AZRAQ, TABL, ZUJAJ];
/// the kings' tombs: x, y, and how many tiles a side
pub const PYRAMIDS: [(i32, i32, i32); 3] = [(128, 1351, 15), (147, 1366, 11), (118, 1371, 7)];
/// the wells out in the sand
const WELLS: [(i32, i32); 4] = [(98, 1364), (150, 1380), (82, 1322), (216, 1378)];

impl Map {
    /// In the Burning Sea.
    pub fn in_erg(&self, x: i32, y: i32) -> bool {
        inb(x, y) && (norse::NOR_END..ERG_END).contains(&y)
    }
    /// Which of the cities and peoples (`PLACES`) is nearest.
    pub fn erg_place(&self, x: i32, y: i32) -> usize {
        (0..PLACES.len())
            .min_by_key(|&k| {
                let (x0, y0, w, h) = PLACES[k];
                (x - x0 - w / 2).pow(2) + (y - y0 - h / 2).pow(2)
            })
            .unwrap_or(0)
    }
    /// On Milh's salt pan.
    pub fn on_salt(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = MILH;
        let d = ((x - x0 - w / 2) as f32 / 1.3).hypot((y - y0 - h / 2) as f32);
        d < 31.0 + (vnoise(x as f32 / 5.0, y as f32 / 5.0, 77) - 0.5) * 9.0
    }
    /// Sand that the worms go about in: loose, and deep, and nobody's.
    pub fn worm_sand(&self, x: i32, y: i32) -> bool {
        self.in_erg(x, y)
            && self.t[idx(x, y)] == T_SAND
            && !self.on_salt(x, y)
            && !self.in_empire_town(x, y)
    }

    /// Make the Burning Sea, and the ways to it.
    pub(super) fn erg(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x5a_4e4d);
        let first = self.buildings.len();
        let doors0 = self.doors.len();
        let mut elev = vec![0f32; N];
        self.erg_ground(&mut elev, seed, &mut rng);
        for (n, r) in PLACES.into_iter().enumerate() {
            self.level_out(&mut elev, r.0, r.1, r.2, r.3, 3);
            let ground = if n < 3 { T_DIRT } else { T_SAND };
            for y in r.1 - 3..r.1 + r.3 + 3 {
                for x in r.0 - 3..r.0 + r.2 + 3 {
                    let i = idx(x, y);
                    self.t[i] = if n < 3 && (x < r.0 || y < r.1 || x >= r.0 + r.2 || y >= r.1 + r.3)
                    {
                        T_SAND
                    } else {
                        ground
                    };
                    self.o[i] = O_NONE;
                }
            }
            self.empire_towns.push((r.0, r.1, r.0 + r.2, r.1 + r.3));
        }
        self.sand_city(ZAFARAN, WALL_BEEHIVE, &mut rng);
        self.sand_city(MILH, WALL_SALT, &mut rng);
        self.sand_city(HAJAR, WALL_REDROCK, &mut rng);
        self.camps();
        self.terrace(&elev, norse::NOR_END, ERG_END);
        for r in PLACES {
            for y in r.1 - 3..r.1 + r.3 + 3 {
                for x in r.0 - 3..r.0 + r.2 + 3 {
                    self.lv[idx(x, y)] = 0;
                    self.ramp[idx(x, y)] = false;
                }
            }
        }
        self.terrace_finish(norse::NOR_END, ERG_END);
        self.pyramids();
        self.wells();
        self.erg_strewn(&mut rng);
        self.thin_walls_from(first);
        let shut: Vec<usize> = self.doors[doors0..].to_vec();
        for &i in &shut {
            self.door[i] = 1.0;
        }
        let mid = |r: Rect| (r.0 + r.2 / 2, r.1 + r.3 / 2);
        let mut seeds = vec![mid(ZAFARAN)];
        self.join_reach_rows(&seeds, norse::NOR_END, ERG_END);
        let a = self.gate_spot((180, 372), R_DESERT);
        self.clear_ring(a);
        let b = self.gate_spot((ZAFARAN.0 + ZAFARAN.2 + 9, ZAFARAN.1 + 6), R_ERG);
        self.clear_ring(b);
        self.gates.push(a);
        self.gates.push(b);
        seeds.push(b);
        self.join_reach_rows(&seeds, norse::NOR_END, ERG_END);
        for &i in &shut {
            self.door[i] = 0.0;
        }
        for k in self.gates.len() - 2..self.gates.len() {
            let (x, y) = self.gates[k];
            self.pois.push((gate_name(self.gate_leads_to(k)), x, y));
        }
        // the caravans' masters: outside Shabwa's east gate, and Zafaran's
        let (sx, sy, sw, _) = desert::SHABWA;
        let (zx, zy) = (ZAFARAN.0 + ZAFARAN.2 + 1, ZAFARAN.1 + 15);
        for (k, near) in [(2, (sx + sw + 3, sy + 14)), (3, (zx, zy))] {
            let spot = (0..9i32)
                .flat_map(|d| (-d..=d).flat_map(move |dy| (-d..=d).map(move |dx| (dx, dy))))
                .map(|(dx, dy)| (near.0 + dx, near.1 + dy))
                .find(|&(x, y)| {
                    self.passable(x, y)
                        && self.reach[idx(x, y)]
                        && self.building_at(x, y).is_none()
                        && !self.road[idx(x, y)]
                });
            if let Some((x, y)) = spot {
                self.npcs.push((V_FOLK, x, y));
                self.spawns.push(("camel", x + 2, y + 1, 3, 3));
                self.ferry[k] = (x, y);
            }
        }
        for (n, r) in [
            ("Zafaran", ZAFARAN),
            ("Milh", MILH),
            ("Hajar", HAJAR),
            ("The Azraq", AZRAQ),
            ("People of the Drum", TABL),
            ("The Glass People", ZUJAJ),
        ] {
            let (x, y) = mid(r);
            self.pois.push((n, x, y));
        }
    }

    fn erg_ground(&mut self, elev: &mut [f32], seed: u32, rng: &mut Rng) {
        let s = seed ^ 0x0065_7267;
        let far = |x: i32, y: i32| {
            (PLACES.iter())
                .map(|r| {
                    ((x - r.0 - r.2 / 2) as f32 / r.2 as f32)
                        .hypot((y - r.1 - r.3 / 2) as f32 / r.3 as f32)
                })
                .fold(f32::MAX, f32::min)
        };
        for y in norse::NOR_END..ERG_END {
            for x in 0..W {
                let i = idx(x, y);
                self.shade[i] = (hash(x, y, s ^ 0x55) * 255.0) as u8;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.road[i] = false;
                self.ramp[i] = false;
                self.res[i] = 12;
                self.lv[i] = 0;
                if y < ERG_Y0 {
                    self.t[i] = T_VOID;
                    continue;
                }
                // islands of rock: the higher ground, stony, in ledges
                let rock = fbm(x as f32 / 13.0, y as f32 / 13.0, s ^ 0x21);
                let clear = far(x, y);
                let high = (rock - 0.57) * 2.6;
                let e = if high > 0.0 && clear > 0.85 {
                    0.47 + high.min(0.24)
                } else {
                    0.4
                };
                elev[i] = e;
                self.t[i] = if e > 0.69 {
                    T_MOUNT
                } else if e > 0.46 {
                    T_DIRT
                } else {
                    T_SAND
                };
                let r = rng.f();
                self.o[i] = match self.t[i] {
                    T_DIRT if r < 0.05 => O_BOULDER,
                    T_DIRT if r < 0.08 => O_BUSH,
                    T_DIRT if r < 0.09 => O_TREE,
                    T_SAND if r < 0.0015 => O_BONES,
                    _ => O_NONE,
                };
                if self.o[i] == O_TREE {
                    self.style[i] = 1;
                }
            }
        }
        // mountains all about it, and the red cliffs behind Hajar
        for (pts, w) in [
            (&[(0, 1305), (80, 1303), (160, 1305), (239, 1304)][..], 9.0),
            (&[(0, 1450), (80, 1451), (160, 1450), (239, 1451)][..], 7.0),
            (&[(0, 1300), (1, 1380), (0, 1451)][..], 9.0),
            (&[(239, 1300), (238, 1380), (239, 1451)][..], 9.0),
            (
                &[
                    (84, 1402),
                    (96, 1395),
                    (122, 1392),
                    (150, 1395),
                    (162, 1403),
                ][..],
                8.0,
            ),
        ] {
            self.range(elev, pts, w, s ^ 0xa1);
        }
        for i in idx(0, ERG_Y0)..idx(0, ERG_END - 1) + W as usize {
            if self.t[i] == T_GRASS {
                self.t[i] = T_DIRT;
            }
        }
    }

    /// Set down picture `k` of the land's own (or, past them, of any).
    fn e_put(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        self.o[i] = if matches!(k, 6 | 7) {
            O_PROP_SOFT
        } else {
            O_PROP
        };
        self.style[i] = PAGE_TWO | if turn { FACE_S } else { 0 };
        self.res[i] = (P_ERG + k - 256) as u8;
    }
    fn e_try(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        if self.o[i] == O_NONE
            && matches!(self.t[i], T_SAND | T_DIRT | T_COBBLE)
            && self.building_at(x, y).is_none()
            && !self.npcs.iter().any(|n| (n.1, n.2) == (x, y))
        {
            self.e_put(x, y, k, turn);
        }
    }

    /// A city of the sands: two streets crossing at a square, houses in the
    /// quarters between them, the lord's hall on the square, a market before
    /// it. Hajar's northern row is the cliff itself.
    fn sand_city(&mut self, r: Rect, style: u8, rng: &mut Rng) {
        let (x0, y0, w, h) = r;
        let cliff = style == WALL_REDROCK;
        let pave = |m: &mut Map, x0: i32, y0: i32, x1: i32, y1: i32| {
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = idx(x, y);
                    m.t[i] = T_COBBLE;
                    m.road[i] = true;
                }
            }
        };
        pave(
            self,
            x0 + 23,
            y0 + if cliff { 7 } else { 0 },
            x0 + 27,
            y0 + h,
        );
        pave(self, x0, y0 + 17, x0 + w, y0 + 20);
        pave(self, x0 + 28, y0 + 30, x0 + 47, y0 + 36);
        if style == WALL_BEEHIVE {
            // the wall, a gate at the end of each street
            let (xe, ye) = (x0 + w - 1, y0 + h - 1);
            for (a, b) in [
                ((x0, y0), (x0 + 22, y0)),
                ((x0 + 27, y0), (xe, y0)),
                ((x0, ye), (x0 + 22, ye)),
                ((x0 + 27, ye), (xe, ye)),
                ((x0, y0), (x0, y0 + 16)),
                ((x0, y0 + 20), (x0, ye)),
                ((xe, y0), (xe, y0 + 16)),
                ((xe, y0 + 20), (xe, ye)),
            ] {
                self.city_wall(a, b);
            }
            for (x, y) in [(x0, y0), (xe - 1, y0), (x0, ye - 1), (xe - 1, ye - 1)] {
                self.city_tower(x, y, 2);
            }
        }
        if cliff {
            // the rock, and the halls in the face of it
            for x in x0 - 3..x0 + w + 3 {
                let deep = 5 + (hash(x / 3, 1, 9) * 2.0) as i32;
                for y in y0 - 6..y0 + deep {
                    let i = idx(x, y);
                    self.t[i] = T_MOUNT;
                    self.o[i] = O_NONE;
                }
            }
            for x in [6, 15, 34, 43] {
                for dx in -1..=1 {
                    for y in y0 + 5..y0 + 8 {
                        self.t[idx(x0 + x + dx, y)] = T_DIRT;
                    }
                }
                self.e_put(x0 + x, y0 + 6, 16, true);
            }
            self.e_put(x0 + 21, y0 + 8, 17, false);
            self.e_put(x0 + 28, y0 + 8, 17, false);
        }
        // the lord's hall, on the square
        self.keep_styled(x0 + 31, y0 + 21, V_RAJA, style);
        let mut trades = vec![V_PROV, V_SMITH, V_HEALER, V_BARKEEP, V_MAGE, V_BANKER].into_iter();
        for (dx, dy) in [
            (28, 10),
            (14, 10),
            (14, 21),
            (38, 10),
            (5, 10),
            (5, 21),
            (28, 2),
            (14, 2),
            (14, 29),
            (5, 2),
            (5, 29),
            (38, 2),
        ] {
            if cliff && dy == 2 {
                continue;
            }
            let (x, y) = (x0 + dx, y0 + dy);
            match trades.next() {
                Some(v) => self.emp_shop(x, y, style, v),
                None => self.emp_home(x, y, style, 0),
            }
        }
        // the market: stalls, and whatever the city lives by
        for (n, dx) in [29, 33, 38, 42].into_iter().enumerate() {
            let k = match (style, n % 2) {
                (WALL_BEEHIVE, 0) => 8,
                (WALL_SALT, 0) => 14,
                (_, 0) => 19,
                _ => 21,
            };
            self.e_put(x0 + dx, y0 + 31, k, false);
            self.e_put(
                x0 + dx + 1,
                y0 + 34,
                if n % 2 == 0 { 21 } else { k.max(8) },
                false,
            );
        }
        let own: &[(i32, i32, usize, bool)] = match style {
            WALL_BEEHIVE => &[
                (22, 9, 22, false),
                (22, 15, 8, false),
                (27, 21, 22, false),
                (27, 27, 20, false),
                (13, 26, 20, false),
                (27, 16, 8, false),
                (45, 29, 18, false),
                (13, 15, 19, false),
            ],
            WALL_SALT => &[
                (22, 9, 14, false),
                (22, 15, 15, false),
                (27, 21, 14, false),
                (27, 27, 15, false),
                (13, 26, 14, false),
                (27, 16, 15, false),
                (45, 29, 15, false),
                (13, 15, 14, false),
                (2, 5, 15, false),
                (48, 8, 15, false),
                (2, 34, 14, false),
                (48, 36, 15, false),
            ],
            _ => &[
                (22, 13, 17, false),
                (27, 21, 19, false),
                (27, 27, 17, false),
                (13, 26, 19, false),
                (45, 29, 17, false),
                (13, 15, 20, false),
            ],
        };
        for &(dx, dy, k, turn) in own {
            self.e_try(x0 + dx, y0 + dy, k, turn);
        }
        // lamps along the streets, date palms wherever there is room
        for dx in [3, 12, 21, 28, 37, 47] {
            self.emp_put(x0 + dx, y0 + 16, O_LAMP, 0);
        }
        for (dx, dy) in [
            (24, 8),
            (2, 18),
            (25, 32),
            (46, 18),
            (24, 18),
            (35, 18),
            (12, 18),
            (32, 33),
            (40, 33),
            (25, 26),
            (36, 32),
            (30, 18),
        ] {
            self.npcs.push((V_FOLK, x0 + dx, y0 + dy));
        }
        for (dx, dy) in [(1, 17), (w - 2, 19), (36, 29), (39, 29), (24, h - 2)] {
            self.npcs.push((V_GUARD, x0 + dx, y0 + dy));
        }
        for _ in 0..40 {
            let (x, y) = (x0 + rng.range(2, w - 2), y0 + rng.range(9, h - 2));
            let room = (-1..=1).all(|dy| {
                (-1..=1).all(|dx| {
                    let i = idx(x + dx, y + dy);
                    self.t[i] == T_DIRT && self.o[i] == O_NONE
                })
            });
            if room && !self.npcs.iter().any(|n| (n.1, n.2) == (x, y)) {
                let i = idx(x, y);
                self.o[i] = O_TREE;
                self.style[i] = desert::PALM;
            }
        }
    }

    /// The three peoples' camps: tents in a ring, open to the middle.
    fn camps(&mut self) {
        for (n, (x0, y0, w, h)) in [AZRAQ, TABL, ZUJAJ].into_iter().enumerate() {
            let (cx, cy) = (x0 + w / 2, y0 + h / 2);
            let tent = if n == 0 { 10 } else { 9 };
            for (dx, dy, turn) in [
                (-7, -3, false),
                (-7, 3, false),
                (-2, -6, true),
                (4, -6, true),
                (7, -2, true),
                (6, 5, true),
            ] {
                let (x, y) = (cx + dx, cy + dy);
                self.e_put(x, y, tent, turn);
                let far = if turn { (1, 0) } else { (0, 1) };
                for s in [-1, 1] {
                    let i = idx(x + far.0 * s, y + far.1 * s);
                    self.o[i] = O_PART;
                    self.style[i] = 0;
                }
            }
            // a fire in the middle, and what they are known by
            let i = idx(cx, cy);
            self.o[i] = O_PROP;
            self.style[i] = PAGE_TWO;
            self.res[i] = (crate::bake::P_NORSE + 11 - 256) as u8;
            let own: &[(i32, i32, usize)] = match n {
                0 => &[(-4, 6, 20), (3, 6, 19), (-4, -3, 8), (9, 2, 21)],
                1 => &[
                    (-3, 0, 13),
                    (-1, 3, 13),
                    (3, 1, 13),
                    (2, -3, 13),
                    (-4, 6, 18),
                    (9, 2, 18),
                ],
                _ => &[
                    (-4, 6, 12),
                    (3, 7, 11),
                    (-5, -7, 12),
                    (9, 2, 12),
                    (-9, 0, 11),
                    (0, 6, 11),
                    (9, -6, 12),
                    (-3, 0, 22),
                ],
            };
            for &(dx, dy, k) in own {
                self.e_try(cx + dx, cy + dy, k, false);
            }
            for (v, dx, dy) in [
                (V_RAJA, 0, -2),
                (V_PROV, 3, 3),
                (V_FOLK, -2, 1),
                (V_FOLK, 1, 2),
                (V_FOLK, -4, 1),
                (V_FOLK, 5, 1),
                (V_FOLK, 2, 5),
                (V_GUARD, -8, 7),
                (V_GUARD, 8, -7),
            ] {
                self.npcs.push((v, cx + dx, cy + dy));
            }
            if n < 2 {
                self.spawns.push(("camel", cx, cy + 9, 4, 4));
            }
        }
    }

    /// The Three Kings: solid, on flat sand, an avenue of obelisks up to the
    /// greatest, and the sphinx beside it.
    fn pyramids(&mut self) {
        for (x0, y0, n) in PYRAMIDS {
            for y in y0 - 3..y0 + n + 4 {
                for x in x0 - 3..x0 + n + 4 {
                    let i = idx(x, y);
                    self.t[i] = T_SAND;
                    self.lv[i] = 0;
                    self.ramp[i] = false;
                    self.o[i] = O_NONE;
                }
            }
        }
        for (x0, y0, n) in PYRAMIDS {
            for y in y0..y0 + n {
                for x in x0..x0 + n {
                    self.o[idx(x, y)] = O_PART;
                }
            }
        }
        let (x0, y0, n) = PYRAMIDS[0];
        for j in 0..2 {
            for s in [-3, 2] {
                self.e_put(x0 + n / 2 + s, y0 + n + 1 + j * 2, 24, false);
            }
        }
        self.e_put(x0 - 3, y0 + n + 2, 23, true);
        for (dx, dy) in [(0, -1), (0, 1)] {
            self.o[idx(x0 - 3 + dx, y0 + n + 2 + dy)] = O_PART;
        }
        self.pois.push(("The Three Kings", x0 + n / 2, y0 + n + 3));
        self.spawns.push(("skeleton", x0 + n + 4, y0 + n + 3, 9, 4));
    }

    /// Water, where there is any: a pool, grass to its edge, palms.
    fn wells(&mut self) {
        for (n, (cx, cy)) in WELLS.into_iter().enumerate() {
            for y in cy - 6..=cy + 6 {
                for x in cx - 8..=cx + 8 {
                    let i = idx(x, y);
                    let d = ((x - cx) as f32 / 1.4).hypot((y - cy) as f32)
                        + (vnoise(x as f32 / 2.5, y as f32 / 2.5, 5) - 0.5) * 1.6;
                    if d > 5.0 || self.in_empire_town(x, y) {
                        continue;
                    }
                    self.lv[i] = 0;
                    self.ramp[i] = false;
                    self.o[i] = O_NONE;
                    self.t[i] = if d < 1.8 {
                        T_WATER
                    } else if d < 4.0 {
                        T_GRASS
                    } else {
                        T_SAND
                    };
                    if (1.9..4.0).contains(&d) && hash(x, y, 31) < 0.3 {
                        self.o[i] = O_TREE;
                        self.style[i] = desert::PALM;
                        self.res[i] = 12;
                    }
                }
            }
            self.pois.push((
                [
                    "Well of the Moon",
                    "Bitter Well",
                    "Well of the Three",
                    "Last Well",
                ][n],
                cx,
                cy + 3,
            ));
        }
    }

    /// What lies about in the sand, and who.
    fn erg_strewn(&mut self, rng: &mut Rng) {
        // glass near the Glass People, and a little everywhere; a worm's
        // tooth here and there, set up by whoever found it
        for n in 0..90 {
            let (x, y) = if n < 40 {
                let (x0, y0, w, h) = ZUJAJ;
                (
                    x0 + w / 2 + rng.range(-24, 24),
                    y0 + h / 2 + rng.range(-18, 18),
                )
            } else {
                (rng.range(8, W - 8), rng.range(ERG_Y0 + 10, ERG_END - 10))
            };
            if !inb(x, y)
                || self.in_empire_town(x, y)
                || !matches!(self.t[idx(x, y)], T_SAND | T_DIRT)
            {
                continue;
            }
            let k = match n {
                0..=39 => 11 + (n % 3 == 0) as usize,
                40..=55 => 18,
                _ => 11,
            };
            self.e_try(x, y, k, n % 2 == 0);
        }
        self.spawns.extend([
            ("scorpion", 96, 1384, 12, 3),
            ("scorpion", 160, 1360, 12, 3),
            ("scorpion", 70, 1390, 10, 3),
            ("jackal", 140, 1356, 14, 4),
            ("jackal", 210, 1384, 12, 3),
            ("bandit", 88, 1346, 8, 3),
            ("bandit", 164, 1414, 8, 3),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_burning_sea_has_its_cities_and_its_peoples_all_to_be_walked_to() {
        for seed in [1, 42, 1997, 7, 640] {
            let mut m = generate(seed);
            let n = m.gates.len() - 2;
            let (a, b) = (m.gates[n - 2], m.gates[n - 1]);
            assert_eq!((m.realm(a.0, a.1), m.realm(b.0, b.1)), (R_DESERT, R_ERG));
            for d in m.doors.clone() {
                m.door[d] = 1.0;
            }
            for (k, r) in [(2, R_DESERT), (3, R_ERG)] {
                let (x, y) = m.ferry[k];
                assert!(
                    m.realm(x, y) == r && m.reach[idx(x, y)],
                    "seed {seed}: caravan {k}"
                );
            }
            for (v, x, y) in m.npcs.clone() {
                let home = (m.building_at(x, y)).is_some_and(|b| m.buildings[b].vendor == V_FOLK);
                if m.realm(x, y) == R_ERG && !home {
                    assert!(
                        m.passable(x, y) && m.reach[idx(x, y)],
                        "seed {seed}: {v} at {x},{y}"
                    );
                    assert!(m.guarded(x, y), "seed {seed}: {v} at {x},{y}");
                }
            }
            for (k, r) in PLACES.into_iter().enumerate() {
                assert_eq!(m.erg_place(r.0 + r.2 / 2, r.1 + r.3 / 2), k);
            }
            // sand enough for a worm, and rock to get away from it on
            let (mut sand, mut rock) = (0, 0);
            for y in ERG_Y0..ERG_END {
                for x in 0..W {
                    let open = m.passable(x, y) && m.reach[idx(x, y)];
                    sand += (open && m.worm_sand(x, y)) as i32;
                    rock += (open && m.tile(x, y) == T_DIRT && !m.guarded(x, y)) as i32;
                }
            }
            assert!(
                sand > 9000 && rock > 1500,
                "seed {seed}: {sand} of sand, {rock} of rock"
            );
        }
    }
}
