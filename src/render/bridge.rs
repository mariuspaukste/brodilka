//! **Bridges** over the rivers and lakes: a deck of planks laid across the
//! way, on beams and piles that stand in the water, with a rail down either
//! side. The way they are built goes by the land: rough timber in the North,
//! posts and slack rope in the tropics, vermilion rails and stone piers in
//! China, a stone causeway on arches in the Roman land. (Velaquara's are
//! part of its streets: `render/vela.rs`.)
//!
//! A bridge is any run of `T_BRIDGE` tiles, so roads that cross the water
//! askew come out in steps. The steps are cut off: a water tile in the crook
//! of two bridge tiles is half decked over, and the rail runs straight along
//! the cut.
use super::*;
use crate::tex::{TEX_DECK_X, TEX_DECK_Y, TEX_RFLAG};
use crate::world::{R_CHINA, R_ROME, R_TROPICS};

/// a stretch of a bridge's edge over open water, from corner to corner of a
/// tile (0 top, 1 right, 2 bottom, 3 left), and whether it is on the near
/// side, the far, or runs straight up the screen
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Near,
    Far,
    Along,
}
type Edge = (usize, usize, Side);

/// how high a rail stands, in pixels
const RAIL: f32 = 13.0;

#[derive(Clone, Copy, PartialEq)]
enum Make {
    Timber,
    Rope,
    Lacquer,
    Stone,
}

impl Game {
    fn bridge(&self, x: i32, y: i32) -> bool {
        inb(x, y) && self.map.t[idx(x, y)] == T_BRIDGE
    }
    fn open_water(&self, x: i32, y: i32) -> bool {
        inb(x, y) && self.map.t[idx(x, y)] == T_WATER
    }
    fn bridge_make(&self, x: i32, y: i32) -> Make {
        match self.map.realm(x, y) {
            R_CHINA => Make::Lacquer,
            R_ROME => Make::Stone,
            R_TROPICS => Make::Rope,
            _ => Make::Timber,
        }
    }

    fn crook(&self, x: i32, y: i32) -> Option<usize> {
        self.map.crook(x, y)
    }

    /// The edges of a tile of a bridge, or of a crook's cut.
    fn bridge_edges(&self, x: i32, y: i32) -> Vec<Edge> {
        // side k of a tile runs from corner k to k+1: -y, +x, +y, -x
        const TO: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        let side = |k: usize| {
            if k == 1 || k == 2 {
                Side::Near
            } else {
                Side::Far
            }
        };
        if self.bridge(x, y) {
            return (0..4)
                .filter(|&k| {
                    let (nx, ny) = (x + TO[k].0, y + TO[k].1);
                    self.open_water(nx, ny) && self.crook(nx, ny).is_none()
                })
                .map(|k| (k, (k + 1) % 4, side(k)))
                .collect();
        }
        match self.crook(x, y) {
            // (what is left of a tile between three is open to the fourth)
            Some(4) => (0..4)
                .filter(|&k| self.open_water(x + TO[k].0, y + TO[k].1))
                .map(|k| (k, (k + 1) % 4, side(k)))
                .collect(),
            Some(k) => {
                let side = [Side::Near, Side::Along, Side::Far, Side::Along][k];
                vec![((k + 3) % 4, (k + 1) % 4, side)]
            }
            None => vec![],
        }
    }

    /// The boards of a bridge lie across it: which way that is here.
    pub(super) fn deck_tex(&self, x: i32, y: i32) -> u32 {
        if self.bridge_make(x, y) == Make::Stone {
            return TEX_RFLAG;
        }
        // (told by the whole stretch about, so it does not change at a step)
        let run = |dx: i32, dy: i32| {
            (1..5)
                .take_while(|&n| self.bridge(x + dx * n, y + dy * n))
                .count() as i32
        };
        let mut lean = 0;
        for v in -2..=2 {
            for u in -2..=2 {
                if self.bridge(x + u, y + v) {
                    lean += self.bridge(x + u + 1, y + v) as i32;
                    lean -= self.bridge(x + u, y + v + 1) as i32;
                }
            }
        }
        lean += run(1, 0) + run(-1, 0) - run(0, 1) - run(0, -1);
        if lean > 0 {
            TEX_DECK_Y
        } else {
            TEX_DECK_X
        }
    }

    /// Everything of the bridges that lies on the ground's own picture: what
    /// holds them up and its shadow, the cut corners, the kerbs, and the
    /// rails on the far side.
    pub(super) fn bridges_ground(&self, c: &mut Canvas, s0: i32, s1: i32, d0: i32, d1: i32) {
        let z = self.zoom;
        let mut tiles = vec![];
        for s in s0..=s1 {
            for d in d0..=d1 {
                if (s + d) & 1 != 0 {
                    continue;
                }
                let (x, y) = ((s + d) / 2, (s - d) / 2);
                if inb(x, y)
                    && matches!(self.map.t[idx(x, y)], T_BRIDGE | T_WATER)
                    && self.seen(x, y)
                {
                    let e = self.bridge_edges(x, y);
                    let cut = self.crook(x, y);
                    if !e.is_empty() || cut.is_some() {
                        tiles.push((x, y, e, cut));
                    }
                }
            }
        }
        if tiles.is_empty() {
            return;
        }
        let ink = self.pix.max(z);
        let corners = |x: i32, y: i32| {
            let (sx, sy) = self.to_screen(x as f32, y as f32);
            self.diamond(sx, sy, &self.map.corners(x, y))
        };
        c.outline(0, 0.0);
        // the shade under it on the water
        for (x, y, e, _) in &tiles {
            let p = corners(*x, *y);
            for &(a, b, side) in e.iter().filter(|e| e.2 != Side::Far) {
                let (a, b) = (p[a], p[b]);
                let w = if side == Side::Near { 0.0 } else { 6.0 * z };
                for (deep, col) in [(27.0, 0x04101850u32), (19.0, 0x04101870)] {
                    c.fill(col);
                    c.poly(&[a, b, (b.0 - w, b.1 + deep * z), (a.0 - w, a.1 + deep * z)]);
                }
            }
        }
        for (x, y, e, _) in &tiles {
            let p = corners(*x, *y);
            for &(a, b, _) in e.iter().filter(|e| e.2 == Side::Near) {
                self.bridge_side(c, self.bridge_make(*x, *y), p[a], p[b], z);
            }
        }
        c.outline(0, 0.0);
        for (x, y, _, cut) in &tiles {
            let Some(k) = *cut else { continue };
            let p = corners(*x, *y);
            // (laid as the bridge beside it is)
            let by = [(0, -1), (1, 0), (0, 1), (-1, 0)]
                .into_iter()
                .map(|(dx, dy)| (x + dx, y + dy))
                .find(|&(x, y)| self.bridge(x, y))
                .unwrap_or((*x, *y));
            self.pat(c, self.deck_tex(by.0, by.1), 0.0);
            if k == 4 {
                c.poly(&p);
            } else {
                c.poly(&[p[(k + 3) % 4], p[k], p[(k + 1) % 4]]);
            }
        }
        for (x, y, e, _) in &tiles {
            let p = corners(*x, *y);
            let make = self.bridge_make(*x, *y);
            let (lit, dark) = match make {
                Make::Timber => (0x8a6844ff, 0x33221480),
                Make::Rope => (0xa08a54ff, 0x40301880),
                Make::Lacquer => (0xa83a28ff, 0x40140c80),
                Make::Stone => (0xcfc3a8ff, 0x5a503c80),
            };
            for &(a, b, side) in e {
                // the kerb: a heavier board along the edge, its inner side
                // in shade
                let (a, b) = (p[a], p[b]);
                let (ix, iy) = match side {
                    Side::Near => (0.0, -2.5 * z),
                    Side::Far => (0.0, 2.5 * z),
                    Side::Along => (0.0, 0.0),
                };
                c.stroke(dark, 2.0 * ink);
                c.line(a.0 + ix, a.1 + iy, b.0 + ix, b.1 + iy);
                c.stroke(lit, 2.2 * z);
                c.line(a.0, a.1, b.0, b.1);
            }
        }
        for (x, y, e, _) in &tiles {
            let p = corners(*x, *y);
            for &(a, b, _) in e.iter().filter(|e| e.2 != Side::Near) {
                self.bridge_rail(c, self.bridge_make(*x, *y), p[a], p[b], z);
            }
        }
        c.outline(0, 0.0);
    }

    /// Has this tile a rail on the near side, to be drawn in front of whoever
    /// is on it?
    pub(super) fn near_rail(&self, x: i32, y: i32) -> bool {
        matches!(self.map.t[idx(x, y)], T_BRIDGE | T_WATER)
            && self.bridge_edges(x, y).iter().any(|e| e.2 == Side::Near)
    }
    pub(super) fn bridge_front(&self, c: &mut Canvas, x: i32, y: i32, z: f32) {
        let (sx, sy) = self.to_screen(x as f32, y as f32);
        let p = self.diamond(sx, sy, &self.map.corners(x, y));
        let make = self.bridge_make(x, y);
        for (a, b, side) in self.bridge_edges(x, y) {
            if side == Side::Near {
                self.bridge_rail(c, make, p[a], p[b], z);
            }
        }
        c.outline(INK, self.pix.max(z));
    }

    /// What is seen of a bridge from the side, below its edge.
    fn bridge_side(&self, c: &mut Canvas, make: Make, a: (f32, f32), b: (f32, f32), z: f32) {
        let ink = self.pix.max(z);
        let at = |u: f32, h: f32| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u + h * z);
        // (the side that faces the light is the lighter)
        let k = if b.1 < a.1 { 1.0 } else { 0.78 };
        if make == Make::Stone {
            let deep = 17.0;
            c.outline(0, 0.0);
            c.fill(shade(0x9a8e74ff, k));
            c.poly(&[at(0.0, 0.0), at(1.0, 0.0), at(1.0, deep), at(0.0, deep)]);
            // the arch, and the ring of stones round it
            let mut arch = vec![at(0.14, deep)];
            for j in 0..=10 {
                let t = j as f32 / 10.0 * std::f32::consts::PI;
                arch.push(at(0.5 - t.cos() * 0.36, 13.0 - t.sin() * 8.5));
            }
            arch.push(at(0.86, deep));
            c.fill(0x081014f0);
            c.poly(&arch);
            c.stroke(shade(0xd8ccb0ff, k), 1.6 * ink);
            for w in arch[1..arch.len() - 1].windows(2) {
                c.line(w[0].0, w[0].1, w[1].0, w[1].1);
            }
            c.stroke(shade(0xe4dac0ff, k), 1.4 * ink);
            let (p, q) = (at(0.0, 2.5), at(1.0, 2.5));
            c.line(p.0, p.1, q.0, q.1);
            c.stroke(0x8ab0b870, ink);
            let (p, q) = (at(0.0, deep), at(1.0, deep));
            c.line(p.0, p.1, q.0, q.1);
            return;
        }
        let (beam, lit, pile, foot) = match make {
            Make::Lacquer => (0x7a2418ff, 0xc85038ff, 0x9a968cff, 0x6a675fff),
            Make::Rope => (0x6a5630ff, 0xa08a54ff, 0x7a6640ff, 0x443820ff),
            _ => (0x4a3320ff, 0x7e5e3cff, 0x5a4028ff, 0x2c1e14ff),
        };
        // the piles, in pairs, wet at the foot, with a ring on the water
        let wide = if make == Make::Lacquer { 3.4 } else { 2.3 } * z;
        for u in [0.12f32, 0.62] {
            let (top, end) = (at(u, 5.0), at(u, 19.0));
            c.outline(INK, ink);
            c.fill(shade(pile, k));
            c.rect(top.0 - wide, top.1, wide * 2.0, end.1 - top.1);
            c.outline(0, 0.0);
            c.fill(shade(foot, k));
            c.rect(top.0 - wide, end.1 - 5.0 * z, wide * 2.0, 5.0 * z);
            c.fill(shade(lit, k));
            c.rect(top.0 - wide, top.1, wide * 0.6, 8.0 * z);
            c.stroke(0xb8d0d468, ink);
            c.ell_s(end.0, end.1, wide * 1.9, wide * 0.8);
        }
        // the beam the boards rest on, their ends showing over it
        c.outline(0, 0.0);
        c.fill(shade(beam, k));
        c.poly(&[at(0.0, 0.0), at(1.0, 0.0), at(1.0, 7.0), at(0.0, 7.0)]);
        c.stroke(shade(lit, k), ink);
        let (p, q) = (at(0.0, 3.0), at(1.0, 3.0));
        c.line(p.0, p.1, q.0, q.1);
        c.stroke(0x140c08b0, ink);
        for j in 1..8 {
            let (p, q) = (at(j as f32 / 8.0, 0.0), at(j as f32 / 8.0, 3.0));
            c.line(p.0, p.1, q.0, q.1);
        }
        let (p, q) = (at(0.0, 7.0), at(1.0, 7.0));
        c.line(p.0, p.1, q.0, q.1);
    }

    /// One tile's length of rail, from post to post.
    fn bridge_rail(&self, c: &mut Canvas, make: Make, a: (f32, f32), b: (f32, f32), z: f32) {
        let ink = self.pix.max(z);
        // (from left to right, or from the far end to the near)
        let (a, b) = if (a.0, a.1) <= (b.0, b.1) {
            (a, b)
        } else {
            (b, a)
        };
        let at = |u: f32, h: f32| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u - h * z);
        let bar = |c: &mut Canvas, u0: f32, u1: f32, h: f32, w: f32, col: u32| {
            let (p, q) = (at(u0, h), at(u1, h));
            c.stroke(INK, w * z + 2.0 * ink);
            c.line(p.0, p.1, q.0, q.1);
            c.stroke(col, w * z);
            c.line(p.0, p.1, q.0, q.1);
        };
        let post = |c: &mut Canvas, u: f32, h: f32, w: f32, col: u32, cap: u32| {
            let p = at(u, 0.0);
            c.outline(INK, ink);
            c.fill(col);
            c.rect(p.0 - w * z, p.1 - h * z, w * 2.0 * z, h * z + 1.5 * z);
            c.outline(0, 0.0);
            c.fill(shade(col, 1.3));
            c.rect(p.0 - w * z, p.1 - h * z, w * 0.7 * z, h * z);
            c.outline(INK, ink);
            c.fill(cap);
            c.rect(
                p.0 - (w + 0.7) * z,
                p.1 - (h + 1.8) * z,
                (w + 0.7) * 2.0 * z,
                2.2 * z,
            );
            c.outline(0, 0.0);
        };
        match make {
            Make::Timber => {
                bar(c, 0.0, 1.0, 5.5, 1.8, 0x6a4c30ff);
                bar(c, 0.0, 1.0, RAIL - 2.0, 2.2, 0x86643eff);
                for u in [0.0, 0.5, 1.0] {
                    post(c, u, RAIL, 1.6, 0x5e4229ff, 0x9a7a50ff);
                }
            }
            Make::Rope => {
                for (h, w) in [(6.0f32, 1.0f32), (RAIL - 1.0, 1.4)] {
                    let v: Vec<(f32, f32)> = (0..=8)
                        .map(|j| {
                            let u = j as f32 / 8.0;
                            at(u, h - (u * std::f32::consts::PI).sin() * 3.2)
                        })
                        .collect();
                    for (col, w) in [(INK, w * z + 2.0 * ink), (0xc8b078ff, w * z)] {
                        c.stroke(col, w);
                        for s in v.windows(2) {
                            c.line(s[0].0, s[0].1, s[1].0, s[1].1);
                        }
                    }
                }
                for u in [0.0, 1.0] {
                    post(c, u, RAIL + 1.0, 1.7, 0x8a7444ff, 0xc8b078ff);
                }
            }
            Make::Lacquer => {
                bar(c, 0.0, 1.0, 3.5, 1.5, 0x9a2c1eff);
                bar(c, 0.0, 1.0, RAIL - 5.0, 1.2, 0x9a2c1eff);
                bar(c, 0.0, 1.0, RAIL - 1.0, 2.3, 0xc83e2aff);
                // the fretwork between
                c.stroke(0xb83624ff, 1.3 * z);
                for u in [0.17f32, 0.33, 0.67, 0.83] {
                    let (p, q) = (at(u, 3.5), at(u, RAIL - 5.0));
                    c.line(p.0, p.1, q.0, q.1);
                }
                for u in [0.0, 0.5, 1.0] {
                    post(c, u, RAIL + 1.0, 1.7, 0xb03020ff, 0xe0b040ff);
                }
            }
            Make::Stone => {
                // a parapet: solid, with a coping
                let h = RAIL - 3.0;
                c.outline(INK, ink);
                c.fill(0xa89c82ff);
                c.poly(&[at(0.0, 0.0), at(1.0, 0.0), at(1.0, h), at(0.0, h)]);
                c.outline(0, 0.0);
                c.stroke(0x6a604a90, ink);
                for (u, h0, h1) in [(0.33f32, 0.0f32, 5.0f32), (0.7, 0.0, 5.0), (0.5, 5.0, 10.0)] {
                    let (p, q) = (at(u, h0), at(u, h1));
                    c.line(p.0, p.1, q.0, q.1);
                }
                let (p, q) = (at(0.0, 5.0), at(1.0, 5.0));
                c.line(p.0, p.1, q.0, q.1);
                bar(c, 0.0, 1.0, h + 0.5, 2.6, 0xd8ccb0ff);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three tiles across, a step, three more.
    fn stepped() -> Game {
        let mut g = Game::new(1997);
        let (x, y) = (60, 60);
        for v in -6..=6 {
            for u in -6..=6 {
                g.map.t[idx(x + u, y + v)] = T_WATER;
            }
        }
        for u in 0..3 {
            g.map.t[idx(x - 3 + u, y)] = T_BRIDGE;
            g.map.t[idx(x - 1 + u, y + 1)] = T_BRIDGE;
        }
        g
    }

    #[test]
    fn a_step_in_a_bridge_is_cut_off_on_either_side() {
        let g = stepped();
        let (x, y) = (60, 60);
        // the crooks: under the first run's end, over the second's beginning
        assert_eq!(g.crook(x - 2, y + 1), Some(1));
        assert_eq!(g.crook(x, y), Some(3));
        assert_eq!(g.crook(x + 3, y), None);
        assert_eq!(g.bridge_edges(x, y).len(), 1);
        // a tile in the run has a rail on either side, and none at the crook
        assert_eq!(g.bridge_edges(x - 3, y).len(), 3, "its end is open too");
        assert_eq!(g.bridge_edges(x - 2, y).len(), 1);
        assert!(g.near_rail(x - 3, y) && !g.near_rail(x - 2, y));
        // the boards lie across the way, all along it
        for u in 0..3 {
            assert_eq!(g.deck_tex(x - 3 + u, y), TEX_DECK_Y);
            assert_eq!(g.deck_tex(x - 1 + u, y + 1), TEX_DECK_Y);
        }
    }
}
