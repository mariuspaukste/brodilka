//! What a town puts on for a celebration (`game/decked.rs`): something in a
//! tub to stand by the door, something to hang on a lamp-post, and a swag
//! along the wall, a tile of it. In tiles, facing +x; what hangs, hangs from
//! `HANG` up, and what is on a post is seen across the corner.
use super::china::{arc, ball, bx, chain, pr, B, P};
use super::fetes::{paper, ring};
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const G: Mat = Mat::Glow;
const HANG: f32 = 1.0;
const HALF: f32 = 0.7072;
const FIR: [u32; 3] = [0x1e4c30ff, 0x2c6440ff, 0x3c7c4cff];
const MARIGOLD: [u32; 3] = [0xf09820ff, 0xf8c838ff, 0xd84830ff];

/// A point of a swag, `u` from -1 to 1 along the wall.
fn slung(u: f32, dip: f32) -> V3 {
    [0.05, u * HALF, HANG - dip * (1.0 - u * u)]
}
/// Balls all along one.
fn beads(p: &mut P, n: usize, dip: f32, size: f32, c: &[u32], m: Mat) {
    for j in 0..n {
        let u = (j as f32 + 0.5) / n as f32 * 2.0 - 1.0;
        ball(p, slung(u, dip), size, c[j % c.len()], m);
    }
}
fn bow(p: &mut P, [x, y, z]: V3, s: f32, c: u32) {
    for t in [-1.0f32, 1.0] {
        pr(
            p,
            [x, y, z],
            [x, y + t * s, z + s * 0.5],
            s * 0.2,
            s * 0.42,
            c,
            M,
        );
        pr(
            p,
            [x, y, z],
            [x, y + t * s * 0.6, z - s * 1.2],
            s * 0.2,
            s * 0.16,
            c,
            M,
        );
    }
    ball(p, [x + 0.02, y, z], s * 0.3, c, M);
}
fn tub(p: &mut P, c: u32) {
    pr(p, [0.0, 0.0, 0.03], [0.0, 0.0, 0.3], 0.18, 0.23, c, W);
    ring(p, 14, 0.225, 0.24, 0.03, &[0x4c4440ff], Mat::Metal);
}
/// A point on the post, `a` round from the top, `r` out.
fn hoop(a: f32, r: f32) -> V3 {
    let (s, c) = a.sin_cos();
    [0.1 - s * r * 0.7071, 0.1 + s * r * 0.7071, HANG + c * r]
}
fn wreath(p: &mut P, r: f32, size: f32, c: &[u32]) {
    for j in 0..20 {
        let a = j as f32 / 20.0 * TAU;
        ball(p, hoop(a, r), size, c[j % c.len()], M);
    }
}

fn by_the_door(k: usize, p: &mut P, b: &mut B) {
    match k {
        // a brass tree of little lamps
        0 => {
            const BRASS: u32 = 0xc89838ff;
            pr(
                p,
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 0.08],
                0.24,
                0.16,
                BRASS,
                Mat::Metal,
            );
            pr(
                p,
                [0.0, 0.0, 0.08],
                [0.0, 0.0, 1.15],
                0.035,
                0.03,
                BRASS,
                Mat::Metal,
            );
            for (z, r, n) in [(0.45f32, 0.3f32, 7), (0.75, 0.23, 6), (1.02, 0.15, 5)] {
                for j in 0..n {
                    let a = j as f32 / n as f32 * TAU + z * 4.0;
                    let (x, y) = (a.cos() * r, a.sin() * r);
                    pr(
                        p,
                        [0.0, 0.0, z - 0.04],
                        [x, y, z],
                        0.018,
                        0.018,
                        BRASS,
                        Mat::Metal,
                    );
                    ball(p, [x, y, z + 0.01], 0.045, BRASS, Mat::Metal);
                    ball(p, [x, y, z + 0.08], 0.035, 0xffb848ff, G);
                }
            }
            ball(p, [0.0, 0.0, 1.2], 0.05, 0xffe890ff, G);
            ring(p, 13, 0.27, 0.05, 0.06, &MARIGOLD, M);
        }
        // a little orange-tree, with money in it
        1 => {
            pr(
                p,
                [0.0, 0.0, 0.02],
                [0.0, 0.0, 0.3],
                0.16,
                0.24,
                0x3868a8ff,
                Mat::Metal,
            );
            ring(p, 12, 0.22, 0.2, 0.03, &[0xf0f4f8ff], Mat::Metal);
            pr(
                p,
                [0.0, 0.0, 0.3],
                [0.0, 0.0, 0.62],
                0.04,
                0.03,
                0x6a4828ff,
                W,
            );
            for j in 0..26 {
                let a = j as f32 * 2.4;
                let v = 1.0 - 2.0 * (j as f32 + 0.5) / 26.0;
                let r = (1.0 - v * v).sqrt() * 0.27;
                let at = [a.cos() * r, a.sin() * r, 0.86 + v * 0.27];
                ball(p, at, 0.1, FIR[1 + j % 2], Mat::Leaf);
                let out = [at[0] * 1.3, at[1] * 1.3, at[2]];
                match j % 3 {
                    0 => ball(p, out, 0.05, 0xf09028ff, M),
                    1 => bx(b, out, [0.02, 0.035, 0.06], 0.0, 0xd83028ff, M),
                    _ => {}
                }
            }
        }
        // a striped post with streamers, and somebody's face
        2 => {
            for j in 0..8 {
                let z = j as f32 * 0.18;
                pr(
                    p,
                    [0.0, 0.0, z],
                    [0.0, 0.0, z + 0.18],
                    0.06,
                    0.06,
                    [0xf4ecdcff, 0x3868b8ff][j % 2],
                    M,
                );
            }
            ball(p, [0.0, 0.0, 1.5], 0.09, 0xf0c040ff, Mat::Metal);
            for (j, c) in [
                0xe83858ff_u32,
                0xf8d048ff,
                0x48a8e8ff,
                0x58c868ff,
                0xb858c8ff,
            ]
            .into_iter()
            .enumerate()
            {
                let a = j as f32 / 5.0 * TAU + 0.4;
                let (x, y) = (a.cos(), a.sin());
                pr(
                    p,
                    [0.0, 0.0, 1.42],
                    [x * 0.26, y * 0.26, 0.85],
                    0.03,
                    0.035,
                    c,
                    M,
                );
                pr(
                    p,
                    [x * 0.26, y * 0.26, 0.85],
                    [x * 0.2, y * 0.34, 0.45],
                    0.035,
                    0.02,
                    c,
                    M,
                );
            }
            pr(
                p,
                [0.1, -0.04, 1.12],
                [0.1, 0.04, 1.12],
                0.13,
                0.13,
                0xf4ecdcff,
                M,
            );
            for y in [-0.06f32, 0.06] {
                ball(p, [0.21, y, 1.15], 0.032, 0x14101cff, Mat::Detail);
            }
        }
        // a birch in blossom
        3 => {
            tub(p, 0x9a6c40ff);
            pr(
                p,
                [0.0, 0.0, 0.3],
                [0.03, 0.0, 1.0],
                0.035,
                0.025,
                0xe8e4dcff,
                M,
            );
            for z in [0.42f32, 0.6, 0.8] {
                ball(p, [0.035, 0.0, z], 0.018, 0x3c3834ff, M);
            }
            for j in 0..34 {
                let a = j as f32 * 2.4;
                let v = 1.0 - 2.0 * (j as f32 + 0.5) / 34.0;
                let r = (1.0 - v * v).sqrt() * 0.3;
                let c = [0x86b850ff, 0xf8d8e4ff, 0x9cc860ff, 0xffffffff, 0xf0a8c0ff][j % 5];
                ball(p, [a.cos() * r, a.sin() * r, 1.1 + v * 0.36], 0.085, c, M);
            }
            bow(p, [0.24, 0.0, 0.2], 0.1, 0xe04050ff);
        }
        // sunflowers, in a bucket
        4 => {
            pr(
                p,
                [0.0, 0.0, 0.02],
                [0.0, 0.0, 0.34],
                0.15,
                0.2,
                0x7c8890ff,
                Mat::Metal,
            );
            for j in 0..6 {
                let a = j as f32 / 6.0 * TAU + 0.3;
                let up = 0.85 + (j % 3) as f32 * 0.2;
                let (x, y) = (a.cos() * 0.24, a.sin() * 0.24);
                pr(
                    p,
                    [x * 0.3, y * 0.3, 0.3],
                    [x, y, up],
                    0.025,
                    0.02,
                    0x4c8038ff,
                    M,
                );
                pr(
                    p,
                    [x * 0.6, y * 0.6, 0.55],
                    [x * 1.4, y * 1.4, 0.62],
                    0.05,
                    0.015,
                    0x5c9440ff,
                    M,
                );
                for n in 0..9 {
                    let t = n as f32 / 9.0 * TAU;
                    let (dy, dz) = (t.cos() * 0.1, t.sin() * 0.1);
                    ball(
                        p,
                        [x + 0.05 - dy * 0.5, y + 0.05 + dy * 0.8, up + dz],
                        0.038,
                        0xf8c028ff,
                        M,
                    );
                }
                ball(p, [x + 0.08, y + 0.08, up], 0.065, 0x6a4020ff, M);
            }
        }
        // a sheaf, and what grew beside it
        5 => {
            for j in 0..18 {
                let a = j as f32 / 18.0 * TAU;
                let (x, y) = (a.cos(), a.sin());
                let c = [0xe0b850ff, 0xc89c3cff, 0xf0d078ff][j % 3];
                pr(
                    p,
                    [x * 0.24, y * 0.24, 0.0],
                    [x * 0.07, y * 0.07, 0.6],
                    0.04,
                    0.04,
                    c,
                    M,
                );
                pr(
                    p,
                    [x * 0.07, y * 0.07, 0.6],
                    [x * 0.26, y * 0.26, 1.1],
                    0.03,
                    0.045,
                    c,
                    M,
                );
            }
            ring(p, 10, 0.11, 0.6, 0.045, &[0xc83030ff], M);
            for (x, y, r) in [(0.34f32, -0.16f32, 0.14f32), (0.3, 0.2, 0.11)] {
                for j in 0..6 {
                    let a = j as f32 / 6.0 * TAU;
                    ball(
                        p,
                        [x + a.cos() * r * 0.4, y + a.sin() * r * 0.4, r * 0.75],
                        r * 0.7,
                        0xe87c20ff,
                        M,
                    );
                }
                pr(
                    p,
                    [x, y, r * 1.2],
                    [x, y, r * 1.7],
                    0.02,
                    0.015,
                    0x587c30ff,
                    M,
                );
            }
        }
        // a small fir, with small candles
        _ => {
            tub(p, 0xa83038ff);
            for (n, (z, r)) in [(0.42f32, 0.36f32), (0.68, 0.28), (0.92, 0.2), (1.14, 0.12)]
                .into_iter()
                .enumerate()
            {
                let m = 11 - n * 2;
                for j in 0..m {
                    let a = (j as f32 + n as f32 * 0.5) / m as f32 * TAU;
                    let (x, y) = (a.cos(), a.sin());
                    pr(
                        p,
                        [0.0, 0.0, z + 0.26],
                        [x * r, y * r, z],
                        0.06,
                        0.05,
                        FIR[(j + n) % 3],
                        Mat::Leaf,
                    );
                    match (j + n) % 3 {
                        0 => ball(p, [x * r, y * r, z + 0.08], 0.034, 0xffd060ff, G),
                        1 => ball(
                            p,
                            [x * r * 1.05, y * r * 1.05, z - 0.03],
                            0.04,
                            0xd83030ff,
                            Mat::Metal,
                        ),
                        _ => ball(p, [x * r, y * r, z + 0.04], 0.04, 0xf0f4ffff, M),
                    }
                }
            }
            ball(p, [0.0, 0.0, 1.44], 0.055, 0xffe070ff, G);
        }
    }
}

fn on_the_post(k: usize, p: &mut P) {
    match k {
        0 => {
            wreath(p, 0.2, 0.06, &MARIGOLD);
            for a in [2.7f32, PI, 3.6] {
                let [x, y, z] = hoop(a, 0.22);
                pr(p, [x, y, z], [x, y, z - 0.2], 0.03, 0.02, 0xf09820ff, M);
            }
        }
        1 => {
            pr(
                p,
                [0.0, 0.0, HANG + 0.26],
                [0.24, 0.24, HANG + 0.26],
                0.025,
                0.025,
                0x8c241cff,
                W,
            );
            paper(p, [0.24, 0.24, HANG - 0.02], 0.17, 0xe84028ff);
        }
        2 => {
            wreath(
                p,
                0.17,
                0.05,
                &[0xe83858ff, 0xf8d048ff, 0x48a8e8ff, 0x58c868ff],
            );
            for (j, c) in [0xe83858ff_u32, 0xf8d048ff, 0x48a8e8ff]
                .into_iter()
                .enumerate()
            {
                let [x, y, z] = hoop(2.7 + j as f32 * 0.45, 0.18);
                pr(p, [x, y, z], [x * 1.1, y * 1.1, z - 0.36], 0.03, 0.02, c, M);
            }
        }
        3 => wreath(
            p,
            0.21,
            0.065,
            &[0x4c8c38ff, 0xf0c0d0ff, 0x66a844ff, 0xf8e060ff, 0xffffffff],
        ),
        // a wheel of straw: the sun
        4 => {
            wreath(p, 0.2, 0.05, &[0xe0b850ff, 0xf0d078ff]);
            for j in 0..4 {
                let a = j as f32 / 4.0 * PI;
                pr(
                    p,
                    hoop(a, 0.2),
                    hoop(a + PI, 0.2),
                    0.022,
                    0.022,
                    0xc89c3cff,
                    M,
                );
            }
            ball(p, hoop(0.0, 0.0), 0.06, 0xd84830ff, M);
        }
        5 => {
            wreath(
                p,
                0.19,
                0.06,
                &[0xe0b850ff, 0xc85020ff, 0xd88028ff, 0x8c9c38ff],
            );
            bow(p, hoop(PI, 0.2), 0.08, 0xc83030ff);
        }
        _ => {
            wreath(p, 0.21, 0.07, &[FIR[0], FIR[1], 0xd83030ff, FIR[2], FIR[1]]);
            bow(p, hoop(PI, 0.21), 0.1, 0xd83038ff);
        }
    }
}

fn along_the_wall(k: usize, p: &mut P) {
    match k {
        0 => {
            beads(p, 15, 0.26, 0.052, &MARIGOLD[..2], M);
            beads(p, 13, 0.1, 0.045, &[MARIGOLD[2], MARIGOLD[0]], M);
            for u in [-0.95f32, 0.0, 0.95] {
                let [x, y, z] = slung(u, 0.26);
                pr(p, [x, y, z], [x, y, z - 0.18], 0.035, 0.02, 0xf0a028ff, M);
            }
        }
        1 => {
            let cord = arc(9, |t| slung(t * 2.0 - 1.0, 0.1));
            chain(p, &cord, 0.014, 0.014, 0x5c1c18ff, M);
            for (j, u) in [-0.66f32, 0.0, 0.66].into_iter().enumerate() {
                let [x, y, z] = slung(u, 0.1);
                paper(
                    p,
                    [x + 0.08, y, z - 0.15],
                    0.115,
                    [0xe84028ff, 0xf0a030ff, 0xe84028ff][j],
                );
            }
        }
        2 => {
            let cord = arc(9, |t| slung(t * 2.0 - 1.0, 0.14));
            chain(p, &cord, 0.014, 0.014, 0xf4ecdcff, M);
            for (j, c) in [
                0xe83858ff_u32,
                0xf8d048ff,
                0x48a8e8ff,
                0x58c868ff,
                0xb858c8ff,
                0xf08838ff,
            ]
            .into_iter()
            .enumerate()
            {
                let [x, y, z] = slung((j as f32 + 0.5) / 3.0 - 1.0, 0.14);
                pr(p, [x, y, z - 0.03], [x, y, z - 0.22], 0.085, 0.008, c, M);
            }
        }
        3 => {
            beads(
                p,
                16,
                0.2,
                0.055,
                &[0x4c8c38ff, 0x66a844ff, 0xf8d0e0ff, 0x5c9c40ff],
                M,
            );
            beads(p, 7, 0.24, 0.045, &[0xffffffff, 0xf0a0b8ff, 0xf8e060ff], M);
            bow(p, [0.09, -0.68, HANG], 0.1, 0xe04050ff);
        }
        4 => {
            beads(
                p,
                16,
                0.18,
                0.055,
                &[0x6a9c40ff, 0x86b850ff, 0x5c8838ff],
                Mat::Leaf,
            );
            beads(p, 6, 0.22, 0.05, &[0xe03828ff, 0xf8c028ff], M);
        }
        5 => {
            beads(
                p,
                15,
                0.2,
                0.05,
                &[0xc85020ff, 0xd88028ff, 0x8c7028ff, 0xb03c20ff],
                Mat::Leaf,
            );
            for u in [-0.6f32, 0.0, 0.6] {
                let [x, y, z] = slung(u, 0.2);
                pr(
                    p,
                    [x + 0.03, y, z],
                    [x + 0.03, y, z - 0.2],
                    0.05,
                    0.025,
                    0xf0c840ff,
                    M,
                );
                pr(
                    p,
                    [x + 0.02, y, z + 0.02],
                    [x, y + 0.07, z - 0.1],
                    0.03,
                    0.012,
                    0xc8b070ff,
                    M,
                );
            }
        }
        _ => {
            beads(p, 18, 0.22, 0.062, &FIR, Mat::Leaf);
            for (j, u) in [-0.75f32, -0.38, 0.0, 0.38, 0.75].into_iter().enumerate() {
                let [x, y, z] = slung(u, 0.22);
                if j % 2 == 0 {
                    ball(p, [x + 0.06, y, z + 0.02], 0.036, 0xffd060ff, G);
                } else {
                    ball(p, [x + 0.06, y, z - 0.05], 0.042, 0xd83030ff, Mat::Metal);
                }
            }
            bow(p, [0.1, -0.69, HANG], 0.11, 0xd83038ff);
        }
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    let Some(k) = kind.checked_sub(P_DECK).filter(|k| *k < 21) else {
        return false;
    };
    // (which keeps a thing at its height, where nothing else of it stands)
    if k % 3 != 0 {
        ball(p, [0.0, 0.0, 0.0], 0.001, 0x000000ff, M);
    }
    match k % 3 {
        0 => by_the_door(k / 3, p, b),
        1 => on_the_post(k / 3, p),
        _ => along_the_wall(k / 3, p),
    }
    true
}
