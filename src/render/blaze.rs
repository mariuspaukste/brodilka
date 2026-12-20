//! Drawing fire (`game/blaze.rs`): tongues of flame leaning on the wind,
//! red at their roots, yellow at their hearts, flickering, on the ground or
//! up through a burning roof; the fire's light on all about it; and what it
//! leaves, scorched ground and ash and black walls under the open sky where
//! a roof fell in.

use super::*;

impl Game {
    /// The flames of every fire on screen, over everything.
    pub(super) fn flames(
        &self,
        c: &mut Canvas,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        if self.blaze.burning.is_empty() {
            return;
        }
        let (wx, wy) = self.wind_way();
        // the wind's lean on the screen
        let lean = (wx - wy) * 0.35;
        let many = self.blaze.burning.len() > 80;
        let mut lit = 0;
        c.outline(0, 0.0);
        // back to front, so nearer flames lie over further
        let mut list: Vec<&crate::game::blaze::Burn> = self
            .blaze
            .burning
            .iter()
            .filter(|b| self.seen(b.x, b.y))
            .collect();
        list.sort_by_key(|b| b.x + b.y);
        for b in list {
            let base = self.flame_base(b.x, b.y);
            let roofed = base > self.map.surface(b.x, b.y) + 0.5;
            // a fire under a roof shows only once it has broken through
            if roofed && b.heat < 0.5 {
                continue;
            }
            let (sx, sy) = self.scr_h(b.x as f32, b.y as f32, base);
            if sx < -60.0 || sx > self.w + 60.0 || sy < -40.0 || sy > self.h + 120.0 {
                continue;
            }
            let h = b.heat;
            // (fewer tongues through a roof, and when a whole quarter burns)
            let tongues = if roofed || many {
                1 + (b.x + b.y).rem_euclid(2)
            } else {
                3
            };
            for k in 0..tongues {
                let ph = (b.x * 13 + b.y * 7 + k * 5) as f32;
                let r = |j: i32| h2(b.x * 3 + k * 11 + j, b.y * 5 - k, 73);
                let fl = 0.72 + 0.28 * (t * (8.0 + r(1) * 5.0) + ph).sin();
                let (ox, oy) = ((r(2) - 0.5) * 34.0 * z, (r(3) - 0.5) * 14.0 * z);
                let (bx, by) = (sx + ox, sy + oy);
                let tall = (8.0 + 24.0 * h) * z * fl * (0.6 + 0.7 * r(4));
                let wide = (4.0 + 6.0 * h) * z * (0.7 + 0.5 * r(5));
                self.tongue(c, bx, by, tall, wide, lean, ph, h >= 0.6, z, t);
            }
            // the fire's light, from the hottest few on screen
            if lit < 28 && b.heat > 0.4 && (b.x + b.y) % 2 == 0 {
                lit += 1;
                let fl = 0.85 + 0.15 * (t * 13.0 + b.x as f32).sin();
                lights.push((sx, sy - 14.0 * z, 110.0 * b.heat * fl, 0xff7a28ff));
                c.alpha(0.18 * b.heat);
                c.glow(sx, sy - 12.0 * z, 34.0 * z * fl, 0xff9a40ff);
                c.alpha(1.0);
            }
        }
    }

    /// One tongue of flame standing at (bx, by): red without, orange, a
    /// yellow heart if it burns `hot`; up each side to a flickering tip that
    /// bends on the wind's `lean`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tongue(
        &self,
        c: &mut Canvas,
        bx: f32,
        by: f32,
        tall: f32,
        wide: f32,
        lean: f32,
        ph: f32,
        hot: bool,
        z: f32,
        t: f32,
    ) {
        for (scale, col, a) in [
            (1.0, 0xc8401cff, 0.85),
            (0.66, 0xff9228ff, 0.9),
            (0.36, 0xfff0a0ff, 0.95),
        ] {
            if scale < 0.5 && !hot {
                continue;
            }
            let (hh, ww) = (tall * scale, wide * scale);
            let mut pts = Vec::with_capacity(13);
            for side in [-1.0f32, 1.0] {
                for j in 0..6 {
                    let jj = if side < 0.0 { j } else { 5 - j };
                    let q = jj as f32 / 5.0;
                    let swell = (1.0 - q.powf(1.3)) * (0.75 + 0.25 * (q * 3.1).sin());
                    let bend = lean * hh * q * q + (t * 9.0 + ph + q * 4.0).sin() * 2.5 * z * q;
                    pts.push((bx + side * ww * swell + bend, by - hh * q));
                }
            }
            c.fill(with_a(col, a));
            c.poly(&pts);
        }
    }

    /// The scorch on a burnt tile's ground: black at its heart, ash grey
    /// flecks, a few embers still glowing where it burnt last.
    pub(super) fn scorch(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32, t: f32) {
        let ch = self.blaze.charred(idx(x, y));
        if ch <= 0.0 {
            return;
        }
        c.outline(0, 0.0);
        let inside = self.map.bld[idx(x, y)] != 0;
        if inside {
            // a house's burnt floor: black from wall to wall
            let (hw, hh) = (32.0 * z + 0.6, 16.0 * z + 0.6);
            c.fill(with_a(0x0a0807ff, 0.82 * ch));
            c.poly(&[(sx, sy - hh), (sx + hw, sy), (sx, sy + hh), (sx - hw, sy)]);
        } else {
            c.fill(with_a(0x0c0806ff, 0.6 * ch));
            c.ell(sx, sy, 30.0 * z, 15.0 * z);
            c.fill(with_a(0x060404ff, 0.5 * ch));
            c.ell(sx + 4.0 * z * h2(x, y, 71), sy - 2.0 * z, 18.0 * z, 9.0 * z);
        }
        // drifts of grey ash, and a few embers glowing yet
        for k in 0..6 {
            let r = |j: i32| h2(x * 7 + k + j, y * 5 - k, 72);
            let (px, py) = (sx + (r(1) - 0.5) * 44.0 * z, sy + (r(2) - 0.5) * 20.0 * z);
            let glow = (t * 1.3 + r(3) * 9.0).sin() > 0.8;
            if glow {
                c.fill(0xff6a20e0);
                c.rect(px, py, 2.0 * z, 1.5 * z);
            } else if k < 4 {
                // a drift of ash, a skin of grey over the black
                let (w2, h2_) = ((2.0 + 4.0 * r(4)) * z, (1.0 + 1.5 * r(5)) * z);
                c.fill(with_a(0x5a5650ff, 0.55 * ch));
                c.poly(&[
                    (px - w2, py),
                    (px - w2 * 0.2, py - h2_),
                    (px + w2, py - h2_ * 0.4),
                    (px + w2 * 0.3, py + h2_),
                ]);
            }
        }
    }
}

impl Game {
    /// The lightning: each bolt, jagged from the clouds to where it struck,
    /// flickering, white in its core in a blue glare, and the whole sky lit
    /// for an instant (`game/storm.rs`).
    pub(super) fn bolts(&self, c: &mut Canvas, z: f32, lights: &mut Vec<(f32, f32, f32, u32)>) {
        use crate::game::storm::STRIKE_T;
        for s in self.storm.strikes.iter() {
            if s.t >= STRIKE_T || !self.seen(s.p[0].round() as i32, s.p[1].round() as i32) {
                continue;
            }
            // it flickers: on, off, on again
            let on = !(0.08..0.14).contains(&s.t);
            let (gx, gy) = self.scr_h(s.p[0], s.p[1], s.p[2]);
            if s.t < 0.12 {
                c.fill(with_a(0xe8f0ffff, 0.5 * (1.0 - s.t / 0.12)));
                c.rect(-10.0, -10.0, self.w + 20.0, self.h + 20.0);
            }
            lights.push((gx, gy, 320.0 * (1.0 - s.t / STRIKE_T), 0xc8d8ffff));
            if !on {
                continue;
            }
            let r = |k: u32| {
                let mut x = s.seed.wrapping_add(k.wrapping_mul(0x9e37_79b9));
                x ^= x >> 15;
                x = x.wrapping_mul(0x2c1b_3c6d);
                x ^= x >> 12;
                (x % 10_000) as f32 / 10_000.0
            };
            let top = -30.0;
            let n = 14;
            let mut pts = vec![];
            for k in 0..=n {
                let f = k as f32 / n as f32;
                let jit = if k == 0 || k == n {
                    0.0
                } else {
                    (r(k) - 0.5) * 34.0 * z
                };
                pts.push((
                    gx + (r(100) - 0.5) * 120.0 * z * (1.0 - f) + jit,
                    top + (gy - top) * f,
                ));
            }
            for (w, col) in [
                (7.0, 0x6a8affa0u32),
                (3.0, 0xc8d8ffffu32),
                (1.4, 0xffffffffu32),
            ] {
                c.stroke(col, w * z.max(self.pix * 0.6));
                for p in pts.windows(2) {
                    c.line(p[0].0, p[0].1, p[1].0, p[1].1);
                }
            }
            // a fork or two off it
            for b in 0..2u32 {
                let at = 4 + (r(200 + b) * 6.0) as usize;
                let (mut x, mut y) = pts[at];
                c.stroke(0xc8d8ffd0, 1.6 * z.max(self.pix * 0.6));
                for k in 0..4u32 {
                    let (nx, ny) = (
                        x + (r(300 + b * 10 + k) - 0.3 - b as f32 * 0.4) * 30.0 * z,
                        y + (12.0 + r(400 + b * 10 + k) * 14.0) * z,
                    );
                    c.line(x, y, nx, ny);
                    (x, y) = (nx, ny);
                }
            }
            c.alpha(0.6);
            c.glow(gx, gy, 40.0 * z, 0xd8e4ffff);
            c.alpha(1.0);
        }
    }
}

impl Game {
    /// Scaffolding about a house being mended (`game/rebuild.rs`): poles up
    /// its front faces and at its back corners, ledgers of planks along
    /// them at each storey, and braces across.
    pub(super) fn scaffold(&self, c: &mut Canvas, b: &Building, z: f32) {
        let ground = self.map.surface(b.x, b.y);
        let top = ground + STOREY * b.storeys() as f32 + 0.5;
        let (x0, y0) = (b.x as f32 - 0.75, b.y as f32 - 0.75);
        let (x1, y1) = ((b.x + b.w) as f32 - 0.25, (b.y + b.h) as f32 - 0.25);
        let wood = 0x8a6a40ff;
        let ink = self.pix.max(z);
        let pole = |c: &mut Canvas, x: f32, y: f32| {
            let (ax, ay) = self.scr_h(x, y, ground);
            let (bx, by) = self.scr_h(x, y, top);
            c.stroke(INK, 3.4 * z.max(0.6));
            c.line(ax, ay, bx, by);
            c.stroke(wood, 2.0 * z.max(0.6));
            c.line(ax, ay, bx, by);
        };
        let plank = |c: &mut Canvas, a: (f32, f32), b2: (f32, f32), h: f32| {
            let (ax, ay) = self.scr_h(a.0, a.1, h);
            let (bx, by) = self.scr_h(b2.0, b2.1, h);
            c.stroke(INK, 3.8 * z.max(0.6));
            c.line(ax, ay, bx, by);
            c.stroke(0xa8844eff, 2.4 * z.max(0.6));
            c.line(ax, ay, bx, by);
        };
        // the back corners' poles, standing up over the walls
        pole(c, x0, y0);
        pole(c, x1, y0);
        pole(c, x0, y1);
        // along the front faces (south, along x; east, along y)
        let storeys = b.storeys() as i32 + 1;
        let lift = |k: i32| ground + (top - ground) * k as f32 / storeys as f32;
        for k in 1..=storeys {
            plank(c, (x0, y1), (x1, y1), lift(k));
            plank(c, (x1, y0), (x1, y1), lift(k));
        }
        // braces across each bay
        c.stroke(shade(wood, 0.8), 1.5 * z.max(0.6));
        let n = ((x1 - x0) / 1.5).ceil() as i32;
        for k in 0..n {
            let (xa, xb) = (
                x0 + (x1 - x0) * k as f32 / n as f32,
                x0 + (x1 - x0) * (k + 1) as f32 / n as f32,
            );
            let (p, q) = (self.scr_h(xa, y1, lift(0)), self.scr_h(xb, y1, lift(1)));
            c.line(p.0, p.1, q.0, q.1);
        }
        let n = ((y1 - y0) / 1.5).ceil() as i32;
        for k in 0..n {
            let (ya, yb) = (
                y0 + (y1 - y0) * k as f32 / n as f32,
                y0 + (y1 - y0) * (k + 1) as f32 / n as f32,
            );
            let (p, q) = (self.scr_h(x1, ya, lift(0)), self.scr_h(x1, yb, lift(1)));
            c.line(p.0, p.1, q.0, q.1);
        }
        for k in 0..=((x1 - x0) / 1.5).ceil() as i32 {
            pole(c, (x0 + 1.5 * k as f32).min(x1), y1);
        }
        for k in 0..((y1 - y0) / 1.5).ceil() as i32 {
            pole(c, x1, y0 + 1.5 * k as f32);
        }
        let _ = ink;
    }
}
