//! The two old tales of the Lotus Isle, and what is held up in *The Hour
//! That Was Struck Out* (`web/studio/plan.txt`, `src/books/lotus.txt`): a
//! bowl of rice and milk; a pearl, and a clock that ran on water.
use super::*;

const INK: u32 = 0x1c1418;
const BROWN: u32 = 0xb07c54;
const LIT: u32 = 0xd8a474;
const GOLD: u32 = 0xe8b848;

impl Art {
    /// Somebody seated on the ground, legs crossed, `h` high.
    #[allow(clippy::too_many_arguments)]
    fn sat(
        &mut self,
        x: f32,
        y: f32,
        h: f32,
        side: f32,
        cloth: u32,
        lit: u32,
        skin: u32,
        hair: u32,
    ) {
        self.oval(x, y - h * 0.1, h * 0.42, h * 0.13, cloth);
        self.oval(x + side * h * 0.1, y - h * 0.14, h * 0.28, h * 0.08, lit);
        self.poly(
            &[
                (x - h * 0.15, y - h * 0.12),
                (x - h * 0.17, y - h * 0.56),
                (x - h * 0.07, y - h * 0.66),
                (x + h * 0.07, y - h * 0.66),
                (x + h * 0.17, y - h * 0.56),
                (x + h * 0.15, y - h * 0.12),
            ],
            cloth,
        );
        self.poly(
            &[
                (x + side * h * 0.05, y - h * 0.12),
                (x + side * h * 0.06, y - h * 0.62),
                (x + side * h * 0.17, y - h * 0.56),
                (x + side * h * 0.15, y - h * 0.12),
            ],
            lit,
        );
        self.oval(x, y - h * 0.8, h * 0.11, h * 0.13, hair);
        self.oval(
            x + side * h * 0.035,
            y - h * 0.785,
            h * 0.085,
            h * 0.11,
            skin,
        );
        self.dot(x + side * h * 0.07, y - h * 0.79, INK);
    }
    /// A bowl, and the steam over it.
    fn bowl(&mut self, x: f32, y: f32, r: f32) {
        self.oval(x, y + r * 0.45, r, r * 0.62, 0xa86c34);
        self.oval(x - r * 0.3, y + r * 0.5, r * 0.4, r * 0.3, 0xd89850);
        self.oval(x, y, r, r * 0.34, 0x7c4820);
        self.oval(x, y - r * 0.05, r * 0.86, r * 0.27, 0xf8f4e8);
        for k in 0..12 {
            let t = k as f32 / 12.0;
            self.dot(
                x + (t * 9.0).sin() * r * 0.25,
                y - r * 0.5 - t * r * 1.5,
                0xf0e8dc,
            );
        }
    }
    /// The water-clock: its basin, and a cup that floats in it.
    fn clock(&mut self, x: f32, y: f32, r: f32, sunk: f32) {
        for d in [-1.0f32, 0.0, 1.0] {
            self.line(
                (x + d * r * 0.7, y + r * 0.5),
                (x + d * r * 0.85, y + r * 1.2),
                3.0,
                0x7c4420,
            );
        }
        self.oval(x, y + r * 0.36, r, r * 0.52, 0xa45c2c);
        self.oval(x - r * 0.35, y + r * 0.45, r * 0.45, r * 0.26, 0xd08848);
        self.oval(x, y, r, r * 0.3, 0x6c3818);
        self.oval(x, y + 0.5, r * 0.9, r * 0.24, 0x3c8c9c);
        self.oval(x + r * 0.2, y + r * 0.05, r * 0.5, r * 0.1, 0x6cc0c4);
        self.oval(x, y + sunk, r * 0.3, r * 0.14, GOLD);
        self.oval(x, y + sunk - 1.0, r * 0.23, r * 0.09, 0x4c2c14);
    }
    fn pearl(&mut self, x: f32, y: f32, r: f32) {
        self.glow(x, y, r * 6.0, 0xfff0e0, 0.9);
        self.oval(x, y, r, r, 0xd8ccc8);
        self.oval(x - r * 0.2, y - r * 0.2, r * 0.7, r * 0.7, 0xf8f4f0);
    }
    /// A string of twelve, or of eleven.
    fn string(&mut self, x: f32, y: f32, r: f32, n: usize) {
        for k in 0..12 {
            let a = PI * (0.06 + 0.88 * k as f32 / 11.0);
            let (px, py) = (x - a.cos() * r, y + a.sin() * r * 0.7);
            if k < n {
                self.oval(px, py, r * 0.085, r * 0.085, 0xcfc2bc);
                self.oval(px - r * 0.02, py - r * 0.02, r * 0.055, r * 0.055, 0xfaf6f0);
            } else {
                self.dot(px, py, 0xa89c98);
            }
        }
    }
    /// The Emperor: thin, in black, and very upright.
    fn vanth(&mut self, x: f32, y: f32, h: f32, side: f32) {
        self.one(x, y, h, 0.0, 0x24262e, 0x40444e, 0x9c9ca0, side);
        self.rect(x - h * 0.05, y - h * 0.83, h * 0.1, h * 0.025, 0xd8d8d4);
        self.rect(x - h * 0.02, y - h * 0.7, h * 0.03, h * 0.03, 0xa8acb0);
    }
    fn empress(&mut self, x: f32, y: f32, h: f32, side: f32) {
        self.one(x, y, h, 0.0, 0x187870, 0x3cb0a0, 0x18141a, side);
        self.line(
            (x - h * 0.13, y - h * 0.7),
            (x + h * 0.14, y - h * 0.3),
            2.0,
            GOLD,
        );
        for k in 0..3 {
            self.oval(
                x - side * h * 0.09,
                y - h * (0.95 - k as f32 * 0.045),
                h * 0.026,
                h * 0.024,
                0xf49820,
            );
        }
    }
}

/// The first of that name, at sunrise; a tree; and somebody who had nearly
/// finished.
pub(super) fn bowl() -> Art {
    let mut a = Art::new(0xf0a878, 0xfce8b8);
    a.oval(132.0, 46.0, 15.0, 15.0, 0xfff8dc);
    a.glow(132.0, 46.0, 60.0, 0xffe0a0, 0.6);
    a.hills(60.0, 6.0, 50.0, 3, 0x9c9c64, 0x6c7c48);
    a.hills(74.0, 2.0, 60.0, 8, 0x7c9450, 0x44602c);
    a.rect(0.0, 66.0, 176.0, 4.0, 0xf4d8a0);
    // cows, a long way off
    for (x, y) in [(118.0f32, 72.0f32), (150.0, 74.0), (164.0, 71.0)] {
        a.oval(x, y, 5.0, 2.6, 0xf4ece0);
        a.oval(x - 5.6, y - 1.6, 1.8, 1.5, 0xe0d4c4);
        a.line((x - 3.0, y + 2.0), (x - 3.0, y + 5.0), 1.0, 0xd0c4b4);
        a.line((x + 3.0, y + 2.0), (x + 3.0, y + 5.0), 1.0, 0xd0c4b4);
    }
    a.tree(38.0, 90.0, 96.0, 0x2c4c28, 0x4c7434, 0x8ca848, 5);
    // he is mostly bones
    a.sat(
        56.0, 92.0, 42.0, 1.0, 0xa89060, 0xc8b080, 0xa87850, 0x2c2420,
    );
    for k in 0..4 {
        a.line(
            (51.0, 76.0 + k as f32 * 2.6),
            (61.0, 76.6 + k as f32 * 2.6),
            1.0,
            0x7c5c3c,
        );
    }
    a.line((62.0, 72.0), (72.0, 78.0), 2.4, 0xa87850);
    a.one(98.0, 95.0, 50.0, -0.04, 0xb83c50, 0xe87c7c, 0x1c1418, -1.0);
    a.line((94.0, 60.0), (84.0, 71.0), 3.4, LIT);
    a.bowl(80.0, 72.0, 8.0);
    a
}

/// Somebody with pearls on her forehead, who only wanted to see how it went.
pub(super) fn pearl() -> Art {
    let mut a = Art::new(0x3c2c50, 0x8c5468);
    // a hall, and a window with one star in it
    for k in 0..6 {
        a.rect(k as f32 * 32.0 - 4.0, 0.0, 7.0, 104.0, 0x5c3c50);
        a.rect(k as f32 * 32.0 - 3.0, 0.0, 2.0, 104.0, 0x7c546a);
    }
    a.oval(128.0, 28.0, 14.0, 18.0, 0x141c44);
    a.rect(114.0, 28.0, 28.0, 22.0, 0x141c44);
    a.dot(131.0, 22.0, 0xfff8e0);
    a.rect(0.0, 90.0, 176.0, 14.0, 0x5c4048);
    a.lamp(20.0, 40.0, 46.0);
    a.lamp(158.0, 54.0, 40.0);
    a.clock(88.0, 66.0, 30.0, 1.0);
    // she leans over, further than she was told
    a.one(48.0, 94.0, 58.0, 0.26, 0xc8842c, 0xf4c058, 0x181218, 1.0);
    a.line((60.0, 58.0), (72.0, 62.0), 3.4, LIT);
    for k in 0..5 {
        a.dot(60.0 + k as f32 * 1.4, 34.0 + k as f32 * 0.7, 0xfaf6f0);
    }
    a.pearl(83.0, 53.0, 2.6);
    a.line((82.0, 44.0), (83.0, 49.0), 1.0, 0xc8b8b0);
    // and a young clerk with a pen, who has seen it
    a.one(136.0, 95.0, 50.0, 0.0, 0x4c5468, 0x707c94, 0x2c2420, -1.0);
    a.line((130.0, 60.0), (122.0, 56.0), 3.0, LIT);
    a.line((122.0, 57.0), (118.0, 49.0), 1.0, 0xf4ecdc);
    a
}

/// The same picture as `bowl`, as the Counting House has passed it.
pub(super) fn audited() -> Art {
    let mut a = bowl();
    for p in &mut a.px {
        let g = 0.35 * p[0] + 0.5 * p[1] + 0.15 * p[2];
        *p = [g * 0.94 + 12.0, g * 0.96 + 12.0, g * 1.0 + 12.0];
    }
    // each of them ringed, and a number to it
    for (n, (x, y, r)) in [
        (56.0f32, 76.0f32, 20.0f32),
        (98.0, 70.0, 22.0),
        (80.0, 72.0, 12.0),
        (118.0, 72.0, 9.0),
        (150.0, 74.0, 9.0),
        (164.0, 71.0, 9.0),
        (132.0, 46.0, 18.0),
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..60 {
            let t = k as f32 / 60.0 * TAU;
            a.dot(x + t.cos() * r, y + t.sin() * r, 0xa82430);
        }
        for k in 0..=n {
            let u = x + r * 0.75 + (k % 4) as f32 * 2.0 + (k / 4) as f32 * 11.0;
            a.line((u, y - r - 2.0), (u, y - r * 0.6 - 4.0), 1.0, 0xa82430);
        }
        if n >= 4 {
            a.line(
                (x + r * 0.75 - 1.0, y - r * 0.6 - 4.0),
                (x + r * 0.75 + 8.0, y - r - 2.0),
                1.0,
                0xa82430,
            );
        }
    }
    a.rect(6.0, 6.0, 46.0, 15.0, 0xd8d8d4);
    a.rect(7.0, 7.0, 44.0, 13.0, 0x8c1c28);
    a.rect(8.0, 8.0, 42.0, 11.0, 0xd8d8d4);
    for k in 0..7 {
        a.line(
            (12.0 + k as f32 * 5.4, 11.0),
            (12.0 + k as f32 * 5.4 + (k % 3) as f32, 16.0),
            1.0,
            0x8c1c28,
        );
    }
    a
}

/// The first page of the Emperor's book; there is one line on it.
pub(super) fn first() -> Art {
    let mut a = Art::new(0x24262e, 0x14161c);
    a.glow(88.0, 30.0, 110.0, 0xffd8a0, 0.5);
    a.poly(
        &[(16.0, 30.0), (86.0, 24.0), (86.0, 92.0), (12.0, 98.0)],
        0xd8d0bc,
    );
    a.poly(
        &[(90.0, 24.0), (160.0, 30.0), (164.0, 98.0), (90.0, 92.0)],
        0xece4d0,
    );
    a.line((88.0, 23.0), (88.0, 93.0), 3.0, 0x5c5448);
    for k in 0..9 {
        let y = 38.0 + k as f32 * 6.0;
        a.line((22.0, y + 1.0), (80.0, y - 2.0), 1.0, 0xc4bca8);
        a.line((96.0, y - 2.0), (154.0, y + 1.0), 1.0, 0xd8d0bc);
    }
    // one hour; owing
    for k in 0..12 {
        let u = 100.0 + k as f32 * 4.2;
        let h = [
            3.0f32, 5.0, 2.0, 4.0, 3.0, 0.0, 4.0, 3.0, 5.0, 0.0, 3.0, 4.0,
        ][k];
        if h > 0.0 {
            a.line(
                (u, 41.0 + k as f32 * 0.15),
                (u + 1.6, 41.0 - h + k as f32 * 0.15),
                1.0,
                INK,
            );
        }
    }
    a.line((98.0, 47.0), (152.0, 50.0), 1.0, 0xa82430);
    // and an envelope, worn at the corners
    a.poly(
        &[(104.0, 62.0), (146.0, 65.0), (143.0, 88.0), (101.0, 84.0)],
        0xb8a884,
    );
    a.poly(&[(104.0, 62.0), (146.0, 65.0), (124.0, 76.0)], 0xd0c09c);
    a.pearl(123.0, 78.0, 3.6);
    a.line((52.0, 14.0), (72.0, 44.0), 2.0, 0xa8acb0);
    a.line((72.0, 44.0), (75.0, 50.0), 1.0, INK);
    a
}

/// Twelve of them, and each in its place.
pub(super) fn twelve() -> Art {
    let mut a = Art::new(0x145c58, 0x2c9c90);
    for k in 0..40 {
        let (x, y) = (
            (k % 10) as f32 * 19.0 + (k / 10 % 2) as f32 * 9.0,
            8.0 + (k / 10) as f32 * 28.0,
        );
        a.oval(x, y, 2.0, 2.0, 0x3cb4a4);
        a.dot(x, y, GOLD);
    }
    a.oval(88.0, 150.0, 74.0, 70.0, LIT);
    a.poly(
        &[
            (66.0, 0.0),
            (110.0, 0.0),
            (114.0, 50.0),
            (150.0, 104.0),
            (26.0, 104.0),
            (62.0, 50.0),
        ],
        LIT,
    );
    a.poly(
        &[
            (100.0, 0.0),
            (110.0, 0.0),
            (114.0, 50.0),
            (150.0, 104.0),
            (120.0, 104.0),
            (102.0, 54.0),
        ],
        BROWN,
    );
    a.poly(
        &[(0.0, 104.0), (0.0, 74.0), (44.0, 56.0), (74.0, 104.0)],
        0x187870,
    );
    a.line((0.0, 74.0), (44.0, 56.0), 3.0, GOLD);
    a.line((44.0, 56.0), (74.0, 104.0), 3.0, GOLD);
    a.string(88.0, 26.0, 44.0, 12);
    a.pearl(88.0 + 2.0, 57.0, 4.6);
    for (x, y) in [(40.0f32, 12.0f32), (48.0, 20.0), (39.0, 24.0)] {
        a.oval(x, y, 6.0, 6.0, 0xe88818);
        a.oval(x - 1.0, y - 1.0, 4.0, 4.0, 0xf8b030);
    }
    a
}

/// An hour that nobody has counted, and what there is in it.
pub(super) fn empty() -> Art {
    let mut a = Art::new(0x4c4c84, 0xf4a888);
    a.stars(30, 34.0, 9);
    a.hills(56.0, 4.0, 60.0, 4, 0x6c5c84, 0x54486c);
    a.rect(0.0, 58.0, 176.0, 12.0, 0xe8a894);
    for k in 0..12 {
        a.line(
            (k as f32 * 16.0, 62.0 + (k % 3) as f32 * 2.0),
            (k as f32 * 16.0 + 8.0, 62.0 + (k % 3) as f32 * 2.0),
            1.0,
            0xfcd8b8,
        );
    }
    a.hills(72.0, 1.0, 60.0, 6, 0x8c7c5c, 0x4c4438);
    a.clock(88.0, 66.0, 20.0, 0.0);
    a.pearl(88.0, 65.0, 2.0);
    // nobody is doing anything
    a.sat(30.0, 94.0, 30.0, 1.0, 0xc84c5c, 0xe88080, LIT, 0x1c1418);
    a.sat(56.0, 98.0, 30.0, -1.0, 0x3c6c9c, 0x6c9cc8, BROWN, 0xd8d4cc);
    a.sat(126.0, 96.0, 30.0, 1.0, 0x187870, 0x3cb0a0, LIT, 0x18141a);
    a.sat(
        152.0, 92.0, 26.0, -1.0, 0x6c7078, 0x8c9098, 0xd8bca0, 0x5c5450,
    );
    a.dog(92.0, 101.0, 12.0, 1.0, 0x8c6c4c);
    for (x, y) in [(20.0, 30.0), (74.0, 20.0), (112.0, 34.0), (150.0, 22.0)] {
        a.lamp(x, y, 26.0);
    }
    a
}

/// The two of them, and one bowl.
pub(super) fn two() -> Art {
    let mut a = Art::new(0x1c1e28, 0x34323c);
    // the shelves, to the ceiling
    for r in 0..4 {
        let y = 8.0 + r as f32 * 18.0;
        for k in 0..30 {
            let h = 9.0 + hash(k, r, 4) * 5.0;
            let c = [0x4c3438, 0x343c48, 0x4c4830, 0x383840][(hash(k, r, 7) * 3.99) as usize];
            a.rect(k as f32 * 6.0, y + 14.0 - h, 5.0, h, c);
        }
        a.rect(0.0, y + 14.0, 176.0, 2.0, 0x24222a);
    }
    a.rect(0.0, 84.0, 176.0, 20.0, 0x28262e);
    a.glow(88.0, 50.0, 84.0, 0xffc880, 1.0);
    a.vanth(56.0, 92.0, 60.0, 1.0);
    a.empress(122.0, 92.0, 58.0, -1.0);
    a.rect(64.0, 74.0, 48.0, 5.0, 0x4c4248);
    a.rect(64.0, 79.0, 48.0, 16.0, 0x342e36);
    a.bowl(86.0, 68.0, 9.0);
    a.line((60.0, 56.0), (74.0, 66.0), 3.0, 0xd8bca4);
    a.line((74.0, 66.0), (81.0, 64.0), 1.0, GOLD);
    // the book is shut; it is the first time that one has seen the cover
    a.rect(100.0, 70.0, 12.0, 4.0, 0x7c1c28);
    a
}
