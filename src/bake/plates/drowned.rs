//! *The Man Who Drowned Twice* (`web/studio/plan.txt`): two windows with a
//! canal between them; a pair of boots; and a tin of violets.
use super::*;

const NIGHT: (u32, u32) = (0x10142c, 0x2c2c50);

impl Art {
    /// The canal by night, a shop on the right of it and the Hives on the
    /// left; `far`, `near`: what is lit, if anything.
    fn canal(&mut self, far: Option<u32>, near: Option<u32>) {
        self.stars(46, 34.0, 11);
        self.moon(92.0, 17.0, 7.0, false, 0x161a34);
        // the Hives: tower on tower, and washing between
        for (x, y, w, c, d) in [
            (-4.0f32, 8.0f32, 30.0f32, 0x241e3au32, 0x1c1830u32),
            (24.0, 20.0, 26.0, 0x2c2444, 0x201a34),
            (48.0, 34.0, 22.0, 0x342a4c, 0x261f3c),
        ] {
            self.rect(x, y, w, 80.0 - y, c);
            self.rect(x + w - 6.0, y, 6.0, 80.0 - y, d);
            self.rect(x - 1.0, y - 2.0, w + 2.0, 2.0, 0x443858);
            let (mut v, mut n) = (y + 6.0, 0);
            while v < 72.0 {
                for k in 0..(w as i32 / 8) {
                    let u = x + 3.0 + k as f32 * 8.0;
                    let on = hash(k + x as i32, n, 5) > 0.8;
                    self.rect(u, v, 3.0, 5.0, if on { 0xc88c48 } else { 0x14122a });
                }
                v += 11.0;
                n += 1;
            }
        }
        for k in 0..9 {
            let x = 26.0 + k as f32 * 2.6;
            self.dot(x, 26.0 + (k as f32 * 0.8).sin(), 0x5c5470);
            if k % 3 == 1 {
                self.rect(x, 27.0, 3.0, 5.0, [0x8c7c94, 0x74506c, 0x506480][k / 3]);
            }
        }
        // the water
        for y in 78..104 {
            for x in 0..W as i32 {
                let r =
                    wave(x as f32 / 9.0 + y as f32 * 0.7, y as u32) * 0.5 + hash(x / 3, y, 8) * 0.3;
                let c = mix(rgb(0x141a38), rgb(0x34406c), r);
                if let Some(p) = self.at(x, y) {
                    *p = c;
                }
            }
        }
        // the shop, and its step; ribbon in the window
        self.rect(118.0, 22.0, 60.0, 60.0, 0x5c3c4c);
        self.rect(118.0, 22.0, 4.0, 60.0, 0x74505c);
        for k in 0..8 {
            self.poly(
                &[
                    (114.0 + k as f32 * 8.0, 24.0),
                    (118.0 + k as f32 * 8.0, 15.0),
                    (124.0 + k as f32 * 8.0, 24.0),
                ],
                if k % 2 == 0 { 0x7c3c38 } else { 0x643030 },
            );
        }
        self.rect(110.0, 80.0, 70.0, 6.0, 0x544858);
        self.rect(110.0, 80.0, 70.0, 1.5, 0x7c6c78);
        let room = near.map_or(0x1c1830, |_| 0xb87840);
        self.rect(128.0, 36.0, 30.0, 34.0, 0x3c2834);
        self.rect(130.0, 38.0, 26.0, 28.0, room);
        for (k, c) in [0x4870b0u32, 0xc84858, 0xd8b048, 0x58885c]
            .into_iter()
            .enumerate()
        {
            let x = 133.0 + k as f32 * 6.0;
            for y in 0..11 {
                let c = if near.is_some() { c } else { 0x342c44 };
                self.rect(
                    x + (y as f32 * 0.9 + k as f32).sin(),
                    38.0 + y as f32,
                    2.0,
                    1.0,
                    c,
                );
            }
        }
        if let Some(c) = near {
            self.glow(142.0, 58.0, 56.0, c, 0.3);
            self.shine(134.0, c);
        }
        // the one up on the third floor
        self.rect(34.0, 41.0, 6.0, 8.0, 0x0c0a1c);
        if let Some(c) = far {
            self.rect(35.0, 42.0, 4.0, 6.0, c);
            self.glow(37.0, 45.0, 44.0, c, 1.0);
            self.rect(36.0, 44.0, 2.0, 3.0, 0xf4fff0);
            self.shine(40.0, c);
        }
    }
    /// A light, down in the water.
    fn shine(&mut self, x: f32, c: u32) {
        for y in 0..24 {
            let w = 2.0 + y as f32 * 0.22;
            let o = (y as f32 * 1.9).sin() * w * 0.5;
            if y % 3 != 2 {
                self.rect(x + o - w * 0.5, 79.0 + y as f32, w, 1.0, c);
            }
        }
    }
    /// She, at her window, seen from the water.
    fn her(&mut self, lamp: bool) {
        self.oval(
            148.0,
            50.0,
            3.6,
            4.4,
            if lamp { 0xe0b088 } else { 0x4c4058 },
        );
        self.oval(149.0, 47.6, 4.2, 3.2, 0x241820);
        self.poly(
            &[(142.0, 66.0), (144.5, 56.0), (152.0, 56.0), (154.5, 66.0)],
            if lamp { 0x4c5c94 } else { 0x2c2c44 },
        );
    }
}

/// There is nobody there.
pub(super) fn dark() -> Art {
    let mut a = Art::new(NIGHT.0, NIGHT.1);
    a.canal(None, None);
    a.her(false);
    a
}

/// At nine o'clock.
pub(super) fn both() -> Art {
    let mut a = Art::new(NIGHT.0, NIGHT.1);
    a.canal(Some(0xf0b050), Some(0xffb860));
    a.glow(137.0, 58.0, 16.0, 0xffc060, 0.25);
    a.glow(143.0, 58.0, 22.0, 0x50e888, 0.45);
    a.her(true);
    // hers, and his
    a.rect(131.0, 62.0, 26.0, 2.0, 0x6c4838);
    a.rect(135.0, 56.0, 4.0, 6.0, 0xffe0a0);
    a.rect(140.5, 55.0, 5.0, 7.0, 0x4cc870);
    a.rect(142.0, 57.0, 2.0, 4.0, 0xe8ffd8);
    a.shine(146.0, 0x50c878);
    a
}

/// Side by side.
pub(super) fn boots() -> Art {
    let mut a = Art::new(0x181c38, 0x282c4c);
    for k in 0..4 {
        let y = 34.0 + k as f32 * 16.0;
        a.rect(0.0, y, 176.0, 17.0, 0x3c3c54 + 0x040408 * k as u32);
        a.rect(0.0, y, 176.0, 4.0, 0x6c6c84);
        for x in 0..9 {
            let u = x as f32 * 22.0 + (k % 2) as f32 * 11.0;
            a.line((u, y + 4.0), (u - 1.0, y + 16.0), 1.0, 0x2c2c44);
        }
    }
    for y in 88..104 {
        for x in 0..W as i32 {
            let r = wave(x as f32 / 7.0 + y as f32 * 0.8, y as u32) * 0.6 + hash(x / 3, y, 4) * 0.3;
            if let Some(p) = a.at(x, y) {
                *p = mix(rgb(0x10183c), rgb(0x3c5488), r);
            }
        }
    }
    a.glow(150.0, 6.0, 120.0, 0xa8b8e8, 0.5);
    // a coat, folded in four
    a.rect(98.0, 62.0, 50.0, 19.0, 0x3c5470);
    for k in 0..4 {
        a.rect(98.0, 62.0 + k as f32 * 4.8, 50.0, 1.2, 0x5c7c98);
        a.rect(98.0, 65.4 + k as f32 * 4.8, 50.0, 1.2, 0x283c54);
    }
    a.rect(98.0, 58.0, 50.0, 5.0, 0x4c6888);
    a.poly(&[(116.0, 58.0), (123.0, 63.0), (130.0, 58.0)], 0x6c8cac);
    for k in 0..3 {
        a.oval(123.0, 65.5 + k as f32 * 5.0, 1.3, 1.3, 0xe0c068);
    }
    // the paper, with a border of doves, that has been read
    a.poly(
        &[(132.0, 50.0), (152.0, 53.0), (148.0, 62.0), (129.0, 59.0)],
        0xf0e8d4,
    );
    a.line((142.0, 51.6), (138.5, 60.5), 1.0, 0xc8bca4);
    for k in 0..4 {
        a.line(
            (133.0 + k as f32, 52.6 + k as f32 * 2.0),
            (147.0 - k as f32, 54.6 + k as f32 * 2.0),
            1.0,
            0x9c8c84,
        );
    }
    // the boots
    for (x, s) in [(44.0f32, 1.0f32), (70.0, 1.0)] {
        a.poly(
            &[
                (x - 8.0 * s, 78.0),
                (x - 9.0, 46.0),
                (x + 7.0, 46.0),
                (x + 7.0, 66.0),
                (x + 17.0, 72.0),
                (x + 18.0, 79.0),
            ],
            0x3c2418,
        );
        a.poly(
            &[
                (x - 7.0, 76.0),
                (x - 8.0, 48.0),
                (x - 3.0, 48.0),
                (x - 2.0, 76.0),
            ],
            0x70462c,
        );
        a.oval(x + 11.0, 73.0, 5.0, 2.4, 0x8c5c3c);
        a.rect(x - 9.0, 79.0, 28.0, 2.4, 0x180e0c);
        a.oval(x - 1.0, 46.0, 8.2, 2.4, 0x140c0c);
        // a stocking in each, rolled
        a.oval(x - 1.0, 44.4, 5.6, 3.4, 0xc8b8a0);
        a.oval(x - 2.4, 43.4, 3.2, 1.8, 0xe8dcc4);
        for k in 0..4 {
            let y = 52.0 + k as f32 * 4.2;
            a.line((x + 1.0, y), (x + 6.5, y + 1.6), 1.0, 0xc89c68);
        }
    }
    a
}

/// A tin of them, on a desk; and what they are on top of.
pub(super) fn violets() -> Art {
    let mut a = Art::new(0x2c1c30, 0x50342c);
    a.glow(40.0, 10.0, 130.0, 0xffc078, 0.8);
    a.poly(
        &[(0.0, 54.0), (176.0, 44.0), (176.0, 104.0), (0.0, 104.0)],
        0x6c4430,
    );
    for k in 0..5 {
        let y = 58.0 + k as f32 * 10.0;
        a.line((0.0, y), (176.0, y - 8.0), 1.0, 0x5c3828);
    }
    // a paper with a name on it, and a line through the name
    a.poly(
        &[(16.0, 64.0), (90.0, 56.0), (100.0, 94.0), (22.0, 102.0)],
        0xe8dcc0,
    );
    for k in 0..5 {
        let y = 68.0 + k as f32 * 6.0;
        a.line(
            (26.0 + k as f32, y),
            (82.0 - (k % 3) as f32 * 9.0, y - 5.0),
            1.2,
            0x8c7c74,
        );
    }
    a.line((24.0, 82.0), (80.0, 74.0), 2.0, 0x8c2434);
    a.oval(84.0, 87.0, 6.0, 5.0, 0xa02838);
    a.oval(83.0, 86.0, 3.0, 2.4, 0xd05058);
    // the tin
    a.oval(122.0, 74.0, 33.0, 17.0, 0x54304c);
    a.oval(122.0, 70.0, 33.0, 17.0, 0xb8a058);
    a.oval(122.0, 70.0, 30.0, 14.6, 0x8c7434);
    a.oval(122.0, 71.0, 28.0, 13.0, 0xe8dce8);
    for k in 0..15 {
        let (r, t) = ((hash(k, 1, 7)).sqrt(), hash(k, 2, 7) * TAU);
        let (x, y) = (122.0 + t.cos() * r * 22.0, 70.0 + t.sin() * r * 9.4);
        for j in 0..5 {
            let q = j as f32 / 5.0 * TAU + k as f32;
            let c = if j % 2 == 0 { 0x7c4cc0 } else { 0x9c70dc };
            a.oval(x + q.cos() * 2.5, y + q.sin() * 1.8, 2.2, 1.7, c);
        }
        a.dot(x, y, 0xffe070);
        a.dot(x - 1.0, y - 2.0, 0xf4ecff);
    }
    // and its lid, with a fishing-boat on it
    a.oval(156.0, 40.0, 18.0, 20.0, 0x9c8440);
    a.oval(155.0, 40.0, 15.5, 17.5, 0x4c3868);
    a.poly(
        &[(145.0, 46.0), (166.0, 46.0), (162.0, 51.0), (149.0, 51.0)],
        0xe0c878,
    );
    a.poly(&[(155.0, 28.0), (155.0, 44.0), (164.0, 44.0)], 0xf0e8d8);
    a.poly(&[(153.5, 32.0), (153.5, 44.0), (147.0, 44.0)], 0xd8ccb8);
    a
}
