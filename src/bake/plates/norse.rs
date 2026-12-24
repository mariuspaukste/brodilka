//! What is held up in Hrimland's tales (`web/studio/plan.txt`): what lies
//! under the ice, and a dead man's stone.
use super::*;

const NIGHT: u32 = 0x0c1428;
/// the shore of Hrafnvik by night: hills, halls, their lights
fn shore(a: &mut Art, y: f32, k: f32) {
    a.hills(y - 26.0 * k, 16.0 * k, 38.0, 71, 0x2c3854, 0x141c30);
    a.hills(y - 8.0 * k, 7.0 * k, 24.0, 72, 0xa8b8d0, 0x5c6c8c);
    for (x, w, lit) in [
        (12.0f32, 26.0f32, true),
        (44.0, 20.0, false),
        (70.0, 34.0, true),
        (112.0, 22.0, true),
        (140.0, 28.0, false),
    ] {
        let w = w * k;
        let x = x + 2.0;
        a.rect(x, y - 7.0 * k, w, 8.0 * k, 0x3c2818);
        a.poly(
            &[
                (x - 2.0, y - 6.0 * k),
                (x + w * 0.5, y - 17.0 * k),
                (x + w + 2.0, y - 6.0 * k),
            ],
            0xc8d4e8,
        );
        a.line(
            (x + w * 0.5 - 3.0, y - 19.0 * k),
            (x + w * 0.5 + 2.0, y - 14.0 * k),
            1.0,
            0x8c5c30,
        );
        a.line(
            (x + w * 0.5 + 3.0, y - 19.0 * k),
            (x + w * 0.5 - 2.0, y - 14.0 * k),
            1.0,
            0x8c5c30,
        );
        if lit {
            a.rect(x + w * 0.4, y - 5.0 * k, 3.0, 5.0 * k, 0xffc060);
            a.glow(x + w * 0.4 + 1.0, y - 3.0, 14.0, 0xf09030, 0.7);
        }
    }
}
fn lights(a: &mut Art, low: f32) {
    for x in 0..W as i32 {
        let f = x as f32;
        let y = 6.0 + wave(f / 30.0, 81) * low * 0.6;
        let k = 0.3 + 0.7 * wave(f / 11.0, 82);
        for j in 0..(low * 0.7) as i32 {
            let t = 1.0 - j as f32 / (low * 0.7);
            if let Some(p) = a.at(x, (y + low * 0.4) as i32 - j) {
                *p = mix(
                    *p,
                    rgb(if t > 0.55 { 0x48f0a0 } else { 0x7058d8 }),
                    t * t * k * 0.6,
                );
            }
        }
    }
}

/// It is lying there; the ice goes over it as a blanket does over a knee.
pub(super) fn under() -> Art {
    let mut a = Art::new(NIGHT, 0x1c2c4c);
    a.stars(50, 30.0, 73);
    lights(&mut a, 30.0);
    shore(&mut a, 40.0, 0.8);
    // the ice, seen into
    a.rect(0.0, 41.0, 176.0, 63.0, 0x5c88a8);
    for y in 41..H as i32 {
        for x in 0..W as i32 {
            let deep = (y - 41) as f32 / 63.0;
            if let Some(p) = a.at(x, y) {
                *p = mix(
                    rgb(0x88b4cc),
                    rgb(0x1c3850),
                    deep * 0.9 + (hash(x / 3, y, 74) - 0.5) * 0.1,
                );
            }
        }
    }
    // a back, a fold of flank, a hand tucked in; there is no end to it
    let dark = [0x24445c, 0x1c384c, 0x2c5068];
    for j in 0..44 {
        let t = j as f32 / 43.0;
        let (x, y) = (
            -14.0 + t * 206.0,
            82.0 - (t * PI).sin() * 24.0 + (t * 9.0).sin() * 2.0,
        );
        a.oval(x, y + 10.0, 14.0, 17.0, dark[j % 3]);
    }
    for j in 0..26 {
        let t = j as f32 / 25.0;
        a.oval(
            10.0 + t * 150.0,
            66.0 - (t * PI).sin() * 16.0 + (t * 9.0).sin() * 2.0,
            3.0,
            1.6,
            0x4c7c94,
        );
    }
    a.oval(132.0, 88.0, 24.0, 15.0, 0x1c384c);
    a.oval(128.0, 85.0, 20.0, 11.0, 0x2c5068);
    // (its eye is shut; there is a line, and lashes, as anybody's)
    for j in 0..16 {
        let t = j as f32 / 15.0;
        a.oval(
            119.0 + t * 20.0,
            86.0 + (t * PI).sin() * 3.4,
            1.0,
            1.0,
            0x0c1c2c,
        );
    }
    for j in 0..4 {
        a.line(
            (122.0 + j as f32 * 4.6, 88.5),
            (121.0 + j as f32 * 5.0, 92.0),
            1.0,
            0x0c1c2c,
        );
    }
    for j in 0..4 {
        a.oval(
            52.0 + j as f32 * 7.0,
            94.0 - (j % 2) as f32,
            4.6,
            6.0,
            0x2c5068,
        );
    }
    // cracks, and snow blown across
    for k in 0..9 {
        let (x, y) = (hash(k, 1, 75) * 176.0, 44.0 + hash(k, 2, 75) * 50.0);
        a.line(
            (x, y),
            (x + 16.0 - hash(k, 3, 75) * 32.0, y + 7.0),
            1.0,
            0xb8d8e4,
        );
    }
    for k in 0..12 {
        a.oval(
            hash(k, 4, 75) * 176.0,
            42.0 + hash(k, 5, 75) * 10.0,
            13.0,
            1.4,
            0xd8e4f0,
        );
    }
    pier(&mut a, 30.0, 60.0);
    a
}
/// The pier's end, and one upon it with a lantern.
fn pier(a: &mut Art, x: f32, y: f32) {
    a.poly(
        &[
            (0.0, y - 13.0),
            (0.0, y - 8.0),
            (x + 6.0, y + 3.0),
            (x + 8.0, y - 1.0),
        ],
        0x5c4028,
    );
    for j in 0..6 {
        let t = j as f32 / 5.0;
        a.line(
            (t * x, y - 10.0 + t * 11.0),
            (t * x, y - 3.0 + t * 13.0),
            1.6,
            0x34241c,
        );
    }
    a.one(x + 1.0, y, 17.0, 0.0, 0x4c2c24, 0x7c4c34, 0x6c4828, 1.0);
    a.lamp(x + 7.0, y - 7.0, 20.0);
}

/// It looks.
pub(super) fn eye() -> Art {
    let mut a = Art::new(0x14283c, 0x0c1828);
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let d = ((x as f32 - 88.0) / 96.0).hypot((y as f32 - 54.0) / 60.0);
            if let Some(p) = a.at(x, y) {
                *p = mix(rgb(0x3c6880), *p, d + (hash(x, y / 2, 91) - 0.5) * 0.14);
            }
        }
    }
    // folds of lid, above and below
    for (k, c) in [(0, 0x2c4c60u32), (1, 0x385c70), (2, 0x24404f)] {
        let g = k as f32 * 5.0;
        a.oval(88.0, 56.0, 80.0 - g, 41.0 - g, c);
    }
    a.oval(88.0, 57.0, 66.0, 29.0, 0xe8f0ec);
    a.oval(88.0, 59.0, 64.0, 26.0, 0xf8fcf4);
    a.oval(90.0, 57.0, 28.0, 28.0, 0x2c6c60);
    for j in 0..46 {
        let t = j as f32 / 46.0 * TAU;
        let r = 17.0 + hash(j, 1, 92) * 9.0;
        a.line(
            (90.0 + t.cos() * 13.0, 57.0 + t.sin() * 13.0),
            (90.0 + t.cos() * r, 57.0 + t.sin() * r),
            1.0,
            [0x58b088, 0x88d0a0, 0xd8c868][j as usize % 3],
        );
    }
    a.oval(90.0, 57.0, 15.0, 15.0, 0x081018);
    // the lid comes down a little over it: it has been awake for three nights
    a.poly(
        &[
            (20.0, 58.0),
            (34.0, 40.0),
            (62.0, 30.0),
            (92.0, 27.0),
            (124.0, 31.0),
            (148.0, 42.0),
            (158.0, 58.0),
            (150.0, 48.0),
            (124.0, 39.0),
            (90.0, 36.0),
            (56.0, 39.0),
            (32.0, 48.0),
        ],
        0x385c70,
    );
    // in it: a light, a pier, somebody very small
    a.oval(81.0, 48.0, 4.6, 3.6, 0xffffff);
    a.rect(85.0, 62.0, 12.0, 1.4, 0x5c4028);
    a.one(92.0, 62.0, 8.0, 0.0, 0x7c4c34, 0xb07048, 0x6c4828, 1.0);
    a.dot(96.0, 58.0, 0xffd060);
    // and it is wet
    a.oval(38.0, 74.0, 5.0, 7.0, 0xb8e0ec);
    a.oval(37.0, 72.0, 1.6, 2.4, 0xffffff);
    a.oval(34.0, 90.0, 3.6, 5.6, 0x98c8dc);
    for k in 0..30 {
        a.dot(hash(k, 3, 93) * 176.0, hash(k, 4, 93) * 104.0, 0xb8d8e4);
    }
    a
}

/// They stand along the pier in what they have on.
pub(super) fn sings() -> Art {
    let mut a = Art::new(NIGHT, 0x24385c);
    a.stars(60, 40.0, 95);
    lights(&mut a, 40.0);
    shore(&mut a, 56.0, 1.0);
    a.rect(0.0, 57.0, 176.0, 47.0, 0x34587c);
    for k in 0..60 {
        let (x, y) = (hash(k, 1, 96) * 176.0, 59.0 + hash(k, 2, 96) * 44.0);
        a.rect(
            x,
            y,
            9.0,
            1.0,
            [0x5c88a8, 0x244464, 0x88c0b8][k as usize % 3],
        );
    }
    a.poly(
        &[(-2.0, 82.0), (176.0, 74.0), (176.0, 84.0), (-2.0, 95.0)],
        0x5c4028,
    );
    for j in 0..18 {
        let x = j as f32 * 10.4;
        a.line((x, 82.0 - x * 0.045), (x, 94.0 - x * 0.06), 1.0, 0x3c2818);
        a.line((x, 94.0 - x * 0.06), (x, 104.0), 2.0, 0x2c1c14);
    }
    for (j, (x, h, g, l, hair, side)) in [
        (
            18.0f32,
            26.0f32,
            0x5c6c44u32,
            0x7c8c5cu32,
            0xc89048u32,
            1.0f32,
        ),
        (40.0, 30.0, 0x8c6c2c, 0xb89040, 0xa8502c, 1.0),
        (60.0, 17.0, 0x7c2c28, 0xb04438, 0xd8b868, 1.0),
        (80.0, 28.0, 0x4c2c24, 0x7c4c34, 0x6c4828, 1.0),
        (102.0, 28.0, 0x3c4c5c, 0x5c7080, 0xc8c4bc, -1.0),
        (126.0, 33.0, 0x2c3444, 0x4c5c70, 0x7c5030, -1.0),
        (148.0, 27.0, 0x6c4c60, 0x8c6880, 0xe8d8a0, -1.0),
        (166.0, 24.0, 0x3c5c5c, 0x5c8080, 0xb8602c, -1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 90.0 - x * 0.05;
        a.one(x, y, h, 0.0, g, l, hair, side);
        // (mouths open)
        a.oval(
            x + side * h * 0.04,
            y - h * 0.885,
            h * 0.022,
            h * 0.032,
            0x401818,
        );
        if j == 1 {
            a.line((x + 4.0, y - 21.0), (x + 8.0, y - 32.0), 2.0, l);
            a.line((x + 8.0, y - 32.0), (x + 8.0, y - 35.0), 1.0, 0xd8ac88);
        }
        if j % 3 == 2 {
            a.lamp(x + 7.0, y - h * 0.45, 24.0);
        }
    }
    a
}

/// The runes for these letters (`q` is the one for th), `h` high from (x, y).
fn rune(a: &mut Art, l: u8, x: f32, y: f32, h: f32, c: u32) {
    let w = h * 0.42;
    let p = |u: f32, v: f32| (x + u * w, y + v * h);
    let strokes: &[[f32; 4]] = match l {
        b'q' => &[
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.25, 0.8, 0.5],
            [0.8, 0.5, 0.0, 0.75],
        ],
        b'o' => &[
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.1, 0.8, 0.35],
            [0.0, 0.4, 0.8, 0.65],
        ],
        b'r' => &[
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 0.8, 0.25],
            [0.8, 0.25, 0.1, 0.5],
            [0.1, 0.5, 0.9, 1.0],
        ],
        b'g' => &[[0.0, 0.0, 1.0, 1.0], [1.0, 0.0, 0.0, 1.0]],
        b'i' => &[[0.4, 0.0, 0.4, 1.0]],
        _ => &[
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0, 1.0],
            [0.0, 0.0, 1.0, 0.45],
            [1.0, 0.0, 0.0, 0.45],
        ],
    };
    for s in strokes {
        let (f, t) = (p(s[0], s[1]), p(s[2], s[3]));
        a.line(
            (f.0 + 1.0, f.1 + 1.0),
            (t.0 + 1.0, t.1 + 1.0),
            2.6,
            0x2c1c1c,
        );
        a.line(f, t, 2.4, c);
    }
}
pub(super) fn stone_of(w: &str) -> bool {
    w.len() == 7 && w.bytes().all(|c| b"qorgim".contains(&c))
}
/// The stone before the hall, with this on it.
pub(super) fn runes(w: &[u8]) -> Art {
    let mut a = Art::new(0x2c3448, 0x8c9cb4);
    a.hills(60.0, 14.0, 40.0, 101, 0xb8c8dc, 0x8094b0);
    a.hills(88.0, 6.0, 30.0, 102, 0xe0e8f4, 0xa8b8d0);
    a.poly(
        &[
            (14.0, 98.0),
            (10.0, 44.0),
            (24.0, 17.0),
            (62.0, 5.0),
            (122.0, 7.0),
            (156.0, 22.0),
            (166.0, 54.0),
            (160.0, 98.0),
        ],
        0x3c4048,
    );
    a.poly(
        &[
            (17.0, 97.0),
            (14.0, 45.0),
            (27.0, 20.0),
            (63.0, 8.0),
            (120.0, 10.0),
            (152.0, 24.0),
            (161.0, 54.0),
            (156.0, 97.0),
        ],
        0x787c88,
    );
    for k in 0..260 {
        let (x, y) = (
            18.0 + hash(k, 1, 103) * 138.0,
            12.0 + hash(k, 2, 103) * 84.0,
        );
        let edge = (x - 88.0).abs() / 76.0 + (1.0 - y / 104.0) * 0.4;
        if edge < 0.95 {
            a.rect(x, y, 3.0, 1.0, [0x8c909c, 0x686c78][k as usize % 2]);
        }
    }
    // the serpent, round three sides; it has been given a kind face
    let worm: Vec<(f32, f32)> = (0..70)
        .map(|j| {
            let t = 0.35 + j as f32 / 69.0 * (TAU - 0.7);
            let (s, c) = (t.sin(), t.cos());
            (
                88.0 - s.signum() * s.abs().powf(0.6) * 63.0,
                54.0 + c.signum() * c.abs().powf(0.6) * 36.0,
            )
        })
        .collect();
    for (j, p) in worm.iter().enumerate() {
        a.oval(p.0 + 1.0, p.1 + 1.0, 3.6, 3.6, 0x4c2420);
        a.oval(
            p.0,
            p.1,
            3.2,
            3.2,
            if j % 4 == 0 { 0xe87850 } else { 0xc04830 },
        );
    }
    let h = worm[69];
    a.oval(h.0 - 5.0, h.1, 7.0, 5.0, 0xd05838);
    a.oval(h.0 - 7.0, h.1 - 1.6, 1.8, 1.8, 0xf8f0d8);
    a.oval(h.0 - 7.4, h.1 - 1.4, 0.8, 0.8, 0x201010);
    a.line(
        (h.0 - 11.0, h.1 + 1.0),
        (h.0 - 6.0, h.1 + 3.0),
        1.0,
        0x4c1818,
    );
    for (j, &l) in w.iter().enumerate() {
        rune(&mut a, l, 41.0 + j as f32 * 14.4, 38.0, 30.0, 0xf0a070);
    }
    for k in 0..16 {
        a.oval(
            20.0 + k as f32 * 9.0,
            97.0 + hash(k, 5, 104) * 3.0,
            9.0,
            4.0,
            0xf0f4fc,
        );
    }
    a.snow(50, 105);
    a
}

/// The cloth off, and the whole town with its hats on.
pub(super) fn unveiled() -> Art {
    let mut a = Art::new(0x5c6880, 0xa8b4c8);
    a.hills(44.0, 10.0, 40.0, 111, 0xc8d4e4, 0x98a8c0);
    a.rect(0.0, 62.0, 176.0, 42.0, 0xd8e0ec);
    // the stone, and he beside it
    a.poly(
        &[
            (118.0, 72.0),
            (116.0, 40.0),
            (124.0, 26.0),
            (138.0, 23.0),
            (149.0, 30.0),
            (152.0, 72.0),
        ],
        0x686c78,
    );
    a.poly(
        &[
            (120.0, 71.0),
            (119.0, 41.0),
            (126.0, 29.0),
            (138.0, 26.0),
            (147.0, 32.0),
            (149.0, 71.0),
        ],
        0x888c98,
    );
    for (j, l) in b"rogqirm".iter().enumerate() {
        let h = 5.0;
        let (x, y) = (122.0 + (j % 4) as f32 * 6.4, 40.0 + (j / 4) as f32 * 10.0);
        a.line((x, y), (x, y + h), 1.0, 0xd06040);
        a.line(
            (x, y + 1.0),
            (x + 2.6, y + 1.0 + (*l % 4) as f32),
            1.0,
            0xd06040,
        );
    }
    a.poly(
        &[
            (150.0, 72.0),
            (156.0, 64.0),
            (170.0, 70.0),
            (172.0, 75.0),
            (150.0, 76.0),
        ],
        0x8c3028,
    );
    a.one(104.0, 82.0, 42.0, 0.0, 0x6c1c24, 0xa83434, 0xc8c4bc, 1.0);
    a.poly(
        &[
            (98.0, 48.0),
            (110.0, 48.0),
            (109.0, 60.0),
            (104.0, 64.0),
            (100.0, 59.0),
        ],
        0xc8c4bc,
    );
    a.line((108.0, 54.0), (119.0, 44.0), 3.4, 0xa83434);
    a.rect(99.0, 38.0, 10.0, 2.0, 0xd8a83c);
    // everyone
    for k in 0..34 {
        let (r, j) = (k / 12, k % 12);
        let x = 2.0 + j as f32 * 7.8 + (r % 2) as f32 * 3.6;
        if x > 90.0 && r < 2 {
            continue;
        }
        let y = 74.0 + r as f32 * 13.0;
        let g = [
            0x4c5c68u32,
            0x6c4c30,
            0x5c3440,
            0x3c5848,
            0x74683c,
            0x3c4468,
        ][(k * 5) % 6];
        a.one(
            x,
            y,
            24.0,
            0.0,
            g,
            mixed(g, 0xffffff, 0.2),
            [0xc89048u32, 0x7c5030, 0xa8502c, 0xd8d0b8][k % 4],
            1.0,
        );
        if k % 3 != 0 {
            a.poly(
                &[(x - 3.0, y - 23.0), (x, y - 28.0), (x + 3.0, y - 23.0)],
                [0x6c5440u32, 0x9c3830][k % 2],
            );
        }
    }
    a.snow(150, 113);
    a
}

/// There are two cups. He has his feet on the hearth.
pub(super) fn cups() -> Art {
    let mut a = Art::new(0x2c1c14, 0x3c2818);
    for j in 0..23 {
        a.line(
            (j as f32 * 8.0, 0.0),
            (j as f32 * 8.0, 78.0),
            1.0,
            [0x1c100c, 0x4c3420][j % 2],
        );
    }
    a.rect(0.0, 78.0, 176.0, 26.0, 0x4c3424);
    for j in 0..5 {
        a.rect(0.0, 80.0 + j as f32 * 5.0, 176.0, 1.0, 0x34241c);
    }
    for (x, c, d) in [
        (16.0f32, 0xa83028u32, 0xe8d8b0u32),
        (150.0, 0x28486c, 0xe8c850),
    ] {
        a.oval(x, 24.0, 12.0, 12.0, c);
        a.oval(x, 24.0, 8.0, 8.0, d);
        a.oval(x, 24.0, 4.0, 4.0, 0xa8acb4);
    }
    // the fire
    for j in 0..9 {
        a.oval(
            66.0 + j as f32 * 5.6,
            90.0,
            4.4,
            3.6,
            [0x6c7078, 0x585c64][j % 2],
        );
    }
    for (r, c) in [(16.0f32, 0xd85018u32), (11.0, 0xf09028), (6.0, 0xffe080)] {
        a.poly(
            &[
                (88.0 - r, 88.0),
                (88.0 - r * 0.6, 88.0 - r * 1.1),
                (88.0 - r * 0.2, 88.0 - r * 0.8),
                (88.0, 88.0 - r * 1.9),
                (88.0 + r * 0.4, 88.0 - r),
                (88.0 + r * 0.7, 88.0 - r * 1.2),
                (88.0 + r, 88.0),
            ],
            c,
        );
    }
    // the table between them, cabbage, salt
    a.rect(66.0, 58.0, 44.0, 3.0, 0x9c6c3c);
    a.rect(70.0, 61.0, 3.0, 14.0, 0x6c4828);
    a.rect(103.0, 61.0, 3.0, 14.0, 0x6c4828);
    for x in [73.0f32, 99.0] {
        a.rect(x, 51.0, 5.0, 7.0, 0xc89850);
        a.rect(x, 51.0, 5.0, 1.4, 0xf0d890);
    }
    a.oval(88.0, 55.0, 6.0, 4.4, 0x6c9c48);
    a.oval(87.0, 54.0, 3.0, 2.4, 0x9cc068);
    // she, leaning over
    a.one(130.0, 88.0, 50.0, -0.08, 0x6c1c28, 0xa83840, 0xd8d4cc, -1.0);
    a.line((121.0, 56.0), (106.0, 54.0), 4.0, 0xa83840);
    // and he, all bone, very much at his ease
    let bone = 0xe8dcc0;
    a.poly(
        &[
            (30.0, 88.0),
            (28.0, 50.0),
            (34.0, 48.0),
            (37.0, 74.0),
            (52.0, 74.0),
            (52.0, 80.0),
            (36.0, 88.0),
        ],
        0x5c4028,
    );
    a.line((40.0, 74.0), (42.0, 50.0), 3.0, bone);
    for j in 0..5 {
        a.line(
            (37.0, 53.0 + j as f32 * 3.6),
            (49.0, 52.0 + j as f32 * 3.6),
            1.6,
            bone,
        );
    }
    a.line((41.0, 75.0), (60.0, 72.0), 3.0, bone);
    a.line((60.0, 72.0), (74.0, 86.0), 2.6, bone);
    a.line((74.0, 86.0), (77.0, 80.0), 2.6, bone);
    a.line((46.0, 53.0), (58.0, 60.0), 2.4, bone);
    a.line((58.0, 60.0), (69.0, 56.0), 2.4, bone);
    a.oval(44.0, 40.0, 7.6, 8.0, bone);
    a.rect(41.0, 45.0, 9.0, 5.0, bone);
    for x in [44.0f32, 49.0] {
        a.oval(x, 40.0, 1.9, 2.2, 0x1c1010);
    }
    for j in 0..4 {
        a.line(
            (43.0 + j as f32 * 2.0, 47.0),
            (43.0 + j as f32 * 2.0, 49.0),
            1.0,
            0x4c3828,
        );
    }
    a.glow(88.0, 76.0, 78.0, 0xf08838, 0.95);
    a
}
