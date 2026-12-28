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

/// Revati Joshi, who sleeps very badly, and would not change it.
pub(super) const REVATI: Look = Look {
    trade: Trade::Dial,
    skin: Skin {
        deep: 0x5c3020,
        dark: 0x9c6844,
        mid: 0xc89464,
        lit: 0xe8bc88,
        high: 0xffe4b8,
        blush: 0xcc7454,
    },
    shape: [
        (0.0, -40.0),
        (12.6, -38.4),
        (21.0, -26.0),
        (23.2, -10.0),
        (23.0, 4.0),
        (19.8, 17.0),
        (13.4, 30.0),
        (6.0, 39.4),
        (0.0, 41.2),
    ],
    turn: 4.4,
    tilt: 0.03,
    eye: (11.7, 7.8, 3.7, -0.2, 2.4),
    iris: (0x20100a, 0x885028),
    lash: 0.8,
    brow: (-11.4, 2.0, 0.8, 2.1),
    brow_col: 0x1c1012,
    nose: (17.4, 1.9, 5.0, 2.8, 0.0),
    mouth: (26.4, 6.8, 0.0, 2.1, 3.0, 0.0),
    lips: [0xb8645c, 0x7c383c, 0x944848],
    age: 0.2,
    worn: 0.4,
    freckles: false,
    hair: Hair::Oiled,
    hue: [0x100a10, 0x2c2024, 0x806c74],
    beard: 0,
};
/// Govind the drummer. Weddings. It is all weddings, now.
pub(super) const GOVIND: Look = Look {
    trade: Trade::Drums,
    skin: Skin {
        deep: 0x38190f,
        dark: 0x6c3c26,
        mid: 0x985e3c,
        lit: 0xc08656,
        high: 0xf0bc84,
        blush: 0xb05840,
    },
    shape: [
        (0.0, -38.0),
        (15.4, -36.0),
        (24.4, -24.0),
        (26.4, -8.0),
        (27.0, 6.0),
        (25.4, 18.4),
        (19.0, 30.0),
        (10.4, 37.6),
        (0.0, 39.2),
    ],
    turn: -4.0,
    tilt: -0.08,
    eye: (12.6, 7.5, 3.5, 0.5, 2.2),
    iris: (0x180c08, 0x70401c),
    lash: 0.35,
    brow: (-10.4, 2.6, 1.2, 3.4),
    brow_col: 0x140c0c,
    nose: (16.6, 2.8, 6.8, 4.0, 0.0),
    mouth: (26.8, 10.2, 2.4, 2.0, 3.2, 0.0),
    lips: [0xb0604c, 0x6c302c, 0x84403a],
    age: 0.3,
    worn: 0.0,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x100a0c, 0x2c2224, 0x7c6c6c],
    beard: 0,
};
/// Old Mohan. He has been a king for thirty years, and his feet hurt.
pub(super) const MOHAN: Look = Look {
    trade: Trade::Stage,
    skin: Skin {
        deep: 0x54301f,
        dark: 0x8c5a3c,
        mid: 0xb88258,
        lit: 0xdcac7c,
        high: 0xfcdcb0,
        blush: 0xd06048,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.0),
        (21.6, -26.0),
        (24.0, -9.0),
        (23.4, 5.0),
        (20.8, 19.0),
        (15.0, 32.0),
        (7.8, 41.6),
        (0.0, 43.4),
    ],
    turn: 4.0,
    tilt: -0.05,
    eye: (11.8, 7.6, 3.0, 1.5, 3.4),
    iris: (0x1c100c, 0x7c4c28),
    lash: 0.4,
    brow: (-11.6, 3.8, 3.0, 2.8),
    brow_col: 0x30201c,
    nose: (19.0, 2.6, 6.2, 3.7, 0.0),
    mouth: (29.4, 8.4, -0.2, 1.6, 2.8, 0.0),
    lips: [0xc05848, 0x7c2c2c, 0x983c38],
    age: 0.9,
    worn: 0.3,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x9c948c, 0xdcd4c8, 0xffffff],
    beard: 0,
};
/// Mallappa the stone-cutter. Stand out of his light; not that it matters.
pub(super) const MALLAPPA: Look = Look {
    trade: Trade::Stone,
    skin: Skin {
        deep: 0x30180f,
        dark: 0x5c3422,
        mid: 0x865236,
        lit: 0xb0784e,
        high: 0xe4b07c,
        blush: 0xa05038,
    },
    shape: [
        (0.0, -39.0),
        (15.0, -37.0),
        (23.8, -25.0),
        (25.8, -9.0),
        (25.8, 5.0),
        (24.0, 19.0),
        (18.0, 31.0),
        (9.8, 39.4),
        (0.0, 41.0),
    ],
    turn: -4.6,
    tilt: 0.1,
    eye: (12.2, 7.3, 2.9, 0.8, 2.8),
    iris: (0x4c646c, 0x94b0b4),
    lash: 0.3,
    brow: (-9.6, 2.8, 2.0, 3.6),
    brow_col: 0xc8c0b8,
    nose: (17.6, 3.0, 7.4, 4.4, 0.0),
    mouth: (27.6, 9.4, 1.6, 1.6, 2.7, 0.0),
    lips: [0xa46450, 0x6c382c, 0x804838],
    age: 0.9,
    worn: 0.0,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x8c847c, 0xd4ccc4, 0xffffff],
    beard: 0,
};
/// Begum Noor, who danced here for twenty years, and counts the lamp-oil.
pub(super) const NOOR: Look = Look {
    trade: Trade::Mirrors,
    skin: Skin {
        deep: 0x6c3828,
        dark: 0xac7450,
        mid: 0xd8a074,
        lit: 0xf4c89c,
        high: 0xffecc8,
        blush: 0xd87058,
    },
    shape: [
        (0.0, -38.0),
        (15.0, -36.4),
        (23.6, -24.0),
        (25.4, -8.0),
        (26.0, 5.0),
        (24.0, 17.0),
        (17.4, 28.4),
        (8.4, 36.0),
        (0.0, 37.8),
    ],
    turn: -4.6,
    tilt: 0.06,
    eye: (12.5, 8.4, 3.6, -0.4, 3.4),
    iris: (0x28401c, 0x9cb058),
    lash: 1.0,
    brow: (-11.2, 3.6, 0.8, 2.0),
    brow_col: 0x3c2820,
    nose: (16.0, 2.2, 5.6, 3.3, 0.0),
    mouth: (24.8, 8.8, 1.8, 2.3, 3.4, 1.6),
    lips: [0xc84850, 0x842434, 0xa0343c],
    age: 0.55,
    worn: 0.0,
    freckles: false,
    hair: Hair::Up,
    hue: [0x3c3034, 0x7c6c70, 0xe8dce0],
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
        Trade::Dial => down(0x58a8e0, 0xf4ecc8, 120.0),
        Trade::Drums => down(0x5c2c3c, 0xa8583c, 150.0),
        Trade::Stage => down(0x4c0c20, 0x98202c, 140.0),
        Trade::Stone => down(0xf0c890, 0xd8a47c, 120.0),
        Trade::Mirrors => down(0x301040, 0x7c2454, 150.0),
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
pub(super) fn jasmine(p: &mut Paint, (x, y): V, r: f32, k: usize) {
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
pub(super) fn column(p: &mut Paint, x: f32, w: f32, dk: u32, lt: u32) {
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
pub(super) fn lamp(p: &mut Paint, x: f32, y: f32) {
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
        Trade::Dial => {
            p.glow(22.0, 24.0, 70.0, 0xffffc8, 0.7);
            p.soft(22.0, 24.0, 12.0, 12.0, 0.0, 0xffffff, 1.0);
            // a stair that does not go anywhere; and the hours, either side
            for (r, a, b) in [(74.0f32, 0xe89c70, 0x9c5444), (62.0, 0xf8ecd8, 0xc8a898)] {
                let v: Vec<V> = (0..=20)
                    .map(|k| {
                        let a = PI * (0.02 + 0.5 * k as f32 / 20.0);
                        (62.0 - a.cos() * r, 76.0 + a.sin() * r)
                    })
                    .chain([(62.0, 76.0)])
                    .collect();
                p.fill(&v, |x, _| mix(c(a), c(b), x / 70.0));
            }
            for k in 0..22 {
                let a = PI * (0.02 + 0.5 * k as f32 / 22.0);
                let r = if k % 4 == 0 { 51.0 } else { 57.0 };
                p.stroke(
                    &[
                        (62.0 - a.cos() * 62.0, 76.0 + a.sin() * 62.0),
                        (62.0 - a.cos() * r, 76.0 + a.sin() * r),
                    ],
                    |_| 0.9,
                    0x5c3038,
                    1.0,
                );
            }
            p.fill(&[(60.0, 190.0), (150.0, 6.0), (150.0, 190.0)], |x, y| {
                mix(
                    c(0xf0a878),
                    c(0x9c5848),
                    0.2 + (x - 60.0) * 0.006 + (y - 60.0) * 0.001,
                )
            });
            for k in 0..24 {
                let u = k as f32 / 24.0;
                let (x, y) = (150.0 - 90.0 * u, 6.0 + 184.0 * u);
                p.fill(
                    &[(x, y), (x + 5.0, y), (x + 5.0, y + 7.8), (x - 3.8, y + 7.8)],
                    |_, _| c(if k % 2 == 0 { 0xfff0d0 } else { 0xd89880 }),
                );
            }
            for (x, y) in [(136.0f32, 66.0f32), (139.0, 116.0)] {
                p.fill(
                    &curve(
                        &[
                            (x - 6.0, y + 22.0),
                            (x - 6.0, y + 6.0),
                            (x, y - 2.0),
                            (x + 6.0, y + 6.0),
                            (x + 6.0, y + 22.0),
                        ],
                        true,
                    ),
                    |_, _| c(0x5c2c38),
                );
            }
        }
        Trade::Drums => {
            let drum = |p: &mut Paint, x: f32, y: f32, r: f32, a: u32, b: u32| {
                p.fill(
                    &curve(
                        &[
                            (x - r, y),
                            (x - r * 1.08, y + r * 0.7),
                            (x - r * 0.6, y + r * 1.6),
                            (x + r * 0.6, y + r * 1.6),
                            (x + r * 1.08, y + r * 0.7),
                            (x + r, y),
                        ],
                        true,
                    ),
                    |px, _| mix(c(a), c(b), 0.2 + (px - x + r) / r * 0.42),
                );
                for k in 0..9 {
                    let u = k as f32 / 8.0 * 2.0 - 1.0;
                    p.stroke(
                        &[
                            (x + u * r, y + r * 0.2),
                            (x + (u + 0.12) * r * 0.96, y + r * 0.8),
                            (x + u * r * 0.6, y + r * 1.5),
                        ],
                        |_| 1.1,
                        0xf8e4b8,
                        0.8,
                    );
                }
                let e = |q: f32| {
                    (0..24)
                        .map(|k| {
                            let a = k as f32 / 24.0 * TAU;
                            (x + a.cos() * r * q, y + a.sin() * r * 0.36 * q)
                        })
                        .collect::<Vec<V>>()
                };
                p.fill(&e(1.06), |_, _| c(0x7c4424));
                p.fill(&e(0.94), |px, _| {
                    mix(c(0xfff4d8), c(0xc89c70), 0.4 + (px - x) / r * 0.3)
                });
                p.fill(&e(0.42), |_, _| c(0x2c1818));
            };
            // the largest, at the back, with a cloth on it. It is for when he eats the sun
            p.fill(
                &curve(
                    &[
                        (92.0, 190.0),
                        (94.0, 74.0),
                        (100.0, 46.0),
                        (124.0, 34.0),
                        (154.0, 38.0),
                        (156.0, 190.0),
                    ],
                    true,
                ),
                |x, y| {
                    let f = ((x * 0.42 + (y * 0.03).sin() * 3.0).sin() * 0.5 + 0.5)
                        * ease(40.0, 90.0, y);
                    mix(
                        c(0xe8d8c0),
                        c(0x7c5468),
                        0.15 + 0.5 * f + (x - 92.0) * 0.003,
                    )
                },
            );
            p.stroke(
                &curve(
                    &[(94.0, 76.0), (110.0, 84.0), (130.0, 86.0), (154.0, 80.0)],
                    false,
                ),
                |_| 1.4,
                0xa88078,
                0.8,
            );
            for (x, y) in [
                (112.0f32, 52.0f32),
                (136.0, 48.0),
                (124.0, 68.0),
                (146.0, 68.0),
                (104.0, 72.0),
            ] {
                for k in 0..5 {
                    let a = k as f32 / 5.0 * TAU;
                    p.soft(
                        x + a.cos() * 2.6,
                        y + a.sin() * 2.2,
                        1.6,
                        1.6,
                        0.0,
                        0xc84838,
                        0.8,
                    );
                }
            }
            drum(p, 18.0, 34.0, 18.0, 0xf07848, 0x7c2028);
            drum(p, 16.0, 88.0, 20.0, 0x58b0a0, 0x1c4c54);
            slab(p, (0.0, 64.0, 44.0, 4.0), 0xd89458, 0x6c3828);
            slab(p, (0.0, 121.0, 44.0, 4.0), 0xd89458, 0x6c3828);
        }
        Trade::Stage => {
            // the clouds are done in distemper; and the moon wants a nail
            p.fill(
                &[(20.0, 0.0), (130.0, 0.0), (130.0, 190.0), (20.0, 190.0)],
                |x, y| {
                    mix(
                        c(0x4c78b8),
                        c(0xf4c8a0),
                        ease(0.0, 130.0, y) + 0.03 * (x * 0.9).sin(),
                    )
                },
            );
            for (x, y, r) in [
                (34.0f32, 74.0f32, 10.0f32),
                (46.0, 70.0, 12.0),
                (28.0, 20.0, 9.0),
                (118.0, 88.0, 12.0),
                (106.0, 92.0, 9.0),
                (40.0, 18.0, 8.0),
            ] {
                p.soft(x, y + 1.6, r * 1.1, r * 0.76, 0.0, 0xa8a0c0, 1.0);
                p.soft(x, y, r, r * 0.66, 0.0, 0xfffaf0, 1.0);
                p.soft(x, y, r, r * 0.66, 0.0, 0xfffaf0, 0.8);
            }
            p.stroke(&[(112.0, 0.0), (112.0, 24.0)], |_| 0.8, 0x3c2c34, 1.0);
            p.fill(
                &(0..24)
                    .map(|k| {
                        let a = k as f32 / 24.0 * TAU;
                        (112.0 + a.cos() * 10.0, 34.0 + a.sin() * 10.0)
                    })
                    .collect::<Vec<V>>(),
                |x, y| mix(c(0xfff8d0), c(0xd8b468), 0.3 + (x + y - 146.0) * 0.03),
            );
            for (x0, x1, d) in [(-2.0f32, 26.0f32, 1.0f32), (152.0, 124.0, -1.0)] {
                p.fill(
                    &curve(
                        &[
                            (x0, -4.0),
                            (x1 + d * 8.0, -4.0),
                            (x1 + d * 4.0, 40.0),
                            (x1 - d * 8.0, 92.0),
                            (x1, 190.0),
                            (x0, 190.0),
                        ],
                        true,
                    ),
                    |x, y| {
                        mix(
                            c(0xf05048),
                            c(0x5c0c20),
                            0.45 + 0.42 * ((x - x0) * d * (0.62 - y * 0.0008) + y * 0.01).sin(),
                        )
                    },
                );
                p.stroke(&[(x0, 90.0), (x1 - d * 7.0, 94.0)], |_| 3.4, 0xf0c050, 1.0);
                p.bead(x1 - d * 10.0, 101.0, 3.4, 0x8c5414, 0xf0c050, 0xfff4b0);
            }
            for k in 0..9 {
                let x = k as f32 * 18.6;
                p.fill(
                    &curve(
                        &[
                            (x - 9.6, -4.0),
                            (x + 9.6, -4.0),
                            (x + 9.0, 7.0),
                            (x, 14.0),
                            (x - 9.0, 7.0),
                        ],
                        true,
                    ),
                    |px, _| mix(c(0xf05c50), c(0x7c1424), 0.4 + 0.3 * ((px - x) * 0.7).sin()),
                );
                p.stroke(
                    &curve(&[(x - 9.0, 7.0), (x, 14.0), (x + 9.0, 7.0)], false),
                    |_| 1.8,
                    0xf0c050,
                    1.0,
                );
            }
        }
        Trade::Stone => {
            hills(
                p,
                &[(0.0, 92.0), (40.0, 86.0), (90.0, 92.0), (150.0, 84.0)],
                0xc88c68,
                0x9c6450,
            );
            // his aunt. She does not care for company
            p.fill(
                &curve(
                    &[
                        (108.0, 190.0),
                        (105.0, 116.0),
                        (111.0, 78.0),
                        (113.0, 48.0),
                        (125.0, 33.0),
                        (138.0, 46.0),
                        (140.0, 76.0),
                        (149.0, 116.0),
                        (150.0, 190.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0x9c84b0),
                        c(0x3c2c54),
                        0.36 + 0.3 * ((x - 126.0) * 0.32 + (y * 0.05).sin() * 1.4).sin()
                            + (x - 126.0) * 0.012,
                    )
                },
            );
            p.stroke(
                &curve(
                    &[(116.0, 62.0), (120.0, 74.0), (130.0, 75.0), (136.0, 62.0)],
                    false,
                ),
                |_| 1.4,
                0xd0bcd8,
                0.7,
            );
            // (one can see a hand. It is a very good hand)
            p.stroke(
                &curve(&[(143.0, 92.0), (147.0, 78.0), (143.0, 66.0)], false),
                |t| 3.6 - 1.4 * t,
                0xd8d0c8,
                1.0,
            );
            for k in 0..3 {
                p.stroke(
                    &[(143.4, 67.0), (139.6 + k as f32 * 3.0, 58.0)],
                    |t| 1.6 - 0.8 * t,
                    0xe8e0d8,
                    1.0,
                );
            }
            // elephants; they have eyelashes
            let tusker = |p: &mut Paint, x: f32, y: f32, r: f32| {
                let q = |a: f32, b: f32| (x + a * r, y + b * r);
                let st = |px: f32, py: f32| {
                    mix(
                        c(0xf0e4d4),
                        c(0x847470),
                        0.3 + (px - x) / r * 0.016 + (py - y) / r * 0.02,
                    )
                };
                for a in [-10.0f32, 4.0] {
                    p.fill(
                        &[q(a, 4.0), q(a + 7.0, 4.0), q(a + 7.0, 18.0), q(a, 18.0)],
                        st,
                    );
                }
                p.fill(
                    &curve(
                        &[
                            q(-13.0, 8.0),
                            q(-14.0, -4.0),
                            q(-6.0, -12.0),
                            q(6.0, -10.0),
                            q(13.0, 0.0),
                            q(12.0, 9.0),
                        ],
                        true,
                    ),
                    st,
                );
                p.fill(
                    &curve(
                        &[
                            q(4.0, -12.0),
                            q(12.0, -18.0),
                            q(20.0, -13.0),
                            q(22.0, -4.0),
                            q(23.0, 6.0),
                            q(28.0, 9.0),
                            q(26.0, 13.0),
                            q(19.0, 11.0),
                            q(16.0, 2.0),
                            q(8.0, 0.0),
                        ],
                        true,
                    ),
                    st,
                );
                p.fill(
                    &curve(
                        &[
                            q(3.0, -12.0),
                            q(9.0, -14.0),
                            q(13.0, -6.0),
                            q(8.0, 3.0),
                            q(3.0, -2.0),
                        ],
                        true,
                    ),
                    |_, _| c(0xb8a8a0),
                );
                p.soft(
                    q(16.0, -9.0).0,
                    q(16.0, -9.0).1,
                    1.0 * r,
                    1.0 * r,
                    0.0,
                    0x3c2c30,
                    1.0,
                );
                p.stroke(&[q(14.4, -11.0), q(18.0, -11.4)], |_| 0.8, 0x3c2c30, 1.0);
            };
            slab(p, (0.0, 70.0, 42.0, 5.0), 0xa87850, 0x5c3c34);
            slab(p, (0.0, 116.0, 42.0, 5.0), 0xa87850, 0x5c3c34);
            tusker(p, 12.0, 56.0, 0.78);
            tusker(p, 13.0, 101.0, 0.84);
            tusker(p, 12.0, 146.0, 0.96);
            slab(p, (0.0, 28.0, 36.0, 4.0), 0xa87850, 0x5c3c34);
            for (x, h) in [(6.0f32, 17.0f32), (15.0, 21.0), (24.0, 15.0)] {
                p.stroke(&[(x, 27.0), (x, 27.0 - h)], |_| 3.6, 0x7c848c, 1.0);
                p.stroke(
                    &[(x - 0.8, 27.0), (x - 0.8, 27.0 - h)],
                    |_| 1.2,
                    0xe0e8ec,
                    1.0,
                );
            }
        }
        Trade::Mirrors => {
            // ten thousand of them; and in every one, a lamp
            for j in 0..11 {
                for k in 0..9 {
                    let (x, y) = (
                        k as f32 * 19.0 + (j % 2) as f32 * 9.5 - 2.0,
                        j as f32 * 13.0 + 3.0,
                    );
                    let r = 6.6;
                    p.fill(
                        &[(x, y - r * 1.1), (x + r, y), (x, y + r * 1.1), (x - r, y)],
                        |_, _| c(0xd8a048),
                    );
                    let g = noise(k as f32, j as f32 + 331.0);
                    let (a, b) = [
                        (0xf8fcff, 0x7890c0),
                        (0xffe0e8, 0xa04878),
                        (0xe0f0ff, 0x4c5090),
                        (0xfff4d0, 0xb87c5c),
                    ][(g * 3.99) as usize];
                    p.fill(
                        &[
                            (x, y - r * 0.8),
                            (x + r * 0.74, y),
                            (x, y + r * 0.8),
                            (x - r * 0.74, y),
                        ],
                        |px, py| mix(c(a), c(b), ease(-3.0, 3.6, (px - x) + (py - y))),
                    );
                    if g > 0.6 {
                        p.soft(x + 0.6, y + 0.6, 1.3, 2.0, 0.0, 0xffb838, 1.0);
                        p.soft(x + 0.6, y + 1.0, 0.7, 1.0, 0.0, 0xffffe0, 1.0);
                    }
                }
            }
            for x in [16.0f32, 134.0] {
                p.stroke(&[(x, 0.0), (x, 40.0)], |_| 1.0, 0x5c3010, 1.0);
                p.glow(x, 52.0, 30.0, 0xffc060, 0.6);
                p.fill(
                    &curve(
                        &[
                            (x - 5.0, 41.0),
                            (x + 5.0, 41.0),
                            (x + 9.0, 51.0),
                            (x + 5.0, 62.0),
                            (x, 67.0),
                            (x - 5.0, 62.0),
                            (x - 9.0, 51.0),
                        ],
                        true,
                    ),
                    |px, y| {
                        if ((px - x).abs() - 4.6).abs() < 0.8 || (y - 51.0).abs() < 0.9 {
                            c(0x8c5414)
                        } else {
                            mix(c(0xfffce0), c(0xf08c38), (px - x).hypot(y - 52.0) / 13.0)
                        }
                    },
                );
                p.gold(x, 69.0, 2.0);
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
        Trade::Dial => {
            p.on(&bodice(1.0), silk(0x5c3430, 0xe8c8a0), |_| {});
            p.stroke(&curve(&q5(1.0), false), |_| 1.8, 0x2c5a7c, 1.0);
            drape(p, 0x143450, 0x4c8cb8, 0xf4ecd8, 0xb8dcf0);
            // a small glass, smoked, on a cord: for the sun
            p.stroke(
                &curve(&[(60.0, 139.0), (64.0, 154.0), (70.0, 162.0)], false),
                |_| 1.0,
                0x3c2820,
                1.0,
            );
            p.bead(71.0, 165.0, 5.4, 0x7c5010, 0xf0c860, 0xfff4c0);
            p.bead(71.0, 165.0, 3.8, 0x140c14, 0x3c3440, 0xa8a0b0);
        }
        Trade::Drums => {
            p.on(&bodice(12.0), silk(0x7c2418, 0xf08048), |p| {
                for x in [58.0f32, 95.0] {
                    p.stroke(
                        &[(x, 140.0), (76.0 + (x - 76.0) * 0.4, 166.0), (76.0, 200.0)],
                        |_| 2.0,
                        0xf8d070,
                        0.9,
                    );
                }
            });
            p.stroke(&curve(&q5(12.0), false), |_| 3.4, 0x7c1c20, 1.0);
            p.stroke(&curve(&q5(12.0), false), |_| 1.8, 0xf8d070, 1.0);
            // the strap of it. He does not take it off to eat
            let v = [(36.0, 148.0), (62.0, 172.0), (84.0, 200.0)];
            p.stroke(&v, |_| 8.0, 0x4c2814, 1.0);
            p.stroke(&v, |_| 6.0, 0xb8743c, 1.0);
            p.chain(&v, 5.0, |p, q, _| p.gold(q.0, q.1, 1.2));
        }
        Trade::Stage => {
            p.on(&bodice(4.0), silk(0x182c5c, 0x6c94d8), |p| {
                for k in 0..26 {
                    let (x, y) = (
                        6.0 + (k % 9) as f32 * 17.0 + (k / 9) as f32 * 7.0,
                        156.0 + (k / 9) as f32 * 11.0,
                    );
                    star(p, (x, y), 3.4, 0xf8d880);
                }
            });
            // ermine; it is rabbit. It is cotton. There are spots on it
            for v in [
                [
                    (58.0, 137.0),
                    (36.0, 145.0),
                    (18.0, 157.0),
                    (26.0, 171.0),
                    (50.0, 163.0),
                    (72.0, 176.0),
                    (72.0, 156.0),
                ],
                [
                    (95.0, 135.0),
                    (116.0, 143.0),
                    (134.0, 156.0),
                    (126.0, 170.0),
                    (102.0, 162.0),
                    (80.0, 176.0),
                    (80.0, 156.0),
                ],
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| {
                        mix(
                            c(0xfffaf0),
                            c(0xb0a4b0),
                            0.2 + 0.24 * ((x * 0.8).sin() * (y * 0.7).cos()) + (x - 20.0) * 0.003,
                        )
                    },
                    |_| {},
                );
            }
            for (x, y) in [
                (38.0f32, 153.0f32),
                (52.0, 150.0),
                (62.0, 160.0),
                (116.0, 152.0),
                (100.0, 150.0),
                (91.0, 160.0),
                (28.0, 160.0),
                (126.0, 161.0),
            ] {
                p.stroke(
                    &[(x, y), (x + 0.6, y + 5.0)],
                    |t| 2.4 - 1.4 * t,
                    0x201820,
                    1.0,
                );
            }
            // jewels, of glass; and one is a button
            p.chain(
                &curve(
                    &[
                        (52.0, 146.0),
                        (62.0, 160.0),
                        (76.0, 166.0),
                        (90.0, 160.0),
                        (100.0, 145.0),
                    ],
                    false,
                ),
                7.4,
                |p, q, k| {
                    p.gold(q.0, q.1, 3.6);
                    let (a, b) = [
                        (0x6c0c1c, 0xe83c4c),
                        (0x0c4c34, 0x34c088),
                        (0x1c2c7c, 0x5c8cf0),
                    ][k % 3];
                    if k != 4 {
                        p.bead(q.0, q.1, 2.2, a, b, 0xffffff)
                    }
                },
            );
        }
        Trade::Stone => {
            p.on(&bodice(14.0), silk(0x544430, 0xc4ac84), |_| {});
            p.stroke(&curve(&q5(14.0), false), |_| 2.0, 0x7c6444, 1.0);
            p.on(
                &curve(
                    &[
                        (40.0, 200.0),
                        (46.0, 160.0),
                        (62.0, 168.0),
                        (90.0, 168.0),
                        (106.0, 159.0),
                        (112.0, 200.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0xa87850),
                        c(0x4c3024),
                        0.25 + (x - 40.0) * 0.007 + 0.1 * (x * 0.4 + y * 0.3).sin(),
                    )
                },
                |_| {},
            );
            for (a, b) in [
                ((46.0, 161.0), (52.0, 143.0)),
                ((106.0, 160.0), (100.0, 142.0)),
            ] {
                p.stroke(&[a, b], |_| 5.0, 0x6c4830, 1.0);
            }
            // (the greater part of a temple, over the years)
            for k in 0..80 {
                let r = |q: f32| noise(k as f32, q);
                p.soft(
                    6.0 + r(341.0) * 140.0,
                    148.0 + r(342.0) * 40.0,
                    0.7 + 1.4 * r(343.0),
                    0.8,
                    0.0,
                    0xfff4e4,
                    0.75,
                );
            }
        }
        Trade::Mirrors => {
            p.on(&bodice(2.0), silk(0x4c1048, 0xa83c8c), |_| {});
            p.stroke(&curve(&q5(2.0), false), |_| 2.4, 0xf4c858, 1.0);
            for (dy, r) in [(1.0f32, 1.8f32), (8.0, 2.3)] {
                let v = curve(
                    &[
                        (60.0 - dy * 0.3, 136.0 + dy),
                        (67.0, 146.0 + dy),
                        (76.0, 150.0 + dy),
                        (86.0, 145.4 + dy),
                        (93.0 + dy * 0.3, 135.0 + dy),
                    ],
                    false,
                );
                p.chain(&v, r * 2.1, |p, q, k| {
                    if k % 4 == 1 {
                        p.bead(q.0, q.1, r, 0x0c4c34, 0x34b888, 0xe0fff0)
                    } else {
                        p.pearl(q.0, q.1, r)
                    }
                });
            }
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
pub(super) fn years(p: &mut Paint, l: &Look) {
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

/// White, at the sides of the head.
pub(super) fn sides(p: &mut Paint, l: &Look) {
    let w = l.shape[3].0;
    for s in [-1.0f32, 1.0] {
        strands(
            p,
            l,
            &[
                (s * (w - 4.0), -27.0),
                (s * (w - 2.4), -13.0),
                (s * (w - 0.6), 4.0),
            ],
            &[
                (s * (w - 1.0), -31.0),
                (s * (w + 5.6), -15.0),
                (s * (w + 3.0), 6.0),
            ],
            12,
            0.0,
            if s < 0.0 { -0.1 } else { 0.1 },
        );
    }
}
/// A moustache: how large; and whether it goes up at the ends, or down.
pub(super) fn whiskers(p: &mut Paint, l: &Look, r: f32, up: f32) {
    let (mx, my) = (l.turn * 0.8, l.mouth.0 - 3.8);
    for s in [-1.0f32, 1.0] {
        for k in 0..18 {
            let u = k as f32 / 17.0;
            let x = mx + s * (0.4 + u * 7.0 * r);
            let e = (
                x + s * (6.0 + u * 5.0) * r,
                my + 3.0 * r - up * (4.0 + 6.0 * u),
            );
            p.stroke(
                &curve(
                    &[(x, my - 1.6 * r + u), (x + s * 4.0 * r, my + 1.4 * r), e],
                    false,
                ),
                |t| 2.0 * r * (1.0 - t) + 0.3,
                l.hue[[1, 2, 0, 1, 0][k % 5]],
                0.95,
            );
        }
    }
}

/// Ears, round.
pub(super) fn round_ears(p: &mut Paint, l: &Look) {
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
    round_ears(p, l);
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
        Trade::Dial => {
            // no jasmine: it is late, every year. A pencil; and spectacles, half
            pencil(p, (w + 15.0, -25.0), (w + 2.4, 0.0), 0x3c84b8);
            bindi(p, 1.8);
            let y = 9.4;
            for s in [-1.0f32, 1.0] {
                let x = s * 11.0 + t * 0.7;
                p.soft(x, y + 1.8, 6.4, 3.4, 0.0, 0xf0f4f0, 0.22);
                let v = curve(
                    &[
                        (x - 7.4, y - 1.4),
                        (x - 6.4, y + 3.8),
                        (x, y + 6.2),
                        (x + 6.4, y + 3.8),
                        (x + 7.4, y - 1.4),
                    ],
                    false,
                );
                p.stroke(&v, |_| 1.7, 0x5c3c14, 0.9);
                p.stroke(&v, |_| 0.9, 0xf4d078, 1.0);
                p.stroke(
                    &[(x - 7.4, y - 1.4), (x + 7.4, y - 1.4)],
                    |_| 1.1,
                    0xf4d078,
                    1.0,
                );
                p.stroke(
                    &[(x + s * 7.4, y - 1.4), (s * (w + 1.0), 0.0)],
                    |_| 1.0,
                    0xd0a048,
                    1.0,
                );
                p.gold(ear(s).0, ear(s).1, 2.2);
            }
            p.stroke(
                &curve(
                    &[
                        (t * 0.7 - 3.6, y - 1.0),
                        (t * 0.7, y - 2.8),
                        (t * 0.7 + 3.6, y - 1.0),
                    ],
                    false,
                ),
                |_| 1.3,
                0xf4d078,
                1.0,
            );
            // the plait: tied every so far, and it is the same so far
            for k in 0..3 {
                let y = 26.0 + k as f32 * 14.0;
                p.stroke(
                    &[(-w - 11.6 + k as f32, y), (-w + 0.6 - k as f32, y + 1.0)],
                    |_| 2.6,
                    0x2c6c98,
                    1.0,
                );
                p.stroke(
                    &[
                        (-w - 11.6 + k as f32, y - 0.7),
                        (-w + 0.6 - k as f32, y + 0.3),
                    ],
                    |_| 0.8,
                    0xa8dcf4,
                    1.0,
                );
            }
        }
        Trade::Drums => {
            // it will not lie down; it has been shaken about for thirty years
            let mut v: Vec<V> = (0..84)
                .map(|k| {
                    let r = |q: f32| noise(k as f32, q);
                    let a = PI * (-0.02 + 1.04 * r(351.0));
                    let d = 0.72 + 0.36 * r(352.0);
                    (a.cos() * (w + 3.0) * d, -4.0 - a.sin() * 40.0 * d)
                })
                .filter(|q| q.1 < -23.0 + (q.0 * 0.12).powi(2) * 0.9 || q.0.abs() > w - 1.0)
                .collect();
            v.sort_by(|a, b| a.1.total_cmp(&b.1));
            curls(p, l, &v, 5.0);
            curls(
                p,
                l,
                &[
                    (-13.0, -25.0),
                    (-4.0, -26.6),
                    (6.0, -25.0),
                    (15.0, -25.4),
                    (-20.0, -19.0),
                    (21.0, -19.0),
                ],
                4.0,
            );
            whiskers(p, l, 1.0, 0.0);
            p.stroke(
                &[(t * 0.9, -11.0), (t * 0.9, -19.0)],
                |_| 2.6,
                0xe87c28,
                0.95,
            );
            for s in [-1.0f32, 1.0] {
                p.gold(ear(s).0, ear(s).1, 2.4);
            }
        }
        Trade::Stage => {
            sides(p, l);
            // painted, for the back row
            for s in [-1.0f32, 1.0] {
                p.soft(s * 15.6 + t * 0.7, 14.0, 6.4, 5.4, 0.0, 0xe04844, 0.5);
                let x = s * l.eye.0 + t * 0.8;
                p.stroke(
                    &curve(
                        &[
                            (x + s * 7.0, 1.4),
                            (x + s * 10.4, 0.4),
                            (x + s * 13.0, -2.4),
                        ],
                        false,
                    ),
                    |u| 2.0 * (1.0 - u) + 0.3,
                    0x181018,
                    1.0,
                );
            }
            whiskers(p, l, 1.2, 1.0);
            // the crown: pasteboard. It has been sat on; he was in it
            p.tilt += 0.13;
            let v = [
                (-w - 2.0, -26.0),
                (-w - 5.0, -47.0),
                (-14.0, -38.0),
                (-9.0, -57.0),
                (0.0, -41.0),
                (9.0, -60.0),
                (14.0, -38.0),
                (w + 6.0, -44.0),
                (w + 2.0, -26.0),
                (0.0, -30.0),
            ];
            p.fill(&v, |x, y| {
                mix(
                    c(0xffe078),
                    c(0xa8681c),
                    0.24 + (x + w) * 0.011 + 0.1 * (x * 0.8 + y * 0.4).sin(),
                )
            });
            p.stroke(&v[..9], |_| 1.2, 0xfff8c8, 0.9);
            for q in [v[1], v[3], v[5], v[7]] {
                p.bead(q.0, q.1, 3.0, 0x7c1420, 0xe84450, 0xffd0d0);
            }
            let band = curve(
                &[
                    (-w - 2.4, -26.0),
                    (-10.0, -30.0),
                    (10.0, -30.0),
                    (w + 2.4, -26.0),
                ],
                false,
            );
            p.stroke(&band, |_| 6.6, 0x8c5414, 1.0);
            p.stroke(&band, |_| 5.0, 0xf0c050, 1.0);
            for (k, x) in [-20.0f32, -10.0, 0.0, 10.0, 20.0].into_iter().enumerate() {
                let (a, b) = [(0x0c4c34, 0x34c088), (0x6c0c1c, 0xe83c4c)][k % 2];
                p.bead(x, -29.6 + (x * 0.09).powi(2), 2.5, a, b, 0xffffff);
            }
            // (mended there, with something off a parcel)
            p.stroke(&[(-13.0, -47.0), (-5.0, -43.0)], |_| 3.4, 0xe8d8b0, 0.95);
            p.tilt -= 0.13;
        }
        Trade::Stone => {
            sides(p, l);
            for s in [1.0f32, -1.0] {
                // what there is on the top: short, and he cuts it himself
                strands(
                    p,
                    l,
                    &[(2.0, -31.0), (s * 12.0, -30.0), (s * (w - 3.0), -21.0)],
                    &[(0.0, -46.6), (s * 13.0, -44.4), (s * (w + 1.6), -29.0)],
                    13,
                    0.0,
                    if s < 0.0 { -0.1 } else { 0.1 },
                );
            }
            for k in 0..26 {
                let u = k as f32 / 25.0 * 2.0 - 1.0;
                let (x, y) = (u * (w - 2.0), -30.6 + u * u * 8.0);
                p.stroke(
                    &[
                        (x, y + 0.6),
                        (x + u * 1.6 + 1.0, y - 3.0 - 2.0 * noise(k as f32, 353.0)),
                    ],
                    |t| 2.0 * (1.0 - t) + 0.3,
                    l.hue[[1, 2, 0][k % 3]],
                    0.95,
                );
            }
            // milk
            p.bones = Some(Bones {
                long: 1.0,
                wide: 1.0,
                jaw: 1.0,
                turn: t,
            });
            for s in [-1.0f32, 1.0] {
                let x = s * l.eye.0 - t * 0.1;
                for _ in 0..2 {
                    p.soft(x, -0.5, 2.3, 2.2, 0.0, 0xb4c8cc, 0.95);
                }
                p.soft(x - 1.1, -1.4, 1.1, 1.0, 0.0, 0xffffff, 1.0);
            }
            p.bones = None;
            whiskers(p, l, 1.1, -0.4);
            // a short beard, that he does by feel
            p.soft(t * 0.6, l.mouth.0 + 9.6, 14.0, 6.0, 0.0, l.hue[1], 0.6);
            for k in 0..520 {
                let r = |q: f32| noise(k as f32, q);
                let (x, y) = ((r(354.0) - 0.5) * 48.0, l.mouth.0 - 9.0 + r(355.0) * 25.0);
                let low = l.shape[8].1 + 2.4 - (x * 0.1).powi(2) * 2.4;
                let high = l.mouth.0 + 4.6 - ((x.abs() - 7.0).max(0.0) * 0.17).powi(2) * 2.0;
                if y < low && y > high {
                    p.stroke(
                        &[(x + t * 0.6, y), (x * 1.03 + t * 0.6, y + 2.6)],
                        |t| 1.2 * (1.0 - t) + 0.4,
                        l.hue[[1, 2, 1, 0][k % 4]],
                        0.9,
                    );
                }
            }
            // from HERE; to HERE
            let y = l.nose.0 - 8.4;
            for k in 0..46 {
                let r = |q: f32| noise(k as f32, q);
                let u = r(358.0) * 2.0 - 1.0;
                let (x, z) = (
                    u * 15.0 + t * 0.8,
                    y + 1.0 + u * u * 6.0 + u * 1.4 + (r(359.0) - 0.5) * 4.6 * (1.0 - u * u * 0.6),
                );
                p.soft(x, z, 1.8 + 1.4 * r(360.0), 0.9, u * 0.3, 0xfcf4e8, 0.5);
            }
        }
        Trade::Mirrors => {
            // a veil, so fine that it is there for manners
            for s in [-1.0f32, 1.0] {
                let v = curve(
                    &[
                        (0.0, -51.0),
                        (s * 14.0, -48.0),
                        (s * (w + 5.0), -34.0),
                        (s * (w + 12.0), -6.0),
                        (s * (w + 14.0), 30.0),
                        (s * (w + 24.0), 80.0),
                        (s * (w - 3.0), 80.0),
                        (s * (w + 4.0), 36.0),
                        (s * (w + 4.4), 4.0),
                        (s * (w + 1.0), -18.0),
                        (s * (w - 8.0), -34.0),
                        (0.0, -41.0),
                    ],
                    true,
                );
                p.on(
                    &v,
                    |x, y| {
                        mix(
                            c(0xf06cb4),
                            c(0x7c1860),
                            0.4 + 0.3 * ((x * s) * 0.5 - y * 0.09).sin() + x * 0.006,
                        )
                    },
                    |p| {
                        for k in 0..70 {
                            let r = |q: f32| noise(k as f32, q);
                            p.soft(
                                s * r(356.0) * 52.0,
                                r(357.0) * 130.0 - 50.0,
                                0.9,
                                0.9,
                                0.0,
                                0xffe890,
                                1.0,
                            );
                        }
                    },
                );
                let hem = curve(
                    &[
                        (0.0, -41.0),
                        (s * (w - 8.0), -34.0),
                        (s * (w + 1.0), -18.0),
                        (s * (w + 4.4), 4.0),
                        (s * (w + 4.0), 36.0),
                        (s * (w - 3.0), 80.0),
                    ],
                    false,
                );
                p.stroke(&hem, |_| 3.6, 0x8c5414, 1.0);
                p.stroke(&hem, |_| 2.4, 0xf8cc58, 1.0);
                p.chain(&hem, 5.4, |p, q, _| p.pearl(q.0, q.1, 1.2));
            }
            // to one side, as it was worn there when she was twenty
            let (x, y) = (-13.0, -25.0);
            for (a, b) in [((-6.0, -36.0), (x, y)), ((-w + 1.0, -30.0), (x - 2.0, y))] {
                p.chain(&[a, b], 2.8, |p, q, _| p.pearl(q.0, q.1, 1.2));
            }
            let fan: Vec<V> = (0..=8)
                .map(|k| {
                    let a = PI * (0.12 + 0.76 * k as f32 / 8.0);
                    (x + a.cos() * 7.6, y + a.sin() * 7.6)
                })
                .chain([(x, y - 2.0)])
                .collect();
            p.fill(&fan, |px, _| {
                mix(c(0xfff0a0), c(0xa86818), 0.4 + (px - x) * 0.06)
            });
            p.bead(x, y + 3.0, 2.2, 0x0c4c34, 0x34b888, 0xe0fff0);
            for k in 0..=4 {
                p.pearl(fan[k * 2].0, fan[k * 2].1 + 1.2, 1.3);
            }
            let n = nose(1.0);
            p.gold(n.0, n.1, 1.3);
            // (it is a very small one; nobody has ever asked)
            p.soft(9.0 + t * 0.8, l.mouth.0 - 4.4, 0.9, 0.9, 0.0, 0x2c1410, 1.0);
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
