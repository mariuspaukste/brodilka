//! The hill forts and the lake palace of the tropics.
//!
//! - **Kesargarh**, the saffron fort, on the jungle hill north-east of
//!   Suryagarh, and **Meghgarh**, the cloud fort, on the heights above
//!   Kanakpur. Each crowns its hill: the hilltop is levelled into a plateau,
//!   ringed by a curtain wall of red sandstone that follows the brow, with
//!   round bastions along it and a pair flanking the gate. The road climbs
//!   to the gate in switchbacks, so no elephant could charge it. Inside,
//!   the palace under white domes where the Rao or the Rana holds court,
//!   a stepped tank, an armoury, a shrine, the garrison's tents and fires.
//! - **Kamal Mahal**, the lotus palace, stands on an island terrace in the
//!   lake north of Suryagarh, reached by a causeway from the road: where the
//!   court goes in the hot months, with a fountain and lamps on its terrace.
//!
//! They are guarded ground, kept like the cities (`Map::in_raj`), and the
//! farms and bamboo groves keep clear of them. Everything here draws on its
//! own stream of chance, so the rest of a seed's world comes out as it
//! always has.

use super::*;

/// A hill fort: its name and its palace's, the middle of its hilltop and
/// the half-widths of the wall's ring
struct FortPlan {
    name: &'static str,
    palace: &'static str,
    c: (i32, i32),
    rx: i32,
    ry: i32,
}

const FORTS: [FortPlan; 2] = [
    FortPlan {
        name: "Kesargarh",
        palace: "Kesar Mahal",
        c: (80, 231),
        rx: 15,
        ry: 11,
    },
    FortPlan {
        name: "Meghgarh",
        palace: "Megh Mahal",
        c: (166, 244),
        rx: 15,
        ry: 10,
    },
];

/// the lake palace: its lake's middle and half-widths, its island's corner
pub const KAMAL: (i32, i32) = (35, 223);

impl Map {
    /// In a hill fort or the lake palace (with a margin).
    pub fn in_fort(&self, x: i32, y: i32) -> bool {
        self.forts
            .iter()
            .any(|&(x0, y0, x1, y1)| x >= x0 && y >= y0 && x < x1 && y < y1)
    }

    /// The nearest tile of road in the tropics within `r` of `from` that
    /// `ok` allows.
    fn nearest_road(
        &self,
        from: (i32, i32),
        r: i32,
        ok: impl Fn(&Map, i32, i32) -> bool,
    ) -> Option<(i32, i32)> {
        let mut best: Option<((i32, i32), i32)> = None;
        for y in from.1 - r..=from.1 + r {
            for x in from.0 - r..=from.0 + r {
                if !inb(x, y) || !self.road[idx(x, y)] || !self.tropic(x, y) || !ok(self, x, y) {
                    continue;
                }
                let d = (x - from.0).pow(2) + (y - from.1).pow(2);
                if best.is_none_or(|b| d < b.1) {
                    best = Some(((x, y), d));
                }
            }
        }
        best.map(|b| b.0)
    }

    /// The tropics' hill forts and the lake palace.
    pub(super) fn hill_forts(&mut self, elev: &mut [f32], seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x6a7a_f027);
        for (k, plan) in FORTS.iter().enumerate() {
            self.hill_fort(elev, &mut rng, seed ^ (0x77 + k as u32), plan);
        }
        self.lake_palace(elev, &mut rng, seed);
    }

    fn hill_fort(&mut self, elev: &mut [f32], rng: &mut Rng, seed: u32, plan: &FortPlan) {
        let (cx, cy) = plan.c;
        let (rx, ry) = (plan.rx as f32, plan.ry as f32);
        // how far out from the middle, 1 on the brow where the wall runs
        let q = |x: i32, y: i32| {
            let (dx, dy) = ((x - cx) as f32 / rx, (y - cy) as f32 / ry);
            (dx * dx + dy * dy).sqrt() + (vnoise(x as f32 / 3.0, y as f32 / 3.0, seed) - 0.5) * 0.08
        };
        let inside = |x: i32, y: i32| q(x, y) < 1.0;
        let reach = 10;

        // ---- the hill: a level top, flanks falling away a level every few
        // steps, the bare rock clad in jungle
        for y in cy - plan.ry - reach..=cy + plan.ry + reach {
            for x in cx - plan.rx - reach..=cx + plan.rx + reach {
                if !inb(x, y) || !self.tropic(x, y) || self.in_raj(x, y) {
                    continue;
                }
                let i = idx(x, y);
                if self.t[i] == T_FLOOR || self.o[i] == O_WALL || self.o[i] == O_DOOR {
                    continue;
                }
                if inside(x, y) {
                    self.t[i] = if rng.f() < 0.5 { T_DIRT } else { T_GRASS };
                    self.o[i] = O_NONE;
                    self.style[i] = 0;
                    self.road[i] = false;
                    self.ramp[i] = false;
                    elev[i] = 0.7;
                    continue;
                }
                let d = (q(x, y) - 1.0) * rx.min(ry);
                if d > reach as f32 || self.road[i] {
                    continue;
                }
                let e = 0.7 - d * 0.04;
                if self.t[i] == T_MOUNT {
                    self.t[i] = T_GRASS;
                    self.o[i] = if rng.f() < 0.35 { O_TREE } else { O_NONE };
                    elev[i] = e;
                } else if self.t[i] != T_WATER {
                    elev[i] = elev[i].max(e);
                    if self.t[i] == T_SAND {
                        self.t[i] = T_GRASS;
                    }
                }
                // the glacis under the wall kept clear
                if d < 2.0 && self.t[i] != T_WATER {
                    self.o[i] = O_NONE;
                }
            }
        }

        // ---- the curtain wall along the brow, round bastions on it
        let mut ring = vec![];
        for y in cy - plan.ry - 2..=cy + plan.ry + 2 {
            for x in cx - plan.rx - 2..=cx + plan.rx + 2 {
                if inside(x, y) && DIRS.iter().any(|&(dx, dy)| !inside(x + dx, y + dy)) {
                    ring.push((x, y));
                }
            }
        }
        for &(x, y) in &ring {
            self.fort_wall((x, y), (x, y));
        }
        let bastion = |m: &mut Map, x: i32, y: i32| {
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (bx, by) = (x + dx, y + dy);
                if inside(bx, by) && ring.contains(&(bx, by))
                    || inside(bx, by) && {
                        // fill the bastion's inner corner too
                        DIRS.iter()
                            .any(|&(ex, ey)| ring.contains(&(bx + ex, by + ey)))
                    }
                {
                    let i = idx(bx, by);
                    m.t[i] = T_COBBLE;
                    m.o[i] = O_WALL;
                    m.style[i] = WALL_BASTION;
                }
            }
        };
        // bastions round the ring every so often, by the angle from the middle
        let mut by_angle: Vec<(f32, i32, i32)> = ring
            .iter()
            .map(|&(x, y)| (((y - cy) as f32 / ry).atan2((x - cx) as f32 / rx), x, y))
            .collect();
        by_angle.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n = 10;
        for k in 0..n {
            let a = -std::f32::consts::PI + (k as f32 + 0.5) * std::f32::consts::TAU / n as f32;
            // not over the gate, which is on the south side
            if (a - std::f32::consts::FRAC_PI_2).abs() < 0.45 {
                continue;
            }
            if let Some(&(_, x, y)) = by_angle
                .iter()
                .min_by(|p, q| (p.0 - a).abs().total_cmp(&(q.0 - a).abs()))
            {
                bastion(self, x - 1 + (x < cx) as i32, y - 1 + (y < cy) as i32);
            }
        }

        // ---- the gate on the south side: through the wall, between two
        // bastions
        let mut gy = cy;
        while inside(cx, gy + 1) || inside(cx - 1, gy + 1) {
            gy += 1;
        }
        for y in cy..=gy + 1 {
            for x in [cx - 1, cx] {
                let i = idx(x, y);
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.t[i] = T_COBBLE;
            }
        }
        for x in [cx - 3, cx + 1] {
            for (dx, dy) in [(0, -1), (1, -1), (0, 0), (1, 0)] {
                let (bx, by) = (x + dx, gy + dy);
                if inside(bx, by) {
                    let i = idx(bx, by);
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_BASTION;
                }
            }
        }

        // ---- inside: the palace at the head, the street down to the gate
        let (px, py) = (cx - 6, cy - 8);
        self.keep_styled(px, py, V_RAO, WALL_PALACE);
        self.street((cx - 1, cy), (cx - 1, gy - 1), 2);
        // a stepped tank east of the street, the armoury west of it
        self.tank(cx + 3, cy + 2, 7, 5);
        self.building(cx - 10, cy + 1, WALL_HAVELI, V_SMITH);
        // a shrine east of the palace: the image between candles and flowers
        for (dx, dy, o) in [
            (8, -5, O_STATUE),
            (7, -5, O_CANDLES),
            (9, -5, O_CANDLES),
            (7, -4, O_FLOWERS),
            (9, -4, O_FLOWERS),
            (8, -3, O_PLANT),
        ] {
            self.set_o(cx + dx, cy + dy, o);
        }
        // the garrison's tents and fire west of the palace, stores by them
        for (dx, dy, o) in [
            (-11, -4, O_TENT),
            (-11, -1, O_TENT),
            (-9, -3, O_FIRE),
            (-8, -6, O_BARREL),
            (-9, -6, O_SACKS),
            (-12, -2, O_CRATE),
        ] {
            if inside(cx + dx, cy + dy) && self.obj(cx + dx, cy + dy) == O_NONE {
                self.set_o(cx + dx, cy + dy, o);
            }
        }
        // lamps down the street, palms in the yards
        for (dx, dy) in [(-2, 3), (1, 3), (-2, 7), (1, 7)] {
            if self.obj(cx + dx, cy + dy) == O_NONE {
                self.set_o(cx + dx, cy + dy, O_LAMP);
            }
        }
        let mut spots = vec![];
        for _ in 0..30 {
            let (x, y) = (
                cx + rng.range(-plan.rx + 2, plan.rx - 2),
                cy + rng.range(-plan.ry + 2, plan.ry - 2),
            );
            if q(x, y) < 0.85 {
                spots.push((x, y));
            }
        }
        self.palms(&spots);

        // ---- the garrison and the household
        for (dx, dy) in [(-2, gy - cy - 2), (1, gy - cy - 2), (-2, 1), (1, 1)] {
            self.npcs.push((V_GUARD, cx + dx, cy + dy));
        }
        for (dx, dy) in [(4, 0), (-5, 8), (6, 8), (10, -2), (-8, -8)] {
            let (x, y) = (cx + dx, cy + dy);
            if q(x, y) < 0.9 && self.obj(x, y) == O_NONE {
                self.npcs.push((V_FOLK, x, y));
            }
        }

        // ---- the climb: switchbacks down the flank from the gate, then on
        // to the nearest road
        let out = (cx, gy + 2);
        let turns = [(cx + 6, gy + 5), (cx - 4, gy + 8)];
        let mut at = out;
        for (k, &p) in turns.iter().enumerate() {
            self.carve_road(at, p, seed ^ (0x31 + k as u32));
            at = p;
        }
        let far = plan.rx.max(plan.ry) + 4;
        let near = self.nearest_road(at, 40, |m, x, y| {
            !m.in_fort(x, y) && (x - cx).abs().max((y - cy).abs()) > far
        });
        if let Some(r) = near {
            self.carve_road(at, r, seed ^ 0x39);
        }
        for y in gy + 1..=gy + 2 {
            for x in [cx - 1, cx] {
                self.road[idx(x, y)] = true;
            }
        }

        self.forts
            .push((cx - plan.rx - 1, cy - plan.ry - 1, cx + plan.rx + 2, gy + 3));
        self.pois.push((plan.name, cx, cy));
        self.pois.push((plan.palace, cx, py + 4));
    }

    /// Kamal Mahal: a palace on an island terrace in the lake north of
    /// Suryagarh, a causeway to the road.
    fn lake_palace(&mut self, elev: &mut [f32], rng: &mut Rng, seed: u32) {
        let (lx, ly) = KAMAL;
        // ---- the lake, with a sandy shore (the road keeps its causeway)
        for y in ly - 10..=ly + 10 {
            for x in lx - 15..=lx + 15 {
                if !inb(x, y) || !self.tropic(x, y) || self.in_raj(x, y) {
                    continue;
                }
                let i = idx(x, y);
                if self.road[i] || self.o[i] == O_WALL || self.t[i] == T_FLOOR {
                    continue;
                }
                let (dx, dy) = ((x - lx) as f32 / 12.5, (y - ly) as f32 / 7.5);
                let d = (dx * dx + dy * dy).sqrt()
                    + (vnoise(x as f32 / 4.0, y as f32 / 4.0, seed ^ 0x1a) - 0.5) * 0.2;
                if d < 1.0 {
                    self.t[i] = T_WATER;
                    self.o[i] = O_NONE;
                    elev[i] = 0.2;
                } else if d < 1.2 && self.t[i] != T_WATER {
                    self.t[i] = T_SAND;
                    self.o[i] = if rng.f() < 0.12 { O_TREE } else { O_NONE };
                    elev[i] = 0.37;
                }
            }
        }
        // ---- the island terrace
        let (ix, iy, iw, ih) = (lx - 7, ly - 5, 14, 11);
        for y in iy..iy + ih {
            for x in ix..ix + iw {
                let i = idx(x, y);
                self.t[i] = T_COBBLE;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.road[i] = false;
                elev[i] = 0.42;
            }
        }
        self.keep_styled(ix + 1, iy + 1, V_RAO, WALL_PALACE);
        let (fy, fx) = (iy + ih - 2, ix + 3);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            self.set_o(fx + dx, fy + dy, O_FOUNTAIN);
        }
        for (x, y, o) in [
            (ix, iy, O_LAMP),
            (ix + iw - 1, iy, O_LAMP),
            (ix, iy + ih - 1, O_LAMP),
            (ix + iw - 1, iy + ih - 1, O_LAMP),
            (ix + 9, iy + ih - 1, O_PLANT),
            (ix + 10, iy + ih - 1, O_FLOWERS),
            (ix + 11, iy + ih - 1, O_PLANT),
            (ix, iy + 4, O_PLANT),
            (ix + iw - 1, iy + 4, O_PLANT),
        ] {
            self.set_o(x, y, o);
        }
        // ---- the causeway: from the terrace's south-east corner to the road
        let start = (ix + iw, iy + ih - 2);
        let near = self.nearest_road(start, 30, |_, x, _| x > ix + iw);
        if let Some(r) = near {
            self.carve_road(start, r, seed ^ 0x3b);
        }
        // guards either side of the palace door
        for (x, y) in [(ix + 5, iy + ih - 2), (ix + 8, iy + ih - 2)] {
            self.npcs.push((V_GUARD, x, y));
        }
        for (x, y) in [
            (ix + 6, iy + ih - 1),
            (ix + 12, iy + 3),
            (ix + 2, iy + ih - 2),
        ] {
            if self.obj(x, y) == O_NONE {
                self.npcs.push((V_FOLK, x, y));
            }
        }
        self.forts.push((ix - 1, iy - 1, ix + iw + 1, iy + ih + 1));
        self.pois.push(("Kamal Mahal", lx, ly));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each hill fort crowns its hill inside its wall, the palace on top
    /// with its lord, and can be walked up to from the moongate home; the
    /// lake palace stands in its lake and its causeway reaches it.
    #[test]
    fn hill_forts_and_the_lake_palace() {
        for seed in [1409u32, 7, 99, 1997] {
            let mut m = generate(seed);
            let lords: Vec<(i32, i32)> = m
                .npcs
                .iter()
                .filter(|n| n.0 == V_RAO)
                .map(|n| (n.1, n.2))
                .collect();
            assert_eq!(lords.len(), 3, "seed {seed}");
            for plan in FORTS.iter() {
                let (cx, cy) = plan.c;
                assert!(m.pois.iter().any(|p| p.0 == plan.name));
                assert_eq!(m.realm(cx, cy), R_TROPICS, "seed {seed}");
                assert!(m.guarded(cx, cy) && m.in_raj(cx, cy));
                // up on the hill
                assert!(m.level(cx, cy) >= 2, "seed {seed}: {} lies low", plan.name);
                // walled: walk out from the middle in any direction but the
                // gate's and meet the wall
                for (dx, dy) in [(1, 0), (-1, 0), (0, -1), (1, -1), (-1, -1)] {
                    let walled = (1..30).any(|k| m.obj(cx + dx * k, cy + dy * k) == O_WALL);
                    assert!(walled, "seed {seed}: {} open to {dx},{dy}", plan.name);
                }
                let &(lx, ly) = lords
                    .iter()
                    .find(|&&(x, y)| (x - cx).abs() < 10 && (y - cy).abs() < 10)
                    .expect("its lord");
                assert_eq!(m.obj(lx, ly - 1), O_THRONE);
                let (sx, sy) = m.way_in(R_TROPICS);
                assert!(
                    m.find_path_as(sx, sy, lx, ly, 1, PERSON).is_some(),
                    "seed {seed}: {} cannot be climbed to",
                    plan.name
                );
            }
            let (lx, ly) = KAMAL;
            assert!(m.pois.iter().any(|p| p.0 == "Kamal Mahal"));
            let water = (ly - 8..=ly + 8)
                .flat_map(|y| (lx - 13..=lx + 13).map(move |x| (x, y)))
                .filter(|&(x, y)| m.tile(x, y) == T_WATER)
                .count();
            assert!(water > 60, "seed {seed}: only {water} tiles of lake");
            let &(px, py) = lords
                .iter()
                .find(|&&(x, y)| (x - lx).abs() < 8 && (y - ly).abs() < 8)
                .expect("the lake palace's lord");
            let (sx, sy) = m.way_in(R_TROPICS);
            assert!(
                m.find_path_as(sx, sy, px, py, 1, PERSON).is_some(),
                "seed {seed}: the lake palace is cut off"
            );
            for s in &m.spawns {
                assert!(!m.in_fort(s.1, s.2), "seed {seed}: {s:?} spawns in a fort");
            }
        }
    }
}
