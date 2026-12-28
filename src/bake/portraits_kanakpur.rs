//! Those of *What the Hands Said*, in Kanakpur. The bones are their own; the
//! light is laid on as it is for the elves (`elves::face()`); but these have
//! been out in the sun, and some of them for eighty years.
use super::elves::*;
use super::*;

/// Savitri Amma. It took all her words; it left the hands.
pub(super) const SAVITRI: Look = Look {
    trade: Trade::Steps,
    skin: Skin {
        deep: 0x40201a,
        dark: 0x784630,
        mid: 0xa66c48,
        lit: 0xcc9468,
        high: 0xf4cc98,
        blush: 0xbc6448,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (22.8, -25.0),
        (24.6, -9.0),
        (25.0, 4.0),
        (22.0, 17.0),
        (15.4, 29.0),
        (7.4, 37.4),
        (0.0, 39.2),
    ],
    turn: 5.0,
    tilt: 0.08,
    eye: (12.0, 7.6, 3.0, 0.8, 3.4),
    iris: (0x1c0c08, 0x7c4420),
    lash: 0.6,
    brow: (-11.6, 3.8, 1.6, 1.7),
    brow_col: 0xbcb4b0,
    nose: (17.0, 2.4, 6.0, 3.4, 0.0),
    mouth: (26.0, 8.6, 1.6, 1.8, 2.7, 0.8),
    lips: [0xb46450, 0x743830, 0x8c4840],
    age: 1.0,
    worn: 0.3,
    freckles: false,
    hair: Hair::Up,
    hue: [0x8c888c, 0xd4d0d0, 0xffffff],
    beard: 0,
};
/// Kamala, who is looking at an old woman, and says that it is the feet.
pub(super) const KAMALA: Look = Look {
    trade: Trade::Dance,
    skin: Skin {
        deep: 0x4c2418,
        dark: 0x8c5434,
        mid: 0xb87c4e,
        lit: 0xdca670,
        high: 0xffd8a4,
        blush: 0xcc6c4c,
    },
    shape: [
        (0.0, -39.0),
        (13.4, -37.4),
        (21.8, -25.0),
        (24.4, -9.0),
        (24.2, 4.0),
        (20.8, 17.0),
        (14.0, 29.0),
        (6.8, 37.6),
        (0.0, 39.6),
    ],
    turn: -5.0,
    tilt: -0.09,
    eye: (12.2, 9.0, 4.3, -0.9, 2.6),
    iris: (0x180a08, 0x6c3818),
    lash: 1.0,
    brow: (-11.0, 3.4, 0.4, 2.5),
    brow_col: 0x180e10,
    nose: (16.4, 2.0, 5.2, 3.0, 0.0),
    mouth: (25.2, 7.6, 0.2, 2.8, 4.0, 0.0),
    lips: [0xc85854, 0x802c34, 0x9c3c40],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Up,
    hue: [0x0c080e, 0x241c26, 0x74688c],
    beard: 0,
};
/// Phulmati. They were awake before thee. Smell.
pub(super) const PHULMATI: Look = Look {
    trade: Trade::Garland,
    skin: Skin {
        deep: 0x30160f,
        dark: 0x603420,
        mid: 0x8c5432,
        lit: 0xb47a4c,
        high: 0xe8b47c,
        blush: 0xb0543c,
    },
    shape: [
        (0.0, -37.0),
        (16.0, -35.0),
        (24.8, -22.0),
        (26.6, -7.0),
        (27.6, 6.0),
        (26.0, 17.0),
        (19.0, 27.4),
        (9.6, 33.8),
        (0.0, 35.4),
    ],
    turn: 4.0,
    tilt: -0.07,
    eye: (12.9, 7.9, 3.4, 0.0, 2.4),
    iris: (0x140806, 0x643414),
    lash: 0.9,
    brow: (-10.0, 2.8, 1.0, 2.6),
    brow_col: 0x140c0c,
    nose: (15.0, 2.6, 6.6, 3.9, 0.0),
    mouth: (23.6, 10.0, 2.4, 2.3, 3.5, 0.6),
    lips: [0xb8544c, 0x702c2c, 0x883c38],
    age: 0.35,
    worn: 0.0,
    freckles: false,
    hair: Hair::Up,
    hue: [0x0c080c, 0x28201e, 0x7c6c70],
    beard: 0,
};
/// Nandu the boatman. Over, or back?
pub(super) const NANDU: Look = Look {
    trade: Trade::River,
    skin: Skin {
        deep: 0x28120c,
        dark: 0x4c2a1c,
        mid: 0x74452c,
        lit: 0x9c6844,
        high: 0xd8a474,
        blush: 0x984834,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (22.4, -25.0),
        (25.0, -9.0),
        (24.6, 5.0),
        (22.0, 19.0),
        (16.4, 31.0),
        (8.8, 40.4),
        (0.0, 42.4),
    ],
    turn: -4.0,
    tilt: 0.05,
    eye: (12.0, 7.0, 2.7, 1.0, 2.6),
    iris: (0x140a08, 0x583418),
    lash: 0.3,
    brow: (-9.0, 2.4, 1.8, 3.0),
    brow_col: 0xa8a09c,
    nose: (18.0, 2.8, 7.0, 4.0, 0.0),
    mouth: (28.4, 9.4, 1.4, 1.6, 2.8, 0.0),
    lips: [0x9c5c48, 0x602f28, 0x743c32],
    age: 0.8,
    worn: 0.3,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x78706c, 0xb8b0ac, 0xffffff],
    beard: 0,
};

pub(super) fn far_off(t: Trade, x: f32, y: f32) -> C {
    let down = |a: u32, b: u32, d: f32| mix(c(a), c(b), ease(0.0, d, y));
    match t {
        Trade::Steps => down(0x1c1c50, 0xa05c74, 130.0),
        Trade::Dance => mix(
            c(0x7c3c24),
            c(0x24101c),
            ease(20.0, 130.0, (x - 24.0).hypot(y - 96.0)),
        ),
        Trade::Garland => down(0xf8d89c, 0xe8a468, 170.0),
        _ => down(0x5c6cac, 0xf8b088, 100.0),
    }
}

/// A marigold, all petals; and a bud of jasmine.
fn marigold(p: &mut Paint, (x, y): V, r: f32, gold: bool) {
    let (dk, md, lt) = if gold {
        (0xa86008, 0xf8b41c, 0xfff08c)
    } else {
        (0xa03008, 0xf07818, 0xffc460)
    };
    p.bead(x, y, r, dk, md, md);
    for (q, n) in [(0.78f32, 9), (0.42, 6)] {
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU + q * 4.0;
            p.soft(
                x + a.cos() * r * q,
                y + a.sin() * r * q,
                r * 0.3,
                r * 0.3,
                0.0,
                if a.sin() + a.cos() < 0.2 { lt } else { md },
                0.95,
            );
        }
    }
    p.soft(x + r * 0.1, y + r * 0.1, r * 0.22, r * 0.22, 0.0, dk, 0.8);
}
fn jasmine(p: &mut Paint, (x, y): V, r: f32, k: usize) {
    let a0 = k as f32 * 1.3;
    p.soft(x + 0.6, y + 0.8, r, r, 0.0, 0x3c5434, 0.5);
    for j in 0..5 {
        let a = a0 + j as f32 / 5.0 * TAU;
        p.soft(
            x + a.cos() * r * 0.55,
            y + a.sin() * r * 0.55,
            r * 0.44,
            r * 0.44,
            0.0,
            if j % 2 == 0 { 0xffffff } else { 0xf0ecd8 },
            1.0,
        );
    }
    p.soft(x, y, r * 0.24, r * 0.24, 0.0, 0xe8d070, 1.0);
}
/// A column, as they are cut there: rings, and a belly, and rings.
fn column(p: &mut Paint, x: f32, w: f32, dk: u32, lt: u32) {
    for k in 0..19 {
        let y = k as f32 * 10.0;
        let r = [w, w * 0.8, w * 0.8, w * 1.12, w * 0.92][k % 5];
        p.fill(
            &curve(
                &[
                    (x - r, y),
                    (x + r, y),
                    (x + r * 1.06, y + 5.0),
                    (x + r, y + 10.4),
                    (x - r, y + 10.4),
                    (x - r * 1.06, y + 5.0),
                ],
                true,
            ),
            |px, py| {
                mix(
                    c(lt),
                    c(dk),
                    0.42 + (px - x) / w * 0.4 + 0.14 * ((py - y) * 0.6).sin(),
                )
            },
        );
        p.stroke(&[(x - r, y), (x + r, y)], |_| 1.2, dk, 0.8);
        if k % 5 == 3 {
            for j in -1..=1 {
                p.bead(
                    x + j as f32 * w * 0.6,
                    y + 5.0,
                    w * 0.22,
                    dk,
                    lt,
                    mixed(lt, 0xffffff, 0.4),
                );
            }
        }
    }
}
/// A lamp, with a wick in it.
fn lamp(p: &mut Paint, x: f32, y: f32) {
    p.glow(x, y - 7.0, 26.0, 0xffb848, 0.55);
    p.fill(
        &curve(
            &[
                (x - 7.0, y - 2.0),
                (x + 7.0, y - 2.0),
                (x + 4.0, y + 3.0),
                (x - 4.0, y + 3.0),
            ],
            true,
        ),
        |px, _| mix(c(0xf8d070), c(0x7c4818), 0.4 + (px - x) * 0.06),
    );
    p.fill(
        &curve(
            &[
                (x - 2.0, y - 3.0),
                (x - 2.4, y - 7.0),
                (x, y - 14.0),
                (x + 2.4, y - 7.0),
                (x + 2.0, y - 3.0),
            ],
            true,
        ),
        |_, py| mix(c(0xffffd8), c(0xf88c20), (y - 3.0 - py) / 11.0),
    );
}

pub(super) fn behind(p: &mut Paint, t: Trade) {
    match t {
        Trade::Steps => {
            // the moon is up; and the temple is before it
            p.glow(26.0, 30.0, 46.0, 0xffe8c0, 0.5);
            let disc: Vec<V> = (0..28)
                .map(|k| {
                    let a = k as f32 / 28.0 * TAU;
                    (26.0 + a.cos() * 14.0, 30.0 + a.sin() * 14.0)
                })
                .collect();
            p.fill(&disc, |x, y| {
                mix(
                    c(0xfffff0),
                    c(0xf0cc98),
                    ease(4.0, 18.0, (x - 22.0).hypot(y - 26.0)),
                )
            });
            for k in 0..30 {
                let r = |q: f32| noise(k as f32, q);
                p.soft(
                    r(301.0) * 150.0,
                    r(302.0) * 70.0,
                    0.8,
                    0.8,
                    0.0,
                    0xffe8f0,
                    0.7 * r(303.0),
                );
            }
            for k in 0..11 {
                // storey upon storey, and somebody at every window
                let k = k as f32;
                let (y, w) = (122.0 - k * 11.4, 37.0 - k * 3.0);
                p.fill(
                    &[
                        (116.0 - w, y),
                        (116.0 - w + 2.6, y - 11.8),
                        (116.0 + w - 2.6, y - 11.8),
                        (116.0 + w, y),
                    ],
                    |x, _| mix(c(0xd08c78), c(0x4c2848), 0.35 + (x - 92.0) * 0.01),
                );
                p.stroke(
                    &[(116.0 - w - 1.0, y), (116.0 + w + 1.0, y)],
                    |_| 2.0,
                    0x4c2444,
                    1.0,
                );
                p.stroke(
                    &[(116.0 - w - 1.0, y - 1.2), (116.0 + w * 0.4, y - 1.2)],
                    |_| 0.8,
                    0xffc8a0,
                    0.9,
                );
                for j in -3i32..=3 {
                    let x = 116.0 + j as f32 * w * 0.27;
                    p.stroke(
                        &[(x, y - 2.4), (x, y - 8.6)],
                        |_| 2.6,
                        if j == 0 { 0xffd070 } else { 0x5c3050 },
                        0.95,
                    );
                }
            }
            p.gold(116.0, -2.0, 3.6);
            for k in 0..6 {
                let y = 122.0 + k as f32 * 11.0;
                slab(p, (0.0, y, 150.0, 11.0), 0xb88074, 0x5c3850);
                p.stroke(&[(0.0, y + 0.6), (150.0, y + 0.6)], |_| 1.4, 0xf4c0a0, 0.8);
            }
            lamp(p, 9.0, 118.0);
            lamp(p, 29.0, 129.0);
        }
        Trade::Dance => {
            // the door that she is behind; and the big water-jar, that she was behind
            column(p, 8.0, 10.0, 0x4c2018, 0xd88c54);
            column(p, 143.0, 10.0, 0x34141c, 0x9c5438);
            p.fill(
                &curve(
                    &[
                        (20.0, 0.0),
                        (132.0, 0.0),
                        (132.0, 22.0),
                        (112.0, 14.0),
                        (94.0, 20.0),
                        (76.0, 8.0),
                        (58.0, 20.0),
                        (40.0, 14.0),
                        (20.0, 22.0),
                    ],
                    true,
                ),
                |x, _| mix(c(0xd08850), c(0x54241c), 0.2 + x * 0.005),
            );
            p.stroke(
                &curve(
                    &[
                        (20.0, 22.0),
                        (40.0, 14.0),
                        (58.0, 20.0),
                        (76.0, 8.0),
                        (94.0, 20.0),
                        (112.0, 14.0),
                        (132.0, 22.0),
                    ],
                    false,
                ),
                |_| 1.6,
                0xf8c880,
                0.9,
            );
            for x in [30.0f32, 122.0] {
                p.stroke(&[(x, 18.0), (x, 32.0)], |_| 0.9, 0xd8a048, 1.0);
                p.fill(
                    &curve(
                        &[
                            (x - 4.6, 42.0),
                            (x - 3.4, 34.0),
                            (x, 31.0),
                            (x + 3.4, 34.0),
                            (x + 4.6, 42.0),
                        ],
                        true,
                    ),
                    |px, _| mix(c(0xfff0a0), c(0x8c5414), 0.4 + (px - x) * 0.09),
                );
                p.gold(x, 43.4, 1.7);
            }
            p.fill(
                &curve(
                    &[
                        (122.0, 104.0),
                        (134.0, 104.0),
                        (134.0, 110.0),
                        (150.0, 122.0),
                        (154.0, 146.0),
                        (142.0, 168.0),
                        (114.0, 168.0),
                        (103.0, 146.0),
                        (108.0, 121.0),
                        (122.0, 110.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0xe89458),
                        c(0x5c2418),
                        0.2 + (x - 104.0) * 0.014
                            + if ((y - 126.0).abs() - 5.0).abs() < 1.2 {
                                0.4
                            } else {
                                0.0
                            },
                    )
                },
            );
            lamp(p, 26.0, 112.0);
        }
        Trade::Garland => {
            // strings of them, from one end of the stall to the other
            for k in 0..12 {
                let x = 4.0 + k as f32 * 13.0;
                let n = 9 + (noise(k as f32, 311.0) * 7.0) as usize;
                for j in 0..n {
                    let y = 8.0 + j as f32 * if k % 3 == 2 { 7.0 } else { 9.4 };
                    if k % 3 == 2 {
                        jasmine(p, (x, y), 4.4, j);
                    } else {
                        marigold(p, (x, y), 5.6, k % 3 == 0);
                    }
                }
                if k % 3 != 2 {
                    p.bead(x, 8.0 + n as f32 * 9.4, 3.4, 0x5c1424, 0xd83854, 0xffa0b0);
                }
            }
            // an awning, over
            for k in 0..10 {
                let x = k as f32 * 16.0 - 4.0;
                let (a, b) = if k % 2 == 0 {
                    (0x9c2438, 0xe85c5c)
                } else {
                    (0xd8c4a0, 0xfff8e0)
                };
                p.fill(
                    &curve(
                        &[
                            (x, -4.0),
                            (x + 16.0, -4.0),
                            (x + 16.0, 7.0),
                            (x + 8.0, 12.0),
                            (x, 7.0),
                        ],
                        true,
                    ),
                    |px, _| mix(c(b), c(a), 0.2 + (px - x) * 0.04),
                );
            }
        }
        _ => {
            // the river; the further bank of it; and she is low, for the month
            p.glow(133.0, 34.0, 34.0, 0xfff0d0, 0.45);
            p.fill(
                &curve(
                    &[
                        (132.0, 20.0),
                        (143.0, 26.0),
                        (145.0, 40.0),
                        (135.0, 49.0),
                        (125.0, 46.0),
                        (134.0, 42.0),
                        (138.0, 34.0),
                        (136.0, 26.0),
                    ],
                    true,
                ),
                |_, _| c(0xfffff0),
            );
            hills(
                p,
                &[
                    (0.0, 84.0),
                    (24.0, 78.0),
                    (60.0, 86.0),
                    (96.0, 80.0),
                    (150.0, 86.0),
                ],
                0xb87c8c,
                0x7c5480,
            );
            for (x, w, h) in [
                (10.0f32, 10.0f32, 40.0f32),
                (32.0, 7.0, 26.0),
                (140.0, 11.0, 34.0),
            ] {
                p.fill(
                    &curve(
                        &[
                            (x - w, 100.0),
                            (x - w * 0.9, 100.0 - h * 0.5),
                            (x - w * 0.4, 100.0 - h * 0.9),
                            (x, 96.0 - h),
                            (x + w * 0.4, 100.0 - h * 0.9),
                            (x + w * 0.9, 100.0 - h * 0.5),
                            (x + w, 100.0),
                        ],
                        true,
                    ),
                    |px, y| {
                        mix(
                            c(0xf0b494),
                            c(0x7c4c6c),
                            0.4 + (px - x) / w * 0.4 + 0.1 * (y * 0.9).sin(),
                        )
                    },
                );
                p.gold(x, 94.0 - h, 1.8);
            }
            water(p, 98.0, 0xd89c94, 0x3c4c84, 0xfff0d0, 118.0);
            // two of them, tied up
            for (x, y, r) in [(16.0f32, 118.0f32, 1.0f32), (136.0, 108.0, 0.7)] {
                p.fill(
                    &curve(
                        &[
                            (x - 26.0 * r, y - 9.0 * r),
                            (x - 12.0 * r, y - 1.0 * r),
                            (x + 12.0 * r, y - 1.0 * r),
                            (x + 26.0 * r, y - 9.0 * r),
                            (x + 15.0 * r, y + 8.0 * r),
                            (x - 15.0 * r, y + 8.0 * r),
                        ],
                        true,
                    ),
                    |px, py| {
                        mix(
                            c(0x9c6048),
                            c(0x341c28),
                            0.3 + (py - y) * 0.05 + (px - x) * 0.008,
                        )
                    },
                );
                p.stroke(
                    &curve(
                        &[
                            (x - 26.0 * r, y - 9.0 * r),
                            (x - 12.0 * r, y - 1.0 * r),
                            (x + 12.0 * r, y - 1.0 * r),
                            (x + 26.0 * r, y - 9.0 * r),
                        ],
                        false,
                    ),
                    |_| 1.8 * r,
                    0xf0b850,
                    1.0,
                );
            }
            // lamps, on leaves, going down with the water
            for (x, y) in [
                (38.0f32, 134.0f32),
                (118.0, 128.0),
                (142.0, 141.0),
                (8.0, 146.0),
            ] {
                p.glow(x, y - 2.0, 11.0, 0xffc860, 0.6);
                p.soft(x, y + 1.0, 4.0, 1.5, 0.0, 0x2c5438, 1.0);
                p.soft(x, y - 1.6, 1.3, 2.4, 0.0, 0xfff8c0, 1.0);
            }
        }
    }
}

pub(super) fn clothes(p: &mut Paint, t: Trade) {
    let q5 = |low: f32| {
        [
            (58.0, 140.0),
            (63.0, 149.0 + low * 0.5),
            (76.0, 150.0 + low),
            (90.0, 148.0 + low * 0.5),
            (95.0, 139.0),
        ]
    };
    let bodice = |low: f32| {
        let mut v = vec![
            (48.0, 146.0),
            (22.0, 156.0),
            (8.0, 170.0),
            (2.0, 198.0),
            (152.0, 198.0),
            (147.0, 172.0),
            (132.0, 155.0),
            (105.0, 145.0),
        ];
        let mut e = curve(&q5(low), false);
        e.reverse();
        v.extend(e);
        v
    };
    let silk = |dk: u32, lt: u32| {
        move |x: f32, y: f32| {
            mix(
                c(lt),
                c(dk),
                0.24 + (x - 14.0) * 0.005
                    + (y - 150.0) * 0.004
                    + 0.14 * ((x * 0.3 + y * 0.2).sin() + (x * 0.13 - y * 0.1).sin()),
            )
        }
    };
    // the end of the sari: up from the waist, and over the one shoulder
    let drape = |p: &mut Paint, dk: u32, lt: u32, hem: u32, sprig: u32| {
        let inner = [(98.0, 139.0), (90.0, 153.0), (72.0, 172.0), (42.0, 198.0)];
        let mut v = curve(&inner, false);
        v.extend([
            (152.0, 200.0),
            (149.0, 174.0),
            (136.0, 156.0),
            (114.0, 145.0),
        ]);
        p.on(
            &v,
            |x, y| {
                mix(
                    c(lt),
                    c(dk),
                    0.4 + 0.42 * ((x * 0.62 + y * 0.72) * 0.34).sin() + (x - 90.0) * 0.004,
                )
            },
            |p| {
                for k in 0..30 {
                    let (x, y) = (
                        60.0 + (k % 7) as f32 * 14.0 + (k / 7 % 2) as f32 * 7.0,
                        146.0 + (k / 7) as f32 * 9.0,
                    );
                    for j in 0..4 {
                        let a = j as f32 / 4.0 * TAU;
                        p.soft(
                            x + a.cos() * 1.5,
                            y + a.sin() * 1.5,
                            1.0,
                            1.0,
                            0.0,
                            sprig,
                            0.9,
                        );
                    }
                }
            },
        );
        let e = curve(&inner, false);
        p.stroke(&e, |_| 7.0, mixed(hem, 0x401808, 0.55), 1.0);
        p.stroke(&e, |_| 5.4, hem, 1.0);
        p.chain(&e, 4.0, |p, q, _| {
            p.soft(q.0, q.1, 1.3, 1.3, 0.0, mixed(dk, 0x200408, 0.2), 0.95)
        });
        p.stroke(
            &e.iter().map(|q| (q.0 - 2.2, q.1 - 1.6)).collect::<Vec<V>>(),
            |_| 0.8,
            0xfff8d0,
            0.9,
        );
    };
    match t {
        Trade::Steps => {
            p.on(&bodice(2.0), silk(0x3c2430, 0x946478), |_| {});
            p.stroke(&curve(&q5(2.0), false), |_| 1.8, 0xe0b860, 1.0);
            drape(p, 0x681828, 0xc04c5c, 0xf0ecdc, 0xf0b8a8);
            // one string; she has had it since her own first night
            p.chain(
                &curve(
                    &[
                        (59.0, 137.0),
                        (67.0, 151.0),
                        (77.0, 157.0),
                        (88.0, 151.0),
                        (95.0, 136.0),
                    ],
                    false,
                ),
                3.8,
                |p, q, k| {
                    if k % 4 == 2 {
                        p.bead(q.0, q.1, 2.0, 0x6c1c10, 0xc84828, 0xffb090)
                    } else {
                        p.gold(q.0, q.1, 1.7)
                    }
                },
            );
        }
        Trade::Dance => {
            p.on(&bodice(6.0), silk(0x5c1430, 0xd84868), |p| {
                for x in [24.0f32, 130.0] {
                    p.stroke(
                        &[(x - 20.0, 180.0), (x, 172.0), (x + 20.0, 180.0)],
                        |_| 4.4,
                        0xf0c050,
                        1.0,
                    );
                }
            });
            p.stroke(&curve(&q5(6.0), false), |_| 2.6, 0xf4c858, 1.0);
            drape(p, 0x083c34, 0x2c9c80, 0xf4c858, 0xf0d880);
            // as for the stage: close to the neck, and then again
            for (dy, r) in [(0.0f32, 1.9f32), (8.0, 2.2)] {
                let v = curve(
                    &[
                        (60.0 - dy * 0.2, 134.0 + dy),
                        (67.0, 143.0 + dy),
                        (77.0, 146.6 + dy * 1.1),
                        (87.0, 142.6 + dy),
                        (93.0 + dy * 0.2, 133.0 + dy),
                    ],
                    false,
                );
                p.stroke(&v, |_| r * 2.0, 0x7c4410, 1.0);
                p.chain(&v, r * 2.0, |p, q, k| {
                    if k % 3 == 1 {
                        p.bead(q.0, q.1, r, 0x700c1c, 0xe03048, 0xffb0b0)
                    } else {
                        p.gold(q.0, q.1, r)
                    }
                    if dy > 0.0 {
                        p.pearl(q.0, q.1 + 3.6, 1.2)
                    }
                });
            }
            p.gold(77.0, 162.0, 4.4);
            p.bead(77.0, 162.0, 2.5, 0x044834, 0x20b080, 0xd0fff0);
        }
        Trade::Garland => {
            p.on(&bodice(3.0), silk(0x5c1440, 0xc4487c), |_| {});
            p.stroke(&curve(&q5(3.0), false), |_| 1.8, 0xf4c858, 1.0);
            drape(p, 0xa84c08, 0xffb440, 0xc02c48, 0xfff0a8);
            // (she wears what is left over. There is always some left over)
            p.chain(
                &curve(
                    &[
                        (52.0, 145.0),
                        (50.0, 158.0),
                        (60.0, 175.0),
                        (78.0, 182.0),
                        (96.0, 173.0),
                        (104.0, 157.0),
                        (101.0, 143.0),
                    ],
                    false,
                ),
                7.4,
                |p, q, k| {
                    if k % 3 == 2 {
                        jasmine(p, q, 4.4, k)
                    } else {
                        marigold(p, q, 4.9, k % 2 == 0)
                    }
                },
            );
        }
        _ => {
            p.on(&bodice(12.0), silk(0x9c9494, 0xfcf4e0), |_| {});
            p.stroke(&curve(&q5(12.0), false), |_| 1.8, 0xc0b4a4, 1.0);
            p.stroke(&[(76.0, 162.0), (76.0, 198.0)], |_| 1.2, 0xa49c98, 1.0);
            // a red cloth, with checks: for his face, his neck, the fish, and the moon, in case
            for v in [
                [
                    (60.0, 138.0),
                    (43.0, 144.0),
                    (36.0, 156.0),
                    (38.0, 200.0),
                    (60.0, 200.0),
                    (58.0, 162.0),
                ],
                [
                    (93.0, 136.0),
                    (110.0, 142.0),
                    (118.0, 156.0),
                    (118.0, 200.0),
                    (95.0, 200.0),
                    (96.0, 162.0),
                ],
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| {
                        let k = (((x * 0.96 + y * 0.1) / 4.4).floor() + (y / 4.4).floor()) as i32;
                        mix(
                            c(if k.rem_euclid(2) == 0 {
                                0xd84440
                            } else {
                                0xf8e0c8
                            }),
                            c(0x4c1820),
                            0.12 + 0.2 * (x * 0.4).sin().abs() + (x - 40.0) * 0.003,
                        )
                    },
                    |_| {},
                );
            }
        }
    }
}

/// What the years have done; and it is all to the good.
fn years(p: &mut Paint, l: &Look) {
    let skin = l.skin;
    let (ex, ew, eh, down, _) = l.eye;
    let (nl, nw, my, mw, up) = (l.nose.0, l.nose.2, l.mouth.0, l.mouth.1, l.mouth.2);
    let a = l.age;
    for s in [-1.0f32, 1.0] {
        let line = |p: &mut Paint, v: &[V], w: f32, k: f32| {
            let v = curve(v, false);
            p.stroke(&v, |t| w * (t * PI).sin() + 0.2, skin.deep, k * a);
            p.stroke(
                &v.iter()
                    .map(|q| (q.0 - s * 0.2, q.1 + 1.1))
                    .collect::<Vec<V>>(),
                |t| w * 0.8 * (t * PI).sin(),
                skin.high,
                0.28 * k * a,
            );
        };
        // she has laughed a good deal, for one so strict
        line(
            p,
            &[
                (s * (nw + 1.4), nl - 2.0),
                (s * (mw * 0.9 + 3.0), (nl + my) * 0.5),
                (s * (mw + 4.0), my - up + 2.0),
            ],
            1.3,
            0.55,
        );
        for d in [-1.0f32, 0.0, 1.0] {
            line(
                p,
                &[
                    (s * (ex + ew + 1.4), down + 0.6 + d),
                    (s * (ex + ew + 3.6), down + 0.8 + d * 2.2),
                    (s * (ex + ew + 5.4), down + 0.4 + d * 3.6),
                ],
                0.8,
                0.6,
            );
        }
        line(
            p,
            &[
                (s * (ex - ew * 0.7), eh + 2.4),
                (s * ex, eh + 4.4),
                (s * (ex + ew * 0.8), eh + 2.6),
            ],
            0.9,
            0.42,
        );
        line(
            p,
            &[
                (s * (mw + 7.6), my - 5.0),
                (s * (mw + 9.0), my),
                (s * (mw + 7.0), my + 5.0),
            ],
            0.8,
            0.3,
        );
    }
    if a > 0.6 {
        for k in 0..3 {
            let y = -17.6 - k as f32 * 4.0;
            let w = 13.0 - k as f32 * 2.4;
            p.stroke(
                &curve(
                    &[
                        (-w, y + 0.8),
                        (-w * 0.4, y - 0.8),
                        (0.6, y),
                        (w * 0.5, y - 0.8),
                        (w, y + 0.8),
                    ],
                    false,
                ),
                |t| 0.9 * (t * PI).sin(),
                skin.deep,
                0.4 * a,
            );
        }
    }
}

pub(super) fn worn(p: &mut Paint, l: &Look) {
    let (w, t) = (l.shape[3].0, l.turn);
    if l.age > 0.0 {
        p.bones = Some(Bones {
            long: 1.0,
            wide: 1.0,
            jaw: 1.0,
            turn: t,
        });
        years(p, l);
        p.bones = None;
    }
    if l.hair != Hair::Bald {
        super::elves::hair_before(p, l);
    }
    // ears, round
    for s in [-1.0f32, 1.0] {
        let x = l.shape[4].0 - 1.0;
        let q = |a: f32, b: f32| (s * (x + a), b);
        p.on(
            &curve(
                &[
                    q(-2.0, -5.0),
                    q(2.6, -7.6),
                    q(5.4, -3.6),
                    q(4.6, 3.6),
                    q(2.4, 9.0),
                    q(-0.4, 11.6),
                    q(-2.4, 8.0),
                ],
                true,
            ),
            |px, y| mix(c(l.skin.lit), c(l.skin.dark), 0.34 + px * 0.012 + y * 0.014),
            |p| {
                p.stroke(
                    &curve(
                        &[q(1.0, -4.4), q(3.0, -2.4), q(2.0, 3.0), q(0.4, 5.0)],
                        false,
                    ),
                    |_| 1.4,
                    l.skin.dark,
                    0.7,
                );
            },
        );
    }
    let nose = |s: f32| (s * l.nose.2 * 0.84 + t * 0.84, l.nose.0 - 2.2);
    let bindi = |p: &mut Paint, r: f32| p.bead(t * 0.96, -10.0, r, 0x7c0814, 0xd81c30, 0xff7068);
    let ear = |s: f32| (s * (l.shape[4].0 + 0.6), 12.0);
    match l.trade {
        Trade::Steps => {
            // white; and jasmine. She says that it is for the pupils
            for k in 0..15 {
                let a = PI * (0.04 + 0.92 * k as f32 / 14.0);
                jasmine(p, (a.cos() * (w + 3.4), -20.0 - a.sin() * 28.0), 4.6, k);
            }
            p.stroke(
                &[(t * 0.8, -32.0), (t * 0.4, -40.0)],
                |_| 1.8,
                0xc02430,
                0.95,
            );
            bindi(p, 3.4);
            for s in [-1.0f32, 1.0] {
                p.gold(nose(s).0, nose(s).1, 1.3);
                let e = ear(s);
                p.gold(e.0, e.1, 3.6);
                p.bead(e.0, e.1, 2.0, 0x700c1c, 0xd82c40, 0xffb0b0);
            }
        }
        Trade::Dance => {
            // half a ring of jasmine; the sun on the one side, and the moon on the other
            for row in 0..2 {
                for k in 0..17 {
                    let a = PI * (0.02 + 0.96 * k as f32 / 16.0);
                    let r = row as f32 * 5.2;
                    jasmine(
                        p,
                        (a.cos() * (w + 5.4 + r), -19.0 - a.sin() * (31.0 + r)),
                        4.4,
                        k + row * 5,
                    );
                }
            }
            for s in [-1.0f32, 1.0] {
                let v = curve(
                    &[
                        (t * 0.8, -33.0),
                        (s * 9.0 + t * 0.5, -29.0),
                        (s * (w - 5.0), -20.0),
                        (s * (w + 0.4), -8.0),
                    ],
                    false,
                );
                p.stroke(&v, |_| 3.0, 0x7c4410, 0.9);
                p.chain(&v, 3.2, |p, q, k| {
                    if k % 3 == 0 {
                        p.pearl(q.0, q.1, 1.6)
                    } else {
                        p.gold(q.0, q.1, 1.5)
                    }
                });
            }
            p.gold(-13.0, -36.0, 5.0);
            p.bead(-13.0, -36.0, 2.8, 0x700c1c, 0xe03048, 0xffb0b0);
            let moon: Vec<V> = (0..=12)
                .map(|k| {
                    let a = 0.5 + k as f32 / 12.0 * 4.2;
                    (13.0 + a.cos() * 4.4, -36.0 + a.sin() * 4.4)
                })
                .collect();
            p.stroke(&moon, |t| 0.6 + 3.4 * (t * PI).sin(), 0x7c4410, 1.0);
            p.stroke(&moon, |t| 0.3 + 2.4 * (t * PI).sin(), 0xfcd868, 1.0);
            p.pearl(14.4, -36.6, 1.7);
            let m = |k: f32| (t * (0.8 + 0.12 * k), -40.0 + k * 20.0);
            p.chain(&[m(0.0), m(1.0)], 3.0, |p, q, _| p.gold(q.0, q.1, 1.5));
            p.gold(m(1.0).0, m(1.0).1, 4.2);
            p.bead(m(1.0).0, m(1.0).1, 2.4, 0x044834, 0x20b080, 0xd0fff0);
            p.pearl(m(1.0).0, m(1.0).1 + 5.0, 1.5);
            bindi(p, 1.9);
            let n = nose(-1.0);
            p.gold(n.0, n.1, 1.3);
            for s in [-1.0f32, 1.0] {
                let e = ear(s);
                p.gold(e.0, e.1 - 1.0, 3.2);
                p.bead(e.0, e.1 - 1.0, 1.7, 0x700c1c, 0xe03048, 0xffb0b0);
                // like a bell; it is one
                p.fill(
                    &curve(
                        &[
                            (e.0 - 4.6, e.1 + 9.0),
                            (e.0 - 3.4, e.1 + 4.4),
                            (e.0, e.1 + 2.0),
                            (e.0 + 3.4, e.1 + 4.4),
                            (e.0 + 4.6, e.1 + 9.0),
                        ],
                        true,
                    ),
                    |x, _| mix(c(0xfff0a0), c(0x8c5414), 0.4 + (x - e.0) * 0.09),
                );
                for k in -2..=2 {
                    p.pearl(e.0 + k as f32 * 2.1, e.1 + 10.4, 1.2);
                }
            }
        }
        Trade::Garland => {
            for k in 0..9 {
                // (one has to put them somewhere)
                let a = PI * (0.5 + 0.44 * k as f32 / 8.0);
                let q = (a.cos() * (w + 4.0), -18.0 - a.sin() * 30.0);
                if k % 3 == 1 {
                    jasmine(p, q, 4.8, k)
                } else {
                    marigold(p, q, 6.0, k % 2 == 0)
                }
            }
            p.stroke(
                &[(t * 0.8, -31.0), (t * 0.4, -40.0)],
                |_| 2.0,
                0xd02430,
                0.95,
            );
            bindi(p, 2.8);
            // a ring in her nose, large
            let n = nose(-1.0);
            let ring: Vec<V> = (0..=16)
                .map(|k| {
                    let a = k as f32 / 16.0 * TAU;
                    (n.0 - 0.8 + a.cos() * 3.4, n.1 + 3.0 + a.sin() * 3.6)
                })
                .collect();
            p.stroke(&ring, |_| 1.7, 0x7c4410, 0.9);
            p.stroke(&ring, |_| 0.9, 0xffe078, 1.0);
            p.bead(n.0 - 1.4, n.1 + 6.6, 1.3, 0x700c1c, 0xe03048, 0xffb0b0);
            for s in [-1.0f32, 1.0] {
                let e = ear(s);
                let hoop: Vec<V> = (0..=16)
                    .map(|k| {
                        let a = k as f32 / 16.0 * TAU;
                        (e.0 + a.cos() * 4.6, e.1 + 5.0 + a.sin() * 5.6)
                    })
                    .collect();
                p.stroke(&hoop, |_| 2.6, 0x7c4410, 1.0);
                p.stroke(&hoop, |_| 1.5, 0xf8cc58, 1.0);
            }
        }
        _ => {
            // wound round, wet, at four in the morning; it dries as it likes
            let roll = |p: &mut Paint, v: &[V], w: f32| {
                let v = curve(v, false);
                p.stroke(&v, |t| w * (0.55 + 0.5 * (t * PI).sin()), 0x8c7c7c, 1.0);
                p.stroke(
                    &v.iter().map(|q| (q.0 - 0.6, q.1 - 0.8)).collect::<Vec<V>>(),
                    |t| w * 0.8 * (0.55 + 0.5 * (t * PI).sin()),
                    0xe4d8c8,
                    1.0,
                );
                p.stroke(
                    &v.iter()
                        .map(|q| (q.0 - 1.0, q.1 - w * 0.22))
                        .collect::<Vec<V>>(),
                    |t| w * 0.34 * (t * PI).sin(),
                    0xffffff,
                    0.95,
                );
            };
            for s in [-1.0f32, 1.0] {
                for k in 0..7 {
                    let y = -16.0 + k as f32 * 2.6;
                    p.stroke(
                        &[(s * (w - 1.6), y), (s * (w + 2.0), y + 2.4)],
                        |_| 1.7,
                        l.hue[k % 3],
                        0.95,
                    );
                }
            }
            p.fill(
                &curve(
                    &[
                        (-w - 2.0, -20.0),
                        (-w - 1.0, -38.0),
                        (-10.0, -51.0),
                        (10.0, -51.0),
                        (w + 1.0, -38.0),
                        (w + 2.0, -20.0),
                        (0.0, -27.0),
                    ],
                    true,
                ),
                |x, _| mix(c(0xf0e8d8), c(0x94848c), 0.4 + x * 0.014),
            );
            roll(
                p,
                &[(-20.0, -42.0), (-4.0, -52.0), (16.0, -48.0), (24.0, -38.0)],
                10.0,
            );
            roll(
                p,
                &[
                    (-w - 1.0, -34.0),
                    (-10.0, -46.0),
                    (12.0, -43.0),
                    (w + 2.0, -28.0),
                ],
                10.0,
            );
            roll(
                p,
                &[
                    (w + 3.0, -36.0),
                    (10.0, -41.0),
                    (-12.0, -34.0),
                    (-w - 3.0, -21.0),
                ],
                11.0,
            );
            roll(
                p,
                &[
                    (-w - 3.0, -28.0),
                    (-10.0, -31.0),
                    (10.0, -28.6),
                    (w + 3.4, -19.0),
                ],
                10.0,
            );
            // a moustache: it has had thirty years on the river
            let (mx, my) = (t * 0.8, l.mouth.0 - 3.6);
            for s in [-1.0f32, 1.0] {
                for k in 0..15 {
                    let u = k as f32 / 14.0;
                    let x = mx + s * (0.6 + u * 8.0);
                    p.stroke(
                        &curve(
                            &[
                                (x, my - 1.8 + u * 0.8),
                                (x + s * 3.4, my + 1.0 + u),
                                (x + s * (6.0 + u * 3.0), my + 3.6 + u * 0.6),
                            ],
                            false,
                        ),
                        |t| 1.8 * (1.0 - t) + 0.3,
                        l.hue[[1, 2, 0, 2][k % 4]],
                        0.95,
                    );
                }
            }
            for k in 0..90 {
                // and the rest of it, since Tuesday
                let r = |q: f32| noise(k as f32, q);
                let (x, y) = ((r(321.0) - 0.5) * 38.0, my + 5.0 + r(322.0) * 14.0);
                if y < l.shape[8].1 - 1.0 - (x * 0.11).powi(2) * 2.0
                    && !(x.abs() < l.mouth.1 && y < l.mouth.0 + 4.0)
                {
                    p.soft(x + t * 0.6, y, 0.7, 0.9, 0.0, 0xe0d8d4, 0.75);
                }
            }
            p.gold(ear(-1.0).0, ear(-1.0).1, 1.8);
        }
    }
}
