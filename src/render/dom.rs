//! Drawing Maidenburg's cathedral towers, and its colours: two square
//! towers of pale stone side by side, storey over storey of tall windows
//! growing taller toward the top, a gallery with pinnacles round it, and an
//! eight-sided spire of stone set with crockets on each. They are far taller
//! than anything else in the North, so they are drawn whole, from their
//! front tile, even when that is off the bottom of the view.

use super::*;
use std::f32::consts::TAU;

/// the cathedral's stone, and the slate of its nave
pub(super) const DOM: u32 = 0xb8ab94ff;
pub(super) const DOM_SLATE: u32 = 0x4c5a6cff;
/// the fortress's tiles, and the green it flies
pub(super) const TILES: u32 = 0x9a4630ff;
pub(super) const GREEN: u32 = 0x2f7a44ff;

/// how high the square of a tower goes, and its spire over that
const BODY: f32 = 232.0;
const SPIRE: f32 = 112.0;

impl Game {
    /// Towers whose front tile lies below the rows drawn (`s1`), but which
    /// reach up into the view.
    pub(super) fn dom_below(
        &self,
        c: &mut Canvas,
        s1: i32,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        for &(x, y, n) in &self.map.spires {
            let (fx, fy) = (x + n - 1, y + n - 1);
            if fx + fy > s1 && fx + fy < s1 + 24 && self.seen(fx, fy) {
                let (sx, sy) = self.scr_h(fx as f32, fy as f32, self.map.surface(fx, fy));
                self.dom_tower(c, (x, y, n), sx, sy, z, lights);
            }
        }
    }

    /// One tile of a cathedral tower: nothing, but for its front tile, where
    /// it is drawn whole. True if the tile is one of theirs.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn dom_tile(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) -> bool {
        let here = |&&(tx, ty, n): &&(i32, i32, i32)| {
            (tx..tx + n).contains(&x) && (ty..ty + n).contains(&y)
        };
        let Some(&(tx, ty, n)) = self.map.spires.iter().find(here) else {
            return false;
        };
        if (x, y) == (tx + n - 1, ty + n - 1) {
            self.dom_tower(c, (tx, ty, n), sx, sy, z, lights);
        }
        true
    }

    fn dom_tower(
        &self,
        c: &mut Canvas,
        (tx, ty, n): (i32, i32, i32),
        sx: f32,
        sy: f32,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let half = n as f32 * 32.0 * z;
        if sx < -half || sx > self.w + half || sy - (BODY + SPIRE + 40.0) * z > self.h {
            return;
        }
        // (it thins when it stands before the player)
        let p = &self.ents[0];
        let (px, py) = self.scr_h(p.x, p.y, p.anim.vz);
        let before = p.x < (tx + n) as f32 && p.y < (ty + n) as f32;
        let hides = before && (px - sx).abs() < half && py > sy - (BODY + 40.0) * z;
        if hides {
            c.alpha(0.3);
        }
        let ink = self.pix.max(z);
        let night = self.view_light().0 > 0.18;
        // the bottom corner, and points on the two faces one sees: `s` along
        // them from the left, `h` up, `d` stood out
        let (bx, by) = (sx, sy + 16.0 * z);
        let left = move |s: f32, h: f32, d: f32| {
            let u = (1.0 - s) * half;
            (bx - u - d * z, by - u * 0.5 - h * z + d * 0.5 * z)
        };
        let right = move |s: f32, h: f32, d: f32| {
            let u = s * half;
            (bx + u + d * z, by - u * 0.5 - h * z + d * 0.5 * z)
        };
        type Face<'a> = &'a dyn Fn(f32, f32, f32) -> (f32, f32);
        let faces: [(Face, f32, bool); 2] = [(&left, 1.0, false), (&right, 0.74, true)];
        // storeys: from, to, how many windows across
        const FLOORS: [(f32, f32, i32); 5] = [
            (0.0, 46.0, 1),
            (46.0, 88.0, 2),
            (88.0, 132.0, 2),
            (132.0, 180.0, 2),
            (180.0, BODY, 2),
        ];
        for (k, &(f, lit, on_right)) in faces.iter().enumerate() {
            let quad = |s0: f32, s1: f32, h0: f32, h1: f32, d: f32| {
                [f(s0, h0, d), f(s1, h0, d), f(s1, h1, d), f(s0, h1, d)]
            };
            c.outline(INK, ink);
            c.fill(shade(DOM, lit));
            c.poly(&quad(0.0, 1.0, 0.0, BODY, 0.0));
            c.outline(0, 0.0);
            c.alpha(if hides { 0.12 } else { 0.4 });
            self.face_pat(c, TEX_ASHLAR, on_right);
            c.poly(&quad(0.0, 1.0, 0.0, BODY, 0.0));
            c.alpha(if hides { 0.3 } else { 1.0 });
            // rain-dark at the foot, sun on the top of it
            c.fill(0x1a180c30);
            c.poly(&quad(0.0, 1.0, 0.0, 26.0, 0.0));
            c.fill(0xfff0c818);
            c.poly(&quad(0.0, 1.0, 150.0, BODY, 0.0));
            for (row, &(h0, h1, across)) in FLOORS.iter().enumerate() {
                for w in 0..across {
                    let mid = (w as f32 + 0.5) / across as f32;
                    let mid = 0.5 + (mid - 0.5) * 0.92;
                    let r = if across == 1 {
                        0.17
                    } else {
                        0.1 + row as f32 * 0.006
                    };
                    let (a, b) = (h0 + 8.0, h1 - 7.0);
                    // a pointed arch from `a` to `b`, `r` to each side
                    let arch = |g: f32| -> Vec<(f32, f32)> {
                        let spring = b - (b - a) * 0.34;
                        let mut v = vec![
                            f(mid - r - g * 0.5, a - g * 8.0, 0.0),
                            f(mid + r + g * 0.5, a - g * 8.0, 0.0),
                        ];
                        for j in 0..=5 {
                            let t = j as f32 / 5.0 * std::f32::consts::FRAC_PI_2;
                            v.push(f(
                                mid + (r + g * 0.5) * t.cos().powf(0.7),
                                spring + (b - spring + g * 30.0) * t.sin(),
                                0.0,
                            ));
                        }
                        for j in (0..5).rev() {
                            let t = j as f32 / 5.0 * std::f32::consts::FRAC_PI_2;
                            v.push(f(
                                mid - (r + g * 0.5) * t.cos().powf(0.7),
                                spring + (b - spring + g * 30.0) * t.sin(),
                                0.0,
                            ));
                        }
                        v
                    };
                    c.fill(shade(DOM, lit * 1.22));
                    c.poly(&arch(0.07));
                    let on = night && h2(tx + row as i32 * 5, ty + w, k as i32) > 0.3;
                    c.fill(if on {
                        0xe8b458ff
                    } else {
                        shade(0x28303cff, 0.7 + lit * 0.4)
                    });
                    c.poly(&arch(0.0));
                    // its mullion and the light of tracery in its head
                    c.stroke(shade(DOM, lit * 0.95), ink);
                    let (q0, q1) = (f(mid, a, 0.0), f(mid, b - 6.0, 0.0));
                    c.line(q0.0, q0.1, q1.0, q1.1);
                    let e = f(mid, b - (b - a) * 0.24, 0.0);
                    c.fill(shade(DOM, lit * 0.95));
                    c.ell(e.0, e.1, 2.0 * z, 2.2 * z);
                    if on {
                        lights.push((e.0, e.1, 26.0, 0xffb050ff));
                    } else if row == 0 && k == 0 {
                        // (a door in the foot of it, bound with iron)
                        c.fill(0x4a3020ff);
                        c.poly(&quad(mid - r, mid + r, 0.0, (b - a) * 0.45, 0.0));
                    }
                }
                // the string course over it
                c.outline(INK, ink * 0.6);
                c.fill(shade(DOM, lit * 1.15));
                c.poly(&quad(-0.01, 1.01, h1 - 3.0, h1, 2.0));
                c.outline(0, 0.0);
            }
            // buttresses at the corners, stepping back as they go up
            for (s0, s1) in [(0.0f32, 0.1f32), (0.9, 1.0)] {
                for (h0, h1, d) in [
                    (0.0f32, 88.0f32, 4.5f32),
                    (88.0, 180.0, 3.0),
                    (180.0, BODY, 1.5),
                ] {
                    c.outline(INK, ink * 0.6);
                    c.fill(shade(DOM, lit * 1.06));
                    c.poly(&quad(s0, s1, h0, h1, d));
                    c.fill(shade(DOM, lit * 1.3));
                    c.poly(&quad(s0, s1, h1 - 4.0, h1, d));
                }
            }
            c.outline(0, 0.0);
        }
        // ---- the gallery: its floor, a rail of quatrefoils, pinnacles
        let top = |s: f32, r: f32, h: f32| {
            // round the square's rim: s 0..4 from the left corner by the front
            let (u, v) = match s as i32 {
                0 => (-1.0 + (s - 0.0), s),
                1 => (s - 1.0, 1.0 - (s - 1.0)),
                2 => (1.0 - (s - 2.0), -(s - 2.0)),
                _ => (-(s - 3.0), -1.0 + (s - 3.0)),
            };
            let cy = by - half * 0.5;
            (bx + u * half * r, cy + v * half * 0.5 * r - h * z)
        };
        c.outline(INK, ink);
        c.fill(shade(DOM, 0.8));
        c.poly(&[
            top(0.0, 1.04, BODY),
            top(1.0, 1.04, BODY),
            top(2.0, 1.04, BODY),
            top(3.0, 1.04, BODY),
        ]);
        let rail = |c: &mut Canvas, from: f32, to: f32, lit: f32| {
            c.outline(INK, ink * 0.6);
            c.fill(shade(DOM, lit));
            c.poly(&[
                top(from, 1.04, BODY),
                top(to, 1.04, BODY),
                top(to, 1.04, BODY + 11.0),
                top(from, 1.04, BODY + 11.0),
            ]);
            c.outline(0, 0.0);
            c.fill(shade(DOM, lit * 0.45));
            for j in 0..6 {
                let (x, y) = top(
                    from + (to - from) * (j as f32 + 0.5) / 6.0,
                    1.04,
                    BODY + 5.5,
                );
                c.ell(x, y, 2.6 * z, 2.8 * z);
            }
        };
        let needle = |c: &mut Canvas, (x, y): (f32, f32), h: f32, r: f32| {
            c.outline(INK, ink * 0.7);
            c.fill(shade(DOM, 1.08));
            c.poly(&[(x - r * z, y), (x, y + r * 0.5 * z), (x, y - h * z)]);
            c.fill(shade(DOM, 0.7));
            c.poly(&[(x, y + r * 0.5 * z), (x + r * z, y), (x, y - h * z)]);
            c.outline(0, 0.0);
            c.fill(0xd8a838ff);
            c.ell(x, y - h * z, 1.3 * z, 1.3 * z);
        };
        rail(c, 2.0, 2.999, 0.62);
        rail(c, 3.0, 3.999, 0.62);
        needle(c, top(2.0, 1.0, BODY), 36.0, 5.0);
        needle(c, top(3.0, 1.0, BODY), 36.0, 5.0);

        // ---- the spire: eight sides, the near ones seen, crockets up them
        let (cx, cy) = (bx, by - half * 0.5 - BODY * z);
        let r = half * 0.72;
        let tip = (cx, cy - SPIRE * z);
        let rim = |k: i32, t: f32| {
            let a = (k as f32 + 0.5) / 8.0 * TAU;
            (
                cx + r * (1.0 - t) * a.cos(),
                cy + r * 0.5 * (1.0 - t) * a.sin() - (SPIRE * t) * z,
            )
        };
        for (k, lit) in [(-1, 0.62f32), (0, 0.7), (1, 0.86), (2, 1.04), (3, 1.14)] {
            c.outline(INK, ink * 0.7);
            c.fill(shade(DOM, lit * 0.94));
            c.poly(&[rim(k, 0.0), rim(k + 1, 0.0), tip]);
            c.outline(0, 0.0);
            // openings in the lower part of each side
            for (t, s) in [(0.12f32, 0.24f32), (0.34, 0.2), (0.54, 0.15)] {
                let (a, b) = (rim(k, t), rim(k + 1, t));
                let (p, q) = (rim(k, t + 0.13), rim(k + 1, t + 0.13));
                let mix = |a: (f32, f32), b: (f32, f32), t: f32| {
                    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
                };
                c.fill(shade(0x30343cff, 0.6 + lit * 0.4));
                c.poly(&[mix(a, b, 0.5 - s), mix(a, b, 0.5 + s), mix(p, q, 0.5)]);
            }
        }
        for k in 0..5 {
            for j in 1..8 {
                let (x, y) = rim(k, j as f32 / 8.5);
                c.fill(shade(DOM, 1.2));
                c.ell(x, y, 1.7 * z, 1.5 * z);
            }
        }
        // (snow lies on the ledges of it in the North's winter)
        if self.snowy(tx, ty) {
            c.fill(0xeef2f8d0);
            for t in [0.02f32, 0.3, 0.52] {
                for k in 0..4 {
                    let (a, b) = (rim(k, t), rim(k + 1, t));
                    c.poly(&[a, b, (b.0, b.1 - 3.0 * z), (a.0, a.1 - 3.0 * z)]);
                }
            }
        }
        // the finial: a cross flower, gilded
        c.fill(0xe0b040ff);
        c.ell(tip.0, tip.1, 2.6 * z, 2.6 * z);
        c.stroke(0xe0b040ff, 1.6 * ink);
        c.line(tip.0, tip.1, tip.0, tip.1 - 14.0 * z);
        c.line(
            tip.0 - 4.5 * z,
            tip.1 - 9.0 * z,
            tip.0 + 4.5 * z,
            tip.1 - 9.0 * z,
        );

        rail(c, 0.0, 0.999, 1.05);
        rail(c, 1.0, 1.999, 0.78);
        needle(c, top(0.0, 1.0, BODY), 40.0, 5.5);
        needle(c, top(1.9999, 1.0, BODY), 40.0, 5.5);
        needle(c, top(1.0, 1.0, BODY), 44.0, 6.0);
        if hides {
            c.alpha(1.0);
        }
    }
}
