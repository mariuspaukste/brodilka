//! Hrimland's things (`world/norse.rs`): ships, halls, stones and beasts. In
//! tiles, facing +x; a longship is laid in lengths of a tile, its bow to +x.
use super::china::{arc, ball, bx, chain, pr, B, P};
use super::fetes::ring;
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const G: Mat = Mat::Glow;
const S: Mat = Mat::Stone;
const HALF: f32 = 0.7072;
const OAK: [u32; 3] = [0x7a5230ff, 0x68442aff, 0x8a6038ff];
const DARK: u32 = 0x3e2a1cff;
const SNOW: u32 = 0xeaf0faff;
const GILT: u32 = 0xd8a83cff;
const ROCK: [u32; 3] = [0x6c7078ff, 0x80848cff, 0x585c64ff];
const PAINT: [(u32, u32); 4] = [
    (0xb02c28ff, 0xe8dcc0ff),
    (0x28486cff, 0xe8c850ff),
    (0xe0d4b8ff, 0x2c2c30ff),
    (0x3c6440ff, 0xe8dcc0ff),
];

/// A round shield, its face to +y (or -y).
fn shield(p: &mut P, [x, y, z]: V3, r: f32, side: f32, n: usize) {
    let (a, b) = PAINT[n % 4];
    pr(p, [x, y, z], [x, y + side * 0.03, z], r, r, a, M);
    for j in 0..4 {
        let t = j as f32 / 4.0 * TAU + 0.4;
        ball(
            p,
            [
                x + t.cos() * r * 0.55,
                y + side * 0.04,
                z + t.sin() * r * 0.55,
            ],
            r * 0.34,
            b,
            M,
        );
    }
    ball(p, [x, y + side * 0.07, z], r * 0.3, 0xa8acb4ff, Mat::Metal);
}

/// The hull at `t` of the way to a pointed end: how wide, and how high its
/// foot and its rail are.
fn hull(t: f32) -> (f32, f32, f32) {
    let k = t * t;
    (0.5 * (1.0 - k * 0.92), 0.02 + k * 0.7, 0.5 + k * 0.85)
}
/// The strakes of a length, `end` which way it comes to a point (0: not).
fn strakes(p: &mut P, end: f32) {
    let n = 8;
    for side in [-1.0f32, 1.0] {
        for s in 0..5 {
            let v = s as f32 / 4.0;
            let line = arc(n, |u| {
                let x = -HALF + u * HALF * 2.0;
                let t = if end == 0.0 {
                    0.0
                } else {
                    ((x * end + HALF) / (HALF * 2.0)).clamp(0.0, 1.0)
                };
                let (b, lo, hi) = hull(t);
                let out = b * (0.45 + 0.55 * v.sqrt());
                [x, side * out, lo + (hi - lo) * v]
            });
            chain(p, &line, 0.075, 0.075, OAK[s % 3], W);
        }
    }
    // the keel, the deck
    if end == 0.0 {
        for j in 0..4 {
            let y = -0.3 + j as f32 * 0.2;
            pr(
                p,
                [-HALF, y, 0.16],
                [HALF, y, 0.16],
                0.1,
                0.1,
                OAK[(j + 1) % 3],
                W,
            );
        }
    } else {
        for j in 0..3 {
            let y = -0.2 + j as f32 * 0.2;
            pr(
                p,
                [-HALF * end, y, 0.16],
                [HALF * end * 0.2, y * 0.5, 0.3],
                0.1,
                0.08,
                OAK[(j + 1) % 3],
                W,
            );
        }
    }
}
fn stem(p: &mut P, end: f32, head: bool) {
    let neck = arc(12, |t| {
        let a = t * 1.9;
        [end * (0.42 + a.sin() * 0.34), 0.0, 0.5 + t * 1.5]
    });
    chain(p, &neck, 0.1, 0.065, OAK[1], W);
    for v in neck.iter().step_by(2) {
        ball(p, [v[0] - end * 0.05, 0.0, v[2]], 0.045, GILT, M);
    }
    let [x, _, z] = neck[11];
    if head {
        ball(p, [x, 0.0, z + 0.06], 0.13, OAK[2], W);
        pr(
            p,
            [x, 0.0, z + 0.08],
            [x + end * 0.32, 0.0, z + 0.04],
            0.1,
            0.06,
            OAK[2],
            W,
        );
        pr(
            p,
            [x + end * 0.04, 0.0, z - 0.06],
            [x + end * 0.28, 0.0, z - 0.1],
            0.05,
            0.03,
            OAK[2],
            W,
        );
        pr(
            p,
            [x + end * 0.2, 0.0, z - 0.02],
            [x + end * 0.4, 0.0, z - 0.08],
            0.025,
            0.012,
            0xc83030ff,
            M,
        );
        for y in [-1.0f32, 1.0] {
            ball(
                p,
                [x + end * 0.08, y * 0.1, z + 0.13],
                0.035,
                0xf0e0a0ff,
                Mat::Detail,
            );
            pr(
                p,
                [x - end * 0.04, y * 0.07, z + 0.16],
                [x - end * 0.22, y * 0.1, z + 0.34],
                0.04,
                0.012,
                GILT,
                M,
            );
        }
    } else {
        // the tail, curled over
        let tail = arc(10, |t| {
            let a = t * 4.6;
            let r = 0.2 * (1.0 - t * 0.7);
            [x - end * (0.18 - a.cos() * r), 0.0, z + 0.08 + a.sin() * r]
        });
        chain(p, &tail, 0.06, 0.03, OAK[2], W);
        ball(p, tail[9], 0.05, GILT, M);
    }
}
fn rail(p: &mut P, n: usize) {
    for side in [-1.0f32, 1.0] {
        for j in 0..3 {
            let x = -0.47 + j as f32 * 0.47;
            shield(p, [x, side * 0.55, 0.5], 0.2, side, j + n);
            // an oar, laid out through its port
            pr(
                p,
                [x + 0.12, side * 0.3, 0.62],
                [x - 0.1, side * 1.2, 0.06],
                0.025,
                0.025,
                0xb89058ff,
                W,
            );
            pr(
                p,
                [x - 0.1, side * 1.2, 0.06],
                [x - 0.13, side * 1.36, 0.0],
                0.05,
                0.05,
                0xb89058ff,
                W,
            );
        }
    }
}

fn runes(p: &mut P, ship: bool) {
    let c = |j: usize| ROCK[j % 3];
    for j in 0..5 {
        let z = j as f32 * 0.36;
        let r = [0.34f32, 0.36, 0.33, 0.28, 0.18][j];
        pr(
            p,
            [0.0, -r, z + 0.18],
            [0.0, r, z + 0.18],
            0.2,
            0.2,
            c(j),
            S,
        );
    }
    for j in 0..7 {
        let a = j as f32 / 7.0 * TAU;
        ball(p, [a.cos() * 0.3, a.sin() * 0.5, 0.05], 0.13, c(j), S);
        ball(p, [a.cos() * 0.26, a.sin() * 0.44, 0.14], 0.07, SNOW, M);
    }
    ball(p, [0.0, 0.02, 1.72], 0.13, SNOW, M);
    const RED: u32 = 0xd85838ff;
    if ship {
        let keel = arc(9, |t| {
            let u = t * 2.0 - 1.0;
            [0.2, u * 0.27, 0.92 + u * u * 0.16]
        });
        chain(p, &keel, 0.03, 0.03, RED, M);
        pr(p, [0.2, 0.0, 0.92], [0.2, 0.0, 1.34], 0.02, 0.02, RED, M);
        pr(p, [0.2, -0.16, 1.3], [0.2, 0.16, 1.3], 0.02, 0.02, RED, M);
        pr(
            p,
            [0.2, 0.0, 1.16],
            [0.2, 0.0, 1.24],
            0.11,
            0.13,
            0xb87058ff,
            M,
        );
    } else {
        // a serpent round the edge, and the words along its back
        let worm = arc(24, |t| {
            let a = 0.6 + t * (TAU - 1.0);
            [0.2, a.sin() * 0.26, 0.92 - a.cos() * 0.56]
        });
        chain(p, &worm, 0.034, 0.034, RED, M);
        for j in 0..4 {
            let z = 0.6 + j as f32 * 0.2;
            pr(
                p,
                [0.21, -0.07, z],
                [0.21, -0.07, z + 0.13],
                0.018,
                0.018,
                RED,
                M,
            );
            pr(
                p,
                [0.21, -0.07, z + 0.11],
                [0.21, 0.06, z + 0.04],
                0.018,
                0.018,
                RED,
                M,
            );
            if j % 2 == 0 {
                pr(
                    p,
                    [0.21, 0.09, z],
                    [0.21, 0.09, z + 0.13],
                    0.018,
                    0.018,
                    RED,
                    M,
                );
            }
        }
    }
}

/// A tile of a longhouse's wall: upright timbers on a turf foot, a carved
/// band under the eave, and shields hung on it, or a bundle of something.
fn wall(p: &mut P, b: &mut B, k: usize) {
    for j in 0..9 {
        let y = -HALF + (j as f32 + 0.5) * HALF / 4.5;
        pr(
            p,
            [0.0, y, 0.0],
            [0.0, y, 1.24],
            0.085,
            0.08,
            [OAK[1], DARK, 0x563a24ff][j % 3],
            W,
        );
    }
    for j in 0..8 {
        let y = -HALF + (j as f32 + 0.5) * HALF / 4.0;
        ball(p, [0.08, y, 0.04], 0.12, [0x5c5044ff, 0x6c6054ff][j % 2], S);
        ball(p, [0.12, y, 0.13], 0.06, SNOW, M);
    }
    bx(b, [0.08, 0.0, 1.16], [0.03, HALF, 0.07], 0.0, OAK[0], W);
    for j in 0..7 {
        let y = -HALF + (j as f32 + 0.5) * HALF / 3.5;
        ball(
            p,
            [0.12, y, 1.16 + if j % 2 == 0 { 0.02 } else { -0.02 }],
            0.04,
            GILT,
            M,
        );
    }
    if k == 0 {
        for (j, y) in [-0.36f32, 0.34].into_iter().enumerate() {
            let (a, c) = PAINT[j * 2 + 1];
            pr(p, [0.1, y, 0.7], [0.15, y, 0.7], 0.24, 0.24, a, M);
            for q in 0..4 {
                let t = q as f32 / 4.0 * TAU + 0.8;
                ball(
                    p,
                    [0.17, y + t.cos() * 0.13, 0.7 + t.sin() * 0.13],
                    0.075,
                    c,
                    M,
                );
            }
            ball(p, [0.21, y, 0.7], 0.07, 0xa8acb4ff, Mat::Metal);
        }
    }
}

fn floe(p: &mut P, k: usize) {
    let (n, wide) = [(9, 0.5f32), (7, 0.36)][k];
    for j in 0..n {
        let a = j as f32 * 2.4;
        let r = wide * (j as f32 / n as f32).sqrt();
        pr(
            p,
            [a.cos() * r, a.sin() * r, 0.0],
            [a.cos() * r, a.sin() * r, 0.05],
            0.2,
            0.18,
            0x9cc4dcff,
            M,
        );
        ball(
            p,
            [a.cos() * r * 0.94, a.sin() * r * 0.94, 0.05],
            0.13,
            SNOW,
            M,
        );
    }
}

fn pine(p: &mut P, k: usize) {
    pr(
        p,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.9],
        0.1,
        0.08,
        0x5a4030ff,
        W,
    );
    let tiers: &[(f32, f32)] = if k == 0 {
        &[
            (0.7, 0.78),
            (1.2, 0.66),
            (1.7, 0.53),
            (2.2, 0.4),
            (2.7, 0.27),
            (3.15, 0.15),
        ]
    } else {
        &[
            (0.5, 0.62),
            (0.95, 0.5),
            (1.4, 0.38),
            (1.85, 0.25),
            (2.25, 0.14),
        ]
    };
    for (n, &(z, r)) in tiers.iter().enumerate() {
        let m = 13 - n * 3 / 2;
        for j in 0..m {
            let a = (j as f32 + n as f32 * 0.5) / m as f32 * TAU;
            let (x, y) = (a.cos(), a.sin());
            let c = [0x20443aff, 0x2a5446ff, 0x1a3830ff][(j + n) % 3];
            pr(
                p,
                [x * r * 0.15, y * r * 0.15, z + 0.55],
                [x * r, y * r, z],
                0.1,
                0.075,
                c,
                Mat::Leaf,
            );
            if (j * 5 + n) % 7 < 5 {
                pr(
                    p,
                    [x * r * 0.5, y * r * 0.5, z + 0.36],
                    [x * r * 0.96, y * r * 0.96, z + 0.09],
                    0.06,
                    0.085,
                    SNOW,
                    M,
                );
            }
        }
    }
    let top = tiers[tiers.len() - 1].0 + 0.6;
    ball(p, [0.0, 0.0, top], 0.06, SNOW, M);
}

fn birch(p: &mut P) {
    const BARK: u32 = 0xe4e0dcff;
    pr(p, [0.0, 0.0, 0.0], [0.05, 0.02, 1.5], 0.09, 0.06, BARK, M);
    for z in [0.3f32, 0.62, 0.9, 1.2] {
        ball(p, [0.07, 0.03, z], 0.035, 0x34302eff, M);
    }
    for j in 0..13 {
        let a = j as f32 * 2.4;
        let z = 0.9 + j as f32 * 0.13;
        let out = 0.62 - j as f32 * 0.03;
        let tip = [a.cos() * out, a.sin() * out, z + 0.5];
        pr(
            p,
            [0.04, 0.02, z.min(1.5)],
            tip,
            0.035,
            0.012,
            0xb8b0a8ff,
            M,
        );
        pr(
            p,
            tip,
            [tip[0] * 1.2, tip[1] * 1.2, tip[2] - 0.2],
            0.014,
            0.008,
            0x6c5c54ff,
            M,
        );
        ball(p, [tip[0] * 0.8, tip[1] * 0.8, tip[2]], 0.045, SNOW, M);
    }
}

fn reindeer(p: &mut P, lying: bool) {
    let (c, d, w) = (0x8a7460ff, 0x64503fff, 0xe0d8ccff);
    let up = if lying { -0.42 } else { 0.0 };
    if !lying {
        for (x, y) in [
            (-0.34f32, -0.12f32),
            (-0.34, 0.12),
            (0.28, -0.12),
            (0.28, 0.12),
        ] {
            pr(p, [x, y, 0.62], [x + 0.02, y, 0.05], 0.065, 0.035, d, M);
        }
    } else {
        for y in [-0.2f32, 0.2] {
            pr(p, [-0.3, y, 0.1], [0.0, y * 1.2, 0.05], 0.07, 0.04, d, M);
            pr(p, [0.26, y, 0.12], [0.5, y, 0.05], 0.06, 0.04, d, M);
        }
    }
    pr(
        p,
        [-0.36, 0.0, 0.74 + up],
        [0.28, 0.0, 0.78 + up],
        0.2,
        0.2,
        c,
        M,
    );
    pr(
        p,
        [0.26, 0.0, 0.84 + up],
        [0.52, 0.0, 1.14 + up],
        0.15,
        0.1,
        w,
        M,
    );
    pr(
        p,
        [0.52, 0.0, 1.2 + up],
        [0.78, 0.0, 1.1 + up],
        0.1,
        0.055,
        c,
        M,
    );
    ball(p, [0.82, 0.0, 1.09 + up], 0.04, 0x2c2420ff, M);
    ball(p, [-0.56, 0.0, 0.84 + up], 0.07, w, M);
    for y in [-1.0f32, 1.0] {
        ball(
            p,
            [0.6, y * 0.08, 1.24 + up],
            0.022,
            0x181414ff,
            Mat::Detail,
        );
        pr(
            p,
            [0.48, y * 0.09, 1.26 + up],
            [0.4, y * 0.2, 1.28 + up],
            0.03,
            0.015,
            c,
            M,
        );
        // antlers, back and up and over
        let beam = arc(8, |t| {
            [
                0.5 - (t * PI).sin() * 0.26,
                y * (0.07 + t * 0.26),
                1.28 + up + t * 0.68,
            ]
        });
        chain(p, &beam, 0.032, 0.02, 0xc8b490ff, M);
        for j in [3usize, 5, 7] {
            let v = beam[j];
            pr(
                p,
                v,
                [v[0] + 0.16, v[1], v[2] + 0.12],
                0.02,
                0.01,
                0xc8b490ff,
                M,
            );
        }
        pr(
            p,
            beam[1],
            [beam[1][0] + 0.22, beam[1][1], beam[1][2] + 0.05],
            0.02,
            0.012,
            0xc8b490ff,
            M,
        );
    }
}

fn beast(p: &mut P, walrus: bool) {
    let (c, d, r) = if walrus {
        (0x9a6a50ff, 0x7c5240ff, 0.3f32)
    } else {
        (0x7c8894ff, 0x5c6670ff, 0.17)
    };
    let l = if walrus { 0.6 } else { 0.42 };
    pr(
        p,
        [-l, 0.0, r * 0.7],
        [l * 0.3, 0.0, r * 1.1],
        r * 0.55,
        r,
        c,
        M,
    );
    pr(
        p,
        [l * 0.3, 0.0, r * 1.1],
        [l * 0.75, 0.0, r * 1.9],
        r,
        r * 0.66,
        c,
        M,
    );
    ball(p, [l * 0.9, 0.0, r * 2.05], r * 0.56, c, M);
    for y in [-1.0f32, 1.0] {
        pr(
            p,
            [l * 0.35, y * r * 0.8, r * 0.7],
            [l * 0.6, y * r * 1.7, 0.04],
            r * 0.3,
            r * 0.2,
            d,
            M,
        );
        pr(
            p,
            [-l, 0.0, r * 0.4],
            [-l * 1.35, y * r * 0.8, 0.05],
            r * 0.25,
            r * 0.16,
            d,
            M,
        );
        ball(
            p,
            [l * 0.9 + r * 0.42, y * r * 0.28, r * 2.25],
            r * 0.11,
            0x141418ff,
            Mat::Detail,
        );
        if walrus {
            ball(p, [l + r * 0.4, y * 0.07, r * 1.85], 0.085, 0xb88a70ff, M);
            pr(
                p,
                [l + r * 0.44, y * 0.08, r * 1.75],
                [l + r * 0.42, y * 0.1, r * 0.75],
                0.03,
                0.014,
                0xf4ecdcff,
                M,
            );
        } else {
            ball(p, [-l * 0.2, y * r * 0.6, r * 1.5], 0.04, d, M);
        }
    }
    if !walrus {
        ball(p, [l * 0.9 + r * 0.55, 0.0, r * 1.98], 0.035, 0x22262cff, M);
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    let Some(k) = kind.checked_sub(P_NORSE).filter(|k| *k < N_NORSE) else {
        return false;
    };
    match k {
        0 => {
            strakes(p, 1.0);
            stem(p, 1.0, true);
        }
        1 => {
            strakes(p, 0.0);
            rail(p, 0);
            bx(b, [0.0, 0.0, 0.4], [0.07, 0.42, 0.025], 0.0, OAK[2], W);
        }
        2 => {
            strakes(p, 0.0);
            rail(p, 2);
            pr(p, [0.0, 0.0, 0.1], [0.0, 0.0, 3.9], 0.075, 0.05, OAK[0], W);
            pr(
                p,
                [0.0, -1.1, 3.2],
                [0.0, 1.1, 3.2],
                0.045,
                0.045,
                OAK[1],
                W,
            );
            // the sail, furled along its yard
            for j in 0..12 {
                let y = -1.0 + j as f32 * 0.182;
                let c = [0xb83430ff, 0xe8dcc4ff][j % 2];
                pr(
                    p,
                    [0.03, y, 3.06],
                    [0.03, y + 0.18, 3.06],
                    0.13,
                    0.13,
                    c,
                    Mat::Cloth,
                );
            }
            for y in [-0.5f32, 0.5] {
                pr(
                    p,
                    [0.0, 0.0, 3.8],
                    [-0.5, y, 0.5],
                    0.012,
                    0.012,
                    0xb8a078ff,
                    M,
                );
                pr(
                    p,
                    [0.0, 0.0, 3.8],
                    [0.6, y, 0.5],
                    0.012,
                    0.012,
                    0xb8a078ff,
                    M,
                );
            }
            pr(
                p,
                [0.0, 0.0, 3.9],
                [-0.3, 0.0, 4.0],
                0.05,
                0.02,
                GILT,
                Mat::Metal,
            );
        }
        3 => {
            strakes(p, -1.0);
            stem(p, -1.0, false);
            pr(
                p,
                [-0.1, 0.5, 1.0],
                [-0.28, 0.66, 0.02],
                0.05,
                0.1,
                OAK[2],
                W,
            );
        }
        // stockfish, in rows on a rack
        4 => {
            for y in [-0.62f32, 0.62] {
                pr(p, [-0.36, y, 0.0], [0.0, y, 1.6], 0.045, 0.04, OAK[1], W);
                pr(p, [0.36, y, 0.0], [0.0, y, 1.6], 0.045, 0.04, OAK[1], W);
            }
            for (x, z) in [(0.0f32, 1.56f32), (-0.2, 0.84), (0.2, 0.84)] {
                pr(p, [x, -0.74, z], [x, 0.74, z], 0.035, 0.035, OAK[0], W);
                for j in 0..7 {
                    let y = -0.57 + j as f32 * 0.19;
                    let c = [0xc8b490ff, 0xb8a078ff, 0xd8c8a8ff][j % 3];
                    pr(
                        p,
                        [x, y, z - 0.03],
                        [x + 0.02, y, z - 0.34],
                        0.03,
                        0.065,
                        c,
                        M,
                    );
                    pr(
                        p,
                        [x + 0.02, y, z - 0.34],
                        [x, y, z - 0.5],
                        0.065,
                        0.012,
                        c,
                        M,
                    );
                }
            }
        }
        5 | 6 => runes(p, k == 6),
        // a post by a door: knots all the way up, and a beast at the top
        7 => {
            pr(p, [0.0, 0.0, 0.0], [0.0, 0.0, 1.7], 0.12, 0.1, OAK[1], W);
            for j in 0..16 {
                let z = 0.12 + j as f32 * 0.1;
                let a = j as f32 * 0.8;
                for s in [0.0f32, PI] {
                    ball(
                        p,
                        [(a + s).cos() * 0.12, (a + s).sin() * 0.12, z],
                        0.045,
                        [GILT, 0xb03028ff][(s > 0.0) as usize],
                        M,
                    );
                }
            }
            ball(p, [0.0, 0.0, 1.8], 0.16, OAK[2], W);
            pr(
                p,
                [0.04, 0.0, 1.84],
                [0.38, 0.0, 1.78],
                0.12,
                0.07,
                OAK[2],
                W,
            );
            pr(
                p,
                [0.06, 0.0, 1.68],
                [0.32, 0.0, 1.62],
                0.05,
                0.03,
                OAK[2],
                W,
            );
            for y in [-1.0f32, 1.0] {
                ball(p, [0.12, y * 0.12, 1.9], 0.04, 0xf0e0a0ff, Mat::Detail);
                pr(
                    p,
                    [-0.04, y * 0.09, 1.92],
                    [-0.2, y * 0.16, 2.14],
                    0.045,
                    0.012,
                    GILT,
                    M,
                );
            }
        }
        8 | 9 => wall(p, b, k - 8),
        // the jaws of a whale, for an arch
        10 => {
            for y in [-1.0f32, 1.0] {
                let rib = arc(14, |t| {
                    [
                        0.0,
                        y * (0.66 - (t * PI / 2.0).sin().powi(3) * 0.6),
                        t * 2.5,
                    ]
                });
                chain(p, &rib, 0.12, 0.055, 0xe8e0ccff, Mat::Bone);
                ball(p, [0.0, y * 0.66, 0.06], 0.17, ROCK[0], S);
                ball(p, [0.1, y * 0.6, 0.16], 0.08, SNOW, M);
            }
        }
        11 => {
            for j in 0..3 {
                let a = j as f32 / 3.0 * TAU;
                pr(
                    p,
                    [a.cos() * 0.3, a.sin() * 0.3, 0.0],
                    [a.cos() * 0.12, a.sin() * 0.12, 0.7],
                    0.03,
                    0.03,
                    0x3c3c44ff,
                    Mat::Metal,
                );
            }
            for j in 0..10 {
                let a = j as f32 / 10.0 * TAU;
                pr(
                    p,
                    [a.cos() * 0.12, a.sin() * 0.12, 0.66],
                    [a.cos() * 0.27, a.sin() * 0.27, 1.0],
                    0.022,
                    0.022,
                    0x44444cff,
                    Mat::Metal,
                );
            }
            ring(p, 18, 0.27, 1.0, 0.03, &[0x54545cff], Mat::Metal);
            for (r, z, c) in [
                (0.2f32, 0.86f32, 0xf07020ff_u32),
                (0.17, 1.02, 0xf8a030ff),
                (0.11, 1.18, 0xffd860ff),
                (0.05, 1.34, 0xfff0b0ff),
            ] {
                ball(p, [0.0, 0.0, z], r, c, G);
            }
        }
        // a sledge, and what the winter's hunting came to
        12 => {
            for y in [-0.3f32, 0.3] {
                pr(p, [-0.66, y, 0.06], [0.6, y, 0.06], 0.05, 0.05, OAK[1], W);
                pr(p, [0.6, y, 0.06], [0.84, y, 0.34], 0.05, 0.035, OAK[1], W);
            }
            bx(b, [-0.05, 0.0, 0.24], [0.62, 0.34, 0.03], 0.0, OAK[2], W);
            for (j, c) in [
                0x8a6a4cff_u32,
                0xe4e0d8ff,
                0x5c4434ff,
                0xb08a5cff,
                0xd8d0c4ff,
            ]
            .into_iter()
            .enumerate()
            {
                let z = 0.34 + j as f32 * 0.09;
                pr(
                    p,
                    [-0.5 + j as f32 * 0.03, 0.0, z],
                    [0.4 - j as f32 * 0.05, 0.0, z],
                    0.24 - j as f32 * 0.02,
                    0.22,
                    c,
                    Mat::Hair,
                );
            }
            pr(
                p,
                [0.0, -0.3, 0.3],
                [0.0, 0.0, 0.86],
                0.02,
                0.02,
                0xc8b088ff,
                M,
            );
            pr(
                p,
                [0.0, 0.0, 0.86],
                [0.0, 0.3, 0.3],
                0.02,
                0.02,
                0xc8b088ff,
                M,
            );
        }
        // ribs on the stocks: a ship that is going to be
        13 => {
            pr(
                p,
                [-HALF, 0.0, 0.36],
                [HALF, 0.0, 0.36],
                0.07,
                0.07,
                OAK[0],
                W,
            );
            for x in [-0.4f32, 0.4] {
                bx(b, [x, 0.0, 0.14], [0.09, 0.26, 0.14], 0.0, DARK, W);
            }
            for j in 0..4 {
                let x = -0.53 + j as f32 * 0.35;
                let rib = arc(9, |t| {
                    let a = (t - 0.5) * 2.5;
                    [x, a.sin() * 0.56, 0.9 - a.cos() * 0.54]
                });
                chain(p, &rib, 0.045, 0.04, OAK[2], W);
            }
            for (y, z) in [(0.3f32, 0.46f32), (-0.3, 0.46), (0.46, 0.62), (-0.46, 0.62)] {
                pr(p, [-HALF, y, z], [HALF, y, z], 0.06, 0.06, OAK[1], W);
            }
        }
        // nets hung up, and their floats
        14 => {
            for y in [-0.6f32, 0.6] {
                pr(p, [0.0, y, 0.0], [0.0, y, 1.2], 0.04, 0.035, OAK[1], W);
            }
            for j in 0..6 {
                let y = -0.6 + j as f32 * 0.24;
                let sag = |y: f32| 1.1 - 0.16 * (1.0 - (y / 0.6).powi(2));
                for q in 0..4 {
                    let z = sag(y) - q as f32 * 0.2;
                    if j < 5 {
                        pr(
                            p,
                            [0.02, y, z],
                            [0.02, y + 0.24, z - 0.2],
                            0.013,
                            0.013,
                            0x9c8c6cff,
                            M,
                        );
                        pr(
                            p,
                            [0.02, y + 0.24, z],
                            [0.02, y, z - 0.2],
                            0.013,
                            0.013,
                            0x9c8c6cff,
                            M,
                        );
                    }
                }
                ball(
                    p,
                    [0.04, y, sag(y)],
                    0.06,
                    [0xc89858ff, 0xd8683cff][j % 2],
                    W,
                );
            }
        }
        15 | 16 => floe(p, k - 15),
        17 => {
            floe(p, 0);
            let mut q: P = vec![];
            beast(&mut q, false);
            for q in &mut q {
                q.a[2] += 0.12;
                q.b[2] += 0.12;
            }
            p.append(&mut q);
        }
        18 | 19 => pine(p, k - 18),
        20 => birch(p),
        21 | 22 => reindeer(p, k == 22),
        23 => beast(p, true),
        // steam, over a spring that is hot
        24..=27 => {
            let f = (k - 24) as f32 / 4.0;
            for j in 0..7 {
                let u = ((j as f32 / 7.0) + f * 0.5).fract();
                let a = j as f32 * 2.4 + u * 1.4;
                let r = 0.1 + u * 0.22;
                let c = [0xe8f0f8ff, 0xd8e4f0ff][j % 2];
                ball(
                    p,
                    [
                        a.cos() * 0.26 * (0.5 + u),
                        a.sin() * 0.26 * (0.5 + u),
                        0.08 + u * 1.3,
                    ],
                    r * (1.0 - u * 0.5),
                    c,
                    M,
                );
            }
        }
        // the raven, on her pole
        28 => {
            pr(p, [0.0, 0.0, 0.0], [0.0, 0.0, 2.6], 0.045, 0.035, OAK[1], W);
            pr(
                p,
                [0.0, -0.05, 2.45],
                [0.0, 0.7, 2.45],
                0.025,
                0.025,
                OAK[0],
                W,
            );
            for j in 0..7 {
                let y = 0.06 + j as f32 * 0.1;
                let low = 1.55 + j as f32 * 0.09;
                pr(
                    p,
                    [0.0, y, 2.4],
                    [0.03 * (j as f32).sin(), y, low],
                    0.055,
                    0.05,
                    0xb02c28ff,
                    Mat::Cloth,
                );
            }
            for x in [-0.07f32, 0.07] {
                pr(
                    p,
                    [x, 0.22, 2.0],
                    [x, 0.44, 2.12],
                    0.07,
                    0.04,
                    0x18181cff,
                    M,
                );
                pr(
                    p,
                    [x, 0.3, 2.06],
                    [x, 0.24, 2.3],
                    0.05,
                    0.014,
                    0x18181cff,
                    M,
                );
                pr(p, [x, 0.2, 2.0], [x, 0.1, 1.94], 0.04, 0.02, 0x18181cff, M);
            }
            ball(p, [0.0, 0.0, 2.66], 0.07, GILT, Mat::Metal);
        }
        // the high seat: carved posts, furs
        29 => {
            bx(b, [0.0, 0.0, 0.08], [0.46, 0.6, 0.08], 0.0, DARK, W);
            bx(b, [0.04, 0.0, 0.42], [0.3, 0.42, 0.26], 0.0, OAK[1], W);
            bx(b, [-0.28, 0.0, 1.0], [0.05, 0.42, 0.5], 0.0, OAK[0], W);
            pr(
                p,
                [0.06, -0.3, 0.72],
                [0.06, 0.3, 0.72],
                0.14,
                0.14,
                0xd8d0c4ff,
                Mat::Hair,
            );
            pr(
                p,
                [-0.2, 0.0, 1.3],
                [-0.08, 0.0, 0.8],
                0.2,
                0.2,
                0x6c5442ff,
                Mat::Hair,
            );
            for y in [-0.46f32, 0.46] {
                pr(p, [-0.28, y, 0.1], [-0.28, y, 1.9], 0.075, 0.065, OAK[2], W);
                pr(p, [0.3, y, 0.1], [0.3, y, 0.86], 0.06, 0.055, OAK[2], W);
                pr(p, [-0.28, y, 0.84], [0.32, y, 0.84], 0.05, 0.05, OAK[2], W);
                ball(p, [0.34, y, 0.92], 0.08, GILT, M);
                pr(p, [-0.28, y, 1.94], [0.0, y, 2.02], 0.09, 0.045, OAK[2], W);
                pr(p, [-0.3, y, 2.0], [-0.42, y, 2.2], 0.045, 0.012, GILT, M);
            }
        }
        // the long fire down the middle of a hall
        30 => {
            for j in 0..12 {
                let a = j as f32 / 12.0 * TAU;
                ball(
                    p,
                    [a.cos() * 0.6, a.sin() * 0.36, 0.05],
                    0.1,
                    ROCK[j % 3],
                    S,
                );
            }
            for j in 0..5 {
                let x = -0.4 + j as f32 * 0.2;
                pr(
                    p,
                    [x, -0.24, 0.1],
                    [x + 0.12, 0.24, 0.14],
                    0.06,
                    0.05,
                    DARK,
                    W,
                );
                let h = 0.24 + ((j * 3) % 4) as f32 * 0.08;
                pr(
                    p,
                    [x, 0.0, 0.12],
                    [x, 0.03, h + 0.1],
                    0.12,
                    0.05,
                    0xf07820ff,
                    G,
                );
                pr(
                    p,
                    [x + 0.02, 0.0, 0.16],
                    [x, 0.0, h + 0.3],
                    0.07,
                    0.012,
                    0xffd058ff,
                    G,
                );
            }
        }
        // a table, and the horns upon it
        _ => {
            bx(b, [0.0, 0.0, 0.56], [0.3, HALF, 0.04], 0.0, OAK[2], W);
            for y in [-0.5f32, 0.5] {
                bx(b, [0.0, y, 0.27], [0.22, 0.05, 0.27], 0.0, OAK[1], W);
            }
            for (y, x) in [(-0.45f32, 0.1f32), (0.0, -0.1), (0.42, 0.12)] {
                let horn = arc(6, |t| {
                    [x + t * 0.16, y + (t * 2.0).sin() * 0.1, 0.64 + t * t * 0.12]
                });
                chain(p, &horn, 0.022, 0.06, 0xd8c8a0ff, Mat::Bone);
                ball(p, horn[5], 0.062, GILT, Mat::Metal);
            }
            ball(p, [-0.05, -0.24, 0.66], 0.12, 0xa05c30ff, M);
            ball(p, [0.06, 0.2, 0.63], 0.09, 0xc89850ff, M);
            pr(
                p,
                [0.0, 0.58, 0.6],
                [0.0, 0.58, 0.84],
                0.08,
                0.07,
                OAK[1],
                W,
            );
        }
    }
    true
}
