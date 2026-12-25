//! The second part of Hrimland (`norse.rs`):
//!
//! - **Skarvik**, the Cormorants' Bay, at the fjord's mouth: red houses on a
//!   whaling quay, a cliff behind it with birds on every ledge, and the rest
//!   of the village on top. There is generally a whale on the slip and a fire
//!   under the pot; what comes of that goes over the snow to Hrafnvik by
//!   sledge, and lights the lamps of the North (`economy.rs`). On the cliff's
//!   edge a basket of coals on a beam, for whoever is still out.
//! - **the Howes**, where the western road ends: ships laid out in standing
//!   stones, small mounds, and the great one, with a door in it. The old jarl
//!   sits inside in his own longship. They keep him company, and walk.
use super::norse::HRAFNVIK;
use super::*;
use crate::bake::{P_NORSE, P_SKAR};

/// x, y, width, height
pub const SKARVIK: (i32, i32, i32, i32) = (136, 1258, 38, 22);
pub const HOWES: (i32, i32, i32, i32) = (32, 1234, 32, 25);
/// the great one, from the corner of the ground: x, y, and how wide it is
const GREAT: (i32, i32, i32) = (11, 3, 10);
/// how far from the water the cliff begins, how wide its ledge is
const CLIFF: i32 = 14;
const LEDGE: i32 = 2;
/// the rows of the street, that goes up it
const STREET: (i32, i32) = (9, 10);

/// what of `bake::P_SKAR` one can walk through or over
fn soft(k: usize) -> bool {
    matches!(k, 10 | 21 | 24 | 25)
}

impl Map {
    /// In Skarvik (with its water).
    pub fn in_skarvik(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = SKARVIK;
        x >= x0 - 11 && y >= y0 - 2 && x < x0 + w + 2 && y < y0 + h + 2
    }
    /// Among the Howes.
    pub fn in_howes(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = HOWES;
        x >= x0 && y >= y0 && x < x0 + w && y < y0 + h
    }

    fn s_put(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        self.o[i] = if soft(k) { O_PROP_SOFT } else { O_PROP };
        self.style[i] = PAGE_TWO | if turn { FACE_S } else { 0 };
        self.res[i] = (P_SKAR + k - 256) as u8;
    }

    pub(super) fn skarvik(&mut self, elev: &mut [f32], rng: &mut Rng) {
        let (x0, y0, w, h) = SKARVIK;
        self.level_out(elev, x0, y0, w, h, 2);
        for y in y0 - 2..y0 + h + 2 {
            for x in x0 - 11..x0 + w + 2 {
                let i = idx(x, y);
                self.road[i] = false;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                if x < x0 {
                    self.t[i] = T_WATER;
                    elev[i] = 0.2;
                } else {
                    self.t[i] = T_GRASS;
                }
            }
        }
        self.empire_towns.push((x0, y0, x0 + w, y0 + h));
        let p = |dx: i32, dy: i32| (x0 + dx, y0 + dy);
        let r = |m: &mut Map, a: (i32, i32), b: (i32, i32)| {
            m.n_road(x0 + a.0, y0 + a.1, x0 + b.0, y0 + b.1);
        };
        // the quay, the street up the cliff, the lane along the top
        r(self, (0, 0), (3, h - 1));
        r(self, (4, STREET.0), (w + 1, STREET.1));
        r(self, (26, 7), (27, 14));
        let (ax, ay) = p(5, 1);
        self.emp_home(ax, ay, WALL_RORBU, 0);
        let (ax, ay) = p(5, 15);
        self.emp_shop(ax, ay, WALL_RORBU, V_PROV);
        for (dx, dy, v) in [
            (18, 1, Some(V_BARKEEP)),
            (28, 1, None),
            (18, 13, Some(V_HEALER)),
            (28, 13, None),
        ] {
            let (x, y) = p(dx, dy);
            match v {
                Some(v) => self.emp_shop(x, y, WALL_LONGHOUSE, v),
                None => self.emp_home(x, y, WALL_RORBU, 0),
            }
        }
        // the piers, and what is tied up at them
        for dy in [4, 16] {
            self.n_pier(x0 - 7, y0 + dy, x0 - 1, y0 + dy);
        }
        for (dx, dy) in [(-3, 6), (-6, 2), (-4, 18), (-7, 14)] {
            let (x, y) = p(dx, dy);
            self.s_put(x, y, 7, dy > 10);
        }
        // the slip, the pots, the casks
        for (j, k) in [3usize, 4, 5].into_iter().enumerate() {
            let (x, y) = p(5 + j as i32, 12);
            self.s_put(x, y, k, false);
        }
        for (dx, dy, k, turn) in [
            (10, 12, 0, false),
            (12, 12, 0, false),
            (9, 8, 1, false),
            (11, 8, 1, true),
            (13, 8, 1, false),
            (12, 14, 1, true),
            (4, 7, 2, true),
            (6, 8, 2, true),
            (4, 0, 6, false),
            (4, 20, 6, true),
            (4, 14, 12, false),
            // the cliff's birds, on the ledge and along the top
            (14, 1, 9, false),
            (15, 3, 9, false),
            (14, 5, 9, true),
            (15, 7, 10, false),
            (14, 13, 9, false),
            (15, 15, 9, true),
            (14, 17, 10, false),
            (14, 19, 9, false),
            (15, 21, 9, false),
            (16, 2, 10, true),
            (16, 14, 10, false),
            (17, 17, 10, true),
            // and what people have there
            (16, 7, 11, false),
            (16, 12, 11, false),
            (16, 20, 8, false),
            (16, 0, 8, false),
            (27, 1, 12, true),
            (27, 16, 12, false),
            (27, 18, 1, false),
        ] {
            let (x, y) = p(dx, dy);
            if self.o[idx(x, y)] == O_NONE && !self.road[idx(x, y)] {
                self.s_put(x, y, k, turn);
            }
        }
        for (dx, dy, k, turn) in [
            (4, 5, 14usize, true),
            (36, 7, 4, false),
            (36, 4, 4, false),
            (36, 12, 4, false),
            (25, 8, 11, false),
            (4, 11, 11, false),
            (13, 11, 11, false),
        ] {
            let (x, y) = p(dx, dy);
            if self.o[idx(x, y)] == O_NONE {
                self.n_put(x, y, k, turn);
            }
        }
        // whales, out where they can be seen from the quay
        for (dx, dy) in [(-10, 9), (-9, 20), (-11, 0)] {
            let (x, y) = p(dx, dy);
            if self.t[idx(x, y)] == T_WATER {
                self.s_put(x, y, 24, dy > 10);
            }
        }
        for (dx, dy) in [
            (1, 3),
            (2, 12),
            (9, 13),
            (11, 13),
            (3, 18),
            (12, 9),
            (22, 10),
            (30, 9),
            (26, 12),
            (17, 8),
        ] {
            let (x, y) = p(dx, dy);
            self.npcs.push((V_FOLK, x, y));
        }
        let (x, y) = p(35, 10);
        self.npcs.push((V_GUARD, x, y));
        for _ in 0..8 {
            let (x, y) = p(rng.range(28, w - 1), rng.range(0, h - 1));
            let near = (-1..=1).any(|dy| {
                (-1..=1).any(|dx| {
                    let i = idx(x + dx, y + dy);
                    self.road[i] || self.t[i] == T_FLOOR || self.o[i] != O_NONE
                })
            });
            if !near {
                self.n_put(x, y, 19, false);
            }
        }
    }

    /// The way out of it: over the high country and about the end of the
    /// fjord's arm, to where the road from Hrafnvik goes.
    pub(super) fn skarvik_road(&mut self) {
        let (x0, y0, w, _) = SKARVIK;
        let pts = [
            (x0 + w + 1, y0 + STREET.0),
            (184, 1262),
            (204, 1258),
            (212, 1244),
            (210, 1231),
            (200, 1230),
        ];
        for s in pts.windows(2) {
            let n = (s[1].0 - s[0].0).abs().max((s[1].1 - s[0].1).abs()).max(1);
            for j in 0..=n {
                let x = s[0].0 + (s[1].0 - s[0].0) * j / n;
                let y = s[0].1 + (s[1].1 - s[0].1) * j / n;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let i = idx(x + dx, y + dy);
                    if matches!(self.t[i], T_VOID | T_BRIDGE | T_FLOOR) {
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
    }

    /// The quay is at the water; then the ledge; then the top.
    pub(super) fn skarvik_cliff(&mut self) {
        let (x0, y0, w, h) = SKARVIK;
        for y in y0 - 2..y0 + h + 2 {
            for x in x0 - 11..x0 + w + 2 {
                let i = idx(x, y);
                let dx = x - x0;
                self.ramp[i] = false;
                self.lv[i] = match dx {
                    ..CLIFF => 0,
                    _ if dx < CLIFF + LEDGE => 1,
                    _ => 2,
                };
                // (the street goes up it by two flights)
                let street = (y0 + STREET.0..=y0 + STREET.1).contains(&y);
                if street && (dx == CLIFF - 1 || dx == CLIFF + LEDGE - 1) {
                    self.ramp[i] = true;
                }
            }
        }
    }

    pub(super) fn howes(&mut self, elev: &mut [f32]) {
        let (x0, y0, w, h) = HOWES;
        self.level_out(elev, x0, y0, w, h, 2);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = idx(x, y);
                self.t[i] = T_GRASS;
                self.o[i] = O_NONE;
                self.road[i] = false;
            }
        }
        // from the end of the western road, round to the door
        self.n_road(x0 + 15, y0 - 4, x0 + 16, y0 + 1);
        self.n_road(x0 + 15, y0, x0 + 24, y0 + 1);
        self.n_road(x0 + 23, y0, x0 + 24, y0 + 15);
        self.n_road(x0 + 15, y0 + 14, x0 + 24, y0 + 15);
        // the great howe: one round room, a ship in it
        let (gx, gy, n) = GREAT;
        let (bx, by) = (x0 + gx, y0 + gy);
        for y in by..by + n {
            for x in bx..bx + n {
                let i = idx(x, y);
                let edge = x == bx || x == bx + n - 1 || y == by || y == by + n - 1;
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = WALL_HOWE;
                self.road[i] = false;
            }
        }
        let mid = bx + n / 2;
        self.set_door(mid - 1, by + n - 1);
        self.set_door(mid, by + n - 1);
        self.buildings.push(Building {
            x: bx,
            y: by,
            w: n,
            h: n,
            vendor: V_FOLK,
            style: WALL_HOWE,
            floors: vec![],
            part_of: None,
        });
        // his ship: stern, middle, his bed, middle, bow
        for (j, k) in [Some(3usize), Some(1), None, Some(1), Some(0)]
            .into_iter()
            .enumerate()
        {
            let (x, y) = (bx + 2 + j as i32, by + 3);
            match k {
                Some(k) => self.n_put(x, y, k, false),
                None => self.s_put(x, y, 22, false),
            }
        }
        for (dx, dy, k, turn) in [
            (2, 1, 23usize, true),
            (6, 1, 23, true),
            (1, 5, 23, false),
            (8, 6, 23, true),
            (3, 5, 21, false),
            (6, 5, 21, false),
            (1, 1, 21, false),
            (8, 2, 21, false),
        ] {
            self.s_put(bx + dx, by + dy, k, turn);
        }
        let i = idx(bx + 4, by + 1);
        self.o[i] = O_CHEST;
        self.style[i] |= FACE_S;
        // ships of stones, sharp at either end, the tallest at bow and stern
        for (cx, cy, long, wide) in [(9, 20, 8, 2), (24, 20, 6, 2), (5, 7, 4, 2)] {
            for x in -long..=long {
                let x: i32 = x;
                let u = x as f32 / long as f32;
                let y = (wide as f32 * (1.0 - u * u) + 0.3) as i32;
                if x % 2 != 0 && x.abs() != long {
                    continue;
                }
                for y in [-y, y] {
                    let (x, y) = (x0 + cx + x, y0 + cy + y);
                    if self.o[idx(x, y)] == O_NONE && !self.road[idx(x, y)] {
                        self.s_put(x, y, if u.abs() > 0.99 { 15 } else { 16 }, false);
                    }
                }
            }
        }
        for (dx, dy, k, turn) in [
            // lesser howes
            (27, 4, 17usize, false),
            (29, 7, 17, false),
            (27, 10, 17, false),
            (30, 12, 17, false),
            (2, 2, 17, false),
            (8, 2, 17, false),
            (2, 12, 17, false),
            (6, 13, 17, false),
            (9, 11, 17, false),
            (2, 16, 17, false),
            (17, 18, 17, false),
            (16, 23, 17, false),
            // the thorns, the skulls by the way in, the lights
            (21, 17, 19, false),
            (26, 14, 19, true),
            (3, 23, 19, false),
            (9, 6, 19, true),
            (14, -1, 20, false),
            (17, -1, 20, true),
            (22, 12, 20, false),
            (14, 13, 20, true),
            (9, 20, 21, false),
            (24, 20, 21, false),
            (5, 7, 21, false),
            (28, 9, 21, false),
            (12, 16, 21, false),
        ] {
            let (x, y) = (x0 + dx, y0 + dy);
            let i = idx(x, y);
            if self.o[i] == O_NONE && !self.road[i] {
                self.s_put(x, y, k, turn);
            }
        }
        for (dx, dy, k) in [(13, 15, 5usize), (26, 2, 6), (13, 1, 5)] {
            let i = idx(x0 + dx, y0 + dy);
            if self.o[i] == O_NONE && !self.road[i] {
                self.n_put(x0 + dx, y0 + dy, k, false);
            }
        }
        debug_assert!(P_NORSE < P_SKAR);
    }
    pub(super) fn howes_level(&mut self) {
        let (x0, y0, w, h) = HOWES;
        for y in y0 - 1..y0 + h + 1 {
            for x in x0 - 1..x0 + w + 1 {
                let i = idx(x, y);
                self.lv[i] = 0;
                self.ramp[i] = false;
            }
        }
    }
    /// Those who walk there: some without, and some of his own household.
    pub(super) fn howes_dead(&mut self) {
        let (x0, y0, ..) = HOWES;
        self.spawns.extend([
            ("draugr", x0 + 8, y0 + 18, 7, 3),
            ("draugr", x0 + 27, y0 + 8, 5, 2),
            ("draugr", x0 + GREAT.0 + 5, y0 + GREAT.1 + 7, 3, 2),
        ]);
    }

    pub(super) fn skarvik_places(&mut self) {
        let (x0, y0, ..) = SKARVIK;
        let (hx, hy, ..) = HOWES;
        self.pois.push(("Skarvik", x0 + 2, y0 + 10));
        self.pois.push(("The Howes", hx + 19, hy + 14));
        debug_assert!(HRAFNVIK.0 < x0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skarvik_is_under_its_cliff_and_the_howes_at_the_end_of_the_road() {
        for seed in [1, 42, 1997, 7, 640] {
            let mut m = generate(seed);
            for d in m.doors.clone() {
                m.door[d] = 1.0;
            }
            let (x0, y0, w, h) = SKARVIK;
            // up the cliff by the street, and no other way
            let (quay, top) = ((x0 + 2, y0 + 10), (x0 + 24, y0 + 10));
            assert_eq!((m.level(quay.0, quay.1), m.level(top.0, top.1)), (0, 2));
            let up = m.find_path(quay.0, quay.1, top.0, top.1, 0);
            assert!(up.is_some_and(|w| w.len() < 40), "seed {seed}");
            let (hx, hy, ..) = HOWES;
            let gate = (HRAFNVIK.0 + 24, HRAFNVIK.1 + 20);
            for (what, to) in [
                ("Skarvik", quay),
                ("the Howes", (hx + 19, hy + 14)),
                ("the great howe", (hx + GREAT.0 + 5, hy + GREAT.1 + 7)),
            ] {
                let way = m.find_path(gate.0, gate.1, to.0, to.1, 1);
                assert!(way.is_some(), "seed {seed}: {what}");
            }
            assert!(m.guarded(quay.0, quay.1) && !m.guarded(hx + 5, hy + 18));
            // the whales are in the water, and it is all there
            let mut seen = [0; crate::bake::N_SKAR];
            for (x0, y0, w, h) in [(x0 - 11, y0 - 2, w + 13, h + 4), HOWES] {
                for y in y0..y0 + h {
                    for x in x0..x0 + w {
                        let i = idx(x, y);
                        let k = m.res[i] as usize + 256;
                        if matches!(m.o[i], O_PROP | O_PROP_SOFT)
                            && m.style[i] & PAGE_TWO != 0
                            && k >= P_SKAR
                        {
                            seen[k - P_SKAR] += 1;
                            if matches!(k - P_SKAR, 7 | 24) {
                                assert_eq!(m.t[i], T_WATER, "seed {seed}");
                            }
                        }
                    }
                }
            }
            for (k, n) in seen.iter().enumerate() {
                // (walls, the great howe's door and a whale's tail are drawn)
                let drawn = matches!(k, 13 | 14 | 18 | 25);
                assert!(*n > 0 || drawn, "seed {seed}: none of {k}");
            }
        }
    }
}
