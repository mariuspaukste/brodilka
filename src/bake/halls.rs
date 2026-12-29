//! What a council does, as it is to be seen in the street (`game/halls.rs`):
//! the banners of the four houses, what stands at a shut gate, and what a fever
//! brings out. In tiles, facing +x.
use super::china::{ball, bx, chain, pr, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const I: Mat = Mat::Metal;
const C: Mat = Mat::Cloth;
const G: Mat = Mat::Glow;
const GILT: u32 = 0xe8b440ff;
const POLE: u32 = 0x5c3c24ff;
const IRON: u32 = 0x54565eff;

/// How far out the cloth hangs, so far along it: it is never quite flat.
fn wave(y: f32, z: f32) -> f32 {
    0.05 + (y * 5.0 + z * 2.2).sin() * 0.035
}
/// A pole, a bar, and a cloth with a border and two tails.
fn banner(p: &mut P, b: &mut B, cloth: [u32; 2], edge: u32) {
    pr(p, [0.0, 0.0, 0.0], [0.0, 0.0, 2.5], 0.045, 0.035, POLE, W);
    bx(
        b,
        [0.0, 0.0, 0.05],
        [0.2, 0.2, 0.05],
        0.0,
        0x6c6a66ff,
        Mat::Stone,
    );
    pr(
        p,
        [0.0, -0.5, 2.36],
        [0.0, 0.5, 2.36],
        0.032,
        0.032,
        POLE,
        W,
    );
    for y in [-0.5f32, 0.5] {
        ball(p, [0.0, y, 2.36], 0.055, GILT, I);
    }
    pr(p, [0.0, 0.0, 2.48], [0.0, 0.0, 2.72], 0.05, 0.006, GILT, I);
    let n = 12;
    for k in 0..n {
        let y = -0.42 + (k as f32 + 0.5) / n as f32 * 0.84;
        // (the tails: longest at either side)
        let low = 1.06 - 0.24 * (y.abs() / 0.42);
        let rows = 7;
        for r in 0..rows {
            let (z1, z0) = (
                2.32 - (2.32 - low) * r as f32 / rows as f32,
                2.32 - (2.32 - low) * (r + 1) as f32 / rows as f32,
            );
            let z = (z0 + z1) / 2.0;
            let c = if k == 0 || k == n - 1 || r == rows - 1 {
                edge
            } else {
                cloth[(wave(y, z) > 0.05) as usize]
            };
            bx(
                b,
                [wave(y, z), y, z],
                [0.014, 0.036, (z1 - z0) / 2.0 + 0.01],
                0.0,
                c,
                C,
            );
        }
    }
}
/// A stroke of what is sewn on it.
fn sewn(p: &mut P, a: (f32, f32), b: (f32, f32), r: f32, c: u32) {
    let x = |q: (f32, f32)| wave(q.0, q.1) + 0.04;
    pr(p, [x(a), a.0, a.1], [x(b), b.0, b.1], r, r, c, C);
}
/// A fire of herbs in an iron basket: more smoke than flame.
fn brazier(p: &mut P) {
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.4;
        pr(
            p,
            [a.cos() * 0.26, a.sin() * 0.26, 0.0],
            [a.cos() * 0.12, a.sin() * 0.12, 0.62],
            0.028,
            0.028,
            IRON,
            I,
        );
    }
    pr(p, [0.0, 0.0, 0.56], [0.0, 0.0, 0.76], 0.17, 0.27, IRON, I);
    for k in 0..9 {
        let a = k as f32 * 2.4;
        ball(
            p,
            [a.cos() * 0.15, a.sin() * 0.15, 0.8],
            0.07,
            [0xf08028ff, 0x3a2a20ff, 0xffc050ff][k % 3],
            if k % 3 == 1 { M } else { G },
        );
    }
    for k in 0..5 {
        let a = k as f32 * 1.9;
        pr(
            p,
            [a.cos() * 0.2, a.sin() * 0.2, 0.8],
            [a.cos() * 0.3, a.sin() * 0.3, 0.98],
            0.02,
            0.05,
            0x5c7a3cff,
            M,
        );
    }
    // (the smoke is drawn as it goes up: `render/fetes.rs`)
    for (x, y, h) in [
        (0.02f32, 0.03f32, 0.34f32),
        (-0.09, 0.06, 0.24),
        (0.07, -0.08, 0.26),
        (0.1, 0.09, 0.18),
    ] {
        pr(
            p,
            [x, y, 0.8],
            [x * 1.5, y * 1.5, 0.8 + h],
            0.085,
            0.01,
            [0xf8b840ff, 0xf07820ff][(h * 50.0) as usize % 2],
            G,
        );
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    let Some(k) = kind.checked_sub(P_HALLS).filter(|k| *k < N_HALLS) else {
        return false;
    };
    match k {
        // the Guild: a pair of scales, gold on purple
        0 => {
            banner(p, b, [0x5a2c6cff, 0x6a3880ff], GILT);
            sewn(p, (0.0, 1.38), (0.0, 2.1), 0.026, GILT);
            sewn(p, (-0.24, 2.0), (0.24, 2.0), 0.024, GILT);
            sewn(p, (-0.13, 1.37), (0.13, 1.37), 0.03, GILT);
            for s in [-0.24f32, 0.24] {
                sewn(p, (s, 2.0), (s - 0.09, 1.72), 0.012, GILT);
                sewn(p, (s, 2.0), (s + 0.09, 1.72), 0.012, GILT);
                sewn(p, (s - 0.1, 1.7), (s + 0.1, 1.7), 0.035, 0xf8d468ff);
            }
        }
        // the Commons: a sheaf, on green
        1 => {
            banner(p, b, [0x2e5c30ff, 0x3a6e3aff], 0xd8c078ff);
            for j in -3..=3i32 {
                let s = j as f32;
                sewn(
                    p,
                    (s * 0.022, 1.7),
                    (s * 0.075, 2.06 - s.abs() * 0.03),
                    0.016,
                    0xe0bc50ff,
                );
                sewn(
                    p,
                    (s * 0.075, 2.02 - s.abs() * 0.03),
                    (s * 0.086, 2.14 - s.abs() * 0.035),
                    0.034,
                    0xf4d870ff,
                );
                sewn(p, (s * 0.022, 1.68), (s * 0.05, 1.4), 0.015, 0xc89c3cff);
            }
            sewn(p, (-0.09, 1.69), (0.09, 1.69), 0.035, 0xb04028ff);
        }
        // the Shields: a black shield with a white bend, on red
        2 => {
            banner(p, b, [0xd02c24ff, 0xe84034ff], 0x1c1a20ff);
            for j in 0..9 {
                let t = j as f32 / 8.0;
                let wide = 0.19 * (1.0 - t.powi(3)).max(0.04);
                let z = 2.12 - t * 0.7;
                sewn(p, (-wide, z), (wide, z), 0.05, 0x1c1a20ff);
            }
            let x = 0.045;
            for (y0, z0, y1, z1) in [
                (-0.2f32, 2.06f32, 0.14f32, 1.66f32),
                (-0.2, 1.98, 0.1, 1.62),
            ] {
                pr(
                    p,
                    [wave(y0, z0) + 0.05 + x, y0, z0],
                    [wave(y1, z1) + 0.05 + x, y1, z1],
                    0.026,
                    0.026,
                    0xe8e4dcff,
                    C,
                );
            }
        }
        // the Healers: a candle, on white
        3 => {
            banner(p, b, [0xfff8e8ff, 0xffffffff], 0xd8b868ff);
            sewn(p, (0.0, 1.46), (0.0, 1.86), 0.075, 0x2464a4ff);
            sewn(p, (-0.18, 1.42), (0.18, 1.42), 0.035, 0x2c5c8cff);
            sewn(p, (0.0, 1.94), (0.0, 2.0), 0.055, 0xe88c28ff);
            sewn(p, (0.0, 2.0), (0.0, 2.12), 0.028, 0xf8c840ff);
            for j in 0..5 {
                let a = PI * (0.1 + j as f32 * 0.2);
                let at = |r: f32| (a.cos() * r, 1.98 + a.sin() * r);
                sewn(p, at(0.18), at(0.26), 0.014, 0xd8a030ff);
            }
        }
        // the pole at a shut gate, put up for whoever has been looked at
        4 => {
            bx(b, [0.0, 0.1, 0.45], [0.09, 0.09, 0.45], 0.0, POLE, W);
            bx(b, [0.0, 0.1, 0.93], [0.12, 0.12, 0.04], 0.0, 0x7a5434ff, W);
            let at = |t: f32| [0.0, 0.42 - t * 1.75, 0.62 + t * 1.75];
            for j in 0..10 {
                let c = if j % 2 == 0 { 0xe8dcc0ff } else { 0xb02c24ff };
                pr(
                    p,
                    at(j as f32 / 10.0),
                    at((j + 1) as f32 / 10.0),
                    0.05,
                    0.05,
                    c,
                    W,
                );
            }
            // a stone to bring it down again
            bx(
                b,
                [0.0, 0.5, 0.5],
                [0.13, 0.12, 0.14],
                0.3,
                0x7c7a74ff,
                Mat::Stone,
            );
            // and a yellow cloth at the top of it
            for j in 0..5 {
                let y = -1.3 + j as f32 * 0.08;
                bx(
                    b,
                    [
                        0.03 + (j as f32 * 1.4).sin() * 0.02,
                        y,
                        2.12 - j as f32 * 0.02,
                    ],
                    [0.012, 0.042, 0.17],
                    0.0,
                    [0xe8c030ff, 0xd8ac24ff][j % 2],
                    C,
                );
            }
        }
        5 => brazier(p),
        // a yellow flag, and a bell to ring for the cart
        6 => {
            pr(p, [0.0, 0.0, 0.0], [0.0, 0.0, 2.6], 0.05, 0.035, POLE, W);
            for j in 0..10 {
                let y = 0.06 + j as f32 * 0.085;
                let c = if j == 4 || j == 5 {
                    0x201c18ff
                } else {
                    [0xe8c030ff, 0xd4a820ff][j / 2 % 2]
                };
                let x = (j as f32 * 0.8).sin() * 0.05;
                let sag = j as f32 * 0.018;
                bx(b, [x, y, 2.22 - sag], [0.014, 0.045, 0.28], 0.0, c, C);
                if j != 4 && j != 5 {
                    bx(
                        b,
                        [x + 0.006, y, 2.22 - sag],
                        [0.014, 0.045, 0.05],
                        0.0,
                        0x201c18ff,
                        C,
                    );
                }
            }
            pr(
                p,
                [0.0, 0.0, 1.36],
                [0.0, -0.36, 1.5],
                0.026,
                0.026,
                POLE,
                W,
            );
            pr(
                p,
                [0.0, -0.32, 1.46],
                [0.0, -0.32, 1.22],
                0.03,
                0.12,
                0xb08838ff,
                I,
            );
            ball(p, [0.0, -0.32, 1.18], 0.035, IRON, I);
            pr(
                p,
                [0.0, -0.32, 1.16],
                [0.0, -0.3, 0.8],
                0.012,
                0.012,
                0xc8b890ff,
                M,
            );
        }
        // the cart that goes round, with a sheet over it and a lantern
        7 => {
            for y in [-0.42f32, 0.42] {
                for j in 0..10 {
                    let a = |j: usize| j as f32 / 10.0 * TAU;
                    let q = |a: f32| [a.cos() * 0.33, y, 0.34 + a.sin() * 0.33];
                    pr(p, q(a(j)), q(a(j + 1)), 0.035, 0.035, 0x3c2a1cff, W);
                    if j % 2 == 0 {
                        pr(p, [0.0, y, 0.34], q(a(j)), 0.02, 0.02, 0x5c4028ff, W);
                    }
                }
            }
            bx(b, [0.0, 0.0, 0.62], [0.66, 0.34, 0.04], 0.0, 0x4c3622ff, W);
            for y in [-0.34f32, 0.34] {
                bx(b, [0.0, y, 0.76], [0.66, 0.025, 0.12], 0.0, 0x5c4028ff, W);
                pr(
                    p,
                    [0.6, y * 0.8, 0.64],
                    [1.1, y * 0.8, 0.5],
                    0.028,
                    0.024,
                    0x5c4028ff,
                    W,
                );
            }
            // (nothing is to be seen of it but how it lies)
            for (x0, x1, y, z, r) in [
                (-0.5f32, 0.42f32, -0.13f32, 0.8f32, 0.15f32),
                (-0.44, 0.46, 0.15, 0.8, 0.14),
                (-0.46, 0.3, 0.02, 0.98, 0.14),
            ] {
                let v: Vec<V3> = (0..6)
                    .map(|j| {
                        let t = j as f32 / 5.0;
                        [x0 + (x1 - x0) * t, y, z + (t * PI * 2.0).cos() * 0.03]
                    })
                    .collect();
                chain(
                    p,
                    &v,
                    r,
                    r * 0.7,
                    [0xc8c0acff, 0xb8b09cff, 0xd4ccb8ff][(z * 10.0) as usize % 3],
                    C,
                );
            }
            pr(
                p,
                [-0.62, 0.3, 0.64],
                [-0.62, 0.3, 1.42],
                0.022,
                0.022,
                IRON,
                I,
            );
            pr(
                p,
                [-0.62, 0.3, 1.4],
                [-0.62, 0.14, 1.42],
                0.018,
                0.018,
                IRON,
                I,
            );
            bx(
                b,
                [-0.62, 0.14, 1.27],
                [0.06, 0.06, 0.09],
                0.0,
                0xffc858ff,
                G,
            );
            bx(b, [-0.62, 0.14, 1.38], [0.075, 0.075, 0.02], 0.0, IRON, I);
        }
        // stakes, against whoever may come
        9 => {
            for j in 0..7 {
                let y = -0.72 + j as f32 * 0.24;
                let s = if j % 2 == 0 { 1.0 } else { -1.0 };
                let high = 1.0 + (j * 5 % 3) as f32 * 0.1;
                let (a, c) = ([-0.34 * s, y, 0.0], [0.4 * s, y + 0.04, high]);
                pr(
                    p,
                    a,
                    c,
                    0.055,
                    0.05,
                    [0x6a4a2cff, 0x5a3c24ff, 0x76542fff][j % 3],
                    W,
                );
                let tip = [c[0] + 0.1 * s, c[1] + 0.01, c[2] + 0.2];
                pr(p, c, tip, 0.05, 0.006, 0xc8a878ff, W);
            }
            pr(
                p,
                [0.0, -0.86, 0.5],
                [0.0, 0.86, 0.52],
                0.05,
                0.05,
                0x4c3420ff,
                W,
            );
            for y in [-0.48f32, 0.0, 0.48] {
                ball(p, [0.02, y, 0.52], 0.075, 0xb0986cff, C);
            }
            // a helmet that somebody has hung there
            pr(
                p,
                [0.46, -0.44, 1.0],
                [0.47, -0.44, 1.16],
                0.13,
                0.05,
                0x8c929cff,
                I,
            );
        }
        // what they could carry: a barrow, a bed, a clock, and a door
        10 => {
            bx(b, [0.0, 0.0, 0.42], [0.5, 0.36, 0.04], 0.0, 0x5c4028ff, W);
            for j in 0..10 {
                let a = |j: usize| j as f32 / 10.0 * TAU;
                let q = |a: f32| [0.52 + a.cos() * 0.24, 0.0, 0.25 + a.sin() * 0.24];
                pr(p, q(a(j)), q(a(j + 1)), 0.04, 0.04, 0x3c2a1cff, W);
            }
            for y in [-0.28f32, 0.28] {
                pr(
                    p,
                    [-0.3, y, 0.4],
                    [-0.95, y, 0.5],
                    0.028,
                    0.024,
                    0x6a4a2cff,
                    W,
                );
                pr(
                    p,
                    [-0.34, y, 0.4],
                    [-0.4, y, 0.0],
                    0.03,
                    0.03,
                    0x4c3420ff,
                    W,
                );
            }
            // the bed, rolled, and tied
            for (x, z, c) in [
                (-0.18f32, 0.62f32, 0xc8b890ffu32),
                (0.18, 0.62, 0x8c5c4cff),
                (0.0, 0.88, 0x5c7088ff),
            ] {
                pr(p, [x, -0.36, z], [x, 0.3, z], 0.17, 0.17, c, C);
                for y in [-0.2f32, 0.14] {
                    pr(
                        p,
                        [x, y - 0.02, z],
                        [x, y + 0.02, z],
                        0.182,
                        0.182,
                        0x4a3826ff,
                        C,
                    );
                }
            }
            // the door, tied on upright; it has its number still
            bx(b, [-0.34, 0.02, 1.0], [0.035, 0.3, 0.6], 0.0, 0x3c6c5cff, W);
            bx(b, [-0.3, 0.02, 1.2], [0.012, 0.18, 0.2], 0.0, 0x2e5648ff, W);
            bx(
                b,
                [-0.3, 0.02, 0.8],
                [0.012, 0.18, 0.14],
                0.0,
                0x2e5648ff,
                W,
            );
            ball(p, [-0.28, 0.24, 1.0], 0.03, GILT, I);
            pr(
                p,
                [-0.285, -0.03, 1.5],
                [-0.285, 0.05, 1.5],
                0.03,
                0.03,
                GILT,
                I,
            );
            // a pot, and a goose in a basket who does not think much of it
            pr(
                p,
                [0.36, -0.3, 0.46],
                [0.36, -0.3, 0.62],
                0.1,
                0.12,
                0x9c6c3cff,
                I,
            );
            pr(
                p,
                [0.36, 0.26, 0.46],
                [0.36, 0.26, 0.64],
                0.12,
                0.15,
                0xb09458ff,
                C,
            );
            ball(p, [0.36, 0.26, 0.68], 0.1, 0xf0ece0ff, C);
            pr(
                p,
                [0.4, 0.26, 0.72],
                [0.46, 0.26, 0.94],
                0.035,
                0.03,
                0xf0ece0ff,
                C,
            );
            pr(
                p,
                [0.47, 0.26, 0.95],
                [0.56, 0.26, 0.93],
                0.03,
                0.012,
                0xe89030ff,
                M,
            );
        }
        // a well that has been boarded over
        11 => {
            for r in 0..3 {
                for j in 0..12 {
                    let a = (j as f32 + r as f32 * 0.5) / 12.0 * TAU;
                    let c = [0x7c7a74ff, 0x6a6862ff, 0x888680ff, 0x5c6450ff][(j * 5 + r * 3) % 4];
                    // (one side of it is broken down)
                    if r == 2 && (2..5).contains(&j) {
                        continue;
                    }
                    bx(
                        b,
                        [a.cos() * 0.5, a.sin() * 0.5, 0.12 + r as f32 * 0.2],
                        [0.09, 0.13, 0.095],
                        a,
                        c,
                        Mat::Stone,
                    );
                }
            }
            for (y, turn, z) in [
                (-0.3f32, 0.1f32, 0.63f32),
                (-0.06, -0.05, 0.64),
                (0.2, 0.3, 0.67),
            ] {
                bx(b, [0.0, y, z], [0.56, 0.1, 0.025], turn, 0x7a5c3aff, W);
            }
            for y in [-0.56f32, 0.56] {
                pr(p, [0.0, y, 0.0], [0.0, y, 1.5], 0.045, 0.04, POLE, W);
            }
            pr(
                p,
                [0.0, -0.62, 1.42],
                [0.0, 0.62, 1.42],
                0.055,
                0.055,
                POLE,
                W,
            );
            pr(
                p,
                [0.0, 0.62, 1.42],
                [0.16, 0.66, 1.3],
                0.022,
                0.022,
                IRON,
                I,
            );
            pr(
                p,
                [0.0, -0.1, 1.42],
                [0.0, 0.14, 1.42],
                0.085,
                0.085,
                0xb8a070ff,
                C,
            );
            pr(
                p,
                [0.05, 0.04, 1.4],
                [0.06, 0.1, 0.66],
                0.014,
                0.014,
                0xb8a070ff,
                C,
            );
            // a cross on the boards, in yellow
            pr(
                p,
                [-0.2, -0.24, 0.69],
                [0.22, 0.16, 0.72],
                0.03,
                0.03,
                0xd8b028ff,
                M,
            );
            pr(
                p,
                [-0.2, 0.16, 0.72],
                [0.22, -0.24, 0.69],
                0.03,
                0.03,
                0xd8b028ff,
                M,
            );
        }
        // the hatch of a cellar, not quite shut, and somebody's light under it
        12 => {
            bx(
                b,
                [0.0, 0.0, 0.07],
                [0.52, 0.62, 0.07],
                0.0,
                0x5c5a56ff,
                Mat::Stone,
            );
            bx(b, [0.0, 0.0, 0.15], [0.42, 0.52, 0.012], 0.0, 0xf0b84cff, G);
            for j in 0..5 {
                let y = -0.4 + j as f32 * 0.2;
                let c = [0x5c4028ff, 0x6a4a2cff, 0x523820ff][j % 3];
                bx(b, [-0.04, y, 0.24], [0.4, 0.092, 0.03], 0.0, c, W);
            }
            for x in [-0.28f32, 0.2] {
                bx(b, [x, 0.0, 0.285], [0.04, 0.49, 0.014], 0.0, IRON, I);
            }
            pr(
                p,
                [0.28, -0.08, 0.3],
                [0.28, 0.08, 0.3],
                0.025,
                0.025,
                IRON,
                I,
            );
            bx(b, [0.38, 0.0, 0.3], [0.05, 0.07, 0.05], 0.0, 0xa08038ff, I);
            // empty bottles beside it, and straw
            for (x, y, c) in [
                (-0.3f32, 0.78f32, 0x3c8c5cffu32),
                (-0.08, 0.84, 0x8c3c5cff),
                (0.16, 0.76, 0x3c6c9cff),
            ] {
                pr(p, [x, y, 0.0], [x, y, 0.2], 0.075, 0.06, c, G);
                pr(p, [x, y, 0.2], [x, y, 0.32], 0.026, 0.026, c, G);
            }
            for j in 0..12 {
                let a = j as f32 * 2.4;
                let (x, y) = (0.05 + a.cos() * 0.4, 0.82 + a.sin() * 0.14);
                pr(
                    p,
                    [x, y, 0.02],
                    [x + a.sin() * 0.14, y + a.cos() * 0.1, 0.05],
                    0.012,
                    0.01,
                    0xd8b860ff,
                    M,
                );
            }
        }
        // new graves, and a bell for whoever should wake
        13 => {
            for (y, long, c) in [(-0.42f32, 0.62f32, 0x4c3826ffu32), (0.36, 0.56, 0x5a4430ff)] {
                // (heaped, and not yet sunk)
                for (k, (l, w)) in [(1.0f32, 0.27f32), (0.9, 0.2), (0.74, 0.12)]
                    .into_iter()
                    .enumerate()
                {
                    let z = 0.04 + k as f32 * 0.07;
                    bx(
                        b,
                        [0.0, y, z],
                        [long * l, w, 0.045],
                        0.0,
                        [c, 0x5c4630ff, 0x6a5238ff][k],
                        M,
                    );
                }
                for j in 0..22 {
                    let f = (j as f32 * 0.618).fract();
                    let side = (j as f32 * 2.1).sin();
                    let at = [
                        -long + 2.0 * long * f,
                        y + side * 0.25,
                        0.2 - side.abs() * 0.14,
                    ];
                    let r = 0.04 + (j % 3) as f32 * 0.014;
                    ball(p, at, r, [0x3c2c1eff, 0x6c543cff, 0x4c3a28ff][j % 3], M);
                }
                pr(
                    p,
                    [-long - 0.1, y, 0.0],
                    [-long - 0.1, y, 0.8],
                    0.04,
                    0.035,
                    0x7a6444ff,
                    W,
                );
                pr(
                    p,
                    [-long - 0.1, y - 0.2, 0.58],
                    [-long - 0.1, y + 0.2, 0.6],
                    0.035,
                    0.035,
                    0x7a6444ff,
                    W,
                );
            }
            // the bell, on a bent rod, and the string that goes down
            pr(p, [0.1, 0.0, 0.0], [0.1, 0.0, 0.86], 0.024, 0.02, IRON, I);
            pr(
                p,
                [0.1, 0.0, 0.86],
                [0.1, -0.22, 0.94],
                0.02,
                0.018,
                IRON,
                I,
            );
            pr(
                p,
                [0.1, -0.22, 0.92],
                [0.1, -0.22, 0.76],
                0.025,
                0.095,
                0xc89c40ff,
                I,
            );
            ball(p, [0.1, -0.22, 0.73], 0.028, IRON, I);
            pr(
                p,
                [0.1, -0.22, 0.74],
                [0.0, -0.4, 0.14],
                0.012,
                0.012,
                0xe0d4b0ff,
                C,
            );
            // a spade, left standing
            pr(
                p,
                [0.62, 0.02, 0.1],
                [0.72, 0.06, 1.0],
                0.026,
                0.024,
                0x8a6a44ff,
                W,
            );
            bx(b, [0.6, 0.01, 0.1], [0.02, 0.1, 0.13], 0.1, 0x7c8088ff, I);
        }
        // medicine, at the council's cost
        _ => {
            bx(b, [0.0, 0.0, 0.62], [0.32, 0.7, 0.035], 0.0, 0x7a5434ff, W);
            for (x, y) in [(-0.25f32, -0.6f32), (0.25, -0.6), (-0.25, 0.6), (0.25, 0.6)] {
                pr(p, [x, y, 0.0], [x, y, 0.6], 0.04, 0.04, POLE, W);
            }
            bx(b, [0.0, 0.0, 0.665], [0.34, 0.6, 0.012], 0.0, 0xe4e0d0ff, C);
            bx(b, [0.34, 0.0, 0.52], [0.012, 0.6, 0.15], 0.0, 0xdcd8c8ff, C);
            bx(
                b,
                [0.355, 0.0, 0.52],
                [0.012, 0.04, 0.11],
                0.0,
                0x2c5c8cff,
                C,
            );
            bx(
                b,
                [0.355, 0.0, 0.54],
                [0.012, 0.1, 0.035],
                0.0,
                0x2c5c8cff,
                C,
            );
            for j in 0..11 {
                let f = j as f32;
                let (x, y) = (-0.18 + (j % 3) as f32 * 0.17, -0.5 + f * 0.085);
                let h = 0.13 + (f * 0.37).fract() * 0.1;
                let c = [0xe08a2aff, 0x3c8c5cff, 0x8c3c5cff, 0x3c6c9cff][j % 4];
                pr(p, [x, y, 0.68], [x, y, 0.68 + h], 0.062, 0.05, c, Mat::Glow);
                pr(
                    p,
                    [x, y, 0.68 + h],
                    [x, y, 0.75 + h],
                    0.022,
                    0.026,
                    0xb89468ff,
                    W,
                );
            }
            // a bowl, and what is ground in it
            pr(
                p,
                [0.04, 0.52, 0.68],
                [0.04, 0.52, 0.8],
                0.07,
                0.13,
                0xa8a49cff,
                Mat::Stone,
            );
            pr(
                p,
                [0.04, 0.52, 0.78],
                [-0.1, 0.62, 1.04],
                0.028,
                0.04,
                0xd8d4ccff,
                Mat::Stone,
            );
        }
    }
    if k < 4 {
        // (to be seen over people's heads)
        const BIG: f32 = 1.32;
        for q in p.iter_mut() {
            q.a = q.a.map(|v| v * BIG);
            q.b = q.b.map(|v| v * BIG);
            q.ra *= BIG;
            q.rb *= BIG;
        }
        for q in b.iter_mut() {
            q.c = q.c.map(|v| v * BIG);
            q.h = q.h.map(|v| v * BIG);
        }
    }
    true
}
