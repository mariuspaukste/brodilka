//! The alchemists of the trading towns (`game/alchemy.rs`), each at home among
//! what they boil. The light is laid on as for the elves; the years as in
//! Kanakpur; and on every head there is something that nobody else has.
use super::elves::{leaf, slab, strands};
use super::kanakpur::{round_ears, sides, whiskers, years};
use super::*;

/// Apothecary Shen Rulan. Do not move the ladder.
pub(super) const SHEN: Look = Look {
    trade: Trade::Drawers,
    skin: Skin {
        deep: 0x7c4c34,
        dark: 0xb48058,
        mid: 0xdcac7c,
        lit: 0xf4d0a0,
        high: 0xfff0cc,
        blush: 0xdc8864,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (22.200000000000003, -25.0),
        (24.6, -9.0),
        (24.400000000000002, 5.0),
        (21.4, 17.6),
        (14.999999999999998, 27.6),
        (7.4, 36.0),
        (0.0, 38.0),
    ],
    turn: 4.0,
    tilt: 0.04,
    eye: (12.4, 7.6, 2.9, -1.0, 1.8),
    iris: (0x1c100c, 0x6c4428),
    lash: 0.7,
    brow: (-10.6, 2.2, 0.6, 1.9),
    brow_col: 0x241c20,
    nose: (15.6, 2.0, 5.4, 3.0, 0.0),
    mouth: (24.8, 7.4, 0.3, 2.0, 3.0, 0.0),
    lips: [0xc86458, 0x883838, 0xa04840],
    age: 0.45,
    worn: 0.0,
    freckles: false,
    hair: Hair::Up,
    hue: [0x14101a, 0x3c3440, 0xa09cac],
    beard: 0,
};
/// Doutora Violante, and one eyebrow. That one is soup.
pub(super) const VIOLANTE: Look = Look {
    trade: Trade::Tongue,
    skin: Skin {
        deep: 0x7c4430,
        dark: 0xb87c5c,
        mid: 0xe4b08c,
        lit: 0xfcd4b0,
        high: 0xfff2dc,
        blush: 0xe07c68,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (21.6, -25.0),
        (24.0, -9.0),
        (23.8, 5.0),
        (20.0, 17.6),
        (13.6, 29.6),
        (6.2, 38.0),
        (0.0, 40.0),
    ],
    turn: -5.0,
    tilt: -0.1,
    eye: (12.2, 8.0, 3.7, -0.8, 2.6),
    iris: (0x1c4438, 0x64b088),
    lash: 1.0,
    brow: (-11.8, 3.8, 0.6, 2.2),
    brow_col: 0x4c2418,
    nose: (16.8, 2.2, 5.2, 3.0, 0.0),
    mouth: (25.8, 9.0, 1.4, 2.4, 3.4, 2.4),
    lips: [0xc83c48, 0x801c30, 0xa02c3c],
    age: 0.3,
    worn: 0.0,
    freckles: false,
    hair: Hair::Mop,
    hue: [0x34140f, 0x742c1c, 0xd87c48],
    beard: 0,
};
/// Goody Marrable. Knock; and stand back.
pub(super) const MARRABLE: Look = Look {
    trade: Trade::Pot,
    skin: Skin {
        deep: 0x945038,
        dark: 0xcc8864,
        mid: 0xf0b494,
        lit: 0xffd8bc,
        high: 0xfff4e0,
        blush: 0xec6c5c,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (25.0, -25.0),
        (27.4, -9.0),
        (27.2, 5.0),
        (28.2, 17.6),
        (21.799999999999997, 25.6),
        (11.0, 34.0),
        (0.0, 36.0),
    ],
    turn: 4.0,
    tilt: -0.06,
    eye: (13.0, 7.4, 3.3, 1.0, 2.4),
    iris: (0x24406c, 0x74a8dc),
    lash: 0.6,
    brow: (-9.6, 2.6, 1.6, 2.6),
    brow_col: 0xb05c2c,
    nose: (14.4, 2.8, 6.6, 4.6, 0.0),
    mouth: (23.4, 9.8, 2.4, 1.9, 3.0, 0.0),
    lips: [0xd06858, 0x903c3c, 0xa84c48],
    age: 0.6,
    worn: 0.0,
    freckles: true,
    hair: Hair::Up,
    hue: [0x8c3c18, 0xd4703c, 0xffc48c],
    beard: 0,
};
/// Balthazar Quill. New roof; same Quill.
pub(super) const QUILL: Look = Look {
    trade: Trade::Roof,
    skin: Skin {
        deep: 0x7c4c3c,
        dark: 0xb47c60,
        mid: 0xdca888,
        lit: 0xf8d0b0,
        high: 0xfff0dc,
        blush: 0xe07860,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (21.6, -25.0),
        (24.0, -9.0),
        (23.8, 5.0),
        (20.6, 17.6),
        (14.200000000000001, 32.6),
        (7.4, 41.0),
        (0.0, 43.0),
    ],
    turn: -4.0,
    tilt: 0.1,
    eye: (12.0, 7.8, 4.4, 0.2, 1.8),
    iris: (0x344c54, 0x9cc4c8),
    lash: 0.3,
    brow: (-12.4, 3.6, 1.0, 3.4),
    brow_col: 0xd8d0c8,
    nose: (19.6, 2.6, 6.4, 4.2, 0.0),
    mouth: (29.6, 9.0, 1.0, 1.4, 2.6, 1.4),
    lips: [0xb87060, 0x7c4038, 0x945048],
    age: 0.9,
    worn: 0.4,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x9c9690, 0xdcd8d0, 0xffffff],
    beard: 0,
};
/// Hakima Zubaida. With thine eyes shut.
pub(super) const ZUBAIDA: Look = Look {
    trade: Trade::Spice,
    skin: Skin {
        deep: 0x5c3020,
        dark: 0x986440,
        mid: 0xc48e5c,
        lit: 0xe8b880,
        high: 0xffe2b4,
        blush: 0xcc6c4c,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (22.0, -25.0),
        (24.4, -9.0),
        (24.2, 5.0),
        (21.0, 17.6),
        (14.6, 29.800000000000004),
        (6.8, 38.2),
        (0.0, 40.2),
    ],
    turn: -3.6,
    tilt: 0.07,
    eye: (12.2, 8.3, 3.2, -0.4, 3.4),
    iris: (0x3c2408, 0xc89038),
    lash: 1.0,
    brow: (-10.8, 3.0, 0.4, 2.8),
    brow_col: 0x1c1012,
    nose: (18.4, 2.4, 5.6, 3.3, 0.0),
    mouth: (27.2, 8.0, 0.8, 2.4, 3.6, 0.0),
    lips: [0xb8504c, 0x702830, 0x8c383c],
    age: 0.3,
    worn: 0.0,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x100a0c, 0x2c2020, 0x7c6460],
    beard: 0,
};
/// Pomponia Galla. She has never dared to leave one out.
pub(super) const POMPONIA: Look = Look {
    trade: Trade::Phials,
    skin: Skin {
        deep: 0x7c4834,
        dark: 0xb88060,
        mid: 0xe0b08c,
        lit: 0xf8d4b0,
        high: 0xfff2dc,
        blush: 0xd87c68,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (22.200000000000003, -25.0),
        (24.6, -9.0),
        (24.400000000000002, 5.0),
        (22.4, 17.6),
        (15.999999999999998, 30.6),
        (8.0, 39.0),
        (0.0, 41.0),
    ],
    turn: 4.6,
    tilt: -0.05,
    eye: (12.2, 7.5, 2.7, -0.2, 3.4),
    iris: (0x3c3018, 0x9c8850),
    lash: 0.7,
    brow: (-11.4, 3.8, 1.4, 1.9),
    brow_col: 0x4c3020,
    nose: (18.6, 2.6, 5.8, 3.4, 0.0),
    mouth: (27.6, 7.8, -0.3, 1.8, 2.7, 0.0),
    lips: [0xb85850, 0x783034, 0x904040],
    age: 0.6,
    worn: 0.0,
    freckles: false,
    hair: Hair::Up,
    hue: [0x4c2c18, 0x8c5830, 0xd8a870],
    beard: 0,
};
/// Jabir of the Still. Dry, he says; and there is no charge.
pub(super) const JABIR: Look = Look {
    trade: Trade::Still,
    skin: Skin {
        deep: 0x482818,
        dark: 0x80502f,
        mid: 0xac764c,
        lit: 0xd09c6c,
        high: 0xf4cc9c,
        blush: 0xb8644c,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (22.400000000000002, -25.0),
        (24.8, -9.0),
        (24.6, 5.0),
        (22.0, 17.6),
        (15.6, 31.6),
        (8.4, 40.0),
        (0.0, 42.0),
    ],
    turn: -4.4,
    tilt: -0.04,
    eye: (12.2, 7.4, 3.0, 0.2, 2.6),
    iris: (0x1c1008, 0x7c4c20),
    lash: 0.35,
    brow: (-9.8, 2.4, 0.6, 3.6),
    brow_col: 0x20161a,
    nose: (18.6, 2.8, 6.8, 3.9, 0.0),
    mouth: (28.6, 9.0, 1.4, 1.7, 2.8, 0.0),
    lips: [0xa85c4c, 0x682c2c, 0x80403a],
    age: 0.5,
    worn: 0.0,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x181216, 0x34282c, 0x84747c],
    beard: 0,
};
/// Mama Nyokabi. The bark said Tuesday.
pub(super) const NYOKABI: Look = Look {
    trade: Trade::Herbs,
    skin: Skin {
        deep: 0x20100c,
        dark: 0x442418,
        mid: 0x683c28,
        lit: 0x8c5840,
        high: 0xcc9470,
        blush: 0x944030,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.0),
        (23.200000000000003, -25.0),
        (25.6, -9.0),
        (25.400000000000002, 5.0),
        (23.4, 17.6),
        (17.0, 28.200000000000003),
        (8.6, 36.6),
        (0.0, 38.6),
    ],
    turn: 4.0,
    tilt: 0.08,
    eye: (12.8, 7.8, 3.3, 0.4, 3.0),
    iris: (0x100806, 0x4c2814),
    lash: 0.8,
    brow: (-10.4, 3.0, 1.2, 2.2),
    brow_col: 0x181010,
    nose: (16.0, 3.2, 7.6, 4.3, 0.0),
    mouth: (25.4, 10.0, 2.2, 2.8, 4.2, 0.0),
    lips: [0x984440, 0x54201f, 0x6c2c2c],
    age: 0.55,
    worn: 0.0,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x14100f, 0x2c2422, 0x74645c],
    beard: 0,
};

/// Amabel Fairweather, who is not the Doctor. It was his hat.
pub(super) const AMABEL: Look = Look {
    trade: Trade::Cart,
    skin: Skin {
        deep: 0x6c3828,
        dark: 0xa86c4c,
        mid: 0xd8a07c,
        lit: 0xf8cca4,
        high: 0xffecd0,
        blush: 0xdc6c5c,
    },
    shape: [
        (0.0, -39.0),
        (13.0, -37.0),
        (21.0, -25.0),
        (23.8, -9.0),
        (24.2, 4.0),
        (21.6, 16.0),
        (14.6, 28.0),
        (5.6, 36.6),
        (0.0, 38.6),
    ],
    turn: 5.0,
    tilt: -0.07,
    eye: (12.4, 8.2, 3.9, -0.3, 2.4),
    iris: (0x2c3c54, 0x7ca4c4),
    lash: 1.0,
    brow: (-11.2, 3.4, 1.8, 2.0),
    brow_col: 0x2c1a18,
    nose: (15.4, 2.2, 5.6, 3.6, 0.0),
    mouth: (24.6, 9.4, 2.0, 2.4, 3.6, 0.8),
    lips: [0xd0604c, 0x842c2c, 0xa43c38],
    age: 0.25,
    worn: 0.3,
    freckles: true,
    hair: Hair::Long,
    hue: [0x20100f, 0x50281c, 0xa8683c],
    beard: 0,
};
/// Tobit Crouch, who drives the cart. He sleeps beside the barrel.
pub(super) const TOBIT: Look = Look {
    trade: Trade::Pail,
    skin: Skin {
        deep: 0x5c2c20,
        dark: 0x985840,
        mid: 0xc88464,
        lit: 0xecb08c,
        high: 0xffdcbc,
        blush: 0xcc5444,
    },
    shape: [
        (0.0, -39.0),
        (15.0, -37.0),
        (24.0, -25.0),
        (26.6, -9.0),
        (27.4, 5.0),
        (27.0, 18.6),
        (21.0, 31.6),
        (11.0, 40.0),
        (0.0, 42.0),
    ],
    turn: -4.0,
    tilt: 0.05,
    eye: (12.6, 6.8, 2.7, 1.6, 2.8),
    iris: (0x34281c, 0x8c7048),
    lash: 0.2,
    brow: (-9.0, 1.8, 2.4, 4.4),
    brow_col: 0x8c8078,
    nose: (17.6, 3.6, 8.2, 5.4, 0.0),
    mouth: (28.4, 9.0, 0.2, 1.6, 2.8, 0.0),
    lips: [0xb0604c, 0x743430, 0x8c443c],
    age: 0.8,
    worn: 0.5,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x58504c, 0x9c948c, 0xe4dcd0],
    beard: 0,
};

pub(super) fn far_off(t: Trade, x: f32, y: f32) -> C {
    let glow =
        |a: u32, b: u32, q: V, r: f32| mix(c(a), c(b), ((x - q.0).hypot(y - q.1) / r).min(1.0));
    match t {
        Trade::Drawers => glow(0x9c5c34, 0x4c2418, (40.0, 60.0), 150.0),
        Trade::Tongue => glow(0x4c6c84, 0x1c2440, (120.0, 50.0), 140.0),
        Trade::Pot => glow(0x7c6844, 0x34241c, (24.0, 110.0), 130.0),
        Trade::Roof => glow(0x74503c, 0x2c1c20, (110.0, 20.0), 150.0),
        Trade::Spice => glow(0xfcdc9c, 0xc87c48, (110.0, 20.0), 160.0),
        Trade::Phials => glow(0xb83c2c, 0x6c1820, (60.0, 40.0), 150.0),
        Trade::Still => glow(0xf0cc84, 0x94603c, (30.0, 30.0), 160.0),
        Trade::Cart => glow(0x2c5c94, 0x142c5c, (40.0, 50.0), 150.0),
        Trade::Pail => {
            // evening, over the green
            let sky = mix(c(0x34406c), c(0xf0a468), ease(10.0, 104.0, y));
            mix(sky, c(0x2c4434), ease(104.0, 112.0, y))
        }
        _ => glow(0xb8c870, 0x3c5c34, (30.0, 30.0), 160.0),
    }
}

/// A jar on a shelf, and what is in it.
fn jar(p: &mut Paint, (x, y): V, w: f32, h: f32, col: (u32, u32), lid: u32) {
    p.fill(
        &curve(
            &[
                (x - w, y),
                (x - w, y - h * 0.8),
                (x - w * 0.6, y - h),
                (x + w * 0.6, y - h),
                (x + w, y - h * 0.8),
                (x + w, y),
            ],
            true,
        ),
        |px, _| mix(c(col.1), c(col.0), 0.3 + (px - x) / w * 0.42),
    );
    slab(
        p,
        (x - w * 0.66, y - h - 3.0, w * 1.32, 4.0),
        mixed(lid, 0xffffff, 0.3),
        lid,
    );
    slab(
        p,
        (x - w * 0.6, y - h * 0.62, w * 1.2, h * 0.3),
        0xfcf4e0,
        0xc8b898,
    );
    p.stroke(
        &[(x - w * 0.7, y - 2.0), (x - w * 0.7, y - h * 0.76)],
        |_| 0.9,
        0xffffff,
        0.7,
    );
}
/// A round flask, half full.
fn flask(p: &mut Paint, (x, y): V, r: f32, col: (u32, u32)) {
    p.glow(x, y, r * 2.4, col.1, 0.3);
    slab(
        p,
        (x - r * 0.26, y - r * 2.1, r * 0.52, r * 1.4),
        0xe8f4f4,
        0x90a8b0,
    );
    let ball: Vec<V> = (0..20)
        .map(|k| {
            let a = k as f32 / 20.0 * TAU;
            (x + a.cos() * r, y + a.sin() * r)
        })
        .collect();
    p.fill(&ball, |px, py| {
        if py < y - r * 0.15 {
            mix(c(0xf0f8f8), c(0xa0b8c0), 0.4 + (px - x) / r * 0.4)
        } else {
            mix(c(col.1), c(col.0), 0.4 + (px - x) / r * 0.4)
        }
    });
    p.soft(
        x - r * 0.4,
        y - r * 0.4,
        r * 0.22,
        r * 0.34,
        0.4,
        0xffffff,
        0.95,
    );
    slab(
        p,
        (x - r * 0.36, y - r * 2.4, r * 0.72, r * 0.44),
        0xc89058,
        0x7c4c2c,
    );
}
/// Steam, going up as it likes.
fn steam(p: &mut Paint, (x, y): V, h: f32, col: u32) {
    for k in 0..3 {
        let s = k as f32 - 1.0;
        let v: Vec<V> = (0..9)
            .map(|j| {
                let u = j as f32 / 8.0;
                (
                    x + s * (3.0 + 7.0 * u) + (u * 8.0 + k as f32 * 2.0).sin() * 5.0 * u,
                    y - h * u,
                )
            })
            .collect();
        p.stroke(
            &curve(&v, false),
            |t| 6.0 * (0.4 + t) * (1.0 - t).sqrt(),
            col,
            0.34,
        );
        p.stroke(
            &curve(&v, false),
            |t| 2.2 * (0.4 + t) * (1.0 - t).sqrt(),
            0xffffff,
            0.3,
        );
    }
}
const GLOWS: [(u32, u32); 6] = [
    (0x8c1424, 0xf85c5c),
    (0x14487c, 0x68b8f8),
    (0x1c5c30, 0x74e08c),
    (0x7c4c08, 0xffc848),
    (0x4c1c74, 0xc080f8),
    (0x7c2c4c, 0xffa0c0),
];

pub(super) fn behind(p: &mut Paint, t: Trade) {
    match t {
        Trade::Drawers => {
            // eight hundred. (One cannot see them all from here)
            for j in 0..10 {
                for k in 0..9 {
                    let (x, y) = (k as f32 * 17.4 - 3.0, j as f32 * 19.0 - 4.0);
                    slab(p, (x, y, 16.0, 17.6), 0xc07c48, 0x743c24);
                    slab(p, (x + 1.4, y + 1.4, 13.2, 14.8), 0xb06c3c, 0x8c4c2c);
                    slab(p, (x + 3.0, y + 3.2, 10.0, 5.0), 0xf8ecc8, 0xd0b888);
                    for q in 0..2 {
                        let a = x + 5.0 + q as f32 * 4.0;
                        p.stroke(&[(a, y + 4.2), (a + 1.6, y + 7.2)], |_| 0.7, 0x3c2018, 0.9);
                        p.stroke(
                            &[(a + 1.8, y + 4.4), (a - 0.2, y + 6.0)],
                            |_| 0.7,
                            0x3c2018,
                            0.9,
                        );
                    }
                    p.gold(x + 8.0, y + 12.4, 1.7);
                }
            }
            // one is open. She knows which
            slab(p, (119.0, 88.0, 20.0, 15.0), 0xd89058, 0x8c4c2c);
            for k in 0..9 {
                leaf(
                    p,
                    (121.0 + k as f32 * 2.1, 87.0 - (k % 3) as f32 * 1.6),
                    4.4,
                    -1.2 + k as f32 * 0.24,
                    0x3c5c28,
                    0xa0c460,
                );
            }
            // the ladder
            for x in [8.0f32, 25.0] {
                p.stroke(&[(x + 4.0, -2.0), (x, 190.0)], |_| 3.6, 0x4c2414, 1.0);
                p.stroke(&[(x + 3.4, -2.0), (x - 0.6, 190.0)], |_| 1.4, 0xe0a068, 1.0);
            }
            for k in 0..9 {
                let y = 8.0 + k as f32 * 21.0;
                p.stroke(
                    &[(11.0 - y * 0.02, y), (28.6 - y * 0.02, y)],
                    |_| 3.0,
                    0xc07c48,
                    1.0,
                );
            }
        }
        Trade::Tongue => {
            // Velaquara, at her window; and bottles on the sill of it
            p.fill(
                &[(96.0, 0.0), (150.0, 0.0), (150.0, 104.0), (96.0, 104.0)],
                |_, y| mix(c(0x88c4e8), c(0xfce4b8), y / 104.0),
            );
            for (x, h, col) in [
                (102.0f32, 40.0f32, 0xe8a088),
                (114.0, 54.0, 0xf0d098),
                (127.0, 36.0, 0xa8c8b0),
                (140.0, 60.0, 0xe88c74),
            ] {
                slab(
                    p,
                    (x - 7.0, 104.0 - h, 13.0, h),
                    mixed(col, 0xffffff, 0.3),
                    mixed(col, 0x4c2c4c, 0.3),
                );
                p.fill(
                    &[
                        (x - 8.0, 104.0 - h),
                        (x - 0.5, 97.0 - h),
                        (x + 7.0, 104.0 - h),
                    ],
                    |_, _| c(0xb84c3c),
                );
                for k in 0..3 {
                    slab(
                        p,
                        (x - 3.0, 110.0 - h + k as f32 * 13.0, 4.0, 6.0),
                        0x4c5c74,
                        0x2c344c,
                    );
                }
            }
            for x in [96.0f32, 122.0, 148.0] {
                slab(p, (x - 2.0, 0.0, 4.0, 106.0), 0xf0e4d0, 0x9c8c84);
            }
            slab(p, (92.0, 103.0, 60.0, 6.0), 0xf0e4d0, 0x9c8c84);
            for (k, x) in [105.0f32, 121.0, 138.0].into_iter().enumerate() {
                flask(p, (x, 96.0), 6.6, GLOWS[(k * 2 + 4) % 6]);
            }
            // tiles, blue ones; and on the wall, what became of the eyebrow
            for j in 0..12 {
                for k in 0..6 {
                    let (x, y) = (k as f32 * 16.0, j as f32 * 16.0);
                    slab(p, (x, y, 15.2, 15.2), 0xf0f4f8, 0xc0ccdc);
                    for q in 0..4 {
                        let a = q as f32 / 4.0 * TAU + 0.78;
                        leaf(
                            p,
                            (x + 7.6 + a.cos() * 4.0, y + 7.6 + a.sin() * 4.0),
                            3.6,
                            a,
                            0x1c3c84,
                            0x5c8cd8,
                        );
                    }
                    p.soft(x + 7.6, y + 7.6, 1.6, 1.6, 0.0, 0xf0b840, 1.0);
                }
            }
            for k in 0..26 {
                let r = |q: f32| noise(k as f32, q);
                let a = r(401.0) * TAU;
                let d = r(402.0) * 26.0;
                p.soft(
                    20.0 + a.cos() * d,
                    50.0 + a.sin() * d,
                    9.0,
                    8.0,
                    a,
                    0x241c24,
                    0.26,
                );
            }
        }
        Trade::Pot => {
            // herbs, from the beams
            slab(p, (0.0, 0.0, 150.0, 9.0), 0xa06c40, 0x4c2c1c);
            for k in 0..9 {
                let x = 6.0 + k as f32 * 17.6;
                let h = 20.0 + 14.0 * noise(k as f32, 403.0);
                let (a, b) = [
                    (0x34541c, 0x94bc58),
                    (0x5c4c7c, 0xc0a8e0),
                    (0x7c5c1c, 0xe8c868),
                ][k % 3];
                p.stroke(&[(x, 8.0), (x, 15.0)], |_| 1.4, 0xd8b078, 1.0);
                for j in 0..9 {
                    let u = j as f32 / 8.0 - 0.5;
                    leaf(
                        p,
                        (x + u * 11.0, 15.0 + h * 0.5),
                        h * 0.44,
                        1.57 - u * 0.8,
                        a,
                        b,
                    );
                }
            }
            // shelves of what is labelled
            for y in [92.0f32, 128.0] {
                for k in 0..4 {
                    jar(
                        p,
                        (108.0 + k as f32 * 12.0, y),
                        5.0,
                        17.0 + 4.0 * noise(k as f32, y),
                        GLOWS[(k + y as usize) % 6],
                        0x7c4c2c,
                    );
                }
                slab(p, (98.0, y, 56.0, 4.0), 0xb87c4c, 0x5c3824);
            }
            // the pot; and nobody has ever seen the bottom of it
            p.glow(18.0, 122.0, 50.0, 0x80e858, 0.5);
            steam(p, (18.0, 108.0), 74.0, 0xa0e880);
            p.fill(
                &curve(
                    &[
                        (-10.0, 112.0),
                        (46.0, 112.0),
                        (49.0, 132.0),
                        (38.0, 156.0),
                        (0.0, 156.0),
                        (-14.0, 132.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0x74707c),
                        c(0x18141c),
                        0.2 + (x + 8.0) * 0.012 + (y - 112.0) * 0.004,
                    )
                },
            );
            p.fill(
                &(0..22)
                    .map(|k| {
                        let a = k as f32 / 22.0 * TAU;
                        (18.0 + a.cos() * 28.0, 112.0 + a.sin() * 6.4)
                    })
                    .collect::<Vec<V>>(),
                |x, _| mix(c(0xc0ff80), c(0x347c2c), 0.4 + (x - 18.0) * 0.014),
            );
            for (x, r) in [(8.0f32, 3.0f32), (20.0, 2.2), (31.0, 2.8)] {
                p.bead(x, 111.0, r, 0x4c9c34, 0xa0f070, 0xffffff);
            }
        }
        Trade::Roof => {
            // boards; and, where there were boards, the sky
            for k in 0..15 {
                let x = k as f32 * 10.6;
                slab(
                    p,
                    (x, 0.0, 10.0, 190.0),
                    if k % 2 == 0 { 0x8c6044 } else { 0x7c5440 },
                    0x4c3028,
                );
            }
            let hole: Vec<V> = (0..18)
                .map(|k| {
                    let a = k as f32 / 18.0 * TAU;
                    let r =
                        40.0 + if k % 2 == 0 { 9.0 } else { -3.0 } + 5.0 * noise(k as f32, 404.0);
                    (112.0 + a.cos() * r, 14.0 + a.sin() * r * 0.86)
                })
                .collect();
            p.fill(&hole, |x, y| {
                mix(
                    c(0x78bcf0),
                    c(0xe0f4ff),
                    ease(-20.0, 60.0, y) + 0.05 * (x * 0.2).sin(),
                )
            });
            p.stroke(&hole, |_| 4.4, 0x181014, 0.9);
            for (x, y, r) in [
                (118.0f32, 20.0f32, 9.0f32),
                (128.0, 23.0, 7.0),
                (108.0, 24.0, 6.0),
            ] {
                p.soft(x, y, r, r * 0.6, 0.0, 0xffffff, 1.0);
            }
            // (a pigeon has come to see)
            p.fill(
                &curve(
                    &[
                        (136.0, 39.0),
                        (143.0, 35.0),
                        (147.0, 28.0),
                        (151.0, 30.0),
                        (150.0, 40.0),
                        (143.0, 44.0),
                    ],
                    true,
                ),
                |x, _| mix(c(0xc0c8d8), c(0x5c6480), (x - 136.0) / 15.0),
            );
            // the bench: it is still smoking
            steam(p, (24.0, 100.0), 80.0, 0x5c5464);
            for (k, (x, y)) in [(12.0f32, 118.0f32), (32.0, 122.0)].into_iter().enumerate() {
                flask(p, (x, y), 9.0, GLOWS[k * 3 + 1]);
            }
            slab(p, (0.0, 131.0, 50.0, 6.0), 0xb0784c, 0x5c3424);
            p.stroke(
                &[(28.0, 100.0), (33.0, 106.0), (30.0, 111.0)],
                |_| 0.9,
                0x2c2024,
                1.0,
            );
        }
        Trade::Spice => {
            // an arch; and heaps, each with a little hill's own shadow
            for x in [0.0f32, 150.0] {
                let d = if x < 1.0 { 1.0 } else { -1.0 };
                p.fill(
                    &curve(
                        &[
                            (x, -4.0),
                            (x + d * 62.0, -4.0),
                            (x + d * 36.0, 18.0),
                            (x + d * 20.0, 52.0),
                            (x + d * 17.0, 190.0),
                            (x, 190.0),
                        ],
                        true,
                    ),
                    |px, y| {
                        mix(
                            c(0xd87c50),
                            c(0x7c3830),
                            0.3 + (px - x) * d * 0.006 + 0.08 * ((y * 0.4).sin()),
                        )
                    },
                );
                p.stroke(
                    &curve(
                        &[
                            (x + d * 62.0, -4.0),
                            (x + d * 36.0, 18.0),
                            (x + d * 20.0, 52.0),
                            (x + d * 17.0, 190.0),
                        ],
                        false,
                    ),
                    |_| 3.0,
                    0xfce0a0,
                    1.0,
                );
            }
            let heaps = [
                (0x7c1c14, 0xe8542c),
                (0x9c6408, 0xffc83c),
                (0x5c3c1c, 0xb88850),
                (0x3c5420, 0xa8c454),
                (0x201814, 0x685850),
            ];
            for row in 0..2 {
                for k in 0..7 {
                    let (x, y) = (
                        8.0 + k as f32 * 23.0 - row as f32 * 11.0,
                        116.0 + row as f32 * 24.0,
                    );
                    let (a, b) = heaps[(k + row * 2) % 5];
                    p.fill(
                        &curve(
                            &[
                                (x - 12.0, y),
                                (x - 5.0, y - 13.0),
                                (x, y - 20.0),
                                (x + 5.0, y - 13.0),
                                (x + 12.0, y),
                            ],
                            true,
                        ),
                        |px, py| {
                            mix(
                                c(b),
                                c(a),
                                0.4 + (px - x) * 0.05
                                    + 0.14 * noise((px * 2.0).floor(), (py * 2.0).floor()),
                            )
                        },
                    );
                    p.fill(
                        &curve(
                            &[
                                (x - 14.0, y - 3.0),
                                (x + 14.0, y - 3.0),
                                (x + 12.0, y + 10.0),
                                (x - 12.0, y + 10.0),
                            ],
                            true,
                        ),
                        |px, _| mix(c(0xe0b880), c(0x8c5c3c), 0.4 + (px - x) * 0.03),
                    );
                }
            }
            for (k, x) in [40.0f32, 112.0].into_iter().enumerate() {
                p.stroke(&[(x, 0.0), (x, 24.0)], |_| 1.0, 0x5c3420, 1.0);
                for j in 0..7 {
                    // chillies, on a string
                    leaf(
                        p,
                        (
                            x + if j % 2 == 0 { 3.0 } else { -3.0 },
                            18.0 + j as f32 * 5.0,
                        ),
                        5.4,
                        1.2 + (k + j) as f32 % 2.0 * 0.7,
                        0x8c1814,
                        0xff5c38,
                    );
                }
            }
        }
        Trade::Phials => {
            // Pompeian red, and a painted column; and sixty-four of them, in rows
            for x in [4.0f32, 146.0] {
                slab(p, (x - 7.0, 0.0, 14.0, 190.0), 0xfcecc8, 0xb88c64);
                for k in 0..4 {
                    p.stroke(
                        &[
                            (x - 4.6 + k as f32 * 3.0, 0.0),
                            (x - 4.6 + k as f32 * 3.0, 190.0),
                        ],
                        |_| 0.8,
                        0xc09870,
                        0.8,
                    );
                }
            }
            slab(p, (0.0, 0.0, 150.0, 5.0), 0xf0c868, 0x9c6c28);
            for row in 0..5 {
                let y = 30.0 + row as f32 * 28.0;
                for k in 0..13 {
                    let x = 17.0 + k as f32 * 9.8;
                    let (a, b) = GLOWS[(k * 5 + row * 3) % 6];
                    p.fill(
                        &curve(
                            &[
                                (x - 3.4, y),
                                (x - 3.8, y - 7.0),
                                (x - 1.4, y - 11.0),
                                (x - 1.8, y - 16.0),
                                (x + 1.8, y - 16.0),
                                (x + 1.4, y - 11.0),
                                (x + 3.8, y - 7.0),
                                (x + 3.4, y),
                            ],
                            true,
                        ),
                        |px, _| mix(c(b), c(a), 0.36 + (px - x) * 0.13),
                    );
                    p.stroke(
                        &[(x - 1.8, y - 2.0), (x - 2.2, y - 7.0)],
                        |_| 0.8,
                        0xffffff,
                        0.8,
                    );
                }
                slab(p, (12.0, y, 126.0, 3.4), 0xf8dca8, 0x9c6c4c);
            }
            // (there was a bust of an emperor. It is being cleaned)
        }
        Trade::Cart => {
            // the side of a blue cart: a sun, stars, and a shelf let down
            for k in 0..6 {
                let x = k as f32 * 27.0 - 4.0;
                p.stroke(&[(x, 0.0), (x, 190.0)], |_| 1.2, 0x0c1c40, 0.7);
                p.stroke(&[(x + 1.4, 0.0), (x + 1.4, 190.0)], |_| 0.7, 0x5c90c8, 0.5);
            }
            for k in 0..18 {
                let a = k as f32 / 18.0 * TAU;
                let r = if k % 2 == 0 { 34.0 } else { 27.0 };
                p.stroke(
                    &[
                        (124.0 + a.cos() * 18.0, 30.0 + a.sin() * 18.0),
                        (124.0 + a.cos() * r, 30.0 + a.sin() * r),
                    ],
                    |t| 4.2 * (1.0 - t) + 0.5,
                    if k % 2 == 0 { 0xf4c448 } else { 0xc87c28 },
                    1.0,
                );
            }
            p.bead(124.0, 30.0, 17.0, 0xb06c1c, 0xf8cc50, 0xfff4b8);
            for (x, y, r) in [
                (14.0f32, 18.0f32, 5.0f32),
                (34.0, 44.0, 3.4),
                (10.0, 66.0, 4.0),
                (140.0, 78.0, 4.4),
            ] {
                for k in 0..5 {
                    let a = k as f32 / 5.0 * TAU - PI / 2.0;
                    p.stroke(
                        &[(x, y), (x + a.cos() * r * 1.5, y + a.sin() * r * 1.5)],
                        |t| r * 0.7 * (1.0 - t) + 0.3,
                        0xf8dc88,
                        1.0,
                    );
                }
            }
            // the bottles: each a little bluer than the next
            for k in 0..9 {
                let x = 5.0 + k as f32 * 17.6;
                let u = k as f32 / 8.0;
                let hue = |a: u32, b: u32| {
                    let m = mix(c(a), c(b), u);
                    (m[0] as u32) << 16 | (m[1] as u32) << 8 | m[2] as u32
                };
                jar(
                    p,
                    (x, 112.0),
                    5.4,
                    19.0,
                    (hue(0x0c2c8c, 0x6c94b0), hue(0x4c9cff, 0xd8f0ff)),
                    0xb07c48,
                );
            }
            slab(p, (0.0, 112.0, 152.0, 6.0), 0xf0b848, 0x8c5420);
        }
        Trade::Pail => {
            p.soft(30.0, 84.0, 60.0, 5.0, 0.0, 0xffd8a0, 0.7);
            p.soft(120.0, 66.0, 50.0, 4.0, 0.0, 0x8c5c74, 0.6);
            // roofs, a long way off; they have all got a fire in
            for k in 0..8 {
                let x = -8.0 + k as f32 * 22.0;
                let h = 10.0 + 9.0 * noise(k as f32, 421.0);
                p.fill(
                    &[
                        (x, 112.0),
                        (x, 108.0 - h),
                        (x + 10.0, 98.0 - h),
                        (x + 20.0, 108.0 - h),
                        (x + 20.0, 112.0),
                    ],
                    |_, y| mix(c(0x5c4458), c(0x382c44), (y - 90.0) / 22.0),
                );
                p.soft(x + 10.0, 108.0 - h * 0.5, 1.8, 2.2, 0.0, 0xffd070, 1.0);
            }
            // the barrel, nearly as tall as he is
            let side = |x: f32| {
                let u = (x - 22.0) / 30.0;
                mix(c(0xc88850), c(0x4c2818), 0.3 + u * u * 0.4 + u * 0.3)
            };
            p.fill(
                &curve(
                    &[
                        (-6.0, 72.0),
                        (48.0, 72.0),
                        (55.0, 118.0),
                        (50.0, 190.0),
                        (-10.0, 190.0),
                        (-12.0, 118.0),
                    ],
                    true,
                ),
                |x, y| {
                    let g = 0.05 * (x * 1.3 + (y * 0.05).sin() * 2.0).sin();
                    let m = side(x);
                    [m[0] * (1.0 + g), m[1] * (1.0 + g), m[2] * (1.0 + g)]
                },
            );
            for k in 1..6 {
                let x = -8.0 + k as f32 * 10.4;
                p.stroke(&[(x + 1.0, 74.0), (x, 186.0)], |_| 0.9, 0x34180f, 0.8);
            }
            for y in [84.0f32, 104.0, 150.0] {
                p.stroke(
                    &curve(&[(-12.0, y), (22.0, y + 3.0), (54.0, y)], false),
                    |_| 5.0,
                    0x30343c,
                    1.0,
                );
                p.stroke(
                    &curve(&[(-12.0, y - 1.0), (18.0, y + 1.8), (40.0, y)], false),
                    |_| 1.4,
                    0xa8b0bc,
                    0.9,
                );
            }
            slab(p, (-8.0, 65.0, 60.0, 9.0), 0xd89c60, 0x6c3c20);
        }
        Trade::Still => {
            // it goes up as steam
            for j in 0..8 {
                for k in 0..7 {
                    let (x, y) = (k as f32 * 24.0 + (j % 2) as f32 * 12.0, j as f32 * 13.0);
                    p.stroke(
                        &[
                            (x, y - 13.0),
                            (x + 12.0, y),
                            (x, y + 13.0),
                            (x - 12.0, y),
                            (x, y - 13.0),
                        ],
                        |_| 0.9,
                        0x9c6438,
                        0.3,
                    );
                }
            }
            let copper = |x0: f32| {
                move |x: f32, _: f32| mix(c(0xffb878), c(0x6c2c18), 0.24 + (x - x0) * 0.022)
            };
            p.glow(22.0, 146.0, 40.0, 0xff8c30, 0.6);
            p.fill(
                &curve(
                    &[
                        (4.0, 136.0),
                        (-4.0, 116.0),
                        (4.0, 96.0),
                        (16.0, 88.0),
                        (30.0, 88.0),
                        (40.0, 96.0),
                        (48.0, 116.0),
                        (40.0, 136.0),
                    ],
                    true,
                ),
                copper(-2.0),
            );
            p.fill(
                &curve(
                    &[
                        (12.0, 90.0),
                        (8.0, 74.0),
                        (13.0, 60.0),
                        (23.0, 54.0),
                        (33.0, 60.0),
                        (37.0, 74.0),
                        (33.0, 90.0),
                    ],
                    true,
                ),
                copper(6.0),
            );
            // and it comes down
            let pipe = curve(
                &[
                    (28.0, 58.0),
                    (60.0, 30.0),
                    (100.0, 22.0),
                    (130.0, 40.0),
                    (136.0, 74.0),
                ],
                false,
            );
            p.stroke(&pipe, |t| 9.0 - 5.0 * t, 0x6c2c18, 1.0);
            p.stroke(&pipe, |t| 7.0 - 4.4 * t, 0xd87c48, 1.0);
            p.stroke(
                &pipe.iter().map(|q| (q.0, q.1 - 1.6)).collect::<Vec<V>>(),
                |t| 2.0 - 1.4 * t,
                0xffe0b0,
                1.0,
            );
            for y in [80.0f32, 88.0] {
                p.bead(136.0, y, 1.8, 0x4c8cb8, 0xc0ecff, 0xffffff);
            }
            flask(p, (136.0, 112.0), 13.0, (0x14587c, 0x78d8f8));
            slab(p, (118.0, 125.0, 36.0, 5.0), 0xb07848, 0x5c3424);
            for x in [8.0f32, 20.0, 32.0] {
                p.fill(
                    &curve(
                        &[
                            (x - 5.0, 152.0),
                            (x - 2.0, 142.0),
                            (x, 136.0),
                            (x + 2.0, 142.0),
                            (x + 5.0, 152.0),
                        ],
                        true,
                    ),
                    |_, y| mix(c(0xfff8b0), c(0xf06018), (152.0 - y) / 16.0),
                );
            }
        }
        _ => {
            // the lake, through the leaves
            p.fill(
                &[(0.0, 84.0), (150.0, 84.0), (150.0, 118.0), (0.0, 118.0)],
                |x, y| {
                    mix(
                        c(0x90dce0),
                        c(0x3c94a8),
                        ease(0.2, 1.0, (y * 1.2 + (x * 0.2).sin()).sin()),
                    )
                },
            );
            for k in 0..54 {
                let r = |q: f32| noise(k as f32, q);
                let (a, b) = [
                    (0x1c4424, 0x5c9c44),
                    (0x2c5c24, 0x94c454),
                    (0x14343c, 0x3c8c74),
                ][k % 3];
                let (x, y) = (r(405.0) * 160.0 - 5.0, r(406.0) * 74.0);
                leaf(p, (x, y), 10.0 + 8.0 * r(407.0), 0.8 + r(408.0) * 1.6, a, b);
            }
            for k in 0..7 {
                // bark, in strips; each has been asked
                let x = 6.0 + k as f32 * 23.0;
                p.stroke(
                    &curve(
                        &[
                            (x, 0.0),
                            (x + 2.0, 24.0),
                            (x - 1.0, 42.0 + 12.0 * noise(k as f32, 409.0)),
                        ],
                        false,
                    ),
                    |_| 5.0,
                    0x7c4828,
                    1.0,
                );
                p.stroke(
                    &curve(&[(x - 1.0, 0.0), (x + 1.0, 24.0), (x - 2.0, 40.0)], false),
                    |_| 1.4,
                    0xd89868,
                    0.9,
                );
            }
            // the pot; and he lives there
            p.fill(
                &curve(
                    &[
                        (102.0, 128.0),
                        (150.0, 128.0),
                        (156.0, 146.0),
                        (150.0, 172.0),
                        (106.0, 172.0),
                        (98.0, 146.0),
                    ],
                    true,
                ),
                |x, y| {
                    let z = ((x * 0.36).sin() * 3.0 + y - 144.0).abs() < 2.4;
                    mix(
                        c(if z { 0xf8e0a8 } else { 0xc86840 }),
                        c(0x4c2018),
                        0.2 + (x - 100.0) * 0.011,
                    )
                },
            );
            slab(p, (100.0, 124.0, 52.0, 6.0), 0xe08c5c, 0x6c3020);
            let skin = |x: f32, y: f32| {
                mix(
                    c(0xa0f060),
                    c(0x2c7c34),
                    0.3 + (x - 116.0) * 0.02 + (y - 110.0) * 0.02,
                )
            };
            p.fill(
                &curve(
                    &[
                        (116.0, 126.0),
                        (116.0, 116.0),
                        (122.0, 110.0),
                        (134.0, 110.0),
                        (141.0, 116.0),
                        (141.0, 126.0),
                    ],
                    true,
                ),
                skin,
            );
            for x in [121.0f32, 136.0] {
                p.bead(x, 109.0, 4.0, 0x2c7c34, 0x8ce058, 0xd0ff98);
                p.bead(x, 109.0, 2.6, 0x6c4408, 0xffd040, 0xffffff);
                p.stroke(
                    &[(x - 1.6, 109.0), (x + 1.6, 109.0)],
                    |_| 1.3,
                    0x100c08,
                    1.0,
                );
            }
            p.stroke(
                &curve(&[(118.0, 118.0), (128.5, 121.0), (139.0, 118.0)], false),
                |_| 1.0,
                0x1c4c24,
                1.0,
            );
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
    let body = |low: f32| {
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
    let stuff = |dk: u32, lt: u32| {
        move |x: f32, y: f32| {
            mix(
                c(lt),
                c(dk),
                0.24 + (x - 14.0) * 0.005
                    + (y - 150.0) * 0.004
                    + 0.13 * ((x * 0.3 + y * 0.16).sin() + (x * 0.15 - y * 0.1).sin()),
            )
        }
    };
    let hem = |p: &mut Paint, v: &[V], dk: u32, lt: u32, w: f32| {
        let v = curve(v, false);
        p.stroke(&v, |_| w, dk, 1.0);
        p.stroke(
            &v.iter().map(|q| (q.0, q.1 - w * 0.12)).collect::<Vec<V>>(),
            |_| w * 0.6,
            lt,
            1.0,
        );
    };
    // (an apron: they all come to it)
    let apron = |p: &mut Paint, dk: u32, lt: u32, spots: bool| {
        p.on(
            &curve(
                &[
                    (42.0, 200.0),
                    (48.0, 164.0),
                    (64.0, 170.0),
                    (88.0, 170.0),
                    (104.0, 163.0),
                    (110.0, 200.0),
                ],
                true,
            ),
            |x, y| {
                mix(
                    c(lt),
                    c(dk),
                    0.25 + (x - 42.0) * 0.007 + 0.08 * (x * 0.4 + y * 0.2).sin(),
                )
            },
            |p| {
                if spots {
                    for k in 0..14 {
                        let r = |q: f32| noise(k as f32, q);
                        p.soft(
                            48.0 + r(411.0) * 56.0,
                            166.0 + r(412.0) * 20.0,
                            1.4 + 2.4 * r(413.0),
                            1.6,
                            0.0,
                            GLOWS[k % 6].0,
                            0.6,
                        );
                    }
                }
            },
        );
        for (a, b) in [
            ((48.0, 165.0), (53.0, 143.0)),
            ((104.0, 164.0), (100.0, 142.0)),
        ] {
            p.stroke(&[a, b], |_| 4.0, lt, 1.0);
        }
    };
    match t {
        Trade::Drawers => {
            // one side over the other, and the right one
            p.on(&body(10.0), stuff(0x143c34, 0x5ca48c), |p| {
                for k in 0..16 {
                    let (x, y) = (
                        8.0 + (k % 8) as f32 * 19.0 + (k / 8) as f32 * 9.0,
                        160.0 + (k / 8) as f32 * 14.0,
                    );
                    let v: Vec<V> = (0..12)
                        .map(|j| {
                            let a = j as f32 / 11.0 * TAU;
                            (x + a.cos() * 4.0, y + a.sin() * 3.4)
                        })
                        .collect();
                    p.stroke(&v, |_| 0.8, 0xa0d8b8, 0.7);
                }
            });
            hem(
                p,
                &[(94.0, 138.0), (86.0, 152.0), (70.0, 168.0), (56.0, 198.0)],
                0x0c241f,
                0xf0e4c0,
                6.0,
            );
            hem(
                p,
                &[(58.0, 139.0), (66.0, 152.0), (77.0, 162.0)],
                0x0c241f,
                0xf0e4c0,
                6.0,
            );
            p.stroke(&[(100.0, 150.0), (101.0, 176.0)], |_| 1.0, 0xd83c34, 1.0);
            let ring: Vec<V> = (0..=14)
                .map(|j| {
                    let a = j as f32 / 14.0 * TAU;
                    (101.0 + a.cos() * 4.0, 172.0 + a.sin() * 4.0)
                })
                .collect();
            p.stroke(&ring, |_| 3.0, 0x2c7c54, 1.0);
            p.stroke(&ring, |_| 1.4, 0xb0f0c8, 1.0);
        }
        Trade::Tongue => {
            p.on(&body(12.0), stuff(0x34184c, 0x9468b8), |_| {});
            hem(p, &q5(12.0), 0xd0b8a0, 0xfff8ec, 5.0);
            p.chain(&curve(&q5(16.0), false), 5.0, |p, q, _| {
                p.soft(q.0, q.1, 2.6, 2.4, 0.0, 0xfffaf0, 0.9)
            });
            // a tongue, of silver, on a chain. People ask
            p.chain(
                &curve(
                    &[
                        (60.0, 139.0),
                        (67.0, 156.0),
                        (76.0, 163.0),
                        (86.0, 155.0),
                        (93.0, 138.0),
                    ],
                    false,
                ),
                2.4,
                |p, q, _| p.bead(q.0, q.1, 1.0, 0x6c7484, 0xe0e8f4, 0xffffff),
            );
            p.bead(76.0, 167.0, 4.0, 0x6c7484, 0xe0e8f4, 0xffffff);
        }
        Trade::Pot => {
            p.on(&body(5.0), stuff(0x2c4424, 0x90b478), |_| {});
            hem(p, &q5(5.0), 0xc8b89c, 0xfffaec, 5.0);
            apron(p, 0xa89c94, 0xfffcf0, true);
            // (a spoon: one never knows)
            p.stroke(&[(116.0, 198.0), (122.0, 160.0)], |_| 3.4, 0x6c3c20, 1.0);
            p.soft(123.0, 155.0, 5.0, 6.6, 0.16, 0x6c3c20, 1.0);
            p.soft(122.4, 154.6, 3.6, 5.0, 0.16, 0xd0905c, 1.0);
        }
        Trade::Roof => {
            p.on(&body(4.0), stuff(0x141c34, 0x54688c), |p| {
                // burns. That one was a Wednesday
                for (x, y, r) in [
                    (30.0f32, 166.0f32, 5.0f32),
                    (122.0, 162.0, 6.0),
                    (110.0, 178.0, 4.0),
                ] {
                    p.soft(x, y, r * 1.3, r, 0.3, 0xc86c28, 0.8);
                    p.soft(x, y, r, r * 0.76, 0.3, 0x14100f, 1.0);
                }
            });
            for (v, k) in [
                (
                    [
                        (76.0, 153.0),
                        (60.0, 146.0),
                        (54.0, 156.0),
                        (62.0, 166.0),
                        (76.0, 159.0),
                    ],
                    0.1,
                ),
                (
                    [
                        (76.0, 153.0),
                        (92.0, 144.0),
                        (99.0, 154.0),
                        (91.0, 165.0),
                        (76.0, 159.0),
                    ],
                    0.3,
                ),
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| {
                        mix(
                            c(0xe85c4c),
                            c(0x6c1424),
                            k + 0.3 + 0.2 * (x * 0.5 + y * 0.4).sin(),
                        )
                    },
                    |_| {},
                );
            }
            p.bead(76.0, 156.0, 4.6, 0x5c1020, 0xc83c38, 0xff9c80);
            apron(p, 0x4c2c1c, 0xa87448, false);
        }
        Trade::Spice => {
            p.on(&body(3.0), stuff(0x5c2814, 0xe89850), |p| {
                for k in 0..22 {
                    let (x, y) = (
                        4.0 + (k % 11) as f32 * 14.0 + (k / 11) as f32 * 7.0,
                        160.0 + (k / 11) as f32 * 13.0,
                    );
                    leaf(p, (x, y), 4.4, 0.8, 0x9c3c20, 0xffe0a0);
                }
            });
            hem(p, &q5(3.0), 0x7c4410, 0xf8d070, 5.0);
            // nutmegs, and cloves; it is not only for show
            p.chain(
                &curve(
                    &[
                        (60.0, 142.0),
                        (64.0, 158.0),
                        (76.0, 167.0),
                        (88.0, 157.0),
                        (94.0, 141.0),
                    ],
                    false,
                ),
                5.0,
                |p, q, k| {
                    if k % 3 == 1 {
                        p.gold(q.0, q.1, 1.9)
                    } else {
                        p.bead(q.0, q.1, 2.7, 0x3c1c10, 0x9c5c34, 0xe8b080)
                    }
                },
            );
        }
        Trade::Phials => {
            p.on(&body(8.0), stuff(0xa8947c, 0xfffaec), |_| {});
            for k in 0..8 {
                // it takes two people, in the morning
                let k = k as f32 * 5.6;
                p.stroke(
                    &curve(
                        &[
                            (98.0 + k * 0.5, 141.0 + k * 0.2),
                            (90.0 + k, 164.0 + k * 0.4),
                            (56.0 + k, 200.0),
                        ],
                        false,
                    ),
                    |_| 1.8,
                    0xb8a48c,
                    0.8,
                );
            }
            hem(
                p,
                &[(97.0, 140.0), (88.0, 158.0), (68.0, 178.0), (46.0, 200.0)],
                0x5c1430,
                0xb83c68,
                6.0,
            );
            hem(p, &q5(8.0), 0xb8a48c, 0xfffcf4, 3.0);
            p.gold(57.0, 146.0, 4.6);
            p.bead(57.0, 146.0, 2.6, 0x14486c, 0x5cb0e8, 0xffffff);
        }
        Trade::Cart => {
            // his coat, too. It has been taken in; and let out again
            p.on(&body(9.0), stuff(0x142458, 0x4c78c0), |p| {
                for s in [-1.0f32, 1.0] {
                    for k in 0..4 {
                        p.gold(76.0 + s * 26.0, 164.0 + k as f32 * 9.0, 2.5);
                    }
                }
            });
            for s in [-1.0f32, 1.0] {
                p.on(
                    &curve(
                        &[
                            (76.0 + s * 16.0, 138.0),
                            (76.0 + s * 34.0, 150.0),
                            (76.0 + s * 27.0, 165.0),
                            (76.0 + s * 9.0, 178.0),
                        ],
                        true,
                    ),
                    |x, _| mix(c(0xf0bc50), c(0x9c5c20), 0.4 + (x - 76.0) * 0.012),
                    |_| {},
                );
            }
            // a neckcloth, clean this morning; a ring, on a string
            for s in [-1.0f32, 1.0] {
                leaf(
                    p,
                    (76.0 + s * 8.0, 158.0),
                    10.0,
                    1.57 - s * 0.7,
                    0xb8a89c,
                    0xfffaf0,
                );
            }
            p.bead(76.0, 151.0, 4.4, 0xb8a89c, 0xfffaf0, 0xffffff);
            let ring: Vec<V> = (0..=14)
                .map(|k| {
                    let a = k as f32 / 14.0 * TAU;
                    (76.0 + a.cos() * 3.8, 176.0 + a.sin() * 3.8)
                })
                .collect();
            p.stroke(&[(76.0, 160.0), (76.0, 172.0)], |_| 0.8, 0x6c3c20, 1.0);
            p.stroke(&ring, |_| 2.2, 0x8c5414, 1.0);
            p.stroke(&ring, |_| 1.0, 0xffe080, 1.0);
        }
        Trade::Pail => {
            p.on(&body(3.0), stuff(0x3c2c20, 0x94704c), |p| {
                for (x, y) in [(34.0f32, 172.0f32), (118.0, 168.0)] {
                    // (mended; by himself)
                    p.fill(
                        &[
                            (x, y),
                            (x + 13.0, y - 2.0),
                            (x + 14.0, y + 11.0),
                            (x + 1.0, y + 12.0),
                        ],
                        |_, _| c(0x5c6c4c),
                    );
                    for k in 0..4 {
                        let u = k as f32 * 3.6;
                        p.stroke(
                            &[(x + 1.0 + u, y - 2.4), (x + 2.0 + u, y + 1.4)],
                            |_| 0.9,
                            0xe8dcb8,
                            1.0,
                        );
                    }
                }
            });
            // a red neckerchief, and the yoke for two pails
            p.on(
                &curve(
                    &[
                        (52.0, 143.0),
                        (76.0, 153.0),
                        (99.0, 142.0),
                        (92.0, 158.0),
                        (78.0, 172.0),
                        (62.0, 159.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0xd85038),
                        c(0x6c1c1c),
                        0.3 + 0.2 * (x * 0.4 + y * 0.3).sin() + (x - 60.0) * 0.008,
                    )
                },
                |p| {
                    for k in 0..12 {
                        p.soft(
                            58.0 + (k % 4) as f32 * 11.0,
                            149.0 + (k / 4) as f32 * 6.0,
                            1.0,
                            1.0,
                            0.0,
                            0xffe8d0,
                            0.9,
                        );
                    }
                },
            );
        }
        Trade::Still => {
            p.on(&body(9.0), stuff(0x8c5c1c, 0xfcdc80), |p| {
                for x in [42.0f32, 110.0] {
                    p.stroke(&[(x, 146.0), (x, 200.0)], |_| 5.0, 0xb87c2c, 0.7);
                    p.stroke(&[(x, 146.0), (x, 200.0)], |_| 1.6, 0xffffd8, 0.9);
                }
            });
            hem(p, &q5(9.0), 0x5c2c14, 0xfff0c0, 4.4);
            p.stroke(&[(76.0, 160.0), (76.0, 200.0)], |_| 2.0, 0x8c5c1c, 1.0);
            for k in 0..3 {
                p.bead(
                    76.0,
                    165.0 + k as f32 * 7.0,
                    1.8,
                    0x14587c,
                    0x5cb8e0,
                    0xffffff,
                );
            }
        }
        _ => {
            p.on(&body(0.0), stuff(0x0c3c4c, 0x48b0b8), |p| {
                for k in 0..24 {
                    let (x, y) = (2.0 + (k % 12) as f32 * 13.0, 164.0 + (k / 12) as f32 * 14.0);
                    p.fill(
                        &[(x, y - 5.0), (x + 5.0, y), (x, y + 5.0), (x - 5.0, y)],
                        |_, _| c(0xf8b840),
                    );
                    p.fill(
                        &[(x, y - 2.4), (x + 2.4, y), (x, y + 2.4), (x - 2.4, y)],
                        |_, _| c(0xc83c28),
                    );
                }
            });
            // a collar, of beads, row on row: each was a baby that she saw into the world
            for (row, col) in [
                (0x8c1c18, 0xf05038),
                (0xb0a890, 0xfffcf0),
                (0x14507c, 0x50a8f0),
                (0xa06808, 0xffcc40),
                (0x8c1c18, 0xf05038),
                (0xb0a890, 0xfffcf0),
            ]
            .into_iter()
            .enumerate()
            {
                let d = row as f32 * 3.4;
                let v = curve(
                    &[
                        (59.0 - d * 0.9, 134.0 + d * 0.6),
                        (66.0 - d * 0.4, 144.0 + d),
                        (76.5, 147.4 + d * 1.15),
                        (87.0 + d * 0.4, 143.0 + d),
                        (94.0 + d * 0.9, 133.0 + d * 0.6),
                    ],
                    false,
                );
                p.chain(&v, 3.3, |p, q, _| {
                    p.bead(q.0, q.1, 1.9, col.0, col.1, 0xffffff)
                });
            }
        }
    }
}

pub(super) fn worn(p: &mut Paint, l: &Look) {
    let (w, t) = (l.shape[3].0, l.turn);
    p.bones = Some(Bones {
        long: 1.0,
        wide: 1.0,
        jaw: 1.0,
        turn: t,
    });
    years(p, l);
    p.bones = None;
    if l.hair != Hair::Bald {
        super::elves::hair_before(p, l);
    }
    round_ears(p, l);
    let ear = |s: f32| (s * (l.shape[4].0 + 0.6), 12.0);
    // cloth, wound: a roll of it, lit above
    let roll = |p: &mut Paint, v: &[V], w: f32, dk: u32, md: u32, lt: u32| {
        let v = curve(v, false);
        p.stroke(&v, |t| w * (0.55 + 0.5 * (t * PI).sin()), dk, 1.0);
        p.stroke(
            &v.iter().map(|q| (q.0 - 0.6, q.1 - 0.8)).collect::<Vec<V>>(),
            |t| w * 0.8 * (0.55 + 0.5 * (t * PI).sin()),
            md,
            1.0,
        );
        p.stroke(
            &v.iter()
                .map(|q| (q.0 - 1.0, q.1 - w * 0.22))
                .collect::<Vec<V>>(),
            |t| w * 0.3 * (t * PI).sin(),
            lt,
            0.95,
        );
    };
    match l.trade {
        Trade::Drawers => {
            // a knot, and a pin; and behind the ear the brush she writes with
            let knot: Vec<V> = (0..20)
                .map(|j| {
                    let a = j as f32 / 20.0 * TAU;
                    (2.0 + a.cos() * 12.0, -50.0 + a.sin() * 8.4)
                })
                .collect();
            p.fill(&knot, |x, y| {
                mix(c(l.hue[1]), c(l.hue[0]), 0.3 + (x + y + 48.0) * 0.024)
            });
            for k in 0..5 {
                let r = 2.0 + k as f32 * 2.2;
                let v: Vec<V> = (0..9)
                    .map(|j| {
                        let a = 2.6 + j as f32 / 8.0 * 3.0;
                        (2.0 + a.cos() * r, -50.0 + a.sin() * r * 0.7)
                    })
                    .collect();
                p.stroke(&v, |t| 1.1 * (t * PI).sin(), l.hue[2], 0.8);
            }
            p.stroke(&[(-20.0, -45.0), (24.0, -54.0)], |_| 3.0, 0x1c4c34, 1.0);
            p.stroke(&[(-20.0, -45.6), (24.0, -54.6)], |_| 1.4, 0x90e0b0, 1.0);
            p.bead(-21.0, -45.0, 3.4, 0x8c1c18, 0xf05844, 0xffd0b8);
            for k in 0..3 {
                p.pearl(-21.0, -40.6 + k as f32 * 3.2, 1.3);
            }
            for (s, d) in [(-1.0f32, 0.0f32), (1.0, 2.0)] {
                // (white, there; and there. She calls them Autumn, and Accounts)
                p.stroke(
                    &curve(
                        &[
                            (s * 5.0, -36.0 - d),
                            (s * (w - 6.0), -30.0),
                            (s * (w + 1.0), -14.0),
                            (s * (w + 1.0), 0.0),
                        ],
                        false,
                    ),
                    |t| 3.0 * (t * PI).sin(),
                    0xe8e4ec,
                    0.8,
                );
            }
            p.stroke(&[(w + 13.0, -20.0), (w + 1.0, 4.0)], |_| 2.6, 0x6c2c18, 1.0);
            p.stroke(
                &[(w + 13.0, -20.0), (w + 16.0, -27.0)],
                |t| 4.0 * (1.0 - t) + 0.4,
                0x1c161c,
                1.0,
            );
            for s in [-1.0f32, 1.0] {
                p.bead(ear(s).0, ear(s).1, 2.2, 0x1c5c3c, 0x70d0a0, 0xe8fff0);
            }
        }
        Trade::Tongue => {
            // a comb; and one curl that is shorter than it was
            for k in -2i32..=2 {
                let x = 9.0 + k as f32 * 4.4;
                p.stroke(
                    &[(x, -40.0), (x * 1.1, -53.0 + (k * k) as f32 * 0.9)],
                    |_| 2.8,
                    0x5c3014,
                    1.0,
                );
                p.stroke(
                    &[
                        (x - 0.6, -40.0),
                        (x * 1.1 - 0.6, -53.0 + (k * k) as f32 * 0.9),
                    ],
                    |_| 1.0,
                    0xe8a860,
                    1.0,
                );
                p.pearl(x * 1.1, -54.0 + (k * k) as f32 * 0.9, 1.9);
            }
            p.stroke(
                &curve(
                    &[(9.0, -30.0), (14.0, -24.0), (19.0, -23.0), (17.0, -19.0)],
                    false,
                ),
                |t| 2.4 * (1.0 - t) + 0.6,
                0x241014,
                1.0,
            );
            for s in [-1.0f32, 1.0] {
                let (x, y) = ear(s);
                let hoop: Vec<V> = (0..=14)
                    .map(|k| {
                        let a = k as f32 / 14.0 * TAU;
                        (x + a.cos() * 3.6, y + 4.6 + a.sin() * 4.6)
                    })
                    .collect();
                p.stroke(&hoop, |_| 2.0, 0x6c7484, 1.0);
                p.stroke(&hoop, |_| 1.0, 0xf4f8ff, 1.0);
            }
            // (soot: on the side where it went off)
            p.soft(16.0 + t * 0.7, -15.0, 6.0, 3.0, -0.3, 0x4c3430, 0.3);
            p.soft(-8.0, 26.8, 0.9, 0.9, 0.0, 0x3c1c18, 1.0);
        }
        Trade::Pot => {
            // a cap, with a frill to it; and it has been in the pot
            let cap = curve(
                &[
                    (-w - 3.0, -20.0),
                    (-w - 6.0, -38.0),
                    (-16.0, -53.0),
                    (4.0, -57.0),
                    (20.0, -52.0),
                    (w + 6.0, -36.0),
                    (w + 3.0, -20.0),
                    (12.0, -30.0),
                    (-12.0, -30.0),
                ],
                true,
            );
            p.on(
                &cap,
                |x, y| {
                    mix(
                        c(0xfffcf0),
                        c(0xa89ca4),
                        0.24 + x * 0.013 + 0.12 * (x * 0.4 - y * 0.2).sin(),
                    )
                },
                |p| {
                    p.soft(12.0, -48.0, 8.0, 5.0, 0.3, 0x90d868, 0.5);
                },
            );
            for k in 0..17 {
                let u = k as f32 / 16.0 * 2.0 - 1.0;
                let (x, y) = (u * (w + 4.0), -31.0 + u * u * 13.0);
                p.bead(x, y, 3.6, 0xb0a4ac, 0xf8f4ec, 0xffffff);
            }
            hem_ribbon(p, w);
            curls(
                p,
                l,
                &[
                    (-w + 1.0, -14.0),
                    (-w - 1.0, -8.0),
                    (w - 1.0, -13.0),
                    (w + 1.0, -7.0),
                    (-17.0, -23.0),
                    (15.0, -24.0),
                ],
                3.6,
            );
            for s in [-1.0f32, 1.0] {
                p.soft(s * 16.0 + t * 0.7, 12.0, 7.0, 5.0, 0.0, 0xf06c58, 0.45);
            }
            p.soft(t * 0.9, l.nose.0 - 2.6, 3.6, 2.8, 0.0, 0xf07864, 0.5);
        }
        Trade::Roof => {
            // up, all of it, and it has not come down since
            sides(p, l);
            for k in 0..46 {
                let u = k as f32 / 45.0 * 2.0 - 1.0;
                let r = |q: f32| noise(k as f32, q);
                let a = (u * (w - 1.0), -33.0 + u * u * 15.0);
                let h = 14.0 + 12.0 * r(421.0);
                let b = (
                    a.0 * 1.3 + u * 9.0 + (r(422.0) - 0.5) * 8.0,
                    a.1 - h * (1.0 - u * u * 0.45),
                );
                let m = (
                    (a.0 + b.0) * 0.5 + (r(423.0) - 0.5) * 6.0,
                    (a.1 + b.1) * 0.5,
                );
                p.stroke(
                    &curve(&[a, m, b], false),
                    |t| 3.4 * (1.0 - t) + 0.5,
                    l.hue[[1, 0, 2, 1][k % 4]],
                    0.95,
                );
            }
            for k in 0..12 {
                let u = k as f32 / 11.0 * 2.0 - 1.0;
                let q = (
                    u * (w + 6.0),
                    -52.0 + u * u * 18.0 - 5.0 * noise(k as f32, 424.0),
                );
                p.soft(q.0, q.1, 1.6, 1.4, 0.0, [0x2c2024, 0xf08030][k % 2], 0.9);
            }
            // soot; and where the goggles were, not
            for s in [-1.0f32, 1.0] {
                p.soft(s * 17.0 + t * 0.7, 16.0, 7.0, 5.0, 0.3 * s, 0x3c2c2c, 0.42);
                p.soft(
                    s * 13.0 + t * 0.8,
                    -18.0,
                    8.0,
                    3.6,
                    -0.2 * s,
                    0x3c2c2c,
                    0.42,
                );
                let x = s * l.eye.0 + t * 0.8;
                let ring: Vec<V> = (0..=18)
                    .map(|k| {
                        let a = k as f32 / 18.0 * TAU;
                        (x + a.cos() * 10.6, a.sin() * 9.6)
                    })
                    .collect();
                p.stroke(&ring, |_| 1.3, 0x4c3834, 0.4);
            }
            p.soft(t * 0.9 - 2.0, l.nose.0 - 2.0, 3.4, 2.4, 0.0, 0x2c2024, 0.6);
            whiskers(p, l, 1.1, -0.5);
            for k in 0..34 {
                // a beard: he had a longer one on Tuesday
                let u = k as f32 / 33.0 * 2.0 - 1.0;
                let y = l.shape[8].1 - 6.0 - u * u * 4.0;
                p.stroke(
                    &curve(
                        &[
                            (u * 10.0 + t * 0.6, y),
                            (u * 11.0 + t * 0.4 + 0.8, y + 8.0),
                            (
                                u * 7.0 + t * 0.3 + 2.0,
                                y + 13.0 + 6.0 * noise(k as f32, 425.0) * (1.0 - u * u),
                            ),
                        ],
                        false,
                    ),
                    |t| 2.4 * (1.0 - t) + 0.4,
                    l.hue[[1, 2, 0][k % 3]],
                    0.95,
                );
            }
        }
        Trade::Spice => {
            // a scarf, over; and a second, round: against the pepper
            for s in [-1.0f32, 1.0] {
                p.on(
                    &curve(
                        &[
                            (0.0, -51.0),
                            (s * 14.0, -48.0),
                            (s * (w + 5.0), -34.0),
                            (s * (w + 9.0), -6.0),
                            (s * (w + 8.0), 26.0),
                            (s * (w + 14.0), 80.0),
                            (s * (w - 9.0), 80.0),
                            (s * (w - 3.0), 40.0),
                            (s * (w + 1.4), 12.0),
                            (s * (w + 1.6), -8.0),
                            (s * (w - 4.0), -26.0),
                            (0.0, -34.0),
                        ],
                        true,
                    ),
                    |x, y| {
                        mix(
                            c(0xf8a040),
                            c(0x7c2c18),
                            0.36 + 0.26 * (x * s * 0.5 - y * 0.1).sin() + x * 0.007,
                        )
                    },
                    |p| {
                        for k in 0..26 {
                            let r = |q: f32| noise(k as f32, q);
                            leaf(
                                p,
                                (s * r(431.0) * 44.0, r(432.0) * 128.0 - 50.0),
                                3.4,
                                r(433.0) * 6.0,
                                0x7c1c1c,
                                0xffe8a8,
                            );
                        }
                    },
                );
            }
            roll(
                p,
                &[
                    (-w - 4.0, -20.0),
                    (-12.0, -38.0),
                    (12.0, -38.0),
                    (w + 4.0, -20.0),
                ],
                9.0,
                0x5c1424,
                0xb03448,
                0xf88c80,
            );
            for k in 0..11 {
                let u = k as f32 / 10.0 * 2.0 - 1.0;
                p.gold(u * (w - 1.0), -30.0 + u * u * 15.0, 1.7);
            }
            p.bead(t * 0.9, -28.0, 3.0, 0x0c4c34, 0x34b888, 0xe0fff0);
            // cinnamon. It is where one can find it
            for k in 0..2 {
                let y = -34.0 + k as f32 * 4.0;
                p.stroke(
                    &[(w - 7.0, y - 3.0), (w + 13.0, y - 17.0)],
                    |_| 3.4,
                    0x5c2c14,
                    1.0,
                );
                p.stroke(
                    &[(w - 7.0, y - 4.0), (w + 13.0, y - 18.0)],
                    |_| 1.2,
                    0xd8905c,
                    1.0,
                );
            }
            p.gold(-l.nose.2 * 0.84 + t * 0.84, l.nose.0 - 2.2, 1.3);
        }
        Trade::Phials => {
            // a wall of curls: it is not all hers. It is all paid for
            for row in 0..5 {
                let r = row as f32;
                let n = 13 - row;
                for k in 0..n {
                    let u = k as f32 / (n - 1) as f32 * 2.0 - 1.0;
                    let (x, y) = (
                        u * (w + 1.0 - r * 2.0),
                        -30.0 - r * 6.4 + u * u * (13.0 - r),
                    );
                    p.bead(
                        x,
                        y,
                        4.0,
                        l.hue[0],
                        mixed(l.hue[1], l.hue[0], 0.2 + u * 0.3),
                        l.hue[2],
                    );
                    p.soft(x + 0.4, y + 0.5, 1.5, 1.5, 0.0, l.hue[0], 0.95);
                }
            }
            let band = curve(
                &[
                    (-w - 2.0, -13.0),
                    (-14.0, -26.0),
                    (t * 0.6, -29.0),
                    (14.0, -26.0),
                    (w + 2.0, -13.0),
                ],
                false,
            );
            p.stroke(&band, |_| 3.0, 0x7c4c10, 1.0);
            p.stroke(&band, |_| 1.8, 0xf8d068, 1.0);
            for s in [-1.0f32, 1.0] {
                let e = ear(s);
                p.gold(e.0, e.1, 2.2);
                p.bead(e.0, e.1 + 5.0, 2.8, 0x14486c, 0x5cb0e8, 0xffffff);
                p.pearl(e.0, e.1 + 9.8, 1.6);
            }
        }
        Trade::Cart => {
            // the Doctor's hat: it comes down to her ears, so she wears it back
            let crown = curve(
                &[
                    (-20.0, -34.0),
                    (-21.0, -47.0),
                    (-24.0, -56.5),
                    (0.0, -58.5),
                    (26.0, -55.5),
                    (22.0, -47.0),
                    (22.0, -34.0),
                    (0.0, -38.0),
                ],
                true,
            );
            p.on(
                &crown,
                |x, y| {
                    mix(
                        c(0x6c6478),
                        c(0x18141f),
                        0.34 + (x + 6.0) * 0.016 + 0.07 * (y * 0.5 + x * 0.2).sin(),
                    )
                },
                |p| {
                    p.stroke(&[(-15.0, -55.0), (-13.5, -44.0)], |_| 3.6, 0xa8a0b8, 0.5);
                    // (it has been sat upon)
                    p.stroke(
                        &curve(&[(6.0, -53.0), (14.0, -50.0), (24.0, -51.5)], false),
                        |t| 1.6 * (t * PI).sin(),
                        0x0c0a10,
                        0.8,
                    );
                },
            );
            let band = curve(&[(-21.0, -38.6), (0.0, -42.0), (22.0, -38.6)], false);
            p.stroke(&band, |_| 7.0, 0x1c4c9c, 1.0);
            p.stroke(&band, |_| 3.0, 0x64a8f0, 1.0);
            // one of the bottles is stuck in the band
            p.bead(14.0, -45.0, 4.2, 0x0c2c8c, 0x4c9cff, 0xffffff);
            p.stroke(&[(14.0, -49.0), (14.4, -54.0)], |_| 3.0, 0x64a8f0, 1.0);
            p.stroke(&[(14.4, -54.0), (14.6, -57.0)], |_| 3.6, 0xb07c48, 1.0);
            let brim = curve(
                &[
                    (-w - 11.0, -34.0),
                    (-18.0, -34.0),
                    (0.0, -35.4),
                    (18.0, -34.0),
                    (w + 11.0, -34.0),
                ],
                false,
            );
            p.stroke(&brim, |t| 3.0 + 4.6 * (t * PI).sin(), 0x100c14, 1.0);
            p.stroke(
                &brim
                    .iter()
                    .map(|q| (q.0 - 0.6, q.1 - 1.4))
                    .collect::<Vec<V>>(),
                |t| 1.6 * (t * PI).sin(),
                0x8c849c,
                0.9,
            );
            for s in [-1.0f32, 1.0] {
                let e = ear(s);
                p.bead(e.0, e.1 + 1.0, 2.2, 0x1c4c9c, 0x70b8ff, 0xffffff);
            }
        }
        Trade::Pail => {
            sides(p, l);
            // a knitted cap. It has a hole, which is where he scratches
            let cap = curve(
                &[
                    (-w - 1.0, -22.0),
                    (-w - 1.0, -38.0),
                    (-15.0, -54.0),
                    (3.0, -58.0),
                    (18.0, -53.0),
                    (w + 1.0, -38.0),
                    (w + 1.0, -22.0),
                    (0.0, -30.0),
                ],
                true,
            );
            p.on(
                &cap,
                |x, y| {
                    let rib = 0.14 * (x * 1.5 + (y * 0.9).sin()).sin();
                    mix(c(0x6c8c94), c(0x1c3440), 0.34 + x * 0.013 + rib)
                },
                |p| {
                    p.soft(10.0, -46.0, 3.4, 2.4, 0.3, 0xc88464, 1.0);
                },
            );
            roll(
                p,
                &[
                    (-w - 3.0, -21.0),
                    (-12.0, -32.0),
                    (12.0, -32.0),
                    (w + 3.0, -21.0),
                ],
                12.0,
                0x5c2818,
                0xb0583c,
                0xe89c74,
            );
            // grey; it goes all the way round, and he has never seen what is under it
            let chin = l.shape[8].1;
            for s in [-1.0f32, 1.0] {
                strands(
                    p,
                    l,
                    &[
                        (s * (w - 2.0), 6.0),
                        (s * (w - 5.0), 22.0),
                        (s * 13.0, 34.0),
                        (0.0, chin - 6.0),
                    ],
                    &[
                        (s * (w + 3.0), 6.0),
                        (s * (w + 4.0), 24.0),
                        (s * 22.0, 44.0),
                        (s * 2.0, chin + 12.0),
                    ],
                    17,
                    0.8,
                    if s < 0.0 { 0.0 } else { 0.14 },
                );
            }
            whiskers(p, l, 1.4, -0.3);
            p.soft(t * 0.9, l.nose.0 - 3.0, 4.6, 3.6, 0.0, 0xd8644c, 0.4);
        }
        Trade::Still => {
            sides(p, l);
            let (a, b, d) = (0x8c5414, 0xf0bc48, 0xfff4b8);
            p.fill(
                &curve(
                    &[
                        (-w - 2.0, -20.0),
                        (-w - 2.0, -38.0),
                        (-10.0, -53.0),
                        (10.0, -53.0),
                        (w + 2.0, -38.0),
                        (w + 2.0, -20.0),
                        (0.0, -27.0),
                    ],
                    true,
                ),
                |x, _| mix(c(b), c(a), 0.5 + x * 0.014),
            );
            roll(
                p,
                &[(-22.0, -40.0), (-8.0, -53.0), (14.0, -51.0), (26.0, -38.0)],
                11.0,
                a,
                b,
                d,
            );
            roll(
                p,
                &[
                    (w + 3.0, -38.0),
                    (12.0, -48.0),
                    (-10.0, -44.0),
                    (-w - 3.0, -28.0),
                ],
                11.0,
                a,
                b,
                d,
            );
            roll(
                p,
                &[
                    (-w - 3.0, -34.0),
                    (-12.0, -42.0),
                    (10.0, -38.0),
                    (w + 4.0, -22.0),
                ],
                11.0,
                a,
                b,
                d,
            );
            roll(
                p,
                &[
                    (w + 4.0, -30.0),
                    (10.0, -33.0),
                    (-10.0, -30.0),
                    (-w - 4.0, -19.0),
                ],
                10.0,
                a,
                b,
                d,
            );
            p.bead(t * 0.8, -37.0, 5.0, 0x5c3408, 0xf8d068, 0xffffff);
            p.bead(t * 0.8, -37.0, 3.2, 0x14587c, 0x5cc8f0, 0xffffff);
            // black, and oiled, and there is a great deal of thought in it
            let chin = l.shape[8].1;
            for s in [-1.0f32, 1.0] {
                strands(
                    p,
                    l,
                    &[
                        (s * (w - 1.6), 3.0),
                        (s * (w - 6.0), 20.0),
                        (s * 13.0, 32.0),
                        (s * 1.0, chin - 6.0),
                        (0.0, chin + 6.0),
                    ],
                    &[
                        (s * (w + 1.0), 3.0),
                        (s * (w + 0.6), 20.0),
                        (s * 19.0, 37.0),
                        (s * 9.0, chin + 7.0),
                        (0.0, chin + 17.0),
                    ],
                    15,
                    0.0,
                    if s < 0.0 { 0.0 } else { 0.14 },
                );
            }
            whiskers(p, l, 1.25, 0.7);
        }
        _ => {
            // tied high; it is for Sundays, and for when somebody is ill
            let (a, b, d) = (0x0c4854, 0x34a8b0, 0xb0f4f0);
            p.fill(
                &curve(
                    &[
                        (-w - 1.0, -18.0),
                        (-w - 3.0, -36.0),
                        (-14.0, -54.0),
                        (8.0, -58.0),
                        (22.0, -48.0),
                        (w + 3.0, -34.0),
                        (w + 1.0, -18.0),
                        (0.0, -27.0),
                    ],
                    true,
                ),
                |x, _| mix(c(b), c(a), 0.4 + x * 0.014),
            );
            roll(
                p,
                &[
                    (-w - 2.0, -24.0),
                    (-12.0, -36.0),
                    (10.0, -36.0),
                    (w + 2.0, -24.0),
                ],
                11.0,
                a,
                b,
                d,
            );
            roll(
                p,
                &[(-22.0, -36.0), (-8.0, -48.0), (12.0, -50.0), (24.0, -40.0)],
                12.0,
                a,
                b,
                d,
            );
            for v in [
                [
                    (5.0, -46.0),
                    (-4.0, -60.0),
                    (-15.0, -61.0),
                    (-13.0, -52.0),
                    (0.0, -44.0),
                ],
                [
                    (6.0, -46.0),
                    (12.0, -62.0),
                    (25.0, -62.0),
                    (24.0, -51.0),
                    (12.0, -44.0),
                ],
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| mix(c(d), c(a), 0.42 + 0.3 * (x * 0.5 + y * 0.4).sin()),
                    |_| {},
                );
            }
            p.bead(6.0, -46.0, 5.0, a, b, d);
            for k in 0..9 {
                let u = k as f32 / 8.0 * 2.0 - 1.0;
                let (x, y) = (u * (w - 2.0), -31.5 + u * u * 9.0);
                p.fill(
                    &[(x, y - 3.0), (x + 2.8, y), (x, y + 3.0), (x - 2.8, y)],
                    |_, _| c(0xf8c048),
                );
            }
            // a sprig. The frog chose it
            for k in 0..5 {
                leaf(
                    p,
                    (w - 1.0 + k as f32 * 2.2, -27.0 - k as f32 * 4.0),
                    6.0,
                    -1.0 + if k % 2 == 0 { 0.7 } else { -0.7 },
                    0x2c5c24,
                    0xa8e068,
                );
            }
            for s in [-1.0f32, 1.0] {
                let e = ear(s);
                let disc: Vec<V> = (0..18)
                    .map(|k| {
                        let a = k as f32 / 18.0 * TAU;
                        (e.0 + a.cos() * 5.4, e.1 + 5.0 + a.sin() * 6.0)
                    })
                    .collect();
                p.fill(&disc, |x, _| {
                    mix(c(0xffe890), c(0x9c6418), 0.4 + (x - e.0) * 0.08)
                });
                p.bead(e.0, e.1 + 5.0, 2.6, 0x8c1c18, 0xf05038, 0xffffff);
            }
            star_dot(p, t);
        }
    }
}
/// The ribbon of a cap.
fn hem_ribbon(p: &mut Paint, w: f32) {
    let v = curve(
        &[
            (-w - 4.0, -24.0),
            (-12.0, -36.0),
            (12.0, -36.0),
            (w + 4.0, -24.0),
        ],
        false,
    );
    p.stroke(&v, |_| 3.6, 0x3c5c2c, 1.0);
    p.stroke(&v, |_| 1.6, 0xa8d080, 1.0);
}
/// Three spots of white, between the brows.
fn star_dot(p: &mut Paint, t: f32) {
    for (x, y) in [(0.0f32, -14.0f32), (-2.4, -17.6), (2.4, -17.6)] {
        p.soft(x + t * 0.95, y, 1.0, 1.0, 0.0, 0xfff8e8, 1.0);
    }
}
