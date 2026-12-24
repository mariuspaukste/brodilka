//! The Night of Lamps (`game/feast.rs`): the lamps on the river, and the
//! rockets over it. A lamp is one small picture and a light; a rocket is some
//! dozens of points of light, laid on after the dark is, as stars are.
use super::*;
use crate::game::feast::{Shell, FALL, RISE};

/// what a rocket breaks into: as it breaks, and as it falls
const HUES: [(u32, u32); 6] = [
    (0xff5040ff, 0xffb060ff),
    (0xffd860ff, 0xff8830ff),
    (0x60d8ffff, 0x5068ffff),
    (0x78ff88ff, 0xf0ff90ff),
    (0xff78d0ff, 0xb060ffff),
    (0xffffffff, 0xffd870ff),
];

impl Game {
    /// The lamps on the water, under everything that stands.
    pub(super) fn feast_water(
        &self,
        c: &mut Canvas,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        if !self.at_feast() {
            return;
        }
        let Some(id) = self.sprites.props else {
            return;
        };
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        let mut glints = self.glints.borrow_mut();
        c.outline(0, 0.0);
        for (n, (x, y)) in self.lamps_ashore().enumerate() {
            let at = self.map.surface(x.round() as i32, y.round() as i32);
            let (sx, sy) = self.scr_h(x, y, at);
            if sx < -40.0 || sx > self.w + 40.0 || sy < -40.0 || sy > self.h + 40.0 {
                continue;
            }
            c.sprite(id, bake::P_FEAST, fw, fh, ax, ay, sx, sy, z, 0);
            if n % 2 == 0 {
                lights.push((sx, sy - 12.0 * z, 72.0, 0xffa850ff));
            }
        }
        for (n, (x, y, k, sort)) in self.lamps_afloat().into_iter().enumerate() {
            let at = self.map.surface(x.round() as i32, y.round() as i32);
            let (sx, sy) = self.scr_h(x, y, at);
            if sx < -40.0 || sx > self.w + 40.0 || sy < -40.0 || sy > self.h + 40.0 {
                continue;
            }
            let bob = (t * 1.7 + n as f32 * 1.3).sin() * 0.8 * z;
            // the ring that it makes
            c.stroke(with_a(0xffd8a0ff, 0.22 * k), self.pix.max(z * 0.7));
            c.ell_s(sx, sy + z, 9.0 * z, 4.0 * z);
            c.alpha(k);
            c.sprite(id, bake::P_FEAST + sort, fw, fh, ax, ay, sx, sy + bob, z, 0);
            c.alpha(1.0);
            let col = if sort == 0 { 0xffa848ff } else { 0xff88a0ff };
            lights.push((sx, sy + bob - 6.0 * z, 30.0 * k, col));
            glints.push((sx, sy + 4.0 * z, 15.0, col, 0.7 * k));
        }
    }

    /// Where a shell breaks upon the screen.
    fn shell_at(&self, s: &Shell, (x, y): (f32, f32), z: f32) -> (f32, f32, f32, f32) {
        let at = self.map.surface(x as i32, y as i32);
        let (x, y) = self.scr_h(x, y, at);
        (x, y - 20.0 * z, x + s.aside * z, y - s.up * z)
    }

    /// The light of them, on the river and on all who are looking up.
    pub(super) fn feast_flash(&self, z: f32, lights: &mut Vec<(f32, f32, f32, u32)>) {
        let Some(from) = self.rockets_from() else {
            return;
        };
        for s in self.shells() {
            let u = s.t - RISE;
            if u < 0.0 {
                continue;
            }
            let k = (u * 12.0).min(1.0) * (1.0 - u / FALL).max(0.0).powi(2);
            let (_, y0, x, _) = self.shell_at(&s, from, z);
            let col = HUES[s.hue % HUES.len()].0;
            lights.push((x, y0 - 30.0 * z, 270.0 * k, col));
        }
    }

    /// The rockets, on the dark.
    pub(super) fn feast_rockets(&self, c: &mut Canvas, z: f32) {
        let (px, py) = self.ents[0].tile();
        self.sky_lanterns(c, z);
        let Some(from) = self.rockets_from() else {
            return;
        };
        if self.map.building_at(px, py).is_some() {
            return;
        }
        let dot = (3.3 * z).max(self.pix);
        c.outline(0, 0.0);
        c.additive(true);
        for s in self.shells() {
            let (x0, y0, x1, y1) = self.shell_at(&s, from, z);
            if x1 < -190.0 * z || x1 > self.w + 190.0 * z {
                continue;
            }
            let (hot, late) = HUES[s.hue % HUES.len()];
            // going up: a spark, and what it leaves behind it
            if s.t < RISE {
                for j in 0..9 {
                    let f = ((s.t - j as f32 * 0.035) / RISE).max(0.0);
                    let e = 1.0 - (1.0 - f) * (1.0 - f);
                    let wag = (f * 40.0 + s.n as f32).sin() * 1.6 * z;
                    let (x, y) = (x0 + (x1 - x0) * e + wag, y0 + (y1 - y0) * e);
                    c.fill(with_a(0xffd890ff, 0.95 - j as f32 * 0.1));
                    c.rect(x, y, dot, dot * if j == 0 { 1.6 } else { 1.0 });
                }
                continue;
            }
            let u = s.t - RISE;
            let old = u / FALL;
            if u < 0.35 {
                c.alpha(0.8 * (1.0 - u / 0.35));
                c.glow(x1, y1, (50.0 + u * 200.0) * z, hot);
                c.alpha(1.0);
            }
            // the smoke, lit by it
            c.alpha(0.16 * (1.0 - old));
            c.glow(x1, y1, 110.0 * z, hot);
            c.alpha(1.0);
            // a peony, a ring, a peony within another, a willow, a crackler
            let (n, wide, sink) = match s.kind {
                0 => (76, 100.0, 24.0),
                1 => (46, 108.0, 20.0),
                2 => (84, 104.0, 24.0),
                3 => (46, 96.0, 46.0),
                _ => (64, 88.0, 20.0),
            };
            let out = |u: f32| 1.0 - (-2.7 * u).exp();
            for j in 0..n {
                let a = j as f32 * 2.399_963 + s.n as f32;
                let (dx, dy, far) = if s.kind == 1 {
                    let a = j as f32 / n as f32 * std::f32::consts::TAU;
                    let tilt = 0.3 + (s.n % 5) as f32 * 0.13;
                    (a.cos(), a.sin() * tilt + a.cos() * 0.2, 1.0)
                } else {
                    let v = 1.0 - 2.0 * (j as f32 + 0.5) / n as f32;
                    let r = (1.0 - v * v).sqrt();
                    let far = if s.kind == 2 && j % 3 == 0 { 0.45 } else { 1.0 };
                    (r * a.cos(), v, far * (0.88 + 0.12 * h2(j, s.n, 5)))
                };
                let tails = if s.kind == 3 { 5 } else { 2 };
                for q in 0..tails {
                    let back = u - q as f32 * if s.kind == 3 { 0.11 } else { 0.07 };
                    if back <= 0.0 {
                        continue;
                    }
                    let x = x1 + dx * out(back) * wide * far * z;
                    let y = y1 + (dy * out(back) * wide * far + sink * back * back * 0.5) * z;
                    let mut k = (1.0 - old.powi(3)) * (1.0 - q as f32 / tails as f32 * 0.75);
                    // at the last they gutter; and some do nothing else
                    if old > 0.55 || s.kind == 4 {
                        let f = h2(j + (u * 16.0) as i32 * 61, s.n, 9);
                        k *= if s.kind == 4 && u > 0.4 {
                            if f > 0.62 {
                                1.4
                            } else {
                                0.12
                            }
                        } else {
                            0.4 + 0.8 * f
                        };
                    }
                    let col = match s.kind {
                        3 => 0xffc860ff,
                        2 if j % 3 == 0 => late,
                        4 if u > 0.4 => 0xfff0c8ff,
                        _ if q == 0 && old < 0.3 => mix(hot, 0xffffffff, 0.6 - old * 2.0),
                        _ => mix(hot, late, (old * 1.6).min(1.0)),
                    };
                    c.fill(with_a(col, k.min(1.0)));
                    let d = if q == 0 { dot } else { dot * 0.65 };
                    c.rect(x - d * 0.5, y - d * 0.5, d, d);
                }
            }
        }
        c.additive(false);
        c.alpha(1.0);
    }
}
