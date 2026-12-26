//! What is held up in *It Has Sat Down* (`web/studio/plan.txt`): a house on
//! hen's legs, what it sits on, and three ways of coming home.
use super::*;

type V2 = (f32, f32);
const LOG: [u32; 3] = [0x6e4c30, 0x583a24, 0x84603c];
const STRAW: [u32; 4] = [0xa88c4c, 0x8a7038, 0xc4a860, 0x6c562c];
const LEG: [u32; 2] = [0xd09838, 0xa87028];
const INK: u32 = 0x1c1410;
const GLOW: u32 = 0xffc868;
/// what is to be seen in an egg: chimney, window, bed, and door
const PARTS: &[u8; 4] = b"cwbd";

impl Art {
    /// A thatch: its ridge from `a` to `b`, its eaves `drop` below, wider by
    /// `out` at either end; straw by straw.
    fn thatch(&mut self, a: V2, b: V2, drop: f32, out: f32) {
        let n = ((b.0 - a.0 + out * 2.0) * 1.3) as i32;
        self.poly(
            &[
                (a.0 - 1.0, a.1 - 1.0),
                (b.0 + 1.0, b.1 - 1.0),
                (b.0 + out + 1.0, b.1 + drop),
                (a.0 - out - 1.0, a.1 + drop),
            ],
            INK,
        );
        for row in (0..5).rev() {
            let (v0, v1) = (row as f32 / 5.0, (row as f32 + 1.35) / 5.0);
            for k in 0..=n {
                let u = k as f32 / n as f32;
                let at = |v: f32| {
                    let v = v.min(1.08);
                    let (l, r) = (a.0 - out * v, b.0 + out * v);
                    (l + (r - l) * u, a.1 + (b.1 - a.1) * u + drop * v)
                };
                let e = hash(k, row, 5);
                let c = STRAW[(e * 3.99) as usize];
                self.line(at(v0), at(v1 + e * 0.05), 1.0, c);
            }
        }
        self.line(a, b, 2.4, STRAW[3]);
    }
    /// Logs, one upon the other.
    fn logs(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, INK);
        let n = (h / 5.0).round().max(2.0) as i32;
        let t = h / n as f32;
        for k in 0..n {
            let q = y + k as f32 * t;
            self.rect(x, q, w, t - 0.8, LOG[0]);
            self.rect(x, q, w, 1.0, LOG[2]);
            for s in [x - 1.5, x + w - 1.5] {
                self.oval(s + 1.5, q + t * 0.45, 2.6, t * 0.45, LOG[2]);
                self.dot(s + 1.5, q + t * 0.45, LOG[1]);
            }
        }
        for k in 0..(w * h / 26.0) as i32 {
            let (u, v) = (hash(k, 1, 8), hash(k, 2, 8));
            self.line(
                (x + u * w * 0.9, y + v * h),
                (x + u * w * 0.9 + 3.0, y + v * h),
                1.0,
                LOG[1],
            );
        }
    }
    /// A window with a light in it, four panes.
    fn pane(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x - 1.5, y - 1.5, w + 3.0, h + 3.0, 0x34241a);
        self.rect(x, y, w, h, GLOW);
        self.rect(x, y, w * 0.45, h * 0.45, 0xfff0b8);
        self.line((x + w / 2.0, y), (x + w / 2.0, y + h), 1.0, 0x34241a);
        self.line((x, y + h / 2.0), (x + w, y + h / 2.0), 1.0, 0x34241a);
    }
    /// A hen's foot, its shank from `a` down to `b`.
    fn claw(&mut self, a: V2, b: V2, r: f32) {
        self.line(a, b, r + 1.6, INK);
        self.line(a, b, r, LEG[0]);
        for k in 0..5 {
            let t = k as f32 / 5.0;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            self.line((x - r * 0.4, y), (x + r * 0.4, y), 1.0, LEG[1]);
        }
        for d in [-1.0f32, 0.1, 1.1] {
            let e = (b.0 + d * r * 2.6, b.1 + r * 0.6 + (1.0 - d.abs()) * r * 0.5);
            self.line(b, e, r * 0.8 + 1.4, INK);
            self.line(b, e, r * 0.8, LEG[0]);
            self.line(e, (e.0 + d * 1.6, e.1 + 1.2), 1.0, 0xf0e4c8);
        }
    }
    /// The small one, `s` high to its eaves, standing at (x, y): as it is
    /// when it has just found out that it has feet.
    fn chick(&mut self, x: f32, y: f32, s: f32, ajar: f32) {
        let (w, h) = (s * 1.05, s * 0.72);
        let top = y - s * 0.45 - h;
        self.claw(
            (x - w * 0.24, y - s * 0.46),
            (x - w * 0.3, y - s * 0.05),
            s * 0.1,
        );
        self.claw(
            (x + w * 0.24, y - s * 0.46),
            (x + w * 0.32, y - s * 0.02),
            s * 0.1,
        );
        self.logs(x - w / 2.0, top, w, h);
        self.poly(
            &[
                (x + w * 0.2, top - s * 0.72),
                (x + w * 0.38, top - s * 0.78),
                (x + w * 0.4, top - s * 0.1),
                (x + w * 0.2, top - s * 0.1),
            ],
            0x8c8478,
        );
        self.thatch(
            (x - w * 0.24, top - s * 0.42),
            (x + w * 0.24, top - s * 0.48),
            s * 0.6,
            w * 0.42,
        );
        // a round door
        let (dx, dy, r) = (x - w * 0.14, top + h * 0.6, h * 0.36);
        self.oval(dx, dy, r + 1.4, r + 1.4, 0x34241a);
        self.oval(dx, dy, r, r, GLOW);
        self.glow(dx, dy, s * 1.1, 0xffb850, 0.7);
        let leaf = r * (1.0 - ajar).max(0.16);
        self.oval(dx - r + leaf, dy, leaf, r, 0x3c7c58);
        self.oval(dx - r + leaf * 1.5, dy, 0.9, 0.9, 0xf0c850);
        self.pane(x + w * 0.2, top + h * 0.34, w * 0.18, h * 0.28);
        for k in 0..4 {
            let u = k as f32;
            self.oval(
                x + w * 0.3 + (u * 1.7).sin() * 2.0 + u * 1.5,
                top - s * 0.9 - u * s * 0.16,
                1.4 + u * 0.7,
                1.1 + u * 0.5,
                [0xc8c0b8, 0xb0aab0, 0x9896a4, 0x808298][k],
            );
        }
    }
    fn blades(&mut self, y: f32, seed: u32, c: [u32; 3]) {
        for k in 0..150 {
            let x = hash(k, 1, seed) * W as f32;
            let q = y + hash(k, 2, seed) * (H as f32 - y);
            let h = 2.0 + (q - y) * 0.09 + hash(k, 3, seed) * 3.0;
            let l = (hash(k, 4, seed) - 0.5) * 3.0;
            self.line((x, q), (x + l, q - h), 1.0, c[k as usize % 3]);
        }
    }
    /// An egg, stood up, with a light in it.
    fn egg(&mut self, x: f32, y: f32, r: f32, warm: bool) {
        self.shell(x, y, r, warm, |_| f32::MIN);
    }
    /// What is left of one, below a ragged edge.
    fn egg_below(&mut self, x: f32, y: f32, r: f32, edge: impl Fn(f32) -> f32) {
        self.shell(x, y, r, false, edge);
    }
    fn shell(&mut self, x: f32, y: f32, r: f32, warm: bool, edge: impl Fn(f32) -> f32) {
        for q in (y - r * 1.4) as i32..=(y + r * 1.4) as i32 {
            for p in (x - r * 1.2) as i32..=(x + r * 1.2) as i32 {
                let (u, v) = ((p as f32 - x) / r, (q as f32 - y) / r);
                // (narrower above)
                let w = 1.0 - 0.16 * (-v).clamp(-1.3, 1.3) / 1.3;
                let d = (u / w).hypot(v / 1.3);
                if d >= 1.0 || (q as f32) < edge(p as f32) {
                    continue;
                }
                let lit = (1.0 - d * d).sqrt();
                let c = if warm {
                    mix(rgb(0xa8582c), rgb(0xffdc98), lit * 1.05)
                } else {
                    mix(
                        rgb(0x8c7450),
                        rgb(0xf4e8cc),
                        lit * 0.9 - u * 0.22 - v * 0.12,
                    )
                };
                let spot = hash(p / 3, q / 3, 41) < 0.05 && hash(p, q, 9) < 0.8;
                if let Some(o) = self.at(p, q) {
                    *o = if spot { mix(c, rgb(0x7c5030), 0.45) } else { c };
                }
            }
        }
    }
    /// Her: a kerchief, a shawl, a pipe; sat, or stood, her feet at (x, y).
    fn baba(&mut self, x: f32, y: f32, h: f32, side: f32) {
        let at = |u: f32, v: f32| (x + u * h * side, y - v * h);
        self.poly(
            &[at(-0.3, 0.0), at(-0.24, 0.5), at(0.2, 0.5), at(0.32, 0.0)],
            0x5c3428,
        );
        self.poly(
            &[at(0.02, 0.0), at(0.02, 0.48), at(0.18, 0.46), at(0.24, 0.0)],
            0xc8b898,
        );
        self.poly(
            &[
                at(-0.27, 0.36),
                at(-0.2, 0.7),
                at(0.12, 0.72),
                at(0.25, 0.42),
                at(0.02, 0.34),
            ],
            0x8c2c28,
        );
        self.line(at(-0.12, 0.6), at(0.1, 0.4), 1.2, 0xb84c38);
        let (hx, hy) = at(0.06, 0.82);
        self.oval(hx, hy, h * 0.13, h * 0.15, 0xdca888);
        self.poly(&[at(0.15, 0.85), at(0.27, 0.77), at(0.16, 0.75)], 0xd0987c);
        self.poly(
            &[
                at(-0.12, 0.7),
                at(-0.12, 0.92),
                at(0.02, 1.02),
                at(0.15, 0.94),
                at(0.04, 0.87),
                at(0.02, 0.7),
            ],
            0xb83028,
        );
        self.dot(at(0.13, 0.84).0, at(0.13, 0.84).1, INK);
        self.line(at(0.14, 0.73), at(0.3, 0.7), 1.0, 0x4a3020);
        self.oval(at(0.31, 0.72).0, at(0.31, 0.72).1, 1.5, 1.9, 0x6a4028);
    }
}

/// Lain down in the grass, looking up beneath the eaves.
pub(super) fn beneath() -> Art {
    let mut a = Art::new(0x5c84b0, 0xc8d8c0);
    a.hills(52.0, 8.0, 30.0, 12, 0x6c9058, 0x3c6038);
    // the round doors over the way, with their smoke
    for (x, c) in [(16.0f32, 0x3c6c98), (158.0, 0xa84c30)] {
        a.oval(x, 58.0, 19.0, 15.0, 0x4c7c40);
        a.oval(x, 59.0, 5.0, 5.0, 0x34241a);
        a.oval(x, 59.0, 4.0, 4.0, c);
    }
    // the house, from below: more eaves than anything
    a.logs(38.0, 26.0, 100.0, 42.0);
    a.pane(48.0, 40.0, 15.0, 13.0);
    a.pane(113.0, 40.0, 15.0, 13.0);
    a.rect(76.0, 32.0, 24.0, 36.0, 0x34241a);
    a.rect(78.0, 34.0, 20.0, 34.0, 0x5c7848);
    a.oval(94.0, 52.0, 1.4, 1.4, 0xf0c850);
    a.thatch((56.0, -14.0), (120.0, -17.0), 46.0, 36.0);
    // it looks down at one, with a shutter over each eye
    for x in [44.0f32, 109.0] {
        a.poly(
            &[(x, 37.0), (x + 23.0, 37.0), (x + 23.0, 42.0), (x, 45.0)],
            0x7a3a2c,
        );
    }
    // in the dark beneath it
    a.oval(88.0, 80.0, 66.0, 22.0, 0x181410);
    a.glow(88.0, 78.0, 56.0, 0xffa840, 2.2);
    a.egg(88.0, 77.0, 17.0, true);
    a.glow(88.0, 77.0, 36.0, 0xffc060, 0.5);
    // the feet folded, either side
    a.claw((36.0, 70.0), (30.0, 88.0), 7.0);
    a.claw((140.0, 70.0), (146.0, 88.0), 7.0);
    // fence-rails, and half of a gate
    for k in 0..11 {
        let u = k as f32 / 10.0;
        let y = 90.0 + (hash(k, 3, 6) - 0.5) * 7.0;
        let t = (hash(k, 5, 6) - 0.5) * 16.0;
        a.line((44.0 + u * 66.0, y), (66.0 + u * 66.0, y + t), 4.4, INK);
        a.line(
            (44.0 + u * 66.0, y),
            (66.0 + u * 66.0, y + t),
            3.0,
            [0x8a6c4c, 0x6c5238, 0xa48460][k as usize % 3],
        );
    }
    a.blades(94.0, 3, [0x3c6830, 0x5c8c40, 0x28482a]);
    a
}

pub(super) fn egg_of(s: &str) -> bool {
    s.len() == 4 && (s.bytes().zip(PARTS)).all(|(c, p)| c == b'-' || c == *p)
}
/// The egg with a lamp behind it, and what there is in it so far.
pub(super) fn egg(s: &[u8]) -> Art {
    let has = |k: usize| s[k] != b'-';
    let mut a = Art::new(0x0c0c1c, 0x1c1420);
    a.stars(30, 40.0, 5);
    a.hills(96.0, 6.0, 40.0, 9, 0x1c2420, 0x0c100e);
    a.glow(88.0, 52.0, 86.0, 0xff9038, 1.4);
    a.egg(88.0, 53.0, 39.0, true);
    // veins, as there are
    for k in 0..7 {
        let mut p = (88.0 + (hash(k, 1, 3) - 0.5) * 20.0, 96.0);
        for j in 0..9 {
            let q = (
                p.0 + (hash(k, j, 4) - 0.5) * 11.0 + (k as f32 - 3.0) * 1.3,
                p.1 - 3.0 - hash(k, j, 6) * 3.0,
            );
            // (and not out of the shell)
            let (u, v) = ((q.0 - 88.0) / 37.0, (q.1 - 53.0) / 48.0);
            if u.hypot(v) > 0.94 {
                break;
            }
            a.line(p, q, 1.0, 0xd07840);
            p = q;
        }
    }
    // it: a dark thing in a gold one, curled round
    let (d, e) = (0x54301c, 0x74442a);
    let c = |x: f32, y: f32| {
        // (it lies askew)
        let (u, v) = (x - 88.0, y - 58.0);
        (88.0 + u * 0.98 - v * 0.17, 58.0 + v * 0.98 + u * 0.17)
    };
    a.poly(
        &[c(66.0, 52.0), c(110.0, 52.0), c(108.0, 78.0), c(68.0, 78.0)],
        d,
    );
    for k in 0..5 {
        let y = 55.0 + k as f32 * 5.2;
        a.line(c(67.0, y), c(109.0, y), 1.0, e);
    }
    a.poly(
        &[c(58.0, 55.0), c(74.0, 33.0), c(101.0, 33.0), c(118.0, 55.0)],
        0x64401f,
    );
    for k in 0..22 {
        let u = k as f32 / 21.0;
        a.line(
            c(74.0 + 27.0 * u, 34.0),
            c(59.0 + 58.0 * u, 55.0 + hash(k, 1, 2) * 2.0),
            1.0,
            [0x8a5c2c, 0x553418, 0x7a4e26][k as usize % 3],
        );
    }
    // its legs, folded up under its chin
    for x in [76.0f32, 98.0] {
        a.line(c(x, 78.0), c(x - 7.0, 84.0), 3.4, d);
        a.line(c(x - 7.0, 84.0), c(x + 5.0, 87.0), 3.0, d);
        for t in [-3.0f32, 0.0, 3.0] {
            a.line(c(x + 5.0, 87.0), c(x + 10.0, 87.0 + t), 1.4, d);
        }
    }
    if has(0) {
        a.poly(
            &[c(95.0, 26.0), c(102.0, 25.0), c(103.0, 41.0), c(96.0, 40.0)],
            d,
        );
        for k in 0..6 {
            let u = k as f32;
            let p = c(98.0 - u * 2.6 + (u * 1.6).sin() * 2.0, 22.0 - u * 2.4);
            a.oval(p.0, p.1, 1.2 + u * 0.4, 1.0 + u * 0.3, 0xb87848);
        }
    }
    if has(1) {
        let p = c(76.0, 65.0);
        a.glow(p.0, p.1, 22.0, 0xffd880, 0.7);
        a.poly(
            &[c(69.0, 58.5), c(84.0, 58.5), c(84.0, 72.0), c(69.0, 72.0)],
            0x3c2014,
        );
        a.poly(
            &[c(70.5, 60.0), c(82.5, 60.0), c(82.5, 70.5), c(70.5, 70.5)],
            0xfff0b0,
        );
    }
    if has(2) {
        // a bed, and its patched quilt
        a.poly(
            &[c(71.0, 65.0), c(82.0, 65.0), c(82.0, 70.0), c(71.0, 70.0)],
            0xa83c34,
        );
        for (x, y, k) in [
            (73.0, 66.0, 0x3c6c98),
            (77.0, 68.0, 0x4c8c54),
            (80.0, 66.0, 0xe0a840),
        ] {
            let p = c(x, y);
            a.rect(p.0, p.1, 2.0, 1.6, k);
        }
        let p = c(72.4, 64.4);
        a.oval(p.0, p.1, 2.0, 1.1, 0xfffcec);
        a.line(c(71.0, 62.0), c(71.0, 71.0), 1.0, 0x4a2c1c);
    }
    if has(3) {
        let p = c(97.0, 66.0);
        a.glow(p.0, p.1, 40.0, 0xfff0c0, 1.4);
        a.oval(p.0, p.1, 9.6, 9.6, 0x3c2014);
        a.oval(p.0, p.1, 8.0, 8.0, 0xfffbe0);
        // (it is opening)
        a.oval(p.0 - 5.6, p.1, 2.6, 8.0, 0x2c7c58);
        a.dot(p.0 - 4.0, p.1, 0xffe070);
        // and light goes out by it, across the shell
        for k in 0..9 {
            let t = (k as f32 - 4.0) * 0.17 + 0.15;
            let (x, y) = (p.0 + t.cos() * 14.0, p.1 + t.sin() * 14.0);
            a.line(
                (x, y),
                (x + t.cos() * 9.0, y + t.sin() * 9.0),
                1.0,
                0xfff4c8,
            );
        }
    } else {
        // where it has felt along the wall for one
        for k in 0..3 {
            let p = c(92.0 + k as f32 * 6.0, 63.0 + k as f32 * 3.5);
            a.oval(p.0, p.1, 1.6, 1.4, 0x8c5430);
        }
    }
    a
}

/// What one hears with an ear to it: a spoon, a broom, one shoe, and a bed.
pub(super) fn says() -> Art {
    let mut a = Art::new(0x2c1c14, 0x1c120e);
    a.logs(-6.0, 0.0, 190.0, 104.0);
    // (the wall goes thin, in four places)
    for (k, x) in [23.0f32, 66.0, 109.0, 152.0].into_iter().enumerate() {
        let y = 50.0 + [4.0f32, -7.0, 6.0, -4.0][k];
        a.glow(x, y, 30.0, 0xffa850, 1.0);
        a.oval(x, y, 18.5, 24.5, 0x20140e);
        a.oval(x, y, 17.0, 23.0, 0xc87c3c);
        a.oval(x, y - 3.0, 14.0, 18.0, 0xe8a458);
        match k {
            0 => {
                // the pot
                a.oval(x, y + 9.0, 11.0, 9.0, 0x20242c);
                a.rect(x - 12.0, y + 1.0, 24.0, 3.0, 0x3c424c);
                a.oval(x, y + 2.0, 9.0, 2.0, 0xb8d070);
                a.line((x + 2.0, y + 2.0), (x + 9.0, y - 14.0), 2.0, 0xf0d8a0);
                for j in 0..3 {
                    let u = x - 6.0 + j as f32 * 5.0;
                    a.line((u, y - 4.0), (u + 2.0, y - 8.0), 1.0, 0xfff0d0);
                    a.line((u + 2.0, y - 8.0), (u, y - 12.0), 1.0, 0xfff0d0);
                }
            }
            1 => {
                a.line((x + 8.0, y - 16.0), (x - 3.0, y + 6.0), 2.0, 0x5c3c20);
                for j in 0..8 {
                    let u = j as f32 * 1.7;
                    a.line(
                        (x - 3.0, y + 5.0),
                        (x - 12.0 + u, y + 17.0 - u * 0.2),
                        1.4,
                        [0xf0d080, 0xb88c40][j % 2],
                    );
                }
                for j in 0..7 {
                    a.dot(
                        x + 2.0 + hash(j, 1, 2) * 11.0,
                        y + 9.0 + hash(j, 2, 2) * 8.0,
                        0x7c4c28,
                    );
                }
            }
            2 => {
                // one shoe; and, a good way above it, another
                for (sx, sy) in [(x - 3.0, y + 13.0), (x + 3.0, y - 9.0)] {
                    a.poly(
                        &[
                            (sx - 6.0, sy - 8.0),
                            (sx + 1.0, sy - 8.0),
                            (sx + 2.0, sy - 3.0),
                            (sx + 9.0, sy),
                            (sx + 9.0, sy + 4.0),
                            (sx - 6.0, sy + 4.0),
                        ],
                        0x402418,
                    );
                    a.rect(sx - 6.0, sy + 3.0, 15.0, 1.6, 0x20120c);
                    a.line((sx - 5.0, sy - 5.0), (sx + 1.0, sy - 5.0), 1.0, 0xe0b070);
                }
                for j in 0..3 {
                    let u = x - 3.0 + j as f32 * 4.0;
                    a.line((u, y - 1.0), (u, y + 2.0), 1.0, 0xfff0d0);
                }
            }
            _ => {
                // OOF
                a.rect(x - 13.0, y - 8.0, 2.4, 22.0, 0x4c2c18);
                a.rect(x + 11.0, y - 1.0, 2.4, 15.0, 0x4c2c18);
                a.poly(
                    &[
                        (x - 11.0, y + 1.0),
                        (x + 11.0, y + 7.0),
                        (x + 11.0, y + 11.0),
                        (x - 11.0, y + 9.0),
                    ],
                    0xa83c34,
                );
                a.oval(x + 2.0, y + 2.0, 8.0, 5.0, 0x3c6c98);
                a.rect(x - 1.0, y - 1.0, 4.0, 4.0, 0xe0a840);
                a.rect(x + 4.0, y + 2.0, 4.0, 4.0, 0x4c8c54);
                a.oval(x - 8.0, y - 1.0, 4.0, 2.6, 0xf8f0e0);
                a.oval(x - 7.0, y - 4.0, 3.0, 3.0, 0xdca888);
                a.oval(x - 7.6, y - 5.4, 3.4, 2.4, 0xb83028);
            }
        }
    }
    for k in 0..30 {
        let (x, y) = (hash(k, 7, 1) * 176.0, 88.0 + hash(k, 8, 1) * 15.0);
        a.oval(
            x,
            y,
            2.4,
            1.6,
            [0x5c7a34, 0x4a6630, 0x70903e][k as usize % 3],
        );
    }
    a
}

/// The night outside; a door, and the light in it.
fn doorway(open: f32) -> (Art, V2) {
    let mut a = Art::new(0x141a3c, 0x2c3050);
    a.stars(40, 50.0, 8);
    a.moon(24.0, 20.0, 8.0, false, 0x181e42);
    a.hills(72.0, 9.0, 30.0, 4, 0x24382c, 0x141e18);
    for x in [12.0f32, 40.0] {
        a.oval(x, 76.0, 15.0, 11.0, 0x22342a);
        a.oval(x, 78.0, 3.0, 3.0, 0xffc060);
        a.glow(x, 78.0, 13.0, 0xffa040, 0.8);
    }
    a.hills(88.0, 3.0, 40.0, 7, 0x2c4430, 0x18241c);
    a.logs(64.0, 34.0, 104.0, 58.0);
    a.thatch((80.0, -8.0), (152.0, -12.0), 48.0, 28.0);
    a.pane(146.0, 54.0, 13.0, 13.0);
    let (x, y, w, h) = (92.0, 44.0, 32.0, 48.0);
    a.rect(x - 3.0, y - 3.0, w + 6.0, h + 3.0, 0x2c1c12);
    a.rect(x, y, w, h, 0xe89c48);
    a.rect(x + 2.0, y + 2.0, w - 4.0, h * 0.7, 0xffcc78);
    a.glow(
        x + w / 2.0,
        y + h * 0.6,
        34.0 + 34.0 * open,
        0xffb050,
        0.4 + 0.7 * open,
    );
    // and out over the grass
    a.poly(
        &[
            (x, 92.0),
            (x + w * open, 92.0),
            (x + w * open - 10.0, 104.0),
            (x - 34.0 * open, 104.0),
        ],
        0x8c7440,
    );
    (a, (x, y))
}
pub(super) fn home() -> Art {
    let (mut a, (x, y)) = doorway(1.0);
    // three pegs, and there is a hat on one
    for k in 0..3 {
        let p = x + 7.0 + k as f32 * 7.0;
        a.rect(p, y + 9.0, 1.6, 3.0, 0x6c4024);
    }
    a.poly(
        &[
            (x + 3.0, y + 14.0),
            (x + 13.0, y + 14.0),
            (x + 9.0, y + 5.0),
        ],
        0x34243c,
    );
    // three bowls
    a.rect(x + 17.0, y + 30.0, 14.0, 2.0, 0x6c4024);
    a.line((x + 19.0, y + 32.0), (x + 19.0, y + 47.0), 1.6, 0x6c4024);
    for k in 0..3 {
        let p = x + 19.5 + k as f32 * 4.4;
        a.oval(p, y + 28.6, 2.0, 1.6, 0x3c6c98);
        a.dot(p, y + 25.0, 0xfff4dc);
        a.dot(p + 0.8, y + 23.0, 0xfff4dc);
    }
    a.baba(x + 11.0, y + 47.0, 32.0, -1.0);
    // the door stands wide
    a.poly(
        &[
            (x + 32.0, y - 2.0),
            (x + 45.0, y + 3.0),
            (x + 45.0, y + 53.0),
            (x + 32.0, y + 48.0),
        ],
        0x4c6c3c,
    );
    a.line((x + 38.0, y + 1.0), (x + 38.0, y + 50.0), 1.0, 0x34502c);
    a.oval(x + 43.0, y + 27.0, 1.3, 1.3, 0xf0c850);
    // whoever it is, on the step, with a boot in one hand
    a.one(66.0, 101.0, 42.0, 0.04, 0x5a4438, 0xc89458, 0x5c3820, 1.0);
    a.line((72.0, 76.0), (79.0, 84.0), 3.0, 0x7c5c44);
    a.poly(
        &[
            (77.0, 83.0),
            (81.0, 83.0),
            (81.5, 88.0),
            (86.0, 90.0),
            (86.0, 92.0),
            (77.0, 92.0),
        ],
        0x34201a,
    );
    a
}
pub(super) fn chain() -> Art {
    let mut a = Art::new(0x2c1a14, 0x180e0c);
    a.glow(88.0, 52.0, 80.0, 0xc07038, 0.8);
    // close to: a round door, open by about so far
    a.egg(88.0, 54.0, 60.0, false);
    a.oval(90.0, 54.0, 38.0, 38.0, 0x34241a);
    a.oval(90.0, 54.0, 35.0, 35.0, 0xffd890);
    a.glow(116.0, 54.0, 34.0, 0xffe8b0, 0.6);
    a.oval(82.0, 54.0, 27.0, 34.6, 0x2c5c44);
    a.oval(81.0, 54.0, 25.0, 32.6, 0x3c7c58);
    for k in 0..5 {
        let x = 63.0 + k as f32 * 9.0;
        let r = (1.0 - ((x - 81.0) / 25.0).powi(2)).max(0.0).sqrt() * 31.0;
        a.line((x, 54.0 - r), (x, 54.0 + r), 1.0, 0x2c6448);
    }
    a.oval(100.0, 58.0, 3.0, 3.0, 0xa87820);
    a.oval(99.4, 57.2, 1.6, 1.6, 0xffe890);
    // somebody is there: an eye, and four small fingers
    a.oval(116.0, 47.0, 5.6, 7.0, 0x5c3c20);
    a.oval(116.0, 47.0, 4.4, 5.6, 0xfff8e4);
    a.oval(115.0, 47.6, 2.2, 3.2, 0x2c1c14);
    a.dot(114.0, 46.0, 0xffffff);
    a.line((111.0, 39.6), (121.0, 38.0), 1.6, STRAW[1]);
    for k in 0..4 {
        a.line(
            (110.0, 64.0 + k as f32 * 3.0),
            (105.0, 64.4 + k as f32 * 3.0),
            2.0,
            LEG[k % 2],
        );
    }
    // the chain
    for k in 0..9 {
        let u = k as f32 / 8.0;
        let (x, y) = (102.0 + u * 23.0, 34.0 + (u * PI).sin() * 5.0 + u * 2.0);
        a.oval(x, y, 2.4, 1.7, 0x8c6018);
        a.oval(x, y, 1.6, 0.8, if k % 2 == 0 { 0xffe080 } else { 0xd8a030 });
    }
    a.rect(98.0, 31.0, 5.0, 6.0, 0xb88828);
    a.rect(124.0, 33.0, 5.0, 6.0, 0xb88828);
    a.blades(98.0, 5, [0x9c8448, 0xc8b060, 0x7c6438]);
    a
}
/// Sunrise. It is not Button.
pub(super) fn hen() -> Art {
    let mut a = Art::new(0x5870a8, 0xffc890);
    a.glow(150.0, 60.0, 60.0, 0xffd890, 1.0);
    a.oval(150.0, 58.0, 9.0, 9.0, 0xfff0c0);
    a.hills(64.0, 7.0, 30.0, 4, 0x7c9458, 0x4c7040);
    a.hills(76.0, 3.0, 50.0, 7, 0x6c9448, 0x3c6430);
    a.egg(54.0, 68.0, 23.0, false);
    a.glow(56.0, 72.0, 22.0, 0xffc060, 0.5);
    for k in 0..12 {
        let u = k as f32 / 11.0;
        let y = 92.0 + (hash(k, 3, 6) - 0.5) * 6.0;
        a.line(
            (20.0 + u * 54.0, y),
            (36.0 + u * 54.0, y + (hash(k, 5, 6) - 0.5) * 12.0),
            3.0,
            [0x8a6c4c, 0x6c5238, 0xa48460][k as usize % 3],
        );
    }
    // the hen: her wings let down as far as they will go, which is not far
    let (d, m, l) = (0x5c2c18, 0x8c4c28, 0xc07c44);
    a.poly(
        &[
            (38.0, 30.0),
            (24.0, 18.0),
            (26.0, 34.0),
            (22.0, 40.0),
            (40.0, 42.0),
        ],
        d,
    );
    a.oval(52.0, 36.0, 19.0, 12.0, m);
    a.oval(56.0, 33.0, 13.0, 8.0, l);
    a.oval(66.0, 26.0, 7.0, 11.0, m);
    a.oval(69.0, 16.0, 6.4, 6.4, l);
    for k in 0..3 {
        let x = 65.0 + k as f32 * 4.0;
        a.oval(x, 9.4 - (k == 1) as i32 as f32 * 1.6, 2.2, 3.0, 0xd83828);
    }
    a.oval(73.0, 23.0, 1.8, 3.0, 0xd83828);
    a.poly(&[(75.0, 14.0), (82.0, 17.0), (75.0, 19.0)], 0xf0b840);
    // (somebody sensible is looking out of that eye, and wishing it were not)
    a.oval(71.0, 14.4, 2.4, 2.4, 0xfffcf0);
    a.dot(71.6, 14.4, INK);
    a.line((68.0, 10.8), (73.6, 12.2), 1.0, d);
    for (x, y) in [
        (36.0f32, 40.0f32),
        (42.0, 44.0),
        (49.0, 46.0),
        (56.0, 46.0),
        (63.0, 43.0),
    ] {
        a.poly(&[(x - 4.0, y - 8.0), (x + 4.0, y - 8.0), (x, y + 5.0)], m);
        a.line((x, y - 6.0), (x, y + 3.0), 1.0, l);
    }
    for k in 0..16 {
        let (u, v) = (hash(k, 1, 9), hash(k, 2, 9));
        let (x, y) = (40.0 + u * 26.0, 29.0 + v * 12.0);
        a.line((x, y), (x + 2.0, y + 1.6), 1.0, d);
    }
    // the boy, in his nightshirt, with both arms out
    let (x, y) = (126.0, 97.0);
    for s in [-3.0f32, 4.0] {
        a.line((x + s, y - 12.0), (x + s, y), 2.6, 0xe0a880);
        a.line((x + s, y), (x + s - 3.0, y), 2.0, 0xe0a880);
    }
    a.poly(
        &[
            (x - 8.0, y - 10.0),
            (x - 5.0, y - 34.0),
            (x + 6.0, y - 34.0),
            (x + 10.0, y - 10.0),
        ],
        0xf4ecdc,
    );
    a.poly(
        &[
            (x + 2.0, y - 10.0),
            (x + 3.0, y - 33.0),
            (x + 6.0, y - 34.0),
            (x + 10.0, y - 10.0),
        ],
        0xc8c4d0,
    );
    a.line((x - 4.0, y - 31.0), (x - 19.0, y - 38.0), 4.4, 0xf4ecdc);
    a.line((x + 4.0, y - 31.0), (x - 14.0, y - 26.0), 4.4, 0xdcd6d8);
    a.oval(x - 21.0, y - 39.0, 2.2, 2.2, 0xe0a880);
    a.oval(x - 16.0, y - 25.0, 2.2, 2.2, 0xe0a880);
    a.oval(x, y - 41.0, 6.4, 7.0, 0xe8b48c);
    a.oval(x + 1.4, y - 45.0, 6.8, 4.6, 0xc08848);
    for k in 0..5 {
        a.line(
            (x + 1.0, y - 46.0),
            (x - 4.0 + k as f32 * 3.4, y - 52.0 + (k % 2) as f32 * 2.0),
            1.2,
            0xd8a058,
        );
    }
    a.dot(x - 3.6, y - 41.0, INK);
    a.oval(x - 3.0, y - 37.4, 1.8, 2.2, 0x7c2c24);
    a.blades(92.0, 3, [0x4c7c38, 0x74a04c, 0x34582c]);
    a
}
/// It has got over the sill.
pub(super) fn small() -> Art {
    let mut a = Art::new(0x6c94c8, 0xe0e8c8);
    a.hills(50.0, 8.0, 30.0, 12, 0x7ca060, 0x44703c);
    a.hills(72.0, 3.0, 50.0, 7, 0x74a04c, 0x406c34);
    // the big one behind it: its knees, and the edge of its eaves
    a.rect(0.0, 0.0, 176.0, 12.0, 0x34241a);
    a.thatch((-20.0, -26.0), (196.0, -28.0), 42.0, 0.0);
    a.claw((22.0, 10.0), (18.0, 86.0), 9.0);
    a.claw((152.0, 10.0), (158.0, 87.0), 9.0);
    // the shell, with the way out of it
    a.egg_below(56.0, 80.0, 17.0, |x| {
        67.0 + 5.0 * ((x / 7.0).fract() - 0.5).abs()
    });
    a.oval(60.0, 84.0, 9.6, 9.6, 0xb09468);
    a.oval(60.0, 84.0, 8.4, 8.4, 0x4a3020);
    a.oval(86.0, 95.0, 5.0, 2.0, 0xf0e4c8);
    a.oval(38.0, 98.0, 4.0, 1.8, 0xe4d4b0);
    a.chick(108.0, 94.0, 32.0, 0.75);
    a.blades(92.0, 3, [0x4c7c38, 0x74a04c, 0x34582c]);
    a
}
