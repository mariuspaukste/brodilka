//! *Good for Everything* (`web/studio/plan.txt`): a blue cart; eight bottles, the
//! one a little paler than the other; who comes to a barrel by night; what is
//! written under its lid; and what was left of it, where that went wrong.
use super::*;

impl Art {
    /// The barrel, on its block; open, if there is no lid on it.
    fn cask(&mut self, x: f32, y: f32, s: f32, lid: bool) {
        let wood = [
            0x7c4a28, 0x945c34, 0xac7040, 0xb87c48, 0x9c6438, 0x784628, 0x58321c,
        ];
        self.rect(x - 15.0 * s, y - 4.0 * s, 30.0 * s, 4.0 * s, 0x3c2818);
        for (k, c) in wood.into_iter().enumerate() {
            let q = |k: f32, w: f32| x + (k / 7.0 * 2.0 - 1.0) * w * s;
            let k = k as f32;
            self.poly(
                &[
                    (q(k, 12.0), y - 40.0 * s),
                    (q(k + 1.0, 12.0), y - 40.0 * s),
                    (q(k + 1.0, 15.5), y - 22.0 * s),
                    (q(k + 1.0, 12.5), y - 4.0 * s),
                    (q(k, 12.5), y - 4.0 * s),
                    (q(k, 15.5), y - 22.0 * s),
                ],
                c,
            );
        }
        for (h, w) in [(35.0f32, 13.2f32), (24.0, 15.6), (10.0, 13.8)] {
            self.rect(x - w * s, y - h * s, w * 2.0 * s, 2.4 * s, 0x4c505c);
            self.rect(x - w * s, y - h * s, w * 1.2 * s, 0.9 * s, 0x9ca4b0);
        }
        self.oval(x, y - 40.0 * s, 12.4 * s, 3.4 * s, 0x54301c);
        if lid {
            self.oval(x, y - 41.0 * s, 12.4 * s, 3.2 * s, 0xc89058);
            self.rect(x - 4.0 * s, y - 43.0 * s, 8.0 * s, 2.0 * s, 0x6c4424);
        } else {
            self.oval(x, y - 39.6 * s, 10.8 * s, 2.5 * s, 0x5c94b8);
            self.oval(x - 3.0 * s, y - 40.0 * s, 4.0 * s, 0.9 * s, 0xc8e8f4);
        }
        self.rect(x - 2.0 * s, y - 12.0 * s, 4.0 * s, 2.6 * s, 0xe0b048);
        self.rect(x - 1.0 * s, y - 10.0 * s, 2.0 * s, 3.4 * s, 0xb07c28);
    }
    /// A blue bottle, corked: how full of blue it is, or (none) only where
    /// it would stand.
    fn phial(&mut self, x: f32, y: f32, s: f32, strong: Option<f32>) {
        let Some(k) = strong else {
            for (a, b) in [
                ((-5.0, 0.0), (5.0, 0.0)),
                ((-5.0, 0.0), (-5.0, -16.0)),
                ((5.0, 0.0), (5.0, -16.0)),
                ((-5.0, -16.0), (-2.0, -20.0)),
                ((5.0, -16.0), (2.0, -20.0)),
                ((-2.0, -20.0), (-2.0, -25.0)),
                ((2.0, -20.0), (2.0, -25.0)),
            ] {
                self.line(
                    (x + a.0 * s, y + a.1 * s),
                    (x + b.0 * s, y + b.1 * s),
                    1.0,
                    0x8c6c50,
                );
            }
            return;
        };
        let tint = |a: u32, b: u32| {
            let m = mix(rgb(a), rgb(b), k);
            (m[0] as u32) << 16 | (m[1] as u32) << 8 | m[2] as u32
        };
        self.glow(
            x,
            y - 9.0 * s,
            15.0 * s,
            tint(0xc8dce8, 0x3c70f0),
            0.3 + 0.5 * k,
        );
        self.poly(
            &[
                (x - 5.4 * s, y),
                (x - 5.4 * s, y - 15.0 * s),
                (x - 2.2 * s, y - 20.0 * s),
                (x + 2.2 * s, y - 20.0 * s),
                (x + 5.4 * s, y - 15.0 * s),
                (x + 5.4 * s, y),
            ],
            tint(0xb4ccd4, 0x1438a8),
        );
        self.rect(
            x - 2.0 * s,
            y - 24.0 * s,
            4.0 * s,
            5.0 * s,
            tint(0xccdce0, 0x2c58c8),
        );
        self.rect(x - 2.6 * s, y - 27.0 * s, 5.2 * s, 3.6 * s, 0xb88850);
        self.rect(
            x - 4.0 * s,
            y - 14.0 * s,
            1.6 * s,
            12.0 * s,
            tint(0xf4fcff, 0x78b0ff),
        );
        self.rect(x - 1.6 * s, y - 11.0 * s, 6.4 * s, 7.0 * s, 0xf0e4c4);
        self.rect(x - 0.4 * s, y - 9.0 * s, 4.0 * s, 1.0, 0x8c6c50);
        self.rect(x - 0.4 * s, y - 6.6 * s, 2.8 * s, 1.0, 0x8c6c50);
    }
    /// Somebody at the barrel by night, seen from the side; a hat, a cap, or a
    /// frill, by `who`; and what they have brought.
    fn hand_at_it(&mut self, who: usize, x: f32, y: f32, dir: f32) {
        let (coat, lit, skin) = [
            (0x24488c, 0x5c8cd0, 0xf0c09c),
            (0x5c4430, 0x9c7850, 0xd89470),
            (0x48683c, 0x88ac68, 0xf4bc9c),
        ][who];
        let q = |a: f32, b: f32| (x + a * dir, y + b);
        self.poly(
            &[
                q(-9.0, 0.0),
                q(-7.0, -26.0),
                q(-1.0, -31.0),
                q(5.0, -27.0),
                q(8.0, 0.0),
            ],
            coat,
        );
        self.poly(
            &[q(2.0, 0.0), q(1.0, -28.0), q(5.0, -27.0), q(8.0, 0.0)],
            lit,
        );
        self.oval(q(0.0, 0.0).0, y - 36.0, 5.4, 6.2, skin);
        self.dot(q(3.4, 0.0).0, y - 37.0, 0x2c1a18);
        self.poly(&[q(5.0, -37.0), q(7.6, -34.6), q(4.6, -34.0)], skin);
        self.line(q(1.0, -24.0), q(13.0, -21.0), 3.4, lit);
        self.oval(q(14.0, 0.0).0, y - 21.0, 2.0, 2.0, skin);
        match who {
            0 => {
                // the hat; a jug, and a candle in the other hand
                self.rect(x - 5.0, y - 53.0, 10.0, 12.0, 0x645c78);
                self.rect(x - 9.0, y - 42.6, 18.0, 2.2, 0x443c54);
                self.rect(x - 5.0, y - 45.0, 10.0, 2.4, 0x5c98e8);
                self.poly(
                    &[
                        q(-4.0, -38.0),
                        q(-7.0, -24.0),
                        q(-2.0, -24.0),
                        q(-1.0, -40.0),
                    ],
                    0x50281c,
                );
                self.oval(q(16.0, 0.0).0, y - 25.0, 4.0, 4.6, 0xe0e4ec);
                self.rect(q(15.0, 0.0).0 - 1.0, y - 32.0, 4.0, 4.0, 0xb8c0d0);
                self.line(q(-3.0, -22.0), q(-12.0, -26.0), 3.0, coat);
                self.rect(q(-13.0, 0.0).0 - 1.0, y - 34.0, 2.6, 8.0, 0xf4ecd0);
                self.glow(q(-12.4, 0.0).0, y - 37.0, 44.0, 0xffb050, 1.0);
                self.oval(q(-12.6, 0.0).0, y - 37.0, 1.4, 2.8, 0xffe8a0);
            }
            1 => {
                // a cap and a beard; a pail
                self.oval(x, y - 41.0, 5.8, 4.4, 0x3c6470);
                self.rect(x - 6.0, y - 40.6, 12.0, 2.4, 0xb0583c);
                self.poly(
                    &[q(-4.0, -36.0), q(6.0, -33.0), q(4.0, -26.0), q(-2.0, -28.0)],
                    0xb4aca4,
                );
                self.poly(
                    &[
                        q(11.0, -21.0),
                        q(21.0, -21.0),
                        q(19.0, -11.0),
                        q(13.0, -11.0),
                    ],
                    0x7c5434,
                );
                self.line(q(11.0, -21.0), q(21.0, -21.0), 1.4, 0xa8c8dc);
                self.line(q(12.0, -16.0), q(20.0, -16.0), 1.0, 0xa0a8b4);
            }
            _ => {
                // a frill; and a small green jug that steams
                self.oval(x, y - 41.0, 6.6, 4.6, 0xf4eee0);
                for k in 0..5 {
                    self.oval(x - 6.0 + k as f32 * 3.0, y - 38.6, 1.9, 1.7, 0xd8ccc4);
                }
                self.oval(q(16.0, 0.0).0, y - 24.0, 3.8, 4.4, 0x4c8c50);
                for k in 0..7 {
                    let k = k as f32;
                    self.dot(
                        q(16.0, 0.0).0 + (k * 1.1).sin() * 2.0,
                        y - 31.0 - k * 2.0,
                        0xb8f0a0,
                    );
                }
            }
        }
    }
    fn green_by_night(&mut self) {
        self.stars(60, 50.0, 23);
        self.moon(146.0, 18.0, 8.0, false, 0x1c2448);
        self.hills(64.0, 9.0, 40.0, 7, 0x1c2c40, 0x142030);
        // the cart, asleep
        self.rect(6.0, 36.0, 42.0, 32.0, 0x203c74);
        for k in 0..6 {
            self.rect(6.0 + k as f32 * 7.0, 36.0, 1.0, 32.0, 0x162c5c);
        }
        for k in 0..7 {
            let c = if k % 2 == 0 { 0x8c8c94 } else { 0x74343c };
            self.poly(
                &[
                    (4.0 + k as f32 * 6.6, 38.0),
                    (10.6 + k as f32 * 6.6, 38.0),
                    (9.6 + k as f32 * 6.0, 28.0),
                    (4.6 + k as f32 * 6.0 + 1.0, 28.0),
                ],
                c,
            );
        }
        self.oval(27.0, 51.0, 7.0, 7.0, 0xb08c40);
        for x in [14.0f32, 40.0] {
            self.oval(x, 72.0, 8.0, 8.0, 0x702c2c);
            self.oval(x, 72.0, 5.6, 5.6, 0x141c30);
            self.oval(x, 72.0, 1.8, 1.8, 0xb08c40);
        }
        self.hills(82.0, 4.0, 30.0, 12, 0x2c4838, 0x182c28);
    }
}
/// By day: the cart, open; the sun on it is brighter than the other one.
pub(super) fn cart() -> Art {
    let mut a = Art::new(0x6cb0e8, 0xf8e8c0);
    a.hills(62.0, 12.0, 44.0, 3, 0x7ca85c, 0x50803c);
    a.hills(82.0, 4.0, 34.0, 5, 0x90b858, 0x5c8840);
    a.rect(44.0, 28.0, 84.0, 50.0, 0x2c60a4);
    for k in 0..12 {
        a.rect(44.0 + k as f32 * 7.0, 28.0, 1.0, 50.0, 0x1c4884);
    }
    for k in 0..9 {
        let x = 40.0 + k as f32 * 10.2;
        a.poly(
            &[
                (x, 32.0),
                (x + 10.2, 32.0),
                (x + 9.0, 17.0),
                (x + 1.0, 17.0),
            ],
            if k % 2 == 0 { 0xf4e8cc } else { 0xd04c38 },
        );
        a.oval(
            x + 5.0,
            32.0,
            5.0,
            3.0,
            if k % 2 == 0 { 0xe0d0ac } else { 0xb03828 },
        );
    }
    a.glow(86.0, 50.0, 34.0, 0xffd868, 0.5);
    for k in 0..16 {
        let t = k as f32 / 16.0 * TAU;
        let r = if k % 2 == 0 { 15.0 } else { 11.0 };
        a.line(
            (86.0 + t.cos() * 7.0, 50.0 + t.sin() * 7.0),
            (86.0 + t.cos() * r, 50.0 + t.sin() * r),
            1.6,
            0xe8a830,
        );
    }
    a.oval(86.0, 50.0, 8.0, 8.0, 0xfcd454);
    a.oval(84.0, 48.0, 4.0, 3.6, 0xfff0a0);
    for (x, y) in [
        (56.0f32, 42.0f32),
        (66.0, 58.0),
        (106.0, 40.0),
        (118.0, 56.0),
    ] {
        a.line((x - 2.6, y), (x + 2.6, y), 1.0, 0xfce8a0);
        a.line((x, y - 2.6), (x, y + 2.6), 1.0, 0xfce8a0);
    }
    a.rect(40.0, 72.0, 92.0, 4.0, 0xdca050);
    for k in 0..8 {
        a.phial(
            49.0 + k as f32 * 10.6,
            72.0,
            0.42,
            Some(1.0 - k as f32 / 7.0),
        );
    }
    for x in [56.0f32, 116.0] {
        a.oval(x, 86.0, 11.0, 11.0, 0xb83c2c);
        a.oval(x, 86.0, 8.0, 8.0, 0x6c9448);
        for k in 0..4 {
            let t = k as f32 / 4.0 * PI;
            a.line(
                (x - t.cos() * 8.0, 86.0 - t.sin() * 8.0),
                (x + t.cos() * 8.0, 86.0 + t.sin() * 8.0),
                1.6,
                0xdca050,
            );
        }
        a.oval(x, 86.0, 2.6, 2.6, 0xfcd454);
    }
    a.cask(152.0, 98.0, 0.9, true);
    a
}
/// Eight bottles in the order of the road; one sees only those that somebody
/// has tasted.
pub(super) fn drops(which: &str) -> Art {
    let mut a = Art::new(0x4c3024, 0x2c1c1a);
    a.glow(88.0, 34.0, 96.0, 0xffc070, 0.6);
    for k in 0..6 {
        a.rect(0.0, 10.0 + k as f32 * 11.0, 176.0, 1.0, 0x38241c);
    }
    a.rect(0.0, 70.0, 176.0, 34.0, 0x8c5c38);
    a.rect(0.0, 70.0, 176.0, 3.0, 0xc89058);
    for k in 0..5 {
        a.rect(0.0, 78.0 + k as f32 * 6.0, 176.0, 1.0, 0x6c4428);
    }
    for (k, c) in which.bytes().enumerate() {
        let x = 17.0 + k as f32 * 20.3;
        if c == b'1' {
            a.oval(x + 2.0, 72.6, 8.0, 1.8, 0x5c3824);
        }
        a.phial(x, 72.0, 1.5, (c == b'1').then(|| 0.62f32.powi(k as i32)));
        // a stroke for each town
        for j in 0..=k {
            let j = j as f32;
            a.rect(x - k as f32 * 0.9 + j * 1.8 - 0.5, 80.0, 1.0, 6.0, 0x2c1a14);
        }
    }
    a
}
/// By night: how many come to it (2 or 3).
pub(super) fn night(n: usize) -> Art {
    let mut a = Art::new(0x10183c, 0x2c3c64);
    a.green_by_night();
    a.cask(100.0, 100.0, 1.05, false);
    a.hand_at_it(1, 74.0, 102.0, 1.0);
    a.hand_at_it(0, 126.0, 102.0, -1.0);
    if n > 2 {
        a.hand_at_it(2, 154.0, 100.0, -1.0);
    }
    a
}
/// The under side of the lid: a list, in chalk; and at the foot of it another
/// hand.
pub(super) fn lid() -> Art {
    let mut a = Art::new(0x18142a, 0x241c2c);
    a.oval(88.0, 52.0, 66.0, 49.0, 0x4c505c);
    a.oval(88.0, 52.0, 63.0, 46.4, 0xb07c48);
    for k in 0..9 {
        let x = 32.0 + k as f32 * 14.0;
        let h = 46.0 * (1.0 - ((x - 88.0) / 63.0).powi(2)).max(0.0).sqrt();
        a.line((x, 52.0 - h), (x, 52.0 + h), 1.0, 0x7c5030);
    }
    a.glow(60.0, 30.0, 70.0, 0xffd090, 0.5);
    let chalk = 0xf4f0e4;
    let mut word = |x: f32, y: f32, w: f32, seed: u32, c: u32| {
        // (a word, by somebody in a hurry)
        let mut u = 0.0;
        while u < w {
            let h = 1.4 + hash((u * 3.0) as i32, y as i32, seed) * 3.6;
            a.line((x + u, y), (x + u + 1.4, y - h), 1.0, c);
            a.line((x + u + 1.4, y - h), (x + u + 2.6, y), 1.0, c);
            u += if hash(u as i32, 3, seed) > 0.78 {
                6.0
            } else {
                2.6
            };
        }
    };
    for (k, w) in [44.0f32, 58.0, 38.0, 52.0].into_iter().enumerate() {
        let y = 26.0 + k as f32 * 11.0;
        word(54.0, y, w, k as u32 + 3, chalk);
        word(44.0, y, 3.0, k as u32 + 40, chalk);
    }
    a.line((46.0, 66.0), (126.0, 65.0), 1.0, chalk);
    // the other hand; it is rounder
    let mut x = 60.0;
    for k in 0..9 {
        a.oval(x, 77.0, 2.2, 2.6, 0x9cc8f4);
        a.oval(x, 77.0, 1.0, 1.4, 0xb07c48);
        a.line((x + 2.0, 79.0), (x + 4.0, 76.0), 1.0, 0x9cc8f4);
        x += if k == 3 || k == 5 { 9.0 } else { 5.6 };
    }
    a
}
/// What was left.
pub(super) fn staves() -> Art {
    let mut a = Art::new(0x5c6478, 0x98a0a4);
    a.hills(58.0, 8.0, 40.0, 9, 0x5c7058, 0x3c5040);
    a.hills(70.0, 3.0, 26.0, 4, 0x748458, 0x485838);
    a.oval(92.0, 88.0, 58.0, 9.0, 0x6c94a8);
    a.oval(80.0, 86.0, 30.0, 4.0, 0xa8ccd8);
    for k in 0..11 {
        let t = k as f32 * 0.57 + 0.2;
        let r = 14.0 + 26.0 * hash(k, 3, 71);
        let (x, y) = (90.0 + t.cos() * r * 1.4, 84.0 + t.sin() * r * 0.4);
        let d = hash(k, 4, 71) * PI;
        let v = (d.cos() * 13.0, d.sin() * 5.0);
        a.line((x - v.0, y - v.1), (x + v.0, y + v.1), 4.4, 0x5c3820);
        a.line(
            (x - v.0, y - v.1 - 1.0),
            (x + v.0, y + v.1 - 1.0),
            2.0,
            [0xb07c48, 0x986034, 0xc89058][k as usize % 3],
        );
    }
    for (x, y, r) in [(48.0f32, 80.0f32, 15.0f32), (130.0, 90.0, 17.0)] {
        for k in 0..30 {
            let t = k as f32 / 30.0 * TAU;
            a.oval(x + t.cos() * r, y + t.sin() * r * 0.36, 1.2, 1.2, 0x40444c);
        }
    }
    // the lid, face up in the wet; it is running
    a.oval(92.0, 78.0, 17.0, 7.0, 0x9c6c40);
    for k in 0..5 {
        a.line(
            (82.0 + k as f32 * 4.4, 76.0),
            (81.0 + k as f32 * 4.8, 81.0 + (k % 3) as f32),
            1.0,
            0xe4e0d4,
        );
    }
    a.line((92.0, 84.0), (96.0, 90.0), 1.0, 0xe4e0d4);
    // a hat, that has been sat upon again
    a.rect(140.0, 62.0, 14.0, 9.0, 0x2c2434);
    a.rect(135.0, 70.0, 24.0, 2.4, 0x18121c);
    a.rect(140.0, 67.4, 14.0, 2.6, 0x5c98e8);
    a
}
/// Two purses; they are the same size.
pub(super) fn purses() -> Art {
    let mut a = Art::new(0x3c2830, 0x241820);
    a.glow(88.0, 50.0, 90.0, 0xffb860, 0.7);
    a.rect(0.0, 74.0, 176.0, 30.0, 0x744a30);
    a.rect(0.0, 74.0, 176.0, 2.0, 0xb07c48);
    for (x, c, d, l) in [
        (56.0f32, 0x2c60a4u32, 0x1c4884u32, 0x74b0f0u32),
        (120.0, 0x7c5a3c, 0x5c4030, 0xb89468),
    ] {
        a.oval(x + 3.0, 82.0, 25.0, 4.0, 0x48301f);
        a.poly(
            &[
                (x - 7.0, 44.0),
                (x + 7.0, 44.0),
                (x + 22.0, 66.0),
                (x + 18.0, 82.0),
                (x - 18.0, 82.0),
                (x - 22.0, 66.0),
            ],
            c,
        );
        a.poly(
            &[
                (x + 5.0, 46.0),
                (x + 22.0, 66.0),
                (x + 18.0, 82.0),
                (x + 6.0, 82.0),
            ],
            d,
        );
        a.line((x - 8.0, 54.0), (x - 14.0, 68.0), 2.4, l);
        a.poly(
            &[
                (x - 12.0, 34.0),
                (x - 4.0, 38.0),
                (x + 4.0, 33.0),
                (x + 12.0, 37.0),
                (x + 7.0, 45.0),
                (x - 7.0, 45.0),
            ],
            c,
        );
        a.line((x - 8.0, 45.0), (x + 8.0, 45.0), 2.6, 0xe0b048);
        for k in 0..6 {
            let (u, v) = (x - 20.0 + k as f32 * 7.6, 88.0 + hash(k, 5, x as u32) * 6.0);
            a.oval(u, v, 3.4, 1.8, 0xb07c28);
            a.oval(u, v - 0.8, 3.2, 1.6, 0xf8d058);
        }
    }
    a
}
