//! The Sundered Sea (`world/isles.rs`): two thrones and what stands about
//! them, what pirates have by them, a ship in lengths of a tile (her bow to
//! +x), and a heron. In tiles, facing +x.
use super::china::{arc, ball, bx, chain, pr, B, P};
use super::*;
use crate::world::isles as w;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const S: Mat = Mat::Stone;
const I: Mat = Mat::Metal;
const C: Mat = Mat::Cloth;
const GOLD: [u32; 2] = [0xe8b848ff, 0xc08830ff];
const TAR: [u32; 3] = [0x4c3424ff, 0x3c281cff, 0x5c4030ff];
const PLANK: [u32; 3] = [0x8c6440ff, 0x7c5636ff, 0x9c744cff];
const WHITE: [u32; 2] = [0xf0ece4ff, 0xdcd4ccff];
const PINK: [u32; 3] = [0xf0a0b0ff, 0xe07c98ff, 0xf8c8ccff];

fn h(a: usize, b: usize) -> f32 {
    ((a as f32 * 12.9898 + b as f32 * 78.233).sin() * 43758.547)
        .fract()
        .abs()
}
/// A lotus, open: petals in two rings, and gold in the middle.
fn lotus(p: &mut P, [x, y, z]: V3, r: f32) {
    for ring in 0..2 {
        let n = 8;
        for k in 0..n {
            let a = (k as f32 + ring as f32 * 0.5) / n as f32 * TAU;
            let (o, up) = [(r, 0.35 * r), (r * 0.62, 0.7 * r)][ring];
            let at = |t: f32, u: f32| [x + a.cos() * t, y + a.sin() * t, z + u];
            chain(
                p,
                &[at(r * 0.15, 0.0), at(o * 0.7, up * 0.35), at(o, up)],
                r * 0.17,
                r * 0.04,
                PINK[(k + ring) % 3],
                Mat::Leaf,
            );
        }
    }
    ball(p, [x, y, z + r * 0.25], r * 0.2, GOLD[0], Mat::Leaf);
}
/// A flag on its pole, out on the wind along +y; what is on it by `mark`.
fn flag(p: &mut P, cloth: u32, edge: u32, mark: impl Fn(&mut P, &dyn Fn(f32, f32) -> V3)) {
    pr(
        p,
        [0.0, -0.3, 0.0],
        [0.0, -0.3, 2.3],
        0.04,
        0.035,
        PLANK[1],
        W,
    );
    ball(p, [0.0, -0.3, 2.35], 0.07, GOLD[0], I);
    let at = |u: f32, v: f32| {
        [
            0.06 * (u * 6.0).sin(),
            -0.28 + u * 0.95,
            2.2 - v * 0.82 - 0.05 * u,
        ]
    };
    for j in 0..=9 {
        for k in 0..=7 {
            let (u, v) = (j as f32 / 9.0, k as f32 / 7.0);
            let c = if k == 0 || k == 7 || j == 9 {
                edge
            } else {
                cloth
            };
            let q = at(u, v);
            pr(p, q, add(q, [0.0, 0.05, 0.0]), 0.068, 0.068, c, C);
        }
    }
    mark(p, &|u, v| add(at(u, v), [0.08, 0.0, 0.0]));
}
/// One length of a hull, from -0.5 to 0.5: how wide and how deep by `at`.
fn hull(p: &mut P, at: impl Fn(f32) -> (f32, f32)) {
    for j in 0..6 {
        let x = -0.5 + j as f32 * 0.2;
        let (wide, high) = at(x);
        for s in [-1.0f32, 1.0] {
            for k in 0..4 {
                let t = k as f32 / 3.0;
                let y = s * wide * (0.62 + 0.38 * (t * PI * 0.5).sin());
                let c = if k == 2 { GOLD[1] } else { TAR[(k + j) % 3] };
                pr(
                    p,
                    [x, y, 0.04 + t * high],
                    [x + 0.2, y, 0.04 + t * high],
                    0.1,
                    0.1,
                    c,
                    W,
                );
            }
        }
        if wide > 0.2 {
            pr(
                p,
                [x, -wide + 0.08, high * 0.7],
                [x, wide - 0.08, high * 0.7],
                0.07,
                0.07,
                PLANK[j % 3],
                W,
            );
        }
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    let Some(k) = kind.checked_sub(P_ISLE).filter(|&k| k < N_ISLE) else {
        return false;
    };
    match k {
        w::I_THRONE => {
            // three steps of marble, and a lotus one could sit in
            for j in 0..3 {
                let r = 0.62 - j as f32 * 0.12;
                bx(
                    b,
                    [0.0, 0.0, 0.05 + j as f32 * 0.1],
                    [r, r + 0.06, 0.05],
                    0.0,
                    WHITE[j % 2],
                    S,
                );
            }
            for n in 0..9 {
                let a = PI * (0.5 + n as f32 / 8.0);
                let at = |r: f32, z: f32| [0.02 + a.cos() * r, a.sin() * r * 1.05, z];
                let c = PINK[n % 3];
                chain(
                    p,
                    &[at(0.3, 0.3), at(0.42, 0.72), at(0.4, 1.12), at(0.3, 1.42)],
                    0.15,
                    0.03,
                    c,
                    Mat::Leaf,
                );
                pr(p, at(0.36, 0.5), at(0.33, 1.3), 0.025, 0.015, GOLD[0], I);
            }
            pr(
                p,
                [0.0, -0.22, 0.4],
                [0.0, 0.22, 0.4],
                0.24,
                0.24,
                0xc03c58ff,
                C,
            );
            for y in [-0.42f32, 0.42] {
                chain(
                    p,
                    &arc(6, |t| [0.36 - 0.5 * t, y, 0.42 + 0.22 * (t * PI).sin()]),
                    0.06,
                    0.05,
                    GOLD[0],
                    I,
                );
                ball(p, [0.38, y, 0.46], 0.09, 0x2ca878ff, Mat::Glow);
            }
            lotus(p, [-0.28, 0.0, 1.5], 0.26);
        }
        w::I_DESK => {
            bx(b, [0.0, 0.0, 0.68], [0.4, 0.86, 0.05], 0.0, 0x3c3438ff, W);
            for y in [-0.6f32, 0.6] {
                bx(b, [0.0, y, 0.32], [0.34, 0.2, 0.32], 0.0, 0x2c262cff, W);
                for z in [0.18f32, 0.44] {
                    ball(p, [0.36, y, z], 0.035, 0xa8b0b4ff, I);
                }
            }
            // the book that all of it is in
            for s in [-1.0f32, 1.0] {
                bx(
                    b,
                    [0.02, s * 0.15, 0.77],
                    [0.2, 0.15, 0.025],
                    0.0,
                    0xe8e4d4ff,
                    M,
                );
                for j in 0..5 {
                    pr(
                        p,
                        [-0.12 + j as f32 * 0.07, s * 0.06, 0.8],
                        [-0.12 + j as f32 * 0.07, s * 0.24, 0.8],
                        0.01,
                        0.01,
                        0x34343cff,
                        M,
                    );
                }
            }
            // scales, and one side of them always a little down
            pr(
                p,
                [0.0, -0.58, 0.72],
                [0.0, -0.58, 1.3],
                0.03,
                0.025,
                0x9ca4acff,
                I,
            );
            pr(
                p,
                [0.0, -0.8, 1.22],
                [0.0, -0.36, 1.32],
                0.022,
                0.022,
                0x9ca4acff,
                I,
            );
            for (y, z) in [(-0.8f32, 0.92f32), (-0.36, 1.04)] {
                pr(
                    p,
                    [0.0, y, z + 0.28],
                    [0.0, y, z],
                    0.008,
                    0.008,
                    0x7c848cff,
                    I,
                );
                pr(
                    p,
                    [0.0, y, z],
                    [0.0, y, z + 0.02],
                    0.13,
                    0.14,
                    0xb8c0c4ff,
                    I,
                );
            }
            for j in 0..4 {
                ball(
                    p,
                    [0.03 * (j % 2) as f32, -0.82 + 0.03 * j as f32, 0.98],
                    0.045,
                    GOLD[j % 2],
                    I,
                );
            }
            // beads to count on; coins, in heaps, all of ten
            for j in 0..4 {
                pr(
                    p,
                    [-0.16 + j as f32 * 0.1, 0.42, 0.78],
                    [-0.16 + j as f32 * 0.1, 0.74, 0.78],
                    0.01,
                    0.01,
                    0x8c949cff,
                    I,
                );
                for q in 0..4 {
                    ball(
                        p,
                        [-0.16 + j as f32 * 0.1, 0.46 + q as f32 * 0.07, 0.79],
                        0.035,
                        [0x7c1c24ff, 0xd8d0c0ff][(j + q) % 2],
                        M,
                    );
                }
            }
            for j in 0..3 {
                for q in 0..5 {
                    let at = [0.26, -0.16 + j as f32 * 0.14, 0.75 + q as f32 * 0.025];
                    pr(
                        p,
                        at,
                        add(at, [0.0, 0.0, 0.01]),
                        0.045,
                        0.045,
                        [0xb8c0c4ff, 0x8c949cff][q % 2],
                        I,
                    );
                }
            }
            ball(p, [-0.24, 0.36, 0.95], 0.05, 0xffd890ff, Mat::Glow);
            pr(
                p,
                [-0.24, 0.36, 0.74],
                [-0.24, 0.36, 0.9],
                0.04,
                0.035,
                0xe8e0ccff,
                M,
            );
        }
        w::I_FLAG => flag(p, 0x1c1a20ff, 0x7c1c20ff, |p, at| {
            // an hourglass, run out
            let v = |a: (f32, f32), b: (f32, f32)| (at(a.0, a.1), at(b.0, b.1));
            for (a, b) in [
                ((0.32, 0.22), (0.68, 0.22)),
                ((0.32, 0.78), (0.68, 0.78)),
                ((0.36, 0.24), (0.64, 0.76)),
                ((0.64, 0.24), (0.36, 0.76)),
            ] {
                let q = v(a, b);
                pr(p, q.0, q.1, 0.035, 0.035, 0xe8e0d0ff, M);
            }
            pr(p, at(0.42, 0.7), at(0.58, 0.7), 0.05, 0.05, 0xc83828ff, M);
        }),
        w::I_LOTUSFLAG => flag(p, 0xf4ecdcff, GOLD[0], |p, at| {
            for n in 0..7 {
                let a = PI * (1.0 + n as f32 / 6.0);
                pr(
                    p,
                    at(0.5, 0.62),
                    at(0.5 + a.cos() * 0.26, 0.62 + a.sin() * 0.4),
                    0.06,
                    0.02,
                    PINK[n % 3],
                    M,
                );
            }
            pr(p, at(0.3, 0.7), at(0.7, 0.7), 0.03, 0.03, 0x3c9c68ff, M);
        }),
        w::I_TALLYFLAG => flag(p, 0x6c7078ff, 0x34383eff, |p, at| {
            // four, and one across
            for n in 0..4 {
                let u = 0.3 + n as f32 * 0.13;
                pr(p, at(u, 0.24), at(u, 0.76), 0.03, 0.03, 0x14141aff, M);
            }
            pr(p, at(0.2, 0.7), at(0.8, 0.3), 0.032, 0.032, 0x8c1c28ff, M);
        }),
        w::I_LOOT => {
            bx(b, [-0.1, -0.2, 0.22], [0.3, 0.24, 0.22], 0.2, PLANK[0], W);
            bx(b, [-0.12, 0.32, 0.16], [0.24, 0.2, 0.16], -0.3, PLANK[1], W);
            for z in [0.08f32, 0.36] {
                bx(b, [-0.1, -0.2, z], [0.315, 0.255, 0.03], 0.2, 0x5c4028ff, W);
            }
            // a bolt of silk, a jar, a gold cup, and coins that got out
            pr(
                p,
                [-0.3, -0.32, 0.5],
                [0.16, -0.12, 0.5],
                0.09,
                0.09,
                0x3c8c9cff,
                C,
            );
            pr(
                p,
                [-0.26, -0.12, 0.5],
                [0.12, -0.02, 0.5],
                0.08,
                0.08,
                0xc84c68ff,
                C,
            );
            ball(p, [-0.1, 0.32, 0.46], 0.15, 0xe8ecf0ff, Mat::Metal);
            pr(
                p,
                [-0.1, 0.32, 0.58],
                [-0.1, 0.32, 0.66],
                0.06,
                0.07,
                0x3c5c9cff,
                M,
            );
            pr(
                p,
                [0.32, 0.1, 0.0],
                [0.32, 0.1, 0.16],
                0.03,
                0.03,
                GOLD[0],
                I,
            );
            pr(
                p,
                [0.32, 0.1, 0.16],
                [0.32, 0.1, 0.28],
                0.06,
                0.11,
                GOLD[0],
                I,
            );
            for j in 0..16 {
                let a = h(j, 1) * TAU;
                let r = 0.12 + 0.26 * h(j, 2);
                ball(
                    p,
                    [0.3 + a.cos() * r * 0.7, a.sin() * r, 0.03],
                    0.04,
                    GOLD[j % 2],
                    I,
                );
            }
        }
        w::I_CANNON => {
            for y in [-0.17f32, 0.17] {
                bx(b, [-0.08, y, 0.24], [0.36, 0.045, 0.1], 0.0, TAR[2], W);
                for x in [-0.32f32, 0.16] {
                    pr(
                        p,
                        [x, y * 1.35, 0.12],
                        [x, y * 1.55, 0.12],
                        0.12,
                        0.12,
                        TAR[0],
                        W,
                    );
                }
            }
            chain(
                p,
                &[
                    [-0.48, 0.0, 0.4],
                    [-0.2, 0.0, 0.42],
                    [0.2, 0.0, 0.45],
                    [0.66, 0.0, 0.48],
                ],
                0.17,
                0.11,
                0x3c4048ff,
                I,
            );
            pr(
                p,
                [0.6, 0.0, 0.475],
                [0.68, 0.0, 0.48],
                0.14,
                0.14,
                0x4c5058ff,
                I,
            );
            ball(p, [0.71, 0.0, 0.48], 0.07, 0x08080aff, M);
            ball(p, [-0.56, 0.0, 0.4], 0.08, 0x4c5058ff, I);
            for j in 0..4 {
                ball(
                    p,
                    [
                        -0.3 + (j % 3) as f32 * 0.15,
                        0.48,
                        0.07 + (j / 3) as f32 * 0.12,
                    ],
                    0.075,
                    0x2c3038ff,
                    I,
                );
            }
        }
        w::I_CLOCK => {
            // a basin of copper on three feet; a cup with a hole in it, that
            // floats, and fills, and goes down; and a bell to say so
            const COPPER: [u32; 2] = [0xc87840ff, 0xa85c30ff];
            for j in 0..3 {
                let a = j as f32 / 3.0 * TAU + 0.5;
                let at = |r: f32, z: f32| [a.cos() * r, a.sin() * r, z];
                chain(
                    p,
                    &[at(0.4, 0.0), at(0.32, 0.2), at(0.38, 0.42)],
                    0.06,
                    0.05,
                    COPPER[1],
                    I,
                );
            }
            for r in 0..4 {
                let (w, z) = ([0.26f32, 0.38, 0.45, 0.48][r], 0.36 + r as f32 * 0.09);
                for k in 0..18 {
                    let a = k as f32 / 18.0 * TAU;
                    ball(
                        p,
                        [a.cos() * w, a.sin() * w, z],
                        0.07,
                        COPPER[(k + r) % 2],
                        I,
                    );
                }
            }
            pr(
                p,
                [0.0, 0.0, 0.52],
                [0.0, 0.0, 0.56],
                0.43,
                0.43,
                0x3c8c9cff,
                Mat::Metal,
            );
            for k in 0..10 {
                let a = k as f32 / 10.0 * TAU;
                ball(
                    p,
                    [0.08 + a.cos() * 0.13, -0.06 + a.sin() * 0.13, 0.62],
                    0.045,
                    GOLD[k % 2],
                    I,
                );
            }
            pr(
                p,
                [0.08, -0.06, 0.57],
                [0.08, -0.06, 0.6],
                0.11,
                0.12,
                0x5c3418ff,
                M,
            );
            lotus(p, [-0.2, 0.2, 0.57], 0.12);
            chain(
                p,
                &[
                    [-0.46, 0.0, 0.0],
                    [-0.5, 0.0, 0.9],
                    [-0.42, 0.0, 1.5],
                    [-0.12, 0.0, 1.58],
                ],
                0.045,
                0.035,
                PLANK[1],
                W,
            );
            pr(
                p,
                [-0.12, 0.0, 1.56],
                [-0.12, 0.0, 1.42],
                0.012,
                0.012,
                GOLD[1],
                I,
            );
            pr(
                p,
                [-0.12, 0.0, 1.42],
                [-0.12, 0.0, 1.22],
                0.05,
                0.13,
                GOLD[0],
                I,
            );
            ball(p, [-0.12, 0.0, 1.18], 0.035, GOLD[1], I);
        }
        w::I_LOTUS => {
            for j in 0..7 {
                let a = j as f32 / 7.0 * TAU + 0.4;
                let r = 0.3 + 0.12 * h(j, 1);
                pr(
                    p,
                    [a.cos() * r, a.sin() * r, 0.02],
                    [a.cos() * r, a.sin() * r, 0.04],
                    0.17,
                    0.16,
                    [0x3c8c58ff, 0x4ca068ff][j % 2],
                    Mat::Leaf,
                );
            }
            lotus(p, [0.05, -0.05, 0.1], 0.3);
            lotus(p, [-0.34, 0.3, 0.06], 0.17);
        }
        w::I_LEDGERS => {
            bx(b, [-0.2, 0.0, 0.9], [0.04, 0.48, 0.9], 0.0, 0x2c262cff, W);
            for y in [-0.47f32, 0.47] {
                bx(b, [0.0, y, 0.9], [0.22, 0.03, 0.9], 0.0, 0x34303aff, W);
            }
            for r in 0..5 {
                let z = 0.05 + r as f32 * 0.42;
                bx(b, [0.0, 0.0, z], [0.22, 0.48, 0.025], 0.0, 0x34303aff, W);
                if r == 4 {
                    break;
                }
                for j in 0..8 {
                    let tall = 0.13 + 0.04 * h(j, r);
                    let c = [0x5c3438ff, 0x3c4854ff, 0x5c5838ff, 0x40404cff, 0x6c4c34ff]
                        [(h(j, r + 9) * 4.99) as usize];
                    bx(
                        b,
                        [0.02, -0.4 + j as f32 * 0.112, z + 0.03 + tall],
                        [0.16, 0.046, tall],
                        0.0,
                        c,
                        M,
                    );
                    ball(
                        p,
                        [0.18, -0.4 + j as f32 * 0.112, z + 0.2],
                        0.022,
                        0xc8c4a8ff,
                        M,
                    );
                }
            }
        }
        w::I_HAMMOCK => {
            for y in [-0.62f32, 0.62] {
                pr(
                    p,
                    [0.0, y, 0.0],
                    [0.0, y * 1.05, 1.1],
                    0.05,
                    0.045,
                    TAR[2],
                    W,
                );
            }
            for j in 0..7 {
                let x = -0.21 + j as f32 * 0.07;
                let v = arc(9, |t| {
                    let y = -0.6 + 1.2 * t;
                    [
                        x * (t * PI).sin().max(0.15),
                        y,
                        1.0 - 0.52 * (t * PI).sin() + 0.5 * x * x,
                    ]
                });
                chain(
                    p,
                    &v,
                    0.05,
                    0.05,
                    [0xd8ccb0ff, 0xb84c3cff, 0xd8ccb0ff][j % 3],
                    C,
                );
            }
            ball(p, [0.0, -0.32, 0.72], 0.11, 0x4c7c8cff, C);
        }
        w::I_FIGURE => {
            // a lady of wood, from the front of a ship; she was at sea longer
            // than any of them
            pr(
                p,
                [-0.2, 0.0, 0.05],
                [0.02, 0.0, 0.5],
                0.17,
                0.2,
                0x3c7c8cff,
                W,
            );
            for j in 0..6 {
                let t = j as f32 / 5.0;
                pr(
                    p,
                    [-0.24 + 0.3 * t, -0.16, 0.06 + 0.4 * t],
                    [-0.24 + 0.3 * t, 0.16, 0.06 + 0.4 * t],
                    0.06,
                    0.06,
                    [0x2c6474ff, 0x54a0acff][j % 2],
                    W,
                );
            }
            pr(
                p,
                [0.02, 0.0, 0.5],
                [0.12, 0.0, 0.92],
                0.19,
                0.17,
                0xc8b088ff,
                W,
            );
            pr(
                p,
                [0.02, 0.0, 0.52],
                [0.1, 0.0, 0.8],
                0.2,
                0.19,
                0x3c7c8cff,
                W,
            );
            ball(p, [0.2, 0.0, 1.22], 0.14, 0xd8bc94ff, W);
            ball(p, [0.12, 0.0, 1.27], 0.15, 0xa84c28ff, W);
            for y in [-0.12f32, 0.12] {
                chain(
                    p,
                    &[[0.08, y, 1.22], [-0.02, y * 1.5, 1.0], [0.0, y * 1.7, 0.78]],
                    0.07,
                    0.03,
                    0xa84c28ff,
                    W,
                );
                chain(
                    p,
                    &[
                        [0.1, y * 1.5, 0.9],
                        [0.24, y * 1.9, 0.7],
                        [0.3, y * 0.6, 0.62],
                    ],
                    0.055,
                    0.045,
                    0xc8b088ff,
                    W,
                );
            }
            ball(p, [0.34, 0.0, 0.64], 0.09, GOLD[0], I);
            for y in [-0.05f32, 0.05] {
                ball(p, [0.325, y, 1.24], 0.02, 0x2c2420ff, M);
            }
        }
        w::I_STERN => {
            hull(p, |x| (0.5 + 0.06 * x, 0.92 - 0.2 * x));
            bx(b, [-0.5, 0.0, 0.62], [0.05, 0.42, 0.42], 0.0, TAR[0], W);
            for y in [-0.24f32, 0.0, 0.24] {
                bx(
                    b,
                    [-0.56, y, 0.72],
                    [0.02, 0.08, 0.1],
                    0.0,
                    0xffd070ff,
                    Mat::Glow,
                );
            }
            pr(
                p,
                [-0.5, -0.46, 1.08],
                [-0.5, 0.46, 1.08],
                0.05,
                0.05,
                GOLD[0],
                I,
            );
            pr(
                p,
                [-0.54, 0.0, 1.05],
                [-0.62, 0.0, 1.4],
                0.03,
                0.03,
                TAR[2],
                W,
            );
            ball(p, [-0.62, 0.0, 1.46], 0.09, 0xffc860ff, Mat::Glow);
        }
        w::I_WAIST => {
            hull(p, |_| (0.53, 0.7));
            for s in [-1.0f32, 1.0] {
                bx(
                    b,
                    [0.0, s * 0.55, 0.42],
                    [0.11, 0.03, 0.09],
                    0.0,
                    0x7c1c20ff,
                    W,
                );
                pr(
                    p,
                    [0.0, s * 0.5, 0.42],
                    [0.0, s * 0.74, 0.44],
                    0.05,
                    0.045,
                    0x34383eff,
                    I,
                );
                pr(
                    p,
                    [-0.5, s * 0.5, 0.86],
                    [0.5, s * 0.5, 0.86],
                    0.035,
                    0.035,
                    PLANK[2],
                    W,
                );
            }
            bx(b, [0.05, 0.05, 0.6], [0.16, 0.18, 0.1], 0.3, PLANK[0], W);
        }
        w::I_BOW => {
            hull(p, |x| {
                (
                    0.5 * (1.0 - ((x + 0.5) * 0.98).powi(2)).max(0.02).sqrt(),
                    0.76 + 0.3 * (x + 0.5),
                )
            });
            chain(
                p,
                &[[0.2, 0.0, 0.9], [0.62, 0.0, 1.12], [1.1, 0.0, 1.38]],
                0.06,
                0.03,
                PLANK[0],
                W,
            );
            ball(p, [0.56, 0.0, 0.86], 0.09, GOLD[0], I);
            chain(
                p,
                &[[0.5, 0.0, 0.84], [0.6, 0.0, 0.62], [0.56, 0.0, 0.4]],
                0.06,
                0.03,
                0xc8b088ff,
                W,
            );
        }
        w::I_MAST | w::I_MASTW => {
            hull(p, |_| (0.53, 0.7));
            pr(
                p,
                [0.0, 0.0, 0.4],
                [0.0, 0.0, 3.5],
                0.08,
                0.045,
                PLANK[1],
                W,
            );
            let white = k == w::I_MASTW;
            let c = if white {
                WHITE
            } else {
                [0x2c2a34ff, 0x3a3844ff]
            };
            for (lo, hi, wide) in [(1.05f32, 2.05f32, 0.95f32), (2.2, 3.0, 0.68)] {
                for z in [lo, hi] {
                    pr(
                        p,
                        [0.06, -wide, z],
                        [0.06, wide, z],
                        0.035,
                        0.035,
                        PLANK[2],
                        W,
                    );
                }
                for j in 0..11 {
                    let y = -wide * 0.94 + wide * 1.88 * j as f32 / 10.0;
                    let v = arc(6, |t| [0.1 + 0.3 * (t * PI).sin(), y, lo + (hi - lo) * t]);
                    chain(p, &v, 0.1, 0.1, c[j % 2], C);
                }
            }
            if white {
                lotus(p, [0.5, 0.0, 1.5], 0.28);
            } else {
                for (a, b) in [
                    ((-0.22f32, 1.76f32), (0.22f32, 1.76f32)),
                    ((-0.22, 1.3), (0.22, 1.3)),
                    ((-0.18, 1.74), (0.18, 1.32)),
                    ((0.18, 1.74), (-0.18, 1.32)),
                ] {
                    pr(
                        p,
                        [0.5, a.0, a.1],
                        [0.5, b.0, b.1],
                        0.035,
                        0.035,
                        0xe8e0d0ff,
                        M,
                    );
                }
            }
            for s in [-1.0f32, 1.0] {
                pr(
                    p,
                    [-0.2, s * 0.5, 0.86],
                    [0.0, 0.0, 3.1],
                    0.012,
                    0.012,
                    0x2c241cff,
                    M,
                );
            }
            let f = if white { 0xe8b848ff } else { 0xb8282cff };
            for j in 0..7 {
                let t = j as f32 / 6.0;
                pr(
                    p,
                    [0.0, 0.04 + 0.5 * t, 3.44 + 0.04 * (t * 8.0).sin()],
                    [0.0, 0.1 + 0.5 * t, 3.44],
                    0.08 * (1.0 - t) + 0.01,
                    0.07 * (1.0 - t) + 0.01,
                    f,
                    C,
                );
            }
        }
        // Mister Pennyfeather, waiting
        _ => {
            for y in [-0.05f32, 0.06] {
                chain(
                    p,
                    &[[0.0, y, 0.0], [-0.03, y, 0.26], [0.0, y, 0.5]],
                    0.018,
                    0.022,
                    0x8c7c4cff,
                    M,
                );
                pr(
                    p,
                    [0.0, y, 0.01],
                    [0.1, y, 0.01],
                    0.014,
                    0.01,
                    0x8c7c4cff,
                    M,
                );
            }
            chain(
                p,
                &[[-0.26, 0.0, 0.52], [-0.05, 0.0, 0.62], [0.12, 0.0, 0.7]],
                0.1,
                0.13,
                0x8c98a8ff,
                Mat::Leaf,
            );
            for y in [-0.1f32, 0.1] {
                chain(
                    p,
                    &[[0.08, y, 0.7], [-0.14, y, 0.62], [-0.38, y * 0.6, 0.48]],
                    0.08,
                    0.03,
                    0x5c6878ff,
                    Mat::Leaf,
                );
            }
            chain(
                p,
                &[
                    [0.12, 0.0, 0.74],
                    [0.24, 0.0, 0.88],
                    [0.14, 0.0, 1.04],
                    [0.2, 0.0, 1.2],
                ],
                0.075,
                0.05,
                0xd8dce4ff,
                Mat::Leaf,
            );
            ball(p, [0.22, 0.0, 1.24], 0.07, 0xf0f4f8ff, Mat::Leaf);
            pr(
                p,
                [0.28, 0.0, 1.23],
                [0.54, 0.0, 1.16],
                0.032,
                0.008,
                0xe0a83cff,
                M,
            );
            chain(
                p,
                &[[0.24, 0.0, 1.3], [0.1, 0.0, 1.3], [-0.06, 0.0, 1.22]],
                0.028,
                0.008,
                0x1c2434ff,
                M,
            );
            for y in [-0.05f32, 0.05] {
                ball(p, [0.27, y, 1.26], 0.018, 0x101010ff, M);
            }
        }
    }
    true
}
