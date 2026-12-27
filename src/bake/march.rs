//! The Bonemarch (`world/march.rs`): what the giants left lying about, what
//! the hill clans set up between it, a city's fighting ring, ruins with steps
//! too high to climb, and men of clay. In tiles, facing +x.
use super::china::{arc, ball, bx, pr, B, P};
use super::wilds::{ears, four, Four, HEAD_DOWN, LYING};
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const S: Mat = Mat::Stone;
const I: Mat = Mat::Metal;
const BONE: [u32; 3] = [0xe0d4b4ff, 0xccbe9cff, 0xb4a482ff];
const POLE: [u32; 3] = [0x6c4a2cff, 0x5a3c24ff, 0x7c5834ff];
const FUR: [u32; 3] = [0x6c5038ff, 0x54402eff, 0x846448ff];
const ROCK: [u32; 4] = [0x606870ff, 0x707880ff, 0x545c64ff, 0x7c8488ff];
const CLAY: [u32; 3] = [0xb4683cff, 0x9c5630ff, 0xc87c4cff];
const RAG: u32 = 0x9c2c20ff;
const OCHRE: u32 = 0xd09038ff;
const DARK: u32 = 0x1c1614ff;

fn h(a: usize, b: usize) -> f32 {
    ((a as f32 * 12.9898 + b as f32 * 78.233).sin() * 43758.547)
        .fract()
        .abs()
}
/// A line of points, thick at the one end and thin at the other.
fn run(p: &mut P, v: &[V3], r0: f32, r1: f32, c: &[u32], m: Mat) {
    let n = v.len() - 1;
    for (k, w) in v.windows(2).enumerate() {
        let r = |k: usize| r0 + (r1 - r0) * k as f32 / n as f32;
        pr(p, w[0], w[1], r(k), r(k + 1), c[k % c.len()], m);
    }
}
/// A skull, of something with a long face and horns, looking along +x.
fn skull(p: &mut P, [x, y, z]: V3, s: f32) {
    let at = |a: f32, b: f32, c: f32| [x + a * s, y + b * s, z + c * s];
    ball(p, at(-0.1, 0.0, 0.3), 0.32 * s, BONE[0], Mat::Bone);
    pr(
        p,
        at(0.0, 0.0, 0.26),
        at(0.55, 0.0, 0.14),
        0.25 * s,
        0.14 * s,
        BONE[0],
        Mat::Bone,
    );
    pr(
        p,
        at(-0.05, 0.0, 0.05),
        at(0.5, 0.0, 0.03),
        0.14 * s,
        0.1 * s,
        BONE[1],
        Mat::Bone,
    );
    for d in [-1.0f32, 1.0] {
        ball(p, at(0.13, d * 0.2, 0.34), 0.09 * s, DARK, M);
        ball(p, at(0.62, d * 0.07, 0.17), 0.045 * s, DARK, M);
        let v = arc(5, |t| {
            at(
                -0.18 - 0.15 * t,
                d * (0.26 + 0.5 * (t * PI * 0.55).sin()),
                0.42 + 0.55 * t * t,
            )
        });
        run(p, &v, 0.1 * s, 0.02 * s, &[BONE[2], BONE[1]], Mat::Bone);
    }
    for k in 0..5 {
        let u = 0.2 + k as f32 * 0.08;
        for d in [-1.0f32, 1.0] {
            pr(
                p,
                at(u, d * 0.13, 0.13),
                at(u, d * 0.13, 0.05),
                0.03 * s,
                0.015 * s,
                BONE[0],
                Mat::Bone,
            );
        }
    }
}
/// A man of clay, as tall as a tall one, who has not been told to do anything.
fn clay_man(p: &mut P, b: &mut B, [x, y]: [f32; 2], c: &[u32; 3]) {
    let at = |a: f32, b: f32, c: f32| [x + a, y + b, c];
    bx(b, at(0.0, 0.0, 0.04), [0.24, 0.26, 0.04], 0.0, c[1], S);
    for d in [-1.0f32, 1.0] {
        pr(
            p,
            at(0.0, d * 0.11, 0.08),
            at(0.0, d * 0.09, 0.72),
            0.1,
            0.12,
            c[1],
            M,
        );
        pr(
            p,
            at(0.0, d * 0.25, 1.22),
            at(0.1, d * 0.3, 0.82),
            0.085,
            0.07,
            c[0],
            M,
        );
        ball(p, at(0.13, d * 0.3, 0.78), 0.075, c[2], M);
    }
    // a coat of little plates
    pr(
        p,
        at(0.0, 0.0, 0.6),
        at(0.0, 0.0, 1.26),
        0.26,
        0.23,
        c[0],
        M,
    );
    for r in 0..4 {
        for k in 0..5 {
            let a = (k as f32 - 2.0) * 0.42;
            let z = 0.66 + r as f32 * 0.15;
            bx(
                b,
                at(a.cos() * 0.25, a.sin() * 0.25, z),
                [0.015, 0.045, 0.06],
                a,
                c[(r + k) % 3],
                M,
            );
        }
    }
    ball(p, at(0.01, 0.0, 1.47), 0.15, c[2], M);
    ball(p, at(-0.05, 0.0, 1.61), 0.075, c[1], M);
    for d in [-1.0f32, 1.0] {
        ball(p, at(0.14, d * 0.055, 1.5), 0.022, DARK, M);
    }
    pr(
        p,
        at(0.15, -0.05, 1.41),
        at(0.15, 0.05, 1.41),
        0.014,
        0.014,
        DARK,
        M,
    );
}
fn block(b: &mut B, at: V3, hx: V3, yaw: f32, k: usize) {
    bx(b, at, hx, yaw, ROCK[k % 4], S);
}

/// A thorn tree: bare, or white with it.
fn thorn_tree(p: &mut P, [x, y]: [f32; 2], white: bool) {
    let c = [0x4c3c30ff, 0x5c4a3aff];
    let at = |a: f32, b: f32, z: f32| [x + a, y + b, z];
    run(
        p,
        &[
            at(0.0, 0.0, 0.0),
            at(0.05, -0.04, 0.4),
            at(-0.03, 0.03, 0.8),
        ],
        0.1,
        0.065,
        &c,
        W,
    );
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU + h(k, 1);
        let r = 0.3 + 0.22 * h(k, 2);
        let z = 1.05 + 0.45 * h(k, 3);
        let tip = at(a.cos() * r, a.sin() * r, z);
        run(
            p,
            &[
                at(-0.03, 0.03, 0.72),
                at(a.cos() * r * 0.5, a.sin() * r * 0.5, z - 0.14),
                tip,
            ],
            0.045,
            0.014,
            &c,
            W,
        );
        for j in 0..if white { 7 } else { 2 } {
            let q = |n: usize| (h(k * 9 + j, n) - 0.5) * 0.34;
            let e = [tip[0] + q(4), tip[1] + q(5), tip[2] + q(6) * 0.7];
            if white {
                let c = [0xf8f0e8ff, 0xf0d8d4ff, 0xffffffff, 0x64784cff][(k + j) % 4];
                ball(p, e, 0.075, c, Mat::Leaf);
            } else {
                pr(p, tip, e, 0.014, 0.004, c[1], W);
            }
        }
    }
}
/// The race's: a pole with pennants, and the table where the bets lie.
fn racing(k: usize, p: &mut P, b: &mut B) {
    if k == 0 {
        for (x, y, r) in [
            (0.08f32, 0.05f32, 0.12f32),
            (-0.1, 0.06, 0.1),
            (0.0, -0.1, 0.11),
        ] {
            ball(p, [x, y, 0.06], r, 0x7c7468ff, S);
        }
        pr(
            p,
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 2.3],
            0.05,
            0.035,
            0x7c5c3cff,
            W,
        );
        for j in 0..6 {
            let z = 0.5 + j as f32 * 0.3;
            pr(
                p,
                [0.0, 0.0, z],
                [0.0, 0.0, z + 0.1],
                0.056,
                0.056,
                0x9c2c20ff,
                M,
            );
        }
        // a skull on it, no bigger than a hat
        ball(p, [0.0, 0.0, 2.38], 0.1, 0xe8dcc0ff, Mat::Bone);
        for y in [-1.0f32, 1.0] {
            pr(
                p,
                [0.0, y * 0.07, 2.42],
                [0.04, y * 0.24, 2.56],
                0.03,
                0.01,
                0xd8c8a0ff,
                Mat::Bone,
            );
        }
        // three pennants, out on the wind
        for (n, c) in [0xc83828ff_u32, 0xe8b838ff, 0x2c6c5cff]
            .into_iter()
            .enumerate()
        {
            let z = 2.14 - n as f32 * 0.3;
            for j in 0..12 {
                let t = j as f32 / 11.0;
                let w = 0.11 * (1.0 - t) + 0.012;
                let q = [
                    0.06 + 0.62 * t,
                    0.07 * (t * 7.0 + n as f32).sin(),
                    z - 0.1 * t,
                ];
                pr(
                    p,
                    add(q, [0.0, 0.0, -w]),
                    add(q, [0.0, 0.0, w]),
                    0.03,
                    0.03,
                    c,
                    Mat::Cloth,
                );
            }
        }
        return;
    }
    for (x, y) in [(-0.3f32, -0.42f32), (0.3, -0.42), (-0.3, 0.42), (0.3, 0.42)] {
        pr(
            p,
            [x, y, 0.0],
            [x * 0.8, y * 0.9, 0.52],
            0.045,
            0.04,
            0x5c4430ff,
            W,
        );
    }
    for j in 0..4 {
        let c = [0x8c6844ff, 0x7c5c3cff][j % 2];
        bx(
            b,
            [-0.3 + j as f32 * 0.2, 0.0, 0.56],
            [0.095, 0.56, 0.03],
            0.0,
            c,
            W,
        );
    }
    // gold, in heaps of different sizes
    for (n, (x, y)) in [(0.2f32, -0.36f32), (0.08, -0.3), (0.24, -0.2), (0.22, 0.02)]
        .into_iter()
        .enumerate()
    {
        for j in 0..[6, 3, 4, 1][n] {
            let q = [x, y, 0.61 + j as f32 * 0.028];
            pr(
                p,
                q,
                add(q, [0.0, 0.0, 0.01]),
                0.055,
                0.055,
                [0xe8c050ff, 0xc89838ff][j % 2],
                Mat::Metal,
            );
        }
    }
    // the slate, with three rows of chalk on it, and a line through one
    bx(b, [-0.2, 0.1, 0.86], [0.03, 0.36, 0.26], 0.0, 0x34383cff, S);
    bx(
        b,
        [-0.2, 0.1, 1.13],
        [0.04, 0.39, 0.025],
        0.0,
        0x7c5c3cff,
        W,
    );
    for r in 0..3 {
        let z = 1.02 - r as f32 * 0.14;
        for j in 0..5 {
            if (j + r) % 4 != 3 {
                let y = -0.16 + j as f32 * 0.12;
                pr(
                    p,
                    [-0.16, y, z],
                    [-0.16, y + 0.06, z + 0.02],
                    0.014,
                    0.014,
                    0xf0ece0ff,
                    M,
                );
            }
        }
    }
    pr(
        p,
        [-0.155, -0.18, 0.86],
        [-0.155, 0.4, 0.92],
        0.012,
        0.012,
        0xe87058ff,
        M,
    );
    // and four mammoths of bone, on a string
    for j in 0..4 {
        let y = 0.16 + j as f32 * 0.11;
        let c = [0xe8dcc0ff, 0xb0a48cff, 0x6c5444ff, 0xa86438ff][j];
        ball(p, [0.2, y, 0.67], 0.05, c, Mat::Bone);
        ball(p, [0.26, y, 0.69], 0.035, c, Mat::Bone);
    }
}

/// The five of *The One Who Said No*.
fn claymen(k: usize, p: &mut P, b: &mut B) {
    let slip = |b: &mut B, at: V3, n: usize| {
        bx(b, at, [0.018, 0.085, 0.1], 0.0, CLAY[n % 3], M);
        bx(
            b,
            [at[0] + 0.02, at[1], at[2] + 0.02 * (n % 2) as f32],
            [0.006, 0.045, 0.012],
            0.0,
            DARK,
            M,
        );
        bx(
            b,
            [at[0] + 0.02, at[1] + 0.02, at[2] - 0.035],
            [0.006, 0.012, 0.03],
            0.0,
            DARK,
            M,
        );
    };
    match k {
        0 => {
            for y in [-0.52f32, 0.52] {
                pr(p, [0.0, y, 0.0], [0.0, y, 1.3], 0.05, 0.045, POLE[0], W);
                pr(p, [-0.2, y, 0.02], [0.2, y, 0.02], 0.045, 0.045, POLE[1], W);
            }
            for (r, z) in [0.72f32, 1.2].into_iter().enumerate() {
                pr(p, [0.0, -0.6, z], [0.0, 0.6, z], 0.035, 0.035, POLE[2], W);
                for j in 0..4 {
                    let y = -0.36 + j as f32 * 0.24;
                    pr(
                        p,
                        [0.03, y, z],
                        [0.05, y, z - 0.1],
                        0.01,
                        0.01,
                        0xd8c8a0ff,
                        M,
                    );
                    slip(b, [0.05, y, z - 0.2], r * 4 + j);
                }
            }
        }
        1 | 2 => {
            thorn_tree(p, [-0.25, -0.1], k == 2);
            if k == 1 {
                // the hole, and what came out of it; and the spade
                pr(
                    p,
                    [0.3, 0.1, 0.0],
                    [0.42, 0.2, 0.0],
                    0.24,
                    0.22,
                    0x2c1410ff,
                    M,
                );
                for j in 0..12 {
                    let a = j as f32 / 12.0 * TAU;
                    ball(
                        p,
                        [0.36 + a.cos() * 0.33, 0.15 + a.sin() * 0.33, 0.02],
                        0.07 + 0.05 * h(j, 7),
                        CLAY[j % 3],
                        S,
                    );
                }
                pr(
                    p,
                    [0.1, 0.52, 0.05],
                    [0.02, 0.56, 0.8],
                    0.022,
                    0.02,
                    POLE[2],
                    W,
                );
                bx(
                    b,
                    [0.11, 0.51, 0.12],
                    [0.02, 0.08, 0.12],
                    0.3,
                    0x8c949cff,
                    I,
                );
            } else {
                for j in 0..14 {
                    let (u, v) = (0.06 + 0.6 * h(j, 1), -0.2 + 0.7 * h(j, 2));
                    ball(p, [u, v, 0.03], 0.1, CLAY[j % 3], S);
                    ball(p, [u + 0.05, v, 0.12], 0.024, 0xfff4ecff, Mat::Leaf);
                }
                // two cups; the handles are not on the same side
                for (y, d) in [(0.02f32, -1.0f32), (0.28, -1.0)] {
                    pr(p, [0.55, y, 0.1], [0.55, y, 0.24], 0.055, 0.065, CLAY[2], M);
                    ball(p, [0.55, y, 0.27], 0.045, DARK, M);
                    pr(
                        p,
                        [0.55, y + d * 0.06, 0.22],
                        [0.55, y + d * 0.11, 0.15],
                        0.014,
                        0.014,
                        CLAY[1],
                        M,
                    );
                }
            }
        }
        3 => {
            bx(b, [0.0, 0.0, 0.5], [0.26, 0.34, 0.035], 0.0, POLE[2], W);
            for (x, y) in [(-0.2f32, -0.28f32), (0.2, -0.28), (-0.2, 0.28), (0.2, 0.28)] {
                pr(p, [x, y, 0.0], [x, y, 0.48], 0.035, 0.035, POLE[1], W);
            }
            for y in [-0.6f32, 0.6] {
                pr(p, [0.0, y, 0.0], [0.0, y, 0.28], 0.13, 0.13, POLE[0], W);
            }
            // the pot, with a handle on either side of it
            pr(
                p,
                [0.0, 0.0, 0.62],
                [0.0, 0.0, 0.68],
                0.12,
                0.13,
                CLAY[2],
                M,
            );
            pr(
                p,
                [0.0, 0.0, 0.76],
                [0.0, 0.0, 0.86],
                0.06,
                0.075,
                CLAY[2],
                M,
            );
            ball(p, [0.0, 0.0, 0.92], 0.045, DARK, M);
            for d in [-1.0f32, 1.0] {
                let v = arc(6, |t| {
                    [0.0, d * (0.09 + 0.12 * (t * PI).sin()), 0.82 - 0.2 * t]
                });
                run(p, &v, 0.02, 0.02, &[CLAY[1]], M);
            }
            for (x, y) in [(0.16f32, -0.22f32), (-0.12, 0.24)] {
                pr(p, [x, y, 0.55], [x, y, 0.64], 0.045, 0.05, CLAY[0], M);
            }
        }
        _ => {
            clay_man(p, b, [0.0, -0.1], &CLAY);
            // (he has been given a hat, too)
            pr(
                p,
                [-0.02, -0.1, 1.6],
                [-0.02, -0.1, 1.62],
                0.24,
                0.24,
                0xd8b868ff,
                Mat::Hair,
            );
            ball(p, [-0.02, -0.1, 1.69], 0.12, 0xc8a050ff, Mat::Hair);
            pr(
                p,
                [0.05, 0.16, 1.15],
                [0.26, 0.12, 1.0],
                0.075,
                0.065,
                CLAY[0],
                M,
            );
            pr(
                p,
                [0.05, -0.36, 1.15],
                [0.26, -0.16, 0.98],
                0.075,
                0.065,
                CLAY[0],
                M,
            );
            // the hen does not mind
            pr(
                p,
                [0.32, -0.12, 1.12],
                [0.3, 0.08, 1.14],
                0.11,
                0.1,
                0xf0ece0ff,
                Mat::Hair,
            );
            ball(p, [0.33, 0.17, 1.27], 0.06, 0xf0ece0ff, Mat::Hair);
            ball(p, [0.33, 0.16, 1.35], 0.03, 0xc83c2cff, M);
            pr(
                p,
                [0.34, 0.22, 1.27],
                [0.35, 0.28, 1.25],
                0.02,
                0.006,
                0xe8a030ff,
                M,
            );
            pr(
                p,
                [0.3, -0.2, 1.16],
                [0.28, -0.32, 1.28],
                0.06,
                0.02,
                0xd8d0c0ff,
                Mat::Hair,
            );
            ball(p, [0.38, 0.17, 1.28], 0.012, DARK, M);
        }
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    use crate::world::march as m;
    if let Some(k) = kind.checked_sub(P_RACE).filter(|&k| k < N_RACE) {
        racing(k, p, b);
        return true;
    }
    if let Some(k) = kind.checked_sub(P_CLAYMEN).filter(|&k| k < N_CLAYMEN) {
        claymen(k, p, b);
        return true;
    }
    let Some(k) = kind.checked_sub(P_MARCH).filter(|&k| k < N_MARCH) else {
        return false;
    };
    match k {
        // one rib, which one would call a post
        m::M_RIB => {
            for (n, y) in [-0.25f32, 0.3].into_iter().enumerate() {
                let l = 1.0 - 0.3 * n as f32;
                let v = arc(9, |t| {
                    [
                        -0.3 + 0.75 * l * (1.0 - (t * PI * 0.6).cos()),
                        y,
                        1.75 * l * (t * PI * 0.6).sin(),
                    ]
                });
                run(p, &v, 0.13, 0.03, &BONE, Mat::Bone);
            }
            ball(p, [-0.28, 0.0, 0.02], 0.2, 0x8c4c34ff, S);
        }
        m::M_SKULL => skull(p, [-0.1, 0.0, 0.0], 1.15),
        m::M_SPINE => {
            for j in 0..6 {
                let x = -0.62 + j as f32 * 0.25;
                let y = 0.12 * (j as f32 * 1.1).sin();
                pr(
                    p,
                    [x, y, 0.1],
                    [x + 0.14, y, 0.1],
                    0.13,
                    0.13,
                    BONE[j % 3],
                    Mat::Bone,
                );
                pr(
                    p,
                    [x + 0.07, y, 0.15],
                    [x, y, 0.44],
                    0.06,
                    0.02,
                    BONE[(j + 1) % 3],
                    Mat::Bone,
                );
                for d in [-1.0f32, 1.0] {
                    pr(
                        p,
                        [x + 0.07, y, 0.12],
                        [x + 0.03, y + d * 0.3, 0.1],
                        0.045,
                        0.02,
                        BONE[2],
                        Mat::Bone,
                    );
                }
            }
        }
        // the clan's: a boar at the foot, a bird at the top, and in between
        // whoever it was
        m::M_TOTEM => {
            pr(p, [0.0, 0.0, 0.0], [0.0, 0.0, 2.05], 0.17, 0.13, POLE[1], W);
            for (n, (z, c)) in [(0.35f32, RAG), (0.95, OCHRE), (1.5, 0x3c6c74ff)]
                .into_iter()
                .enumerate()
            {
                ball(p, [0.08, 0.0, z], 0.2, POLE[n], W);
                for d in [-1.0f32, 1.0] {
                    ball(p, [0.22, d * 0.1, z + 0.07], 0.05, 0xf0e8d0ff, M);
                    ball(p, [0.26, d * 0.1, z + 0.07], 0.022, DARK, M);
                }
                pr(
                    p,
                    [0.0, -0.19, z - 0.17],
                    [0.0, 0.19, z - 0.17],
                    0.045,
                    0.045,
                    c,
                    M,
                );
                if n == 0 {
                    for d in [-1.0f32, 1.0] {
                        pr(
                            p,
                            [0.22, d * 0.1, z - 0.06],
                            [0.36, d * 0.15, z + 0.08],
                            0.03,
                            0.01,
                            BONE[0],
                            Mat::Bone,
                        );
                    }
                } else {
                    pr(p, [0.22, 0.0, z], [0.36, 0.0, z - 0.04], 0.05, 0.015, c, M);
                }
            }
            for d in [-1.0f32, 1.0] {
                let v = arc(4, |t| {
                    [0.0, d * (0.1 + 0.55 * t), 1.95 + 0.22 * (t * PI).sin()]
                });
                run(p, &v, 0.07, 0.03, &[RAG, OCHRE], W);
                pr(
                    p,
                    [0.0, d * 0.4, 2.0],
                    [0.02, d * 0.42, 1.62],
                    0.05,
                    0.02,
                    FUR[2],
                    Mat::Hair,
                );
            }
        }
        // axes, a shield, and one thing with spikes that nobody has claimed
        m::M_RACK => {
            for y in [-0.6f32, 0.6] {
                pr(p, [0.0, y, 0.0], [0.0, y, 1.2], 0.05, 0.045, POLE[0], W);
            }
            pr(
                p,
                [0.0, -0.68, 1.1],
                [0.0, 0.68, 1.1],
                0.045,
                0.045,
                POLE[2],
                W,
            );
            pr(
                p,
                [0.05, -0.65, 0.35],
                [0.05, 0.65, 0.35],
                0.035,
                0.035,
                POLE[1],
                W,
            );
            for (n, y) in [-0.42f32, 0.02, 0.45].into_iter().enumerate() {
                pr(
                    p,
                    [0.14, y, 0.08],
                    [0.06, y, 1.36],
                    0.026,
                    0.024,
                    POLE[n],
                    W,
                );
                for d in if n == 1 {
                    vec![1.0f32]
                } else {
                    vec![-1.0, 1.0]
                } {
                    for q in 0..4 {
                        let z = 1.02 + q as f32 * 0.075;
                        let r = 0.2 - 0.05 * (q as f32 - 1.5).abs();
                        pr(
                            p,
                            [0.07, y, 1.14],
                            [0.09, y + d * r, z],
                            0.045,
                            0.02,
                            0xa8b0b8ff,
                            I,
                        );
                    }
                }
            }
            for r in 0..3 {
                let q = 0.24 - r as f32 * 0.08;
                pr(
                    p,
                    [0.16 + r as f32 * 0.012, 0.24, 0.42],
                    [0.17 + r as f32 * 0.012, 0.24, 0.42],
                    q,
                    q,
                    [RAG, 0xd8c8a0ff, 0x88909aff][r],
                    W,
                );
            }
        }
        m::M_HIDE => {
            for y in [-0.55f32, 0.55] {
                pr(
                    p,
                    [0.0, y, 0.0],
                    [0.0, y * 0.94, 1.3],
                    0.04,
                    0.035,
                    POLE[0],
                    W,
                );
            }
            for z in [0.15f32, 1.24] {
                pr(p, [0.0, -0.6, z], [0.0, 0.6, z], 0.035, 0.035, POLE[2], W);
            }
            for r in 0..5 {
                let z = 0.32 + r as f32 * 0.17;
                let w = [0.36, 0.27, 0.25, 0.32, 0.38][r];
                pr(
                    p,
                    [0.03, -w, z],
                    [0.03, w, z],
                    0.095,
                    0.095,
                    FUR[(r + 1) % 3],
                    Mat::Hair,
                );
            }
            for (y, z) in [(-0.36f32, 0.3f32), (0.36, 0.3), (-0.38, 1.02), (0.38, 1.02)] {
                pr(
                    p,
                    [0.03, y, z],
                    [0.0, y * 1.5, z + (z - 0.66) * 0.5],
                    0.012,
                    0.012,
                    0xd8c8a0ff,
                    M,
                );
            }
        }
        // round, and grey, and worn smooth where people have had hold of it
        m::M_STONE => {
            ball(p, [0.0, 0.0, 0.42], 0.44, 0x747c80ff, S);
            ball(p, [0.06, -0.05, 0.5], 0.39, 0x8c9498ff, S);
            for j in 0..14 {
                let a = j as f32 / 14.0 * TAU;
                pr(
                    p,
                    [
                        a.cos() * 0.455,
                        a.sin() * 0.455,
                        0.42 + 0.05 * (a * 2.0).sin(),
                    ],
                    [
                        (a + 0.3).cos() * 0.455,
                        (a + 0.3).sin() * 0.455,
                        0.42 + 0.05 * (a * 2.0 + 0.6).sin(),
                    ],
                    0.028,
                    0.028,
                    [OCHRE, RAG][j % 2],
                    M,
                );
            }
        }
        m::M_DRUM => {
            for d in [-1.0f32, 1.0] {
                pr(
                    p,
                    [-0.35, d * 0.36, 0.0],
                    [0.05, d * 0.42, 0.8],
                    0.05,
                    0.045,
                    POLE[1],
                    W,
                );
                pr(
                    p,
                    [0.35, d * 0.36, 0.0],
                    [-0.05, d * 0.42, 0.8],
                    0.05,
                    0.045,
                    POLE[0],
                    W,
                );
            }
            pr(p, [-0.22, 0.0, 0.85], [0.2, 0.0, 0.92], 0.44, 0.44, RAG, W);
            pr(
                p,
                [0.2, 0.0, 0.92],
                [0.24, 0.0, 0.925],
                0.42,
                0.42,
                0xe0cca0ff,
                M,
            );
            for j in 0..12 {
                let a = j as f32 / 12.0 * TAU;
                pr(
                    p,
                    [-0.2, a.cos() * 0.45, 0.85 + a.sin() * 0.45],
                    [0.2, (a + 0.26).cos() * 0.45, 0.92 + (a + 0.26).sin() * 0.45],
                    0.014,
                    0.014,
                    0xd8c8a0ff,
                    M,
                );
            }
            // a hand, in red, in the middle of it
            ball(p, [0.25, 0.0, 0.9], 0.11, 0xb84430ff, M);
            for j in 0..4 {
                let u = (j as f32 - 1.5) * 0.06;
                pr(
                    p,
                    [0.26, u, 0.98],
                    [0.26, u * 1.5, 1.12],
                    0.025,
                    0.022,
                    0xb84430ff,
                    M,
                );
            }
        }
        m::M_CAGE => {
            bx(b, [0.0, 0.0, 0.06], [0.44, 0.44, 0.05], 0.0, POLE[1], W);
            bx(b, [0.0, 0.0, 1.2], [0.44, 0.44, 0.05], 0.0, POLE[0], W);
            for j in 0..5 {
                let u = -0.4 + j as f32 * 0.2;
                for (x, y) in [(u, -0.4), (u, 0.4), (-0.4, u), (0.4, u)] {
                    pr(p, [x, y, 0.1], [x, y, 1.18], 0.024, 0.024, 0x5c646cff, I);
                }
            }
            // whatever was in it has left its bowl
            ball(p, [0.08, 0.08, 0.14], 0.1, 0x8c7c64ff, W);
            pr(
                p,
                [-0.15, -0.1, 0.13],
                [0.1, -0.2, 0.13],
                0.035,
                0.035,
                BONE[1],
                Mat::Bone,
            );
        }
        m::M_CLAY => {
            clay_man(p, b, [0.0, 0.0], &CLAY);
            pr(
                p,
                [0.17, 0.32, 0.05],
                [0.14, 0.32, 1.72],
                0.022,
                0.02,
                POLE[1],
                W,
            );
            pr(
                p,
                [0.14, 0.32, 1.72],
                [0.135, 0.32, 1.95],
                0.05,
                0.008,
                0xa8b0b8ff,
                I,
            );
        }
        m::M_SHARDS => {
            for j in 0..11 {
                let (a, r) = (h(j, 1) * TAU, 0.15 + 0.42 * h(j, 2));
                bx(
                    b,
                    [a.cos() * r, a.sin() * r, 0.04 + 0.05 * h(j, 3)],
                    [0.1, 0.06 + 0.05 * h(j, 4), 0.03],
                    a * 1.7,
                    CLAY[j % 3],
                    M,
                );
            }
            // the head is all right
            ball(p, [0.1, -0.05, 0.17], 0.16, CLAY[2], M);
            for d in [-1.0f32, 1.0] {
                ball(p, [0.23, -0.05 + d * 0.06, 0.21], 0.024, DARK, M);
            }
            pr(
                p,
                [-0.25, 0.2, 0.0],
                [-0.22, 0.18, 0.55],
                0.1,
                0.115,
                CLAY[1],
                M,
            );
        }
        // hands, put out to dry
        m::M_HANDS => {
            bx(b, [0.0, 0.0, 0.42], [0.3, 0.62, 0.035], 0.0, POLE[2], W);
            for (x, y) in [
                (-0.24f32, -0.52f32),
                (0.24, -0.52),
                (-0.24, 0.52),
                (0.24, 0.52),
            ] {
                pr(p, [x, y, 0.0], [x, y, 0.4], 0.04, 0.04, POLE[1], W);
            }
            for j in 0..6 {
                let (x, y) = (-0.12 + 0.24 * (j % 2) as f32, -0.42 + 0.42 * (j / 2) as f32);
                pr(p, [x, y, 0.46], [x, y, 0.62], 0.055, 0.05, CLAY[j % 3], M);
                ball(p, [x, y, 0.66], 0.075, CLAY[(j + 1) % 3], M);
                for f in 0..4 {
                    let u = (f as f32 - 1.5) * 0.036;
                    let up = if j == 3 && f != 2 {
                        0.72
                    } else {
                        0.86 - u.abs()
                    };
                    pr(
                        p,
                        [x, y + u, 0.7],
                        [x, y + u * 1.4, up],
                        0.02,
                        0.016,
                        CLAY[(j + 1) % 3],
                        M,
                    );
                }
            }
        }
        // fitted, without mortar, by somebody who did not find them heavy
        m::M_BLOCK => {
            for r in 0..3usize {
                for j in 0..2usize {
                    if r == 2 && j == 1 {
                        continue;
                    }
                    let y = -0.36 + j as f32 * 0.7 + if r == 1 { 0.05 } else { 0.0 };
                    let (hy, hz) = (0.34 + 0.02 * h(r, j), 0.29);
                    block(
                        b,
                        [0.0, y.clamp(-0.36, 0.36), 0.29 + r as f32 * 0.585],
                        [0.36, hy, hz],
                        0.0,
                        r * 2 + j,
                    );
                }
            }
            for j in 0..9 {
                let (y, z) = (-0.62 + h(j, 7) * 1.2, h(j, 8) * 1.2);
                ball(
                    p,
                    [0.36, y, z],
                    0.05 + 0.05 * h(j, 9),
                    [0x4c6c3cff, 0x5c7c48ff][j % 2],
                    Mat::Leaf,
                );
            }
            ball(p, [0.1, 0.4, 1.2], 0.12, 0x54744cff, Mat::Leaf);
        }
        // sunk to the lip; it has moss in one eye
        m::M_FACE => {
            pr(
                p,
                [-0.1, 0.0, 0.0],
                [-0.1, 0.0, 1.05],
                0.56,
                0.5,
                ROCK[1],
                S,
            );
            ball(p, [-0.08, 0.0, 1.08], 0.5, ROCK[1], S);
            bx(b, [0.34, 0.0, 1.06], [0.14, 0.42, 0.07], 0.0, ROCK[3], S);
            pr(
                p,
                [0.42, 0.0, 1.0],
                [0.56, 0.0, 0.62],
                0.07,
                0.13,
                ROCK[3],
                S,
            );
            for d in [-1.0f32, 1.0] {
                ball(p, [0.4, d * 0.2, 0.88], 0.11, DARK, M);
                pr(
                    p,
                    [0.36, d * 0.34, 0.6],
                    [0.42, d * 0.15, 0.42],
                    0.05,
                    0.05,
                    ROCK[2],
                    S,
                );
            }
            pr(
                p,
                [0.44, -0.24, 0.34],
                [0.44, 0.24, 0.34],
                0.05,
                0.05,
                ROCK[2],
                S,
            );
            pr(
                p,
                [0.45, -0.2, 0.24],
                [0.45, 0.2, 0.24],
                0.06,
                0.06,
                ROCK[3],
                S,
            );
            for j in 0..8 {
                ball(
                    p,
                    [
                        0.42 - 0.3 * h(j, 1),
                        0.2 + 0.3 * h(j, 2),
                        0.84 + 0.7 * h(j, 3),
                    ],
                    0.07,
                    [0x4c6c3cff, 0x64844cff][j % 2],
                    Mat::Leaf,
                );
            }
        }
        // a fire on three legs
        m::M_TRIPOD => {
            for j in 0..3 {
                let a = j as f32 / 3.0 * TAU + 0.5;
                pr(
                    p,
                    [a.cos() * 0.42, a.sin() * 0.42, 0.0],
                    [a.cos() * 0.1, a.sin() * 0.1, 1.0],
                    0.035,
                    0.03,
                    0x4c4440ff,
                    I,
                );
            }
            pr(
                p,
                [0.0, 0.0, 0.86],
                [0.0, 0.0, 1.06],
                0.16,
                0.3,
                0x6c5040ff,
                I,
            );
            for j in 0..7 {
                let a = j as f32 * 0.9;
                pr(
                    p,
                    [a.cos() * 0.17, a.sin() * 0.17, 1.2],
                    [a.cos() * 0.06, a.sin() * 0.06, 1.62 + 0.3 * h(j, 4)],
                    0.12,
                    0.01,
                    [0xffc848ff, 0xe86414ff, 0xffe890ff][j % 3],
                    Mat::Glow,
                );
            }
        }
        m::M_BANNER => {
            pr(p, [0.0, 0.0, 0.0], [0.0, 0.0, 2.1], 0.04, 0.03, POLE[1], W);
            pr(
                p,
                [0.0, -0.08, 1.95],
                [0.0, 0.62, 1.95],
                0.025,
                0.025,
                POLE[2],
                W,
            );
            for r in 0..7 {
                let z = 1.86 - r as f32 * 0.13;
                let w = if r < 5 {
                    0.54
                } else {
                    0.54 - (r - 4) as f32 * 0.16
                };
                let c = if (2..4).contains(&r) { OCHRE } else { RAG };
                pr(
                    p,
                    [0.02 * (r as f32).sin(), 0.02, z],
                    [0.03 * (r as f32 * 1.3).cos(), w, z],
                    0.07,
                    0.07,
                    c,
                    Mat::Cloth,
                );
            }
            skull(p, [-0.05, 0.0, 2.06], 0.34);
        }
        m::M_SPIT => {
            for y in [-0.55f32, 0.55] {
                pr(p, [-0.18, y, 0.0], [0.0, y, 0.72], 0.035, 0.03, POLE[0], W);
                pr(p, [0.18, y, 0.0], [0.0, y, 0.72], 0.035, 0.03, POLE[1], W);
            }
            pr(
                p,
                [0.0, -0.7, 0.72],
                [0.0, 0.7, 0.72],
                0.022,
                0.022,
                0x5c646cff,
                I,
            );
            pr(
                p,
                [0.0, -0.26, 0.72],
                [0.0, 0.24, 0.72],
                0.2,
                0.16,
                0x9c5430ff,
                M,
            );
            for (y, d) in [(-0.2f32, -1.0f32), (-0.2, 1.0), (0.18, -1.0), (0.18, 1.0)] {
                pr(
                    p,
                    [d * 0.1, y, 0.62],
                    [d * 0.16, y + 0.07, 0.42],
                    0.06,
                    0.03,
                    0x8c4828ff,
                    M,
                );
            }
            for j in 0..7 {
                let (x, y) = (h(j, 1) * 0.4 - 0.2, h(j, 2) * 0.6 - 0.3);
                pr(
                    p,
                    [x, y, 0.03],
                    [x * 0.6, y * 0.8, 0.2 + 0.14 * h(j, 3)],
                    0.07,
                    0.01,
                    [0xffb040ff, 0xe86014ff][j % 2],
                    Mat::Glow,
                );
                pr(
                    p,
                    [x - 0.15, y, 0.04],
                    [x + 0.15, y + 0.1, 0.05],
                    0.04,
                    0.04,
                    0x2c2018ff,
                    W,
                );
            }
        }
        // whole trunks, and sharpened
        m::M_STAKES => {
            for j in 0..5 {
                let y = -0.565 + j as f32 * 0.2828;
                let z = 1.5 + 0.2 * h(j, 6);
                pr(
                    p,
                    [0.0, y, 0.0],
                    [0.02, y, z],
                    0.135,
                    0.125,
                    POLE[(j * 2 + 1) % 3],
                    W,
                );
                pr(
                    p,
                    [0.02, y, z],
                    [0.02, y, z + 0.3],
                    0.125,
                    0.012,
                    0xa88458ff,
                    W,
                );
            }
            for z in [0.45f32, 1.15] {
                pr(
                    p,
                    [0.13, -0.7, z],
                    [0.13, 0.7, z],
                    0.035,
                    0.035,
                    0xb09868ff,
                    M,
                );
            }
        }
        m::M_BENCH => {
            pr(
                p,
                [0.0, -0.66, 0.34],
                [0.0, 0.66, 0.34],
                0.13,
                0.13,
                POLE[2],
                W,
            );
            for y in [-0.42f32, 0.42] {
                pr(p, [-0.12, y, 0.0], [0.0, y, 0.28], 0.05, 0.05, POLE[1], W);
                pr(p, [0.14, y, 0.0], [0.0, y, 0.28], 0.05, 0.05, POLE[1], W);
            }
            pr(
                p,
                [0.0, -0.3, 0.42],
                [0.0, 0.05, 0.42],
                0.15,
                0.15,
                FUR[0],
                Mat::Hair,
            );
        }
        // four steps. Each of them is as high as one's belt
        _ => {
            for j in 0..3 {
                let z = 0.3 + j as f32 * 0.6;
                block(
                    b,
                    [-0.42 + j as f32 * 0.02 - j as f32 * 0.0, 0.0, z],
                    [0.3 + (2 - j) as f32 * 0.24, 0.6, 0.29],
                    0.0,
                    j + 1,
                );
            }
            ball(p, [0.3, 0.4, 0.62], 0.12, 0x54744cff, Mat::Leaf);
            ball(p, [-0.1, -0.45, 1.22], 0.1, 0x4c6c3cff, Mat::Leaf);
        }
    }
    true
}

/// What goes about on four legs there, for the beasts' sheet
/// (`bake/wilds.rs`).
pub(super) fn beast(p: &mut P, kind: &str, pose: usize) {
    let down = pose == HEAD_DOWN;
    match kind {
        // grey about the shoulders, and in no hurry
        "marchbear" => {
            let f = Four {
                len: 0.42,
                high: 0.66,
                girth: 0.33,
                leg: 0.13,
                neck: (0.24, 0.0),
                neck_r: 0.22,
                head: 0.2,
                muzzle: 0.22,
                coat: 0x74583cff,
                under: 0xa88860ff,
                foot: 0x4c3828ff,
                tail: 0.0,
            };
            let at = four(p, &f, pose);
            ears(p, at.head, 0.2, 0.05, 0x5c4430ff);
            for j in 0..18 {
                let (x, y) = (-0.5 + h(j, 1), h(j, 2) * 0.6 - 0.3);
                let z = 0.66 + at.up + (0.33f32.powi(2) - y * y).max(0.0).sqrt();
                let c = if x > 0.12 { 0x9c8c74ff } else { FUR[j % 3] };
                pr(
                    p,
                    [x, y, z - 0.03],
                    [x - 0.13, y * 1.1, z - 0.06],
                    0.1,
                    0.05,
                    c,
                    Mat::Hair,
                );
            }
            ball(p, [0.3, 0.0, 0.94 + at.up], 0.17, 0x94846cff, Mat::Hair);
        }
        // as high as a house, and the house has a rug
        "mammoth" => {
            let f = Four {
                len: 0.6,
                high: 1.3,
                girth: 0.5,
                leg: 0.17,
                neck: (0.36, 0.34),
                neck_r: 0.32,
                head: 0.36,
                muzzle: 0.1,
                coat: 0x74482cff,
                under: 0x5c3820ff,
                foot: 0x4c3020ff,
                tail: 0.6,
            };
            let at = four(p, &f, if down { 4 } else { pose });
            let q = at.head;
            const SHAG: [u32; 4] = [0x7c4c2cff, 0x643c24ff, 0x8c5c38ff, 0x54301cff];
            for j in 0..90 {
                let a = h(j, 1) * PI;
                let x = -0.85 + 1.75 * h(j, 2);
                let (y, z) = (a.cos() * 0.53, 1.3 + at.up + a.sin() * 0.5);
                let l = 0.24 + 0.42 * a.cos().abs();
                pr(
                    p,
                    [x, y, z],
                    [x - 0.03, y * 1.07, (z - l).max(0.12)],
                    0.1,
                    0.03,
                    SHAG[j % 4],
                    Mat::Hair,
                );
            }
            // the dome of the head, and a hump behind it
            ball(p, [q[0] - 0.06, 0.0, q[2] + 0.24], 0.27, SHAG[2], Mat::Hair);
            ball(p, [0.42, 0.0, 1.82 + at.up], 0.28, SHAG[0], Mat::Hair);
            for y in [-1.0f32, 1.0] {
                pr(
                    p,
                    [q[0] - 0.12, y * 0.34, q[2] + 0.08],
                    [q[0] - 0.2, y * 0.46, q[2] - 0.16],
                    0.12,
                    0.09,
                    SHAG[3],
                    M,
                );
                let v = arc(12, |t| {
                    let a = t * PI * 0.95;
                    [
                        q[0] + 0.2 + 0.62 * a.sin() * (1.0 - 0.18 * t),
                        y * (0.17 + 0.3 * (t * PI).sin() - 0.1 * t),
                        q[2] - 0.3 - 0.34 * (1.0 - a.cos()) * 0.6 + 0.72 * t * t,
                    ]
                });
                run(p, &v, 0.075, 0.018, &[0xf0e4c8ff, 0xe4d4b0ff], Mat::Bone);
            }
            let sway = if pose < 4 {
                (pose as f32 / 4.0 * TAU).sin() * 0.1
            } else {
                0.0
            };
            let v = arc(10, |t| {
                let z = if down { 0.97 } else { 0.74 };
                [
                    q[0] + 0.3 + 0.1 * (t * 2.6).sin(),
                    sway * t,
                    q[2] - 0.05 - t * q[2] * z,
                ]
            });
            run(p, &v, 0.16, 0.06, &[0x7c5034ff, 0x6c4028ff], M);
        }
        // it was somebody's, once
        _ => {
            let lying = pose >= LYING;
            let up = if lying { -0.36 } else { 0.0 };
            let ph = if pose < 4 {
                pose as f32 / 4.0 * TAU
            } else {
                0.7
            };
            let back = |t: f32| [-0.42 + 0.86 * t, 0.0, 0.62 + up + 0.05 * (t * PI).sin()];
            for j in 0..=7 {
                let a = back(j as f32 / 7.0);
                ball(p, a, 0.055, BONE[j % 2], Mat::Bone);
                pr(
                    p,
                    a,
                    [a[0] - 0.03, 0.0, a[2] + 0.1],
                    0.025,
                    0.01,
                    BONE[2],
                    Mat::Bone,
                );
            }
            for j in 0..5 {
                let a = back(0.42 + j as f32 * 0.12);
                for y in [-1.0f32, 1.0] {
                    let v = arc(5, |t| {
                        let w = t * PI * 0.85;
                        [
                            a[0] - 0.05 * t,
                            y * 0.17 * w.sin(),
                            a[2] - 0.17 * (1.0 - w.cos()),
                        ]
                    });
                    run(p, &v, 0.028, 0.016, &BONE, Mat::Bone);
                }
            }
            for (n, (x, y)) in [(-0.4f32, -1.0f32), (-0.4, 1.0), (0.38, -1.0), (0.38, 1.0)]
                .into_iter()
                .enumerate()
            {
                let a = ph + if n == 0 || n == 3 { 0.0 } else { PI };
                let s = if pose < 4 { a.sin() * 0.17 } else { 0.0 };
                let hip = [x, y * 0.11, 0.58 + up];
                ball(p, hip, 0.075, BONE[1], Mat::Bone);
                let (knee, foot) = if lying {
                    ([x + 0.16, y * 0.2, 0.12], [x + 0.36, y * 0.2, 0.05])
                } else {
                    (
                        [
                            x + s * 0.4 + if x < 0.0 { 0.08 } else { -0.06 },
                            y * 0.13,
                            0.32,
                        ],
                        [x + s, y * 0.13, 0.05],
                    )
                };
                pr(p, hip, knee, 0.045, 0.035, BONE[0], Mat::Bone);
                pr(p, knee, foot, 0.035, 0.03, BONE[2], Mat::Bone);
                pr(
                    p,
                    foot,
                    [foot[0] + 0.07, foot[1], 0.03],
                    0.04,
                    0.03,
                    BONE[1],
                    Mat::Bone,
                );
            }
            let q = if down {
                [0.72, 0.0, 0.3 + up * 0.5]
            } else {
                [0.64, 0.0, 0.82 + up]
            };
            run(
                p,
                &[back(1.0), [0.55, 0.0, 0.5 * (back(1.0)[2] + q[2])], q],
                0.05,
                0.05,
                &BONE,
                Mat::Bone,
            );
            ball(p, q, 0.115, BONE[0], Mat::Bone);
            pr(
                p,
                [q[0] + 0.06, 0.0, q[2]],
                [q[0] + 0.28, 0.0, q[2] - 0.05],
                0.08,
                0.05,
                BONE[0],
                Mat::Bone,
            );
            pr(
                p,
                [q[0] + 0.02, 0.0, q[2] - 0.12],
                [q[0] + 0.24, 0.0, q[2] - 0.17],
                0.05,
                0.03,
                BONE[2],
                Mat::Bone,
            );
            for y in [-1.0f32, 1.0] {
                ball(
                    p,
                    [q[0] + 0.08, y * 0.065, q[2] + 0.04],
                    0.036,
                    0xff8030ff,
                    Mat::Glow,
                );
                pr(
                    p,
                    [q[0] - 0.06, y * 0.07, q[2] + 0.07],
                    [q[0] - 0.12, y * 0.09, q[2] + 0.2],
                    0.035,
                    0.01,
                    BONE[2],
                    Mat::Bone,
                );
            }
            let v = arc(6, |t| [-0.46 - 0.3 * t, 0.0, 0.62 + up + 0.16 * t]);
            run(p, &v, 0.04, 0.012, &BONE, Mat::Bone);
        }
    }
}

/// The great ones, `k` after `VG_RIB` (`bake/wilds.rs`).
pub(super) fn great(k: usize, p: &mut P, b: &mut B) {
    match k {
        // a rib, that a road goes under: bent away from one, or towards
        0 | 1 => {
            let d = if k == 0 { 1.0 } else { -1.0 };
            let v = arc(16, |t| {
                let a = t * PI * 0.62;
                [d * (-0.2 + 1.55 * (1.0 - a.cos())), 0.0, 3.35 * a.sin()]
            });
            run(p, &v, 0.3, 0.07, &BONE, Mat::Bone);
            for j in 0..7 {
                let a = j as f32 / 7.0 * TAU;
                ball(
                    p,
                    [d * -0.2 + a.cos() * 0.4, a.sin() * 0.4, 0.02],
                    0.14 + 0.06 * h(j, 1),
                    [0x8c4c34ff, 0x7c4430ff][j % 2],
                    S,
                );
            }
            // somebody has tied a rag to it, for luck
            pr(
                p,
                [d * -0.12, 0.0, 1.1],
                [d * -0.12, 0.0, 1.25],
                0.31,
                0.31,
                RAG,
                Mat::Cloth,
            );
            pr(
                p,
                [d * 0.0, 0.28, 1.15],
                [d * 0.05, 0.42, 0.7],
                0.06,
                0.03,
                RAG,
                Mat::Cloth,
            );
        }
        // the skull at the crossroads, with a lamp in it
        2 => {
            skull(p, [-0.5, 0.0, 0.0], 2.9);
            ball(p, [0.1, -0.5, 1.0], 0.12, 0xffc060ff, Mat::Glow);
            ball(p, [0.1, 0.5, 1.0], 0.12, 0xffc060ff, Mat::Glow);
            pr(
                p,
                [-1.2, 1.1, 0.0],
                [-1.2, 1.1, 1.0],
                0.05,
                0.05,
                POLE[0],
                W,
            );
            bx(b, [-1.15, 1.1, 1.1], [0.04, 0.42, 0.2], 0.0, POLE[2], W);
        }
        // one who sat down, a long time ago, to wait for something
        3 => {
            for r in 0..2 {
                block(
                    b,
                    [-0.35, 0.0, 0.2 + r as f32 * 0.4],
                    [1.05 - r as f32 * 0.12, 1.15 - r as f32 * 0.1, 0.2],
                    0.0,
                    r,
                );
            }
            for d in [-1.0f32, 1.0] {
                pr(
                    p,
                    [-0.5, d * 0.38, 1.0],
                    [0.42, d * 0.42, 1.1],
                    0.33,
                    0.27,
                    ROCK[1],
                    S,
                );
                pr(
                    p,
                    [0.45, d * 0.42, 1.1],
                    [0.5, d * 0.42, 0.42],
                    0.25,
                    0.22,
                    ROCK[0],
                    S,
                );
                bx(
                    b,
                    [0.68, d * 0.42, 0.34],
                    [0.26, 0.19, 0.11],
                    0.0,
                    ROCK[3],
                    S,
                );
                pr(
                    p,
                    [-0.55, d * 0.72, 2.1],
                    [-0.3, d * 0.8, 1.4],
                    0.23,
                    0.18,
                    ROCK[1],
                    S,
                );
                pr(
                    p,
                    [-0.3, d * 0.8, 1.4],
                    [0.42, d * 0.5, 1.4],
                    0.17,
                    0.13,
                    ROCK[0],
                    S,
                );
                ball(p, [0.48, d * 0.47, 1.4], 0.16, ROCK[3], S);
            }
            pr(
                p,
                [-0.6, 0.0, 0.9],
                [-0.55, 0.0, 2.15],
                0.55,
                0.62,
                ROCK[0],
                S,
            );
            // the head is gone from above the mouth; somebody took that away
            pr(
                p,
                [-0.5, 0.0, 2.4],
                [-0.48, 0.0, 2.72],
                0.32,
                0.36,
                ROCK[1],
                S,
            );
            bx(b, [-0.5, 0.0, 2.86], [0.28, 0.3, 0.09], 0.3, ROCK[2], S);
            pr(
                p,
                [-0.17, -0.17, 2.62],
                [-0.17, 0.17, 2.62],
                0.035,
                0.035,
                DARK,
                M,
            );
            for j in 0..26 {
                let (y, z) = (h(j, 1) * 1.7 - 0.85, 0.5 + 2.0 * h(j, 2));
                ball(
                    p,
                    [-0.05 + 0.4 * h(j, 3) - 0.18 * z, y, z],
                    0.08 + 0.06 * h(j, 4),
                    [0x4c6c3cff, 0x64844cff, 0x3c5834ff][j % 3],
                    Mat::Leaf,
                );
            }
        }
        // the kiln: a hive of brick, with a door that it is as well to keep shut
        _ => {
            for r in 0..15 {
                let t = r as f32 / 15.0;
                let wide = if r < 9 {
                    1.55 * (1.0 - t * t * 0.9)
                } else {
                    0.52 - (r - 9) as f32 * 0.02
                };
                let z = 0.12 + r as f32 * 0.225;
                let n = (wide * 15.0) as usize + 5;
                for j in 0..n {
                    let a = (j as f32 + 0.5 * (r % 2) as f32) / n as f32 * TAU;
                    let door = r < 5 && a.sin().abs() < 0.3 && a.cos() > 0.0;
                    if door {
                        continue;
                    }
                    bx(
                        b,
                        [a.cos() * wide, a.sin() * wide, z],
                        [0.13, wide * PI / n as f32 * 0.94, 0.108],
                        a,
                        [CLAY[1], 0x84462aff, CLAY[0], 0x743c26ff][(r * 5 + j * 3) % 4],
                        S,
                    );
                }
                if r % 4 == 1 && r > 4 {
                    super::china::ring(p, [0.0, 0.0, z + 0.1], wide + 0.12, 0.05, 0x4c4440ff, I);
                }
                bx(
                    b,
                    [0.0, 0.0, z],
                    [wide * 0.6, wide * 0.6, 0.113],
                    0.4,
                    0x5c3020ff,
                    M,
                );
            }
            for j in 0..9 {
                let y = -0.4 + 0.1 * j as f32;
                pr(
                    p,
                    [1.2, y, 0.1],
                    [1.25, y * 0.8, 0.55 + 0.45 * h(j, 2)],
                    0.12,
                    0.03,
                    [0xffc040ff, 0xff8020ff, 0xffe890ff][j % 3],
                    Mat::Glow,
                );
            }
            for d in [-1.0f32, 1.0] {
                pr(
                    p,
                    [1.5, d * 0.52, 0.0],
                    [1.42, d * 0.48, 1.25],
                    0.14,
                    0.12,
                    0x5c5450ff,
                    S,
                );
            }
            pr(
                p,
                [1.42, -0.55, 1.3],
                [1.42, 0.55, 1.3],
                0.14,
                0.14,
                0x6c6460ff,
                S,
            );
        }
    }
}
