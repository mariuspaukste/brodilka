//! Dolgrim, the forgotten dwarf city under the mountains: a realm of its own
//! in the band of the map below the Void, never lit by sun or moon.
//!
//! The Dimgate, an old dwarf door in a mountain's face in the North, opens on
//! a stair down into it (`game/dolgrim.rs`). From the stair's foot it runs
//! east:
//!
//! - **The Old Delvings**: winding mine galleries and their side chambers,
//!   the rock veined with iron, silver and gold, ore carts left standing;
//!   orcs and a troll hold them now.
//! - **The Pillared Hall**: the city's great hall, a forest of carved
//!   pillars (some fallen), where the orcs keep their fires.
//! - **The Deep Street**: the old houses either side of it broken open, a
//!   forge yard whose forges still take a fire, and the Hall of Kings at
//!   its head, the last king's tomb and his strongbox in it, the bones of
//!   the last stand all about.
//! - **The Chasm**, crossed by a single narrow bridge of stone.
//! - **The Pit of Flame** beyond it, the rock split by fissures of molten
//!   stone and veined with mythril: where the dwarves delved too deep, and
//!   woke the Bane of Dolgrim.
//!
//! It is made after the rest of the world from its own stream of chance, in
//! rows the land never used, so a seed's world is otherwise unchanged.
use super::*;

/// the rows it is hewn in, first and one past the last
pub const DEEP_Y0: i32 = 524;
pub const DEEP_Y1: i32 = 598;
/// the row the way east runs along
const MID: i32 = 561;
/// the Chasm: the columns and rows of the abyss between the city and the Pit
const CHASM: (i32, i32, i32, i32) = (177, 541, 194, 582);

impl Map {
    /// In Dolgrim.
    pub fn in_deep(&self, x: i32, y: i32) -> bool {
        inb(x, y) && y >= DEEP_Y0 - 2
    }

    /// Under the ground: in the Undercroft or in Dolgrim, where no sun or
    /// moon shines and the walls are the faces of the rock.
    pub fn below(&self, x: i32, y: i32) -> bool {
        self.in_under(x, y) || self.in_deep(x, y)
    }

    /// Every strongbox under the ground: the Undercroft's, then Dolgrim's
    /// (the save keeps which are empty by their place in this list).
    pub fn strongboxes(&self) -> Vec<(i32, i32)> {
        self.under_chests
            .iter()
            .chain(self.deep_chests.iter())
            .copied()
            .collect()
    }

    /// In the abyss of the Chasm (or over it, on the bridge).
    pub fn in_chasm(&self, x: i32, y: i32) -> bool {
        let (x0, y0, x1, y1) = CHASM;
        (x0..=x1).contains(&x) && (y0..=y1).contains(&y)
    }

    /// In the Pit of Flame, the Bane's lair.
    pub fn in_pit(&self, x: i32, y: i32) -> bool {
        self.in_deep(x, y) && x > CHASM.2
    }

    fn deep_floor(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0.max(DEEP_Y0)..y1.min(DEEP_Y1) {
            for x in x0.max(2)..x1.min(W - 2) {
                let i = idx(x, y);
                self.t[i] = T_CAVE;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.lv[i] = 0;
                self.ramp[i] = false;
            }
        }
    }

    /// a round-ish chamber of floor about (cx, cy)
    fn deep_blob(&mut self, rng: &mut Rng, cx: i32, cy: i32, rx: i32, ry: i32) {
        for y in cy - ry..=cy + ry {
            for x in cx - rx..=cx + rx {
                let (dx, dy) = ((x - cx) as f32 / rx as f32, (y - cy) as f32 / ry as f32);
                let wob = 0.85 + rng.f() * 0.3;
                if dx * dx + dy * dy <= wob {
                    self.deep_floor(x, y, x + 1, y + 1);
                }
            }
        }
    }

    /// a run of dwarf-cut granite wall from a to b (inclusive)
    fn deep_wall(&mut self, a: (i32, i32), b: (i32, i32)) {
        for y in a.1.min(b.1)..=a.1.max(b.1) {
            for x in a.0.min(b.0)..=a.0.max(b.0) {
                if inb(x, y) {
                    let i = idx(x, y);
                    self.t[i] = T_FLOOR;
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_DWARF;
                }
            }
        }
    }

    fn put(&mut self, x: i32, y: i32, o: u8, style: u8) {
        if inb(x, y) && self.t[idx(x, y)] == T_CAVE && self.o[idx(x, y)] == O_NONE {
            let i = idx(x, y);
            self.o[i] = o;
            self.style[i] = style;
        }
    }

    /// Hew Dolgrim and set the Dimgate in the mountains above.
    pub(super) fn dolgrim(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0xd01_6e1f);
        let mut halls = vec![];
        // ---- the stair hall
        self.deep_floor(8, MID - 7, 22, MID + 8);
        let stair = (10, MID - 5);
        self.o[idx(stair.0, stair.1)] = O_DEEPDOOR;
        for (x, y) in [(19, MID - 4), (19, MID + 5)] {
            self.put(x, y, O_STATUE, 1);
        }
        self.put(12, MID + 5, O_BONES, 0);
        self.put(15, MID + 6, O_SKULLS, 0);
        // ---- the Old Delvings: a winding gallery east, with chambers off it
        let mut y = MID;
        let mut chambers = vec![];
        for x in 21..78 {
            self.deep_floor(x, y - 1, x + 1, y + 2);
            if x % 3 == 0 && x < 72 {
                y = (y + rng.range(-1, 1)).clamp(MID - 4, MID + 4);
            }
            if x > 26 && x < 70 && x % 11 == 4 {
                // a side gallery up or down to a chamber
                let up = (x / 11) % 2 == 0;
                let len = rng.range(7, 13);
                let (y0, y1) = if up { (y - len, y) } else { (y, y + len) };
                let gx = x + rng.range(-1, 1);
                self.deep_floor(gx, y0, gx + 2, y1 + 1);
                let cy = if up { y0 - 2 } else { y1 + 2 };
                chambers.push((gx, cy));
            }
        }
        // the gallery comes back to the middle row before the city's gate
        let (lo, hi) = (y.min(MID), y.max(MID));
        self.deep_floor(76, lo - 1, 79, hi + 2);
        for &(cx, cy) in &chambers {
            let (rx, ry) = (rng.range(3, 5), rng.range(2, 4));
            self.deep_blob(&mut rng, cx, cy, rx, ry);
        }
        // a cart or two left in the galleries, and the bones of miners
        for (k, &(cx, cy)) in chambers.iter().enumerate() {
            if k % 2 == 0 {
                let clear =
                    |m: &Map, x: i32, y: i32| m.t[idx(x, y)] == T_CAVE && m.o[idx(x, y)] == O_NONE;
                if clear(self, cx, cy) && clear(self, cx, cy - 1) {
                    self.place(cx, cy, O_CART, false);
                }
            } else {
                self.put(cx + 1, cy, O_BONES, 0);
                self.put(cx - 1, cy + 1, O_SACKS, 0);
            }
        }
        // ---- the city: the gate into the Pillared Hall
        let (hx0, hy0, hx1, hy1) = (80, MID - 17, 123, MID + 18);
        self.deep_floor(79, MID - 2, 81, MID + 3);
        self.deep_floor(hx0, hy0, hx1, hy1);
        halls.push((hx0, hy0, hx1, hy1));
        for (x, y) in [(81, MID - 3), (81, MID + 3)] {
            self.put(x, y, O_STATUE, 1);
        }
        // the pillars, in rows either side of the aisle; some fallen
        for py in [MID - 14, MID - 9, MID - 4, MID + 5, MID + 10, MID + 15] {
            for px in (84..hx1 - 2).step_by(5) {
                let broken = rng.chance(0.22);
                self.put(px, py, O_PILLAR, broken as u8);
                if broken {
                    let (dx, dy) = (
                        rng.range(-1, 1),
                        rng.range(1, 2) * if py < MID { 1 } else { -1 },
                    );
                    self.put(px + dx.max(1), py + dy, O_BOULDER, 0);
                }
            }
        }
        // grey light falling from the windows cut high in the roof
        for &(lx, ly) in &[
            (89, MID),
            (104, MID - 2),
            (116, MID + 1),
            (96, MID - 11),
            (110, MID + 11),
        ] {
            self.put(lx, ly, O_SHAFT, 0);
        }
        // the orcs' fires and leavings
        for &(fx, fy) in &[(93, MID + 8), (108, MID - 7), (100, MID - 12)] {
            self.put(fx, fy, O_FIRE, 0);
            self.put(fx + 1, fy + 1, O_BONES, 0);
            self.put(fx - 1, fy, O_SACKS, 0);
            self.put(fx + 2, fy - 1, O_SKULLS, 0);
        }
        // ---- the Deep Street, east from the hall, houses either side
        let (sx0, sx1) = (hx1, 171);
        self.deep_floor(sx0, MID - 3, sx1, MID + 4);
        let mut x = sx0 + 2;
        let mut north = vec![];
        while x + 8 < sx1 {
            north.push(x);
            x += 10;
        }
        for (k, &hx) in north.iter().enumerate() {
            for (side, y0, y1) in [(-1, MID - 12, MID - 4), (1, MID + 4, MID + 12)] {
                // (the Hall of Kings stands where the last house north would)
                if side < 0 && hx + 9 > 155 {
                    continue;
                }
                // a forge yard in place of one house: open to the street
                if side < 0 && k == 1 {
                    self.deep_floor(hx, y0, hx + 9, y1 + 1);
                    self.put(hx + 2, y0 + 2, O_FORGE, 0);
                    self.put(hx + 5, y0 + 2, O_FORGE, 0);
                    self.put(hx + 3, y0 + 5, O_ANVIL, 0);
                    self.put(hx + 6, y0 + 5, O_ANVIL, 0);
                    self.put(hx + 7, y0 + 1, O_BARREL, 0);
                    continue;
                }
                self.deep_floor(hx, y0, hx + 9, y1 + 1);
                // its walls, and a doorway on the street
                let (wy0, wy1) = (y0, y1);
                let door = hx + 4;
                for wx in hx..=hx + 8 {
                    for wy in [wy0, wy1] {
                        let street = if side < 0 { wy == wy1 } else { wy == wy0 };
                        if street && (wx == door || wx == door + 1) {
                            continue;
                        }
                        self.deep_wall((wx, wy), (wx, wy));
                    }
                }
                self.deep_wall((hx, wy0), (hx, wy1));
                self.deep_wall((hx + 8, wy0), (hx + 8, wy1));
                // broken open: a gap here and there, the stones lying about
                for _ in 0..2 {
                    let (bx, by) = if rng.chance(0.5) {
                        (
                            hx + rng.range(1, 7),
                            if rng.chance(0.5) { wy0 } else { wy1 },
                        )
                    } else {
                        (
                            if rng.chance(0.5) { hx } else { hx + 8 },
                            rng.range(wy0 + 1, wy1 - 1),
                        )
                    };
                    let i = idx(bx, by);
                    self.t[i] = T_CAVE;
                    self.o[i] = O_BOULDER;
                    self.style[i] = 0;
                }
                // what was left inside
                let (ix, iy) = (hx + 2, (wy0 + wy1) / 2);
                let things = [O_TABLE, O_BARREL, O_SHELF, O_BONES, O_CRATE, O_SKULLS];
                for j in 0..3 {
                    let o = *rng.pick(&things);
                    self.put(ix + j * 2, iy + rng.range(-1, 1), o, 0);
                }
            }
        }
        // ---- the Hall of Kings at the street's head, and its tomb
        let (kx0, ky0, kx1, ky1) = (155, MID - 26, 171, MID - 3);
        self.deep_floor(kx0, ky0, kx1, ky1);
        halls.push((kx0, ky0, kx1, ky1));
        let kc = (kx0 + kx1) / 2;
        self.put(kc, ky0 + 2, O_THRONE, 0);
        for k in 0..4 {
            let yy = ky0 + 5 + k * 4;
            self.put(kx0 + 2, yy, O_PILLAR, (k == 2) as u8);
            self.put(kx1 - 3, yy, O_PILLAR, 0);
            self.put(kx0 + 4, yy + 1, O_STATUE, 1);
            self.put(kx1 - 5, yy + 1, O_STATUE, 1);
        }
        self.put(kc, ky0 + 9, O_SHAFT, 0);
        self.put(kc - 1, ky0 + 17, O_SHAFT, 0);
        self.put(14, MID + 1, O_SHAFT, 0);
        let tomb = (kc + 2, ky0 + 3);
        self.deep_chests.push(tomb);
        for _ in 0..8 {
            let (bx, by) = (rng.range(kx0 + 2, kx1 - 3), rng.range(ky0 + 6, ky1 - 2));
            let o = if rng.chance(0.5) { O_BONES } else { O_SKULLS };
            self.put(bx, by, o, 0);
        }
        // ---- the ledge over the Chasm, the bridge, and the Pit of Flame
        self.deep_floor(sx1, CHASM.1 + 4, CHASM.0, CHASM.3 - 3);
        for bx in CHASM.0..=CHASM.2 {
            let i = idx(bx, MID);
            self.t[i] = T_COBBLE;
            self.o[i] = O_NONE;
            self.lv[i] = 0;
        }
        let (pcx, pcy) = (214, MID);
        for _ in 0..6 {
            let (cx, cy) = (pcx + rng.range(-12, 12), pcy + rng.range(-12, 12));
            let (rx, ry) = (rng.range(6, 9), rng.range(5, 8));
            self.deep_blob(&mut rng, cx, cy, rx, ry);
        }
        self.deep_blob(&mut rng, pcx, pcy, 14, 12);
        // nothing of the Pit reaches into the Chasm
        for y in CHASM.1..=CHASM.3 {
            for x in CHASM.0..=CHASM.2 {
                let i = idx(x, y);
                self.t[i] = if y == MID { T_COBBLE } else { T_VOID };
                self.o[i] = O_NONE;
                self.lv[i] = 0;
            }
        }
        self.deep_floor(CHASM.2 + 1, MID - 2, pcx, MID + 3);
        // the fissures: streaks of molten rock across the floor
        for k in 0..9 {
            let a = k as f32 * 0.7 + rng.f();
            let (mut fx, mut fy) = (
                pcx as f32 + a.cos() * rng.range(4, 12) as f32,
                pcy as f32 + a.sin() * rng.range(4, 10) as f32,
            );
            let d = rng.f() * std::f32::consts::TAU;
            for _ in 0..rng.range(2, 5) {
                let (x, y) = (fx.round() as i32, fy.round() as i32);
                if (y - MID).abs() > 2 || x > pcx + 3 {
                    self.put(x, y, O_FISSURE, rng.range(0, 3) as u8);
                }
                fx += d.cos();
                fy += d.sin();
            }
        }
        // the hoard the dwarves died for, at the Pit's far side
        let hoard = (pcx + 9, pcy - 3);
        if self.t[idx(hoard.0, hoard.1)] == T_CAVE {
            self.o[idx(hoard.0, hoard.1)] = O_NONE;
            self.deep_chests.push(hoard);
        }
        // ---- the rock round it all, veined with ore where it faces the
        // galleries and the Pit
        self.deep_rock(&mut rng);
        // the bounds of the city proper, for its music and its name
        self.dolgrim = (hx0, ky0, CHASM.0, hy1);
        // ---- who holds it now
        let mut sp = |m: &'static str, x: i32, y: i32, r: i32, n: usize| {
            self.spawns.push((m, x, y, r, n));
        };
        sp("orc", 30, MID, 5, 2);
        sp("orc", 48, MID, 6, 3);
        sp("orcarcher", 62, MID, 6, 2);
        if let Some(&(cx, cy)) = chambers.get(2) {
            sp("troll", cx, cy, 3, 1);
        }
        sp("orc", 95, MID + 6, 9, 4);
        sp("orcarcher", 106, MID - 8, 8, 3);
        sp("orclord", 100, MID, 5, 1);
        sp("orc", 140, MID, 10, 3);
        sp("skeleton", 150, MID + 8, 6, 2);
        sp("orc", kc, ky0 + 12, 5, 3);
        sp("orclord", kc, ky0 + 5, 3, 1);
        sp("deepbane", pcx, pcy, 4, 1);
        self.pois
            .push(("Dolgrim: the stair", stair.0 + 2, stair.1 + 1));
        self.pois.push(("The Pillared Hall", (hx0 + hx1) / 2, MID));
        self.pois.push(("The Hall of Kings", kc, ky0 + 6));
        self.pois.push(("The Pit of Flame", pcx, pcy));
        // ---- the Dimgate, up in the western range
        let gate = self.dimgate_spot();
        self.o[idx(gate.0, gate.1)] = O_DEEPDOOR;
        self.deep_door = (gate, stair);
        self.pois.push(("The Dimgate", gate.0, gate.1));
        // every floor reached from the stair
        for i in VOID_N..N {
            let (x, y) = ((i % W as usize) as i32, (i / W as usize) as i32);
            if matches!(self.t[i], T_CAVE | T_COBBLE) {
                self.reach[i] = self.passable(x, y) || self.o[i] == O_DEEPDOOR;
            }
        }
    }

    /// Granite round every floor; where the rock faces the galleries or the
    /// Pit, now and then a vein of ore in it.
    fn deep_rock(&mut self, rng: &mut Rng) {
        let near_floor = |m: &Map, x: i32, y: i32, diag: bool| {
            let n4 = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            let n8 = [(1, 1), (-1, -1), (1, -1), (-1, 1)];
            n4.iter()
                .chain(n8.iter().filter(|_| diag))
                .any(|&(dx, dy)| {
                    inb(x + dx, y + dy)
                        && matches!(m.t[idx(x + dx, y + dy)], T_CAVE | T_COBBLE)
                        && m.o[idx(x + dx, y + dy)] != O_WALL
                })
        };
        // first the veins, in the rock face itself
        let mut veins = vec![];
        for y in DEEP_Y0..DEEP_Y1 {
            for x in 2..W - 2 {
                let i = idx(x, y);
                if self.t[i] != T_VOID || self.in_chasm(x, y) || !near_floor(self, x, y, false) {
                    continue;
                }
                let pit = x > CHASM.2;
                let mine = x < 80;
                let p = if pit {
                    0.2
                } else if mine {
                    0.17
                } else {
                    0.0
                };
                if !rng.chance(p) {
                    continue;
                }
                let r = rng.f();
                let kind = if pit {
                    if r < 0.6 {
                        VEIN_MYTHRIL
                    } else {
                        VEIN_GOLD
                    }
                } else if x < 40 {
                    if r < 0.8 {
                        VEIN_IRON
                    } else {
                        VEIN_SILVER
                    }
                } else if r < 0.45 {
                    VEIN_IRON
                } else if r < 0.8 {
                    VEIN_SILVER
                } else {
                    VEIN_GOLD
                };
                veins.push((i, kind));
            }
        }
        for (i, kind) in veins {
            self.t[i] = T_CAVE;
            self.o[i] = O_VEIN;
            self.style[i] = kind;
            self.res[i] = 12;
        }
        // then the granite round it all (the Chasm stays open)
        for y in DEEP_Y0 - 1..=DEEP_Y1 {
            for x in 1..W - 1 {
                let i = idx(x, y);
                if self.t[i] != T_VOID || self.in_chasm(x, y) {
                    continue;
                }
                if near_floor(self, x, y, true) {
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_DWARF;
                }
            }
        }
    }

    /// Where the Dimgate stands: on open ground at the foot of the western
    /// range's southern face, the rock behind it.
    fn dimgate_spot(&self) -> (i32, i32) {
        let want = (28, 58);
        let ok = |x: i32, y: i32| {
            inb(x, y)
                && self.realm(x, y) == R_NORTH
                && self.t[idx(x, y)] != T_MOUNT
                && self.o[idx(x, y)] == O_NONE
                && self.passable(x, y)
                && self.reach[idx(x, y)]
                && self.tile(x - 1, y) == T_MOUNT
                && self.tile(x, y - 1) == T_MOUNT
                && self.passable(x + 1, y + 1)
                && self.passable(x + 1, y)
                && self.passable(x, y + 1)
        };
        (0..NORTH_H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .filter(|&(x, y)| ok(x, y))
            .min_by_key(|&(x, y)| (x - want.0).pow(2) + (y - want.1).pow(2))
            .unwrap_or(want)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dolgrim_is_hewn_and_walkable_from_its_stair_to_the_pit() {
        let mut m = generate(1997);
        let (gate, stair) = m.deep_door;
        assert_eq!(m.obj(gate.0, gate.1), O_DEEPDOOR);
        assert_eq!(m.realm(gate.0, gate.1), R_NORTH);
        assert_eq!(m.obj(stair.0, stair.1), O_DEEPDOOR);
        assert_eq!(m.realm(stair.0, stair.1), R_DEEP);
        assert!((gate.0 - 28).abs() < 40, "in the western range: {gate:?}");
        let w = Walker {
            fl: 0,
            doors: true,
            stairs: false,
            climb: false,
            sail: false,
        };
        // over the bridge to the Pit, and to the last king's tomb
        let pit = (205, MID);
        assert!(m.passable(pit.0, pit.1));
        assert!(m
            .find_path_as(stair.0 + 1, stair.1 + 1, pit.0, pit.1, 0, w)
            .is_some());
        let tomb = m.deep_chests[0];
        assert!(m
            .find_path_as(stair.0 + 1, stair.1 + 1, tomb.0, tomb.1 + 1, 0, w)
            .is_some());
        // veins of every metal, mythril only in the Pit
        for k in [VEIN_IRON, VEIN_SILVER, VEIN_GOLD, VEIN_MYTHRIL] {
            assert!(
                (VOID_N..N).any(|i| m.o[i] == O_VEIN && m.style[i] == k),
                "a vein of {k}"
            );
        }
        assert!((VOID_N..N)
            .filter(|&i| m.o[i] == O_VEIN && m.style[i] == VEIN_MYTHRIL)
            .all(|i| m.in_pit((i % W as usize) as i32, (i / W as usize) as i32)));
        assert!(m
            .spawns
            .iter()
            .any(|s| s.0 == "deepbane" && m.in_pit(s.1, s.2)));
        // the Void stops short of it, and the Chasm is open below the bridge
        assert!(!m.in_void(100, DEEP_Y0));
        assert!(!m.passable(185, MID + 3));
        assert!(m.passable(185, MID));
    }
}
