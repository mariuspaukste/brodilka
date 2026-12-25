//! What is held up in *The Fourth Was Laughing* (`web/studio/plan.txt`), at
//! the Hall of the Evening Star: a dance with a hole in it, what the water
//! remembers of that, and three ways to mend it.
use super::*;

type V2 = (f32, f32);
/// One who dances: what she wears, and its lit side; her skin, her hair.
#[derive(Clone, Copy)]
struct Who {
    main: u32,
    lit: u32,
    skin: u32,
    hair: u32,
    /// an elf's ears are long
    elf: bool,
}
const PINK: Who = Who {
    main: 0xe07c9c,
    lit: 0xffc8d8,
    skin: 0xf0ccb0,
    hair: 0xe0e4f4,
    elf: true,
};
const GOLD: Who = Who {
    main: 0xd89828,
    lit: 0xffe088,
    skin: 0xa87450,
    hair: 0x241c2c,
    elf: true,
};
const GREEN: Who = Who {
    main: 0x409870,
    lit: 0xb0f0c0,
    skin: 0xf4d4bc,
    hair: 0xc05830,
    elf: true,
};
/// the fourth: a blue frock, an apron
const HERS: Who = Who {
    main: 0x4870a8,
    lit: 0xf0ece0,
    skin: 0xe8b48c,
    hair: 0x7c4c24,
    elf: false,
};
/// and sixty-one years after
const OLD: Who = Who {
    hair: 0xe8e4dc,
    skin: 0xe0b090,
    ..HERS
};
/// nobody: only where she would have been
const NOBODY: Who = Who {
    main: 0x34488c,
    lit: 0x4860a8,
    skin: 0x3c5098,
    hair: 0x34488c,
    elf: false,
};

/// Where her elbows and hands, her knees and feet are, from her hips, in
/// parts of her height; +y is up.
#[derive(Clone, Copy)]
struct How {
    arms: [[V2; 2]; 2],
    legs: [[V2; 2]; 2],
    lean: f32,
}
const STANDS: How = How {
    arms: [[(-0.15, 0.24), (-0.2, 0.1)], [(0.15, 0.24), (0.2, 0.1)]],
    legs: [
        [(-0.04, -0.2), (-0.03, -0.42)],
        [(0.04, -0.2), (0.05, -0.42)],
    ],
    lean: 0.0,
};
/// a hand held out to the right, and one up
const REACHES: How = How {
    arms: [[(-0.14, 0.42), (-0.06, 0.58)], [(0.17, 0.32), (0.32, 0.3)]],
    legs: [
        [(-0.08, -0.2), (-0.12, -0.42)],
        [(0.05, -0.2), (0.04, -0.42)],
    ],
    lean: 0.03,
};
/// the same, to the left
const TAKES: How = How {
    arms: [[(-0.17, 0.32), (-0.32, 0.3)], [(0.14, 0.42), (0.08, 0.58)]],
    legs: [
        [(-0.05, -0.2), (-0.04, -0.42)],
        [(0.09, -0.19), (0.17, -0.38)],
    ],
    lean: -0.03,
};
const CLAPS: How = How {
    arms: [[(-0.15, 0.36), (-0.02, 0.48)], [(0.15, 0.36), (0.02, 0.48)]],
    ..STANDS
};
const TURNS: How = How {
    arms: [[(-0.14, 0.44), (-0.03, 0.6)], [(0.14, 0.44), (0.03, 0.6)]],
    legs: [[(0.0, -0.21), (0.0, -0.43)], [(0.14, -0.13), (0.03, -0.24)]],
    lean: 0.0,
};
/// an arm high, for whoever goes beneath it
const ARCHES: How = How {
    arms: [[(-0.18, 0.44), (-0.3, 0.56)], [(0.15, 0.22), (0.1, 0.08)]],
    ..STANDS
};
const UNDER: How = How {
    arms: [[(-0.17, 0.12), (-0.26, 0.24)], [(0.12, 0.08), (0.24, 0.02)]],
    legs: [
        [(-0.14, -0.1), (-0.12, -0.26)],
        [(0.14, -0.1), (0.24, -0.26)],
    ],
    lean: 0.13,
};
const LEAPS: How = How {
    arms: [[(-0.16, 0.42), (-0.28, 0.54)], [(0.16, 0.42), (0.28, 0.54)]],
    legs: [
        [(-0.17, -0.06), (-0.36, -0.1)],
        [(0.17, -0.06), (0.36, -0.04)],
    ],
    lean: 0.0,
};

impl Art {
    /// Her, `h` high, her hips at (x, y); `up` is -1 for one in the water.
    fn dances(&mut self, (x, y): V2, h: f32, up: f32, how: &How, w: &Who) {
        let at = |p: V2| (x + p.0 * h, y - p.1 * h * up);
        let wide = |k: f32| (h * k).max(1.6);
        let chest = (how.lean, 0.24);
        for l in &how.legs {
            self.line(at((l[0].0 * 0.4, -0.02)), at(l[0]), wide(0.075), w.skin);
            self.line(at(l[0]), at(l[1]), wide(0.055), w.skin);
        }
        // her hair, behind her
        let head = (how.lean * 1.3, 0.42);
        let (hx, hy) = at(head);
        for k in 0..4 {
            let u = k as f32 * 0.035;
            self.line(
                (hx - h * 0.03, hy - h * 0.02 * up),
                at((head.0 - 0.13 - u, head.1 - 0.1 - u * 1.4)),
                wide(0.05),
                w.hair,
            );
        }
        // petals, or an apron over a frock
        for k in 0..7 {
            let u = (k as f32 - 3.0) / 3.0;
            let c = if w.elf {
                [w.main, w.lit][k % 2]
            } else if (2..=4).contains(&k) {
                w.lit
            } else {
                w.main
            };
            let long = if w.elf { 0.16 } else { 0.2 };
            self.poly(
                &[
                    at((u * 0.05 - 0.02, 0.05)),
                    at((u * 0.05 + 0.02, 0.05)),
                    at((u * 0.19 + 0.035, -long + u * u * 0.05)),
                    at((u * 0.19 - 0.035, -long + u * u * 0.05)),
                ],
                c,
            );
        }
        let waist = if w.elf { w.skin } else { w.main };
        self.line(at((0.0, 0.04)), at((chest.0, 0.2)), wide(0.1), waist);
        self.line(
            at((chest.0 - 0.03, 0.235)),
            at((chest.0 + 0.03, 0.235)),
            wide(0.09),
            w.main,
        );
        self.line(at((chest.0, 0.28)), at(head), wide(0.05), w.skin);
        for (a, s) in how.arms.iter().zip([-1.0f32, 1.0]) {
            let o = at((chest.0 + s * 0.06, 0.285));
            self.line(o, at(a[0]), wide(0.05), w.skin);
            self.line(at(a[0]), at(a[1]), wide(0.042), w.skin);
        }
        let r = h * 0.068;
        self.oval(hx - r * 0.3, hy - r * 0.35 * up, r * 1.15, r * 1.15, w.hair);
        self.oval(hx + r * 0.2, hy, r * 0.85, r, w.skin);
        if w.elf {
            self.line(
                (hx - r * 0.6, hy),
                (hx - r * 2.0, hy - r * 1.1 * up),
                1.4,
                w.skin,
            );
        }
    }
    /// The lake by night, its far bank at `y`.
    fn lake(&mut self, y: f32) {
        self.stars(60, y - 14.0, 77);
        self.hills(y - 3.0, 14.0, 21.0, 31, 0x1c4444, 0x10282c);
        let (a, b) = (rgb(0x2c5c94), rgb(0x101c44));
        for py in y as i32..H as i32 {
            for x in 0..W as i32 {
                let t = (py as f32 - y) / (H as f32 - y);
                let k = ((py as f32 * 1.3 + (x as f32 * 0.09).sin() * 2.0).sin() > 0.93) as i32;
                if let Some(p) = self.at(x, py) {
                    *p = mix(mix(a, b, t), rgb(0x9cc8e8), k as f32 * 0.55);
                }
            }
        }
    }
    /// The Hall within: the willow and the moon, the floor from `y` down.
    fn hall(&mut self, y: f32) {
        self.moon(88.0, y * 0.44, 15.0, true, 0);
        for k in 0..60 {
            let x = k as f32 * 3.0;
            let near = ((x - 88.0) / 40.0).abs().min(1.0);
            let long = y * (0.18 + 0.7 * near) - hash(k, 3, 5) * 12.0;
            let c = [0x90b0dc, 0xc8dcf4, 0x6c88bc][k as usize % 3];
            for q in 0..(long / 3.0) as i32 {
                let v = q as f32 * 3.0;
                self.dot(x + (v * 0.13 + x).sin() * 1.4, v, c);
                self.dot(x + (v * 0.13 + x).sin() * 1.4, v + 1.0, c);
            }
        }
        self.rect(0.0, y, W as f32, H as f32 - y, 0x9cacd4);
        self.rect(0.0, y, W as f32, 1.4, 0xe8f0fc);
        for k in 0..9 {
            let x = k as f32 * 22.0;
            self.line((x, y), (88.0 + (x - 88.0) * 1.7, H as f32), 1.0, 0x7888b8);
        }
        for k in 1..4 {
            let v = y + (H as f32 - y) * (k as f32 / 4.0).powf(1.4);
            self.line((0.0, v), (W as f32, v), 1.0, 0x7888b8);
        }
    }
    /// A round old barrel, its head at (x, y).
    fn barrel(&mut self, x: f32, y: f32, r: f32, h: f32) {
        self.poly(
            &[
                (x - r, y),
                (x - r * 1.16, y + h * 0.5),
                (x - r, y + h),
                (x + r, y + h),
                (x + r * 1.16, y + h * 0.5),
                (x + r, y),
            ],
            0x7c4c28,
        );
        self.poly(
            &[
                (x + r * 0.3, y),
                (x + r * 0.35, y + h),
                (x + r, y + h),
                (x + r * 1.16, y + h * 0.5),
                (x + r, y),
            ],
            0x583418,
        );
        for v in [0.18f32, 0.78] {
            self.line(
                (x - r * 1.08, y + h * v),
                (x + r * 1.08, y + h * v),
                1.6,
                0x98a0ac,
            );
        }
        self.oval(x, y, r, r * 0.3, 0xa87040);
    }
}

/// `steps:` and four letters: what the fourth does in each of four beats, a
/// hand (`h`), a turn (`t`), under (`u`), a leap (`l`), or `-` for nobody
/// knows.
pub(super) fn steps_of(s: &str) -> bool {
    s.len() == 4 && s.bytes().all(|c| b"-htul".contains(&c))
}
pub(super) fn steps(s: &[u8]) -> Art {
    let mut a = Art::new(0x182450, 0x24346c);
    for (n, c) in s.iter().enumerate() {
        let x = 4.0 + n as f32 * 42.6;
        a.rect(x, 5.0, 40.0, 94.0, 0xa8b8dc);
        a.rect(x + 1.0, 6.0, 38.0, 92.0, 0x141e48);
        a.pricks(x + 2.0, 8.0, 36.0, 30.0, n as u32);
        a.rect(x + 1.0, 80.0, 38.0, 18.0, 0x5c70a8);
        a.rect(x + 1.0, 80.0, 38.0, 1.0, 0xc8d8f4);
        // which beat it is: as many drops of glass
        for k in 0..=n {
            let u = x + 20.0 + (k as f32 - n as f32 / 2.0) * 6.0;
            a.oval(u, 91.0, 1.8, 1.8, 0xd8ecff);
        }
        // what one of the three does, in that beat; and the other
        let (who, how) = [
            (PINK, REACHES),
            (GREEN, CLAPS),
            (GOLD, ARCHES),
            (PINK, STANDS),
        ][n];
        let mirrored = n == 2;
        let left = if mirrored { x + 29.0 } else { x + 11.0 };
        a.dances((left, 60.0), 44.0, 1.0, &how, &who);
        let u = if mirrored { x + 13.0 } else { x + 28.0 };
        match c {
            b'h' => a.dances((u + 1.0, 60.0), 40.0, 1.0, &TAKES, &HERS),
            b't' => a.dances((u, 60.0), 40.0, 1.0, &TURNS, &HERS),
            b'u' => a.dances((u + 2.0, 69.0), 38.0, 1.0, &UNDER, &HERS),
            b'l' => a.dances((u - 3.0, 44.0), 38.0, 1.0, &LEAPS, &HERS),
            _ => {
                a.dances((u, 60.0), 40.0, 1.0, &STANDS, &NOBODY);
            }
        }
    }
    a
}
impl Art {
    fn pricks(&mut self, x: f32, y: f32, w: f32, h: f32, seed: u32) {
        for k in 0..9 {
            let (u, v) = (hash(k, 1, seed + 70), hash(k, 2, seed + 70));
            self.dot(x + u * w, y + v * h, [0x8898c8, 0xd8e4f8][k as usize % 2]);
        }
    }
}

/// Four cups set out, and one of them gone cold.
pub(super) fn cups() -> Art {
    let mut a = Art::new(0x1c2858, 0x2c3c78);
    a.stars(30, 40.0, 5);
    for x in [16.0f32, 160.0] {
        a.line((x, 0.0), (x + 4.0, 70.0), 7.0, 0xc8d4ec);
        a.line((x + 2.0, 0.0), (x + 6.0, 70.0), 2.0, 0xf0f4fc);
    }
    a.glow(88.0, 30.0, 60.0, 0x90b8f0, 0.7);
    a.rect(0.0, 68.0, 176.0, 36.0, 0x8c6440);
    a.rect(0.0, 68.0, 176.0, 1.6, 0xd8a870);
    for k in 0..6 {
        a.line(
            (0.0, 74.0 + k as f32 * 6.0),
            (176.0, 73.0 + k as f32 * 6.0),
            1.0,
            0x74502f,
        );
    }
    // the pot, like a bud
    a.oval(34.0, 60.0, 15.0, 13.0, 0xb8c8e8);
    a.oval(30.0, 56.0, 8.0, 7.0, 0xe8f0fc);
    a.line((47.0, 60.0), (58.0, 48.0), 4.0, 0xb8c8e8);
    a.oval(34.0, 46.0, 3.0, 4.0, 0xe8b848);
    for k in 0..4 {
        let x = 76.0 + k as f32 * 26.0;
        let cold = k == 3;
        let c = if cold { 0x8c9cc4 } else { 0xd8e4f8 };
        a.poly(
            &[
                (x - 9.0, 64.0),
                (x + 9.0, 64.0),
                (x + 5.0, 80.0),
                (x - 5.0, 80.0),
            ],
            c,
        );
        a.poly(
            &[
                (x + 3.0, 64.0),
                (x + 9.0, 64.0),
                (x + 5.0, 80.0),
                (x + 2.0, 80.0),
            ],
            if cold { 0x64749c } else { 0xa8b8dc },
        );
        a.oval(x, 64.0, 9.0, 3.0, if cold { 0x4c3c50 } else { 0xf0b8c8 });
        a.oval(x, 81.0, 8.0, 2.0, 0x64482c);
        if cold {
            // (somebody has put a saucer over it, for the moths)
            a.oval(x, 62.0, 11.0, 2.6, 0xc0cce8);
            a.oval(x, 61.0, 8.0, 1.6, 0xe8f0fc);
            a.oval(x + 12.0, 84.0, 3.0, 2.0, 0xf0b8c8);
        } else {
            for q in 0..9 {
                let v = q as f32;
                a.dot(
                    x + (v * 0.8 + k as f32).sin() * 2.4,
                    58.0 - v * 3.0,
                    0xd8e4f8,
                );
            }
        }
    }
    a
}

/// Whoever it is, in the water: round ears, a gap in her teeth.
pub(super) fn fourth() -> Art {
    let mut a = Art::new(0x101c44, 0x24508c);
    a.stars(40, 104.0, 9);
    let (x, y) = (88.0, 52.0);
    a.glow(x, y, 80.0, 0x80b8f0, 0.7);
    let hair = 0x7c4c24;
    for k in 0..9 {
        let u = (k as f32 - 4.0) * 6.6;
        a.line(
            (x + u * 0.7, y - 18.0),
            (x + u * 1.5, y + 42.0),
            8.0,
            [hair, 0x9c6434][k % 2],
        );
    }
    a.poly(
        &[
            (x - 12.0, y + 22.0),
            (x + 12.0, y + 22.0),
            (x + 34.0, y + 52.0),
            (x - 34.0, y + 52.0),
        ],
        0xd8a078,
    );
    a.poly(
        &[
            (x - 30.0, y + 42.0),
            (x + 30.0, y + 42.0),
            (x + 38.0, y + 52.0),
            (x - 38.0, y + 52.0),
        ],
        0x4870a8,
    );
    for s in [-1.0f32, 1.0] {
        // (and there it is)
        a.oval(x + s * 24.0, y + 2.0, 5.6, 7.4, 0xe0a880);
        a.oval(x + s * 24.0, y + 2.6, 2.6, 4.2, 0xb87858);
    }
    a.oval(x, y, 23.0, 27.0, 0xe8b48c);
    a.oval(x + 4.0, y - 2.0, 17.0, 22.0, 0xf4c8a0);
    a.oval(x, y - 24.0, 24.0, 10.0, hair);
    a.poly(
        &[
            (x - 24.0, y - 24.0),
            (x + 4.0, y - 25.0),
            (x - 22.0, y - 2.0),
        ],
        hair,
    );
    a.poly(
        &[
            (x + 24.0, y - 24.0),
            (x + 2.0, y - 25.0),
            (x + 22.0, y - 6.0),
        ],
        0x9c6434,
    );
    for s in [-1.0f32, 1.0] {
        let e = x + s * 9.0;
        // eyes screwed up with it
        a.line((e - 5.0, y - 2.0), (e, y - 6.0), 2.0, 0x38202c);
        a.line((e, y - 6.0), (e + 5.0, y - 2.0), 2.0, 0x38202c);
        a.line((e - 4.0, y - 12.0), (e + 4.0, y - 12.6), 1.6, 0x7c4c24);
        a.oval(x + s * 14.0, y + 6.0, 4.6, 3.0, 0xf09c84);
    }
    for (u, v) in [
        (-6.0f32, 3.0f32),
        (-2.0, 5.0),
        (3.0, 4.0),
        (7.0, 2.6),
        (0.0, 1.0),
    ] {
        a.dot(x + u, y + v, 0xb87850);
    }
    a.line((x, y - 1.0), (x + 2.0, y + 5.0), 1.0, 0xc88c68);
    a.poly(
        &[
            (x - 13.0, y + 10.0),
            (x + 14.0, y + 9.0),
            (x + 7.0, y + 21.0),
            (x - 5.0, y + 21.0),
        ],
        0x702834,
    );
    a.rect(x - 10.0, y + 10.0, 21.0, 4.0, 0xfcf4e4);
    a.rect(x - 1.0, y + 10.0, 3.0, 4.0, 0x702834);
    // what is on her apron: an oak with a hole in it, and a brook
    a.poly(
        &[
            (x - 13.0, y + 42.0),
            (x + 13.0, y + 42.0),
            (x + 15.0, y + 52.0),
            (x - 15.0, y + 52.0),
        ],
        0xf4f0e4,
    );
    a.oval(x, y + 45.0, 5.0, 2.6, 0x409048);
    a.line((x, y + 46.0), (x, y + 51.0), 2.0, 0x7c4c24);
    a.line((x - 9.0, y + 50.4), (x + 9.0, y + 50.4), 1.0, 0x4890d0);
    // rings, going out over all of it
    for (r, k) in [(38.0f32, 0u32), (54.0, 1), (72.0, 2), (92.0, 3)] {
        for q in 0..260 {
            let t = q as f32 / 260.0 * TAU;
            if hash(q / 9, k as i32, 4) > 0.42 {
                a.dot(x + t.cos() * r, y + 26.0 + t.sin() * r * 0.4, 0xa8d4f4);
            }
        }
    }
    a
}

/// How it was: three who stood upon the water, and one upon a barrel.
pub(super) fn barrel() -> Art {
    let mut a = Art::new(0x101840, 0x4c78a8);
    a.moon(150.0, 16.0, 8.0, true, 0);
    a.lake(48.0);
    for (x, how, w) in [
        (24.0f32, REACHES, PINK),
        (54.0, TURNS, GOLD),
        (84.0, CLAPS, GREEN),
    ] {
        a.dances((x, 46.0), 44.0, 1.0, &how, &w);
        a.dances(
            (x, 84.0),
            34.0,
            -1.0,
            &how,
            &Who {
                main: 0x3c5c94,
                lit: 0x5c84b4,
                skin: 0x50709c,
                hair: 0x30508c,
                elf: true,
            },
        );
        a.oval(x, 65.6, 7.0, 1.4, 0xb8dcf4);
    }
    // she; and what is under her, going down
    let wobbles = How {
        arms: LEAPS.arms,
        ..STANDS
    };
    a.dances((115.0, 56.0), 46.0, 1.0, &wobbles, &HERS);
    a.barrel(115.0, 74.0, 10.0, 18.0);
    let deep = rgb(0x1c3c74);
    for y in 79..104 {
        for x in 98..133 {
            if let Some(p) = a.at(x, y) {
                *p = mix(*p, deep, 0.35 + (y - 79) as f32 * 0.03);
            }
        }
    }
    for r in [14.0f32, 20.0, 27.0] {
        for q in 0..90 {
            let t = q as f32 / 90.0 * TAU;
            a.dot(115.0 + t.cos() * r, 79.0 + t.sin() * r * 0.26, 0xc8e4f8);
        }
    }
    for (u, v) in [
        (100.0f32, 68.0f32),
        (96.0, 73.0),
        (131.0, 67.0),
        (135.0, 72.0),
    ] {
        a.oval(u, v, 1.4, 1.8, 0xd8f0fc);
    }
    // a very steady boat; and his sleeve is in the water
    a.poly(
        &[(134.0, 78.0), (174.0, 78.0), (168.0, 90.0), (142.0, 90.0)],
        0xc8d0e4,
    );
    a.line((133.0, 78.0), (175.0, 78.0), 2.0, 0xf4f8fc);
    a.one(160.0, 80.0, 30.0, 0.0, 0x5c4888, 0x8c78b8, 0xd8c078, -1.0);
    a.line((156.0, 60.0), (143.0, 70.0), 4.0, 0x8c78b8);
    a.line((143.0, 70.0), (139.0, 84.0), 3.4, 0x5c4888);
    a.rect(140.0, 52.0, 12.0, 14.0, 0xf0e8d0);
    a.rect(141.0, 53.0, 10.0, 12.0, 0x24508c);
    for (k, c) in [0xffc8d8, 0xffe088, 0xb0f0c0].into_iter().enumerate() {
        a.rect(142.6 + k as f32 * 2.8, 56.0, 1.6, 5.0, c);
    }
    a
}

/// The end of the beat: all three of them have her by the waist.
pub(super) fn lifted() -> Art {
    let mut a = Art::new(0x18245c, 0x3c4c8c);
    a.hall(76.0);
    a.dances((50.0, 66.0), 50.0, 1.0, &REACHES, &PINK);
    a.dances((126.0, 66.0), 50.0, 1.0, &TAKES, &GREEN);
    a.dances((104.0, 72.0), 50.0, 1.0, &CLAPS, &GOLD);
    a.dances((84.0, 42.0), 50.0, 1.0, &LEAPS, &OLD);
    a.oval(79.0, 14.0, 4.0, 3.6, 0xe8e4dc);
    a.line((66.0, 50.0), (78.0, 44.0), 3.0, PINK.skin);
    a.line((110.0, 50.0), (92.0, 44.0), 3.0, GREEN.skin);
    // one shoe has not come up with her
    a.oval(86.0, 88.0, 4.4, 2.0, 0x583418);
    a.oval(84.6, 86.8, 2.2, 1.6, 0x8c5c34);
    for k in 0..34 {
        let (x, y) = (hash(k, 1, 8) * 176.0, hash(k, 2, 8) * 104.0);
        a.oval(
            x,
            y,
            1.8,
            1.2,
            [0xffd8e4, 0xf0a8c0, 0xffe8a0][k as usize % 3],
        );
    }
    a
}

/// Four upon the stage; and at the back two who are no use at all.
pub(super) fn same_laugh() -> Art {
    let mut a = Art::new(0x18245c, 0x3c4c8c);
    a.hall(52.0);
    for (x, how, w) in [
        (30.0f32, REACHES, PINK),
        (62.0, TAKES, HERS),
        (102.0, TURNS, GOLD),
        (142.0, CLAPS, GREEN),
    ] {
        a.dances((x, 42.0), 40.0, 1.0, &how, &w);
    }
    // the last row, from behind it
    a.rect(0.0, 88.0, 176.0, 16.0, 0x5c3c24);
    a.rect(0.0, 88.0, 176.0, 1.6, 0x9c6c40);
    a.oval(66.0, 84.0, 17.0, 15.0, 0x7c3420);
    a.oval(66.0, 66.0, 10.0, 11.0, 0xb8682c);
    a.oval(70.0, 66.0, 6.0, 7.0, 0xd89c74);
    a.poly(
        &[(62.0, 70.0), (78.0, 69.0), (76.0, 86.0), (64.0, 88.0)],
        0xc87830,
    );
    a.line((67.0, 64.0), (72.0, 64.6), 1.2, 0x38202c);
    a.oval(71.0, 72.0, 2.6, 2.0, 0x582028);
    a.oval(104.0, 86.0, 15.0, 15.0, 0x4870a8);
    a.poly(
        &[(94.0, 76.0), (114.0, 76.0), (110.0, 96.0), (98.0, 96.0)],
        0xf0ece0,
    );
    a.oval(105.0, 62.0, 9.6, 10.4, 0xe8e4dc);
    a.oval(107.0, 54.0, 5.0, 4.0, 0xf8f4ec);
    a.oval(101.0, 63.0, 7.0, 8.6, 0xe0b090);
    a.line((95.6, 60.6), (98.0, 59.0), 1.2, 0x38202c);
    a.line((98.0, 59.0), (100.4, 60.6), 1.2, 0x38202c);
    a.line((102.0, 60.4), (104.4, 59.0), 1.2, 0x38202c);
    a.poly(
        &[(95.6, 65.0), (105.0, 64.6), (102.0, 70.0), (97.6, 70.0)],
        0x702834,
    );
    a.rect(97.0, 65.0, 6.6, 1.6, 0xfcf4e4);
    a.line((92.0, 82.0), (80.0, 80.0), 4.6, 0x4870a8);
    a.oval(79.0, 80.0, 2.6, 2.4, 0xe0b090);
    a
}

/// By the brook at Hollowbrook, at the same hour.
pub(super) fn brook() -> Art {
    let mut a = Art::new(0x182058, 0xe08c68);
    a.stars(26, 40.0, 12);
    // the star that waits
    a.glow(132.0, 22.0, 30.0, 0xc8e0ff, 1.0);
    a.line((125.0, 22.0), (139.0, 22.0), 1.0, 0xf4f8ff);
    a.line((132.0, 13.0), (132.0, 31.0), 1.0, 0xf4f8ff);
    a.oval(132.0, 22.0, 1.8, 1.8, 0xffffff);
    a.hills(62.0, 16.0, 40.0, 3, 0x3c4c5c, 0x24383c);
    // a cottage with a lamp in it
    a.poly(&[(12.0, 50.0), (28.0, 36.0), (46.0, 50.0)], 0x6c4830);
    a.rect(15.0, 50.0, 28.0, 17.0, 0xb8a080);
    a.rect(24.0, 55.0, 6.0, 6.0, 0xffd880);
    a.glow(27.0, 58.0, 20.0, 0xffb050, 0.9);
    a.hills(76.0, 5.0, 30.0, 6, 0x4c7844, 0x284830);
    a.tree(158.0, 82.0, 46.0, 0x1c3828, 0x2c5434, 0x54804c, 4);
    a.poly(
        &[
            (0.0, 92.0),
            (60.0, 88.0),
            (120.0, 93.0),
            (176.0, 89.0),
            (176.0, 98.0),
            (120.0, 101.0),
            (60.0, 97.0),
            (0.0, 101.0),
        ],
        0x3c6ca4,
    );
    for k in 0..12 {
        let x = 6.0 + k as f32 * 14.6;
        a.line(
            (x, 94.0 + (x * 0.05).sin() * 2.0),
            (x + 6.0, 94.0 + (x * 0.05).sin() * 2.0),
            1.0,
            0xa8d0f0,
        );
    }
    a.dances((92.0, 66.0), 46.0, 1.0, &TURNS, &OLD);
    a.oval(87.0, 42.0, 3.6, 3.4, 0xe8e4dc);
    // the hens; one of whom has it nearly right
    for (x, y, d, c) in [
        (56.0f32, 84.0f32, 1.0f32, 0xb86030),
        (122.0, 83.0, -1.0, 0xe8dcc0),
        (70.0, 88.0, 1.0, 0x54443c),
    ] {
        a.oval(x, y, 5.6, 4.0, c);
        a.poly(
            &[
                (x - d * 4.0, y - 1.0),
                (x - d * 9.0, y - 6.0),
                (x - d * 5.0, y + 2.0),
            ],
            c,
        );
        a.line((x + d * 4.0, y - 2.0), (x + d * 5.6, y - 6.0), 3.0, c);
        a.oval(x + d * 5.8, y - 8.4, 1.6, 1.0, 0xd03830);
        a.dot(x + d * 6.0, y - 6.0, 0x181010);
        a.line(
            (x + d * 7.0, y - 5.6),
            (x + d * 9.0, y - 5.0),
            1.0,
            0xe8b040,
        );
        a.line((x - 1.0, y + 3.0), (x - 1.0, y + 6.0), 1.0, 0xe8b040);
        if x < 60.0 || x > 80.0 {
            a.line((x + 1.6, y + 3.0), (x + 1.6, y + 6.0), 1.0, 0xe8b040);
        } else {
            a.line((x + 1.6, y + 3.0), (x + 4.0, y + 1.0), 1.0, 0xe8b040);
        }
    }
    a
}
