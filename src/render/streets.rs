//! What the children in the street have in hand (`game/streets.rs`): a hoop
//! bowled along before one, and a kite, of the sort that is flown there.
use super::*;
use crate::game::streets::Play;
use std::f32::consts::{PI, TAU};

/// A child of the same people as `of`: a frock, or a shirt and breeches, bare
/// feet, and nothing in hand.
pub(super) fn child_look(of: &Look, e: &Ent, dark: bool) -> Look {
    let girl = e.look % 2 == 0;
    let mut l = Look::human(of.skin, e.dress[0], 0x5c4a38ff);
    l.role = 1;
    l.scale = 100;
    l.female = girl;
    l.robe = girl;
    l.long_hair = girl;
    l.ears = of.ears;
    l.boots = shade(of.skin, 0.92);
    // (a fair one where people are fair)
    l.hair = match (of.ears, dark) {
        (true, _) => of.hair,
        (_, true) => 0x1c1410ff,
        _ => e.dress[1],
    };
    l
}

impl Game {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn play_with(
        &self,
        c: &mut Canvas,
        e: &Ent,
        (what, kind): (Play, u8),
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
    ) {
        let px = self.pix.max(z);
        if what == Play::Hoop {
            // before her, upright, along the way she goes
            let (dx, dy) = DIRS[(e.dir8 & 7) as usize];
            let (u, v) = ((dx - dy) as f32, (dx + dy) as f32 * 0.5);
            let l = u.hypot(v).max(0.1);
            let hop = if e.path.is_empty() {
                0.0
            } else {
                (t * 9.0).sin().abs() * 2.0
            };
            let (x, y) = (
                sx + u / l * 17.0 * z,
                sy + v / l * 11.0 * z - (11.0 + hop) * z,
            );
            // (seen edge on, when it goes up or down the screen)
            let (rx, ry) = ((3.5 + 7.5 * (u / l).abs()) * z, 11.0 * z);
            let at = |k: i32| {
                let a = k as f32 / 20.0 * TAU;
                (x + a.cos() * rx, y + a.sin() * ry)
            };
            c.outline(0, 0.0);
            for (w, col) in [(3.4, INK), (1.8, 0xb07c40ff)] {
                c.stroke(col, w * px);
                for k in 0..20 {
                    let (p, q) = (at(k), at(k + 1));
                    c.line(p.0, p.1, q.0, q.1);
                }
            }
            // a chalk mark on it, so that one sees it turn; and the stick
            let p = at(((t * 1.6).fract() * 20.0) as i32);
            c.fill(0xf4ecd4ff);
            c.ell(p.0, p.1, 1.6 * z, 1.6 * z);
            c.stroke(0x6c4828ff, 1.8 * px);
            c.line(
                sx + u / l * 6.0 * z,
                sy - 17.0 * z,
                x - u / l * 4.0 * z,
                y - 7.0 * z,
            );
            return;
        }
        // the kite: high up and off to one side, where the wind has it
        let own = e.id as f32;
        let gust = (t * 0.5 + own).sin() + 0.5 * (t * 1.3).sin();
        let kx = sx + (62.0 + 11.0 * gust) * z;
        let ky = sy - (98.0 + 8.0 * (t * 0.8 + own).cos()) * z;
        let lean = 0.35 + 0.16 * gust;
        let hand = (sx + 5.0 * z, sy - 20.0 * z);
        // the string sags
        c.outline(0, 0.0);
        c.stroke(0xe8e0ccb0, 0.8 * px);
        let mut p = hand;
        for k in 1..=10 {
            let u = k as f32 / 10.0;
            let q = (
                hand.0 + (kx - hand.0) * u,
                hand.1 + (ky - hand.1) * u + (u * PI).sin() * 15.0 * z,
            );
            c.line(p.0, p.1, q.0, q.1);
            p = q;
        }
        let at = |u: f32, v: f32| {
            (
                kx + (u * lean.cos() - v * lean.sin()) * z,
                ky + (u * lean.sin() + v * lean.cos()) * z,
            )
        };
        let (cols, bows): ([u32; 3], usize) = match kind {
            1 => ([0xd03028ff, 0xf0c040ff, 0x2c8c5cff], 7),
            2 => ([0x2c9c5cff, 0xf0b030ff, 0xd84430ff], 4),
            3 => ([0xe8ecffff, 0xa8c0f0ff, 0x7c8cd0ff], 5),
            _ => ([0xb83c30ff, 0xe8dcc0ff, 0x3c6494ff], 5),
        };
        let tail = |k: usize| {
            let k = k as f32;
            let w = (t * 3.4 - k * 0.8 + own).sin() * (1.0 + k * 0.9);
            at(w, 15.0 + k * 6.0)
        };
        c.stroke(with_a(INK, 0.8), 1.2 * px);
        for k in 0..bows {
            let (p, q) = (tail(k), tail(k + 1));
            c.line(p.0, p.1, q.0, q.1);
        }
        c.outline(INK, px * 0.8);
        for k in 1..=bows {
            let p = tail(k);
            c.fill(cols[k % 3]);
            if kind == 1 {
                // (a dragon is all tail)
                let r = (6.6 - k as f32 * 0.6) * z;
                c.ell(p.0, p.1, r, r);
            } else {
                let (r, s) = (3.0 * z, 2.1 * z);
                c.poly(&[(p.0 - r, p.1 - s), (p.0, p.1), (p.0 - r, p.1 + s)]);
                c.poly(&[(p.0 + r, p.1 - s), (p.0 + r, p.1 + s), (p.0, p.1)]);
            }
        }
        c.outline(INK, px);
        match kind {
            // a dragon's head, with its whiskers and its two round eyes
            1 => {
                c.fill(cols[1]);
                for s in [-1.0, 1.0] {
                    c.poly(&[at(s * 8.0, -12.0), at(s * 13.0, -20.0), at(s * 4.0, -13.0)]);
                }
                c.fill(cols[0]);
                c.poly(&[
                    at(-11.0, -8.0),
                    at(-6.0, -13.0),
                    at(6.0, -13.0),
                    at(11.0, -8.0),
                    at(9.0, 6.0),
                    at(0.0, 13.0),
                    at(-9.0, 6.0),
                ]);
                c.fill(cols[1]);
                c.poly(&[at(-7.0, 3.0), at(7.0, 3.0), at(0.0, 11.0)]);
                for u in [-5.0, 5.0] {
                    let p = at(u, -4.0);
                    c.outline(INK, px);
                    c.fill(0xf8f4e8ff);
                    c.ell(p.0, p.1, 3.4 * z, 3.4 * z);
                    c.outline(0, 0.0);
                    c.fill(INK);
                    c.ell(p.0, p.1, 1.5 * z, 1.5 * z);
                }
                c.stroke(cols[1], px);
                for s in [-1.0, 1.0] {
                    let w = (t * 4.0).sin() * 2.0;
                    let (p, q) = (at(s * 7.0, 5.0), at(s * 19.0, 9.0 + w));
                    c.line(p.0, p.1, q.0, q.1);
                }
            }
            // a parrot, that beats its wings
            2 => {
                let f = (t * 5.0).sin() * 3.0;
                for s in [-1.0, 1.0] {
                    let (a, b) = (at(s * 22.0, -12.0 + f), at(s * 17.0, f * 0.5));
                    c.fill(cols[0]);
                    c.poly(&[at(0.0, -8.0), a, b, at(0.0, 6.0)]);
                    c.fill(cols[1]);
                    c.poly(&[a, b, at(s * 13.0, -5.0)]);
                }
                c.fill(cols[2]);
                c.poly(&[
                    at(-5.0, -10.0),
                    at(5.0, -10.0),
                    at(4.0, 9.0),
                    at(0.0, 15.0),
                    at(-4.0, 9.0),
                ]);
                let h = at(0.0, -13.0);
                c.ell(h.0, h.1, 5.0 * z, 5.0 * z);
                c.fill(0xf4ecd4ff);
                c.poly(&[at(1.0, -15.0), at(8.0, -12.0), at(1.0, -10.0)]);
            }
            // a star of eight points, that has a light in it
            3 => {
                c.outline(0, 0.0);
                c.alpha(0.5);
                c.glow(kx, ky, 26.0 * z, 0x8098f0ff);
                c.alpha(1.0);
                c.fill(cols[0]);
                for k in 0..8 {
                    let a = k as f32 / 8.0 * TAU + 0.2;
                    let r = [18.0, 12.0][k % 2];
                    let side = |d: f32| at((a + d).cos() * 6.0, (a + d).sin() * 6.0);
                    c.outline(INK, px);
                    c.poly(&[side(-0.5), at(a.cos() * r, a.sin() * r), side(0.5)]);
                }
                c.outline(0, 0.0);
                c.ell(kx, ky, 7.0 * z, 7.0 * z);
                c.fill(cols[1]);
                c.ell(kx, ky, 4.4 * z, 4.4 * z);
            }
            // a plain one, of somebody's old shirt; and a patch
            _ => {
                let (n, s) = (at(0.0, -17.0), at(0.0, 15.0));
                let (w, o, m) = (at(-12.0, -4.0), at(12.0, -4.0), at(0.0, -4.0));
                for (k, v) in [[n, o, m], [o, s, m], [s, w, m], [w, n, m]]
                    .iter()
                    .enumerate()
                {
                    c.fill(cols[k % 2]);
                    c.poly(v);
                }
                c.outline(0, 0.0);
                c.stroke(0x5c4028ff, px);
                c.line(n.0, n.1, s.0, s.1);
                c.line(w.0, w.1, o.0, o.1);
                c.fill(cols[2]);
                c.poly(&[at(2.0, 0.0), at(6.0, 0.0), at(6.0, 4.0), at(2.0, 4.0)]);
            }
        }
        c.outline(0, 0.0);
    }
}
