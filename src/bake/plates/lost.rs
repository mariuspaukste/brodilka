//! What is held up in *Nobody Is Steering* (`web/studio/plan.txt`): a boat in
//! the fog, a bird with opinions, a jarl who wants some, and two lights.
use super::*;

const INK: u32 = 0x10141c;
const PALE: u32 = 0xa8c4cc;

impl Art {
    /// Water from `y` down, by night, with a light upon it at `x`.
    fn swell(&mut self, y: f32, top: u32, low: u32, seed: u32, shine: Option<(f32, u32)>) {
        self.hills(y, 0.0, 30.0, seed, top, low);
        for k in 0..90 {
            let (u, v) = (hash(k, 1, seed), hash(k, 2, seed));
            let q = y + 2.0 + v * v * (H as f32 - y);
            let l = 3.0 + (q - y) * 0.22;
            let x = u * W as f32;
            let c = mix(rgb(top), rgb(0xc8dce4), 0.22 + 0.2 * hash(k, 3, seed));
            for j in 0..l as i32 {
                if let Some(p) = self.at(x as i32 + j, (q + ((j as f32) * 0.5).sin()) as i32) {
                    *p = c;
                }
            }
        }
        if let Some((x, c)) = shine {
            for k in 0..34 {
                let q = y + 1.0 + k as f32 * 1.7;
                let w = 2.0 + k as f32 * 0.45 * hash(k, 5, seed);
                let o = (hash(k, 6, seed) - 0.5) * (3.0 + k as f32 * 0.3);
                self.line((x + o - w, q), (x + o + w, q), 1.0, c);
            }
        }
    }
    /// Fog, in bands, over all that is there.
    fn fog(&mut self, y0: f32, y1: f32, c: u32, thick: f32, seed: u32) {
        let c = rgb(c);
        for y in y0 as i32..y1 as i32 {
            for x in 0..W as i32 {
                let n = wave(x as f32 / 34.0 + y as f32 * 0.03, seed)
                    * wave(y as f32 / 9.0 + x as f32 * 0.008, seed ^ 3);
                let edge = ((y as f32 - y0) / 14.0)
                    .min((y1 - y as f32) / 14.0)
                    .clamp(0.0, 1.0);
                if let Some(p) = self.at(x, y) {
                    *p = mix(*p, c, (0.25 + n) * thick * edge);
                }
            }
        }
    }
    /// The Sparrow from the side, her bow to the left, her middle at (x, y).
    fn sparrow(&mut self, x: f32, y: f32, s: f32, pull: f32) {
        let at = |u: f32, v: f32| (x + u * s, y - v * s);
        // who is in her: a big one, and a small one, with their backs to it
        for (u, big, coat, hair) in [
            (-0.34f32, 0.84f32, 0x4c6c84, 0xc8b070),
            (0.12, 1.0, 0x84483c, 0x8c5c34),
        ] {
            let l = 0.1 * pull;
            self.poly(
                &[
                    at(u - 0.13, 0.12),
                    at(u - 0.12 - l, 0.5 * big),
                    at(u + 0.04 - l, 0.54 * big),
                    at(u + 0.12, 0.12),
                ],
                coat,
            );
            let sh = (u - 0.03 - l, 0.46 * big);
            self.line(at(sh.0, sh.1), at(u + 0.2, 0.32), s * 0.07, coat);
            self.line(at(u + 0.2, 0.32), at(u + 0.29, 0.31), s * 0.055, PALE);
            let h = at(u - 0.03 - l, 0.66 * big);
            self.oval(h.0, h.1, s * 0.085, s * 0.1, PALE);
            self.oval(h.0 - s * 0.03, h.1 - s * 0.05, s * 0.085, s * 0.07, hair);
            self.dot(h.0 + s * 0.05, h.1, INK);
            // the oar
            self.line(at(u + 0.32, 0.36), at(u - 0.12, -0.24), 1.6, 0xb09468);
            self.oval(
                at(u - 0.14, -0.27).0,
                at(u - 0.14, -0.27).1,
                3.0,
                1.6,
                0xc8ac7c,
            );
        }
        let hull = [
            at(-1.0, 0.44),
            at(-0.8, 0.2),
            at(-0.3, 0.1),
            at(0.4, 0.1),
            at(0.82, 0.2),
            at(0.98, 0.42),
            at(0.86, 0.02),
            at(0.5, -0.18),
            at(-0.5, -0.18),
            at(-0.88, 0.02),
        ];
        self.poly(&hull, 0x4c3c34);
        for k in 0..3 {
            let v = 0.12 - k as f32 * 0.09;
            let w = 0.84 - k as f32 * 0.1;
            self.line(at(-w, v + 0.07), at(-0.3, v - 0.02), 1.0, 0x7c6450);
            self.line(at(-0.3, v - 0.02), at(0.4, v - 0.02), 1.0, 0x7c6450);
            self.line(at(0.4, v - 0.02), at(w, v + 0.07), 1.0, 0x7c6450);
        }
        self.line(at(-1.0, 0.44), at(-0.8, 0.2), 1.6, 0x3c70a0);
        self.line(at(-0.8, 0.2), at(0.82, 0.2), 1.0, 0x3c70a0);
        // the tiller
        self.line(at(0.9, 0.36), at(0.6, 0.34), 1.6, 0xa88458);
        self.line(at(0.9, 0.38), at(0.96, -0.2), 2.4, 0x5c4838);
    }
    /// A puffin, `s` high, his feet at (x, y), looking to `d`.
    fn puffin(&mut self, x: f32, y: f32, s: f32, d: f32, cross: bool) {
        let at = |u: f32, v: f32| (x + u * s * d, y - v * s);
        for u in [-0.08f32, 0.1] {
            self.line(at(u, 0.14), at(u, 0.02), (s * 0.05).max(1.0), 0xf07828);
            let f = at(u + 0.05, 0.02);
            self.oval(f.0, f.1, s * 0.09, (s * 0.03).max(0.8), 0xf07828);
        }
        let (bx, by) = at(0.0, 0.36);
        self.oval(bx, by, s * 0.235, s * 0.29, INK);
        let (bx, by) = at(0.07, 0.34);
        self.oval(bx, by, s * 0.17, s * 0.245, 0xf4f2ea);
        // his wing; held behind him
        self.poly(
            &[
                at(-0.12, 0.56),
                at(-0.02, 0.44),
                at(-0.14, 0.16),
                at(-0.3, 0.1),
                at(-0.24, 0.4),
            ],
            0x242a34,
        );
        self.line(at(-0.08, 0.46), at(-0.2, 0.16), 1.0, 0x4a5464);
        let (hx, hy) = at(0.03, 0.75);
        self.oval(hx, hy, s * 0.165, s * 0.16, INK);
        let (cx, cy) = at(0.09, 0.735);
        self.oval(cx, cy, s * 0.115, s * 0.12, 0xe8e6e0);
        // the beak: three bands of it
        self.poly(&[at(0.16, 0.85), at(0.37, 0.71), at(0.17, 0.62)], 0xf05028);
        self.poly(
            &[
                at(0.16, 0.85),
                at(0.235, 0.8),
                at(0.235, 0.65),
                at(0.17, 0.62),
            ],
            0x4c5c78,
        );
        self.line(at(0.235, 0.8), at(0.235, 0.65), 1.0, 0xf8d060);
        self.line(at(0.17, 0.72), at(0.35, 0.705), 1.0, 0x8c2c14);
        let (ex, ey) = at(0.1, 0.78);
        self.oval(ex, ey, (s * 0.035).max(1.0), (s * 0.035).max(1.0), 0xc83c20);
        self.dot(ex, ey, INK);
        if cross {
            self.line(at(0.01, 0.87), at(0.16, 0.82), (s * 0.03).max(1.0), INK);
        }
    }
    /// The cliff, with a red house or two under it and a light over it.
    fn skarvik(&mut self, y: f32, k: f32) {
        self.hills(y, 0.0, 9.0, 3, 0x2c3444, 0x202838);
        for n in 0..5 {
            let x = 26.0 + n as f32 * 31.0 + hash(n, 2, 5) * 8.0;
            let s = 7.0 * k;
            self.rect(x, y - s, s * 1.5, s, 0x7c2c24);
            self.poly(
                &[
                    (x - 1.0, y - s),
                    (x + s * 0.75, y - s * 1.7),
                    (x + s * 1.5 + 1.0, y - s),
                ],
                0x3c4454,
            );
            self.rect(x + s * 0.5, y - s * 0.7, 2.0, 2.0, 0xffd070);
        }
    }
    /// A low woman, broad in the shoulder, her feet at (x, y).
    fn thurid(&mut self, x: f32, y: f32, h: f32, d: f32) {
        self.one(x, y, h, 0.0, 0x3c4c6c, 0x6c7c98, 0xc8a860, d);
        let at = |u: f32, v: f32| (x + u * h * d, y - v * h);
        self.poly(
            &[at(-0.02, 0.0), at(0.0, 0.5), at(0.13, 0.5), at(0.17, 0.0)],
            0xd8d0c0,
        );
        self.line(at(-0.08, 0.92), at(-0.14, 0.6), h * 0.06, 0xc8a860);
    }
}

pub(super) fn round() -> Art {
    let mut a = Art::new(0x28344c, 0x5c6c80);
    a.oval(130.0, 26.0, 9.0, 9.0, 0xa8b4bc);
    a.glow(130.0, 26.0, 40.0, 0xa8b8c8, 0.5);
    // the Bird Rock
    a.poly(
        &[
            (4.0, 62.0),
            (14.0, 26.0),
            (22.0, 16.0),
            (34.0, 22.0),
            (44.0, 48.0),
            (52.0, 62.0),
        ],
        0x2c3440,
    );
    a.poly(
        &[(22.0, 16.0), (34.0, 22.0), (40.0, 40.0), (28.0, 34.0)],
        0x485464,
    );
    for k in 0..18 {
        let (x, y) = (12.0 + hash(k, 1, 6) * 30.0, 26.0 + hash(k, 2, 6) * 30.0);
        a.rect(x, y, 1.0, 2.0, 0xd8dce0);
    }
    a.swell(60.0, 0x3c5068, 0x182434, 4, Some((130.0, 0x8c9cac)));
    a.fog(34.0, 74.0, 0x98a8b4, 0.9, 11);
    // where she has been; and been
    for k in 0..46 {
        let t = 0.3 + k as f32 * 0.09;
        a.dot(92.0 + t.cos() * 72.0, 82.0 + t.sin() * 15.0, 0x8ca4b4);
    }
    a.sparrow(94.0, 80.0, 44.0, 1.0);
    // and where they are both looking
    a.glow(134.0, 58.0, 16.0, 0xb8d8e8, 0.35);
    a.fog(84.0, 104.0, 0x8c9cac, 0.8, 5);
    a
}
pub(super) fn harald() -> Art {
    let mut a = Art::new(0x6c8cac, 0xc8d4d8);
    a.hills(46.0, 6.0, 40.0, 4, 0x8c9cb0, 0x70849c);
    a.swell(52.0, 0x5c84a4, 0x34586c, 7, None);
    // four hundred of them, looking at the sea
    a.hills(72.0, 9.0, 46.0, 9, 0xb8c0c4, 0x7c8488);
    for k in 0..26 {
        let x = 4.0 + k as f32 * 6.8;
        if (60.0..112.0).contains(&x) {
            continue;
        }
        let y = 72.0 + hash(k, 1, 3) * 5.0;
        a.oval(x, y, 1.9, 3.0, INK);
        a.oval(x, y - 3.4, 1.4, 1.4, INK);
        a.dot(x, y - 6.0, 0xffffff);
    }
    // the foot of the light, and the light upon him
    a.line((160.0, 104.0), (150.0, 40.0), 4.0, 0x6c5038);
    a.line((172.0, 104.0), (152.0, 44.0), 4.0, 0x5c4430);
    a.line((176.0, 52.0), (112.0, 14.0), 3.4, 0x7c5c40);
    a.glow(118.0, 14.0, 34.0, 0xffb050, 1.2);
    a.rect(111.0, 10.0, 13.0, 9.0, 0x30343c);
    for k in 0..5 {
        a.oval(
            113.0 + k as f32 * 2.4,
            8.6,
            2.4,
            3.6,
            [0xffa030, 0xffe080][k % 2],
        );
    }
    a.hills(94.0, 3.0, 60.0, 5, 0xd8dce0, 0xa0a8b0);
    a.oval(84.0, 98.0, 24.0, 7.0, 0x7c848c);
    a.oval(82.0, 95.0, 19.0, 4.0, 0xa0a8ac);
    a.puffin(82.0, 96.0, 66.0, 1.0, true);
    a.glow(100.0, 40.0, 40.0, 0xffb860, 0.3);
    a
}
pub(super) fn jarl() -> Art {
    let mut a = Art::new(0x141820, 0x20262e);
    // the ribs of the roof
    for k in 0..9 {
        let x = k as f32 * 22.0;
        a.line((x, 0.0), (88.0 + (x - 88.0) * 0.7, 34.0), 3.0, 0x342c28);
    }
    a.glow(88.0, 58.0, 84.0, 0x4898c0, 1.5);
    // forty who agree
    for row in 0..3 {
        for k in 0..6 {
            for d in [-1.0f32, 1.0] {
                let s = 1.0 + row as f32 * 0.42;
                let x = 88.0 + d * (26.0 + k as f32 * 9.0 * s + row as f32 * 6.0);
                let y = 56.0 + row as f32 * 13.0 + k as f32 * 1.4;
                let c = [0x34424c, 0x3c4a50, 0x2c3a44][(k + row) % 3];
                a.poly(
                    &[
                        (x - 4.0 * s, y + 11.0 * s),
                        (x - 3.0 * s, y),
                        (x + 3.0 * s, y),
                        (x + 4.0 * s, y + 11.0 * s),
                    ],
                    c,
                );
                a.oval(x, y - 3.0 * s, 2.6 * s, 3.2 * s, 0x7c9498);
                a.poly(
                    &[
                        (x - 3.0 * s, y - 3.6 * s),
                        (x, y - 8.0 * s),
                        (x + 3.0 * s, y - 3.6 * s),
                    ],
                    0x5c6468,
                );
                // (asleep, very nearly)
                a.dot(x - 1.0 * s, y - 2.6 * s, INK);
                a.dot(x + 1.0 * s, y - 2.6 * s, INK);
            }
        }
    }
    // the ship's stern, for a seat
    a.poly(
        &[
            (60.0, 92.0),
            (52.0, 44.0),
            (58.0, 34.0),
            (64.0, 60.0),
            (112.0, 60.0),
            (118.0, 34.0),
            (124.0, 44.0),
            (116.0, 92.0),
        ],
        0x4c3828,
    );
    for k in 0..5 {
        a.line(
            (62.0, 66.0 + k as f32 * 6.0),
            (114.0, 66.0 + k as f32 * 6.0),
            1.0,
            0x745840,
        );
    }
    // himself
    a.poly(
        &[
            (66.0, 90.0),
            (70.0, 48.0),
            (78.0, 40.0),
            (98.0, 40.0),
            (106.0, 48.0),
            (110.0, 90.0),
        ],
        0x5c2c30,
    );
    a.poly(
        &[(66.0, 90.0), (68.0, 52.0), (76.0, 42.0), (80.0, 90.0)],
        0x887460,
    );
    a.poly(
        &[(110.0, 90.0), (108.0, 52.0), (100.0, 42.0), (96.0, 90.0)],
        0x6c5c4c,
    );
    a.oval(88.0, 30.0, 9.0, 11.0, 0x90a8a8);
    a.poly(
        &[
            (78.0, 32.0),
            (80.0, 58.0),
            (88.0, 68.0),
            (96.0, 58.0),
            (98.0, 32.0),
            (92.0, 38.0),
            (84.0, 38.0),
        ],
        0xd0d0c4,
    );
    for k in 0..6 {
        let x = 81.0 + k as f32 * 2.8;
        a.line((x, 40.0), (86.0 + k as f32 * 0.8, 62.0), 1.0, 0x9ca4a0);
    }
    a.oval(88.0, 38.6, 3.4, 2.4, 0x2c1c1c);
    a.poly(
        &[
            (77.0, 27.0),
            (79.0, 17.0),
            (88.0, 11.0),
            (97.0, 17.0),
            (99.0, 27.0),
        ],
        0xd8a438,
    );
    a.rect(76.0, 24.0, 24.0, 4.0, 0xf0cc60);
    a.rect(87.0, 24.0, 2.6, 9.0, 0xd8a438);
    for x in [83.0f32, 92.6] {
        a.oval(x, 30.0, 1.6, 1.4, 0x80e8ff);
    }
    // one finger up: he is about to say it
    a.line((106.0, 50.0), (118.0, 42.0), 5.0, 0x5c2c30);
    a.line((118.0, 42.0), (119.0, 30.0), 3.4, 0x90a8a8);
    a.line((119.0, 30.0), (119.0, 22.0), 1.8, 0x90a8a8);
    // the light; and what is under it
    a.glow(52.0, 76.0, 36.0, 0x60d0f0, 1.6);
    a.oval(52.0, 74.0, 3.6, 5.6, 0xa8f0ff);
    a.oval(52.0, 76.0, 1.8, 2.8, 0xffffff);
    for k in 0..26 {
        let (x, y) = (38.0 + hash(k, 1, 2) * 30.0, 92.0 + hash(k, 2, 2) * 8.0);
        a.oval(
            x,
            y,
            2.4,
            1.2,
            [0xd8a438, 0xf0cc60, 0x9c7424][k as usize % 3],
        );
    }
    // the horse, and the dog; who have heard it too
    a.oval(148.0, 98.0, 17.0, 6.0, 0x4c4038);
    a.oval(130.0, 98.0, 6.0, 3.4, 0x584a40);
    a.dog(24.0, 102.0, 15.0, 1.0, 0x3c3a3c);
    a
}
pub(super) fn tiller() -> Art {
    let mut a = Art::new(0x141c34, 0x3c5068);
    a.stars(24, 30.0, 14);
    a.skarvik(48.0, 1.0);
    a.glow(40.0, 20.0, 26.0, 0xffb050, 1.2);
    a.oval(40.0, 20.0, 2.4, 2.4, 0xffe8a0);
    a.glow(40.0, 8.0, 20.0, 0x60d0f0, 1.0);
    a.oval(40.0, 8.0, 1.8, 1.8, 0xc8f8ff);
    a.swell(50.0, 0x34506c, 0x142030, 21, Some((40.0, 0xb08c5c)));
    a.fog(40.0, 62.0, 0x90a4b4, 0.6, 8);
    a.sparrow(76.0, 82.0, 58.0, 0.2);
    a.puffin(118.0, 64.0, 34.0, -1.0, true);
    // ARRR
    for (k, l) in [(0.0f32, 7.0f32), (1.0, 10.0), (2.0, 6.0)] {
        a.line(
            (102.0 - l * 0.2, 34.0 + k * 5.0),
            (102.0 - l, 32.0 + k * 6.0),
            1.4,
            0xfff0c0,
        );
    }
    a.fog(92.0, 104.0, 0x8c9cac, 0.7, 5);
    a
}

/// `lights:<k><n>`: how the low light stands to the high one, from 0, far to
/// the left, by 3, beneath it, to 6 (9: it is out); and how near one is, 1-5.
pub(super) fn lights_of(s: &str) -> Option<(Option<f32>, f32)> {
    let [k, n] = s.as_bytes() else { return None };
    let k = match k {
        b'0'..=b'6' => Some((k - b'0') as f32 - 3.0),
        b'9' => None,
        _ => return None,
    };
    (b'1'..=b'5').contains(n).then(|| (k, (n - b'0') as f32))
}
pub(super) fn lights((k, n): (Option<f32>, f32)) -> Art {
    let mut a = Art::new(0x0c1020, 0x283448);
    let near = 0.7 + n * 0.16;
    let mid = 88.0;
    a.hills(44.0, 5.0 * near, 26.0, 9, 0x1c2434, 0x141c28);
    a.skarvik(46.0, near * 0.8);
    a.swell(47.0, 0x24384c, 0x0c1420, 17 + n as u32, None);
    // the high one, that does not flicker
    let hy = 24.0 - n * 1.6;
    a.glow(mid, hy, 26.0, 0x58c8f0, 1.3);
    a.oval(mid, hy, 2.8, 3.6, 0xb0f0ff);
    a.oval(mid, hy, 1.2, 2.0, 0xffffff);
    a.line((mid, hy + 5.0), (mid, 40.0), 1.0, 0x3c5060);
    // and the low one
    if let Some(k) = k {
        let (x, y) = (mid + k * 13.0, 38.0 - n * 0.6);
        a.glow(x, y, 32.0, 0xffa840, 1.8);
        a.rect(x - 4.0, y + 1.0, 8.0, 4.0, 0x30343c);
        for j in 0..3 {
            a.oval(
                x - 2.4 + j as f32 * 2.4,
                y - 1.0,
                2.0,
                3.6,
                [0xffa030, 0xffe890][j % 2],
            );
        }
        for j in 0..16 {
            let q = 49.0 + j as f32 * 2.0;
            let w = 2.0 + hash(j, 1, 3) * (2.0 + j as f32 * 0.4);
            a.line((x - w, q), (x + w, q), 1.0, 0xb87c38);
        }
    }
    for j in 0..12 {
        let q = 49.0 + j as f32 * 2.6;
        let w = 1.0 + hash(j, 4, 3) * 4.0;
        a.line((mid - w, q), (mid + w, q), 1.0, 0x487c98);
    }
    // the rocks, that come on
    for (j, (x, s)) in [
        (22.0f32, 1.0f32),
        (150.0, 1.1),
        (50.0, 0.6),
        (128.0, 0.55),
        (4.0, 1.2),
        (172.0, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let far = (x - mid) * (0.8 + n * 0.1);
        let (x, y) = (mid + far, 56.0 + s * 12.0 + n * 1.6);
        let r = s * (6.0 + n * 2.2);
        a.poly(
            &[
                (x - r * 1.3, y),
                (x - r * 0.6, y - r),
                (x + r * 0.1, y - r * 1.5),
                (x + r * 0.7, y - r * 0.8),
                (x + r * 1.4, y),
            ],
            0x10161e,
        );
        a.line(
            (x - r * 0.5, y - r),
            (x + r * 0.1, y - r * 1.4),
            1.0,
            0x48586c,
        );
        for w in 0..9 {
            let u = (w as f32 / 8.0 - 0.5) * r * 3.0;
            a.oval(
                x + u,
                y + 1.0 + hash(w, j as i32, 5) * 2.0,
                2.0,
                1.0,
                0xa8bcc8,
            );
        }
    }
    // the bow, and one's own two hands
    a.poly(
        &[
            (20.0, 104.0),
            (66.0, 90.0),
            (84.0, 72.0),
            (88.0, 58.0),
            (92.0, 72.0),
            (110.0, 90.0),
            (156.0, 104.0),
        ],
        0x3c2e28,
    );
    a.poly(
        &[
            (34.0, 104.0),
            (70.0, 93.0),
            (88.0, 78.0),
            (106.0, 93.0),
            (142.0, 104.0),
        ],
        0x1c1614,
    );
    a.line((66.0, 90.0), (86.0, 70.0), 1.4, 0x3c70a0);
    a.line((110.0, 90.0), (90.0, 70.0), 1.4, 0x3c70a0);
    a.line((88.0, 58.0), (88.0, 76.0), 2.0, 0x6c5444);
    // (somebody's back, in front of one; very stiff)
    a.oval(88.0, 103.0, 14.6, 13.6, 0x6c86a0);
    a.oval(88.0, 90.0, 9.4, 8.8, 0x6c86a0);
    a.oval(88.0, 103.6, 13.2, 12.6, 0x182030);
    a.oval(88.0, 90.6, 8.2, 7.8, 0x182030);
    a.oval(80.6, 90.0, 1.8, 3.6, 0xd8d8d4);
    a.oval(95.4, 90.0, 1.8, 3.6, 0xd8d8d4);
    a.fog(48.0, 70.0, 0x7c90a4, 0.32, 5 + n as u32);
    a
}

pub(super) fn shore() -> Art {
    let mut a = Art::new(0x182040, 0x5c5878);
    a.stars(36, 40.0, 4);
    for (k, c) in [(0, 0x48c890), (1, 0x58a8c8), (2, 0x9878c8)] {
        for x in 0..W as i32 {
            let y = 12.0 + k as f32 * 6.0 + wave(x as f32 / 24.0, 60 + k) * 16.0;
            a.glow(x as f32, y, 4.0, c, 0.16);
        }
    }
    a.hills(58.0, 6.0, 40.0, 5, 0x3c4458, 0x2c3444);
    // every door, all up the street
    for k in 0..4 {
        let (x, s) = (76.0 + k as f32 * 25.0, 17.0 - k as f32 * 1.6);
        let y = 72.0 - k as f32 * 4.0;
        a.rect(x, y - s, s * 1.3, s, 0x9c3428);
        a.poly(
            &[
                (x - 2.0, y - s),
                (x + s * 0.65, y - s * 1.7),
                (x + s * 1.3 + 2.0, y - s),
            ],
            0xc8ccd8,
        );
        a.rect(x + s * 0.42, y - s * 0.72, s * 0.42, s * 0.72, 0xffd888);
        a.glow(x + s * 0.6, y - s * 0.3, 20.0, 0xffb050, 0.8);
    }
    a.hills(72.0, 3.0, 50.0, 8, 0xa8acbc, 0x6c7488);
    a.swell(94.0, 0x34506c, 0x1c3044, 31, None);
    // the Sparrow, up on the stones
    a.sparrow_empty(34.0, 88.0, 30.0);
    // the two of them; one can see the houses through the smaller
    for (x, h, coat, hair) in [
        (70.0f32, 30.0f32, 0x84584c, 0x8c6c44),
        (88.0, 26.0, 0x688498, 0xc8b480),
    ] {
        a.one(x, 92.0, h, 0.03, coat, PALE, hair, 1.0);
        a.glow(x, 78.0, 14.0, 0x98c8d8, 0.4);
    }
    a.thurid(124.0, 95.0, 40.0, -1.0);
    a.puffin(127.0, 66.0, 15.0, -1.0, true);
    a.glow(108.0, 74.0, 16.0, 0xff9840, 0.45);
    a.lamp(108.0, 74.0, 6.0);
    a.line((121.0, 72.0), (109.0, 70.0), 2.6, 0x3c4c6c);
    a
}
impl Art {
    fn sparrow_empty(&mut self, x: f32, y: f32, s: f32) {
        let at = |u: f32, v: f32| (x + u * s, y - v * s);
        self.poly(
            &[
                at(-1.0, 0.5),
                at(-0.7, 0.2),
                at(0.6, 0.12),
                at(0.95, 0.4),
                at(0.7, -0.1),
                at(-0.6, -0.12),
            ],
            0x5c483c,
        );
        self.line(at(-0.7, 0.2), at(0.6, 0.12), 1.0, 0x3c70a0);
        self.line(at(-0.74, 0.08), at(0.66, 0.02), 1.0, 0x8c7058);
        self.line(at(-0.4, 0.3), at(0.7, 0.24), 1.4, 0xb89c6c);
    }
}
pub(super) fn oars() -> Art {
    let mut a = Art::new(0x101838, 0x344c70);
    a.stars(60, 50.0, 24);
    for (k, c) in [(0, 0x40e0a0), (1, 0x50b0e0), (2, 0xa880e0)] {
        for x in 0..W as i32 {
            let y = 8.0 + k as f32 * 7.0 + wave(x as f32 / 20.0, 70 + k) * 22.0;
            a.glow(x as f32, y, 5.0, c, 0.2);
        }
    }
    a.swell(74.0, 0x34607c, 0x14283c, 41, Some((92.0, 0x5cb090)));
    let at = |u: f32, v: f32| (90.0 + u * 66.0, 78.0 - v * 66.0);
    // the sail
    a.line(at(0.0, 0.0), at(0.0, 1.1), 3.0, 0x4c3828);
    for k in 0..8 {
        let u = -0.5 + k as f32 * 0.125;
        let c = [0xb03428, 0xe8e0cc][k % 2];
        a.poly(
            &[
                at(u, 1.04),
                at(u + 0.13, 1.04),
                at(u * 1.12 + 0.16 - 0.1, 0.34),
                at(u * 1.12 - 0.1, 0.34 - 0.04 * (k as f32).sin().abs()),
            ],
            c,
        );
    }
    a.line(at(-0.56, 1.05), at(0.56, 1.05), 2.4, 0x5c4430);
    // everybody, sitting up
    for k in 0..9 {
        let p = at(-0.62 + k as f32 * 0.155, 0.24);
        a.oval(p.0, p.1, 3.0, 3.6, 0x90a8a8);
        a.poly(
            &[
                (p.0 - 3.4, p.1 - 1.0),
                (p.0, p.1 - 6.4),
                (p.0 + 3.4, p.1 - 1.0),
            ],
            0x6c7478,
        );
    }
    a.poly(
        &[
            at(-1.06, 0.5),
            at(-0.84, 0.2),
            at(-0.4, 0.12),
            at(0.4, 0.12),
            at(0.84, 0.2),
            at(1.04, 0.52),
            at(0.88, 0.0),
            at(0.5, -0.12),
            at(-0.5, -0.12),
            at(-0.9, 0.0),
        ],
        0x4c3626,
    );
    a.line(at(-0.84, 0.1), at(0.84, 0.1), 1.0, 0x846448);
    a.line(at(-0.8, 0.0), at(0.8, 0.0), 1.0, 0x6c5038);
    for k in 0..10 {
        let p = at(-0.68 + k as f32 * 0.15, 0.14);
        a.oval(p.0, p.1, 4.2, 4.2, INK);
        a.oval(p.0, p.1, 3.4, 3.4, [0xb83828, 0xe0b040, 0x3c6c94][k % 3]);
        a.oval(p.0, p.1, 1.1, 1.1, 0xf0e8d0);
        // the oars: two of them together
        let up = if (4..6).contains(&k) {
            0.0
        } else {
            (hash(k as i32, 1, 7) - 0.5) * 12.0
        };
        a.line(
            (p.0, p.1 + 3.0),
            (p.0 - 9.0 + up, p.1 + 20.0 - up.abs() * 0.7),
            1.2,
            0xc8ac7c,
        );
    }
    // the dragon; with teeth; and the jarl behind it, with his mouth open
    a.line(at(-1.0, 0.44), at(-1.08, 0.72), 4.0, 0xc89838);
    a.line(at(-1.08, 0.72), at(-1.0, 0.86), 4.0, 0xc89838);
    a.poly(
        &[at(-0.96, 0.94), at(-1.22, 0.86), at(-1.0, 0.76)],
        0xc89838,
    );
    a.dot(at(-1.05, 0.87).0, at(-1.05, 0.87).1, 0x80e8ff);
    let j = at(-0.8, 0.2);
    a.poly(
        &[
            (j.0 - 5.0, j.1 + 4.0),
            (j.0 - 4.0, j.1 - 16.0),
            (j.0 + 5.0, j.1 - 16.0),
            (j.0 + 7.0, j.1 + 4.0),
        ],
        0x5c2c30,
    );
    a.oval(j.0, j.1 - 20.0, 4.0, 4.6, 0x90a8a8);
    a.poly(
        &[
            (j.0 - 4.0, j.1 - 19.0),
            (j.0 + 4.0, j.1 - 19.0),
            (j.0 + 1.0, j.1 - 8.0),
        ],
        0xd0d0c4,
    );
    a.poly(
        &[
            (j.0 - 5.0, j.1 - 22.0),
            (j.0, j.1 - 29.0),
            (j.0 + 5.0, j.1 - 22.0),
        ],
        0xf0cc60,
    );
    a.line(
        (j.0 - 2.0, j.1 - 13.0),
        (j.0 - 13.0, j.1 - 19.0),
        2.6,
        0x5c2c30,
    );
    // the steering-oar, and who has it
    a.line(at(0.86, 0.44), at(0.98, -0.16), 2.6, 0x846448);
    let h = at(0.9, 0.42);
    a.puffin(h.0, h.1, 22.0, -1.0, true);
    a.glow(h.0 - 2.0, h.1 - 12.0, 16.0, 0x80d8f0, 0.4);
    a
}
pub(super) fn ahead() -> Art {
    let mut a = Art::new(0x3c4c60, 0x7c8c9c);
    a.glow(24.0, 30.0, 26.0, 0xe09040, 0.45);
    a.glow(24.0, 16.0, 18.0, 0x4090c0, 0.45);
    a.oval(24.0, 30.0, 2.0, 2.0, 0xffe8b0);
    a.oval(24.0, 16.0, 1.6, 1.6, 0xd8f8ff);
    a.swell(54.0, 0x4c6478, 0x24384c, 51, None);
    // the rocks on either hand
    for (x, r) in [(64.0f32, 15.0f32), (6.0, 12.0)] {
        a.poly(
            &[
                (x - r, 62.0),
                (x - r * 0.4, 62.0 - r * 1.2),
                (x + r * 0.3, 62.0 - r * 1.5),
                (x + r, 62.0),
            ],
            0x2c3844,
        );
    }
    a.fog(28.0, 66.0, 0xa8b4c0, 1.0, 13);
    // a stranger, with salt; and a captain, holding on
    let at = |u: f32, v: f32| (142.0 + u * 40.0, 70.0 - v * 40.0);
    a.line(at(0.1, 0.3), at(0.1, 1.5), 3.0, 0x4c3c30);
    a.poly(&[at(0.06, 1.44), at(-0.6, 0.56), at(0.06, 0.46)], 0xd8c8a0);
    a.poly(&[at(0.16, 1.36), at(0.16, 0.5), at(0.7, 0.56)], 0xc0ac84);
    a.poly(
        &[
            at(-0.92, 0.52),
            at(-0.6, -0.14),
            at(0.8, -0.14),
            at(1.0, 0.6),
            at(0.6, 0.36),
            at(-0.5, 0.34),
        ],
        0x6c4830,
    );
    a.line(at(-0.86, 0.38), at(0.94, 0.42), 1.4, 0xb08850);
    a.line(at(-0.72, 0.1), at(0.88, 0.14), 1.0, 0x8c6444);
    let c = at(-0.62, 0.42);
    a.one(
        c.0,
        c.1 + 2.0,
        21.0,
        -0.06,
        0x3c6c5c,
        0x7cac94,
        0xe0d8c0,
        -1.0,
    );
    // and in front of him, going easily
    a.glow(62.0, 80.0, 40.0, 0x78d0f0, 0.3);
    a.sparrow(64.0, 90.0, 38.0, 0.6);
    a.line((28.0, 76.0), (27.0, 58.0), 1.6, 0x5c4838);
    a.glow(27.0, 56.0, 22.0, 0x4098d0, 0.6);
    a.oval(27.0, 56.0, 3.0, 3.6, 0xd0f8ff);
    // (over his shoulder)
    a.puffin(90.0, 78.0, 24.0, 1.0, true);
    a.fog(90.0, 104.0, 0xa0b0bc, 0.8, 5);
    a
}
