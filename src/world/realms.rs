//! The realms: the North, the tropics, the desert and the Ethereal Void are
//! worlds of their own, and nothing joins them but the moongates.
//!
//! The land is still one map, but along the lines where the tropics and the
//! desert begin it falls away into nothing: a seam of the Void two tiles
//! wide that nothing walks over and no eye sees across (the renderer, the
//! radar and the big map show only the realm the player stands in). The
//! old roads over the southern passes run out at the seam.
//!
//! The moongates come in pairs (`Map::gates`), each pair a way between two
//! realms:
//!
//! - the North and the Void: the ring of standing stones east of the town,
//!   which opens only at night (`world/void.rs`);
//! - the North and the tropics: below the eastern pass over the southern
//!   range, where the road went down to Kanakpur;
//! - the North and the desert: below the western pass;
//! - the tropics and the desert, on the incense road from Suryagarh's sea
//!   gate to Shabwa;
//! - the Void and the tropics, and the Void and the desert: two gates on the
//!   Isle of the Gate, beside the one home to the North, so the Void is a
//!   crossroads from which every realm can be reached; their pairs on the
//!   land stand between Suryagarh and Kanakpur, and out on the open sands
//!   east of the oasis.
//!
//! Every realm has a gate home to the North, and one into the Void; the
//! gates on the land that lead into the Void open only at night.

use super::*;

/// the realms, as `Map::realm` tells them
pub const R_NORTH: u8 = 0;
pub const R_TROPICS: u8 = 1;
pub const R_DESERT: u8 = 2;
pub const R_VOID: u8 = 3;
/// the dark under Gloamhold (`world/under.rs`)
pub const R_UNDER: u8 = 4;
/// forgotten Dolgrim, deep under the mountains (`world/dolgrim.rs`)
pub const R_DEEP: u8 = 5;
/// the Roman Empire, in the west of the band beyond Dolgrim
/// (`world/empires.rs`), and the Chinese in the last (`world/china.rs`)
pub const R_ROME: u8 = 6;
pub const R_CHINA: u8 = 7;
/// Velaquara, the city of a thousand canals, over the southern sea
/// (`world/vela.rs`)
pub const R_VELA: u8 = 8;
/// Hrimland, north of the North (`world/norse.rs`)
pub const R_NORSE: u8 = 9;
/// the Burning Sea, the deep of the desert (`world/erg.rs`)
pub const R_ERG: u8 = 10;
/// Nyanza, the land of the great lake (`world/nyanza.rs`)
pub const R_NYANZA: u8 = 11;
/// the inside of the greatest pyramid (`world/tomb.rs`)
pub const R_TOMB: u8 = 12;
/// the Bonemarch, where the giants lay down (`world/march.rs`)
pub const R_MARCH: u8 = 13;
/// the Sundered Sea (`world/isles.rs`): no gate opens on it
pub const R_ISLES: u8 = 14;

/// what each realm is called in the journal and on the map
pub const REALM_NAMES: [&str; 15] = [
    "the North",
    "the Tropics",
    "the Desert",
    "the Ethereal Void",
    "the Undercroft",
    "Dolgrim",
    "the Roman Empire",
    "the Chinese Empire",
    "Velaquara",
    "Hrimland",
    "the Burning Sea",
    "Nyanza",
    "the King's House",
    "the Bonemarch",
    "the Sundered Sea",
];

/// A moongate's name, after the realm it leads to.
pub fn gate_name(to: u8) -> &'static str {
    match to {
        R_NORTH => "Moongate to the North",
        R_TROPICS => "Moongate to the Tropics",
        R_DESERT => "Moongate to the Desert",
        R_ROME => "Moongate to Rome",
        R_CHINA => "Moongate to China",
        R_VELA => "Moongate to Velaquara",
        R_NORSE => "Moongate to Hrimland",
        R_ERG => "Moongate to the Burning Sea",
        R_NYANZA => "Moongate to Nyanza",
        R_MARCH => "Moongate to the Bonemarch",
        _ => "Moongate to the Void",
    }
}

/// The pairs of gates between the realms of the land: (realm, where the
/// search for open ground starts) for each end. The Void's pair comes first
/// in `Map::gates` and is made with the Void.
/// one end of a pair of gates: its realm, and where to look for ground
type GateEnd = (u8, (i32, i32));
const REALM_GATES: [(GateEnd, GateEnd); 3] = [
    ((R_NORTH, (118, 200)), (R_TROPICS, (122, 228))),
    ((R_NORTH, (52, 200)), (R_DESERT, (96, 338))),
    ((R_TROPICS, (58, 300)), (R_DESERT, (68, 334))),
];

/// The crossroads' other gates, after the North's: the realm each leads to,
/// where it stands from the middle of the Isle of the Gate, and where on
/// the land its pair is looked for.
const HUB_GATES: [(u8, (i32, i32), (i32, i32)); 2] = [
    (R_TROPICS, (-4, 5), (100, 262)),
    (R_DESERT, (4, 5), (140, 352)),
];

impl Map {
    /// The realm (x, y) lies in.
    pub fn realm(&self, x: i32, y: i32) -> u8 {
        if y >= march::MAR_END {
            R_ISLES
        } else if y >= tomb::TOMB_END {
            R_MARCH
        } else if y >= nyanza::NYA_END {
            R_TOMB
        } else if y >= erg::ERG_END {
            R_NYANZA
        } else if y >= norse::NOR_END {
            R_ERG
        } else if y >= china::CH_END {
            R_NORSE
        } else if y >= china::CH_Y0 - 2 {
            R_CHINA
        } else if y >= vela::VELA_Y0 - 2 {
            R_VELA
        } else if y >= empires::EMP_Y0 - 2 {
            R_ROME
        } else if y >= dolgrim::DEEP_Y0 - 2 {
            R_DEEP
        } else if (under::UNDER_Y0 - 1..=under::UNDER_Y1).contains(&y) {
            R_UNDER
        } else if y >= LAND_H {
            R_VOID
        } else if !self.desert_line.is_empty() && y >= self.desert_y(x) {
            R_DESERT
        } else if !self.tropic_line.is_empty() && y >= self.tropic_line[x.clamp(0, W - 1) as usize]
        {
            R_TROPICS
        } else {
            R_NORTH
        }
    }

    /// The rows a realm spans, first and one past the last (for the map).
    pub fn realm_rows(&self, r: u8) -> (i32, i32) {
        let lo = |v: &[i32], d: i32| v.iter().copied().min().unwrap_or(d);
        let hi = |v: &[i32], d: i32| v.iter().copied().max().unwrap_or(d);
        match r {
            R_NORTH => (0, hi(&self.tropic_line, LAND_H)),
            R_TROPICS => (lo(&self.tropic_line, LAND_H), hi(&self.desert_line, LAND_H)),
            R_DESERT => (lo(&self.desert_line, LAND_H), LAND_H),
            R_UNDER => (under::UNDER_Y0 - 1, under::UNDER_Y1 + 1),
            R_DEEP => (dolgrim::DEEP_Y0 - 2, DEEP_END),
            R_ROME => (empires::EMP_Y0 - 2, empires::EMP_END),
            R_VELA => (vela::VELA_Y0 - 2, vela::VELA_END),
            R_CHINA => (china::CH_Y0 - 2, china::CH_END),
            R_NORSE => (norse::NOR_Y0 - 2, norse::NOR_END),
            R_ERG => (erg::ERG_Y0 - 2, erg::ERG_END),
            R_NYANZA => (nyanza::NYA_Y0 - 2, nyanza::NYA_END),
            R_TOMB => (nyanza::NYA_END, tomb::TOMB_END),
            R_MARCH => (march::MAR_Y0 - 2, march::MAR_END),
            R_ISLES => (isles::ISL_Y0 - 2, isles::ISL_END),
            _ => (VOID_Y0, VOID_Y1),
        }
    }

    /// The columns a realm spans, first and one past the last (for the
    /// map): all of them but in Rome.
    pub fn realm_cols(&self, r: u8) -> (i32, i32) {
        match r {
            R_ROME => (0, empires::EMP_SPLIT),
            _ => (0, W),
        }
    }

    /// Where a traveller first sets foot in realm `r`: the town in the
    /// North, and elsewhere beside the gate home to the North (or the
    /// first gate there).
    pub fn way_in(&self, r: u8) -> (i32, i32) {
        if r == R_NORTH {
            return self.start;
        }
        // (by ship, and only by ship)
        if r == R_ISLES {
            return self.ferry[7];
        }
        let here: Vec<usize> = (0..self.gates.len())
            .filter(|&k| self.realm(self.gates[k].0, self.gates[k].1) == r)
            .collect();
        let k = here
            .iter()
            .copied()
            .find(|&k| self.gate_leads_to(k) == R_NORTH)
            .or(here.first().copied())
            .unwrap_or(0);
        self.gates[k]
    }

    /// The realm the gate at `gates[k]` leads to.
    pub fn gate_leads_to(&self, k: usize) -> u8 {
        let (x, y) = self.gates[k ^ 1];
        self.realm(x, y)
    }

    /// Part the realms: wherever a tile of the land touches another realm,
    /// the ground falls away into the Void, so that nothing walks, swims or
    /// climbs from one to the next.
    pub(super) fn split_realms(&mut self) {
        let mut seam = vec![];
        for y in 0..LAND_H {
            for x in 0..W {
                let r = self.realm(x, y);
                if DIRS.iter().any(|&(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    inb(nx, ny) && ny < LAND_H && self.realm(nx, ny) != r
                }) {
                    seam.push(idx(x, y));
                }
            }
        }
        for i in seam {
            self.t[i] = T_VOID;
            self.o[i] = O_NONE;
            self.road[i] = false;
            self.ramp[i] = false;
            self.lv[i] = 0;
            self.style[i] = 0;
            self.reach[i] = false;
        }
    }

    /// Set the gates between the realms of the land (after the Void's), and
    /// mark again what can be walked to now that the land is parted: from
    /// the town in the North, and from each gate in its own realm.
    pub(super) fn realm_gates(&mut self) {
        for ((ra, na), (rb, nb)) in REALM_GATES {
            let a = self.gate_spot(na, ra);
            self.clear_ring(a);
            let b = self.gate_spot(nb, rb);
            self.clear_ring(b);
            self.gates.push(a);
            self.gates.push(b);
        }
        // the crossroads in the Void: a gate to each realm of the land
        let (hx, hy) = (self.isles[0].x, self.isles[0].y);
        for (r, (dx, dy), near) in HUB_GATES {
            let v = (hx + dx, hy + dy);
            for yy in v.1 - 1..=v.1 + 1 {
                for xx in v.0 - 1..=v.0 + 1 {
                    self.ground_void(xx, yy);
                    let i = idx(xx, yy);
                    self.o[i] = O_NONE;
                    self.reach[i] = true;
                }
            }
            self.o[idx(v.0, v.1)] = O_MOONGATE;
            let land = self.gate_spot(near, r);
            self.clear_ring(land);
            self.gates.push(v);
            self.gates.push(land);
        }
        let mut seeds = vec![self.start];
        seeds.extend(self.gates.iter().copied().filter(|&(_, y)| y < LAND_H));
        // the doors stood open while the world was made, so the houses
        // were reached; open them again for this
        let shut = self.door.clone();
        for &i in &self.doors {
            self.door[i] = 1.0;
        }
        self.join_reach(&seeds);
        self.door = shut;
        // name each gate after where it leads (the Void's too: at the
        // crossroads it matters which is which)
        for k in 0..self.gates.len() {
            let (x, y) = self.gates[k];
            self.pois.push((gate_name(self.gate_leads_to(k)), x, y));
        }
    }

    pub(super) fn clear_ring(&mut self, (x, y): (i32, i32)) {
        for yy in y - 1..=y + 1 {
            for xx in x - 1..=x + 1 {
                self.o[idx(xx, yy)] = O_NONE;
            }
        }
        self.o[idx(x, y)] = O_MOONGATE;
    }

    /// Open ground in realm `r` for a gate: walkable, off the roads, out of
    /// every building and every guarded place, with walkable ground at one
    /// level all round it; the nearest such to `near`.
    pub(super) fn gate_spot(&self, near: (i32, i32), r: u8) -> (i32, i32) {
        let (cx, cy) = near;
        let ok = |x: i32, y: i32| {
            if !inb(x, y)
                || (y >= LAND_H && y < empires::EMP_Y0)
                || (empires::EMP_END..china::CH_Y0).contains(&y)
                || self.realm(x, y) != r
                || !self.reach[idx(x, y)]
                || self.guarded(x, y)
            {
                return false;
            }
            let l = self.level(x, y);
            (-2..=2).all(|dy| {
                (-2..=2).all(|dx| {
                    let (nx, ny) = (x + dx, y + dy);
                    if !inb(nx, ny) {
                        return false;
                    }
                    let i = idx(nx, ny);
                    matches!(self.t[i], T_GRASS | T_DIRT | T_SAND)
                        && self.lv[i] == l
                        && !self.ramp[i]
                        && !self.road[i]
                        && self.bld[i] == 0
                        && self.gates.iter().all(|&g| g != (nx, ny))
                        && matches!(self.o[i], O_NONE | O_TREE | O_BUSH | O_FLOWERS)
                })
            })
        };
        for d in 0..80 {
            for y in cy - d..=cy + d {
                for x in cx - d..=cx + d {
                    if (x - cx).abs().max((y - cy).abs()) == d && ok(x, y) {
                        return (x, y);
                    }
                }
            }
        }
        panic!("no ground for a moongate in {}", REALM_NAMES[r as usize]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_realms_are_parted_and_joined_only_by_the_gates() {
        for seed in [1, 42, 1997, 7, 640] {
            let mut m = generate(seed);
            // (and after them the empires', `world/empires.rs`)
            assert_eq!(m.gates.len(), 34, "seed {seed}");
            // each gate stands in open ground in its own realm, and each
            // pair joins two realms
            let want = [
                (R_NORTH, R_VOID),
                (R_NORTH, R_TROPICS),
                (R_NORTH, R_DESERT),
                (R_TROPICS, R_DESERT),
                (R_VOID, R_TROPICS),
                (R_VOID, R_DESERT),
            ];
            for (p, &(ra, rb)) in want.iter().enumerate() {
                let (a, b) = (m.gates[2 * p], m.gates[2 * p + 1]);
                assert_eq!(
                    (m.realm(a.0, a.1), m.realm(b.0, b.1)),
                    (ra, rb),
                    "seed {seed}"
                );
                for g in [a, b] {
                    assert_eq!(m.obj(g.0, g.1), O_MOONGATE);
                    assert!(
                        m.passable(g.0, g.1) && m.reach[idx(g.0, g.1)],
                        "seed {seed}: {g:?}"
                    );
                }
            }
            // the crossroads: from the Void's gate home, a walk to the gates
            // to the other realms; and their pairs on the land are a walk
            // from those realms' own ways in
            let home = m.gates[1];
            for k in [8, 10] {
                let v = m.gates[k];
                assert!(m.isle_at(v.0, v.1) == Some(0), "seed {seed}");
                assert!(
                    m.find_path(home.0, home.1 + 1, v.0, v.1, 0).is_some(),
                    "seed {seed}: crossroads gate {k}"
                );
                let land = m.gates[k + 1];
                let (wx, wy) = m.way_in(m.realm(land.0, land.1));
                assert!(
                    m.find_path(wx, wy + 1, land.0, land.1, 0).is_some(),
                    "seed {seed}: the Void's gate in {:?} is cut off",
                    REALM_NAMES[m.realm(land.0, land.1) as usize]
                );
            }
            // nothing on the land walks from one realm into another
            for y in 0..LAND_H {
                for x in 0..W {
                    if !m.passable(x, y) {
                        continue;
                    }
                    let r = m.realm(x, y);
                    for &(dx, dy) in DIRS.iter() {
                        let (nx, ny) = (x + dx, y + dy);
                        if inb(nx, ny) && m.can_step(x, y, dx, dy) {
                            assert_eq!(m.realm(nx, ny), r, "seed {seed}: {x},{y} -> {nx},{ny}");
                        }
                    }
                }
            }
            // the North's gates are a walk from the town; the other
            // realms' cities are a walk from their gates, and not from the
            // town
            let (sx, sy) = m.start;
            for k in [0, 2, 4] {
                let g = m.gates[k];
                assert!(
                    m.find_path(sx, sy, g.0, g.1, 0).is_some(),
                    "seed {seed}: gate {k}"
                );
            }
            let (kx, ky, kw, _) = KANAK;
            let t = m.gates[3];
            assert!(
                m.find_path(t.0, t.1 + 1, kx + kw / 2, ky - 2, 1).is_some(),
                "seed {seed}"
            );
            assert!(
                m.find_path(sx, sy, kx + kw / 2, ky - 2, 1).is_none(),
                "seed {seed}"
            );
            let (x0, y0, w, _) = SHABWA;
            let d = m.gates[5];
            assert!(
                m.find_path(d.0, d.1 + 1, x0 + w / 2 - 1, y0 - 2, 1)
                    .is_some(),
                "seed {seed}"
            );
            // no building, door or stall was cut by the seam
            for b in &m.buildings {
                for y in b.y..b.y + b.h {
                    for x in b.x..b.x + b.w {
                        assert_ne!(m.tile(x, y), T_VOID, "seed {seed}: building at {x},{y}");
                    }
                }
            }
            for &i in &m.doors {
                assert_ne!(m.t[i], T_VOID, "seed {seed}: a door in the seam");
            }
        }
    }
}
