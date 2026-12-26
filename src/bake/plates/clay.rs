//! What is held up in *The One Who Said No* (`web/studio/plan.txt`): men of
//! clay, the orders that are hung about their necks, and one who will not.
use super::*;

const INK: u32 = 0x1c1410;
const CLAY: [u32; 3] = [0x8c4c2c, 0xb4683c, 0xd08c5c];
const SKIN: u32 = 0xc08a64;

/// What is stamped on a slip: take it up, to the well, fill it, home, put
/// it down, the cat, stop.
const SIGNS: &[u8] = b"twfhpcs";

/// Six slips at most, `-` where there is none.
pub(super) fn orders_of(s: &str) -> bool {
    s.len() == 6 && s.bytes().all(|c| c == b'-' || SIGNS.contains(&c))
}

impl Art {
    /// A man of clay, feet at (x, y), `h` high; his arms by his sides (0),
    /// up (1), or one hand out before him (2).
    fn clay(&mut self, x: f32, y: f32, h: f32, side: f32, arms: u8, dim: f32) {
        let c = CLAY.map(|c| {
            let v = mix(rgb(c), rgb(0x141018), dim);
            (v[0] as u32) << 16 | (v[1] as u32) << 8 | v[2] as u32
        });
        for d in [-1.0f32, 1.0] {
            self.line(
                (x + d * h * 0.07, y - h * 0.4),
                (x + d * h * 0.08, y - 1.0),
                h * 0.1,
                c[0],
            );
        }
        self.poly(
            &[
                (x - h * 0.16, y - h * 0.32),
                (x - h * 0.19, y - h * 0.74),
                (x - h * 0.1, y - h * 0.81),
                (x + h * 0.1, y - h * 0.81),
                (x + h * 0.19, y - h * 0.74),
                (x + h * 0.16, y - h * 0.32),
            ],
            c[1],
        );
        // his coat, of little plates
        for r in 0..4 {
            for k in 0..5 {
                let u = (k as f32 - 2.0) * h * 0.066;
                let v = y - h * (0.38 + r as f32 * 0.105);
                self.rect(
                    x + u - h * 0.025,
                    v - h * 0.08,
                    h * 0.05,
                    h * 0.08,
                    c[if (r + k) % 2 == 0 { 2 } else { 0 }],
                );
            }
        }
        for d in [-1.0f32, 1.0] {
            let s = (x + d * h * 0.19, y - h * 0.72);
            let e = match arms {
                1 => (x + d * h * 0.25, y - h * 1.1),
                2 if d == side => (x + d * h * 0.42, y - h * 0.62),
                _ => (x + d * h * 0.22, y - h * 0.38),
            };
            self.line(s, e, h * 0.085, c[1]);
            self.oval(e.0, e.1, h * 0.055, h * 0.055, c[2]);
        }
        let hy = y - h * 0.91;
        self.oval(x, hy, h * 0.1, h * 0.115, c[1]);
        self.oval(
            x + side * h * 0.025,
            hy + h * 0.01,
            h * 0.07,
            h * 0.09,
            c[2],
        );
        self.oval(
            x - side * h * 0.02,
            hy - h * 0.12,
            h * 0.05,
            h * 0.045,
            c[0],
        );
        for d in [-1.0f32, 1.0] {
            self.dot(x + side * h * 0.035 + d * h * 0.035, hy, INK);
        }
        self.line(
            (x + side * h * 0.01, hy + h * 0.05),
            (x + side * h * 0.06, hy + h * 0.05),
            1.0,
            INK,
        );
    }
    /// Ishkeva: an apron, grey hair tied up in a rag, and clay to the elbow.
    fn potter(&mut self, x: f32, y: f32, h: f32, side: f32) {
        self.one(x, y, h, 0.0, 0x3c4c5c, 0x5c7080, 0xa8a49c, side);
        self.poly(
            &[
                (x - h * 0.09, y - h * 0.7),
                (x + h * 0.09, y - h * 0.7),
                (x + h * 0.14, y - h * 0.12),
                (x - h * 0.14, y - h * 0.12),
            ],
            0xb89468,
        );
        for k in 0..6 {
            self.oval(
                x + (hash(k, 1, 5) - 0.5) * h * 0.18,
                y - h * (0.18 + hash(k, 2, 5) * 0.4),
                h * 0.022,
                h * 0.018,
                CLAY[0],
            );
        }
        let hy = y - h * 0.92;
        self.poly(
            &[
                (x - h * 0.1, hy - h * 0.03),
                (x - h * 0.05, hy - h * 0.12),
                (x + h * 0.06, hy - h * 0.12),
                (x + h * 0.1, hy - h * 0.03),
            ],
            0xb03c2c,
        );
        self.oval(
            x - side * h * 0.1,
            hy - h * 0.06,
            h * 0.035,
            h * 0.03,
            0xb03c2c,
        );
        self.dot(x + side * h * 0.055, hy + h * 0.01, INK);
    }
    fn kiln(&mut self, x: f32, y: f32, r: f32, lit: f32) {
        self.oval(x, y - r * 0.4, r, r * 0.95, 0x5c3424);
        self.rect(x - r, y - r * 0.4, r * 2.0, r * 0.4, 0x5c3424);
        self.rect(x - r * 0.26, y - r * 1.75, r * 0.52, r * 0.6, 0x4c2c20);
        for q in 0..7 {
            let v = y - q as f32 * r * 0.19;
            let w = if q < 3 {
                r
            } else {
                r * (1.0 - ((q - 2) as f32 * 0.2).powi(2)).max(0.1).sqrt()
            };
            for k in 0..9 {
                let u = x - w + (k as f32 + 0.5 * (q % 2) as f32) * w * 0.24;
                if u < x + w - 3.0 {
                    self.rect(
                        u,
                        v - r * 0.16,
                        w * 0.2,
                        r * 0.14,
                        [0x7c4830, 0x8c5438, 0x6c3c28][((k + q * 2) % 3) as usize],
                    );
                }
            }
        }
        self.oval(x, y - r * 0.3, r * 0.3, r * 0.34, 0xf0a040);
        self.rect(x - r * 0.3, y - r * 0.3, r * 0.6, r * 0.3, 0xf0a040);
        self.oval(x, y - r * 0.16, r * 0.17, r * 0.2, 0xfff0b0);
        self.glow(x, y - r * 0.2, r * 2.2, 0xff8030, lit);
    }
    fn thorn(&mut self, x: f32, y: f32, h: f32, white: bool) {
        let limb = [
            ((0.0f32, 0.0f32), (0.06f32, 0.42f32), 0.1f32),
            ((0.06, 0.42), (-0.24, 0.74), 0.06),
            ((0.06, 0.42), (0.3, 0.7), 0.06),
            ((-0.24, 0.74), (-0.5, 0.82), 0.035),
            ((-0.24, 0.74), (-0.1, 1.0), 0.035),
            ((0.3, 0.7), (0.56, 0.8), 0.035),
            ((0.3, 0.7), (0.18, 0.98), 0.035),
        ];
        for (a, b, w) in limb {
            self.line(
                (x + a.0 * h, y - a.1 * h),
                (x + b.0 * h, y - b.1 * h),
                (w * h).max(1.0),
                0x3c2c24,
            );
        }
        for k in 0..if white { 90 } else { 26 } {
            let a = hash(k, 1, 41) * TAU;
            let r = hash(k, 2, 41).sqrt();
            let q = (
                x + a.cos() * r * h * 0.58,
                y - h * 0.8 + a.sin() * r * h * 0.28,
            );
            if white {
                let c = [0xf4ece0, 0xe8d0cc, 0xffffff, 0x5c7048][(k % 4) as usize];
                self.oval(q.0, q.1, 2.2, 1.8, c);
            } else {
                self.line(q, (q.0 + 3.0, q.1 - 2.0), 1.0, 0x5c4838);
            }
        }
    }
}

/// The yard of the Kiln: they stand in rows with their backs to one, all
/// but one of them.
pub(super) fn yard() -> Art {
    let mut a = Art::new(0xd07848, 0xf0c078);
    a.oval(26.0, 40.0, 12.0, 12.0, 0xfff0b8);
    a.glow(26.0, 40.0, 70.0, 0xffc870, 0.5);
    a.hills(52.0, 9.0, 34.0, 6, 0xa85c40, 0x7c3c2c);
    a.kiln(142.0, 66.0, 24.0, 0.6);
    for k in 0..7 {
        let t = k as f32;
        a.oval(
            142.0 + t * 3.0,
            20.0 - t * 3.4,
            4.0 + t,
            3.0 + t * 0.6,
            0x9c7468,
        );
    }
    a.hills(68.0, 2.0, 50.0, 8, 0xb06844, 0x74402c);
    for row in 0..3 {
        let y = 72.0 + row as f32 * 13.0;
        let h = 27.0 + row as f32 * 8.0;
        for k in 0..8 {
            let x = 8.0 + k as f32 * (19.0 + row as f32 * 3.0) - row as f32 * 5.0;
            a.oval(x + 4.0, y, h * 0.3, 1.8, 0x5c2c20);
            let his = row == 2 && k == 3;
            a.clay(x, y, h, 1.0, 0, if his { 0.0 } else { 0.3 });
            if !his {
                // (the back of a head)
                a.oval(x, y - h * 0.91, h * 0.1, h * 0.115, 0x7c4830);
                a.oval(x, y - h * 1.02, h * 0.05, h * 0.045, 0x5c3424);
            } else {
                a.clay(x, y, h, -1.0, 2, 0.0);
            }
        }
    }
    a
}

/// A sign as it is stamped in a slip.
fn sign(a: &mut Art, c: u8, x: f32, y: f32) {
    let jar = |a: &mut Art, x: f32, y: f32, s: f32| {
        a.oval(x, y, 5.0 * s, 5.4 * s, INK);
        a.rect(x - 2.4 * s, y - 8.0 * s, 4.8 * s, 3.4 * s, INK);
        a.oval(x, y, 3.2 * s, 3.6 * s, CLAY[1]);
    };
    let arrow = |a: &mut Art, x: f32, y: f32, d: f32| {
        a.line((x, y - d * 6.0), (x, y + d * 6.0), 2.0, INK);
        a.poly(
            &[
                (x - 4.0, y + d * 4.0),
                (x + 4.0, y + d * 4.0),
                (x, y + d * 9.0),
            ],
            INK,
        );
    };
    match c {
        b't' => {
            jar(a, x - 5.0, y + 3.0, 1.0);
            arrow(a, x + 7.0, y, -1.0);
        }
        b'p' => {
            jar(a, x - 5.0, y + 3.0, 1.0);
            arrow(a, x + 7.0, y - 1.0, 1.0);
        }
        b'w' => {
            // a well, with its little roof
            a.rect(x - 8.0, y + 2.0, 16.0, 7.0, INK);
            a.rect(x - 6.0, y + 4.0, 12.0, 1.6, CLAY[1]);
            for d in [-7.0f32, 7.0] {
                a.line((x + d, y + 2.0), (x + d, y - 5.0), 1.6, INK);
            }
            a.poly(
                &[(x - 10.0, y - 4.0), (x, y - 11.0), (x + 10.0, y - 4.0)],
                INK,
            );
        }
        b'h' => {
            // the kiln, and smoke
            a.oval(x, y + 2.0, 8.0, 7.0, INK);
            a.rect(x - 8.0, y + 2.0, 16.0, 7.0, INK);
            a.rect(x - 2.4, y + 3.0, 4.8, 6.0, CLAY[1]);
            a.rect(x - 2.0, y - 9.0, 4.0, 6.0, INK);
        }
        b'f' => {
            jar(a, x, y + 3.0, 1.1);
            for k in 0..3 {
                let u = x - 6.0 + k as f32 * 6.0;
                a.line((u, y - 11.0), (u - 1.0, y - 7.0), 1.6, INK);
            }
        }
        b'c' => {
            a.oval(x, y + 4.0, 7.0, 5.0, INK);
            a.oval(x + 5.0, y - 3.0, 4.4, 4.0, INK);
            for d in [2.0f32, 7.0] {
                a.poly(
                    &[
                        (x + d - 1.6, y - 5.0),
                        (x + d, y - 10.0),
                        (x + d + 2.0, y - 5.0),
                    ],
                    INK,
                );
            }
            a.line((x - 6.0, y + 4.0), (x - 10.0, y - 5.0), 1.8, INK);
            a.dot(x + 4.0, y - 3.0, CLAY[2]);
            a.dot(x + 7.0, y - 3.0, CLAY[2]);
        }
        b's' => {
            // a hand
            a.oval(x, y + 3.0, 5.4, 5.4, INK);
            for k in 0..4 {
                let u = x - 4.2 + k as f32 * 2.8;
                a.line((u, y + 1.0), (u, y - 8.0 + (k % 3) as f32), 1.8, INK);
            }
            a.line((x + 5.0, y + 4.0), (x + 9.0, y - 1.0), 2.0, INK);
        }
        _ => {}
    }
}

/// The rack, and the slips that have been hung on it so far.
pub(super) fn orders(s: &[u8]) -> Art {
    let mut a = Art::new(0x5c3c30, 0x2c1c18);
    a.glow(30.0, 90.0, 110.0, 0xff9040, 0.7);
    for y in [6.0f32, 53.0] {
        a.line((4.0, y), (172.0, y), 4.0, 0x7c5834);
        a.line((4.0, y - 1.0), (172.0, y - 1.0), 1.0, 0xa87c4c);
    }
    for x in [5.0f32, 171.0] {
        a.line((x, 0.0), (x, 104.0), 4.0, 0x5c3c24);
    }
    for (k, &c) in s.iter().enumerate() {
        let x = 36.0 + (k % 3) as f32 * 52.0;
        let y = 30.0 + (k / 3) as f32 * 47.0;
        a.line((x, y - 24.0), (x, y - 15.0), 1.0, 0xd8c8a0);
        if c == b'-' {
            // (a nail, waiting)
            a.oval(x, y - 22.0, 2.0, 2.0, 0x8c8880);
            a.line((x, y - 24.0), (x, y - 15.0), 1.0, 0x4c3024);
            continue;
        }
        a.poly(
            &[
                (x - 19.0, y - 15.0),
                (x + 18.0, y - 16.0),
                (x + 20.0, y + 14.0),
                (x - 18.0, y + 16.0),
            ],
            CLAY[0],
        );
        a.poly(
            &[
                (x - 18.0, y - 14.0),
                (x + 17.0, y - 15.0),
                (x + 18.0, y + 12.0),
                (x - 17.0, y + 14.0),
            ],
            CLAY[2],
        );
        a.oval(x, y - 12.0, 1.6, 1.6, 0x2c1c18);
        sign(&mut a, c, x, y + 1.0);
    }
    a
}

/// Red earth, the roots of a thorn; and what the spade turned up.
pub(super) fn ring() -> Art {
    let mut a = Art::new(0x7c3424, 0x4c2018);
    for k in 0..150 {
        let (x, y) = (hash(k, 1, 3) * 176.0, hash(k, 2, 3) * 104.0);
        let c = [0x8c4430, 0x6c2c20, 0xa05838][(k % 3) as usize];
        a.oval(
            x,
            y,
            3.0 + hash(k, 3, 3) * 7.0,
            2.0 + hash(k, 4, 3) * 3.0,
            c,
        );
    }
    for (p, q, w) in [
        ((0.0f32, 12.0f32), (58.0f32, 30.0f32), 5.0f32),
        ((58.0, 30.0), (84.0, 22.0), 3.0),
        ((58.0, 30.0), (72.0, 58.0), 3.0),
        ((176.0, 20.0), (132.0, 34.0), 4.0),
        ((132.0, 34.0), (118.0, 60.0), 2.4),
    ] {
        a.line(p, q, w, 0x2c1c18);
        a.line((p.0, p.1 - 1.0), (q.0, q.1 - 1.0), 1.0, 0x5c4434);
    }
    a.glow(92.0, 62.0, 60.0, 0xffd090, 0.7);
    // a hand, with the clay still on it
    a.poly(
        &[(60.0, 104.0), (66.0, 78.0), (112.0, 74.0), (124.0, 104.0)],
        SKIN,
    );
    a.oval(90.0, 76.0, 27.0, 15.0, SKIN);
    for k in 0..4 {
        let x = 70.0 + k as f32 * 12.0;
        a.line(
            (x, 72.0),
            (
                x - 4.0 + k as f32 * 2.0,
                50.0 + (k as f32 - 1.5).abs() * 4.0,
            ),
            9.0,
            SKIN,
        );
    }
    a.line((112.0, 84.0), (130.0, 66.0), 9.0, SKIN);
    for k in 0..24 {
        let u = 64.0 + hash(k, 5, 9) * 54.0;
        a.oval(u, 74.0 + hash(k, 6, 9) * 26.0, 2.6, 1.6, 0x8c4430);
    }
    // it is too big for a woman, and it has been mended
    a.oval(91.0, 75.0, 11.0, 7.0, 0x5c2c14);
    a.oval(91.0, 73.6, 11.0, 7.0, 0xc87838);
    a.oval(91.0, 73.8, 7.6, 4.2, 0x9c6848);
    a.oval(86.0, 69.0, 2.6, 1.6, 0xf8d8a0);
    a.rect(98.0, 71.0, 3.0, 5.0, 0xe0a058);
    a
}

/// The north road, by night: they do not hurry.
pub(super) fn road() -> Art {
    let mut a = Art::new(0x101428, 0x34344c);
    a.stars(60, 40.0, 3);
    a.moon(30.0, 18.0, 7.0, false, 0x181c30);
    a.hills(52.0, 16.0, 30.0, 4, 0x24283c, 0x181828);
    // what is in the way: an inn, with people in it
    a.rect(118.0, 34.0, 46.0, 26.0, 0x2c1c1c);
    a.poly(&[(112.0, 35.0), (141.0, 17.0), (170.0, 35.0)], 0x201418);
    for x in [125.0f32, 139.0, 153.0] {
        a.rect(x, 41.0, 7.0, 9.0, 0xf0b850);
        a.rect(x + 3.0, 41.0, 1.0, 9.0, 0x2c1c1c);
        a.glow(x + 3.0, 45.0, 22.0, 0xffb050, 0.5);
    }
    a.hills(62.0, 2.0, 60.0, 9, 0x4c302c, 0x241818);
    a.poly(
        &[(0.0, 104.0), (124.0, 60.0), (138.0, 60.0), (120.0, 104.0)],
        0x5c3c34,
    );
    // one behind another, and all with the same foot
    for k in (0..7).rev() {
        let t = 1.0 - 0.72f32.powi(k);
        let (x, y) = (22.0 + t * 112.0, 102.0 - t * 42.0);
        let h = 56.0 * (1.0 - t * 0.86);
        a.oval(x + h * 0.1, y, h * 0.3, 1.4, 0x1c1010);
        a.clay(x, y, h, 1.0, 0, 0.3 + t * 0.3);
        // (their eyes are of a colour)
        a.dot(x + h * 0.07, y - h * 0.91, 0xffa040);
    }
    a
}

/// Forty of them, with their hands up.
pub(super) fn why() -> Art {
    let mut a = Art::new(0x1c1c38, 0x4c3c50);
    a.stars(50, 34.0, 8);
    a.hills(50.0, 8.0, 40.0, 2, 0x2c2838, 0x201c2c);
    for row in 0..4 {
        let y = 56.0 + row as f32 * 16.0;
        let h = 26.0 + row as f32 * 6.0;
        for k in 0..11 {
            let x = 6.0 + k as f32 * 17.0 + (row % 2) as f32 * 8.0 - 4.0;
            a.clay(x, y, h, -1.0, 1, 0.45 - row as f32 * 0.12);
        }
    }
    // a small man on a box, who had not thought
    a.glow(148.0, 78.0, 40.0, 0xffb050, 0.8);
    a.rect(136.0, 90.0, 24.0, 14.0, 0x5c4028);
    a.rect(136.0, 90.0, 24.0, 3.0, 0x8c6840);
    a.one(148.0, 91.0, 42.0, 0.05, 0x8c2c24, 0xb44838, 0x2c2420, -1.0);
    a.rect(141.5, 46.0, 13.0, 4.0, 0x3c2c28);
    a.poly(&[(151.0, 48.0), (160.0, 34.0), (155.0, 48.0)], 0xe8dcc0);
    a.lamp(134.0, 70.0, 14.0);
    a.line((143.0, 66.0), (134.0, 70.0), 2.4, 0xb44838);
    a
}

/// Two at one wheel, and neither of them is right.
pub(super) fn handle() -> Art {
    let mut a = Art::new(0x3c241c, 0x6c4430);
    a.kiln(28.0, 86.0, 26.0, 0.9);
    for (y, n) in [(22.0f32, 7), (42.0, 6)] {
        a.rect(70.0, y, 100.0, 2.6, 0x7c5834);
        for k in 0..n {
            let x = 78.0 + k as f32 * 14.0;
            let c = CLAY[(k % 3) as usize];
            a.oval(x, y - 5.0, 4.4, 4.8, c);
            a.rect(x - 2.4, y - 12.0, 4.8, 4.0, c);
            // (the handles go now the one way, now the other)
            let d = if k % 2 == 0 { 1.0 } else { -1.0 };
            a.line((x + d * 4.0, y - 8.0), (x + d * 7.0, y - 5.0), 1.0, c);
            a.line((x + d * 7.0, y - 5.0), (x + d * 4.0, y - 2.0), 1.0, c);
        }
    }
    a.hills(88.0, 1.0, 40.0, 3, 0x5c3828, 0x3c241c);
    a.potter(82.0, 100.0, 58.0, 1.0);
    a.clay(142.0, 100.0, 60.0, -1.0, 2, 0.0);
    a.line((90.0, 60.0), (104.0, 64.0), 4.0, 0xb06c4c);
    // the pot in the middle; it has got one on each side
    a.rect(104.0, 78.0, 18.0, 22.0, 0x4c3424);
    a.oval(113.0, 78.0, 13.0, 3.0, 0x7c5834);
    a.oval(113.0, 68.0, 9.0, 8.4, CLAY[2]);
    a.rect(108.5, 56.0, 9.0, 7.0, CLAY[2]);
    a.oval(113.0, 56.0, 5.4, 1.8, CLAY[0]);
    for d in [-1.0f32, 1.0] {
        a.line(
            (113.0 + d * 8.0, 62.0),
            (113.0 + d * 14.0, 66.0),
            2.0,
            CLAY[1],
        );
        a.line(
            (113.0 + d * 14.0, 66.0),
            (113.0 + d * 8.0, 72.0),
            2.0,
            CLAY[1],
        );
    }
    a.glow(113.0, 60.0, 50.0, 0xffc070, 0.4);
    a
}

/// Under the thorn; it is March, and it has come out white.
pub(super) fn thorn() -> Art {
    let mut a = Art::new(0x90b0c8, 0xf0dcc0);
    a.hills(60.0, 8.0, 44.0, 5, 0xa87458, 0x7c4838);
    a.hills(76.0, 3.0, 60.0, 7, 0xb87048, 0x844834);
    a.thorn(108.0, 82.0, 66.0, true);
    a.oval(108.0, 86.0, 34.0, 7.0, 0x9c5438);
    a.oval(108.0, 84.0, 30.0, 5.0, 0xb46c48);
    for k in 0..34 {
        let x = 74.0 + hash(k, 1, 12) * 70.0;
        a.oval(x, 80.0 + hash(k, 2, 12) * 12.0, 1.4, 0.9, 0xf8f0e8);
    }
    a.potter(52.0, 98.0, 54.0, 1.0);
    // two cups; one of them has its handle on the wrong side
    for (x, d) in [(80.0f32, 1.0f32), (92.0, 1.0)] {
        a.rect(x - 3.0, 90.0, 6.0, 7.0, CLAY[1]);
        a.oval(x, 90.0, 3.0, 1.2, CLAY[0]);
        a.line((x + d * 3.0, 91.0), (x + d * 6.0, 93.0), 1.0, CLAY[1]);
        a.line((x + d * 6.0, 93.0), (x + d * 3.0, 95.0), 1.0, CLAY[1]);
    }
    a.line((86.0, 91.0), (83.4, 93.0), 1.0, CLAY[2]);
    a
}

/// What forty men of clay would like to do.
pub(super) fn forty() -> Art {
    let mut a = Art::new(0x7cb0d0, 0xf4e0b0);
    a.hills(46.0, 10.0, 40.0, 11, 0xb07c58, 0x8c5840);
    a.kiln(152.0, 58.0, 18.0, 0.2);
    a.hills(62.0, 3.0, 60.0, 13, 0xc08050, 0x844c34);
    // one flies a kite
    a.clay(28.0, 74.0, 32.0, 1.0, 1, 0.0);
    a.line((36.0, 39.0), (66.0, 14.0), 1.0, 0xf0e8d8);
    a.poly(
        &[(66.0, 4.0), (74.0, 13.0), (66.0, 24.0), (59.0, 13.0)],
        0xc83c2c,
    );
    a.poly(&[(66.0, 4.0), (66.0, 24.0), (59.0, 13.0)], 0xe8b040);
    for k in 0..4 {
        a.dot(66.0 + (k % 2) as f32 * 3.0, 27.0 + k as f32 * 3.0, 0xc83c2c);
    }
    // one has got a hen
    a.clay(74.0, 80.0, 36.0, 1.0, 2, 0.0);
    a.oval(91.0, 56.0, 6.0, 4.4, 0xf0ece0);
    a.oval(96.0, 51.6, 2.6, 2.6, 0xf0ece0);
    a.dot(96.0, 48.6, 0xc83c2c);
    a.dot(99.0, 52.0, 0xe8a030);
    // one is lying down, and looks at a cloud
    a.oval(126.0, 45.0 - 24.0, 15.0, 5.0, 0xf8f4ec);
    a.oval(134.0, 18.0, 8.0, 5.0, 0xf8f4ec);
    a.line((102.0, 88.0), (134.0, 88.0), 8.0, CLAY[1]);
    a.oval(140.0, 86.0, 5.4, 5.0, CLAY[2]);
    a.dot(140.0, 84.0, INK);
    a.line((133.0, 84.0), (142.0, 80.0), 3.0, CLAY[1]);
    // and one is still thinking about it
    a.rect(38.0, 90.0, 18.0, 9.0, 0x8c8478);
    a.clay(47.0, 98.0, 36.0, -1.0, 2, 0.0);
    a.line((32.0, 76.0), (43.0, 69.0), 3.4, CLAY[1]);
    for k in 0..12 {
        let x = 6.0 + k as f32 * 14.0;
        a.dot(x, 97.0 + (k % 3) as f32 * 2.0, 0xf0d060);
    }
    a
}
