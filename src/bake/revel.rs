//! What is carried out for the Boar's Table (`game/revel.rs`): a long table
//! with rather too much on it, the casks, the winner's chair, and a rope of
//! shields. In tiles, facing +x.
use super::china::{arc, ball, bx, pr, ring, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const I: Mat = Mat::Metal;
const IVORY: [u32; 3] = [0xf0e4c4ff, 0xdcccA4ff, 0xc0ac84ff];
const PLANK: [u32; 3] = [0x8c6844ff, 0x7c5a38ff, 0x9a7650ff];
const PETALS: [u32; 5] = [0xe84c50ff, 0xf8d048ff, 0xf4f0e4ff, 0x9c70d8ff, 0xf08cb0ff];

/// A drinking horn, lying or hung up: from its mouth to its point.
fn horn(p: &mut P, [x, y, z]: V3, s: f32, up: f32) {
    let v = arc(6, |t| {
        [
            x + 0.02 * s,
            y + s * (t * 0.3),
            z + up * s * (0.16 * (t * 2.6).sin() - 0.1 * t),
        ]
    });
    for (k, w) in v.windows(2).enumerate() {
        let r = |k: usize| s * (0.075 - 0.011 * k as f32);
        pr(p, w[0], w[1], r(k), r(k + 1), IVORY[k / 2 % 3], Mat::Bone);
    }
    ball(p, v[0], 0.08 * s, 0xe0b048ff, I);
}
fn candle(p: &mut P, [x, y, z]: V3) {
    pr(p, [x, y, z], [x, y, z + 0.13], 0.03, 0.028, 0xf4e8c8ff, M);
    ball(p, [x, y, z + 0.18], 0.034, 0xffb040ff, Mat::Glow);
    ball(p, [x, y, z + 0.23], 0.02, 0xfff4b0ff, Mat::Glow);
}

fn table(p: &mut P, b: &mut B) {
    // two trunks, split, on trestles
    for y in [-0.8f32, 0.8] {
        for d in [-1.0f32, 1.0] {
            pr(
                p,
                [d * 0.32, y, 0.0],
                [d * 0.08, y, 0.5],
                0.05,
                0.045,
                PLANK[1],
                W,
            );
        }
    }
    for j in 0..3 {
        bx(
            b,
            [-0.24 + j as f32 * 0.24, 0.0, 0.54],
            [0.115, 1.16, 0.04],
            0.0,
            PLANK[j],
            W,
        );
    }
    // a red cloth down it, with a yellow edge
    bx(
        b,
        [0.0, 0.0, 0.585],
        [0.17, 1.17, 0.012],
        0.0,
        0xa02c28ff,
        Mat::Cloth,
    );
    for d in [-1.0f32, 1.0] {
        bx(
            b,
            [d * 0.165, 0.0, 0.59],
            [0.018, 1.17, 0.012],
            0.0,
            0xe0a838ff,
            Mat::Cloth,
        );
    }
    // the boar's head, on its dish, and an apple in it
    pr(
        p,
        [0.0, 0.0, 0.61],
        [0.0, 0.0, 0.63],
        0.3,
        0.3,
        0xb8b4a8ff,
        I,
    );
    ball(p, [-0.08, 0.0, 0.78], 0.18, 0x9c5a30ff, M);
    pr(
        p,
        [0.0, 0.0, 0.76],
        [0.24, 0.0, 0.7],
        0.14,
        0.09,
        0xb06c3cff,
        M,
    );
    ball(p, [0.29, 0.0, 0.7], 0.082, 0xc8845cff, M);
    ball(p, [0.33, 0.0, 0.63], 0.075, 0xd83828ff, M);
    for d in [-1.0f32, 1.0] {
        pr(
            p,
            [-0.12, d * 0.12, 0.9],
            [-0.18, d * 0.2, 1.04],
            0.07,
            0.015,
            0x7c4424ff,
            M,
        );
        pr(
            p,
            [0.24, d * 0.08, 0.66],
            [0.27, d * 0.12, 0.8],
            0.025,
            0.008,
            IVORY[0],
            Mat::Bone,
        );
        ball(p, [0.07, d * 0.1, 0.86], 0.02, 0x181010ff, M);
    }
    for j in 0..12 {
        let a = j as f32 / 12.0 * TAU;
        ball(
            p,
            [a.cos() * 0.25, a.sin() * 0.25, 0.65],
            0.05,
            [0x4c8c38ff, 0x3c7430ff, 0x68a848ff][j % 3],
            Mat::Leaf,
        );
    }
    // loaves; a cheese, with a piece out of it; a bowl of apples; a pie
    for (x, y) in [(0.14f32, -0.5f32), (-0.06, -0.62), (0.16, 0.92)] {
        pr(
            p,
            [x, y - 0.08, 0.66],
            [x, y + 0.08, 0.66],
            0.085,
            0.085,
            0xc88848ff,
            M,
        );
        for k in -1..=1 {
            let q = y + k as f32 * 0.07;
            pr(
                p,
                [x - 0.04, q, 0.742],
                [x + 0.05, q + 0.03, 0.735],
                0.014,
                0.014,
                0xf0cc88ff,
                M,
            );
        }
    }
    pr(
        p,
        [-0.1, 0.52, 0.62],
        [-0.1, 0.52, 0.72],
        0.17,
        0.17,
        0xf0c850ff,
        M,
    );
    pr(
        p,
        [-0.1, 0.52, 0.735],
        [-0.1, 0.52, 0.74],
        0.15,
        0.15,
        0xf8e08cff,
        M,
    );
    pr(
        p,
        [0.18, 0.58, 0.61],
        [0.18, 0.58, 0.68],
        0.06,
        0.12,
        0x7c5030ff,
        W,
    );
    for j in 0..5 {
        let a = j as f32 * 1.26;
        ball(
            p,
            [0.18 + a.cos() * 0.055, 0.58 + a.sin() * 0.055, 0.74],
            0.05,
            [0xc83028ff, 0xa8b838ff][j % 2],
            M,
        );
    }
    pr(
        p,
        [-0.12, -0.92, 0.61],
        [-0.12, -0.92, 0.67],
        0.12,
        0.15,
        0xb88048ff,
        M,
    );
    ball(p, [-0.12, -0.92, 0.69], 0.05, 0x7c2838ff, M);
    for y in [-0.34f32, 0.32, 1.04, -1.06] {
        candle(p, [-0.16, y, 0.6]);
    }
    horn(p, [0.24, -0.88, 0.64], 0.8, 1.0);
    horn(p, [0.26, 0.24, 0.64], 0.8, 1.0);
}

fn casks(p: &mut P, b: &mut B) {
    for x in [-0.34f32, 0.34] {
        for d in [-1.0f32, 1.0] {
            pr(
                p,
                [x, d * 0.42, 0.0],
                [x, d * 0.22, 0.3],
                0.05,
                0.05,
                PLANK[1],
                W,
            );
        }
        bx(b, [x, 0.0, 0.3], [0.05, 0.36, 0.04], 0.0, PLANK[0], W);
    }
    // the great one, on its side; its end is to the front
    let r = |t: f32| 0.38 + 0.1 * (t * PI).sin();
    for j in 0..14 {
        let a = j as f32 / 14.0 * TAU;
        let c = PLANK[j % 3];
        for k in 0..4 {
            let (t, u) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
            let at = |t: f32| {
                [
                    -0.5 + t,
                    a.cos() * (r(t) - 0.07),
                    0.76 + a.sin() * (r(t) - 0.07),
                ]
            };
            pr(p, at(t), at(u), 0.095, 0.095, c, W);
        }
    }
    for t in [0.07f32, 0.3, 0.7, 0.93] {
        let n = 18;
        for j in 0..n {
            let q = |j: usize| {
                let a = j as f32 / n as f32 * TAU;
                [
                    -0.5 + t,
                    a.cos() * (r(t) + 0.03),
                    0.76 + a.sin() * (r(t) + 0.03),
                ]
            };
            pr(p, q(j), q(j + 1), 0.024, 0.024, 0x6c7078ff, I);
        }
    }
    bx(b, [0.46, 0.0, 0.76], [0.03, 0.27, 0.27], 0.0, PLANK[2], W);
    // a boar burnt into the end of it, and how far down they got
    pr(
        p,
        [0.5, -0.12, 0.86],
        [0.5, 0.08, 0.86],
        0.075,
        0.06,
        0x4c2c1cff,
        M,
    );
    pr(
        p,
        [0.5, 0.1, 0.84],
        [0.5, 0.18, 0.81],
        0.05,
        0.03,
        0x4c2c1cff,
        M,
    );
    for y in [-0.14f32, -0.07, 0.04, 0.09] {
        pr(
            p,
            [0.5, y, 0.82],
            [0.5, y, 0.73],
            0.018,
            0.014,
            0x4c2c1cff,
            M,
        );
    }
    pr(
        p,
        [0.5, 0.0, 0.52],
        [0.66, 0.0, 0.52],
        0.032,
        0.028,
        0xd8a040ff,
        I,
    );
    pr(
        p,
        [0.6, 0.0, 0.52],
        [0.6, 0.0, 0.62],
        0.02,
        0.026,
        0xd8a040ff,
        I,
    );
    // a pail under the tap, not quite in the right place
    pr(
        p,
        [0.66, 0.04, 0.0],
        [0.66, 0.04, 0.2],
        0.12,
        0.15,
        0x8c6844ff,
        W,
    );
    pr(
        p,
        [0.66, 0.04, 0.2],
        [0.66, 0.04, 0.205],
        0.12,
        0.12,
        0xe8b040ff,
        M,
    );
    // two small ones, standing
    for (x, y, s) in [(0.12f32, 0.78f32, 1.0f32), (-0.26, 0.86, 0.86)] {
        for k in 0..4 {
            let q = |k: f32| (0.17 + 0.045 * (k / 4.0 * PI).sin()) * s;
            let z = |k: f32| k * 0.11 * s;
            pr(
                p,
                [x, y, z(k as f32) + 0.04],
                [x, y, z(k as f32 + 1.0) + 0.02],
                q(k as f32),
                q(k as f32 + 1.0),
                PLANK[k % 3],
                W,
            );
        }
        for z in [0.12f32, 0.36] {
            ring(p, [x, y, z * s], 0.21 * s, 0.018, 0x6c7078ff, I);
        }
    }
    horn(p, [0.1, 0.7, 0.55], 0.95, 1.0);
    horn(p, [0.0, -0.24, 1.26], 1.1, 1.0);
}

fn chair(p: &mut P, b: &mut B) {
    bx(b, [0.0, 0.0, 0.1], [0.44, 0.56, 0.1], 0.0, PLANK[1], W);
    bx(b, [0.0, 0.0, 0.36], [0.3, 0.4, 0.06], 0.0, PLANK[0], W);
    for (x, y) in [
        (-0.24f32, -0.34f32),
        (0.24, -0.34),
        (-0.24, 0.34),
        (0.24, 0.34),
    ] {
        pr(p, [x, y, 0.2], [x, y, 0.36], 0.06, 0.06, PLANK[2], W);
    }
    // its back: planks, and a tusk up either side that meet over it
    for j in 0..5 {
        let y = -0.3 + j as f32 * 0.15;
        let top = 1.26 - y * y * 1.6;
        pr(
            p,
            [-0.28, y, 0.36],
            [-0.32, y, top],
            0.08,
            0.075,
            PLANK[j % 3],
            W,
        );
    }
    for d in [-1.0f32, 1.0] {
        let v = arc(9, |t| {
            [
                -0.26 + 0.1 * (t * PI).sin(),
                d * (0.44 + 0.24 * (t * PI * 0.9).sin() - 0.36 * t * t),
                0.16 + 1.62 * t,
            ]
        });
        for (k, q) in v.windows(2).enumerate() {
            let r = |k: usize| 0.095 - 0.008 * k as f32;
            pr(p, q[0], q[1], r(k), r(k + 1), IVORY[k % 3], Mat::Bone);
        }
        for z in [0.3f32, 0.9] {
            ball(
                p,
                [-0.2, d * (0.52 + 0.14 * (z * 1.4).sin()), z],
                0.105,
                0xd8a040ff,
                I,
            );
        }
        // arms, each with a boar's snout to hold on to
        pr(
            p,
            [-0.26, d * 0.42, 0.66],
            [0.26, d * 0.42, 0.62],
            0.055,
            0.055,
            PLANK[0],
            W,
        );
        pr(
            p,
            [0.24, d * 0.4, 0.4],
            [0.24, d * 0.42, 0.62],
            0.045,
            0.045,
            PLANK[1],
            W,
        );
        ball(p, [0.3, d * 0.42, 0.63], 0.075, 0x6c4028ff, W);
    }
    // a bear, over the seat and down in front
    for j in 0..5 {
        let y = -0.26 + j as f32 * 0.13;
        let c = [0x5c4030ff, 0x4c3428ff, 0x6c5038ff][j % 3];
        pr(
            p,
            [-0.24, y, 0.82],
            [-0.16, y, 0.48],
            0.09,
            0.1,
            c,
            Mat::Hair,
        );
        pr(
            p,
            [-0.16, y, 0.48],
            [0.3, y, 0.46],
            0.09,
            0.09,
            c,
            Mat::Hair,
        );
        pr(
            p,
            [0.32, y, 0.44],
            [0.38, y * 1.1, 0.16],
            0.085,
            0.05,
            c,
            Mat::Hair,
        );
    }
    // and flowers: all the way up it, and some that have been bitten
    for d in [-1.0f32, 1.0] {
        for j in 0..11 {
            let t = 0.12 + j as f32 * 0.08;
            let y = d * (0.44 + 0.24 * (t * PI * 0.9).sin() - 0.36 * t * t);
            let q = [-0.14 + 0.1 * (t * PI).sin(), y, 0.16 + 1.62 * t];
            ball(p, q, 0.058, [0x4c8c38ff, 0x3c7430ff][j % 2], Mat::Leaf);
            if (j * 3 + (d > 0.0) as usize) % 7 != 2 {
                ball(
                    p,
                    add(q, [0.06, 0.0, 0.02]),
                    0.056,
                    PETALS[(j * 2 + (d > 0.0) as usize) % 5],
                    M,
                );
                ball(p, add(q, [0.115, 0.0, 0.03]), 0.022, 0xf8e078ff, M);
            }
        }
    }
}

fn shields(p: &mut P) {
    for y in [-1.1f32, 1.1] {
        pr(p, [0.0, y, 0.0], [0.0, y, 1.86], 0.055, 0.045, PLANK[1], W);
        for j in 0..5 {
            let z = 0.4 + j as f32 * 0.3;
            pr(
                p,
                [0.0, y, z],
                [0.0, y, z + 0.1],
                0.062,
                0.062,
                0x9c2c20ff,
                M,
            );
        }
        ball(p, [0.0, y, 1.92], 0.09, IVORY[0], Mat::Bone);
        for d in [-1.0f32, 1.0] {
            pr(
                p,
                [0.0, y + d * 0.06, 1.94],
                [0.04, y + d * 0.2, 2.08],
                0.03,
                0.01,
                IVORY[1],
                Mat::Bone,
            );
        }
    }
    let rope = |y: f32| 1.78 - 0.3 * (1.0 - (y / 1.1) * (y / 1.1));
    for j in 0..16 {
        let (a, c) = (
            -1.1 + j as f32 * 2.2 / 16.0,
            -1.1 + (j + 1) as f32 * 2.2 / 16.0,
        );
        pr(
            p,
            [0.0, a, rope(a)],
            [0.0, c, rope(c)],
            0.02,
            0.02,
            0xb89868ff,
            M,
        );
    }
    // four shields, and a lamp of horn between each two
    for (n, y) in [-0.8f32, -0.27, 0.27, 0.8].into_iter().enumerate() {
        let (z, r) = (rope(y) - 0.33, 0.27);
        let (c, d) = [
            (0xa83028ff, 0xe8d8b0ff),
            (0x2c5c70ff, 0xe0a838ff),
            (0xe0b040ff, 0x7c2820ff),
            (0x3c6c40ff, 0xe8d8b0ff),
        ][n];
        pr(
            p,
            [0.0, y, rope(y)],
            [0.0, y, z + r],
            0.014,
            0.014,
            0xb89868ff,
            M,
        );
        // (quartered: a disc of short strokes)
        for j in 0..16 {
            let a = j as f32 / 16.0 * TAU;
            let q = |k: f32| [0.02, y + a.cos() * r * k, z + a.sin() * r * k];
            pr(
                p,
                q(0.16),
                q(0.94),
                0.028,
                0.048,
                if (j / 4) % 2 == 0 { c } else { d },
                W,
            );
        }
        for j in 0..18 {
            let q = |j: usize| {
                let a = j as f32 / 18.0 * TAU;
                [0.02, y + a.cos() * r, z + a.sin() * r]
            };
            pr(p, q(j), q(j + 1), 0.026, 0.026, 0x8c9098ff, I);
        }
        ball(p, [0.07, y, z], 0.07, 0xb0b4b8ff, I);
        // where it has been hit
        pr(
            p,
            [0.075, y - 0.13, z + 0.1],
            [0.075, y - 0.03, z + 0.15],
            0.014,
            0.008,
            0x281c18ff,
            M,
        );
    }
    for y in [-0.535f32, 0.0, 0.535] {
        let z = rope(y) - 0.12;
        pr(p, [0.0, y, z + 0.1], [0.0, y, z], 0.02, 0.05, 0x5c4028ff, I);
        ball(p, [0.0, y, z - 0.04], 0.075, 0xff9c38ff, Mat::Glow);
        ball(p, [0.05, y, z - 0.03], 0.04, 0xffe890ff, Mat::Glow);
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    match kind.checked_sub(P_REVEL) {
        Some(0) => table(p, b),
        Some(1) => casks(p, b),
        Some(2) => chair(p, b),
        Some(3) => shields(p),
        _ => return false,
    }
    true
}
