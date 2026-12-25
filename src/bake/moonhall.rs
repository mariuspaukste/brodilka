//! The Hall of the Evening Star, the elves' house of dancers in Amberwood
//! (`WALL_MOONHALL`, `game/shows.rs`): walls of white wood that was never
//! cut, only asked: slim trunks that part and meet over each bay in a pointed
//! arch, with blue glass under them, or somebody dancing, in silver. Its
//! dancers, in two acts, the falling petals and the evening star, each in the
//! eight figures of the dance; and what is in the house: the floor of
//! moonstone, the willow behind it with the moon in its hair, a white tree
//! with lamps, a pool, a harp, and four paintings. In tiles, facing +x.
use super::china::{arc, ball, bx, chain, pr, ring, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

/// how high the wall is (`wall_h`), and half a tile, as the props have them
const TALL: f32 = 2.3;
const HALF: f32 = 0.7072;
/// the white wood, from its deepest cut to where the light falls
const WOOD: [u32; 6] = [
    0x4c62a4ff, 0x7484b4ff, 0x9caacaff, 0xc0cce2ff, 0xdce4f2ff, 0xf6faffff,
];
const SILVER: u32 = 0xc8d8f4ff;
const GOLD: u32 = 0xe8c868ff;
const LEAF: u32 = 0xe8b848ff;
const STARLIT: u32 = 0xe8f4ffff;

// ------------------------------------------------------------ the dancers

#[derive(Clone, Copy)]
struct Dress {
    main: u32,
    lit: u32,
    /// the gauze, and its hem
    veil: u32,
    hem: u32,
    skin: u32,
    hair: u32,
}
/// how many there are: three to an act
pub(super) const TROUPE: usize = 6;
const DRESS: [Dress; TROUPE] = [
    // the falling petals
    Dress {
        main: 0xf0a8c0ff,
        lit: 0xffdce8ff,
        veil: 0xf8c8d8ff,
        hem: 0xffffffff,
        skin: 0xe8c0a4ff,
        hair: 0xe8e8f4ff,
    },
    Dress {
        main: 0xe8a830ff,
        lit: 0xffe088ff,
        veil: 0xf4c858ff,
        hem: 0xfff4c8ff,
        skin: 0xa06c48ff,
        hair: 0x1c1826ff,
    },
    Dress {
        main: 0x58a878ff,
        lit: 0xb0ecb8ff,
        veil: 0x88d0a0ff,
        hem: 0xf0fff0ff,
        skin: 0xf0ccb0ff,
        hair: 0xb8502cff,
    },
    // the evening star
    Dress {
        main: 0x3848a8ff,
        lit: 0x88a4f8ff,
        veil: 0x2c3888ff,
        hem: 0xd8e8ffff,
        skin: 0xe0b89cff,
        hair: 0x181830ff,
    },
    Dress {
        main: 0x7c50b8ff,
        lit: 0xc8a8f8ff,
        veil: 0x5c3898ff,
        hem: 0xf0e0ffff,
        skin: 0x7c5238ff,
        hair: 0xdce4f4ff,
    },
    Dress {
        main: 0x208c98ff,
        lit: 0x88e8e8ff,
        veil: 0x186c80ff,
        hem: 0xd8ffffff,
        skin: 0xf0d0b8ff,
        hair: 0xe8c068ff,
    },
];

/// Dancer `who` in figure `k`: a bodice of two leaves, a bare waist, a chain
/// low on the hips and what hangs from it; barefoot, her hair loose. In the
/// last four figures she turns, a quarter at a time.
pub(super) fn dancer(p: &mut P, who: usize, k: usize) {
    let d = DRESS[who];
    let night = who >= 3;
    // (the top of the stage, as `revue.rs` has it)
    let z = 0.28;
    // (`render/studio.rs` plays the last four as 5, 4, 7, 6)
    let turn = [0.0, 0.0, 0.0, 0.0, 0.25, 0.0, 0.75, 0.5][k] * TAU;
    let spin = k >= 4;
    let (hip, sho, bob) = [
        (0.07, -0.05, 0.02),
        (-0.05, 0.03, 0.05),
        (-0.07, 0.05, 0.02),
        (0.05, -0.03, 0.05),
        (0.0, 0.0, 0.07),
        (0.0, 0.0, 0.04),
        (0.0, 0.0, 0.07),
        (0.0, 0.0, 0.04),
    ][k];
    let pel = [0.0, hip, z + 0.88 + bob];
    let chest = [0.03, sho, z + 1.21 + bob];
    let neck = [0.03, sho, z + 1.4 + bob];
    let head = [0.05, sho * 1.4, z + 1.56 + bob];
    let to = |a: V3, b: V3, t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
    // ---- long legs, on the tips of her toes
    for s in [-1.0f32, 1.0] {
        let top = [pel[0], hip + s * 0.07, pel[2] - 0.04];
        let (knee, foot) = if spin && s > 0.0 {
            // (one of them lifted out behind)
            (
                [-0.22, hip + 0.14, z + 0.66],
                [-0.52, hip + 0.2, z + 0.72 + bob],
            )
        } else if hip * s < -0.04 {
            (
                [0.13, s * 0.1 + hip * 0.4, z + 0.5],
                [0.04, s * 0.12, z + 0.1],
            )
        } else {
            (
                [0.03, s * 0.08 + hip * 0.5, z + 0.48],
                [0.0, s * 0.07, z + 0.1],
            )
        };
        pr(p, top, knee, 0.078, 0.052, d.skin, Mat::Matte);
        pr(p, knee, foot, 0.052, 0.032, d.skin, Mat::Matte);
        let toe = if spin && s > 0.0 {
            [foot[0] - 0.12, foot[1], foot[2] + 0.0]
        } else {
            [foot[0] + 0.05, foot[1], z + 0.01]
        };
        pr(p, foot, toe, 0.032, 0.022, d.skin, Mat::Matte);
        // a vine wound about it
        for j in 0..5 {
            let c = to(foot, knee, 0.12 + j as f32 * 0.15);
            let a = j as f32 * 1.9;
            ball(
                p,
                [c[0] + a.cos() * 0.045, c[1] + a.sin() * 0.045, c[2]],
                0.022,
                if night { SILVER } else { GOLD },
                Mat::Metal,
            );
        }
    }
    pr(
        p,
        [0.0, hip - 0.05, pel[2]],
        [0.0, hip + 0.05, pel[2]],
        0.11,
        0.11,
        d.main,
        Mat::Cloth,
    );
    if night {
        // ---- gauze to the ground before and behind, and open at the sides
        for (a, c) in [
            (0.0f32, d.main),
            (0.24, d.veil),
            (-0.24, d.veil),
            (PI, d.main),
            (PI + 0.32, d.veil),
            (PI - 0.32, d.veil),
        ] {
            let out = if spin { 0.44 } else { 0.12 };
            let v = arc(6, |t| {
                let r = 0.11 + out * t;
                [
                    a.cos() * r,
                    hip + a.sin() * r * 1.15 - hip * 1.8 * t * t,
                    pel[2] + 0.03 - t * if spin { 0.56 } else { 0.76 },
                ]
            });
            chain(p, &v, 0.034, 0.055, c, Mat::Cloth);
            ball(p, v[6], 0.05, d.hem, Mat::Cloth);
            for j in [2, 4] {
                let o = [v[j][0] + a.cos() * 0.05, v[j][1], v[j][2]];
                ball(p, o, 0.018, STARLIT, Mat::Glow);
            }
        }
    } else {
        // ---- petals, in two rows, that lift when she turns
        for (row, n, long, wide) in [(0usize, 11usize, 0.42f32, 0.24f32), (1, 9, 0.26, 0.2)] {
            for j in 0..n {
                let a = (j as f32 + row as f32 * 0.5) / n as f32 * TAU;
                let out = if spin { wide * 1.9 } else { wide * 0.8 };
                let drop = if spin { long * 0.6 } else { long };
                let at = |t: f32| {
                    let r = 0.11 + out * t.powf(0.8);
                    [
                        a.cos() * r,
                        hip * (1.0 - t) + a.sin() * r * 1.12,
                        pel[2] + 0.05 - drop * t * t.sqrt(),
                    ]
                };
                let c = [d.main, d.veil, d.lit][(j + row) % 3];
                pr(p, at(0.0), at(0.55), 0.03, 0.075, c, Mat::Cloth);
                pr(p, at(0.55), at(1.0), 0.075, 0.02, c, Mat::Cloth);
                ball(p, at(1.05), 0.022, d.hem, Mat::Cloth);
            }
        }
    }
    // ---- a chain low on her hips, and drops from it
    for j in 0..14 {
        let a = j as f32 / 14.0 * TAU;
        let c = [a.cos() * 0.125, hip + a.sin() * 0.165, pel[2] + 0.07];
        let m = if night { SILVER } else { GOLD };
        ball(p, c, 0.024, m, Mat::Metal);
        if night && j % 2 == 0 {
            let e = [c[0] * 1.2, hip + (c[1] - hip) * 1.15, c[2] - 0.13];
            pr(p, c, e, 0.01, 0.018, m, Mat::Metal);
        }
    }
    // ---- a bare waist, and the bodice: two leaves, a stem between
    pr(
        p,
        [0.0, hip, pel[2] + 0.07],
        [0.02, sho, chest[2] - 0.07],
        0.086,
        0.094,
        d.skin,
        Mat::Matte,
    );
    pr(
        p,
        [0.01, sho - 0.05, chest[2] + 0.02],
        [0.01, sho + 0.05, chest[2] + 0.02],
        0.11,
        0.11,
        d.main,
        Mat::Cloth,
    );
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.07, sho + s * 0.05, chest[2]],
            [0.05, sho + s * 0.1, chest[2] + 0.1],
            0.075,
            0.03,
            d.lit,
            Mat::Cloth,
        );
    }
    pr(
        p,
        [0.03, sho - 0.09, chest[2] - 0.08],
        [0.03, sho + 0.09, chest[2] - 0.08],
        0.024,
        0.024,
        if night { SILVER } else { GOLD },
        Mat::Metal,
    );
    pr(
        p,
        [0.0, sho - 0.1, chest[2] + 0.13],
        [0.0, sho + 0.1, chest[2] + 0.13],
        0.048,
        0.048,
        d.skin,
        Mat::Matte,
    );
    pr(p, neck, head, 0.036, 0.036, d.skin, Mat::Matte);
    ball(p, [0.12, sho, neck[2] - 0.09], 0.026, STARLIT, Mat::Glow);
    // ---- her arms, that go up like smoke
    let mut hands = [[0.0; 3]; 2];
    for (n, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let o = [0.0, sho + s * 0.135, chest[2] + 0.12];
        let at = |x: f32, y: f32, u: f32| [x, sho + s * y, o[2] + u];
        let (el, ha) = match k {
            // one up and over, the other out and low
            0 | 2 if (k == 0) == (s > 0.0) => (at(0.03, 0.27, 0.22), at(0.06, 0.12, 0.52)),
            0 | 2 => (at(0.02, 0.38, -0.05), at(0.08, 0.64, -0.14)),
            // both out, a wave going along them
            1 => (at(0.02, 0.36, 0.07 * s), at(0.08, 0.66, 0.2 * s + 0.1)),
            3 => (at(0.02, 0.36, -0.07 * s), at(0.08, 0.66, 0.1 - 0.2 * s)),
            // and in the turn a ring over her head, or one hand to the star
            4 | 6 => (at(0.03, 0.27, 0.24), at(0.04, 0.05, 0.52)),
            _ if s > 0.0 => (at(0.06, 0.2, 0.28), at(0.12, 0.2, 0.6)),
            _ => (at(-0.02, 0.36, 0.02), at(-0.06, 0.66, 0.06)),
        };
        pr(p, o, el, 0.042, 0.032, d.skin, Mat::Matte);
        pr(p, el, ha, 0.032, 0.022, d.skin, Mat::Matte);
        ball(p, ha, 0.03, d.skin, Mat::Matte);
        let tip = [ha[0] + 0.02, ha[1] + s * 0.02, ha[2] + 0.055];
        pr(p, ha, tip, 0.024, 0.012, d.skin, Mat::Matte);
        ball(
            p,
            to(o, el, 0.55),
            0.045,
            if night { SILVER } else { GOLD },
            Mat::Metal,
        );
        ball(p, to(el, ha, 0.75), 0.034, d.lit, Mat::Cloth);
        hands[n] = ha;
    }
    if night {
        // ---- the sky, from wrist to wrist behind her
        for (n, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let ha = hands[n];
            for j in 0..5 {
                let t = j as f32 / 4.0;
                let from = to(ha, [-0.06, sho + s * 0.1, neck[2] - 0.06], t);
                let long = 0.34 + 0.5 * t;
                let v = arc(4, |u| {
                    [
                        from[0] - 0.05 - (0.1 + if spin { 0.22 } else { 0.0 }) * u,
                        from[1] + s * 0.05 * u,
                        from[2] - long * u,
                    ]
                });
                let c = if j % 2 == 0 { d.veil } else { d.main };
                chain(p, &v, 0.03, 0.06, c, Mat::Cloth);
                let q = v[1 + (j * 2 + n) % 3];
                ball(p, [q[0] + 0.05, q[1], q[2]], 0.02, STARLIT, Mat::Glow);
            }
        }
    }
    // ---- her face, turned a little up; the ears; and all that hair
    ball(p, head, 0.092, d.skin, Mat::Matte);
    pr(
        p,
        [head[0] + 0.03, head[1], head[2] - 0.03],
        [head[0] + 0.045, head[1], head[2] - 0.07],
        0.06,
        0.032,
        d.skin,
        Mat::Matte,
    );
    ball(
        p,
        [head[0] - 0.035, head[1], head[2] + 0.028],
        0.102,
        d.hair,
        Mat::Hair,
    );
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [head[0] + 0.01, head[1] + s * 0.09, head[2] - 0.01],
            [head[0] - 0.05, head[1] + s * 0.175, head[2] + 0.1],
            0.028,
            0.008,
            d.skin,
            Mat::Matte,
        );
        let e = [head[0] + 0.084, head[1] + s * 0.036, head[2] + 0.006];
        pr(
            p,
            e,
            [e[0] - 0.008, e[1] + s * 0.02, e[2] + 0.01],
            0.013,
            0.007,
            0x20283cff,
            Mat::Detail,
        );
    }
    pr(
        p,
        [head[0] + 0.092, head[1] - 0.013, head[2] - 0.05],
        [head[0] + 0.092, head[1] + 0.013, head[2] - 0.05],
        0.009,
        0.009,
        0xb84858ff,
        Mat::Detail,
    );
    // a circlet: a star upon it, or blossom
    for j in 0..9 {
        let a = (j as f32 / 8.0 - 0.5) * PI * 1.25;
        let c = [
            head[0] - 0.02 + a.cos() * 0.105,
            head[1] + a.sin() * 0.108,
            head[2] + 0.06,
        ];
        if night {
            ball(p, c, 0.014, SILVER, Mat::Metal);
        } else {
            ball(p, c, 0.026, [d.hem, d.lit][j % 2], Mat::Cloth);
        }
    }
    if night {
        ball(
            p,
            [head[0] + 0.1, head[1], head[2] + 0.075],
            0.03,
            STARLIT,
            Mat::Glow,
        );
    }
    for j in 0..5 {
        let s = (j as f32 - 2.0) * 0.5;
        let end = if spin {
            [-0.56, s * 0.22, -0.2 - 0.04 * s.abs()]
        } else {
            [-0.12, s * 0.17 - hip * 2.2, -0.72 + 0.08 * s.abs()]
        };
        let v = arc(6, |t| {
            [
                head[0] - 0.08 + end[0] * t,
                head[1] + s * 0.09 + end[1] * t * t,
                head[2] + end[2] * t - if spin { 0.14 * (t * PI).sin() } else { 0.0 },
            ]
        });
        chain(p, &v, 0.05, 0.018, d.hair, Mat::Hair);
        if !night && j % 2 == 0 {
            ball(p, v[3], 0.03, d.lit, Mat::Cloth);
        }
    }
    // ---- and all of her turned as far as she has got
    let (sn, cs) = turn.sin_cos();
    for q in p {
        for v in [&mut q.a, &mut q.b] {
            (v[0], v[1]) = (v[0] * cs - v[1] * sn, v[0] * sn + v[1] * cs);
        }
    }
}

/// how many there are with the fourth, who is a girl or her grandmother
pub(super) const WITH_FOURTH: usize = TROUPE + 2;
/// The fourth (*The Fourth Was Laughing*, `web/studio/plan.txt`), `old` or
/// not, in the eight figures of her own part, two to a beat: a hand given, a
/// turn, under an arm, and up. No elf: a blue frock, an apron, round ears.
pub(super) fn fourth(p: &mut P, old: bool, k: usize) {
    const FROCK: u32 = 0x4870a8ff;
    const LIT: u32 = 0x7ca4d8ff;
    const LINEN: u32 = 0xf4f0e4ff;
    const BOOT: u32 = 0x5c3818ff;
    let (skin, hair) = if old {
        (0xe0b090ff, 0xf0ece4ff)
    } else {
        (0xe8b48cff, 0x7c4c24ff)
    };
    let z = 0.28;
    let (beat, half) = (k / 2, k % 2);
    // how high she gets, and how low; both less than they were
    let (up, down) = if old { (0.1, 0.07) } else { (0.34, 0.2) };
    let (rise, turn, lean) = match (beat, half) {
        (0, 0) => (0.0, 0.0, 0.04),
        (0, _) => (0.03, 0.0, -0.02),
        (1, 0) => (0.03, 0.25, 0.0),
        (1, _) => (0.03, 0.6, 0.0),
        (2, 0) => (-down, 0.0, 0.12),
        (2, _) => (-down * 0.8, 0.0, -0.12),
        (_, 0) => (up, 0.0, 0.0),
        _ => (up * 0.6, 0.0, 0.0),
    };
    // (she was never as tall as they are)
    let low = -0.1;
    let pel = [0.0, 0.0, z + 0.86 + low + rise];
    let chest = [0.02, lean, pel[2] + 0.31];
    let head = [0.05, lean * 1.5, chest[2] + 0.35];
    // ---- her legs, and her boots
    for s in [-1.0f32, 1.0] {
        let top = [0.0, s * 0.07, pel[2] - 0.06];
        let (knee, foot) = match beat {
            // (one of the two leaves the ground behind)
            3 if s > 0.0 => ([-0.1, 0.16, pel[2] - 0.34], [-0.36, 0.24, pel[2] - 0.5]),
            3 => ([0.1, -0.12, pel[2] - 0.36], [0.02, -0.14, pel[2] - 0.7]),
            1 if s > 0.0 => ([0.18, 0.08, pel[2] - 0.3], [0.04, 0.03, pel[2] - 0.52]),
            2 => ([0.16, s * 0.18, z + 0.36], [0.0, s * 0.17, z + 0.06]),
            _ => ([0.03, s * 0.08, z + 0.4], [0.0, s * 0.08, z + 0.06]),
        };
        pr(p, top, knee, 0.075, 0.055, skin, Mat::Matte);
        pr(p, knee, foot, 0.058, 0.046, BOOT, Mat::Matte);
        pr(
            p,
            foot,
            [foot[0] + 0.11, foot[1], foot[2] - 0.02],
            0.05,
            0.04,
            BOOT,
            Mat::Matte,
        );
    }
    // ---- the frock, out in the turn and up in the leap; the apron on it
    let wide = [0.24, 0.42, 0.28, 0.4][beat];
    let long = [0.5, 0.42, 0.42, 0.36][beat];
    let n = 16;
    for j in 0..n {
        let a = j as f32 / n as f32 * TAU;
        let at = |t: f32| {
            let r = 0.1 + (wide - 0.1) * t;
            [
                a.cos() * r,
                a.sin() * r * 1.1 - lean * 0.8 * t,
                pel[2] + 0.06 - long * t,
            ]
        };
        let front = a.cos() > 0.62;
        let c = if front {
            LINEN
        } else {
            [FROCK, LIT, FROCK, FROCK][j % 4]
        };
        pr(p, at(0.0), at(0.5), 0.04, 0.06, c, Mat::Cloth);
        pr(p, at(0.5), at(1.0), 0.06, 0.075, c, Mat::Cloth);
        ball(
            p,
            at(1.02),
            0.04,
            if front { FROCK } else { LINEN },
            Mat::Cloth,
        );
    }
    pr(
        p,
        [0.0, 0.0, pel[2] + 0.06],
        chest,
        0.1,
        0.12,
        FROCK,
        Mat::Cloth,
    );
    pr(
        p,
        [0.09, 0.0, pel[2] + 0.1],
        [0.1, lean, chest[2]],
        0.05,
        0.06,
        LINEN,
        Mat::Cloth,
    );
    // (an oak-tree, with a hole in it)
    ball(p, [0.16, lean, chest[2]], 0.03, 0x409048ff, Mat::Cloth);
    pr(
        p,
        [0.0, lean - 0.1, chest[2] + 0.1],
        [0.0, lean + 0.1, chest[2] + 0.1],
        0.06,
        0.06,
        FROCK,
        Mat::Cloth,
    );
    pr(
        p,
        [0.03, lean, chest[2] + 0.16],
        head,
        0.038,
        0.038,
        skin,
        Mat::Matte,
    );
    // ---- arms
    for s in [-1.0f32, 1.0] {
        let o = [0.0, lean + s * 0.13, chest[2] + 0.1];
        let at = |x: f32, y: f32, u: f32| [x, lean + s * y, o[2] + u];
        let (el, ha) = match (beat, half) {
            // her right hand to whoever holds one out to it
            (0, _) if s < 0.0 => (
                at(0.06, 0.32, 0.02),
                at(0.08, 0.56, 0.06 + 0.05 * half as f32),
            ),
            (0, _) => (at(0.03, 0.26, 0.2), at(0.04, 0.2, 0.44)),
            (1, _) => (at(0.03, 0.25, 0.22), at(0.04, 0.06, 0.46)),
            (2, _) => (at(0.08, 0.3, -0.08), at(0.12, 0.5, -0.12 - 0.1 * s * lean)),
            _ => (at(0.02, 0.28, 0.2), at(0.05, 0.46, 0.44)),
        };
        let m = [0, 1, 2].map(|i| o[i] + (el[i] - o[i]) * 0.6);
        pr(p, o, m, 0.058, 0.05, FROCK, Mat::Cloth);
        ball(p, m, 0.05, LINEN, Mat::Cloth);
        pr(p, m, el, 0.04, 0.034, skin, Mat::Matte);
        pr(p, el, ha, 0.034, 0.026, skin, Mat::Matte);
        ball(p, ha, 0.036, skin, Mat::Matte);
    }
    // ---- her face, laughing; the ears, that are round
    ball(p, head, 0.1, skin, Mat::Matte);
    ball(
        p,
        [head[0] - 0.035, head[1], head[2] + 0.03],
        0.108,
        hair,
        Mat::Hair,
    );
    for s in [-1.0f32, 1.0] {
        ball(
            p,
            [head[0] + 0.005, head[1] + s * 0.1, head[2] - 0.01],
            0.03,
            skin,
            Mat::Matte,
        );
        let e = [head[0] + 0.092, head[1] + s * 0.038, head[2] + 0.012];
        pr(
            p,
            e,
            [e[0] - 0.006, e[1] + s * 0.018, e[2] - 0.004],
            0.012,
            0.008,
            0x281818ff,
            Mat::Detail,
        );
        ball(
            p,
            [head[0] + 0.08, head[1] + s * 0.056, head[2] - 0.03],
            0.02,
            0xf09c84ff,
            Mat::Detail,
        );
    }
    pr(
        p,
        [head[0] + 0.094, head[1] - 0.026, head[2] - 0.046],
        [head[0] + 0.094, head[1] + 0.026, head[2] - 0.046],
        0.016,
        0.016,
        0xfcf4e4ff,
        Mat::Detail,
    );
    if old {
        ball(
            p,
            [head[0] - 0.09, head[1], head[2] + 0.12],
            0.07,
            hair,
            Mat::Hair,
        );
    } else {
        // two plaits, that go wherever she has just been
        for s in [-1.0f32, 1.0] {
            let fly = if beat == 1 || beat == 3 { 0.3 } else { 0.1 };
            let v = arc(5, |t| {
                [
                    head[0] - 0.08 - fly * t,
                    head[1] + s * (0.08 + 0.1 * t),
                    head[2] - (0.42 - fly) * t,
                ]
            });
            chain(p, &v, 0.042, 0.026, hair, Mat::Hair);
            ball(p, v[5], 0.034, LIT, Mat::Cloth);
        }
    }
    let (sn, cs) = (turn * TAU).sin_cos();
    for q in p {
        for v in [&mut q.a, &mut q.b] {
            (v[0], v[1]) = (v[0] * cs - v[1] * sn, v[0] * sn + v[1] * cs);
        }
    }
}

/// One of them in silver, `size` of life, her feet at `at`.
fn silver(p: &mut P, who: usize, k: usize, size: f32, at: V3) {
    let mut q = vec![];
    dancer(&mut q, who, k);
    let low = q.iter().map(|q| (q.a[2] - q.ra).min(q.b[2] - q.rb));
    let low = low.fold(f32::INFINITY, f32::min);
    for q in &mut q {
        for v in [&mut q.a, &mut q.b] {
            *v = [
                at[0] + v[0] * size,
                at[1] + v[1] * size,
                at[2] + (v[2] - low) * size,
            ];
        }
        q.ra *= size;
        q.rb *= size;
        if matches!(q.mat, Mat::Glow) {
            continue;
        }
        let c = q.color;
        let l = ((c >> 24) * 3 + (c >> 16 & 255) * 5 + (c >> 8 & 255) * 2) / 10;
        q.color = WOOD[2 + (l as usize * 4 / 256).min(3)];
        q.mat = Mat::Stone;
    }
    p.append(&mut q);
}

// --------------------------------------------------------------- the walls

/// How a bay of the wall is at (u, v), both 0 to 1: 0 to 5 how far out the
/// wood stands; 6 blue glass, 7 paler, 8 a star in it; `k` which bay it is.
fn relief(k: usize, u: f32, v: f32) -> usize {
    let (x, y) = (u * 32.0, v * 54.0);
    let e = x.min(32.0 - x);
    if y < 2.0 {
        return 3;
    }
    // the roots, and waves of leaves between them
    if y < 9.0 {
        let root = 3.0 + (9.0 - y) * 0.45;
        if e < root {
            return if e > root - 1.0 { 2 } else { 4 };
        }
        let q = y - 5.5 - (x * PI / 8.0).sin() * 1.3;
        let l = ((x % 4.0) - 2.0).abs();
        return if q.abs() < 0.6 {
            5
        } else if q.abs() < 2.4 - l * 0.8 {
            3
        } else {
            1
        };
    }
    if y < 10.5 {
        return 5;
    }
    if y < 43.0 {
        // two trunks that lean together, and cross, into a point
        let h = ((y - 26.0) / 17.0).max(0.0);
        let inner = 3.0 + 13.2 * h * h * (1.4 - 0.4 * h);
        if (e - inner).abs() < 1.5 {
            return if e < inner { 5 } else { 4 };
        }
        if e < inner {
            // boughs and leaves, in the corners over the arch
            if e < 1.6 && h == 0.0 {
                return 3;
            }
            let (a, b) = (e * 0.9 + y * 0.55, e * 0.8 - y * 0.6);
            return if a.sin() * b.cos() > 0.35 {
                4
            } else if (a.sin() * b.cos()).abs() < 0.12 {
                2
            } else {
                1
            };
        }
        if k % 2 == 1 {
            // the glass: slim lights, a rose of a star, or the young moon
            let (cx, cy) = (x - 16.0, y - 32.5);
            let r = cx.hypot(cy);
            if k == 3 {
                let moon = r < 6.6 && (cx - 2.6).hypot(cy - 1.4) > 5.4;
                if moon {
                    return 8;
                }
            } else {
                let a = cy.atan2(cx);
                let ray = 1.6 + 5.6 * (a * 4.0).cos().abs().powi(6);
                if r < ray {
                    return 8;
                }
            }
            if (6.9..7.9).contains(&r) {
                return 5;
            }
            if y < 26.0 && ((cx.abs() - 4.4).abs() < 0.6 || cx.abs() < 0.6) {
                return 5;
            }
            if y < 13.0 {
                return 4;
            }
            let pane = ((x * 0.5).floor() * 0.73 + (y * 0.3).floor() * 0.41).fract();
            return if pane > 0.66 { 7 } else { 6 };
        }
        // the niche, dark, for whoever dances in it
        return usize::from(e - inner < 2.4);
    }
    // the bough along the top, stars and leaves by turns
    if y < 44.5 {
        return 5;
    }
    if y < 49.5 {
        let c = (x % 10.7) - 5.35;
        let q = y - 47.0;
        let star = c.abs() * q.abs() < 0.55 && c.abs() < 2.6;
        let leaf = (c.abs() - 4.6).abs() / 0.9 + q.abs() / 2.1 < 1.0;
        return if star {
            5
        } else if leaf {
            4
        } else {
            1
        };
    }
    3 + (y > 51.5) as usize
}

/// A run of the wall's face, one tile of it.
fn bay(k: usize, p: &mut P, b: &mut B) {
    let (nx, ny) = (32, 54);
    let (w, h) = (HALF * 2.0 / nx as f32, TALL / ny as f32);
    for j in 0..ny {
        let v = (j as f32 + 0.5) / ny as f32;
        let mut i = 0;
        while i < nx {
            let at = |i: usize| relief(k, (i as f32 + 0.5) / nx as f32, v);
            let l = at(i);
            let from = i;
            while i < nx && at(i) == l {
                i += 1;
            }
            let (c, mat) = match l {
                6 => (0x4878d8ff, Mat::Glow),
                7 => (0x78a8f0ff, Mat::Glow),
                8 => (0xf4f8ffff, Mat::Glow),
                l => (WOOD[l], Mat::Stone),
            };
            let out = 0.013 * if l > 5 { 1.0 } else { l as f32 };
            let y = -HALF + (from + i) as f32 * 0.5 * w;
            let half = [0.01 + out, (i - from) as f32 * 0.5 * w, h * 0.5];
            bx(b, [out, y, (j as f32 + 0.5) * h], half, 0.0, c, mat);
        }
    }
    eaves(p, b);
    if k % 2 == 0 {
        // whoever is in the niche
        let (who, fig) = [(3, 0), (0, 5), (4, 5)][k / 2];
        silver(p, who, fig, 0.68, [0.12, 0.0, 0.52]);
        bx(
            b,
            [0.12, 0.0, 0.5],
            [0.13, 0.28, 0.025],
            0.0,
            WOOD[5],
            Mat::Stone,
        );
        ball(p, [0.14, 0.0, 1.98], 0.05, STARLIT, Mat::Glow);
    }
    if k == 0 || k == 3 {
        // a spray of golden leaves, that has come through
        for j in 0..11 {
            let t = j as f32 / 10.0;
            let y = -0.62 + 0.24 * (t * 7.0).sin().abs();
            let c = [0.12, y, 0.7 + t * 1.2];
            pr(
                p,
                c,
                [0.18, y + 0.09, c[2] + 0.07],
                0.04,
                0.014,
                [LEAF, 0xf8dc88ff][j % 2],
                Mat::Cloth,
            );
        }
    }
}
/// The eaves: long leaves of silver, one over another.
fn eaves(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.06, 0.0, 2.2],
        [0.09, HALF, 0.05],
        0.0,
        WOOD[4],
        Mat::Stone,
    );
    for j in 0..8 {
        let y = -HALF + (j as f32 + 0.5) * HALF / 4.0;
        let c = [0x9cb4dcff, 0xb8ccecff][j % 2];
        pr(
            p,
            [0.1, y, 2.24],
            [0.27, y, 2.06],
            0.075,
            0.018,
            c,
            Mat::Metal,
        );
    }
}

/// The doorway: the two trees, and what they hold up between them.
fn door(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.02],
        [0.06, HALF, 0.02],
        0.0,
        WOOD[4],
        Mat::Stone,
    );
    let low = 1.5;
    bx(
        b,
        [0.02, 0.0, low + 0.35],
        [0.03, HALF, 0.35],
        0.0,
        WOOD[1],
        Mat::Stone,
    );
    for s in [-1.0f32, 1.0] {
        let bow = arc(14, |t| {
            [0.1, s * 0.66 * (1.0 - t * t), low + 0.02 + 0.52 * t]
        });
        chain(p, &bow, 0.06, 0.035, WOOD[5], Mat::Stone);
        let up = arc(8, |t| {
            [
                0.1,
                s * (0.66 - 0.4 * t),
                low + 0.3 + 0.32 * (t * PI * 0.5).sin(),
            ]
        });
        chain(p, &up, 0.035, 0.02, WOOD[4], Mat::Stone);
        for (j, v) in bow.iter().enumerate().skip(1).step_by(2) {
            let c = [LEAF, 0xf8dc88ff][j / 2 % 2];
            pr(
                p,
                *v,
                [0.2, v[1] + s * 0.05, v[2] - 0.1],
                0.04,
                0.012,
                c,
                Mat::Cloth,
            );
        }
    }
    // the evening star
    for j in 0..4 {
        let a = j as f32 * PI / 4.0;
        let r = if j % 2 == 0 { 0.17 } else { 0.08 };
        let (c, s) = (a.cos() * r, a.sin() * r);
        let o = low + 0.34;
        pr(
            p,
            [0.2, -c, o - s],
            [0.2, c, o + s],
            0.02,
            0.02,
            STARLIT,
            Mat::Glow,
        );
    }
    eaves(p, b);
}

// ------------------------------------------------------------- in the house

/// Moonstone, a star of silver let into each flag.
fn floor(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.12],
        [HALF, HALF, 0.12],
        0.0,
        0x8c9cc8ff,
        Mat::Stone,
    );
    bx(
        b,
        [0.0, 0.0, 0.26],
        [HALF, HALF, 0.022],
        0.0,
        0xc8d4f0ff,
        Mat::Stone,
    );
    for j in 0..8 {
        let a = j as f32 / 8.0 * TAU;
        let r = if j % 2 == 0 { 0.46 } else { 0.24 };
        pr(
            p,
            [a.cos() * 0.06, a.sin() * 0.06, 0.28],
            [a.cos() * r, a.sin() * r, 0.28],
            0.045,
            0.012,
            [0xf4f8ffff, 0x6c80c0ff][j % 2],
            Mat::Metal,
        );
    }
    // lamps no bigger than a snowdrop, along the front
    for j in 0..5 {
        let y = (j as f32 - 2.0) * 0.3;
        ball(p, [0.74, y, 0.14], 0.04, 0xf4f8ffff, Mat::Metal);
        ball(p, [0.77, y, 0.1], 0.03, 0xa8d0ffff, Mat::Glow);
    }
}
/// The willow at the back of it, white, with the moon in its hair.
fn willow(p: &mut P, b: &mut B, moon: bool) {
    floor(p, b);
    bx(
        b,
        [-0.66, 0.0, 1.25],
        [0.02, HALF, 0.98],
        0.0,
        0x20306cff,
        Mat::Matte,
    );
    for j in (0..19).filter(|_| moon) {
        let y = (j as f32 / 18.0 * 2.0 - 1.0) * 0.4;
        let half = (0.16 - y * y).max(0.0).sqrt();
        if half > 0.03 {
            pr(
                p,
                [-0.62, y, 1.52 - half],
                [-0.62, y, 1.52 + half],
                0.026,
                0.026,
                0xf0f4ffff,
                Mat::Glow,
            );
        }
    }
    let bough = arc(10, |t| {
        [-0.54, (t * 2.0 - 1.0) * HALF, 2.12 + 0.1 * (t * PI).sin()]
    });
    chain(p, &bough, 0.07, 0.07, WOOD[4], Mat::Stone);
    for j in 0..13 {
        let y0 = (j as f32 / 12.0 * 2.0 - 1.0) * 0.68;
        let far = if moon {
            (y0.abs() / 0.68).powf(0.7)
        } else {
            // (some of it longer than the rest)
            0.66 + 0.34 * (j as f32 * 2.1).sin()
        };
        let n = 4 + (far * 17.0) as usize;
        for q in 0..n {
            let t = q as f32;
            let y = y0 + 0.03 * (t * 0.7 + j as f32).sin();
            let zz = 2.1 - t * 0.078;
            let c = [0xc4dcf4ff, 0x90b4dcff, 0xe8f4ffff][(q + j) % 3];
            pr(
                p,
                [-0.5, y, zz],
                [-0.48, y + 0.02, zz - 0.07],
                0.028,
                0.012,
                c,
                Mat::Cloth,
            );
        }
        if j % 3 == 1 {
            ball(
                p,
                [-0.44, y0, 2.1 - n as f32 * 0.078],
                0.03,
                0xc8e4ffff,
                Mat::Glow,
            );
        }
    }
}
/// A white tree, that holds up the roof and does not mind; lamps in it.
fn tree(p: &mut P) {
    for j in 0..7 {
        let a = j as f32 / 7.0 * TAU + 0.3;
        pr(
            p,
            [a.cos() * 0.06, a.sin() * 0.06, 0.24],
            [a.cos() * 0.34, a.sin() * 0.34, 0.02],
            0.08,
            0.03,
            WOOD[3 + j % 2],
            Mat::Stone,
        );
    }
    let trunk = arc(10, |t| {
        [
            0.05 * (t * 5.0).sin(),
            0.05 * (t * 4.0).cos(),
            0.1 + t * 1.35,
        ]
    });
    chain(p, &trunk, 0.13, 0.08, WOOD[5], Mat::Stone);
    for j in 0..9 {
        let a = j as f32 / 9.0 * TAU;
        let r = 0.5 + 0.12 * (j % 2) as f32;
        let v = arc(6, |t| {
            [
                a.cos() * r * t,
                a.sin() * r * t,
                1.35 + 0.75 * (t * PI * 0.62).sin() + 0.05 * (j % 3) as f32,
            ]
        });
        chain(p, &v, 0.055, 0.014, WOOD[4], Mat::Stone);
        for (n, c) in v.iter().enumerate().skip(2) {
            for q in 0..5 {
                let h = (j * 7 + n * 3 + q) as f32;
                let o = [h * 2.4, h * 1.7, h * 3.1].map(|h| h.sin() * 0.13);
                let l = [c[0] + o[0], c[1] + o[1], c[2] + o[2] * 0.8];
                let m = [LEAF, 0xf8dc88ff, 0xd09028ff][(j + n + q) % 3];
                pr(
                    p,
                    l,
                    [l[0] + 0.05, l[1] + 0.03, l[2] - 0.05],
                    0.045,
                    0.014,
                    m,
                    Mat::Cloth,
                );
            }
        }
        if j % 2 == 0 {
            let e = v[5];
            let low = [e[0], e[1], e[2] - 0.34];
            pr(p, e, low, 0.007, 0.007, SILVER, Mat::Metal);
            ball(p, low, 0.055, 0xc0e0ffff, Mat::Glow);
            ball(p, [low[0], low[1], low[2] + 0.06], 0.03, SILVER, Mat::Metal);
        }
    }
}
/// A dancer in silver, her foot upon a shell of the same.
fn statue(p: &mut P, b: &mut B) {
    for (z, r, c) in [(0.05f32, 0.42f32, WOOD[3]), (0.14, 0.34, WOOD[4])] {
        bx(b, [0.0, 0.0, z], [r, r, 0.05], 0.0, c, Mat::Stone);
    }
    for j in 0..12 {
        let a = j as f32 / 12.0 * TAU;
        let (x, y) = (a.cos(), a.sin());
        pr(
            p,
            [x * 0.1, y * 0.1, 0.2],
            [x * 0.32, y * 0.32, 0.42],
            0.06,
            0.045,
            WOOD[3 + j % 3],
            Mat::Stone,
        );
    }
    silver(p, 5, 5, 0.95, [0.0, 0.0, 0.34]);
}
/// Still water in a ring of white roots; somebody has let stars into it.
fn pool(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.05],
        [0.44, 0.44, 0.05],
        0.0,
        0x182860ff,
        Mat::Matte,
    );
    for q in 0..8 {
        let r = 0.5 - q as f32 * 0.065;
        let c = if q < 3 { 0x2c50a0ff } else { 0x3c70c8ff };
        ring(p, [0.0, 0.0, 0.1], r, 0.04, c, Mat::Metal);
    }
    let edge = arc(30, |t| {
        let a = t * TAU;
        let r = 0.58 + 0.03 * (a * 5.0).sin();
        [a.cos() * r, a.sin() * r, 0.15 + 0.04 * (a * 7.0).cos()]
    });
    chain(p, &edge, 0.065, 0.065, WOOD[4], Mat::Stone);
    for j in 0..9 {
        let a = j as f32 * 2.4;
        let r = 0.08 + 0.042 * j as f32;
        ball(
            p,
            [a.cos() * r, a.sin() * r, 0.16],
            0.022,
            STARLIT,
            Mat::Glow,
        );
    }
    for (x, y) in [(0.24f32, 0.2f32), (-0.2, 0.28), (0.12, -0.32)] {
        for j in 0..6 {
            let a = j as f32 / 6.0 * TAU;
            pr(
                p,
                [x, y, 0.16],
                [x + a.cos() * 0.09, y + a.sin() * 0.09, 0.22],
                0.03,
                0.012,
                0xf8f0ffff,
                Mat::Cloth,
            );
        }
        ball(p, [x, y, 0.2], 0.026, GOLD, Mat::Glow);
    }
}
/// A harp as tall as whoever plays it, a swan's neck to it.
fn harp(p: &mut P) {
    let wood = 0xf0e4c8ff;
    let back = arc(10, |t| [0.0, -0.3 + 0.1 * t, 0.12 + 1.3 * t]);
    chain(p, &back, 0.09, 0.05, wood, Mat::Wood);
    let post = arc(12, |t| [0.0, 0.42 + 0.12 * (t * PI).sin(), 0.12 + 1.35 * t]);
    chain(p, &post, 0.045, 0.04, wood, Mat::Wood);
    let over = arc(12, |t| {
        [0.0, -0.2 + 0.62 * t, 1.42 - 0.2 * (t * PI).sin() + 0.06 * t]
    });
    chain(p, &over, 0.05, 0.045, wood, Mat::Wood);
    pr(
        p,
        [0.0, -0.32, 0.1],
        [0.0, 0.42, 0.1],
        0.07,
        0.06,
        wood,
        Mat::Wood,
    );
    let swan = arc(10, |t| {
        let a = t * PI * 1.35;
        [0.0, 0.5 - a.cos() * 0.08, 1.48 + 0.26 * t + a.sin() * 0.05]
    });
    chain(p, &swan, 0.04, 0.024, wood, Mat::Wood);
    let e = swan[10];
    ball(p, e, 0.045, wood, Mat::Wood);
    pr(
        p,
        e,
        [0.0, e[1] + 0.12, e[2] - 0.03],
        0.024,
        0.01,
        GOLD,
        Mat::Metal,
    );
    for j in 0..9 {
        let t = (j as f32 + 1.0) / 10.0;
        let y = -0.22 + 0.58 * t;
        let top = 1.4 - 0.2 * (t * PI).sin();
        pr(
            p,
            [0.0, y, top],
            [0.0, y, 0.18],
            0.008,
            0.008,
            0xd8ecffff,
            Mat::Glow,
        );
    }
    for s in 0..5 {
        ball(
            p,
            [0.05, -0.3 + 0.02 * s as f32, 0.3 + 0.22 * s as f32],
            0.026,
            LEAF,
            Mat::Metal,
        );
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    match kind.checked_sub(P_MOON) {
        Some(k @ 0..=4) => bay(k, p, b),
        Some(5) => door(p, b),
        Some(6) => floor(p, b),
        Some(k @ (7 | 12)) => willow(p, b, k == 7),
        Some(8) => tree(p),
        Some(9) => statue(p, b),
        Some(10) => pool(p, b),
        Some(11) => harp(p),
        _ => return false,
    }
    true
}

// ----------------------------------------------------------- the paintings

type V2 = (f32, f32);
/// Somebody dancing, in a painting: her joints, from the feet up.
struct Pose {
    legs: [[V2; 3]; 2],
    /// hips, waist, breast
    body: [V2; 3],
    arms: [[V2; 3]; 2],
    head: V2,
    size: f32,
}
struct Paint {
    skin: u32,
    shade: u32,
    dress: u32,
    lit: u32,
    hair: u32,
    metal: u32,
    /// no elf, and properly dressed
    frock: bool,
}
/// What there is of her at `q`.
fn painted(q: V2, o: V2, w: &Pose, c: &Paint) -> Option<u32> {
    use super::revue::{along, by};
    let s = w.size;
    let q = ((q.0 - o.0) / s, (q.1 - o.1) / s);
    let light = |v: V2| if q.0 > v.0 { c.skin } else { c.shade };
    let (hx, hy) = w.head;
    // the face: an eye shut, a mouth, the long ear; the circlet
    if (q.1 - hy - 0.004).abs() < 0.007
        && ((q.0 - hx - 0.022).abs() < 0.012 || (q.0 - hx + 0.012).abs() < 0.01)
    {
        return Some(0x303048ff);
    }
    if by(q, (hx + 0.004, hy - 0.03), (hx + 0.016, hy - 0.03), 0.006) {
        return Some(0xb84858ff);
    }
    if by(q, (hx - 0.05, hy + 0.046), (hx + 0.046, hy + 0.05), 0.007) {
        return Some(c.metal);
    }
    let ear = ((q.0 - hx + 0.045) / -0.075).clamp(0.0, 1.0);
    if !c.frock
        && by(
            q,
            (hx - 0.045, hy),
            (hx - 0.12, hy + 0.055),
            0.016 * (1.0 - ear * 0.7),
        )
    {
        return Some(c.skin);
    }
    if ((q.0 - hx - 0.004) / 0.046).hypot((q.1 - hy) / 0.058) < 1.0 {
        return Some(light((hx - 0.01, 0.0)));
    }
    for a in &w.arms {
        if by(q, a[1], a[2], 0.017) || by(q, a[0], a[1], 0.021) {
            return Some(light(a[1]));
        }
        let m = ((a[0].0 + a[1].0) * 0.5, (a[0].1 + a[1].1) * 0.5);
        if (q.0 - m.0).hypot(q.1 - m.1) < 0.026 {
            return Some(c.metal);
        }
    }
    let [hip, waist, chest] = w.body;
    if by(
        q,
        (chest.0 - 0.032, chest.1),
        (chest.0 + 0.032, chest.1 + 0.004),
        0.04,
    ) {
        return Some(if q.1 > chest.1 + 0.01 { c.lit } else { c.dress });
    }
    if along(q, &[(hx, hy - 0.04), (chest.0, chest.1 + 0.055)], 0.02) {
        return Some(c.shade);
    }
    if by(
        q,
        (chest.0 - 0.06, chest.1 + 0.056),
        (chest.0 + 0.06, chest.1 + 0.056),
        0.022,
    ) {
        return Some(light(chest));
    }
    if by(
        q,
        (hip.0 - 0.055, hip.1 + 0.035),
        (hip.0 + 0.055, hip.1 + 0.03),
        0.011,
    ) {
        return Some(c.metal);
    }
    if by(q, waist, chest, 0.043) || by(q, waist, (hip.0, hip.1 + 0.03), 0.046) {
        if c.frock {
            return Some(c.dress);
        }
        return Some(light(waist));
    }
    None
}
fn legs(q: V2, o: V2, w: &Pose, c: &Paint) -> Option<u32> {
    use super::revue::by;
    let q = ((q.0 - o.0) / w.size, (q.1 - o.1) / w.size);
    w.legs.iter().find_map(|l| {
        (by(q, l[0], l[1], 0.034) || by(q, l[1], l[2], 0.022)).then(|| {
            if q.0 > (l[0].0 + l[1].0) * 0.5 {
                c.skin
            } else {
                c.shade
            }
        })
    })
}
fn hash(x: f32, y: f32) -> f32 {
    ((x * 12.9898 + y * 78.233).sin() * 43758.547).fract().abs()
}
/// Points of light, scattered; how big each is in its own square.
fn stars(x: f32, y: f32, n: f32) -> bool {
    let (i, j) = ((x * n).floor(), (y * n).floor());
    let h = hash(i, j);
    let (u, v) = (
        (x * n).fract() - 0.3 - 0.4 * hash(j, i),
        (y * n).fract() - 0.5,
    );
    h > 0.62 && u.abs() + v.abs() < 0.08 + 0.2 * (h - 0.62)
}
/// A petal, falling: which colour, if there is one.
fn petals(x: f32, y: f32, n: f32) -> Option<u32> {
    let (i, j) = ((x * n).floor(), (y * n).floor());
    let h = hash(i + 7.0, j);
    if h < 0.55 {
        return None;
    }
    let a = h * 40.0;
    let (u, v) = ((x * n).fract() - 0.5, (y * n).fract() - 0.5);
    let (u, v) = (u * a.cos() - v * a.sin(), u * a.sin() + v * a.cos());
    ((u / 0.34).powi(2) + (v / 0.16).powi(2) < 1.0)
        .then_some([0xffe8f0ff, 0xf0b0c8ff, 0xffd0e0ff][(h * 97.0) as usize % 3])
}

const LEAP: Pose = Pose {
    legs: [
        [(0.02, 0.0), (0.06, -0.19), (0.02, -0.38)],
        [(-0.03, 0.0), (-0.15, -0.09), (-0.32, -0.04)],
    ],
    body: [(0.0, 0.0), (0.005, 0.09), (0.02, 0.18)],
    arms: [
        [(0.075, 0.235), (0.14, 0.34), (0.1, 0.47)],
        [(-0.04, 0.235), (-0.15, 0.24), (-0.27, 0.3)],
    ],
    head: (0.035, 0.325),
    size: 1.0,
};
const RISE: Pose = Pose {
    legs: [
        [(0.03, 0.0), (0.07, -0.19), (0.04, -0.4)],
        [(-0.03, 0.0), (-0.04, -0.2), (-0.01, -0.41)],
    ],
    body: [(0.0, 0.0), (-0.012, 0.09), (0.0, 0.18)],
    arms: [
        [(0.06, 0.235), (0.17, 0.31), (0.15, 0.45)],
        [(-0.06, 0.235), (-0.17, 0.31), (-0.15, 0.45)],
    ],
    head: (0.0, 0.325),
    size: 1.0,
};

/// The colour of painting `k` at (x, y), of 0.78 by 1.14, from below.
pub(super) fn painting(k: usize, x: f32, y: f32) -> u32 {
    use super::revue::{along, by, mix_to};
    let q = (x, y);
    let mix = |a, b, t: f32| mix_to(a, b, t.clamp(0.0, 1.0));
    match k {
        // under the white tree, everything coming down at once
        0 => {
            const C: Paint = Paint {
                skin: 0xf4d0b8ff,
                shade: 0xd0a08cff,
                dress: 0xe07c9cff,
                lit: 0xffc8d8ff,
                hair: 0xe8ecf8ff,
                metal: 0xf0c858ff,
                frock: false,
            };
            let o = (0.42, 0.5);
            if let Some(c) = petals(x + 0.01, y, 13.0)
                .filter(|_| hash((x * 13.0).floor(), (y * 13.0).floor()) > 0.6)
            {
                return c;
            }
            if let Some(c) = painted(q, o, &LEAP, &C) {
                return c;
            }
            // the skirt of petals, flying
            let (dx, dy) = (x - o.0, y - o.1 - 0.03);
            let (r, a) = (dx.hypot(dy), dx.atan2(-dy));
            let f = (a + 1.6) * 3.2;
            let edge = ((f.fract() - 0.5) * 2.0).abs();
            if dy < 0.02 && a.abs() < 1.6 && r < 0.2 * (1.0 - 0.35 * edge * edge) {
                return if edge > 0.86 {
                    0xb85078ff
                } else {
                    [0xf0a0b8ff, 0xffd4e0ff, 0xe888a8ff][f as usize % 3]
                };
            }
            if let Some(c) = legs(q, o, &LEAP, &C) {
                return c;
            }
            let h = (o.0 + 0.035, o.1 + 0.33);
            let wave = 0.02 * (x * 26.0).sin();
            if (x - h.0 + 0.012).hypot(y - h.1 - 0.012) < 0.062
                || along(
                    q,
                    &[
                        (h.0 - 0.03, h.1),
                        (h.0 - 0.16, h.1 + 0.03 + wave),
                        (h.0 - 0.31, h.1 - 0.05 + wave),
                    ],
                    0.034,
                )
            {
                return if (y * 60.0 + x * 20.0).sin() > 0.5 {
                    0xb8c0d8ff
                } else {
                    C.hair
                };
            }
            // the tree
            if along(
                q,
                &[(0.7, 0.06), (0.66, 0.4), (0.72, 0.75), (0.64, 1.1)],
                0.036 - 0.014 * y,
            ) || along(q, &[(0.69, 0.66), (0.5, 0.95), (0.2, 1.04)], 0.014)
                || along(q, &[(0.3, 1.01), (0.12, 0.93)], 0.008)
            {
                return if (x * 40.0 + (y * 9.0).sin()).fract() > 0.35 {
                    0xf0f0f8ff
                } else {
                    0xb0b8d0ff
                };
            }
            let crown = hash((x * 34.0).floor(), (y * 34.0).floor());
            let high = y + 0.1 * (x * 9.0).sin();
            if high > 0.98 + 0.12 * crown {
                return [0xf8c8d8ff, 0xf0a0bcff, 0xffe8f0ff][(crown * 30.0) as usize % 3];
            }
            if y < 0.09 {
                return if crown > 0.6 { 0xf4c0d0ff } else { 0x3c6858ff };
            }
            mix(0x58a098ff, 0x284878ff, y * 0.95 + 0.08 * (x * 5.0).sin())
        }
        // against the moon, the sky for a cloak
        1 => {
            const C: Paint = Paint {
                skin: 0xe8c4a8ff,
                shade: 0xa87c7cff,
                dress: 0x4058c0ff,
                lit: 0xa0bcffff,
                hair: 0x141430ff,
                metal: 0xe0ecffff,
                frock: false,
            };
            let o = (0.39, 0.5);
            let s = (0.39, 1.02);
            let (sx, sy) = ((x - s.0).abs(), (y - s.1).abs());
            if sx * sy < 0.00012 && sx.max(sy) < 0.085 || sx.hypot(sy) < 0.016 {
                return 0xffffffff;
            }
            if let Some(c) = painted(q, o, &RISE, &C) {
                return c;
            }
            if by(
                q,
                (0.39, 0.53),
                (0.385, 0.13),
                0.036 + (0.53 - y).max(0.0) * 0.07,
            ) {
                let f = ((x - 0.39) / (0.05 + (0.53 - y) * 0.1) * 3.0).sin();
                return if stars(x, y, 26.0) {
                    0xf0f8ffff
                } else if f > 0.4 {
                    0x6880e0ff
                } else {
                    0x3448a8ff
                };
            }
            if let Some(c) = legs(q, o, &RISE, &C) {
                return c;
            }
            // from her wrists, and to the ground
            let d = (x - 0.39).abs();
            let top = 0.95 - (d - 0.15).max(0.0) * 1.5 - (0.15 - d).max(0.0) * 1.6;
            if d < 0.33 - 0.1 * (y - 0.35).abs() && y < top && y > 0.08 {
                if stars(x, y, 17.0) {
                    return 0xe8f4ffff;
                }
                let fold = (d * 62.0 - y * 9.0).sin();
                return if fold > 0.72 {
                    0x5058b0ff
                } else if fold < -0.6 {
                    0x181c50ff
                } else {
                    0x282e78ff
                };
            }
            let m = (x - 0.39).hypot(y - 0.6);
            if m < 0.36 {
                let sea = ((x * 9.0).sin() * (y * 8.0 + 1.0).cos()) > 0.45;
                return if sea { 0xd8d8e8ff } else { 0xf4f0e0ff };
            }
            if y < 0.1 + 0.02 * (x * 14.0).sin() {
                return 0x101c38ff;
            }
            if stars(x, y, 14.0) {
                return 0xd8e4ffff;
            }
            mix(0x5870b8ff, 0x141c4cff, (m - 0.36) * 3.0)
        }
        // three of them upon the water, and three under it
        2 | 4 => {
            const C: [Paint; 4] = [
                Paint {
                    skin: 0xa87450ff,
                    shade: 0x785038ff,
                    dress: 0xd89828ff,
                    lit: 0xffe088ff,
                    hair: 0x1c1826ff,
                    metal: 0xffe8a0ff,
                    frock: false,
                },
                Paint {
                    skin: 0xf4d4bcff,
                    shade: 0xc8a090ff,
                    dress: 0x38987cff,
                    lit: 0xb0f0d0ff,
                    hair: 0xc05830ff,
                    metal: 0xf0f8ffff,
                    frock: false,
                },
                Paint {
                    skin: 0xe8c4a8ff,
                    shade: 0xb48c80ff,
                    dress: 0x7850b8ff,
                    lit: 0xd0b0ffff,
                    hair: 0xe8ecf8ff,
                    metal: 0xf0f8ffff,
                    frock: false,
                },
                // (the fourth: a blue frock, and hair that has gone white)
                Paint {
                    skin: 0xe8b890ff,
                    shade: 0xb88464ff,
                    dress: 0x4870a8ff,
                    lit: 0xf0ece0ff,
                    hair: 0xf4f0e8ff,
                    metal: 0xf0ece0ff,
                    frock: true,
                },
            ];
            const SHORE: f32 = 0.36;
            let under = y < SHORE;
            let ripple = if under {
                0.012 * ((SHORE - y) * 70.0).sin()
            } else {
                0.0
            };
            let (u, v) = if under {
                (x + ripple, SHORE + (SHORE - y) * 1.25)
            } else {
                q
            };
            let sunk = |c: u32| if under { mix(c, 0x1c4078ff, 0.52) } else { c };
            const THREE: [(f32, f32, usize); 3] = [(0.17, 1.0, 0), (0.39, 1.0, 1), (0.62, -1.0, 2)];
            const FOUR: [(f32, f32, usize); 4] = [
                (0.12, 1.0, 0),
                (0.31, 1.0, 1),
                (0.49, 1.0, 3),
                (0.67, -1.0, 2),
            ];
            // (she stands upon a barrel; and it is going down)
            let sinks = |n: usize| if n == 3 { 0.075 } else { 0.0 };
            if k == 4 && !under && (y - SHORE - 0.02) < 0.045 && (x - 0.49).abs() < 0.05 {
                return if ((y - SHORE) * 60.0).sin() > 0.7 {
                    0xa8b0bcff
                } else {
                    0x7c4c28ff
                };
            }
            for &(ox, mirror, n) in if k == 4 { &FOUR[..] } else { &THREE[..] } {
                let w = Pose {
                    size: 0.72,
                    ..if n == 1 || n == 3 { RISE } else { LEAP }
                };
                let c = &C[n];
                let o = (ox, 0.665 + 0.02 * (n == 1) as i32 as f32 - sinks(n));
                let g = (ox + (u - ox) * mirror, v);
                if let Some(c) = painted(g, o, &w, c) {
                    return sunk(c);
                }
                let (dx, dy) = (g.0 - o.0, g.1 - o.1 - 0.02);
                let long = 0.15 + 0.02 * (dx * 90.0).sin();
                if dy < 0.0 && dy > -long && dx.abs() < 0.035 - dy * 0.75 {
                    return sunk(if (dx / (0.05 - dy) * 7.0).sin() > 0.1 {
                        c.dress
                    } else {
                        c.lit
                    });
                }
                if let Some(c) = legs(g, o, &w, c) {
                    return sunk(c);
                }
                let h = (o.0 + w.head.0 * 0.72, o.1 + 0.325 * 0.72);
                if (g.0 - h.0 + 0.008).hypot(g.1 - h.1 - 0.008) < 0.046
                    || along(
                        g,
                        &[
                            (h.0 - 0.02, h.1),
                            (h.0 - 0.08, h.1 - 0.08),
                            (h.0 - 0.07, h.1 - 0.19),
                        ],
                        0.022,
                    )
                {
                    return sunk(c.hair);
                }
            }
            if under {
                if (y * 60.0 + (x * 11.0).sin() * 1.4).sin() > 0.93 {
                    return 0xa8d0f0ff;
                }
                if (x - 0.6 + ripple * 3.0).abs() < 0.035 && (y * 48.0).sin() > 0.0 {
                    return 0xf0f0e0ff;
                }
                return mix(0x142c60ff, 0x2c5c98ff, y * 2.6);
            }
            if y < SHORE + 0.012 {
                return 0xb8dcf0ff;
            }
            // the far bank, and the lamps along it
            let trees = 0.6 + 0.06 * (x * 19.0).sin() + 0.04 * (x * 43.0).sin();
            if y < trees {
                let h = hash((x * 24.0).floor(), (y * 24.0).floor());
                return if h > 0.965 {
                    0xffe098ff
                } else if h > 0.5 {
                    0x1c4448ff
                } else {
                    0x18383eff
                };
            }
            if (x - 0.6).hypot(y - 1.0) < 0.05 {
                return 0xf8f4e0ff;
            }
            if stars(x, y, 16.0) {
                return 0xe0ecffff;
            }
            mix(0x4c78a8ff, 0x182858ff, (y - 0.55) * 1.9)
        }
        // only her face; and it is nine hundred years old
        _ => {
            let (hx, hy) = (0.42, 0.66);
            let (dx, dy) = (x - hx, y - hy);
            const SKIN: u32 = 0xf0ccb0ff;
            const DARK: u32 = 0xc89480ff;
            // the star on her brow, on its chain
            if dx.abs() * (dy - 0.155).abs() < 0.00007 && dx.abs().max((dy - 0.155).abs()) < 0.045 {
                return 0xffffffff;
            }
            let brow = 0.158 - dx * dx * 1.5;
            if (dy - brow).abs() < 0.006 && dx.abs() < 0.17 {
                return 0xd8e4f8ff;
            }
            // eyes, looking at something over thy shoulder
            for s in [-1.0f32, 1.0] {
                let (ex, ey) = (
                    dx - 0.068 * s - 0.012,
                    dy - 0.035 - 0.012 * s * dx.signum() * 0.0,
                );
                let lid = 0.021 * (1.0 - (ex / 0.042).powi(2)).max(0.0);
                if ex.abs() < 0.046 && (ey - lid).abs() < 0.006 {
                    return 0x282038ff;
                }
                if ex.abs() < 0.042 && ey.abs() < lid {
                    let r = (ex - 0.008).hypot(ey - 0.002);
                    return if r < 0.007 {
                        0x101828ff
                    } else if r < 0.017 {
                        0x4890c0ff
                    } else {
                        0xf8f4f0ff
                    };
                }
                if ex.abs() < 0.052 && (ey - 0.048 + ex * ex * 6.0).abs() < 0.006 {
                    return 0x9c98a8ff;
                }
                if (ex - 0.02 * s).hypot(ey + 0.065) < 0.028 {
                    return 0xf0b8a4ff;
                }
            }
            if by(q, (hx + 0.018, hy + 0.02), (hx + 0.03, hy - 0.05), 0.005)
                || by(q, (hx + 0.005, hy - 0.058), (hx + 0.03, hy - 0.056), 0.005)
            {
                return DARK;
            }
            if (dx - 0.014).abs() < 0.04
                && (dy + 0.103 - (dx - 0.014).powi(2) * 6.0).abs()
                    < 0.0105 * (1.0 - ((dx - 0.014) / 0.044).powi(2))
            {
                return if dy > -0.1 { 0xb04858ff } else { 0xd87078ff };
            }
            let jaw = if dy < 0.0 {
                0.145 - dy * dy * 3.6
            } else {
                0.145
            };
            let face = dx.abs() < jaw && dy > -0.19 && (dx / 0.15).hypot(dy.max(0.0) / 0.19) < 1.0;
            // her hair falls before one ear, and not the other
            let lock = 0.013 * (y * 17.0).sin();
            if dy < 0.13 && (dx + 0.152 + lock).abs() < 0.03 + 0.04 * (0.1 - dy).clamp(0.0, 1.0) {
                return if ((dx + lock) * 210.0).sin() > 0.2 {
                    0xf0f4ffff
                } else {
                    0xa8b4d0ff
                };
            }
            if by(
                q,
                (hx + 0.14, hy + 0.01),
                (hx + 0.27, hy + 0.13),
                0.034 * (1.0 - (dx - 0.14).max(0.0) * 5.5),
            ) {
                return if dy < dx * 0.8 - 0.11 { DARK } else { SKIN };
            }
            if by(q, (hx + 0.15, hy - 0.035), (hx + 0.15, hy - 0.1), 0.008) {
                return 0xe0ecffff;
            }
            if face {
                return if dx < -0.085 + 0.1 * dy { DARK } else { SKIN };
            }
            if dx.abs() < 0.055 && (-0.3..0.0).contains(&dy) {
                return if dy > -0.22 { DARK } else { SKIN };
            }
            // leaves for a collar
            let r = dx.hypot(dy + 0.47);
            if r < 0.27 {
                let f = (dx.atan2(dy + 0.47) * 3.4 + 20.0).fract() - 0.5;
                if r > 0.2 - f.abs() * 0.12 {
                    return if f.abs() < 0.05 {
                        0xfff0b0ff
                    } else if f > 0.0 {
                        0xc89030ff
                    } else {
                        0xe8b848ff
                    };
                }
                return 0x2c5868ff;
            }
            let back = (dx / 0.21).hypot((dy - 0.05) / 0.2) < 1.0
                || dy < 0.06 && dx.abs() < 0.2 + 0.05 * (y * 11.0).sin() - dy * 0.1;
            if back {
                return if (dx * 160.0 + (y * 13.0).sin() * 2.0).sin() > 0.1 {
                    0xd0d8ecff
                } else {
                    0x98a4c4ff
                };
            }
            // gold leaf, laid on in squares, and boughs scratched in it
            let (i, j) = ((x * 11.0).floor(), (y * 11.0).floor());
            if (x * 11.0).fract() < 0.05 || (y * 11.0).fract() < 0.05 {
                return 0x8c6c28ff;
            }
            let a = ((x - 0.42) * 14.0).sin() * (y * 12.0 + (x * 6.0).cos() * 2.0).cos();
            if a.abs() < 0.07 {
                return 0xa07c30ff;
            }
            mix(0xc89c40ff, 0xe8c468ff, hash(i, j))
        }
    }
}
