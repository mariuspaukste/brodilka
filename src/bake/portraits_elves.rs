//! The elves who speak in quests: *The Tree That Forgot*, *The Moon Does Not
//! Look Up*, *The Twelfth Game*. Faces like those of Velaquara, from the bones
//! out; and then what only elves have, which is the ears, and the time.
use super::*;

/// Nimlothiel, under the golden tree. It is not the season.
pub(super) const NIMLOTHIEL: Look = Look {
    trade: Trade::Leaves,
    skin: Skin {
        deep: 0x5c3018,
        dark: 0x9c6438,
        mid: 0xc88c58,
        lit: 0xe8b47c,
        high: 0xffe0a8,
        blush: 0xd0704c,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (21.8, -26.0),
        (24.0, -10.0),
        (24.2, 4.0),
        (21.7, 16.0),
        (15.2, 27.4),
        (7.0, 35.6),
        (0.0, 38.6),
    ],
    turn: 3.4,
    tilt: 0.07,
    eye: (12.0, 8.5, 4.0, -1.7, 2.4),
    iris: (0x4c3408, 0xd8a030),
    lash: 1.0,
    brow: (-10.1, 2.8, 0.1, 1.7),
    brow_col: 0x6c3418,
    nose: (15.6, 1.9, 4.4, 2.5, 0.0),
    mouth: (24.6, 7.6, 0.7, 2.5, 3.5, 0.0),
    lips: [0xd87c60, 0xa04838, 0xb45444],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Long,
    hue: [0x6c2c10, 0xc06824, 0xffd070],
    beard: 0,
};
/// Istiriel: most people talk.
pub(super) const ISTIRIEL: Look = Look {
    trade: Trade::Stars,
    skin: Skin {
        deep: 0x241830,
        dark: 0x4c3854,
        mid: 0x785870,
        lit: 0x9c7888,
        high: 0xd4b0b8,
        blush: 0xa05c74,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (21.4, -26.0),
        (23.6, -10.0),
        (23.8, 4.0),
        (20.5, 16.0),
        (14.0, 27.4),
        (6.4, 37.4),
        (0.0, 40.4),
    ],
    turn: -3.4,
    tilt: -0.05,
    eye: (11.9, 8.7, 3.7, -2.3, 2.8),
    iris: (0x3c4c84, 0xb8d0ff),
    lash: 1.0,
    brow: (-10.3, 2.9, -1.1, 1.6),
    brow_col: 0xdcd8ec,
    nose: (16.8, 1.9, 4.6, 2.6, 0.0),
    mouth: (25.8, 7.8, 0.8, 2.6, 3.7, 0.0),
    lips: [0xb06484, 0x743c58, 0x884868],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Up,
    hue: [0x7c7c98, 0xc0c0d8, 0xffffff],
    beard: 0,
};
/// Telemmar, and one more board.
pub(super) const TELEMMAR: Look = Look {
    trade: Trade::Yard,
    skin: Skin {
        deep: 0x84503c,
        dark: 0xb47c58,
        mid: 0xdca880,
        lit: 0xf4cca0,
        high: 0xfff0d0,
        blush: 0xd88464,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (22.4, -26.0),
        (24.6, -10.0),
        (24.8, 4.0),
        (24.3, 16.0),
        (17.8, 27.4),
        (9.6, 37.8),
        (0.0, 40.8),
    ],
    turn: -3.0,
    tilt: 0.05,
    eye: (12.0, 7.8, 3.3, -0.7, 2.2),
    iris: (0x1c3c4c, 0x68a8b8),
    lash: 0.3,
    brow: (-8.5, 1.5, 0.1, 2.7),
    brow_col: 0x94683c,
    nose: (17.0, 2.3, 5.2, 3.0, 0.0),
    mouth: (26.6, 8.4, 0.3, 1.8, 2.8, 0.0),
    lips: [0xcc8468, 0x985444, 0xa8604c],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Oiled,
    hue: [0x94703c, 0xd8b070, 0xfff0b8],
    beard: 0,
};
/// Ailinel, the keeper of a moon that is not there.
pub(super) const AILINEL: Look = Look {
    trade: Trade::Well,
    skin: Skin {
        deep: 0x746080,
        dark: 0xb09cb4,
        mid: 0xdcc8d0,
        lit: 0xf4e6e6,
        high: 0xffffff,
        blush: 0xe0a0ac,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (21.2, -26.0),
        (23.4, -10.0),
        (23.6, 4.0),
        (20.7, 16.0),
        (14.2, 27.4),
        (6.6, 35.0),
        (0.0, 38.0),
    ],
    turn: 4.0,
    tilt: 0.09,
    eye: (11.9, 8.6, 4.3, -0.7, 2.4),
    iris: (0x1c3468, 0x6c9ce0),
    lash: 1.0,
    brow: (-10.7, 1.7, 1.1, 1.5),
    brow_col: 0x282440,
    nose: (15.2, 1.8, 4.2, 2.4, 0.0),
    mouth: (24.0, 6.9, 0.1, 2.5, 3.5, 0.0),
    lips: [0xd07c8c, 0x944860, 0xa85870],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Long,
    hue: [0x10142c, 0x2c3868, 0x88a4e0],
    beard: 0,
};
/// Silme, who has never looked up before. It goes all the way round!
pub(super) const SILME: Look = Look {
    trade: Trade::Moon,
    skin: Skin {
        deep: 0x4c6c9c,
        dark: 0x8cacd4,
        mid: 0xbcd8f0,
        lit: 0xe0f2fc,
        high: 0xffffff,
        blush: 0xa8b0e8,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (22.2, -26.0),
        (24.4, -10.0),
        (24.6, 4.0),
        (21.9, 16.0),
        (15.4, 27.4),
        (7.2, 34.6),
        (0.0, 37.6),
    ],
    turn: 2.0,
    tilt: -0.08,
    eye: (12.5, 8.8, 4.7, -0.9, 2.0),
    iris: (0x34508c, 0xc8ecff),
    lash: 0.9,
    brow: (-11.7, 2.6, 0.3, 1.4),
    brow_col: 0x88a4d0,
    nose: (14.8, 1.8, 4.2, 2.4, 0.0),
    mouth: (23.6, 7.2, 1.2, 2.5, 3.5, 0.0),
    lips: [0xa0a8ec, 0x6c78bc, 0x7c88cc],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Long,
    hue: [0x7098cc, 0xbcdcf4, 0xffffff],
    beard: 0,
};
/// Aelindra. It is somebody's move.
pub(super) const AELINDRA: Look = Look {
    trade: Trade::Board,
    skin: Skin {
        deep: 0x8c5c54,
        dark: 0xc49484,
        mid: 0xe8c0ac,
        lit: 0xfce0cc,
        high: 0xfffaf0,
        blush: 0xe49890,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (22.0, -26.0),
        (24.2, -10.0),
        (24.4, 4.0),
        (21.3, 16.0),
        (14.8, 27.4),
        (7.0, 36.6),
        (0.0, 39.6),
    ],
    turn: -3.0,
    tilt: -0.04,
    eye: (12.2, 8.4, 3.5, -1.5, 2.8),
    iris: (0x3c2c5c, 0x9c84d0),
    lash: 0.9,
    brow: (-10.1, 3.1, -0.1, 1.6),
    brow_col: 0xb0a8a8,
    nose: (16.4, 1.9, 4.6, 2.6, 0.0),
    mouth: (25.0, 8.4, 1.8, 2.3, 3.2, 0.7),
    lips: [0xd87c7c, 0x9c4850, 0xb05860],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Up,
    hue: [0xa8a4bc, 0xe4e0ec, 0xffffff],
    beard: 0,
};
/// Liriel, who is only two hundred and forty; and has not got the queen.
pub(super) const LIRIEL: Look = Look {
    trade: Trade::Swans,
    skin: Skin {
        deep: 0x945840,
        dark: 0xcc9070,
        mid: 0xf0bc98,
        lit: 0xffdcbc,
        high: 0xfff8e4,
        blush: 0xf08c74,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (22.6, -26.0),
        (24.8, -10.0),
        (25.0, 4.0),
        (22.9, 16.0),
        (16.4, 27.4),
        (7.4, 33.4),
        (0.0, 36.4),
    ],
    turn: 4.0,
    tilt: -0.1,
    eye: (12.5, 8.6, 4.3, -1.3, 2.0),
    iris: (0x1c4c28, 0x74cc68),
    lash: 0.9,
    brow: (-10.3, 2.2, -0.3, 1.8),
    brow_col: 0xa84c20,
    nose: (14.0, 1.9, 4.6, 2.7, 0.0),
    mouth: (23.0, 8.2, 1.8, 2.3, 3.3, 1.2),
    lips: [0xe07c6c, 0xa84440, 0xbc544c],
    age: 0.0,
    worn: 0.0,
    freckles: true,
    hair: Hair::Mop,
    hue: [0x8c3010, 0xe06c2c, 0xffd088],
    beard: 0,
};
/// Faelar of the watch. His feet are fine, thank thee.
pub(super) const FAELAR: Look = Look {
    trade: Trade::Guard,
    skin: Skin {
        deep: 0x503020,
        dark: 0x885c3c,
        mid: 0xb48458,
        lit: 0xd4a878,
        high: 0xf8d8a8,
        blush: 0xc07450,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (21.8, -26.0),
        (24.0, -10.0),
        (24.2, 4.0),
        (23.7, 16.0),
        (17.2, 27.4),
        (9.2, 38.6),
        (0.0, 41.6),
    ],
    turn: 1.6,
    tilt: 0.0,
    eye: (12.0, 7.9, 3.3, -0.9, 2.2),
    iris: (0x2c3c24, 0x88a868),
    lash: 0.35,
    brow: (-7.9, 1.2, -0.5, 2.8),
    brow_col: 0x241814,
    nose: (17.4, 2.2, 5.0, 2.9, 0.0),
    mouth: (27.0, 8.2, 0.1, 1.8, 2.7, 0.0),
    lips: [0xb47860, 0x804c40, 0x90584a],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Long,
    hue: [0x181014, 0x403038, 0xa08478],
    beard: 0,
};

/// Aunt Mirewen, at the door of the Hall. She has no daughter.
pub(super) const MIREWEN: Look = Look {
    trade: Trade::Hall,
    skin: Skin {
        deep: 0x84503c,
        dark: 0xc08c6c,
        mid: 0xe8b890,
        lit: 0xfcdcb8,
        high: 0xfff6e0,
        blush: 0xe48c78,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (21.4, -26.0),
        (23.8, -10.0),
        (24.0, 4.0),
        (21.0, 16.0),
        (15.0, 28.0),
        (6.8, 37.8),
        (0.0, 40.4),
    ],
    turn: 3.6,
    tilt: 0.05,
    eye: (12.0, 8.4, 3.5, -1.5, 3.4),
    iris: (0x1c3c74, 0x74b0f0),
    lash: 1.0,
    brow: (-10.2, 3.0, 0.2, 1.6),
    brow_col: 0xa47838,
    nose: (16.4, 1.9, 4.5, 2.6, 0.0),
    mouth: (25.4, 8.0, 1.0, 2.5, 3.5, 0.0),
    lips: [0xd46c70, 0x983c4c, 0xb04c58],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Up,
    hue: [0xa06c28, 0xe8bc60, 0xfff4b8],
    beard: 0,
};
/// Ithwen, with her mouth full of pins.
pub(super) const ITHWEN: Look = Look {
    trade: Trade::Needle,
    skin: Skin {
        deep: 0x643820,
        dark: 0xa06c44,
        mid: 0xcc9868,
        lit: 0xecc090,
        high: 0xffe8bc,
        blush: 0xd87858,
    },
    shape: [
        (0.0, -39.0),
        (14.0, -37.4),
        (22.8, -25.0),
        (25.0, -9.0),
        (25.4, 4.0),
        (22.8, 16.0),
        (16.8, 26.8),
        (8.0, 34.6),
        (0.0, 37.0),
    ],
    turn: -4.0,
    tilt: -0.1,
    eye: (12.5, 8.5, 4.0, -0.9, 2.2),
    iris: (0x4c2810, 0xc07c38),
    lash: 1.0,
    brow: (-10.6, 2.6, 0.2, 2.1),
    brow_col: 0x3c201c,
    nose: (14.8, 2.0, 4.7, 2.8, 0.0),
    mouth: (23.6, 7.6, 1.4, 2.3, 3.3, 0.8),
    lips: [0xc8645c, 0x8c383c, 0xa04844],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Up,
    hue: [0x30161c, 0x6c3430, 0xd08858],
    beard: 0,
};
/// Caelion, and one bit of water.
pub(super) const CAELION: Look = Look {
    trade: Trade::Brush,
    skin: Skin {
        deep: 0x30180f,
        dark: 0x5c3424,
        mid: 0x885438,
        lit: 0xb07c54,
        high: 0xe4b484,
        blush: 0xa8543c,
    },
    shape: [
        (0.0, -40.0),
        (13.0, -38.4),
        (21.6, -26.0),
        (24.0, -10.0),
        (24.0, 4.0),
        (22.4, 16.0),
        (16.8, 28.0),
        (8.8, 38.6),
        (0.0, 40.8),
    ],
    turn: 3.0,
    tilt: 0.12,
    eye: (12.0, 7.8, 3.2, 0.0, 2.8),
    iris: (0x44546c, 0xd0e4f4),
    lash: 0.4,
    brow: (-9.0, 2.2, 1.0, 2.5),
    brow_col: 0x1c1018,
    nose: (16.8, 2.2, 5.4, 3.0, 0.0),
    mouth: (26.4, 8.6, 0.5, 2.0, 3.2, 0.0),
    lips: [0xb06c58, 0x743c38, 0x8c4c44],
    age: 0.0,
    worn: 0.0,
    freckles: false,
    hair: Hair::Long,
    hue: [0x100c1c, 0x2c2840, 0x8088b4],
    beard: 0,
};

/// What is at the back of it all, before anything is put there.
pub(super) fn far_off(t: Trade, x: f32, y: f32) -> C {
    let down = |a: u32, b: u32, d: f32| mix(c(a), c(b), ease(0.0, d, y));
    match t {
        Trade::Leaves => mix(
            c(0xffe890),
            c(0x6c5c24),
            ((x - 104.0).hypot(y - 40.0) / 150.0).min(1.0),
        ),
        Trade::Stars => down(0x080c28, 0x3c3474, 150.0),
        Trade::Yard => down(0xa8d4dc, 0xf8e8c4, 120.0),
        Trade::Well => down(0x0c1430, 0x2c4470, 120.0),
        Trade::Moon => down(0x101848, 0x5870b0, 170.0),
        Trade::Board => down(0x7c94c4, 0xf4d8d0, 130.0),
        Trade::Swans => down(0x94c8ec, 0xe8f4e0, 90.0),
        Trade::Hall => down(0x141c4c, 0x34508c, 150.0),
        Trade::Needle => down(0xc88c78, 0x7c4858, 170.0),
        Trade::Brush => down(0x101c40, 0x4c6c98, 92.0),
        _ => down(0x5c7ca0, 0xe8c8a0, 130.0),
    }
}

/// A leaf: it lies along `a`, and there is a line down it.
pub(super) fn leaf(p: &mut Paint, (x, y): V, r: f32, a: f32, dk: u32, lt: u32) {
    let at = |u: f32, v: f32| {
        (
            x + (u * a.cos() - v * a.sin()) * r,
            y + (u * a.sin() + v * a.cos()) * r,
        )
    };
    let v = curve(
        &[
            at(-1.0, 0.0),
            at(-0.3, -0.46),
            at(0.5, -0.3),
            at(1.2, 0.0),
            at(0.5, 0.3),
            at(-0.3, 0.46),
        ],
        true,
    );
    p.fill(&v, |px, py| {
        let side = -(px - x) * a.sin() + (py - y) * a.cos();
        mix(c(lt), c(dk), 0.5 + side / r * 1.2)
    });
    p.stroke(&[at(-1.2, 0.0), at(1.0, 0.0)], |_| 0.6, dk, 0.8);
}
/// A star with four points; the long ones up and down.
pub(super) fn star(p: &mut Paint, (x, y): V, r: f32, col: u32) {
    p.glow(x, y, r * 1.6, col, 0.35);
    for (dx, dy) in [(0.0, 1.0f32), (0.62, 0.0)] {
        p.stroke(
            &[(x - dx * r, y - dy * r), (x, y), (x + dx * r, y + dy * r)],
            |t| 0.3 + 1.6 * (t * PI).sin().powi(3),
            0xffffff,
            1.0,
        );
    }
}
pub(super) fn slab(p: &mut Paint, (x, y, w, h): (f32, f32, f32, f32), a: u32, b: u32) {
    p.fill(
        &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)],
        |px, _| mix(c(a), c(b), (px - x) / w),
    );
}
/// Water, from `y` down: rows of light.
pub(super) fn water(p: &mut Paint, y0: f32, near: u32, deep: u32, lit: u32, at: f32) {
    p.fill(
        &[(0.0, y0), (150.0, y0), (150.0, 186.0), (0.0, 186.0)],
        |x, y| {
            let w = (y * 1.3 + (x * 0.13 + y * 0.2).sin() * 2.0).sin();
            let sun = ease(30.0, 3.0, (x - at).abs());
            mix(
                mix(c(near), c(deep), ease(y0, y0 + 60.0, y)),
                c(lit),
                ease(0.3, 0.95, w) * (0.12 + 0.55 * sun),
            )
        },
    );
}
pub(super) fn hills(p: &mut Paint, v: &[V], lit: u32, dk: u32) {
    let mut v = v.to_vec();
    v.extend([(150.0, 186.0), (0.0, 186.0)]);
    p.fill(&v, |x, y| {
        mix(
            c(lit),
            c(dk),
            0.4 + 0.4 * (x * 0.22 + y * 0.31).sin() * (y * 0.13 - x * 0.1).cos(),
        )
    });
}

pub(super) fn behind(p: &mut Paint, t: Trade) {
    match t {
        Trade::Leaves => {
            // the trunk of her, and what she has still got on
            p.glow(108.0, 40.0, 70.0, 0xfff4b0, 0.7);
            let bark = |x: f32, y: f32| {
                mix(
                    c(0xb88c50),
                    c(0x4c3018),
                    0.4 + 0.4 * (x * 0.5 + (y * 0.09).sin() * 2.0).sin(),
                )
            };
            p.fill(
                &curve(
                    &[
                        (0.0, 0.0),
                        (26.0, 0.0),
                        (24.0, 60.0),
                        (30.0, 120.0),
                        (46.0, 186.0),
                        (0.0, 186.0),
                    ],
                    true,
                ),
                bark,
            );
            for (v, r) in [
                (
                    [(20.0, 56.0), (44.0, 30.0), (84.0, 20.0), (128.0, 4.0)],
                    8.0f32,
                ),
                (
                    [(24.0, 88.0), (50.0, 74.0), (110.0, 76.0), (150.0, 58.0)],
                    5.0,
                ),
            ] {
                p.stroke(&curve(&v, false), |t| r * (1.0 - 0.7 * t), 0x6c4824, 1.0);
                p.stroke(
                    &curve(&v.map(|q| (q.0, q.1 - r * 0.24)), false),
                    |t| r * 0.3 * (1.0 - 0.7 * t),
                    0xd8b068,
                    0.8,
                );
            }
            for k in 0..150 {
                let r = |q: f32| noise(k as f32, q);
                let (x, y) = (r(201.0) * 154.0 - 2.0, r(202.0).powf(1.5) * 104.0);
                let cols = [
                    (0x9c6410, 0xf8c840),
                    (0xb87c14, 0xffe878),
                    (0x7c4c10, 0xe0a030),
                    (0xc89020, 0xfff8b0),
                ][(r(203.0) * 3.99) as usize];
                leaf(
                    p,
                    (x, y),
                    4.4 + 2.6 * r(204.0),
                    0.6 + r(205.0) * 1.9,
                    cols.0,
                    cols.1,
                );
            }
            for k in 0..13 {
                // (and what she has not)
                let r = |q: f32| noise(k as f32, q);
                leaf(
                    p,
                    (100.0 + r(206.0) * 48.0, 108.0 + r(207.0) * 60.0),
                    4.0,
                    r(208.0) * 6.0,
                    0xa87018,
                    0xffe478,
                );
            }
        }
        Trade::Stars => {
            for k in 0..120 {
                let r = |q: f32| noise(k as f32, q);
                p.soft(
                    r(211.0) * 150.0,
                    r(212.0) * 150.0,
                    0.9,
                    0.9,
                    0.0,
                    [0xffffff, 0xb8c8ff, 0xffe8c0][k % 3],
                    0.4 + 0.6 * r(213.0),
                );
            }
            // the river of them
            for k in 0..160 {
                let r = |q: f32| noise(k as f32, q);
                let u = r(214.0);
                p.soft(
                    u * 160.0 - 5.0,
                    96.0 - u * 84.0 + (r(215.0) - 0.5) * 34.0,
                    5.0,
                    3.4,
                    -0.5,
                    [0x6c60b0, 0x8c78c8, 0x5078b8][k % 3],
                    0.16,
                );
            }
            // how they go round, for one who has sat there all night
            for k in 0..7 {
                let r = 22.0 + k as f32 * 11.0;
                let a0 = noise(k as f32, 216.0) * 5.0;
                let v: Vec<V> = (0..14)
                    .map(|j| {
                        let a = a0 + j as f32 * 0.11;
                        (118.0 + a.cos() * r, 32.0 + a.sin() * r)
                    })
                    .collect();
                p.stroke(&v, |t| 1.2 * t, 0xc8d8ff, 0.55);
            }
            star(p, (118.0, 32.0), 15.0, 0xc8dcff);
            for q in [(22.0, 24.0), (14.0, 84.0), (136.0, 96.0), (44.0, 8.0)] {
                star(p, q, 7.0, 0xb8c8ff);
            }
            hills(
                p,
                &[
                    (0.0, 128.0),
                    (16.0, 116.0),
                    (32.0, 130.0),
                    (58.0, 122.0),
                    (100.0, 134.0),
                    (122.0, 112.0),
                    (138.0, 124.0),
                    (150.0, 116.0),
                ],
                0x343868,
                0x141838,
            );
        }
        Trade::Yard => {
            water(p, 96.0, 0x78bcc0, 0x2c6c84, 0xfff8dc, 20.0);
            // the white ship, on the stocks: she has been finished for ten years
            p.fill(
                &curve(
                    &[
                        (150.0, 56.0),
                        (128.0, 66.0),
                        (112.0, 54.0),
                        (106.0, 34.0),
                        (112.0, 14.0),
                        (104.0, 22.0),
                        (96.0, 40.0),
                        (98.0, 70.0),
                        (108.0, 104.0),
                        (126.0, 134.0),
                        (150.0, 146.0),
                    ],
                    true,
                ),
                |x, y| {
                    let plank = ((y + (x - 100.0).powi(2) * 0.006) / 9.0).fract();
                    mix(
                        mix(c(0xfffcf0), c(0xa8b4bc), (y - 40.0) / 110.0),
                        c(0x7c8c98),
                        if plank < 0.13 { 0.7 } else { 0.0 },
                    )
                },
            );
            // (a swan, at the front of her: it is his sister's)
            p.stroke(
                &curve(
                    &[
                        (108.0, 38.0),
                        (103.0, 24.0),
                        (110.0, 12.0),
                        (118.0, 14.0),
                        (117.0, 20.0),
                    ],
                    false,
                ),
                |t| 7.0 - 2.4 * t,
                0xf8f4e8,
                1.0,
            );
            p.stroke(
                &[(117.0, 18.0), (123.0, 24.0)],
                |t| 3.0 - 2.0 * t,
                0xe8a030,
                1.0,
            );
            p.soft(114.6, 14.0, 1.0, 1.0, 0.0, 0x100c10, 1.0);
            p.stroke(
                &curve(
                    &[(150.0, 58.0), (128.0, 68.0), (112.0, 56.0), (106.0, 36.0)],
                    false,
                ),
                |_| 2.0,
                0xe0b050,
                1.0,
            );
            for (x, l) in [(6.0f32, 150.0f32), (30.0, 136.0)] {
                slab(p, (x, 34.0, 7.0, l), 0xc89860, 0x6c4828);
            }
            slab(p, (0.0, 44.0, 58.0, 6.0), 0xb88850, 0x7c5430);
            slab(p, (0.0, 104.0, 58.0, 6.0), 0xb88850, 0x7c5430);
            p.stroke(&[(7.0, 104.0), (33.0, 50.0)], |_| 3.4, 0x94683c, 1.0);
            for k in 0..3 {
                // (his tools, each on its own nail)
                let x = 16.0 + k as f32 * 13.0;
                p.stroke(&[(x, 50.0), (x, 62.0)], |_| 2.6, 0x7c4c2c, 1.0);
                p.fill(
                    &[
                        (x - 3.4, 62.0),
                        (x + 3.4, 62.0),
                        (x + 2.4, 74.0 + k as f32 * 3.0),
                        (x - 2.4, 72.0),
                    ],
                    |px, _| mix(c(0xe8f0f4), c(0x748490), 0.4 + (px - x) * 0.14),
                );
            }
        }
        Trade::Well => {
            // the arch over the path; the moon above, as she should be; and below, nothing
            for k in 0..60 {
                let r = |q: f32| noise(k as f32, q);
                p.soft(
                    r(221.0) * 150.0,
                    r(222.0) * 90.0,
                    0.8,
                    0.8,
                    0.0,
                    0xd0e0ff,
                    0.7 * r(223.0),
                );
            }
            p.glow(26.0, 28.0, 40.0, 0xb0c8ff, 0.6);
            p.fill(
                &(0..24)
                    .map(|k| {
                        let a = k as f32 / 24.0 * TAU;
                        (26.0 + a.cos() * 13.0, 28.0 + a.sin() * 13.0)
                    })
                    .collect::<Vec<V>>(),
                |x, y| {
                    mix(
                        c(0xffffff),
                        c(0xa8b8dc),
                        ease(4.0, 17.0, (x - 22.0).hypot(y - 24.0)),
                    )
                },
            );
            hills(
                p,
                &[
                    (0.0, 92.0),
                    (20.0, 78.0),
                    (44.0, 90.0),
                    (90.0, 82.0),
                    (120.0, 70.0),
                    (150.0, 84.0),
                ],
                0x34486c,
                0x18244c,
            );
            let stone = |x: f32, y: f32| {
                mix(
                    c(0xb0bcd4),
                    c(0x4c5880),
                    0.4 + 0.25 * ((y * 0.5).sin() + (x * 0.7 + y * 0.2).sin()),
                )
            };
            for (x, w) in [(100.0f32, 9.0f32), (141.0, 9.0)] {
                p.fill(
                    &[(x, 60.0), (x + w, 60.0), (x + w, 130.0), (x, 130.0)],
                    stone,
                );
            }
            for k in 0..17 {
                let a = PI + k as f32 / 16.0 * PI;
                p.soft(
                    125.0 + a.cos() * 21.0,
                    60.0 + a.sin() * 26.0,
                    5.0,
                    5.0,
                    0.0,
                    [0xa4b0cc, 0x7480a4][k % 2],
                    1.0,
                );
            }
            star(p, (125.0, 32.0), 7.0, 0xc8d8ff);
            p.fill(
                &curve(
                    &[
                        (-10.0, 128.0),
                        (40.0, 118.0),
                        (110.0, 118.0),
                        (160.0, 128.0),
                        (160.0, 190.0),
                        (-10.0, 190.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0x1c3058),
                        c(0x080c20),
                        ease(118.0, 150.0, y) + 0.08 * (x * 0.2 + y).sin(),
                    )
                },
            );
            p.stroke(
                &curve(
                    &[(-6.0, 128.0), (40.0, 118.0), (110.0, 118.0), (156.0, 128.0)],
                    false,
                ),
                |_| 5.0,
                0x94a4c8,
                1.0,
            );
        }
        Trade::Moon => {
            // she has the moon at her back, for once; and the glass all round
            p.glow(75.0, 66.0, 90.0, 0xc0dcff, 0.6);
            p.fill(
                &(0..40)
                    .map(|k| {
                        let a = k as f32 / 40.0 * TAU;
                        (75.0 + a.cos() * 58.0, 66.0 + a.sin() * 58.0)
                    })
                    .collect::<Vec<V>>(),
                |x, y| {
                    mix(
                        c(0xffffff),
                        c(0xa8bce0),
                        0.2 + 0.4 * ease(20.0, 58.0, (x - 60.0).hypot(y - 50.0)),
                    )
                },
            );
            for (x, y, r) in [
                (34.0f32, 42.0f32, 7.0f32),
                (112.0, 88.0, 9.0),
                (40.0, 88.0, 5.0),
                (108.0, 36.0, 6.0),
                (30.0, 64.0, 4.0),
                (124.0, 62.0, 4.4),
            ] {
                p.soft(x, y, r, r * 0.9, 0.0, 0x94a8d4, 0.8);
                p.soft(x + 1.4, y + 1.4, r * 0.7, r * 0.6, 0.0, 0xd0def4, 0.8);
            }
            for q in [(10.0, 14.0), (138.0, 10.0), (142.0, 116.0), (6.0, 108.0)] {
                star(p, q, 7.0, 0xc8dcff);
            }
            for (x, h, w) in [
                (4.0f32, 50.0f32, 9.0f32),
                (18.0, 34.0, 7.0),
                (132.0, 42.0, 8.0),
                (146.0, 60.0, 10.0),
                (32.0, 22.0, 5.0),
                (120.0, 26.0, 5.0),
            ] {
                p.fill(
                    &[
                        (x - w, 190.0),
                        (x - w * 0.8, 186.0 - h * 0.8),
                        (x, 176.0 - h),
                        (x + w * 0.7, 184.0 - h * 0.7),
                        (x + w, 190.0),
                    ],
                    |px, py| {
                        mix(
                            c(0xc8f4f4),
                            c(0x3c70a0),
                            0.5 + (px - x) / w * 0.4 + 0.1 * (py * 0.3).sin(),
                        )
                    },
                );
                p.stroke(
                    &[(x, 176.0 - h), (x - w * 0.1, 190.0)],
                    |_| 0.9,
                    0xffffff,
                    0.8,
                );
            }
        }
        Trade::Board => {
            // the Vale; and on either side of her somebody who has been waiting
            hills(
                p,
                &[
                    (0.0, 74.0),
                    (18.0, 50.0),
                    (30.0, 60.0),
                    (44.0, 38.0),
                    (70.0, 70.0),
                    (104.0, 46.0),
                    (122.0, 62.0),
                    (138.0, 40.0),
                    (150.0, 52.0),
                ],
                0xb8c4e0,
                0x8494bc,
            );
            for (x, y) in [
                (18.0f32, 50.0f32),
                (44.0, 38.0),
                (104.0, 46.0),
                (138.0, 40.0),
            ] {
                p.fill(
                    &[
                        (x, y),
                        (x + 9.0, y + 12.0),
                        (x + 2.0, y + 9.0),
                        (x - 3.0, y + 13.0),
                        (x - 9.0, y + 12.0),
                    ],
                    |_, _| c(0xffffff),
                );
            }
            p.fill(
                &[(0.0, 126.0), (150.0, 126.0), (150.0, 186.0), (0.0, 186.0)],
                |x, y| {
                    let z = 20.0 / (y - 110.0);
                    let k = ((x - 75.0) * z * 0.08).floor() + (z * 9.0).floor();
                    c(if (k as i32).rem_euclid(2) == 0 {
                        0xf0e8d8
                    } else {
                        0x4c7c70
                    })
                },
            );
            // white: a queen. (It is not the ivory one.) And black, a knight
            let ivory = |x: f32, _: f32| mix(c(0xfffcf0), c(0xa89c90), (x - 6.0) / 34.0);
            p.fill(
                &curve(
                    &whole(&[
                        (0.0, 0.0),
                        (9.0, -4.0),
                        (6.0, 6.0),
                        (5.0, 12.0),
                        (9.0, 15.0),
                        (5.0, 19.0),
                        (6.0, 40.0),
                        (11.0, 62.0),
                        (14.0, 66.0),
                        (14.0, 78.0),
                        (0.0, 80.0),
                    ])
                    .iter()
                    .map(|q| (22.0 + q.0, 72.0 + q.1))
                    .collect::<Vec<V>>(),
                    true,
                ),
                ivory,
            );
            for k in -2..=2 {
                p.bead(
                    22.0 + k as f32 * 4.6,
                    66.0 - (2 - (k as i32).abs()) as f32 * 1.4,
                    2.2,
                    0xa89c90,
                    0xf0e8d8,
                    0xffffff,
                );
            }
            p.bead(22.0, 58.0, 3.0, 0xa89c90, 0xfff8e8, 0xffffff);
            p.fill(
                &curve(
                    &[
                        (114.0, 152.0),
                        (116.0, 138.0),
                        (122.0, 122.0),
                        (120.0, 108.0),
                        (112.0, 112.0),
                        (105.0, 108.0),
                        (104.0, 101.0),
                        (112.0, 92.0),
                        (117.0, 80.0),
                        (122.0, 72.0),
                        (126.0, 80.0),
                        (137.0, 88.0),
                        (142.0, 108.0),
                        (141.0, 136.0),
                        (146.0, 152.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0x6c7090),
                        c(0x181828),
                        0.3 + (x - 106.0) * 0.016 + 0.1 * (y * 0.5).sin(),
                    )
                },
            );
            for k in 0..7 {
                let y = 82.0 + k as f32 * 8.0;
                p.stroke(
                    &[
                        (128.0 + k as f32 * 1.1, y),
                        (138.0 + k as f32 * 0.6, y + 5.0),
                    ],
                    |t| 2.0 - 1.4 * t,
                    0x9098b8,
                    0.8,
                );
            }
            p.soft(117.0, 90.0, 1.8, 1.6, 0.0, 0xf0f0ff, 1.0);
        }
        Trade::Swans => {
            hills(
                p,
                &[
                    (0.0, 66.0),
                    (30.0, 44.0),
                    (60.0, 62.0),
                    (98.0, 40.0),
                    (126.0, 60.0),
                    (150.0, 48.0),
                ],
                0x94bc94,
                0x5c9084,
            );
            water(p, 92.0, 0x90ccdc, 0x3c7ca4, 0xffffff, 110.0);
            // a swan; it is in a mood
            for (x, y, r, d) in [(13.0f32, 104.0f32, 0.44f32, -1.0f32)] {
                let at = |a: f32, b: f32| (x + a * r * d, y + b * r);
                p.fill(
                    &curve(
                        &[
                            at(-26.0, -8.0),
                            at(-14.0, -13.0),
                            at(4.0, -12.0),
                            at(17.0, -4.0),
                            at(16.0, 8.0),
                            at(0.0, 13.0),
                            at(-16.0, 9.0),
                        ],
                        true,
                    ),
                    |px, py| {
                        mix(
                            c(0xffffff),
                            c(0xa8b8d0),
                            0.1 + (py - y) / r * 0.04 + 0.12 * ((px - x) * 0.6 + py * 0.5).sin(),
                        )
                    },
                );
                p.stroke(
                    &curve(
                        &[
                            at(12.0, 0.0),
                            at(22.0, -10.0),
                            at(16.0, -26.0),
                            at(14.0, -40.0),
                            at(22.0, -48.0),
                            at(29.0, -43.0),
                        ],
                        false,
                    ),
                    |t| (8.4 - 3.6 * t) * r,
                    0xf8f8ff,
                    1.0,
                );
                p.stroke(
                    &curve(
                        &[
                            at(15.0, 0.0),
                            at(24.4, -10.0),
                            at(18.6, -26.0),
                            at(16.4, -38.0),
                        ],
                        false,
                    ),
                    |_| 1.8 * r,
                    0xb0bcd4,
                    0.8,
                );
                p.stroke(
                    &[at(28.0, -44.0), at(37.0, -38.0)],
                    |t| (4.6 - 3.0 * t) * r,
                    0xf09030,
                    1.0,
                );
                p.stroke(
                    &[at(26.0, -46.0), at(30.0, -42.0)],
                    |_| 1.8 * r,
                    0x181418,
                    1.0,
                );
                p.soft(x + 24.0 * r * d, y - 46.6 * r, 1.1, 1.1, 0.0, 0x100c10, 1.0);
            }
            // willow
            for k in 0..15 {
                let x = 2.0 + k as f32 * 10.4;
                let n = noise(k as f32, 231.0);
                let v = [
                    (x, -4.0),
                    (x + 3.0 * n, 14.0 + 12.0 * n),
                    (x - 3.0, 24.0 + 34.0 * n),
                ];
                p.stroke(&curve(&v, false), |_| 0.9, 0x5c7c30, 1.0);
                for j in 0..(6.0 + 8.0 * n) as usize {
                    let y = j as f32 * 4.0;
                    let s = if j % 2 == 0 { 1.0 } else { -1.0 };
                    leaf(p, (x + s * 2.6, y), 3.4, 1.57 - s * 0.6, 0x4c7828, 0xb0d860);
                }
            }
        }
        Trade::Hall => {
            // the window that the star is seen in
            let bow = |x: f32, w: f32, top: f32| {
                curve(
                    &[
                        (x - w, 190.0),
                        (x - w, top + w * 1.3),
                        (x - w * 0.7, top + w * 0.5),
                        (x, top),
                        (x + w * 0.7, top + w * 0.5),
                        (x + w, top + w * 1.3),
                        (x + w, 190.0),
                    ],
                    true,
                )
            };
            p.fill(&bow(118.0, 28.0, 2.0), |x, _| {
                mix(c(0xc8d4f0), c(0x5c6ca4), (x - 90.0) / 56.0)
            });
            p.fill(&bow(118.0, 23.0, 8.0), |_, y| {
                mix(c(0x24206c), c(0xe898a8), ease(20.0, 140.0, y))
            });
            p.stroke(&[(118.0, 8.0), (118.0, 186.0)], |_| 1.8, 0xa8b4dc, 1.0);
            star(p, (130.0, 36.0), 12.0, 0xfff0d0);
            // she, in the gold one; she was six hundred
            slab(p, (3.0, 38.0, 36.0, 62.0), 0xf0cc68, 0x9c6c20);
            slab(p, (6.0, 41.0, 30.0, 56.0), 0x34246c, 0x1c1444);
            p.glow(21.0, 62.0, 20.0, 0xf0b850, 0.6);
            p.fill(
                &curve(
                    &[
                        (20.0, 58.0),
                        (23.0, 58.0),
                        (24.0, 70.0),
                        (33.0, 92.0),
                        (21.0, 95.0),
                        (9.0, 92.0),
                        (18.0, 70.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0xfff0a0),
                        c(0xb07818),
                        0.4 + 0.4 * ((x - 21.0) * 1.1 + y * 0.1).sin(),
                    )
                },
            );
            p.stroke(
                &curve(&[(21.0, 60.0), (28.0, 54.0), (30.0, 46.0)], false),
                |_| 1.6,
                0xf4d0a8,
                1.0,
            );
            p.stroke(
                &curve(&[(21.0, 60.0), (14.0, 58.0), (10.0, 51.0)], false),
                |_| 1.6,
                0xf4d0a8,
                1.0,
            );
            p.soft(21.0, 53.0, 2.8, 3.2, 0.0, 0xf4d0a8, 1.0);
            p.soft(21.0, 50.6, 3.2, 2.2, 0.0, 0xf0c860, 1.0);
            // lamps, on long chains: they know how she is
            for (x, y) in [(14.0f32, 22.0f32), (44.0, 12.0), (74.0, 9.0), (8.0, 122.0)] {
                p.stroke(&[(x, 0.0), (x, y)], |_| 0.8, 0x98a8d8, 0.9);
                p.glow(x, y + 5.0, 19.0, 0xffe8b0, 0.5);
                p.fill(
                    &[
                        (x, y - 2.0),
                        (x + 4.4, y + 5.0),
                        (x, y + 13.0),
                        (x - 4.4, y + 5.0),
                    ],
                    |px, _| mix(c(0xffffff), c(0xf0c070), 0.3 + (px - x) * 0.1),
                );
            }
        }
        Trade::Needle => {
            // stuff for the walls, and a rail; and upon it four hooks
            for k in 0..15 {
                p.stroke(
                    &[(k as f32 * 11.0, 0.0), (k as f32 * 11.0, 186.0)],
                    |_| 2.0,
                    0xe0a88c,
                    0.3,
                );
            }
            slab(p, (0.0, 14.0, 150.0, 7.0), 0xb07848, 0x6c4030);
            p.stroke(&[(0.0, 15.0), (150.0, 15.0)], |_| 1.0, 0xf0c088, 0.9);
            for (x, dk, lt) in [
                (13.0f32, 0x9c2c54, 0xff9cb8),
                (39.0, 0xa06c14, 0xffe07c),
                (112.0, 0x1c5c78, 0x90e0ec),
            ] {
                p.fill(
                    &curve(
                        &[
                            (x - 5.0, 27.0),
                            (x, 31.0),
                            (x + 5.0, 27.0),
                            (x + 9.0, 36.0),
                            (x + 5.0, 52.0),
                            (x + 15.0, 112.0),
                            (x + 9.0, 134.0),
                            (x, 129.0),
                            (x - 9.0, 134.0),
                            (x - 15.0, 112.0),
                            (x - 5.0, 52.0),
                            (x - 9.0, 36.0),
                        ],
                        true,
                    ),
                    |px, y| {
                        mix(
                            c(lt),
                            c(dk),
                            0.42 + 0.38 * ((px - x) * (1.5 - y * 0.008)).sin(),
                        )
                    },
                );
                p.stroke(&[(x - 5.4, 52.0), (x + 5.4, 52.0)], |_| 2.2, 0xfff4d8, 0.9);
                for j in 0..14 {
                    let (a, b) = (noise(j as f32, x), noise(j as f32, x + 1.0));
                    p.soft(
                        x + (a - 0.5) * 18.0,
                        62.0 + b * 60.0,
                        1.2,
                        1.2,
                        0.0,
                        0xffffff,
                        0.9,
                    );
                }
                p.stroke(
                    &curve(&[(x, 21.0), (x + 3.0, 24.0), (x, 28.0)], false),
                    |_| 1.4,
                    0xf0d070,
                    1.0,
                );
            }
            // (that one, one does not mend)
            p.glow(139.0, 26.0, 16.0, 0xfff0c0, 0.55);
            p.stroke(
                &curve(
                    &[(139.0, 20.0), (139.0, 28.0), (143.0, 31.0), (146.0, 27.0)],
                    false,
                ),
                |_| 1.8,
                0xffe890,
                1.0,
            );
            // thread
            slab(p, (118.0, 122.0, 40.0, 4.0), 0xb07848, 0x6c4030);
            for (k, (dk, lt)) in [
                (0xa82c34, 0xff8c78),
                (0x2c6c44, 0x98e098),
                (0x34489c, 0xa0b8ff),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 124.0 + k as f32 * 10.0;
                slab(p, (x - 4.0, 108.0, 8.0, 12.0), lt, dk);
                for j in 0..4 {
                    p.stroke(
                        &[
                            (x - 4.0, 110.0 + j as f32 * 3.0),
                            (x + 4.0, 111.0 + j as f32 * 3.0),
                        ],
                        |_| 0.6,
                        dk,
                        0.7,
                    );
                }
                slab(p, (x - 5.0, 106.0, 10.0, 2.4), 0xf0cc94, 0x9c6c40);
                slab(p, (x - 5.0, 119.6, 10.0, 2.4), 0xf0cc94, 0x9c6c40);
            }
        }
        Trade::Brush => {
            for k in 0..50 {
                let r = |q: f32| noise(k as f32, q);
                p.soft(
                    r(261.0) * 150.0,
                    r(262.0) * 70.0,
                    0.9,
                    0.9,
                    0.0,
                    0xe0ecff,
                    0.3 + 0.7 * r(263.0),
                );
            }
            p.glow(116.0, 78.0, 44.0, 0xffd890, 0.4);
            hills(
                p,
                &[
                    (0.0, 84.0),
                    (30.0, 70.0),
                    (70.0, 82.0),
                    (104.0, 74.0),
                    (150.0, 66.0),
                ],
                0x2c4468,
                0x18284c,
            );
            // the Hall, with all its lamps lit, over the water
            p.fill(
                &[
                    (98.0, 96.0),
                    (98.0, 66.0),
                    (120.0, 48.0),
                    (142.0, 66.0),
                    (142.0, 96.0),
                ],
                |x, _| mix(c(0xb8c4e8), c(0x5c689c), (x - 98.0) / 44.0),
            );
            p.fill(
                &[(94.0, 68.0), (120.0, 42.0), (146.0, 68.0), (120.0, 54.0)],
                |_, _| c(0x34488c),
            );
            for x in [104.0f32, 113.0, 127.0, 136.0] {
                p.fill(
                    &curve(
                        &[
                            (x - 2.6, 94.0),
                            (x - 2.6, 78.0),
                            (x, 73.0),
                            (x + 2.6, 78.0),
                            (x + 2.6, 94.0),
                        ],
                        true,
                    ),
                    |_, _| c(0xffe49c),
                );
            }
            star(p, (120.0, 34.0), 9.0, 0xfff0d0);
            water(p, 96.0, 0x4c7ca8, 0x142c58, 0xf4f8ff, 120.0);
            // the picture; there are three of them in it, and he put what there is
            p.stroke(&[(6.0, 190.0), (20.0, 60.0)], |_| 3.4, 0x7c5434, 1.0);
            slab(p, (0.0, 70.0, 34.0, 50.0), 0xf0f0f4, 0xb0b8cc);
            slab(p, (0.0, 73.0, 31.0, 44.0), 0x5c84b8, 0x34548c);
            p.fill(
                &[(0.0, 96.0), (31.0, 96.0), (31.0, 117.0), (0.0, 117.0)],
                |x, y| {
                    mix(
                        c(0xe8f4ff),
                        c(0x5c88b8),
                        0.5 + 0.5 * (y * 1.6 + (x * 0.3).sin()).sin(),
                    )
                },
            );
            for (x, col) in [(5.0f32, 0xff9cb8), (12.0, 0xffe07c), (19.0, 0x9ce8e0)] {
                p.fill(
                    &[
                        (x - 0.8, 86.0),
                        (x + 0.8, 86.0),
                        (x + 3.4, 101.0),
                        (x - 3.4, 101.0),
                    ],
                    |_, _| c(col),
                );
                p.soft(x, 84.0, 1.4, 1.6, 0.0, 0xffe4cc, 1.0);
                p.stroke(
                    &[(x - 3.2, 82.0), (x, 87.0), (x + 3.2, 82.0)],
                    |_| 0.9,
                    0xffe4cc,
                    1.0,
                );
            }
            p.stroke(&[(0.0, 121.0), (37.0, 121.0)], |_| 3.0, 0x7c5434, 1.0);
        }
        _ => {
            // the street of the Vale, at evening, and the banners that he stands between
            hills(
                p,
                &[
                    (0.0, 88.0),
                    (24.0, 60.0),
                    (48.0, 82.0),
                    (76.0, 56.0),
                    (106.0, 84.0),
                    (128.0, 62.0),
                    (150.0, 80.0),
                ],
                0x8c98b4,
                0x5c6c90,
            );
            for (x, w) in [(4.0f32, 13.0f32), (133.0, 13.0)] {
                p.fill(
                    &[(x, 0.0), (x + w, 0.0), (x + w, 186.0), (x, 186.0)],
                    |px, y| {
                        mix(
                            c(0xf4ecdc),
                            c(0x8c8498),
                            (px - x) / w * 0.9 + 0.08 * (y * 0.4 + px).sin(),
                        )
                    },
                );
                for y in [22.0, 150.0] {
                    slab(p, (x - 2.0, y, w + 4.0, 4.0), 0xe8c868, 0x8c6424);
                }
            }
            for x in [22.0f32, 106.0] {
                p.fill(
                    &[
                        (x, 0.0),
                        (x + 23.0, 0.0),
                        (x + 23.0, 86.0),
                        (x + 11.5, 98.0),
                        (x, 86.0),
                    ],
                    |px, y| {
                        mix(
                            c(0x4c9470),
                            c(0x1c4038),
                            0.4 + 0.35 * ((px - x) * 0.42 + y * 0.05).sin(),
                        )
                    },
                );
                p.stroke(
                    &[
                        (x + 1.0, 0.0),
                        (x + 1.0, 85.6),
                        (x + 11.5, 96.4),
                        (x + 22.0, 85.6),
                        (x + 22.0, 0.0),
                    ],
                    |_| 1.4,
                    0xf0d078,
                    1.0,
                );
                star(p, (x + 11.5, 40.0), 11.0, 0xf0e0a0);
                leaf(p, (x + 6.0, 62.0), 5.0, -2.2, 0xb89038, 0xf8e08c);
                leaf(p, (x + 17.0, 62.0), 5.0, -0.94, 0xb89038, 0xf8e08c);
            }
            for q in [(66.0, 20.0), (90.0, 34.0)] {
                star(p, q, 6.0, 0xffe8c0);
            }
        }
    }
}

/// What they have on. It does not wear out.
pub(super) fn clothes(p: &mut Paint, t: Trade) {
    // over the shoulders, and open at the neck: so far, and no farther
    let gown = |low: f32| {
        curve(
            &[
                (58.0, 140.0),
                (42.0, 148.0),
                (20.0, 157.0),
                (7.0, 172.0),
                (2.0, 198.0),
                (152.0, 198.0),
                (148.0, 174.0),
                (134.0, 156.0),
                (112.0, 147.0),
                (95.0, 139.0),
                (88.0, 146.0 + low * 0.5),
                (76.0, 148.0 + low),
                (65.0, 147.0 + low * 0.5),
            ],
            true,
        )
    };
    let edge = |low: f32| {
        curve(
            &[
                (58.0, 140.0),
                (65.0, 147.0 + low * 0.5),
                (76.0, 148.0 + low),
                (88.0, 146.0 + low * 0.5),
                (95.0, 139.0),
            ],
            false,
        )
    };
    let cloth = |dk: u32, lt: u32| {
        move |x: f32, y: f32| {
            let fold = 0.16 * ((x * 0.34 + y * 0.12).sin() + (x * 0.17 - y * 0.08).sin());
            mix(
                c(lt),
                c(dk),
                0.2 + (x - 14.0) * 0.005 + (y - 150.0) * 0.004 + fold,
            )
        }
    };
    let trim = |p: &mut Paint, v: &[V], dk: u32, md: u32, lt: u32, w: f32| {
        p.stroke(v, |_| w, dk, 1.0);
        p.stroke(v, |_| w * 0.66, md, 1.0);
        p.stroke(
            &v.iter().map(|q| (q.0, q.1 - w * 0.2)).collect::<Vec<V>>(),
            |_| w * 0.2,
            lt,
            0.9,
        );
    };
    match t {
        Trade::Leaves => {
            p.on(&gown(8.0), cloth(0x243c18, 0x7ca050), |p| {
                for k in 0..26 {
                    let r = |q: f32| noise(k as f32, q);
                    leaf(
                        p,
                        (6.0 + r(241.0) * 140.0, 156.0 + r(242.0) * 34.0),
                        4.6,
                        r(243.0) * 6.0,
                        0x34541c,
                        0xa4c464,
                    );
                }
            });
            trim(p, &edge(8.0), 0x6c4410, 0xd8a030, 0xfff0a0, 4.4);
            for k in 0..7 {
                let x = 60.0 + k as f32 * 5.4;
                leaf(
                    p,
                    (x, 152.0 + 6.0 * ((k as f32 - 3.0) / 3.0).cos()),
                    4.0,
                    1.57 + (3.0 - k as f32) * 0.14,
                    0xa86c14,
                    0xffdc60,
                );
            }
        }
        Trade::Stars => {
            p.on(&gown(0.0), cloth(0x0c1034, 0x4c5cac), |p| {
                for k in 0..46 {
                    let r = |q: f32| noise(k as f32, q);
                    p.soft(
                        4.0 + r(244.0) * 144.0,
                        146.0 + r(245.0) * 40.0,
                        1.3,
                        1.3,
                        0.0,
                        0xe8f0ff,
                        0.95,
                    );
                }
            });
            // a high collar, that stands
            for d in [-1.0f32, 1.0] {
                p.on(
                    &curve(
                        &[
                            (76.0 + d * 1.0, 158.0),
                            (76.0 + d * 13.0, 146.0),
                            (76.0 + d * 18.0, 128.0),
                            (76.0 + d * 31.0, 124.0),
                            (76.0 + d * 30.0, 146.0),
                            (76.0 + d * 14.0, 160.0),
                        ],
                        true,
                    ),
                    |x, y| {
                        mix(
                            c(0x6c7cc8),
                            c(0x181c48),
                            0.5 + (x - 76.0) * 0.012 - (y - 140.0) * 0.01,
                        )
                    },
                    |_| {},
                );
                trim(
                    p,
                    &[
                        (76.0 + d * 1.0, 158.0),
                        (76.0 + d * 13.0, 146.0),
                        (76.0 + d * 18.0, 128.0),
                        (76.0 + d * 31.0, 124.0),
                    ],
                    0x58608c,
                    0xc8d0ec,
                    0xffffff,
                    2.6,
                );
            }
            star(p, (76.0, 160.0), 8.0, 0xc8dcff);
        }
        Trade::Yard => {
            p.on(&gown(16.0), cloth(0x8c8878, 0xf8f4e4), |_| {});
            p.stroke(&edge(16.0), |_| 1.6, 0x7c9ca8, 1.0);
            for k in 0..3 {
                // (laced; or it was, this morning)
                let y = 152.0 + k as f32 * 4.0;
                let w = 6.4 - k as f32 * 2.0;
                p.stroke(
                    &[(76.0 - w, y), (76.0 + w, y + 3.0)],
                    |_| 1.0,
                    0x6c4828,
                    1.0,
                );
                p.stroke(
                    &[(76.0 + w, y), (76.0 - w, y + 3.0)],
                    |_| 1.0,
                    0x6c4828,
                    1.0,
                );
            }
            // a waistcoat of hide, and what the plane leaves
            for v in [
                [
                    (48.0, 145.0),
                    (32.0, 151.0),
                    (26.0, 170.0),
                    (28.0, 200.0),
                    (62.0, 200.0),
                    (58.0, 168.0),
                ],
                [
                    (106.0, 144.0),
                    (121.0, 150.0),
                    (128.0, 170.0),
                    (126.0, 200.0),
                    (92.0, 200.0),
                    (95.0, 168.0),
                ],
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| {
                        mix(
                            c(0x5c98a0),
                            c(0x1c444c),
                            0.2 + (x - 26.0) * 0.006 + 0.08 * (x * 0.5 + y * 0.3).sin(),
                        )
                    },
                    |_| {},
                );
            }
            for (x, y) in [(38.0f32, 156.0f32), (112.0, 152.0), (50.0, 165.0)] {
                let v: Vec<V> = (0..12)
                    .map(|k| {
                        let a = k as f32 * 0.62;
                        let r = 4.4 - k as f32 * 0.28;
                        (x + a.cos() * r, y + a.sin() * r)
                    })
                    .collect();
                p.stroke(&v, |_| 2.0, 0x9c6c34, 1.0);
                p.stroke(&v, |_| 1.1, 0xffe0a0, 1.0);
            }
        }
        Trade::Well => {
            p.on(&gown(4.0), cloth(0x243058, 0x94acdc), |_| {});
            trim(p, &edge(4.0), 0x4c5880, 0xd0dcf4, 0xffffff, 3.0);
            // a shawl; it is cold, by the water. And the clasp of it is a new moon
            for v in [
                [
                    (52.0, 142.0),
                    (30.0, 148.0),
                    (8.0, 162.0),
                    (0.0, 200.0),
                    (44.0, 200.0),
                    (68.0, 164.0),
                ],
                [
                    (100.0, 140.0),
                    (124.0, 147.0),
                    (144.0, 161.0),
                    (152.0, 200.0),
                    (108.0, 200.0),
                    (82.0, 164.0),
                ],
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| {
                        mix(
                            c(0x5c6ca8),
                            c(0x141c40),
                            0.25 + x * 0.004 + 0.2 * ((x - y) * 0.3).sin(),
                        )
                    },
                    |_| {},
                );
                p.stroke(
                    &[v[0], ((v[0].0 + v[5].0) * 0.5, 152.0), v[5]],
                    |_| 1.2,
                    0xb8c8f0,
                    0.9,
                );
            }
            p.bead(75.0, 163.0, 5.6, 0x5c6888, 0xd0d8ec, 0xffffff);
            p.soft(77.2, 161.6, 3.8, 3.8, 0.0, 0x141c40, 1.0);
            p.soft(77.2, 161.6, 3.8, 3.8, 0.0, 0x141c40, 1.0);
        }
        Trade::Moon => {
            // water: it has kept the shape that she went into it in
            p.on(
                &gown(8.0),
                |x, y| {
                    mix(
                        c(0xf4ffff),
                        c(0x5480b8),
                        0.35 + 0.3 * (y * 0.5 + (x * 0.12).sin() * 3.0).sin() + (x - 76.0) * 0.003,
                    )
                },
                |p| {
                    for k in 0..9 {
                        let y = 146.0 + k as f32 * 6.0;
                        p.stroke(
                            &curve(
                                &[
                                    (0.0, y + 8.0),
                                    (40.0, y),
                                    (76.0, y + 7.0),
                                    (112.0, y),
                                    (150.0, y + 8.0),
                                ],
                                false,
                            ),
                            |_| 1.1,
                            0xffffff,
                            0.75,
                        );
                    }
                },
            );
            p.chain(&edge(8.0), 4.4, |p, q, _| {
                p.bead(q.0, q.1, 2.1, 0x6c94c8, 0xd8f0ff, 0xffffff)
            });
            for (x, y) in [
                (30.0f32, 163.0f32),
                (120.0, 160.0),
                (56.0, 164.0),
                (98.0, 165.0),
            ] {
                p.bead(x, y, 2.6, 0x4c78b0, 0xb0dcf8, 0xffffff);
            }
        }
        Trade::Board => {
            p.on(&gown(4.0), cloth(0x5c5c94, 0xe4e4fc), |_| {});
            // a mantle; and down the edge of it, squares, for she likes to be ready
            for d in [-1.0f32, 1.0] {
                let q = |x: f32, y: f32| (76.0 + d * x, y);
                p.on(
                    &curve(
                        &[
                            q(20.0, 139.0),
                            q(48.0, 150.0),
                            q(76.0, 168.0),
                            q(80.0, 200.0),
                            q(16.0, 200.0),
                            q(24.0, 166.0),
                        ],
                        true,
                    ),
                    |x, y| {
                        mix(
                            c(0x8c78c0),
                            c(0x30285c),
                            0.35 + x * 0.003 + 0.16 * ((x + y * 0.3) * 0.3).sin(),
                        )
                    },
                    |_| {},
                );
                for k in 0..9 {
                    for j in 0..2 {
                        let (x, y) = (
                            20.0 - (k as f32 - 5.0).max(0.0)
                                + j as f32 * 4.0
                                + (k as f32 * 0.7).min(4.0),
                            140.0 + k as f32 * 4.0,
                        );
                        let v = [q(x, y), q(x + 4.0, y), q(x + 4.0, y + 4.0), q(x, y + 4.0)];
                        p.fill(&v, |_, _| {
                            c(if (k + j) % 2 == 0 { 0xf8f0dc } else { 0x3c3464 })
                        });
                    }
                }
            }
            p.chain(&edge(4.0), 3.8, |p, q, _| p.pearl(q.0, q.1, 1.9));
            p.bead(76.0, 157.0, 4.0, 0x4c3484, 0xa88cf0, 0xffffff);
        }
        Trade::Swans => {
            p.on(&gown(6.0), cloth(0x4c8c5c, 0xc4f0c0), |_| {});
            trim(p, &edge(6.0), 0x9c7424, 0xf0d070, 0xfffce0, 3.0);
            for d in [-1.0f32, 1.0] {
                // sleeves in points, like something that has just opened
                for k in 0..5 {
                    let k = k as f32;
                    leaf(
                        p,
                        (76.0 + d * (34.0 + k * 8.4), 151.0 + k * 3.4),
                        10.0,
                        1.57 - d * (0.35 + k * 0.05),
                        0x5c9c60,
                        0xd8f8c8,
                    );
                }
            }
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU - 1.57;
                p.bead(
                    76.0 + a.cos() * 3.6,
                    157.0 + a.sin() * 3.6,
                    2.6,
                    0xc86c8c,
                    0xffc8dc,
                    0xffffff,
                );
            }
            p.gold(76.0, 157.0, 1.9);
        }
        Trade::Hall => {
            p.on(&gown(9.0), cloth(0x101c54, 0x5878d0), |p| {
                for k in 0..60 {
                    let r = |q: f32| noise(k as f32, q);
                    p.soft(
                        4.0 + r(264.0) * 144.0,
                        148.0 + r(265.0) * 40.0,
                        1.0,
                        1.0,
                        0.0,
                        0xf0f4ff,
                        0.9,
                    );
                }
            });
            trim(p, &edge(9.0), 0x7484b0, 0xe4ecfc, 0xffffff, 3.6);
            // a stole, as thin as breath
            for d in [-1.0f32, 1.0] {
                let q = |x: f32, y: f32| (76.0 + d * x, y);
                for k in 0..9 {
                    let k = k as f32 * 1.7;
                    p.stroke(
                        &curve(
                            &[
                                q(21.0 + k, 142.0),
                                q(40.0 + k * 1.4, 150.0),
                                q(52.0 + k * 1.6, 168.0),
                                q(50.0 + k * 1.8, 198.0),
                            ],
                            false,
                        ),
                        |_| 2.4,
                        [0xd8e4f8, 0x9cb0e0, 0xc0d0f0][(k as usize) % 3],
                        0.8,
                    );
                }
            }
            star(p, (76.0, 157.0), 9.0, 0xfff0c8);
        }
        Trade::Needle => {
            p.on(&gown(5.0), cloth(0x44502c, 0xb8c484), |_| {});
            trim(p, &edge(5.0), 0x8c7448, 0xf4e8c8, 0xffffff, 3.4);
            // stitches, very small ones
            for d in [-1.0f32, 1.0] {
                for k in 0..9 {
                    let (x, y) = (76.0 + d * (24.0 + k as f32 * 2.2), 149.0 + k as f32 * 4.6);
                    p.stroke(&[(x, y), (x + d * 0.8, y + 2.4)], |_| 1.1, 0xfff4d0, 0.9);
                }
            }
            // the tape, round her neck: she would be lost without it
            for v in [
                [(56.0, 139.0), (50.0, 152.0), (51.0, 172.0), (48.0, 198.0)],
                [
                    (96.0, 137.0),
                    (103.0, 151.0),
                    (101.0, 172.0),
                    (105.0, 198.0),
                ],
            ] {
                let v = curve(&v, false);
                p.stroke(&v, |_| 6.6, 0x9c6c1c, 1.0);
                p.stroke(&v, |_| 5.4, 0xffdc70, 1.0);
                p.chain(&v, 3.4, |p, q, k| {
                    p.stroke(
                        &[
                            (q.0 - 2.4, q.1),
                            (q.0 + if k % 3 == 0 { 2.0 } else { -0.4 }, q.1),
                        ],
                        |_| 0.8,
                        0x4c2c18,
                        1.0,
                    )
                });
            }
            // and a heart to put pins in
            p.fill(
                &curve(
                    &[
                        (76.0, 170.0),
                        (69.0, 163.0),
                        (70.0, 157.0),
                        (76.0, 159.0),
                        (82.0, 157.0),
                        (83.0, 163.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0xf06868),
                        c(0x8c2030),
                        (x - 68.0) * 0.04 + (y - 157.0) * 0.02,
                    )
                },
            );
            for (x, y, col) in [
                (73.0f32, 154.0f32, 0xa0e8f0),
                (77.0, 153.0, 0xffe88c),
                (81.0, 154.6, 0xffffff),
            ] {
                p.stroke(
                    &[(x, y), (76.0 + (x - 76.0) * 0.6, 161.0)],
                    |_| 0.7,
                    0xe8ecf4,
                    1.0,
                );
                p.bead(x, y, 1.4, 0x5c6878, col, 0xffffff);
            }
        }
        Trade::Brush => {
            p.on(&gown(18.0), cloth(0x7c7c98, 0xf4f0ec), |p| {
                for k in 0..26 {
                    // (he does not stop to wipe them)
                    let r = |q: f32| noise(k as f32, q);
                    let col = [0x5c98d0, 0xe8a048, 0xd86c84, 0x58a884, 0xa8b8d8]
                        [(r(266.0) * 4.99) as usize];
                    p.soft(
                        8.0 + r(267.0) * 136.0,
                        152.0 + r(268.0) * 36.0,
                        1.2 + 2.4 * r(269.0),
                        1.0 + 1.6 * r(270.0),
                        r(271.0) * 3.0,
                        col,
                        1.0,
                    );
                }
            });
            p.stroke(&edge(18.0), |_| 2.0, 0xb0a8b8, 1.0);
            p.chain(
                &[
                    (60.0, 142.0),
                    (70.0, 158.0),
                    (76.0, 160.0),
                    (83.0, 157.0),
                    (92.0, 141.0),
                ],
                3.0,
                |p, q, _| p.soft(q.0, q.1, 1.0, 1.0, 0.0, 0x1c1420, 1.0),
            );
            p.bead(76.0, 162.0, 3.4, 0x6c84a8, 0xe0ecf8, 0xffffff);
        }
        _ => {
            // plates, like leaves, one over another; and a green cloak, that he folds himself
            p.on(&gown(-3.0), cloth(0x44586c, 0xc4d4dc), |p| {
                for j in 0..6 {
                    for k in 0..15 {
                        let (x, y) = (
                            k as f32 * 11.0 - 2.0 + (j % 2) as f32 * 5.5,
                            144.0 + j as f32 * 7.0,
                        );
                        leaf(
                            p,
                            (x, y),
                            7.4,
                            1.57,
                            0x4c6070,
                            if x < 70.0 { 0xe8f4f4 } else { 0xa8bcc4 },
                        );
                    }
                }
            });
            trim(
                p,
                &[
                    (57.0, 134.0),
                    (65.0, 143.0),
                    (76.0, 146.0),
                    (88.0, 142.0),
                    (96.0, 132.0),
                ],
                0x6c5018,
                0xd8b050,
                0xfff4b8,
                6.0,
            );
            for d in [-1.0f32, 1.0] {
                let q = |x: f32, y: f32| (76.0 + d * x, y);
                p.on(
                    &curve(
                        &[
                            q(26.0, 143.0),
                            q(50.0, 149.0),
                            q(74.0, 164.0),
                            q(80.0, 200.0),
                            q(50.0, 200.0),
                            q(42.0, 168.0),
                        ],
                        true,
                    ),
                    |x, y| {
                        mix(
                            c(0x5c9c74),
                            c(0x18382c),
                            0.3 + x * 0.003 + 0.2 * ((x * d + y * 0.4) * 0.34).sin(),
                        )
                    },
                    |_| {},
                );
                leaf(p, q(31.0, 149.0), 8.0, 1.57 - d * 0.7, 0xa87c28, 0xffe894);
            }
            p.stroke(
                &[(47.0, 152.0), (76.0, 160.0), (105.0, 152.0)],
                |_| 1.8,
                0xd8b050,
                1.0,
            );
        }
    }
}

/// Theirs come to a point: slim, and laid back along the head.
fn ears(p: &mut Paint, l: &Look) {
    let (x, skin) = (l.shape[4].0 - 0.6, l.skin);
    for s in [-1.0f32, 1.0] {
        // (the one that is turned from us, less)
        let r = 1.0 - 0.05 * (l.turn * s).max(0.0);
        let q = |a: f32, b: f32| (s * (x + a * r), b);
        let e = curve(
            &[
                q(-2.0, -4.0),
                q(1.6, -7.6),
                q(5.0, -12.0),
                q(9.2, -19.6),
                q(7.8, -9.6),
                q(4.8, -1.0),
                q(1.6, 6.0),
                q(-1.6, 7.4),
            ],
            true,
        );
        p.stroke(
            &curve(
                &[q(9.6, -19.6), q(8.6, -9.6), q(5.4, -0.4), q(1.8, 7.0)],
                false,
            ),
            |_| 1.6,
            l.hue[0],
            0.5,
        );
        p.on(
            &e,
            |px, y| mix(c(skin.lit), c(skin.mid), 0.3 + px * 0.014 + y * 0.01),
            |p| {
                p.stroke(
                    &curve(&[q(7.4, -15.0), q(4.4, -7.0), q(2.0, 1.6)], false),
                    |t| 0.7 + 1.8 * t,
                    skin.dark,
                    0.42,
                );
                p.stroke(
                    &curve(&[q(-1.0, -5.4), q(3.0, -9.4), q(9.0, -19.4)], false),
                    |_| 0.9,
                    skin.high,
                    0.7,
                );
            },
        );
    }
}

/// Hair, between two edges, from the root to the end: every strand of it by
/// itself, and the light across them all at the one place.
pub(super) fn strands(p: &mut Paint, l: &Look, a: &[V], b: &[V], n: usize, wave: f32, shade: f32) {
    let [dk, md, lt] = l.hue;
    let (a, b) = (curve(a, false), curve(b, false));
    let m = a.len().min(b.len());
    let at = |u: f32, k: f32, i: usize| {
        let (q, r) = (
            a[i * (a.len() - 1) / (m - 1)],
            b[i * (b.len() - 1) / (m - 1)],
        );
        let t = i as f32 / (m - 1) as f32;
        let w = wave * ease(0.2, 0.6, t) * (t * 15.0 + u * 2.4 + k * 0.05).sin();
        (q.0 + (r.0 - q.0) * u + w, q.1 + (r.1 - q.1) * u + w * 0.2)
    };
    let wide = |t: f32| {
        let i = ((t * (m - 1) as f32) as usize).min(m - 1);
        let (q, r) = (at(0.0, 0.0, i), at(1.0, 0.0, i));
        (q.0 - r.0).hypot(q.1 - r.1) / n as f32
    };
    // first all of it, and then strand by strand
    for k in 0..n {
        let u = (k as f32 + 0.5) / n as f32;
        let v: Vec<V> = (0..m).map(|i| at(u, k as f32, i)).collect();
        let g = 0.22 + 0.34 * noise(k as f32, 251.0) + shade;
        p.stroke(
            &v,
            |t| 1.6 + 2.0 * wide(t),
            mixed(md, dk, g.clamp(0.0, 1.0)),
            1.0,
        );
    }
    for k in 0..n {
        let u = (k as f32 + 0.5) / n as f32;
        let v: Vec<V> = (0..m).map(|i| at(u, k as f32, i)).collect();
        if k % 3 == 0 {
            p.stroke(&v, |_| 0.9, dk, 0.55);
        }
        let r = noise(k as f32, 252.0);
        for (from, to) in [
            (0.1 + 0.08 * r, 0.32 + 0.1 * r),
            (0.56 + 0.1 * r, 0.76 + 0.1 * r),
        ] {
            let (i, j) = (
                (from * m as f32) as usize,
                ((to * m as f32) as usize).min(m),
            );
            if j > i + 2 && k % 2 == 1 {
                p.stroke(
                    &v[i..j],
                    |t| 0.3 + 1.2 * (t * PI).sin(),
                    lt,
                    (0.8 - shade).clamp(0.1, 0.9),
                );
            }
        }
    }
}

/// The hair that is behind them.
pub(super) fn hair_behind(p: &mut Paint, l: &Look) {
    let w = l.shape[3].0;
    let round = [
        (0.0, -49.0),
        (13.0, -45.6),
        (w, -33.0),
        (w + 6.0, -14.0),
        (w + 4.0, 4.0),
        (0.0, 6.0),
    ];
    let col = |x: f32, _: f32| mix(c(l.hue[1]), c(l.hue[0]), 0.62 + x * 0.012);
    match l.hair {
        Hair::Up | Hair::Oiled => {
            p.fill(&curve(&whole(&round), true), col);
            if l.hair == Hair::Oiled {
                // tied, and over the one shoulder
                strands(
                    p,
                    l,
                    &[
                        (-w + 6.0, 4.0),
                        (-w + 1.0, 24.0),
                        (-w - 2.0, 46.0),
                        (-w + 2.0, 84.0),
                    ],
                    &[
                        (-w - 4.0, 0.0),
                        (-w - 9.0, 22.0),
                        (-w - 13.0, 46.0),
                        (-w - 9.0, 84.0),
                    ],
                    16,
                    0.8,
                    0.1,
                );
            }
        }
        _ => {
            let (out, wave, low) = if l.hair == Hair::Mop {
                (8.0, 3.4, 60.0)
            } else {
                (0.0, 1.6, 92.0)
            };
            p.fill(
                &curve(
                    &whole(&[
                        (0.0, -49.0),
                        (13.0, -45.6),
                        (w + 1.0, -33.0),
                        (w + 7.0, -12.0),
                        (w + 8.0 + out, 16.0),
                        (w + 9.0 + out, low - 8.0),
                        (0.0, low),
                    ]),
                    true,
                ),
                col,
            );
            for s in [-1.0f32, 1.0] {
                strands(
                    p,
                    l,
                    &[
                        (s * 6.0, -40.0),
                        (s * 14.0, 0.0),
                        (s * 13.0, 40.0),
                        (s * 14.0, low),
                    ],
                    &[
                        (s * 10.0, -45.0),
                        (s * (w + 7.0 + out * 0.4), -8.0),
                        (s * (w + 10.0 + out), 36.0),
                        (s * (w + 14.0 + out), low),
                    ],
                    30,
                    wave,
                    if s < 0.0 { 0.22 } else { 0.38 },
                );
            }
        }
    }
}

/// And before: from a parting, over the temples, and down.
pub(super) fn hair_before(p: &mut Paint, l: &Look) {
    let (w, part) = (l.shape[3].0, l.turn * 0.8);
    for s in [1.0f32, -1.0] {
        let sh = if s < 0.0 { -0.08 } else { 0.12 };
        match l.hair {
            // up, and away from the face
            Hair::Up => strands(
                p,
                l,
                &[
                    (s * (w - 1.0), 5.0),
                    (s * (w - 1.4), -12.0),
                    (s * (w - 7.0), -25.0),
                    (part, -31.0),
                ],
                &[
                    (s * (w + 4.0), 5.0),
                    (s * (w + 6.4), -14.0),
                    (s * (w - 2.0), -36.0),
                    (s * 11.0, -46.6),
                    (0.0, -49.6),
                ],
                22,
                0.0,
                sh,
            ),
            // back, and tied
            Hair::Oiled => strands(
                p,
                l,
                &[
                    (part, -32.0),
                    (s * (w - 9.0), -27.0),
                    (s * (w - 2.0), -15.0),
                    (s * (w - 0.6), 3.0),
                ],
                &[
                    (0.0, -49.6),
                    (s * 12.0, -46.4),
                    (s * (w - 0.6), -36.0),
                    (s * (w + 5.6), -18.0),
                    (s * (w + 3.6), 5.0),
                ],
                24,
                0.0,
                sh,
            ),
            // in waves, and a good deal of it
            Hair::Mop => strands(
                p,
                l,
                &[
                    (part, -32.0),
                    (s * (w - 8.0), -25.6),
                    (s * (w - 2.0), -8.0),
                    (s * (w - 1.0), 16.0),
                    (s * (w + 1.0), 36.0),
                    (s * (w - 5.0), 58.0),
                ],
                &[
                    (0.0, -50.0),
                    (s * 13.0, -47.0),
                    (s * (w + 2.0), -35.0),
                    (s * (w + 9.0), -14.0),
                    (s * (w + 13.0), 12.0),
                    (s * (w + 17.0), 36.0),
                    (s * (w + 11.0), 60.0),
                ],
                30,
                3.0,
                sh,
            ),
            _ => strands(
                p,
                l,
                &[
                    (part, -32.0),
                    (s * (w - 9.0), -26.4),
                    (s * (w - 2.0), -11.0),
                    (s * (w - 0.4), 12.0),
                    (s * (w - 1.0), 44.0),
                    (s * (w - 5.0), 86.0),
                ],
                &[
                    (0.0, -49.6),
                    (s * 12.0, -46.4),
                    (s * (w + 0.4), -35.0),
                    (s * (w + 7.0), -14.0),
                    (s * (w + 8.6), 10.0),
                    (s * (w + 10.6), 44.0),
                    (s * (w + 7.0), 88.0),
                ],
                28,
                if l.trade == Trade::Leaves { 3.0 } else { 1.4 },
                sh,
            ),
        }
    }
}

/// The face. They have the same bones as anybody; but nothing has happened to
/// them. So: no lines at all, light laid on softly, and the eyes large.
pub(super) fn face(p: &mut Paint, l: &Look) {
    let skin = l.skin;
    let chin = l.shape[8].1;
    let (ex, ew, eh, down, lid) = l.eye;
    let (nl, nb, nw, nt, _) = l.nose;
    let (my, mw, up, lt, lb, wry) = l.mouth;
    let man = l.lash < 0.5;
    p.on(
        &whole(&curve(&l.shape, false)),
        |x, y| {
            let q = ((x + 7.0) / 36.0, (y + 4.0) / 54.0);
            let d = (q.0 * q.0 + q.1 * q.1).sqrt();
            if d < 0.7 {
                mix(c(skin.lit), c(skin.mid), ease(0.15, 0.95, d) * 0.6)
            } else {
                mix(
                    mix(
                        c(skin.lit),
                        c(skin.mid),
                        ease(0.15, 0.95, d) * 0.6 + ease(0.7, 0.95, d) * 0.4,
                    ),
                    c(skin.dark),
                    ease(0.78, 1.25, d),
                )
            }
        },
        |p| {
            // light: the forehead, the cheekbones, the chin
            p.soft(-5.0, -22.0, 14.0, 8.0, -0.1, skin.high, 0.45);
            for s in [-1.0f32, 1.0] {
                let k = if s < 0.0 { 1.0 } else { 0.7 };
                p.soft(
                    s * 15.4,
                    14.0,
                    9.0,
                    6.6,
                    s * 0.4,
                    skin.blush,
                    if man { 0.26 } else { 0.5 },
                );
                p.soft(s * 15.0, 11.4, 8.4, 5.4, s * 0.4, skin.high, 0.34 * k);
                // under the brow, and by the nose
                p.soft(
                    s * (ex + 0.6),
                    -eh - 1.8,
                    9.6,
                    4.0,
                    s * -0.1,
                    mixed(skin.dark, skin.blush, 0.4),
                    0.55,
                );
                p.soft(s * 5.0, -4.0, 2.8, 5.0, 0.0, skin.dark, 0.36);
                if man {
                    p.soft(s * 18.0, 23.0, 6.0, 9.0, s * 0.5, skin.dark, 0.5);
                }
            }
            p.soft(-0.6, chin - 6.0, 6.0, 3.8, 0.0, skin.high, 0.45);
            // the nose: hardly there but for the light on it
            p.soft(nb + 1.6, nl * 0.5, 2.2, nl * 0.5, -0.08, skin.dark, 0.42);
            p.soft(-0.5, nl * 0.36, nb * 0.7, nl * 0.6, 0.0, skin.high, 0.6);
            p.soft(0.0, nl - nt * 0.6, nt + 1.0, nt + 0.2, 0.0, skin.lit, 0.6);
            p.soft(
                -0.7,
                nl - nt * 0.8,
                nt * 0.6,
                nt * 0.5,
                0.0,
                skin.high,
                0.95,
            );
            p.soft(0.4, nl + 2.2, nw * 0.9, 1.6, 0.0, skin.dark, 0.75);
            for s in [-1.0f32, 1.0] {
                p.soft(s * (nw + 0.2), nl - 1.4, 1.0, 2.2, 0.0, skin.dark, 0.6);
                p.soft(
                    s * nw * 0.48,
                    nl + 0.7,
                    nw * 0.29,
                    0.95,
                    s * -0.3,
                    mixed(skin.deep, 0x200808, 0.35),
                    0.9,
                );
            }
            if l.freckles {
                for k in 0..30 {
                    let r = |q: f32| noise(k as f32, q);
                    p.soft(
                        (r(81.0) - 0.5) * 40.0,
                        6.0 + r(82.0) * 9.0,
                        0.8,
                        0.7,
                        0.0,
                        0xcc8058,
                        0.3 + 0.4 * r(84.0),
                    );
                }
            }
            // the mouth: shut, and with something behind it
            let end = |s: f32| (s * mw, my - up - if s > 0.0 { wry } else { 0.0 });
            let line = curve(
                &[
                    end(-1.0),
                    (-mw * 0.5, my + 0.2),
                    (0.0, my + 0.1),
                    (mw * 0.5, my + 0.2 - wry * 0.3),
                    end(1.0),
                ],
                false,
            );
            p.soft(0.0, my + lb + 2.4, mw * 0.62, 1.8, 0.0, skin.dark, 0.6);
            let mut top = line.clone();
            top.extend(curve(
                &[
                    end(1.0),
                    (mw * 0.56, my - lt * 0.72 - wry * 0.3),
                    (mw * 0.2, my - lt),
                    (0.0, my - lt * 0.66),
                    (-mw * 0.2, my - lt),
                    (-mw * 0.56, my - lt * 0.72),
                    end(-1.0),
                ],
                false,
            ));
            p.fill(&top, |x, y| {
                mix(
                    c(l.lips[2]),
                    c(l.lips[1]),
                    0.25 + ease(my - lt, my + 0.4, y) * 0.45 + ease(0.0, mw, x) * 0.2,
                )
            });
            let mut low = line.clone();
            low.extend(curve(
                &[
                    end(1.0),
                    (mw * 0.56, my + lb * 0.78 - wry * 0.2),
                    (0.0, my + lb + 0.3),
                    (-mw * 0.56, my + lb * 0.78),
                    end(-1.0),
                ],
                false,
            ));
            p.on(
                &low,
                |x, y| {
                    mix(
                        c(l.lips[0]),
                        c(l.lips[2]),
                        ease(my + 0.6, my + lb + 0.4, y) * 0.6 + ease(0.0, mw, x) * 0.3,
                    )
                },
                |p| {
                    p.soft(
                        -1.2,
                        my + lb * 0.52,
                        mw * 0.4,
                        lb * 0.26,
                        0.0,
                        mixed(l.lips[0], 0xffffff, 0.6),
                        0.9,
                    );
                },
            );
            p.stroke(
                &line,
                |t| 0.4 + 0.6 * (t * PI).sin(),
                mixed(l.lips[1], 0x200810, 0.45),
                0.9,
            );
            for s in [-1.0f32, 1.0] {
                p.soft(end(s).0 + s * 0.5, end(s).1, 1.2, 1.0, 0.0, skin.dark, 0.7);
            }
        },
    );
    for s in [-1.0f32, 1.0] {
        let at = |x: f32, y: f32| (s * (ex + x * ew), y);
        let dark = 0x1c1018;
        // almonds, and they turn up at the end
        let top = curve(
            &[
                at(-1.0, 1.7),
                at(-0.62, -eh * 0.52),
                at(-0.05, -eh),
                at(0.55, -eh * 0.72 + down * 0.3),
                at(1.0, down),
            ],
            false,
        );
        let low = curve(
            &[
                at(1.0, down),
                at(0.56, eh * 0.56 + down * 0.3),
                at(0.0, eh * 0.78),
                at(-0.6, eh * 0.62),
                at(-1.0, 1.7),
            ],
            false,
        );
        let mut v = top.clone();
        v.extend(low.iter());
        let (ix, iy, r) = (s * ex - l.turn * 0.1 - s * 0.2, -0.7, eh * 1.06);
        p.on(
            &v,
            |_, y| {
                mix(
                    c(0xffffff),
                    c(mixed(0xc8c0d4, skin.mid, 0.35)),
                    ease(0.8, -eh, y) * 0.8,
                )
            },
            |p| {
                p.fill(
                    &(0..20)
                        .map(|k| {
                            let a = k as f32 / 20.0 * TAU;
                            (ix + a.cos() * r, iy + a.sin() * r)
                        })
                        .collect::<Vec<V>>(),
                    |x, y| {
                        // dark at the rim and above; and lit from below, as water is
                        let d = (x - ix).hypot(y - iy) / r;
                        let g = ease(-0.5, 0.9, (y - iy) / r);
                        mix(
                            mix(c(l.iris.0), c(l.iris.1), 0.25 + 0.75 * g),
                            c(mixed(l.iris.0, 0x080410, 0.4)),
                            ease(0.72, 1.0, d),
                        )
                    },
                );
                p.soft(ix, iy, r * 0.44, r * 0.46, 0.0, 0x060208, 1.0);
                p.soft(ix, iy, r * 0.44, r * 0.46, 0.0, 0x060208, 1.0);
                p.stroke(&top, |_| 2.6, 0x201018, 0.3);
            },
        );
        for (dx, dy, q) in [(-1.4f32, -1.5f32, 1.25f32), (1.3, 1.3, 0.7)] {
            p.soft(ix + dx, iy + dy, q, q, 0.0, 0xffffff, 1.0);
            p.soft(ix + dx, iy + dy, q, q, 0.0, 0xffffff, 1.0);
        }
        // the lashes: thick toward the end, and out past it
        let mut lash = top.clone();
        if !man {
            lash.push(at(1.14, down - 1.2));
            lash.push(at(1.28, down - 2.8));
        }
        p.stroke(
            &lash,
            |t| (0.6 + (0.7 + 1.0 * l.lash) * ease(0.0, 0.6, t)) * (1.0 - 0.8 * ease(0.84, 1.0, t)),
            dark,
            1.0,
        );
        if !man {
            for (x, y, u) in [(0.45f32, -eh * 0.8, 0.3f32), (0.72, -eh * 0.52, 0.34)] {
                p.stroke(
                    &[at(x, y + down * 0.35), at(x + u, y + down * 0.35 - 2.3)],
                    |t| 1.1 * (1.0 - t),
                    dark,
                    1.0,
                );
            }
        }
        p.stroke(&low[1..low.len() * 2 / 3], |_| 0.6, skin.deep, 0.55);
        let fold = curve(
            &[
                at(-0.8, -eh * 0.5 - lid * 0.4),
                at(0.0, -eh - lid),
                at(0.62, -eh * 0.72 - lid * 0.9 + down * 0.3),
                at(1.12, down - 2.2),
            ],
            false,
        );
        p.stroke(&fold, |t| 0.3 + 0.6 * (t * PI).sin(), skin.deep, 0.5);
        if l.trade == Trade::Tongue && s > 0.0 {
            // (that one is growing back)
            for k in 0..6 {
                let x = s * (7.0 + k as f32 * 2.4);
                p.stroke(
                    &[(x, l.brow.0 - 0.6), (x + 0.8, l.brow.0 - 2.4)],
                    |_| 0.8,
                    l.brow_col,
                    0.5,
                );
            }
            continue;
        }
        // one stroke for the brow
        let (by, arch, end, thick) = l.brow;
        let b = curve(
            &[
                (s * 5.0, by + 1.4),
                (s * 9.4, by - arch * 0.45),
                (s * 14.8, by - arch),
                (s * 19.0, by - arch * 0.62 + end * 0.3),
                (s * 22.6, by + end),
            ],
            false,
        );
        p.stroke(
            &b,
            |t| thick * (0.55 + 0.55 * ease(0.0, 0.3, t)) * (1.0 - 0.86 * ease(0.45, 1.0, t)),
            l.brow_col,
            0.88,
        );
    }
}

/// And what is on their heads.
pub(super) fn worn(p: &mut Paint, l: &Look) {
    let (w, t) = (l.shape[3].0, l.turn);
    hair_before(p, l);
    ears(p, l);
    // a band across the brow, and where it goes to
    let brow = |y: f32| {
        curve(
            &[
                (-w - 4.0, y - 7.0),
                (-w * 0.6, y - 2.2),
                (t * 0.9, y),
                (w * 0.6, y - 2.2),
                (w + 4.0, y - 7.0),
            ],
            false,
        )
    };
    match l.trade {
        Trade::Leaves => {
            for k in 0..15 {
                let a = PI * (0.06 + 0.88 * k as f32 / 14.0);
                let (x, y) = (a.cos() * (w + 1.0), -14.0 - a.sin() * 24.0);
                let cols = [
                    (0x9c6410, 0xffd048),
                    (0xb87c14, 0xfff08c),
                    (0x8c4c14, 0xf0a038),
                ][k % 3];
                leaf(
                    p,
                    (x, y),
                    7.4,
                    -a + if k % 2 == 0 { 0.5 } else { -0.4 },
                    cols.0,
                    cols.1,
                );
            }
            for (x, y) in [(-12.0f32, -34.0f32), (3.0, -37.0), (16.0, -32.0)] {
                p.bead(x, y, 2.4, 0x7c1c14, 0xe04830, 0xffc0a0);
            }
        }
        Trade::Stars => {
            let v = brow(-22.0);
            p.stroke(&v, |_| 2.6, 0x58608c, 1.0);
            p.stroke(&v, |_| 1.4, 0xe0e8ff, 1.0);
            for k in -3i32..=3 {
                let (x, h) = (k as f32 * 6.4 + t * 0.8, 21.0 - 4.4 * k.abs() as f32);
                let y = -22.6 - (k * k) as f32 * 0.36;
                p.stroke(
                    &[(x, y), (x * 1.25, y - h)],
                    |t| 2.2 - 1.4 * t,
                    0x9098c0,
                    1.0,
                );
                p.stroke(
                    &[(x - 0.3, y), (x * 1.25 - 0.3, y - h)],
                    |t| 1.0 - 0.6 * t,
                    0xffffff,
                    1.0,
                );
                star(p, (x * 1.25, y - h), 5.4 - 0.7 * k.abs() as f32, 0xc8dcff);
            }
            p.bead(t * 0.9, -21.4, 2.6, 0x34488c, 0xa0c0ff, 0xffffff);
            star(p, (l.shape[4].0 + 1.6, 15.0), 4.6, 0xc8dcff);
        }
        Trade::Yard => {
            // a strip of sailcloth, to keep it out of his eyes; and a pencil
            let v = brow(-25.0);
            p.stroke(&v, |_| 5.4, 0x2c5c6c, 1.0);
            p.stroke(&v, |_| 3.8, 0x5ca0ac, 1.0);
            p.stroke(
                &v.iter().map(|q| (q.0, q.1 - 1.2)).collect::<Vec<V>>(),
                |_| 0.9,
                0xb0e0e0,
                0.8,
            );
            pencil(p, (w + 15.0, -17.0), (w - 1.6, 1.0), 0xc84838);
            for y in [27.0f32, 31.0, 35.0] {
                p.stroke(
                    &[(-w - 11.0, y), (-w + 1.6, y + 1.0)],
                    |_| 2.4,
                    0x2c5c6c,
                    1.0,
                );
                p.stroke(
                    &[(-w - 11.0, y - 0.6), (-w + 1.6, y + 0.4)],
                    |_| 0.9,
                    0x90d0d4,
                    1.0,
                );
            }
        }
        Trade::Well => {
            // silver, very thin; and a drop on it, that ought to have a moon in
            let v = brow(-24.0);
            p.stroke(&v, |_| 2.0, 0x5c6890, 1.0);
            p.stroke(&v, |_| 1.0, 0xf0f8ff, 1.0);
            p.stroke(
                &[(t * 0.9, -24.0), (t * 0.95, -19.0)],
                |_| 0.9,
                0xd8e4ff,
                1.0,
            );
            p.bead(t * 0.95, -16.4, 3.0, 0x1c2c5c, 0x6c90d0, 0xffffff);
            for s in [-1.0f32, 1.0] {
                for k in 0..4 {
                    let k = k as f32;
                    leaf(
                        p,
                        (s * (w * 0.62 + k * 3.4), -28.6 + k * 1.4 - 2.0),
                        5.0,
                        if s > 0.0 {
                            -1.2 + k * 0.2
                        } else {
                            -1.94 - k * 0.2
                        },
                        0x6c7ca4,
                        0xf0f8ff,
                    );
                }
            }
        }
        Trade::Moon => {
            // still wet
            for (k, (x, y)) in [
                (-w - 5.0, 44.0f32),
                (w + 6.0, 36.0),
                (-w - 2.0, 62.0),
                (w + 3.0, 58.0),
                (-15.0, -33.0),
                (9.0, -36.0),
                (w + 13.0, -9.0),
                (-w - 12.0, -8.0),
            ]
            .into_iter()
            .enumerate()
            {
                p.bead(
                    x,
                    y,
                    1.8 + (k % 3) as f32 * 0.5,
                    0x5c8cc4,
                    0xc8ecff,
                    0xffffff,
                );
            }
            for s in [-1.0f32, 1.0] {
                p.soft(s * 16.0, 9.0, 5.0, 3.0, 0.0, 0xffffff, 0.5);
            }
            // (a lily: it came with her)
            for k in 0..9 {
                let a = PI * (k as f32 / 8.0) + PI;
                leaf(
                    p,
                    (-w * 0.72 + a.cos() * 5.0, -31.0 + a.sin() * 4.4),
                    7.0,
                    a,
                    0xb0a8d8,
                    0xffffff,
                );
            }
            for k in -2..=2 {
                p.gold(-w * 0.72 + k as f32 * 1.8, -31.6, 1.4);
            }
        }
        Trade::Board => {
            // plaits, round; and in them a small crown, like that of a piece
            for (row, y) in [-33.0f32, -41.0].into_iter().enumerate() {
                let wide = w * (0.92 - 0.2 * row as f32);
                for k in 0..13 {
                    let u = k as f32 / 6.0 - 1.0;
                    let q = (u * wide, y + 9.0 * u * u);
                    let s = if k % 2 == 0 { 0.5 } else { -0.5 };
                    leaf(p, q, 5.4, s + u * 0.6, l.hue[0], l.hue[2]);
                }
            }
            for k in -2i32..=2 {
                let x = k as f32 * 6.0 + t * 0.5;
                let y = -44.0 + (k * k) as f32 * 0.7;
                p.fill(&[(x - 3.6, y), (x, y - 12.0), (x + 3.6, y)], |px, _| {
                    mix(c(0xffecA0), c(0x9c6c20), 0.4 + (px - x) * 0.14)
                });
                p.pearl(x, y - 13.0, 2.2);
            }
            p.stroke(
                &[
                    (-14.0 + t * 0.5, -41.0),
                    (t * 0.5, -43.6),
                    (14.0 + t * 0.5, -41.0),
                ],
                |_| 3.4,
                0xd8a840,
                1.0,
            );
            p.bead(l.shape[4].0 + 1.0, 15.0, 2.6, 0x4c3484, 0xa88cf0, 0xffffff);
        }
        Trade::Swans => {
            // daisies; and one feather, that was come by honestly
            let v = curve(
                &[(w * 0.7, -33.0), (w + 6.0, -48.0), (w + 5.0, -58.0)],
                false,
            );
            for (k, q) in v.iter().enumerate() {
                let r = 6.0 * (k as f32 / v.len() as f32 * PI).sin().max(0.1);
                for z in [-1.0f32, 1.0] {
                    p.stroke(
                        &[*q, (q.0 + z * r, q.1 - r * 0.7)],
                        |t| 1.9 - 1.0 * t,
                        [0xffffff, 0xd8e0f0][k % 2],
                        1.0,
                    );
                }
            }
            p.stroke(&v, |_| 0.8, 0x9ca4b8, 1.0);
            for k in 0..8 {
                let a = PI * (0.1 + 0.8 * k as f32 / 7.0);
                let (x, y) = (a.cos() * w * 0.94, -13.0 - a.sin() * 21.0);
                let (pt, m) = [
                    (0xffffff, 0xf0b830),
                    (0xffb0cc, 0xfff0a0),
                    (0xb0c8ff, 0xffe880),
                ][k % 3];
                for j in 0..7 {
                    let b = j as f32 / 7.0 * TAU + k as f32;
                    p.soft(x + b.cos() * 3.4, y + b.sin() * 3.2, 2.1, 2.1, 0.0, pt, 1.0);
                }
                p.bead(x, y, 1.9, 0x9c6410, m, 0xffffff);
            }
        }
        Trade::Hall => {
            // wound up, and wound again; and the star that the place is called for
            p.fill(
                &(0..20)
                    .map(|j| {
                        let a = j as f32 / 20.0 * TAU;
                        (1.0 + a.cos() * 14.0, -46.0 + a.sin() * 8.4)
                    })
                    .collect::<Vec<V>>(),
                |x, _| mix(c(l.hue[1]), c(l.hue[0]), 0.6 + x * 0.02),
            );
            for (r, n) in [(12.4f32, 17), (7.0, 11), (2.4, 5)] {
                for j in 0..n {
                    // (from the back of it to the front)
                    let a =
                        -PI * 0.5 + j as f32 / n as f32 * PI * if j % 2 == 0 { 1.0 } else { -1.0 };
                    let q = (
                        1.0 + a.cos() * r * if j % 4 < 2 { 1.0 } else { -1.0 },
                        -47.0 + a.sin() * r * 0.6,
                    );
                    leaf(
                        p,
                        q,
                        5.6,
                        (q.1 + 47.0).atan2(q.0 - 1.0) + 1.0,
                        l.hue[0],
                        l.hue[2],
                    );
                }
            }
            let v = brow(-28.0);
            for (k, q) in v.iter().enumerate().step_by(3) {
                if q.0.abs() < w - 1.0 {
                    p.pearl(q.0, q.1, if k % 2 == 0 { 1.6 } else { 1.1 });
                }
            }
            star(p, (-w * 0.66, -35.0), 11.0, 0xfff0c0);
            for s in [-1.0f32, 1.0] {
                // what has got loose; it knew where to
                let x = s * (w - 0.4);
                let v = curve(
                    &[
                        (x, 8.0),
                        (x + s * 3.4, 16.0),
                        (x + s * 0.2, 26.0),
                        (x + s * 3.0, 36.0),
                        (x - s * 0.4, 45.0),
                    ],
                    false,
                );
                p.stroke(&v, |t| 3.0 * (1.0 - t) + 0.5, l.hue[1], 1.0);
                p.stroke(&v, |t| 1.0 * (1.0 - t) + 0.3, l.hue[2], 0.9);
                star(p, (s * (l.shape[4].0 + 0.6), 10.0), 4.6, 0xfff0c0);
            }
        }
        Trade::Needle => {
            // a knot, that was done in a hurry; and two of the long ones, to hold it
            for (a, b, col) in [
                ((-16.0f32, -58.0f32), (17.0f32, -41.0f32), 0xf0c868),
                ((21.0, -58.0), (-12.0, -41.0), 0xe8ecf4),
            ] {
                p.stroke(&[a, b], |_| 2.2, 0x4c3424, 1.0);
                p.stroke(&[a, b], |_| 1.2, col, 1.0);
                p.bead(a.0, a.1, 2.6, 0x7c2430, 0xf07868, 0xffffff);
            }
            let knot: Vec<V> = (0..18)
                .map(|j| {
                    let a = j as f32 / 18.0 * TAU;
                    (2.0 + a.cos() * 13.5, -48.5 + a.sin() * 9.0)
                })
                .collect();
            p.fill(&knot, |x, y| {
                mix(c(l.hue[1]), c(l.hue[0]), 0.3 + (x + y + 48.0) * 0.02)
            });
            for k in 0..8 {
                let r = 2.4 + k as f32 * 1.4;
                let v: Vec<V> = (0..9)
                    .map(|j| {
                        let a = j as f32 / 8.0 * 3.6 + k as f32 * 0.9;
                        (2.0 + a.cos() * r, -48.5 + a.sin() * r * 0.66)
                    })
                    .collect();
                p.stroke(
                    &v,
                    |t| 0.4 + 1.0 * (t * PI).sin(),
                    l.hue[[2, 0][k % 2]],
                    0.85,
                );
            }
            for s in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let k = k as f32;
                    let x = s * (w - 2.0 + k);
                    let v = curve(
                        &[
                            (x, 7.0),
                            (x + s * (4.0 - k), 15.0),
                            (x + s * (0.4 + k), 25.0),
                            (x + s * (4.0 - k * 2.0), 36.0 - k * 4.0),
                        ],
                        false,
                    );
                    p.stroke(&v, |t| 2.2 * (1.0 - t) + 0.4, l.hue[1], 1.0);
                    p.stroke(&v, |t| 0.8 * (1.0 - t) + 0.2, l.hue[2], 0.8);
                }
            }
            strands(
                p,
                l,
                &[
                    (9.0, -33.0),
                    (-3.0, -25.0),
                    (-15.0, -17.0),
                    (-w - 0.6, -7.0),
                ],
                &[
                    (7.0, -42.0),
                    (-9.0, -37.0),
                    (-w + 1.0, -27.0),
                    (-w - 3.0, -10.0),
                ],
                13,
                0.0,
                0.0,
            );
            strands(
                p,
                l,
                &[(8.0, -33.0), (14.0, -24.0), (w - 3.0, -15.0)],
                &[(8.0, -42.0), (18.0, -35.0), (w + 1.0, -19.0)],
                9,
                0.0,
                0.16,
            );
            // a blue thread, that she is keeping there for the present
            p.stroke(
                &curve(
                    &[
                        (w + 8.0, -15.0),
                        (w + 1.0, -8.0),
                        (w + 3.0, 4.0),
                        (w + 9.0, 16.0),
                        (w + 4.0, 30.0),
                        (w + 9.0, 44.0),
                    ],
                    false,
                ),
                |_| 1.1,
                0x70c0f0,
                1.0,
            );
            // "There are three," says Ithwen
            let (mx, my) = (-l.mouth.1 * 0.5 + t * 0.6, l.mouth.0);
            for (k, col) in [0xf05c5c, 0xffe070, 0x74c8f0].into_iter().enumerate() {
                let k = k as f32;
                let (a, b) = (
                    (mx - k * 1.6, my + 0.4),
                    (mx - 5.6 - k * 3.0, my + 7.6 - k * 2.6),
                );
                p.stroke(&[a, b], |_| 1.7, 0x5c4c50, 0.8);
                p.stroke(&[a, b], |_| 0.9, 0xf8fcff, 1.0);
                p.bead(b.0, b.1, 1.8, 0x5c3038, col, 0xffffff);
            }
        }
        Trade::Brush => {
            // moonsilver: on his cheek, and in his hair, for he pushes it back
            p.stroke(
                &curve(&[(-19.0, 11.0), (-14.0, 13.4), (-9.6, 13.0)], false),
                |u| 0.6 + 2.0 * (u * PI).sin(),
                0xc8dcf4,
                0.95,
            );
            p.stroke(
                &curve(&[(-17.6, 15.4), (-14.0, 16.8), (-11.6, 16.6)], false),
                |u| 0.4 + 1.3 * (u * PI).sin(),
                0xc8dcf4,
                0.9,
            );
            for k in 0..7 {
                let x = -9.0 - k as f32 * 2.0;
                p.stroke(
                    &curve(
                        &[
                            (x, -44.0 + k as f32 * 1.6),
                            (x - 6.0, -35.0 + k as f32 * 1.5),
                            (x - 9.0, -22.0 + k as f32),
                        ],
                        false,
                    ),
                    |u| 1.5 * (u * PI).sin(),
                    [0xe8f4ff, 0xa8c0e0][k % 2],
                    0.95,
                );
            }
            // two brushes, that he has been looking for
            for (a, b, col) in [
                ((w + 14.0, -27.0), (w - 2.6, 3.0), 0xe8f4ff),
                ((w + 6.0, -34.0), (w - 6.0, -4.0), 0x6cb0e0),
            ] {
                let at = |u: f32| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
                p.stroke(&[at(0.2), b], |_| 3.0, 0x2c1814, 1.0);
                p.stroke(&[at(0.3), b], |_| 1.8, 0xc8743c, 1.0);
                p.stroke(&[at(0.16), at(0.34)], |_| 3.0, 0xd8dce8, 1.0);
                p.stroke(
                    &[at(0.18), at(-0.16)],
                    |u| 4.4 * (1.0 - u * u) + 0.3,
                    0x3c2c34,
                    1.0,
                );
                p.stroke(
                    &[at(0.06), at(-0.18)],
                    |u| 3.6 * (1.0 - u * u) + 0.3,
                    col,
                    1.0,
                );
            }
        }
        _ => {
            // a helm, with a wing on either side: they have to be dusted
            for s in [-1.0f32, 1.0] {
                for k in 0..6 {
                    let k = k as f32;
                    let a = (s * (w - 1.0), -26.0 + k * 2.6);
                    let b = (s * (w + 13.0 - k * 0.6), -52.0 + k * 7.4);
                    let m = (s * (w + 10.0), (a.1 + b.1) * 0.5 + 3.0);
                    let v = curve(&[a, m, b], false);
                    p.stroke(&v, |t| 5.0 * (1.0 - t * t) + 0.6, 0x5c6c7c, 1.0);
                    p.stroke(
                        &v,
                        |t| 3.6 * (1.0 - t * t) + 0.3,
                        if s < 0.0 { 0xf0f8f8 } else { 0xb8c8d0 },
                        1.0,
                    );
                }
            }
            let dome = curve(
                &[
                    (-w - 1.6, -18.0),
                    (-w - 1.0, -32.0),
                    (-14.0, -46.0),
                    (0.0, -56.0),
                    (14.0, -46.0),
                    (w + 1.0, -32.0),
                    (w + 1.6, -18.0),
                    (w * 0.5, -23.0),
                    (t * 0.8, -15.0),
                    (-w * 0.5, -23.0),
                ],
                true,
            );
            p.smudge(
                &[(-w * 0.8, -15.0), (0.0, -13.0), (w * 0.8, -15.0)],
                |_| 4.0,
                l.skin.deep,
                0.2,
            );
            p.on(
                &dome,
                |x, y| {
                    mix(
                        c(0xd8e8e8),
                        c(0x3c5060),
                        0.3 + x * 0.014 + (y + 40.0) * 0.006,
                    )
                },
                |p| {
                    p.soft(-10.0, -38.0, 5.0, 11.0, 0.4, 0xffffff, 0.8);
                    for s in [-1.0f32, 1.0] {
                        p.stroke(
                            &curve(
                                &[(s * 3.0, -54.0), (s * 13.0, -38.0), (s * 15.0, -22.0)],
                                false,
                            ),
                            |_| 1.1,
                            0x54687c,
                            0.9,
                        );
                    }
                },
            );
            let rim = curve(
                &[
                    (-w - 1.6, -18.0),
                    (-w * 0.5, -23.0),
                    (t * 0.8, -15.0),
                    (w * 0.5, -23.0),
                    (w + 1.6, -18.0),
                ],
                false,
            );
            p.stroke(&rim, |_| 3.6, 0x7c5818, 1.0);
            p.stroke(&rim, |_| 2.2, 0xe8c058, 1.0);
            p.stroke(
                &[(0.0, -57.0), (t * 0.6, -36.0), (t * 0.8, -17.0)],
                |_| 3.0,
                0xc89838,
                1.0,
            );
            leaf(p, (t * 0.7, -29.0), 7.0, -1.57, 0x246c44, 0x90f0b0);
        }
    }
}
