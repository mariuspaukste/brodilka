//! The pictures of the calendar's pages, one to each celebration
//! (`game/fetes.rs`).
use super::*;

pub(super) fn page(k: usize) -> Art {
    match k {
        0 => lamps(),
        1 => lanterns(),
        2 => carnival(),
        3 => maypole(),
        4 => midsummer(),
        5 => harvest(),
        _ => midwinter(),
    }
}

impl Art {
    /// Somebody small: feet at (x, y), `h` high, arms up by `arms` (0 to 1).
    #[allow(clippy::too_many_arguments)]
    fn small(
        &mut self,
        x: f32,
        y: f32,
        h: f32,
        gown: bool,
        cloth: u32,
        skin: u32,
        hair: u32,
        arms: f32,
    ) {
        let w = h * 0.16;
        let foot = if gown { w * 1.9 } else { w * 1.05 };
        self.poly(
            &[
                (x - w, y - h * 0.74),
                (x + w, y - h * 0.74),
                (x + foot, y - h * 0.04),
                (x - foot, y - h * 0.04),
            ],
            cloth,
        );
        if !gown {
            self.line(
                (x - w * 0.6, y - h * 0.3),
                (x - w * 0.8, y),
                w * 0.9,
                0x3c3028,
            );
            self.line(
                (x + w * 0.6, y - h * 0.3),
                (x + w * 0.8, y),
                w * 0.9,
                0x3c3028,
            );
        }
        for s in [-1.0f32, 1.0] {
            let up = h * (0.42 + arms * 0.52);
            self.line(
                (x + s * w, y - h * 0.7),
                (x + s * w * 2.7, y - up),
                w * 0.75,
                cloth,
            );
            self.oval(x + s * w * 2.8, y - up, w * 0.45, w * 0.45, skin);
        }
        self.oval(x, y - h * 0.86, w * 0.95, h * 0.13, skin);
        self.oval(x, y - h * 0.94, w * 1.05, h * 0.08, hair);
    }
    /// A burst in the sky.
    fn burst(&mut self, x: f32, y: f32, r: f32, c: u32) {
        self.glow(x, y, r * 1.3, c, 0.35);
        for j in 0..16 {
            let a = j as f32 / 16.0 * TAU;
            for q in 2..6 {
                let q = q as f32 / 5.0;
                self.dot(
                    x + a.cos() * r * q,
                    y + a.sin() * r * q + q * q * 2.0,
                    if q > 0.9 { 0xfff4d8 } else { c },
                );
            }
        }
        self.dot(x, y, 0xffffff);
    }
    /// A paper lantern.
    fn lantern(&mut self, x: f32, y: f32, r: f32, c: u32) {
        self.glow(x, y, r * 4.0, 0xf08030, 0.5);
        self.oval(x, y, r, r * 1.15, c);
        self.oval(x, y + r * 0.2, r * 0.55, r * 0.7, 0xffd878);
        if r > 3.0 {
            self.rect(x - r * 0.5, y - r * 1.4, r, 1.4, 0xe0b040);
            self.rect(x - r * 0.5, y + r * 1.1, r, 1.4, 0xe0b040);
            self.line((x, y + r * 1.2), (x, y + r * 2.0), 1.0, 0xd83028);
        }
    }
    fn house(&mut self, x: f32, y: f32, w: f32, h: f32, wall: u32, roof: u32, lit: bool) {
        self.rect(x, y - h, w, h, wall);
        self.poly(
            &[
                (x - 3.0, y - h),
                (x + w * 0.5, y - h - w * 0.5),
                (x + w + 3.0, y - h),
            ],
            roof,
        );
        for k in 0..2 {
            let u = x + w * (0.22 + 0.4 * k as f32);
            self.rect(
                u,
                y - h * 0.7,
                w * 0.18,
                h * 0.3,
                if lit { 0xffc860 } else { 0x4c5868 },
            );
        }
    }
}

fn lamps() -> Art {
    let mut a = Art::new(0x141838, 0x3c2c50);
    a.stars(40, 40.0, 31);
    a.moon(88.0, 16.0, 9.0, true, 0x141838);
    a.burst(34.0, 24.0, 17.0, 0xf05848);
    a.burst(142.0, 20.0, 15.0, 0x58c8f0);
    // the temple, and the steps
    for (x, w, h) in [
        (60.0f32, 24.0f32, 34.0f32),
        (90.0, 18.0, 24.0),
        (116.0, 14.0, 18.0),
    ] {
        a.poly(
            &[
                (x, 58.0),
                (x + w * 0.1, 58.0 - h * 0.6),
                (x + w * 0.5, 58.0 - h),
                (x + w * 0.9, 58.0 - h * 0.6),
                (x + w, 58.0),
            ],
            0x584058,
        );
        a.rect(x + w * 0.4, 48.0, w * 0.2, 10.0, 0xf0a848);
    }
    for k in 0..4 {
        a.rect(
            0.0,
            58.0 + k as f32 * 2.6,
            176.0,
            2.6,
            [0x8c6448, 0x6c4838][k % 2],
        );
    }
    for (j, c) in [0xd83848u32, 0x3878c8, 0xe89030, 0x30a080, 0xb050b8]
        .into_iter()
        .enumerate()
    {
        a.small(
            36.0 + j as f32 * 26.0,
            66.0,
            17.0,
            true,
            c,
            0xa86c48,
            0x1c1210,
            0.9,
        );
    }
    a.rect(0.0, 68.0, 176.0, 36.0, 0x182444);
    for k in 0..50 {
        let (x, y) = (hash(k, 1, 33) * 176.0, 69.0 + hash(k, 2, 33) * 34.0);
        a.rect(x, y, 5.0, 1.0, [0x2c3c64, 0x101a34][k as usize % 2]);
    }
    for k in 0..22 {
        let v = (k as f32 / 22.0).powf(1.3);
        let (x, y, s) = (hash(k, 3, 33) * 170.0 + 3.0, 71.0 + v * 28.0, 1.1 + v * 2.2);
        a.glow(x, y, s * 5.0, 0xf09038, 0.55);
        a.oval(
            x,
            y + s * 0.5,
            s * 1.5,
            s * 0.6,
            [0x5c8c38, 0xe870a0][k as usize % 3 / 2],
        );
        a.oval(x, y - s * 0.4, s * 0.5, s, 0xffe898);
        a.rect(x - s * 0.5, y + s * 1.6, s, 1.0, 0xc87830);
    }
    a
}

fn lanterns() -> Art {
    let mut a = Art::new(0x101430, 0x3c2038);
    a.stars(30, 50.0, 41);
    a.moon(142.0, 18.0, 11.0, true, 0x101430);
    for k in 0..24 {
        let (x, y) = (hash(k, 1, 42) * 176.0, 4.0 + hash(k, 2, 42) * 46.0);
        a.lantern(x, y, 1.2 + hash(k, 3, 42) * 1.6, 0xf07830);
    }
    // roofs, turned up at the ends
    for (x, y, w) in [
        (-10.0f32, 66.0f32, 62.0f32),
        (124.0, 64.0, 66.0),
        (48.0, 58.0, 80.0),
    ] {
        a.rect(x + 6.0, y, w - 12.0, 24.0, 0x5c2420);
        for k in 0..5 {
            a.rect(
                x + 11.0 + k as f32 * (w - 22.0) / 4.6,
                y + 4.0,
                5.0,
                12.0,
                0xf0b050,
            );
        }
        a.poly(
            &[
                (x - 4.0, y - 3.0),
                (x + 5.0, y - 3.0),
                (x + w * 0.2, y - 13.0),
                (x + w * 0.8, y - 13.0),
                (x + w - 5.0, y - 3.0),
                (x + w + 4.0, y - 3.0),
                (x + w - 3.0, y + 2.0),
                (x + 3.0, y + 2.0),
            ],
            0x1c3838,
        );
        a.rect(x + w * 0.2, y - 14.0, w * 0.6, 1.6, 0xd8a840);
    }
    a.rect(0.0, 82.0, 176.0, 22.0, 0x54382c);
    for k in 0..6 {
        a.lantern(
            10.0 + k as f32 * 31.0,
            68.0 + (k % 2) as f32 * 3.0,
            4.4,
            [0xe03828, 0xf09828][k % 2],
        );
    }
    // the dragon, over the heads of those who carry it
    let at = |t: f32| (22.0 + t * 126.0, 82.0 - (t * 11.0).sin() * 6.0);
    for j in 0..40 {
        let (x, y) = at(j as f32 / 39.0);
        a.line(
            (x, y),
            (x, 98.0),
            if j % 5 == 2 { 1.4 } else { 0.0 },
            0x8c6438,
        );
        a.oval(x, y, 4.6, 5.0, [0xd03020, 0xe85028, 0xf0c040][j % 3]);
        if j % 2 == 0 {
            a.line((x, y - 4.0), (x - 2.0, y - 8.0), 1.4, 0x48b070);
        }
    }
    for j in 0..8 {
        let (x, _) = at((j as f32 * 5.0 + 2.0) / 39.0);
        a.small(x, 103.0, 13.0, false, 0xe8b030, 0xd8a070, 0x1c1210, 1.0);
    }
    let (x, y) = at(1.04);
    a.oval(x, y, 8.0, 7.0, 0xd03020);
    a.poly(
        &[
            (x + 3.0, y - 5.0),
            (x + 17.0, y - 2.0),
            (x + 17.0, y + 2.0),
            (x + 4.0, y + 2.0),
        ],
        0xe85028,
    );
    a.poly(
        &[
            (x + 2.0, y + 4.0),
            (x + 15.0, y + 6.0),
            (x + 14.0, y + 9.0),
            (x + 2.0, y + 8.0),
        ],
        0xf0c040,
    );
    a.line((x - 1.0, y - 6.0), (x - 9.0, y - 15.0), 2.0, 0xf0c040);
    a.line((x + 3.0, y - 6.0), (x - 1.0, y - 16.0), 2.0, 0xf0c040);
    a.oval(x + 5.0, y - 4.0, 2.6, 2.6, 0xf8f4e8);
    a.oval(x + 6.0, y - 4.0, 1.2, 1.4, 0x181018);
    a
}

fn carnival() -> Art {
    let mut a = Art::new(0x282050, 0x904860);
    a.burst(30.0, 18.0, 14.0, 0xf8c848);
    a.burst(148.0, 22.0, 16.0, 0xf070c0);
    for (k, (x, w, h, c)) in [
        (0.0f32, 34.0f32, 44.0f32, 0xb06848u32),
        (34.0, 28.0, 36.0, 0xc89058),
        (116.0, 28.0, 38.0, 0xa85860),
        (144.0, 34.0, 46.0, 0xc8a068),
    ]
    .into_iter()
    .enumerate()
    {
        a.rect(x, 82.0 - h, w, h, c);
        a.rect(x, 82.0 - h, w, 2.4, 0x6c3428);
        for i in 0..3 {
            for j in 0..2 {
                let (u, v) = (
                    x + 4.0 + i as f32 * (w - 6.0) / 3.0,
                    88.0 - h + j as f32 * 15.0,
                );
                a.rect(
                    u,
                    v,
                    4.4,
                    8.0,
                    if (i + j + k) % 3 == 0 {
                        0x3c3048
                    } else {
                        0xf8c868
                    },
                );
                a.oval(
                    u + 2.2,
                    v,
                    2.2,
                    2.2,
                    if (i + j + k) % 3 == 0 {
                        0x3c3048
                    } else {
                        0xf8c868
                    },
                );
            }
        }
    }
    a.rect(0.0, 82.0, 176.0, 22.0, 0x24405c);
    for k in 0..40 {
        a.rect(
            hash(k, 1, 52) * 176.0,
            83.0 + hash(k, 2, 52) * 20.0,
            6.0,
            1.0,
            [0x3c6484, 0xc88850][k as usize % 2],
        );
    }
    // the mask, as big as the week
    let (x, y) = (88.0f32, 50.0f32);
    for (j, c) in [
        0xd83048u32,
        0xf0a828,
        0x30a078,
        0x3878d0,
        0xb048b0,
        0x3878d0,
        0x30a078,
        0xf0a828,
        0xd83048,
    ]
    .into_iter()
    .enumerate()
    {
        let t = (j as f32 / 8.0 - 0.5) * 2.5;
        let (dx, dy) = (t.sin(), -t.cos());
        a.line(
            (x + dx * 16.0, y + dy * 12.0),
            (x + dx * 44.0, y + dy * 42.0),
            6.0,
            c,
        );
        a.line(
            (x + dx * 20.0, y + dy * 16.0),
            (x + dx * 42.0, y + dy * 40.0),
            1.0,
            0xf8ecd0,
        );
        a.oval(x + dx * 44.0, y + dy * 42.0, 4.4, 4.4, c);
        a.oval(x + dx * 44.0, y + dy * 42.0, 1.8, 1.8, 0xf8e080);
    }
    a.oval(x, y + 6.0, 25.0, 28.0, 0x8c7458);
    a.oval(x, y + 4.0, 24.0, 28.0, 0xf4ecdc);
    a.oval(x + 9.0, y + 8.0, 13.0, 22.0, 0xe0d0b8);
    a.oval(x - 1.0, y + 7.0, 16.0, 22.0, 0xf4ecdc);
    a.poly(
        &[
            (x - 25.0, y - 8.0),
            (x, y - 16.0),
            (x + 25.0, y - 8.0),
            (x + 21.0, y + 8.0),
            (x + 4.0, y + 4.0),
            (x - 4.0, y + 4.0),
            (x - 21.0, y + 8.0),
        ],
        0xc82848,
    );
    a.line((x - 24.0, y - 8.0), (x, y - 16.0), 1.6, 0xf0c848);
    a.line((x, y - 16.0), (x + 24.0, y - 8.0), 1.6, 0xf0c848);
    for s in [-1.0f32, 1.0] {
        a.oval(x + s * 11.0, y - 3.0, 6.6, 4.4, 0xf0c848);
        a.oval(x + s * 11.0, y - 3.0, 5.2, 3.2, 0x181020);
        a.oval(x + s * 12.0, y - 3.4, 1.2, 1.2, 0xf8f4e8);
        a.oval(x + s * 13.0, y + 14.0, 4.0, 3.0, 0xf0a8a0);
    }
    a.poly(
        &[
            (x - 2.0, y),
            (x + 2.0, y),
            (x + 4.0, y + 12.0),
            (x - 3.0, y + 12.0),
        ],
        0xe0d0b8,
    );
    a.line((x - 9.0, y + 19.0), (x, y + 23.0), 2.2, 0xc82848);
    a.line((x, y + 23.0), (x + 9.0, y + 18.0), 2.2, 0xc82848);
    a.oval(x, y - 13.0, 3.6, 3.6, 0x48b0e0);
    for k in 0..90 {
        let c = [0xe83858u32, 0xf8d048, 0x48a8e8, 0x58c868, 0xf080d0][k as usize % 5];
        let (x, y) = (hash(k, 1, 53) * 176.0, hash(k, 2, 53) * 104.0);
        a.rect(x, y, 2.0, 1.0 + (k % 2) as f32, c);
    }
    a
}

fn maypole() -> Art {
    let mut a = Art::new(0x78b8e8, 0xd8ecf0);
    for (x, y, r) in [
        (24.0f32, 16.0f32, 9.0f32),
        (36.0, 18.0, 7.0),
        (140.0, 12.0, 10.0),
        (152.0, 15.0, 7.0),
    ] {
        a.oval(x, y, r * 1.6, r * 0.6, 0xffffff);
    }
    a.hills(52.0, 8.0, 40.0, 61, 0x6ca858, 0x4c8840);
    a.house(8.0, 62.0, 24.0, 14.0, 0xe8dcc0, 0xa86838, false);
    a.house(140.0, 60.0, 26.0, 15.0, 0xe0d0b0, 0x8c5430, false);
    a.hills(66.0, 3.0, 60.0, 62, 0x88c060, 0x4c8c3c);
    for (x, y) in [(44.0f32, 60.0f32), (128.0, 58.0)] {
        a.line((x, y + 6.0), (x, y - 8.0), 3.0, 0x6c4c30);
        for k in 0..14 {
            a.oval(
                x + hash(k, 1, 63) * 22.0 - 11.0,
                y - 20.0 + hash(k, 2, 63) * 14.0,
                4.4,
                4.0,
                [0xf8d0e0, 0xf0a8c0, 0xffffff][k as usize % 3],
            );
        }
    }
    let (x, top) = (88.0f32, 8.0f32);
    let hues = [
        0xe04050u32,
        0xf4ecdc,
        0x3878d0,
        0xf0c040,
        0x48a048,
        0xb060c0,
        0xf08838,
        0x3878d0,
    ];
    let folk: Vec<(f32, f32)> = (0..8)
        .map(|j| {
            let t = (j as f32 + 0.5) / 8.0 * TAU;
            (x + t.cos() * 52.0, 82.0 + t.sin() * 13.0)
        })
        .collect();
    // (those behind, then the pole, then those before)
    let mut order: Vec<usize> = (0..8).collect();
    order.sort_by(|p, q| folk[*p].1.total_cmp(&folk[*q].1));
    for (n, &j) in order.iter().enumerate() {
        if n == 4 {
            for k in 0..26 {
                a.rect(
                    x - 2.0,
                    top + 4.0 + k as f32 * 3.0,
                    4.0,
                    3.0,
                    [0xf4ecdc, 0xd03848][k % 2],
                );
            }
            for k in 0..22 {
                let t = k as f32 / 22.0 * TAU;
                a.oval(
                    x + t.cos() * 11.0,
                    top + 6.0 + t.sin() * 3.4,
                    2.4,
                    2.2,
                    [0x4c9038, 0xf0a0b8, 0x68b048, 0xf8e060][k % 4],
                );
            }
            a.oval(x, top, 2.8, 2.8, 0xf0c040);
        }
        let (fx, fy) = folk[j];
        let hand = (fx + (x - fx) * 0.08, fy - 17.0);
        a.line(
            (x, top + 6.0),
            ((x + hand.0) * 0.5, (top + hand.1) * 0.5 + 8.0),
            1.4,
            hues[j],
        );
        a.line(
            ((x + hand.0) * 0.5, (top + hand.1) * 0.5 + 8.0),
            hand,
            1.4,
            hues[j],
        );
        let c = [
            0x4878b8u32,
            0xc84848,
            0xf0d8a0,
            0x58885c,
            0xb86898,
            0x887048,
            0xe8a048,
            0x6860a8,
        ][j];
        a.small(
            fx,
            fy,
            21.0,
            j % 2 == 0,
            c,
            0xe8b890,
            [0x7c4c28, 0xd8a848, 0x3c2818][j % 3],
            0.75,
        );
    }
    for k in 0..36 {
        a.dot(
            hash(k, 1, 64) * 176.0,
            hash(k, 2, 64) * 100.0,
            [0xffffff, 0xf8c0d0][k as usize % 2],
        );
    }
    a
}

fn midsummer() -> Art {
    let mut a = Art::new(0x2c3868, 0xe08048);
    a.stars(20, 26.0, 71);
    // the town and its two spires, against the last of the light
    for (x, w, h) in [
        (0.0f32, 26.0f32, 18.0f32),
        (24.0, 18.0, 26.0),
        (44.0, 24.0, 20.0),
        (108.0, 22.0, 22.0),
        (128.0, 26.0, 17.0),
        (152.0, 26.0, 24.0),
    ] {
        a.rect(x, 62.0 - h, w, h, 0x2c2038);
        a.poly(
            &[
                (x - 1.0, 62.0 - h),
                (x + w * 0.5, 52.0 - h),
                (x + w + 1.0, 62.0 - h),
            ],
            0x2c2038,
        );
        a.rect(x + w * 0.4, 66.0 - h, 3.0, 4.0, 0xf0b050);
    }
    for x in [72.0f32, 92.0] {
        a.rect(x, 26.0, 11.0, 36.0, 0x2c2038);
        a.poly(
            &[(x - 1.0, 26.0), (x + 5.5, 4.0), (x + 12.0, 26.0)],
            0x2c2038,
        );
        a.rect(x + 4.0, 34.0, 3.0, 7.0, 0xf0b050);
    }
    a.rect(0.0, 62.0, 176.0, 42.0, 0x4c3438);
    a.glow(88.0, 72.0, 80.0, 0xf07828, 0.8);
    for k in 0..9 {
        let t = (k as f32 / 8.0 - 0.5) * 1.6;
        a.line(
            (88.0 + t * 26.0, 92.0),
            (88.0 - t * 5.0, 68.0),
            3.6,
            [0x5c3820, 0x3c2418][k % 2],
        );
    }
    for (n, (c, w, h)) in [
        (0xd84818u32, 21.0f32, 50.0f32),
        (0xf08828, 15.0, 40.0),
        (0xffc848, 9.0, 28.0),
        (0xfff0b0, 4.6, 15.0),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..5 {
            let u = j as f32 - 2.0;
            let tip = h * (1.0 - u.abs() * 0.2) * (0.86 + 0.14 * hash(j, n as i32, 72));
            let x = 88.0 + u * w * 0.36;
            a.poly(
                &[
                    (x - w * 0.36, 88.0),
                    (x - w * 0.2, 88.0 - tip * 0.5),
                    (x + u * 1.4, 88.0 - tip),
                    (x + w * 0.24, 88.0 - tip * 0.45),
                    (x + w * 0.36, 88.0),
                ],
                c,
            );
        }
    }
    for k in 0..40 {
        let (x, y) = (
            88.0 + (hash(k, 1, 73) - 0.5) * 70.0,
            8.0 + hash(k, 2, 73) * 50.0,
        );
        a.dot(x, y, [0xffd060, 0xf08030][k as usize % 2]);
    }
    // one who leaps it, and those who are glad that it is not they
    let (x, y) = (118.0f32, 42.0f32);
    a.line((x, y), (x - 3.0, y + 12.0), 6.0, 0x281820);
    a.line((x - 3.0, y + 12.0), (x + 9.0, y + 17.0), 3.0, 0x281820);
    a.line((x - 3.0, y + 12.0), (x - 14.0, y + 14.0), 3.0, 0x281820);
    a.line((x, y + 2.0), (x + 10.0, y - 6.0), 2.4, 0x281820);
    a.line((x, y + 2.0), (x - 10.0, y - 5.0), 2.4, 0x281820);
    a.oval(x + 1.0, y - 5.0, 3.6, 4.0, 0x281820);
    a.line((x - 6.0, y + 3.0), (x - 5.0, y + 11.0), 1.0, 0xf09040);
    for j in 0..9 {
        let x = 8.0 + j as f32 * 20.0;
        if (68.0..112.0).contains(&x) {
            continue;
        }
        a.small(
            x,
            102.0,
            24.0,
            j % 2 == 0,
            0x281820,
            0x502c20,
            0x1c1018,
            hash(j, 1, 74),
        );
        let s = if x < 88.0 { 1.0 } else { -1.0 };
        a.line((x + s * 4.0, 84.0), (x + s * 6.0, 100.0), 1.0, 0xe88038);
    }
    a
}

fn harvest() -> Art {
    let mut a = Art::new(0xf0a860, 0xf8dca0);
    a.glow(140.0, 26.0, 50.0, 0xfff0b0, 0.8);
    a.oval(140.0, 28.0, 9.0, 9.0, 0xfff4c8);
    a.hills(46.0, 8.0, 50.0, 81, 0xb88840, 0xd8a848);
    a.hills(56.0, 4.0, 34.0, 82, 0xe0b850, 0xc89838);
    for (x, y, s) in [
        (20.0f32, 62.0f32, 1.0f32),
        (44.0, 58.0, 0.7),
        (152.0, 61.0, 1.0),
        (128.0, 57.0, 0.7),
    ] {
        for k in 0..7 {
            let u = k as f32 - 3.0;
            a.line(
                (x + u * 2.4 * s, y),
                (x + u * 0.7 * s, y - 13.0 * s),
                2.4 * s,
                [0xc89838, 0xe8c050][k % 2],
            );
            a.line(
                (x + u * 0.7 * s, y - 13.0 * s),
                (x + u * 2.0 * s, y - 19.0 * s),
                2.0 * s,
                0xf0d070,
            );
        }
        a.rect(x - 4.0 * s, y - 13.0 * s, 8.0 * s, 2.0, 0xa86830);
    }
    a.rect(0.0, 62.0, 176.0, 42.0, 0x98803c);
    // the last sheaf, at the head of the table
    let (x, y) = (88.0f32, 70.0f32);
    for k in 0..11 {
        let u = k as f32 - 5.0;
        a.line(
            (x + u * 3.0, y + 4.0),
            (x + u * 0.6, y - 18.0),
            3.4,
            [0xc89838, 0xe8c050, 0xf0d070][k % 3],
        );
    }
    a.line((x - 4.0, y - 22.0), (x - 17.0, y - 14.0), 4.0, 0xe8c050);
    a.line((x + 4.0, y - 22.0), (x + 17.0, y - 14.0), 4.0, 0xe8c050);
    a.poly(
        &[
            (x - 6.0, y - 18.0),
            (x + 6.0, y - 18.0),
            (x + 5.0, y - 27.0),
            (x - 5.0, y - 27.0),
        ],
        0xf0d070,
    );
    a.rect(x - 6.0, y - 19.0, 12.0, 3.0, 0xc83838);
    a.oval(x, y - 33.0, 6.4, 7.0, 0xf4dc90);
    a.dot(x - 2.4, y - 34.0, 0x4c3018);
    a.dot(x + 2.4, y - 34.0, 0x4c3018);
    a.line((x - 2.0, y - 30.4), (x + 2.0, y - 30.4), 1.0, 0xa84830);
    for k in 0..9 {
        let t = PI + k as f32 / 8.0 * PI;
        a.oval(
            x + t.cos() * 7.0,
            y - 36.0 + t.sin() * 5.0,
            2.4,
            2.4,
            [0xc83030, 0xf08828, 0x688c30][k % 3],
        );
    }
    // who had a hand in it
    for (j, c) in [
        0x4878b8u32,
        0xb84840,
        0x688450,
        0x906098,
        0xd89038,
        0x487080,
    ]
    .into_iter()
    .enumerate()
    {
        let x = 16.0 + j as f32 * 28.8;
        if j != 2 && j != 3 {
            a.small(
                x,
                90.0,
                26.0,
                j % 2 == 0,
                c,
                0xe8b088,
                [0x7c4c28, 0xc89040, 0x3c2818][j % 3],
                [0.1, 0.8, 0.0, 0.0, 0.3, 0.7][j],
            );
        }
    }
    a.poly(
        &[(8.0, 80.0), (168.0, 80.0), (176.0, 90.0), (0.0, 90.0)],
        0xf4ecdc,
    );
    a.rect(0.0, 90.0, 176.0, 5.0, 0xd8c8a8);
    for x in [14.0f32, 84.0, 156.0] {
        a.rect(x, 95.0, 4.0, 9.0, 0x5c3820);
    }
    for (x, r) in [(28.0f32, 8.0f32), (112.0, 6.0), (148.0, 7.0)] {
        for u in [-0.6f32, 0.6, 0.0] {
            a.oval(
                x + u * r,
                82.0,
                r * 0.7,
                r * 0.8,
                [0xd86818, 0xf08828][(u == 0.0) as usize],
            );
        }
        a.line((x, 82.0 - r * 0.7), (x + 1.0, 80.0 - r), 1.6, 0x587830);
    }
    for (x, c) in [(52.0f32, 0xb87038u32), (74.0, 0xc88848), (128.0, 0xa86030)] {
        a.oval(x, 84.0, 8.0, 3.6, c);
        for k in 0..3 {
            a.line(
                (x - 4.0 + k as f32 * 4.0, 81.6),
                (x - 2.6 + k as f32 * 4.0, 84.6),
                1.0,
                0xf0c880,
            );
        }
    }
    for x in [40.0f32, 64.0, 94.0, 138.0] {
        a.rect(x - 2.0, 78.0, 4.4, 7.0, 0x7c5030);
        a.rect(x - 2.0, 77.0, 4.4, 1.8, 0xf8f4e0);
    }
    for (k, c) in [0xc82c28u32, 0x88a830, 0xd84030, 0xe0b030]
        .into_iter()
        .enumerate()
    {
        a.oval(
            98.0 + k as f32 * 3.0,
            84.0 - (k % 2) as f32 * 2.0,
            2.0,
            2.0,
            c,
        );
    }
    a
}

fn midwinter() -> Art {
    let mut a = Art::new(0x101c40, 0x384878);
    a.stars(50, 44.0, 91);
    a.moon(150.0, 16.0, 7.0, false, 0x101c40);
    a.hills(54.0, 8.0, 44.0, 92, 0x8898c0, 0x7084b0);
    for (x, w, h) in [
        (6.0f32, 26.0f32, 16.0f32),
        (36.0, 20.0, 13.0),
        (120.0, 22.0, 14.0),
        (146.0, 26.0, 17.0),
    ] {
        a.house(x, 68.0, w, h, 0x5c4438, 0xe8f0fc, true);
        a.glow(x + w * 0.5, 64.0, 16.0, 0xf0a040, 0.35);
    }
    a.hills(70.0, 3.0, 50.0, 93, 0xe0e8f8, 0xa8b8dc);
    let x = 88.0f32;
    a.glow(x, 50.0, 62.0, 0xf0b050, 0.55);
    a.rect(x - 3.0, 82.0, 6.0, 8.0, 0x5c3c20);
    for (n, (y, w)) in [(84.0f32, 31.0f32), (68.0, 25.0), (52.0, 19.0), (37.0, 13.0)]
        .into_iter()
        .enumerate()
    {
        let tip = y - 24.0;
        a.poly(
            &[
                (x - w, y),
                (x, tip),
                (x + w, y),
                (x + w * 0.4, y + 2.6),
                (x, y + 1.0),
                (x - w * 0.4, y + 2.6),
            ],
            [0x1c5030, 0x24603a][n % 2],
        );
        a.poly(
            &[(x, tip), (x + w, y), (x + w * 0.4, y + 2.6), (x + 2.0, y)],
            0x143c26,
        );
        for s in [-1.0f32, 1.0] {
            a.line((x + s * w, y), (x + s * w * 0.7, y - 6.0), 2.4, 0xf0f4ff);
        }
        for k in 0..5 {
            let u = (k as f32 - 2.0) / 2.4;
            let (cx, cy) = (x + u * w * 0.8, y - 3.0 - (1.0 - u.abs()) * 4.0);
            if k % 2 == 0 {
                a.rect(cx, cy - 3.0, 1.4, 3.0, 0xf8f0e0);
                a.glow(cx, cy - 5.0, 6.0, 0xffc050, 0.6);
                a.oval(cx + 0.5, cy - 5.0, 1.2, 1.9, 0xffe890);
            } else {
                a.oval(
                    cx,
                    cy + 1.6,
                    2.2,
                    2.2,
                    [0xd83038, 0x3880d0, 0xf0c040, 0xd83038][n],
                );
                a.dot(cx - 1.0, cy + 0.8, 0xffffff);
            }
        }
    }
    a.glow(x, 11.0, 18.0, 0xffe080, 0.7);
    for j in 0..5 {
        let t = -PI / 2.0 + j as f32 / 5.0 * TAU;
        a.line(
            (x, 11.0),
            (x + t.cos() * 6.4, 11.0 + t.sin() * 6.4),
            2.0,
            0xffe070,
        );
    }
    a.oval(x, 11.0, 2.8, 2.8, 0xfff8d0);
    for (gx, w, h, c, r) in [
        (66.0f32, 11.0f32, 8.0f32, 0xc83038u32, 0xf0d060u32),
        (79.0, 8.0, 11.0, 0x3868b0, 0xf8f0e0),
        (98.0, 12.0, 7.0, 0x3c9050, 0xd83838),
        (112.0, 8.0, 6.0, 0xe0a838, 0x8c2c68),
    ] {
        a.rect(gx, 95.0 - h, w, h, c);
        a.rect(gx + w * 0.42, 95.0 - h, 1.8, h, r);
        a.oval(gx + w * 0.3, 94.0 - h, 2.0, 1.4, r);
        a.oval(gx + w * 0.7, 94.0 - h, 2.0, 1.4, r);
    }
    for (j, c) in [0xb83840u32, 0x486898, 0x587c48].into_iter().enumerate() {
        a.small(
            18.0 + j as f32 * 14.0,
            97.0,
            23.0,
            j % 2 == 0,
            c,
            0xe8b088,
            [0x7c4c28, 0xd8b060, 0x3c2818][j],
            0.15,
        );
        a.oval(18.0 + j as f32 * 14.0, 77.8, 1.0, 1.4, 0x582820);
    }
    // and one who does not feel the cold
    let (x, y) = (146.0f32, 98.0f32);
    for (dy, r) in [(0.0f32, 10.0f32), (-14.0, 7.6), (-25.0, 5.6)] {
        a.oval(x + 1.0, y - 6.0 + dy, r, r, 0xb0c0e0);
        a.oval(x - 1.0, y - 7.0 + dy, r * 0.92, r * 0.92, 0xf4f8ff);
    }
    a.rect(x - 6.0, y - 27.0, 12.0, 2.6, 0xc83038);
    a.line((x + 4.0, y - 26.0), (x + 7.0, y - 17.0), 2.6, 0xc83038);
    a.rect(x - 7.0, y - 37.0, 14.0, 2.0, 0x201c28);
    a.rect(x - 4.4, y - 45.0, 9.0, 8.0, 0x201c28);
    a.dot(x - 3.0, y - 33.0, 0x181018);
    a.dot(x + 1.0, y - 33.0, 0x181018);
    a.line((x - 1.0, y - 31.0), (x - 8.0, y - 30.0), 1.6, 0xf08828);
    a.line((x + 7.0, y - 22.0), (x + 17.0, y - 30.0), 1.4, 0x5c3c20);
    a.line((x - 7.0, y - 22.0), (x - 16.0, y - 17.0), 1.4, 0x5c3c20);
    a.snow(110, 94);
    a
}
