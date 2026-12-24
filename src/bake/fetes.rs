//! What is brought out for the year's celebrations (`game/fetes.rs`). In
//! tiles, facing +x.
use super::china::{arc, ball, bx, chain, pr, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const G: Mat = Mat::Glow;
const BARK: u32 = 0x6a4828ff;
const STRAW: u32 = 0xe0b850ff;

/// A ring of balls.
pub(super) fn ring(p: &mut P, n: usize, r: f32, z: f32, size: f32, c: &[u32], m: Mat) {
    for j in 0..n {
        let a = j as f32 / n as f32 * TAU + z * 3.0;
        ball(p, [a.cos() * r, a.sin() * r, z], size, c[j % c.len()], m);
    }
}

fn maypole(p: &mut P) {
    for j in 0..18 {
        let z = j as f32 * 0.2;
        let c = [0xf4ecdcff, 0xc83848ff][j % 2];
        pr(p, [0.0, 0.0, z], [0.0, 0.0, z + 0.2], 0.075, 0.075, c, M);
    }
    let leaves = [0x4c8c38ff, 0x66a844ff, 0xf0c0d0ff, 0x4c8c38ff, 0xf8e060ff];
    ring(p, 16, 0.42, 3.1, 0.1, &leaves, M);
    ring(p, 12, 0.24, 3.45, 0.09, &leaves, M);
    for j in 0..6 {
        let a = j as f32 / 6.0 * TAU;
        pr(
            p,
            [0.0, 0.0, 3.6],
            [a.cos() * 0.42, a.sin() * 0.42, 3.1],
            0.02,
            0.02,
            BARK,
            W,
        );
    }
    ball(p, [0.0, 0.0, 3.72], 0.12, 0xf0c040ff, Mat::Metal);
    ring(p, 10, 0.22, 0.06, 0.09, &leaves, M);
}

fn bonfire(p: &mut P, f: usize) {
    for j in 0..11 {
        let a = j as f32 / 11.0 * TAU;
        let c = [BARK, 0x4c3420ff, 0x7c5834ff][j % 3];
        pr(
            p,
            [a.cos() * 0.62, a.sin() * 0.62, 0.05],
            [a.cos() * 0.1, a.sin() * 0.1, 1.25],
            0.075,
            0.05,
            c,
            W,
        );
    }
    ring(p, 14, 0.78, 0.05, 0.1, &[0x6c6864ff, 0x8a8480ff], M);
    // tongues: the outer ones low and red, the inner high and pale, each
    // leaning another way in every frame
    for j in 0..26 {
        let h = |n: usize| hsh(j * 7 + f * 31, 70 + n);
        let a = j as f32 * 2.4;
        let out = 0.46 * (1.0 - j as f32 / 26.0).sqrt();
        let tall = 0.55 + (1.0 - out * 1.7) * 1.0 + h(1) * 0.45;
        let (x, y) = (a.cos() * out, a.sin() * out);
        let lean = (h(2) - 0.5) * 0.3;
        let c = match j {
            0..9 => [0xd83c14ff, 0xf06018ff][j % 2],
            9..18 => [0xf88020ff, 0xffa030ff][j % 2],
            _ => [0xffc848ff, 0xfff0a0ff][j % 2],
        };
        let mid = [
            x * 0.8 + lean * 0.4,
            y * 0.8 - lean * 0.4,
            0.3 + tall * 0.55,
        ];
        let tip = [x * 0.35 + lean, y * 0.35 - lean, 0.3 + tall * 1.15];
        pr(p, [x, y, 0.3], mid, 0.15, 0.1, c, G);
        pr(p, mid, tip, 0.1, 0.012, c, G);
    }
    for j in 0..5 {
        let a = (j * 7 + f * 3) as f32;
        let up = 2.3 + ((j * 5 + f * 2) % 7) as f32 * 0.16;
        ball(p, [a.sin() * 0.4, a.cos() * 0.4, up], 0.028, 0xffc860ff, G);
    }
}

/// A sheaf as tall as a woman, dressed as one.
fn corn_maiden(p: &mut P) {
    for j in 0..22 {
        let a = j as f32 / 22.0 * TAU;
        let r = 0.4 + 0.05 * (j % 3) as f32;
        let c = [STRAW, 0xc89c3cff, 0xf0d078ff][j % 3];
        pr(
            p,
            [a.cos() * r, a.sin() * r, 0.0],
            [a.cos() * 0.12, a.sin() * 0.12, 0.95],
            0.05,
            0.05,
            c,
            M,
        );
    }
    pr(p, [0.0, 0.0, 0.9], [0.0, 0.0, 1.35], 0.13, 0.19, STRAW, M);
    ring(p, 10, 0.17, 0.95, 0.06, &[0xc83030ff, 0xe04838ff], M);
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.0, s * 0.16, 1.32],
            [0.1, s * 0.5, 1.12],
            0.07,
            0.05,
            0xc89c3cff,
            M,
        );
        ball(p, [0.1, s * 0.53, 1.1], 0.07, 0xf0d078ff, M);
    }
    ball(p, [0.0, 0.0, 1.55], 0.16, 0xf0d078ff, M);
    ring(
        p,
        12,
        0.17,
        1.66,
        0.06,
        &[0xc83030ff, 0xe88828ff, 0xf0d040ff, 0x587c30ff],
        M,
    );
    for j in 0..7 {
        let y = -0.18 + j as f32 * 0.06;
        pr(
            p,
            [-0.04, y, 1.66],
            [-0.08, y * 1.9, 1.98],
            0.025,
            0.03,
            STRAW,
            M,
        );
    }
    for y in [-0.06f32, 0.06] {
        ball(p, [0.15, y, 1.57], 0.02, 0x2c1c10ff, Mat::Detail);
    }
}

/// A board on trestles, and everything on it.
fn table(p: &mut P, b: &mut B) {
    bx(b, [0.0, 0.0, 0.62], [0.36, 0.7, 0.04], 0.0, 0x9a6c40ff, W);
    bx(
        b,
        [0.0, 0.0, 0.665],
        [0.2, 0.72, 0.008],
        0.0,
        0xe8dcc4ff,
        Mat::Cloth,
    );
    for y in [-0.5f32, 0.5] {
        for x in [-0.24f32, 0.24] {
            pr(p, [x, y, 0.0], [x * 0.6, y, 0.6], 0.04, 0.04, BARK, W);
        }
    }
    for (x, y, r, c) in [
        (0.02f32, -0.48f32, 0.12f32, 0xc88840ff_u32),
        (-0.14, -0.3, 0.09, 0xd89c50ff),
        (0.05, 0.48, 0.13, 0xe07820ff),
    ] {
        ball(p, [x, y, 0.7 + r * 0.5], r, c, M);
    }
    pr(
        p,
        [0.05, 0.48, 0.84],
        [0.05, 0.5, 0.92],
        0.02,
        0.015,
        0x587c30ff,
        M,
    );
    for (x, y) in [(0.2f32, -0.08f32), (-0.18, 0.16), (0.2, 0.26)] {
        pr(p, [x, y, 0.67], [x, y, 0.8], 0.05, 0.045, 0x7c5030ff, W);
        ball(p, [x, y, 0.81], 0.045, 0xf4ecd8ff, M);
    }
    pr(
        p,
        [-0.05, 0.02, 0.7],
        [0.1, -0.08, 0.74],
        0.09,
        0.06,
        0x9c5028ff,
        M,
    );
    ring(
        p,
        7,
        0.09,
        0.71,
        0.04,
        &[0xc83030ff, 0x70a030ff, 0xe0b030ff],
        M,
    );
}

fn pumpkins(p: &mut P) {
    for (x, y, r, c) in [
        (0.0f32, 0.0f32, 0.26f32, 0xe07820ff_u32),
        (0.34, -0.22, 0.19, 0xf09030ff),
        (0.28, 0.28, 0.21, 0xd86818ff),
        (-0.2, 0.36, 0.17, 0xe8a030ff),
        (-0.24, -0.34, 0.2, 0xe07820ff),
        (0.06, 0.02, 0.16, 0xf0a038ff),
    ] {
        let up = if r == 0.16 { 0.56 } else { r * 0.75 };
        for j in 0..7 {
            let a = j as f32 / 7.0 * TAU;
            ball(
                p,
                [x + a.cos() * r * 0.4, y + a.sin() * r * 0.4, up],
                r * 0.7,
                c,
                M,
            );
        }
        pr(
            p,
            [x, y, up + r * 0.55],
            [x + 0.03, y + 0.03, up + r * 0.95],
            0.03,
            0.02,
            0x587c30ff,
            M,
        );
    }
    for j in 0..6 {
        let a = j as f32 * 1.1;
        ball(
            p,
            [0.5 + a.sin() * 0.08, a.cos() * 0.2, 0.05],
            0.05,
            [0xc82c2cff, 0x88b038ff][j % 2],
            M,
        );
    }
}

fn fir(p: &mut P, b: &mut B) {
    pr(p, [0.0, 0.0, 0.0], [0.0, 0.0, 0.6], 0.12, 0.1, BARK, W);
    let tiers = [
        (0.45f32, 0.86f32),
        (0.95, 0.74),
        (1.45, 0.6),
        (1.95, 0.46),
        (2.45, 0.32),
        (2.9, 0.18),
    ];
    for (n, (z, r)) in tiers.into_iter().enumerate() {
        let m = 16 - n * 2;
        for j in 0..m {
            let a = (j as f32 + n as f32 * 0.5) / m as f32 * TAU;
            let c = [0x1e4c30ff, 0x2c6440ff, 0x265838ff][(j + n) % 3];
            pr(
                p,
                [a.cos() * r * 0.2, a.sin() * r * 0.2, z + 0.6],
                [a.cos() * r, a.sin() * r, z],
                0.11,
                0.07,
                c,
                Mat::Leaf,
            );
            // snow on the tip of the bough, or a bauble under it, or a candle
            let at = [a.cos() * r * 1.02, a.sin() * r * 1.02, z];
            match (j + n) % 3 {
                0 => ball(
                    p,
                    [at[0], at[1], z - 0.06],
                    0.07,
                    [0xd83030ff, 0xe8b838ff, 0x3878c8ff][(j / 3 + n) % 3],
                    Mat::Metal,
                ),
                1 => {
                    pr(
                        p,
                        [at[0], at[1], z + 0.03],
                        [at[0], at[1], z + 0.14],
                        0.025,
                        0.025,
                        0xf4ecdcff,
                        M,
                    );
                    ball(p, [at[0], at[1], z + 0.2], 0.045, 0xffd060ff, G);
                }
                _ => ball(
                    p,
                    [at[0] * 0.94, at[1] * 0.94, z + 0.08],
                    0.075,
                    0xf0f4ffff,
                    M,
                ),
            }
        }
    }
    // the star
    for j in 0..5 {
        let a = PI / 2.0 + j as f32 / 5.0 * TAU;
        pr(
            p,
            [0.05, 0.0, 3.62],
            [0.05, a.cos() * 0.24, 3.62 + a.sin() * 0.24],
            0.06,
            0.012,
            0xffd850ff,
            G,
        );
    }
    gifts(p, b, 0.62);
}

fn gifts(p: &mut P, b: &mut B, out: f32) {
    for (j, (a, s, c, r)) in [
        (0.35f32, 0.17f32, 0xc83038ff_u32, 0xf0d060ff_u32),
        (1.1, 0.13, 0x3868b0ff, 0xf4ecdcff),
        (-0.4, 0.14, 0x3c8c50ff, 0xd83838ff),
        (-1.0, 0.11, 0xe0a838ff, 0x8c2c68ff),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y) = (a.cos() * (out + 0.1), a.sin() * (out + 0.1));
        let h = s * [0.8, 1.1, 0.7, 0.9][j];
        bx(b, [x, y, h], [s, s, h], 0.0, c, M);
        bx(b, [x, y, h], [s * 1.04, 0.025, h * 1.04], 0.0, r, M);
        bx(b, [x, y, h], [0.025, s * 1.04, h * 1.04], 0.0, r, M);
        for t in [-1.0f32, 1.0] {
            ball(p, [x, y + t * 0.05, h * 2.0 + 0.05], 0.045, r, M);
        }
    }
}

fn snowman(p: &mut P) {
    const S: u32 = 0xecf2fcff;
    ball(p, [0.0, 0.0, 0.32], 0.36, S, M);
    ball(p, [0.0, 0.0, 0.82], 0.27, S, M);
    ball(p, [0.0, 0.0, 1.2], 0.19, S, M);
    for y in [-0.07f32, 0.07] {
        ball(p, [0.17, y, 1.25], 0.028, 0x1c1c24ff, Mat::Detail);
    }
    pr(
        p,
        [0.18, 0.0, 1.19],
        [0.36, 0.02, 1.17],
        0.035,
        0.01,
        0xf08028ff,
        M,
    );
    for z in [0.74f32, 0.88] {
        ball(p, [0.27, 0.0, z], 0.03, 0x1c1c24ff, Mat::Detail);
    }
    ring(
        p,
        14,
        0.18,
        1.04,
        0.05,
        &[0xc83038ff, 0xc83038ff, 0xf0e8d8ff],
        M,
    );
    pr(
        p,
        [0.14, 0.13, 1.02],
        [0.24, 0.2, 0.72],
        0.05,
        0.05,
        0xc83038ff,
        M,
    );
    pr(
        p,
        [0.0, 0.0, 1.35],
        [0.0, 0.0, 1.38],
        0.2,
        0.2,
        0x2c2830ff,
        M,
    );
    pr(
        p,
        [0.0, 0.0, 1.38],
        [0.0, 0.0, 1.6],
        0.13,
        0.14,
        0x2c2830ff,
        M,
    );
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.0, s * 0.24, 0.88],
            [0.08, s * 0.56, 1.08],
            0.025,
            0.018,
            BARK,
            W,
        );
        pr(
            p,
            [0.06, s * 0.48, 1.03],
            [0.1, s * 0.58, 0.98],
            0.018,
            0.012,
            BARK,
            W,
        );
    }
}

/// A paper lantern: ribbed, a gilt cap at either end, a light in it.
pub(super) fn paper(p: &mut P, at: V3, r: f32, c: u32) {
    let [x, y, z] = at;
    ball(p, at, r * 0.92, c, G);
    for j in 0..8 {
        let a = j as f32 / 8.0 * TAU;
        let rib = arc(5, |t| {
            let e = (t - 0.5) * 2.4;
            [
                x + a.cos() * r * e.cos(),
                y + a.sin() * r * e.cos(),
                z + r * e.sin(),
            ]
        });
        chain(p, &rib, 0.02, 0.02, 0x8c1c18ff, M);
    }
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [x, y, z + s * r * 0.95],
            [x, y, z + s * (r + 0.05)],
            r * 0.4,
            r * 0.4,
            0xe0b040ff,
            Mat::Metal,
        );
    }
    pr(
        p,
        [x, y, z - r - 0.05],
        [x, y, z - r - 0.25],
        0.03,
        0.05,
        0xd83028ff,
        M,
    );
}

fn rack(p: &mut P) {
    for y in [-0.66f32, 0.66] {
        pr(p, [0.0, y, 0.0], [0.0, y, 2.4], 0.05, 0.05, 0x8c241cff, W);
    }
    for z in [1.35f32, 2.4] {
        pr(
            p,
            [0.0, -0.8, z],
            [0.0, 0.8, z],
            0.045,
            0.045,
            0x8c241cff,
            W,
        );
    }
    for (j, y) in [-0.42f32, 0.0, 0.42].into_iter().enumerate() {
        paper(
            p,
            [0.02, y, 2.05],
            0.17,
            [0xe84028ff, 0xf0a030ff, 0xe84028ff][j],
        );
        paper(
            p,
            [0.02, y, 1.0],
            0.17,
            [0xf0a030ff, 0xe05078ff, 0x48b080ff][j],
        );
    }
}

/// The dragon's head, on its pole; `away` seen from behind.
fn dragon(p: &mut P, away: bool) {
    let s = if away { -1.0 } else { 1.0 };
    let mut q: P = vec![];
    let (red, gold) = (0xd02c20ff, 0xf0c040ff);
    pr(
        &mut q,
        [0.0, 0.0, 0.2],
        [0.0, 0.0, 1.1],
        0.035,
        0.035,
        BARK,
        W,
    );
    ball(&mut q, [0.0, 0.0, 1.42], 0.3, red, M);
    pr(
        &mut q,
        [0.1, 0.0, 1.42],
        [0.5, 0.0, 1.38],
        0.22,
        0.17,
        red,
        M,
    );
    pr(
        &mut q,
        [0.12, 0.0, 1.18],
        [0.48, 0.0, 1.1],
        0.14,
        0.1,
        gold,
        M,
    );
    pr(
        &mut q,
        [0.3, 0.0, 1.24],
        [0.62, 0.0, 1.16],
        0.07,
        0.03,
        0xf07080ff,
        M,
    );
    for y in [-1.0f32, 1.0] {
        ball(&mut q, [0.24, y * 0.17, 1.62], 0.1, 0xf8f4e8ff, M);
        ball(
            &mut q,
            [0.32, y * 0.18, 1.63],
            0.05,
            0x181018ff,
            Mat::Detail,
        );
        ball(&mut q, [0.56, y * 0.1, 1.46], 0.06, gold, M);
        pr(
            &mut q,
            [-0.02, y * 0.14, 1.64],
            [-0.3, y * 0.24, 1.98],
            0.05,
            0.02,
            gold,
            Mat::Metal,
        );
        pr(
            &mut q,
            [0.54, y * 0.12, 1.4],
            [0.62, y * 0.46, 1.5],
            0.022,
            0.01,
            gold,
            M,
        );
        for j in 0..4 {
            let z = 1.18 + j as f32 * 0.14;
            pr(
                &mut q,
                [0.0, y * 0.26, z],
                [-0.16, y * 0.46, z + 0.05],
                0.07,
                0.02,
                [gold, 0x48a870ff][j % 2],
                M,
            );
        }
        for x in [0.24f32, 0.36, 0.48] {
            ball(&mut q, [x, y * 0.13, 1.25], 0.03, 0xf8f4e8ff, M);
        }
    }
    for j in 0..6 {
        ball(
            &mut q,
            [-0.1, 0.0, 1.2 + j as f32 * 0.1],
            0.12,
            [gold, 0xe88028ff][j % 2],
            M,
        );
    }
    // (who has it up)
    pr(
        &mut q,
        [0.0, 0.0, 0.5],
        [0.0, 0.0, 0.95],
        0.13,
        0.15,
        0xe8b030ff,
        Mat::Cloth,
    );
    for y in [-0.07f32, 0.07] {
        pr(
            &mut q,
            [0.0, y, 0.5],
            [y, y, 0.04],
            0.065,
            0.05,
            0x8c241cff,
            Mat::Cloth,
        );
    }
    for q in &mut q {
        for v in [&mut q.a, &mut q.b] {
            (v[0], v[1]) = (v[0] * s, v[1] * s);
        }
    }
    p.append(&mut q);
}
fn hoop(p: &mut P) {
    let (red, gold) = (0xd02c20ff, 0xf0c040ff);
    pr(p, [0.0, 0.0, 0.2], [0.0, 0.0, 1.1], 0.03, 0.03, BARK, W);
    for (n, c) in [red, gold, red, 0xe05028ff, gold].into_iter().enumerate() {
        let x = -0.42 + n as f32 * 0.21;
        let hump = arc(9, |t| {
            let a = t * PI;
            [x, a.cos() * 0.25, 1.12 + a.sin() * 0.3]
        });
        chain(p, &hump, 0.11, 0.11, c, Mat::Cloth);
        pr(
            p,
            [x, 0.0, 1.46],
            [x - 0.08, 0.0, 1.62],
            0.05,
            0.015,
            [0x48a870ff, gold][n % 2],
            M,
        );
    }
    pr(
        p,
        [0.0, 0.0, 0.5],
        [0.0, 0.0, 0.95],
        0.13,
        0.15,
        0xe8b030ff,
        Mat::Cloth,
    );
    for y in [-0.07f32, 0.07] {
        pr(
            p,
            [0.0, y, 0.5],
            [y * 1.6, y, 0.04],
            0.065,
            0.05,
            0x8c241cff,
            Mat::Cloth,
        );
    }
}

fn masks(p: &mut P, b: &mut B) {
    for j in 0..12 {
        let z = j as f32 * 0.2;
        pr(
            p,
            [0.0, 0.0, z],
            [0.0, 0.0, z + 0.2],
            0.06,
            0.06,
            [0x8c2c68ff, 0xf0d060ff][j % 2],
            M,
        );
    }
    bx(b, [0.0, 0.0, 0.05], [0.24, 0.24, 0.05], 0.0, BARK, W);
    for (z, y) in [(2.25f32, 0.34f32), (1.45, 0.4)] {
        pr(p, [0.03, -y, z], [0.03, y, z], 0.03, 0.03, BARK, W);
    }
    for (y, z, c, t) in [
        (-0.3f32, 2.0f32, 0xf4ecdcff_u32, 0xd83848ff_u32),
        (0.3, 2.0, 0xe8b838ff, 0x2c6cb0ff),
        (-0.36, 1.18, 0x2c2834ff, 0xe8b838ff),
        (0.0, 1.62, 0xd83848ff, 0xf4ecdcff),
        (0.36, 1.18, 0xf4ecdcff, 0x3c9c70ff),
    ] {
        pr(
            p,
            [0.08, y - 0.05, z],
            [0.08, y + 0.05, z],
            0.14,
            0.14,
            c,
            M,
        );
        for s in [-1.0f32, 1.0] {
            ball(
                p,
                [0.2, y + s * 0.07, z + 0.03],
                0.035,
                0x14101cff,
                Mat::Detail,
            );
            pr(
                p,
                [0.08, y + s * 0.12, z + 0.12],
                [0.04, y + s * 0.2, z + 0.34],
                0.045,
                0.012,
                t,
                M,
            );
        }
        pr(
            p,
            [0.18, y, z - 0.02],
            [0.34, y, z - 0.12],
            0.04,
            0.012,
            c,
            M,
        );
    }
    ball(p, [0.0, 0.0, 2.5], 0.1, 0xf0c040ff, Mat::Metal);
}

fn basket(p: &mut P) {
    pr(
        p,
        [0.0, 0.0, 0.04],
        [0.0, 0.0, 0.26],
        0.2,
        0.27,
        0xb08848ff,
        W,
    );
    for j in 0..24 {
        let a = j as f32 * 2.4;
        let r = 0.25 * (j as f32 / 24.0).sqrt();
        let c = [
            0xf0c0d0ff, 0xf8e060ff, 0xe05070ff, 0xf4f0f8ff, 0x5c9c40ff, 0xa070d0ff,
        ][j % 6];
        ball(p, [a.cos() * r, a.sin() * r, 0.42 - r * 0.4], 0.07, c, M);
    }
    let bow = arc(9, |t| {
        let a = t * PI;
        [0.0, a.cos() * 0.26, 0.28 + a.sin() * 0.44]
    });
    chain(p, &bow, 0.025, 0.025, 0x8c6430ff, W);
}

/// The lamplighter's handcart: his ladder, his oil, his spare glasses.
fn cart(p: &mut P, b: &mut B) {
    bx(b, [0.0, 0.0, 0.4], [0.5, 0.3, 0.04], 0.0, 0x7c5834ff, W);
    for y in [-0.3f32, 0.3] {
        bx(b, [0.0, y, 0.52], [0.5, 0.025, 0.09], 0.0, 0x35506cff, W);
        pr(
            p,
            [0.45, y * 0.8, 0.42],
            [0.95, y * 0.8, 0.5],
            0.03,
            0.025,
            BARK,
            W,
        );
        // the wheels
        let rim = arc(17, |t| {
            let a = t * TAU;
            [-0.1 + a.cos() * 0.3, y * 1.2, 0.31 + a.sin() * 0.3]
        });
        chain(p, &rim, 0.035, 0.035, 0x4c3420ff, W);
        for j in 0..3 {
            let a = j as f32 / 3.0 * PI;
            let (c, s) = (a.cos() * 0.28, a.sin() * 0.28);
            pr(
                p,
                [-0.1 - c, y * 1.2, 0.31 - s],
                [-0.1 + c, y * 1.2, 0.31 + s],
                0.02,
                0.02,
                0x8c6438ff,
                W,
            );
        }
    }
    pr(p, [0.4, 0.0, 0.0], [0.4, 0.0, 0.4], 0.03, 0.03, BARK, W);
    // the ladder, laid along it and up over the end
    for y in [-0.14f32, 0.14] {
        pr(
            p,
            [-0.95, y, 1.15],
            [0.6, y, 0.6],
            0.03,
            0.03,
            0xb88c54ff,
            W,
        );
    }
    for j in 0..8 {
        let t = (j as f32 + 0.5) / 8.0;
        let (x, z) = (-0.95 + t * 1.55, 1.15 - t * 0.55);
        pr(p, [x, -0.14, z], [x, 0.14, z], 0.022, 0.022, 0xc89c64ff, W);
    }
    // oil cans, a crate of glasses, and a lantern on a hook
    for (x, y, c) in [(0.24f32, 0.2f32, 0x5c7480ff_u32), (0.38, -0.18, 0x8c4430ff)] {
        pr(p, [x, y, 0.44], [x, y, 0.68], 0.1, 0.09, c, Mat::Metal);
        pr(
            p,
            [x, y, 0.68],
            [x + 0.08, y, 0.82],
            0.035,
            0.02,
            c,
            Mat::Metal,
        );
    }
    pr(
        p,
        [-0.44, 0.28, 0.5],
        [-0.44, 0.28, 1.4],
        0.025,
        0.025,
        BARK,
        W,
    );
    pr(
        p,
        [-0.44, 0.28, 1.4],
        [-0.3, 0.34, 1.42],
        0.02,
        0.02,
        BARK,
        W,
    );
    pr(
        p,
        [-0.3, 0.34, 1.12],
        [-0.3, 0.34, 1.34],
        0.08,
        0.06,
        0x3c3840ff,
        Mat::Metal,
    );
    ball(p, [-0.27, 0.37, 1.22], 0.075, 0xffc050ff, G);
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    if !(P_FETE..P_FETE + 19).contains(&kind) {
        return false;
    }
    match kind - P_FETE {
        0 => maypole(p),
        k @ 1..=4 => bonfire(p, k - 1),
        5 => corn_maiden(p),
        6 => table(p, b),
        7 => pumpkins(p),
        8 => fir(p, b),
        9 => snowman(p),
        10 => gifts(p, b, 0.1),
        11 => rack(p),
        12 => dragon(p, false),
        13 => hoop(p),
        14 => masks(p, b),
        15 => paper(p, [0.0, 0.0, 0.4], 0.24, 0xffa040ff),
        16 => basket(p),
        17 => dragon(p, true),
        _ => cart(p, b),
    }
    true
}
