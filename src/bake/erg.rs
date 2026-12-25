//! The Burning Sea's things (`world/erg.rs`): the worms, the spice, the
//! tents, the glass, the salt and the red rock.
use super::china::{arc, ball, bx, chain, pr, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const G: Mat = Mat::Glow;
const S: Mat = Mat::Stone;
const HIDE: [u32; 3] = [0xa8845cff, 0x94704cff, 0xb89468ff];
const DARK: u32 = 0x5c4030ff;
const SPICE: [u32; 3] = [0xe07018ff, 0xf09830ff, 0xb84810ff];
const SAND: [u32; 2] = [0xd8b478ff, 0xc8a064ff];
const RED: [u32; 3] = [0xb0583cff, 0xc06a48ff, 0x984830ff];
const SALT: [u32; 3] = [0xf0f0ecff, 0xdce4e8ff, 0xf8f4ecff];
const POLE: u32 = 0x6a4a30ff;

/// The head, reared up out of the sand and bent over to +x: rings of hide,
/// and at the end of it a round mouth with teeth all the way in.
fn head(p: &mut P, open: f32) {
    let n = 9;
    let neck = arc(n, |t| [-0.5 + t * t * 0.75, 0.0, t * 1.62]);
    for (j, v) in neck.iter().enumerate() {
        let r = 0.62 - j as f32 * 0.012;
        ball(p, *v, r, HIDE[j % 3], M);
        // plates along the back of each ring
        for q in 0..7 {
            let a = TAU * 0.25 + (q as f32 / 6.0) * TAU * 0.5;
            let at = [v[0] + a.cos() * r * 0.8, a.sin() * r * 0.92, v[2] + 0.1];
            ball(
                p,
                at,
                0.15,
                if (q + j) % 2 == 0 { DARK } else { HIDE[1] },
                S,
            );
        }
    }
    // the way it faces: out, and a little up
    let (cx, cz) = (0.42f32, 1.94f32);
    let (ax, az) = (0.86f32, 0.5f32);
    let (ux, uz) = (-az, ax);
    let r = 0.36 + 0.26 * open;
    let at = |a: f32, r: f32, d: f32| {
        [
            cx + ax * d + ux * a.sin() * r,
            a.cos() * r,
            cz + az * d + uz * a.sin() * r,
        ]
    };
    // the lip, the throat
    for j in 0..18 {
        let a = j as f32 / 18.0 * TAU;
        let b = (j + 1) as f32 / 18.0 * TAU;
        pr(p, at(a, r, 0.0), at(b, r, 0.0), 0.15, 0.15, HIDE[j % 3], M);
    }
    pr(
        p,
        at(0.0, 0.0, -0.62),
        at(0.0, 0.0, -0.56),
        r * 0.82,
        r * 0.86,
        0x401410ff,
        M,
    );
    pr(
        p,
        at(0.0, 0.0, -0.3),
        at(0.0, 0.0, -0.26),
        r * 0.46,
        r * 0.46,
        0x180808ff,
        M,
    );
    for (row, m) in [(0usize, 15usize), (1, 10)] {
        for j in 0..m {
            let a = (j as f32 + row as f32 * 0.5) / m as f32 * TAU;
            let (r0, r1) = [(r * 0.96, r * 0.5), (r * 0.72, r * 0.34)][row];
            let d = 0.1 - row as f32 * 0.03;
            pr(
                p,
                at(a, r0, d),
                at(a, r1, d + 0.12),
                0.05,
                0.008,
                0xf4e8ccff,
                Mat::Bone,
            );
        }
    }
}
fn ring_of(p: &mut P, r: f32) {
    ball(p, [0.0, 0.0, r], r, HIDE[0], M);
    for q in 0..16 {
        let a = q as f32 / 16.0 * TAU;
        ball(
            p,
            [a.cos() * r * 0.86, a.sin() * r * 0.86, r * 1.08],
            r * 0.24,
            [HIDE[2], DARK][q % 2],
            S,
        );
        ball(
            p,
            [a.cos() * r * 0.8, a.sin() * r * 0.8, r * 0.62],
            r * 0.24,
            HIDE[1],
            M,
        );
    }
    for q in 0..8 {
        let a = q as f32 / 8.0 * TAU;
        ball(
            p,
            [a.cos() * r * 0.45, a.sin() * r * 0.45, r * 1.84],
            r * 0.22,
            [DARK, HIDE[2]][q % 2],
            S,
        );
    }
}
fn spice(p: &mut P, n: usize, wide: f32) {
    for j in 0..n {
        let a = j as f32 * 2.4;
        let r = wide * (j as f32 / n as f32).sqrt();
        let s = 0.07 + (j * 7 % 5) as f32 * 0.02;
        ball(p, [a.cos() * r, a.sin() * r, 0.02], s, SPICE[j % 3], M);
        if j % 4 == 0 {
            // it comes up in little crusts, like petals
            pr(
                p,
                [a.cos() * r, a.sin() * r, 0.03],
                [a.cos() * r * 1.05, a.sin() * r * 1.05, 0.2],
                0.05,
                0.012,
                0xffc860ff,
                M,
            );
        }
    }
}
fn tent(p: &mut P, b: &mut B, cloth: [u32; 2], trim: u32) {
    // long and low, held up on poles, one side propped open to +x
    // (strips of it, sewn edge to edge, sagging between the poles)
    let (nx, ny) = (12, 22);
    let top = |u: f32, v: f32| {
        let peak = (v * 3.0 * std::f32::consts::PI).sin().abs().powf(0.7);
        let slope = if u < 0.42 {
            u / 0.42
        } else {
            1.0 - (u - 0.42) * 0.62
        };
        0.06 + (0.52 + 0.4 * peak) * slope.clamp(0.0, 1.0).powf(0.75)
    };
    for j in 0..ny {
        let v = (j as f32 + 0.5) / ny as f32;
        let line = arc(nx, |u| [-0.82 + u * 1.42, -0.98 + v * 1.96, top(u, v)]);
        let c = if j % 7 == 3 { trim } else { cloth[(j / 2) % 2] };
        chain(p, &line, 0.055, 0.055, c, Mat::Cloth);
    }
    for y in [-0.92f32, -0.32, 0.32, 0.92] {
        pr(p, [0.62, y, 0.0], [0.56, y, 0.62], 0.03, 0.025, POLE, W);
        pr(p, [0.56, y, 0.6], [0.78, y, 0.0], 0.01, 0.01, 0xc8b088ff, M);
    }
    // rugs and a tray within
    bx(
        b,
        [0.1, 0.0, 0.02],
        [0.42, 0.7, 0.015],
        0.0,
        0x9c3428ff,
        Mat::Cloth,
    );
    for y in [-0.45f32, 0.0, 0.45] {
        ball(
            p,
            [0.3, y, 0.1],
            0.11,
            [0xd8a038ff, 0x2c6c78ff, 0xb8482cff][((y + 1.0) * 2.0) as usize % 3],
            Mat::Cloth,
        );
    }
}
fn glass(p: &mut P, n: usize, high: f32) {
    for j in 0..n {
        let a = j as f32 * 2.4 + 0.4;
        let r = 0.36 * (j as f32 / n as f32).sqrt();
        let h = high * (1.0 - r * 1.5) * (0.7 + (j * 5 % 7) as f32 * 0.06);
        let foot = [a.cos() * r, a.sin() * r, 0.0];
        let mid = [a.cos() * (r + 0.06), a.sin() * (r + 0.06), h * 0.55];
        let tip = [a.cos() * (r + 0.2), a.sin() * (r + 0.2), h];
        let c = [0x58a890ff, 0x7cc8a8ff, 0x3c8480ff][j % 3];
        pr(p, foot, mid, 0.13, 0.085, c, Mat::Metal);
        pr(p, mid, tip, 0.085, 0.012, 0xa0e8c8ff, Mat::Metal);
    }
    for j in 0..8 {
        let a = j as f32 / 8.0 * TAU;
        ball(
            p,
            [a.cos() * 0.5, a.sin() * 0.5, 0.02],
            0.07,
            SAND[j % 2],
            M,
        );
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    let Some(k) = kind.checked_sub(P_ERG).filter(|k| *k < N_ERG) else {
        return false;
    };
    match k {
        0..=2 => head(p, k as f32 / 2.0),
        3 => ring_of(p, 0.66),
        4 => ring_of(p, 0.36),
        // the sand going up over its back
        5 => {
            for j in 0..26 {
                let a = j as f32 * 2.4;
                let r = 0.86 * (j as f32 / 26.0).sqrt();
                let h = 0.34 * (1.0 - r / 0.95);
                ball(p, [a.cos() * r, a.sin() * r, h], 0.24, SAND[j % 2], M);
            }
            for j in 0..7 {
                let a = j as f32 * 0.9;
                ball(p, [a.cos() * 0.3, a.sin() * 0.3, 0.5], 0.08, 0xe8c890ff, M);
            }
        }
        6 => spice(p, 16, 0.34),
        7 => spice(p, 46, 0.62),
        // heaped for sale, in cones, in bowls
        8 => {
            for (j, c) in [
                SPICE[0], 0xd8a828ff, 0xa02c20ff, SPICE[1], 0x6c7c34ff, 0xc83c18ff,
            ]
            .into_iter()
            .enumerate()
            {
                let (x, y) = ([-0.24f32, 0.24][j % 2], -0.46 + (j / 2) as f32 * 0.46);
                pr(p, [x, y, 0.0], [x, y, 0.2], 0.17, 0.21, 0x8c6038ff, W);
                pr(p, [x, y, 0.2], [x, y, 0.5], 0.19, 0.02, c, M);
            }
        }
        9 => tent(p, b, [0x2c2624ff, 0x38302cff], 0xc8b490ff),
        10 => tent(p, b, [0x28407cff, 0x203468ff], 0xe0a838ff),
        11 => glass(p, 6, 0.9),
        12 => glass(p, 13, 2.1),
        // a drum as wide as a man is tall
        13 => {
            pr(
                p,
                [0.0, 0.0, 0.12],
                [0.0, 0.0, 0.66],
                0.42,
                0.56,
                0x9c4c28ff,
                W,
            );
            pr(
                p,
                [0.0, 0.0, 0.66],
                [0.0, 0.0, 0.7],
                0.54,
                0.54,
                0xe8d8b0ff,
                M,
            );
            for j in 0..12 {
                let a = j as f32 / 12.0 * TAU;
                let q = a + TAU / 24.0;
                pr(
                    p,
                    [a.cos() * 0.57, a.sin() * 0.57, 0.64],
                    [q.cos() * 0.44, q.sin() * 0.44, 0.14],
                    0.018,
                    0.018,
                    0xe0c890ff,
                    M,
                );
                ball(
                    p,
                    [a.cos() * 0.57, a.sin() * 0.57, 0.66],
                    0.05,
                    0xd8a83cff,
                    Mat::Metal,
                );
            }
            for y in [-0.12f32, 0.14] {
                pr(
                    p,
                    [-0.2, y, 0.76],
                    [0.34, y * 1.6, 0.76],
                    0.025,
                    0.025,
                    POLE,
                    W,
                );
                ball(p, [0.38, y * 1.6, 0.77], 0.07, 0xd8c8a8ff, M);
            }
        }
        14 => {
            for (j, (x, y, z)) in [
                (-0.3f32, -0.3f32, 0.17f32),
                (0.3, -0.28, 0.17),
                (-0.28, 0.32, 0.17),
                (0.32, 0.3, 0.17),
                (0.0, -0.3, 0.52),
                (-0.05, 0.28, 0.52),
                (0.0, 0.0, 0.87),
            ]
            .into_iter()
            .enumerate()
            {
                bx(
                    b,
                    [x, y, z],
                    [0.27, 0.25, 0.165],
                    j as f32 * 0.07,
                    SALT[j % 3],
                    S,
                );
            }
        }
        // what the wind has made of the salt
        15 => {
            for j in 0..11 {
                let z = j as f32 * 0.19;
                let r = 0.3 - 0.13 * (z * 2.1).sin().abs() - z * 0.03;
                ball(
                    p,
                    [(z * 1.7).sin() * 0.09, (z * 1.3).cos() * 0.07, z + 0.1],
                    r,
                    SALT[j % 3],
                    S,
                );
            }
            for j in 0..7 {
                let a = j as f32 * 0.9;
                pr(
                    p,
                    [a.cos() * 0.3, a.sin() * 0.3, 0.0],
                    [a.cos() * 0.42, a.sin() * 0.42, 0.3],
                    0.08,
                    0.02,
                    SALT[1],
                    S,
                );
            }
        }
        // pillars, a broken gable, an urn over it: all one rock
        16 => {
            bx(b, [-0.16, 0.0, 1.2], [0.16, 0.98, 1.2], 0.0, RED[2], S);
            bx(b, [0.06, 0.0, 0.07], [0.3, 1.02, 0.07], 0.0, RED[1], S);
            for y in [-0.84f32, -0.42, 0.42, 0.84] {
                pr(p, [0.16, y, 0.14], [0.16, y, 1.22], 0.1, 0.085, RED[1], S);
                bx(b, [0.16, y, 1.27], [0.13, 0.13, 0.05], 0.0, RED[0], S);
            }
            bx(b, [0.02, 0.0, 0.62], [0.05, 0.24, 0.5], 0.0, 0x1c1010ff, M);
            bx(b, [0.1, 0.0, 1.4], [0.24, 1.02, 0.07], 0.0, RED[1], S);
            for s in [-1.0f32, 1.0] {
                pr(
                    p,
                    [0.14, s * 0.98, 1.52],
                    [0.14, s * 0.4, 1.86],
                    0.07,
                    0.07,
                    RED[1],
                    S,
                );
                pr(
                    p,
                    [0.14, s * 0.4, 1.5],
                    [0.14, s * 0.4, 2.2],
                    0.075,
                    0.065,
                    RED[0],
                    S,
                );
            }
            for j in 0..5 {
                let r = [0.24f32, 0.26, 0.24, 0.16, 0.1][j];
                ball(p, [0.06, 0.0, 1.62 + j as f32 * 0.18], r, RED[j % 3], S);
            }
            ball(p, [0.06, 0.0, 2.56], 0.12, 0xd8a050ff, S);
            bx(b, [0.08, 0.0, 2.24], [0.12, 0.5, 0.05], 0.0, RED[1], S);
        }
        17 => {
            bx(b, [0.0, 0.0, 0.1], [0.42, 0.42, 0.1], 0.0, RED[2], S);
            let coil = arc(30, |t| {
                let a = t * TAU * 2.3;
                [
                    a.cos() * (0.32 - t * 0.12),
                    a.sin() * (0.32 - t * 0.12),
                    0.24 + t * 1.24,
                ]
            });
            for (j, v) in coil.iter().enumerate() {
                ball(p, *v, 0.13 + 0.01 * (j % 2) as f32, RED[j % 3], S);
            }
            let v = coil[29];
            pr(
                p,
                v,
                [v[0] + 0.26, v[1] + 0.05, v[2] + 0.16],
                0.14,
                0.2,
                RED[1],
                S,
            );
            pr(
                p,
                [v[0] + 0.24, v[1] + 0.05, v[2] + 0.15],
                [v[0] + 0.33, v[1] + 0.06, v[2] + 0.2],
                0.12,
                0.12,
                0x301010ff,
                M,
            );
        }
        18 => {
            let tooth = arc(14, |t| {
                [0.1 - (t * 1.7).sin() * 0.36 + t * 0.3, 0.0, t * 2.3]
            });
            chain(p, &tooth, 0.24, 0.02, 0xe8dcc0ff, Mat::Bone);
            for j in 0..9 {
                let a = j as f32 / 9.0 * TAU;
                ball(
                    p,
                    [0.1 + a.cos() * 0.34, a.sin() * 0.34, 0.06],
                    0.12,
                    SAND[j % 2],
                    S,
                );
            }
            for j in 0..5 {
                let a = j as f32 / 5.0 * TAU;
                pr(
                    p,
                    [tooth[5][0] + a.cos() * 0.2, a.sin() * 0.2, 0.84],
                    [tooth[5][0] + a.cos() * 0.26, a.sin() * 0.26, 0.5],
                    0.03,
                    0.02,
                    [0x28407cff, 0xb8382cff][j % 2],
                    Mat::Cloth,
                );
            }
        }
        19 => {
            for y in [-0.68f32, 0.68] {
                pr(p, [0.0, y, 0.0], [0.0, y, 1.3], 0.04, 0.035, POLE, W);
            }
            pr(
                p,
                [0.0, -0.7, 1.26],
                [0.0, 0.7, 1.26],
                0.025,
                0.025,
                POLE,
                W,
            );
            for (j, c) in [0xa83028ff_u32, 0x2c5c74ff, 0xc89030ff]
                .into_iter()
                .enumerate()
            {
                let y = -0.42 + j as f32 * 0.42;
                bx(b, [0.0, y, 0.82], [0.025, 0.18, 0.43], 0.0, c, Mat::Cloth);
                for q in 0..3 {
                    let z = 0.52 + q as f32 * 0.3;
                    pr(
                        p,
                        [0.03, y - 0.07, z],
                        [0.03, y + 0.07, z],
                        0.06,
                        0.06,
                        [0xf0dca8ff, 0x3c1c18ff][q % 2],
                        Mat::Cloth,
                    );
                }
                bx(
                    b,
                    [0.0, y, 0.37],
                    [0.02, 0.17, 0.03],
                    0.0,
                    0xe8dcb8ff,
                    Mat::Cloth,
                );
            }
        }
        20 => {
            for y in [-0.6f32, 0.0, 0.6] {
                pr(p, [0.0, y, 0.0], [0.0, y, 1.9], 0.035, 0.03, POLE, W);
            }
            for (j, c) in [0x28407cff_u32, 0xe07820ff].into_iter().enumerate() {
                for q in 0..7 {
                    let t = q as f32 / 6.0;
                    let y = -0.6 + j as f32 * 0.6 + t * 0.6;
                    let sag = 0.3 * (t * std::f32::consts::PI).sin();
                    pr(
                        p,
                        [0.0, y, 1.84 - sag * 0.4],
                        [0.1 * (t * 9.0).sin(), y, 0.66 - sag * 0.5],
                        0.06,
                        0.06,
                        c,
                        Mat::Cloth,
                    );
                }
            }
        }
        21 => {
            for (x, y) in [(-0.4f32, -0.55f32), (-0.4, 0.55), (0.4, -0.55), (0.4, 0.55)] {
                pr(
                    p,
                    [x, y, 0.0],
                    [x, y, if x < 0.0 { 1.3 } else { 1.06 }],
                    0.035,
                    0.03,
                    POLE,
                    W,
                );
            }
            for j in 0..9 {
                let y = -0.62 + j as f32 * 0.155;
                pr(
                    p,
                    [-0.46, y, 1.36],
                    [0.5, y, 1.06],
                    0.08,
                    0.08,
                    [0xe8d8b0ff, 0xb8482cff][j % 2],
                    Mat::Cloth,
                );
            }
            for j in 0..5 {
                let (x, y) = ([-0.15f32, 0.18][j % 2], -0.44 + j as f32 * 0.22);
                pr(
                    p,
                    [x, y, 0.06],
                    [x, y, 0.34],
                    0.1,
                    0.14,
                    [0xb87048ff, 0xa05c38ff][j % 2],
                    M,
                );
                pr(p, [x, y, 0.34], [x, y, 0.48], 0.13, 0.06, 0xb87048ff, M);
            }
        }
        // she has lain here so long that the wind has had her nose
        23 => {
            const STONE: [u32; 3] = [0xd0b080ff, 0xc0a070ff, 0xdcc090ff];
            bx(b, [-0.1, 0.0, 0.09], [1.15, 0.46, 0.09], 0.0, STONE[1], S);
            for (x, r) in [
                (-0.86f32, 0.34f32),
                (-0.5, 0.33),
                (-0.14, 0.32),
                (0.2, 0.36),
            ] {
                ball(
                    p,
                    [x, 0.0, 0.46],
                    r,
                    STONE[((x + 1.0) * 4.0) as usize % 3],
                    S,
                );
            }
            for y in [-0.24f32, 0.24] {
                pr(p, [0.2, y, 0.3], [0.98, y, 0.26], 0.13, 0.12, STONE[2], S);
                pr(
                    p,
                    [-0.95, y * 1.3, 0.4],
                    [-0.6, y * 1.5, 0.26],
                    0.2,
                    0.16,
                    STONE[1],
                    S,
                );
            }
            pr(
                p,
                [0.28, 0.0, 0.6],
                [0.36, 0.0, 1.06],
                0.27,
                0.2,
                STONE[0],
                S,
            );
            ball(p, [0.42, 0.0, 1.26], 0.2, STONE[2], S);
            for (j, y) in [-0.25f32, 0.25].into_iter().enumerate() {
                pr(
                    p,
                    [0.32, y, 1.32],
                    [0.36, y * 1.25, 0.92],
                    0.09,
                    0.13,
                    [0xc8a468ff, 0xb89458ff][j],
                    S,
                );
            }
            pr(
                p,
                [0.28, -0.2, 1.44],
                [0.28, 0.2, 1.44],
                0.14,
                0.14,
                0xc8a468ff,
                S,
            );
            for y in [-0.08f32, 0.08] {
                ball(p, [0.6, y, 1.3], 0.032, 0x4c3824ff, Mat::Detail);
            }
            pr(
                p,
                [0.6, -0.06, 1.16],
                [0.6, 0.06, 1.16],
                0.02,
                0.02,
                0x7c6040ff,
                Mat::Detail,
            );
        }
        24 => {
            bx(b, [0.0, 0.0, 0.1], [0.32, 0.32, 0.1], 0.0, 0xa88c64ff, S);
            for j in 0..12 {
                let z = 0.3 + j as f32 * 0.2;
                let r = 0.2 - j as f32 * 0.006;
                bx(
                    b,
                    [0.0, 0.0, z],
                    [r, r, 0.1],
                    0.0,
                    [0xc8a878ff, 0xd0b284ff][j % 2],
                    S,
                );
                for q in 0..2 {
                    let y = (q as f32 - 0.5) * 0.14;
                    ball(p, [r, y, z], 0.03, 0x6c5030ff, Mat::Detail);
                }
            }
            pr(
                p,
                [0.0, 0.0, 2.6],
                [0.0, 0.0, 2.94],
                0.16,
                0.01,
                0xe8b848ff,
                Mat::Metal,
            );
        }
        // a money-changer's table: a green cloth, coin in heaps, small scales
        26 => {
            bx(b, [0.0, 0.0, 0.62], [0.36, 0.72, 0.04], 0.0, 0x7a5230ff, W);
            for (x, y) in [
                (-0.28f32, -0.62f32),
                (0.28, -0.62),
                (-0.28, 0.62),
                (0.28, 0.62),
            ] {
                pr(p, [x, y, 0.0], [x, y, 0.6], 0.045, 0.045, POLE, W);
            }
            bx(
                b,
                [0.0, 0.0, 0.67],
                [0.4, 0.76, 0.015],
                0.0,
                0x20604cff,
                Mat::Cloth,
            );
            bx(
                b,
                [0.4, 0.0, 0.52],
                [0.012, 0.76, 0.15],
                0.0,
                0x2c7c60ff,
                Mat::Cloth,
            );
            for j in 0..9 {
                let y = -0.68 + j as f32 * 0.17;
                ball(p, [0.41, y, 0.36], 0.035, 0xe8b848ff, Mat::Metal);
            }
            for j in 0..11 {
                let f = j as f32;
                let (x, y) = (
                    -0.2 + (f * 0.73).fract() * 0.5,
                    -0.6 + (f * 0.381).fract() * 0.72,
                );
                let tall = 0.05 + (f * 0.27).fract() * 0.17;
                let c = if j % 4 == 0 { 0xd8dce4ff } else { 0xf0c040ff };
                pr(
                    p,
                    [x, y, 0.69],
                    [x, y, 0.69 + tall],
                    0.06,
                    0.06,
                    c,
                    Mat::Metal,
                );
            }
            let (x, y) = (-0.05f32, 0.46f32);
            pr(
                p,
                [x, y, 0.68],
                [x, y, 1.2],
                0.03,
                0.025,
                0xb08c40ff,
                Mat::Metal,
            );
            pr(
                p,
                [x, y - 0.24, 1.16],
                [x, y + 0.24, 1.22],
                0.02,
                0.02,
                0xd8a83cff,
                Mat::Metal,
            );
            for (dy, z) in [(-0.24f32, 1.16f32), (0.24, 1.22)] {
                pr(
                    p,
                    [x, y + dy, z],
                    [x, y + dy, z - 0.26],
                    0.008,
                    0.008,
                    0xb08c40ff,
                    M,
                );
                pr(
                    p,
                    [x, y + dy, z - 0.26],
                    [x, y + dy, z - 0.29],
                    0.11,
                    0.08,
                    0xe0b448ff,
                    Mat::Metal,
                );
            }
            bx(
                b,
                [-0.3, -0.2, 0.17],
                [0.16, 0.24, 0.16],
                0.0,
                0x5c3420ff,
                W,
            );
            pr(
                p,
                [-0.14, -0.2, 0.2],
                [-0.13, -0.2, 0.2],
                0.05,
                0.05,
                0xe8b848ff,
                Mat::Metal,
            );
        }
        // more than there was room for: bales, chests, a carpet, a gilt jar
        27 => {
            for (x, y, z, c) in [
                (-0.3f32, -0.4f32, 0.24f32, 0xd8ccb0ffu32),
                (-0.3, 0.16, 0.24, 0xc8b48cff),
                (-0.32, -0.12, 0.7, 0xe4dac0ff),
            ] {
                bx(b, [x, y, z], [0.26, 0.25, 0.22], 0.0, c, Mat::Cloth);
                for d in [-0.12f32, 0.12] {
                    pr(
                        p,
                        [x + 0.27, y + d, z - 0.22],
                        [x + 0.27, y + d, z + 0.22],
                        0.02,
                        0.02,
                        0x7a5a34ff,
                        M,
                    );
                    pr(
                        p,
                        [x + 0.27, y + d, z + 0.23],
                        [x - 0.27, y + d, z + 0.23],
                        0.02,
                        0.02,
                        0x7a5a34ff,
                        M,
                    );
                }
            }
            // a chest with its lid up, and what is in it
            bx(b, [0.3, -0.3, 0.17], [0.2, 0.3, 0.16], 0.0, 0x7c4424ff, W);
            bx(b, [0.12, -0.3, 0.52], [0.05, 0.31, 0.2], 0.0, 0x8c5430ff, W);
            for y in [-0.52f32, -0.08] {
                pr(
                    p,
                    [0.51, y, 0.02],
                    [0.51, y, 0.34],
                    0.025,
                    0.025,
                    0xc8a040ff,
                    Mat::Metal,
                );
            }
            for j in 0..12 {
                let f = j as f32;
                let q = [
                    0.2 + (f * 0.73).fract() * 0.24,
                    -0.54 + (f * 0.381).fract() * 0.48,
                    0.34 + (f * 0.7).fract() * 0.08,
                ];
                ball(
                    p,
                    q,
                    0.055,
                    [0xf8c840ff, 0xe8a830ff, 0xf0e8e0ff][j % 3],
                    Mat::Metal,
                );
            }
            // a carpet, rolled and leaning
            pr(
                p,
                [0.34, 0.5, 0.08],
                [-0.26, 0.56, 1.16],
                0.12,
                0.12,
                0xa83024ff,
                Mat::Cloth,
            );
            for t in [0.08f32, 0.3, 0.7, 0.92] {
                let q = [0.34 - 0.6 * t, 0.5 + 0.06 * t, 0.08 + 1.08 * t];
                pr(
                    p,
                    q,
                    [q[0] - 0.02, q[1], q[2] + 0.036],
                    0.132,
                    0.132,
                    0xe8b848ff,
                    Mat::Cloth,
                );
            }
            for j in 0..7 {
                let t = j as f32 / 6.0;
                ball(
                    p,
                    [0.42, 0.2, 0.08 + t * 0.44],
                    0.06 + 0.1 * (t * 2.6).sin(),
                    0x2c6c80ff,
                    Mat::Metal,
                );
            }
            pr(
                p,
                [0.42, 0.2, 0.56],
                [0.42, 0.2, 0.6],
                0.09,
                0.1,
                0xe8b848ff,
                Mat::Metal,
            );
        }
        // a stall with nothing on it: a torn awning, a broken leg, a cobweb
        28 => {
            for (x, y, top) in [
                (-0.4f32, -0.8f32, 1.5f32),
                (-0.4, 0.8, 1.42),
                (0.4, -0.8, 1.2),
            ] {
                pr(p, [x, y, 0.0], [x, y, top], 0.045, 0.04, POLE, W);
            }
            pr(p, [0.42, 0.8, 0.0], [0.56, 0.72, 0.6], 0.045, 0.04, POLE, W);
            for j in 0..4 {
                let x = -0.3 + j as f32 * 0.2;
                if j != 2 {
                    pr(
                        p,
                        [x, -0.82, 0.62],
                        [x, 0.8, 0.5],
                        0.07,
                        0.07,
                        [0x8a7458ff, 0x786448ff][j % 2],
                        W,
                    );
                }
            }
            // the awning, faded, in rags
            for j in 0..9 {
                let y = -0.84 + j as f32 * 0.21;
                let c = [0xb08c74ff, 0xd0c0a4ff][j % 2];
                let far = [0.5f32, 0.34, 0.52, 0.1, 0.44, 0.5, -0.1, 0.2, 0.02][j];
                let z = |x: f32| 1.5 - (x + 0.44) * 0.36 - y.max(0.0) * 0.12;
                pr(
                    p,
                    [-0.44, y, z(-0.44)],
                    [far, y, z(far)],
                    0.085,
                    0.07,
                    c,
                    Mat::Cloth,
                );
                if j % 3 != 1 {
                    pr(
                        p,
                        [far, y, z(far)],
                        [far + 0.05, y + 0.03, z(far) - 0.24],
                        0.05,
                        0.015,
                        c,
                        Mat::Cloth,
                    );
                }
            }
            bx(b, [0.1, 0.3, 0.1], [0.17, 0.2, 0.1], 0.5, 0x6c5a40ff, W);
            pr(
                p,
                [-0.34, -0.78, 1.3],
                [-0.1, -0.78, 0.66],
                0.008,
                0.008,
                0xe0e0e0ff,
                M,
            );
            pr(
                p,
                [-0.34, -0.78, 1.0],
                [0.1, -0.78, 0.66],
                0.008,
                0.008,
                0xe0e0e0ff,
                M,
            );
        }
        // a mat, a bowl, three coins and a crutch
        29 => {
            for j in 0..9 {
                let y = -0.44 + j as f32 * 0.11;
                pr(
                    p,
                    [-0.34, y, 0.02],
                    [0.34, y, 0.02],
                    0.05,
                    0.05,
                    [0xa88850ff, 0x8c6c3cff, 0xb89860ff][j % 3],
                    M,
                );
            }
            for j in 0..6 {
                let y = -0.4 + j as f32 * 0.16;
                pr(
                    p,
                    [0.36, y, 0.02],
                    [0.46, y + 0.02, 0.01],
                    0.02,
                    0.01,
                    0x8c6c3cff,
                    M,
                );
            }
            let rim = arc(14, |t| {
                [
                    0.12 + (t * TAU).cos() * 0.15,
                    0.1 + (t * TAU).sin() * 0.15,
                    0.2,
                ]
            });
            chain(p, &rim, 0.03, 0.03, 0x7c5434ff, W);
            pr(
                p,
                [0.12, 0.1, 0.08],
                [0.12, 0.1, 0.16],
                0.08,
                0.14,
                0x6a4428ff,
                W,
            );
            for (x, y) in [(0.1f32, 0.06f32), (0.16, 0.13), (0.06, 0.15)] {
                ball(p, [x, y, 0.22], 0.035, 0xe8b848ff, Mat::Metal);
            }
            pr(
                p,
                [-0.3, -0.5, 0.08],
                [0.3, -0.62, 0.08],
                0.028,
                0.028,
                POLE,
                W,
            );
            pr(
                p,
                [-0.36, -0.62, 0.08],
                [-0.28, -0.38, 0.08],
                0.035,
                0.035,
                POLE,
                W,
            );
        }
        // a board with all that is owed nailed on it, one over another
        30 => {
            for y in [-0.6f32, 0.6] {
                pr(p, [0.0, y, 0.0], [0.0, y, 1.66], 0.055, 0.05, POLE, W);
            }
            for j in 0..5 {
                let z = 0.66 + j as f32 * 0.19;
                bx(
                    b,
                    [0.03, 0.0, z],
                    [0.03, 0.68, 0.09],
                    0.0,
                    [0x7c5c3cff, 0x8a6844ff][j % 2],
                    W,
                );
            }
            for q in [-1.0f32, 1.0] {
                pr(
                    p,
                    [0.04, 0.0, 1.8],
                    [0.04, q * 0.78, 1.62],
                    0.07,
                    0.06,
                    0x5c4430ff,
                    W,
                );
            }
            for j in 0..13 {
                let f = j as f32;
                let y = -0.5 + (f * 0.381).fract();
                let z = 0.72 + (f * 0.73).fract() * 0.68;
                let x = 0.075 + j as f32 * 0.003;
                let c = [0xf0e8d0ff, 0xe4d8b8ff, 0xf8f0dcff, 0xe8c8b0ff][j % 4];
                bx(b, [x, y, z], [0.006, 0.1, 0.13], 0.0, c, M);
                for k in 0..3 {
                    let l = z + 0.07 - k as f32 * 0.05;
                    pr(
                        p,
                        [x + 0.01, y - 0.06, l],
                        [x + 0.01, y + 0.02 + k as f32 * 0.015, l],
                        0.008,
                        0.008,
                        0x4c4038ff,
                        M,
                    );
                }
                ball(p, [x + 0.015, y, z + 0.12], 0.016, 0x50545cff, Mat::Metal);
                if j % 5 == 1 {
                    ball(
                        p,
                        [x + 0.015, y + 0.05, z - 0.09],
                        0.032,
                        0xc02c24ff,
                        Mat::Metal,
                    );
                }
            }
        }
        // an elven table: a silver awning on curved poles, starglass that has
        // its own light, moonpetals in a bowl, a bar of moonsilver
        31 => {
            for y in [-0.62f32, 0.62] {
                let v = arc(9, |t| [-0.26 - 0.1 * (t * 3.0).sin(), y, t * 1.62]);
                chain(p, &v, 0.035, 0.03, 0xe8ecf4ff, Mat::Metal);
                let v = arc(6, |t| {
                    [-0.27 + 0.62 * t, y, 1.62 + 0.1 * (t * PI).sin() - 0.12 * t]
                });
                chain(p, &v, 0.03, 0.022, 0xe8ecf4ff, Mat::Metal);
                let c = [0.38, y, 1.36];
                pr(p, [0.35, y, 1.5], c, 0.01, 0.01, 0xc8d0e0ff, Mat::Metal);
                ball(p, c, 0.07, 0xc8e8ffff, G);
            }
            for j in 0..11 {
                let y = -0.65 + j as f32 * 0.13;
                let sag = 0.05 * (1.0 - (y / 0.65).powi(2));
                let c = [0xb8c8e8ff, 0xd8e0f4ff, 0x98b0d8ff][j % 3];
                let v = arc(7, |t| {
                    [
                        -0.3 + 0.72 * t,
                        y,
                        1.66 + 0.1 * (t * PI).sin() - 0.12 * t - sag,
                    ]
                });
                chain(p, &v, 0.075, 0.07, c, Mat::Cloth);
                pr(
                    p,
                    [0.42, y, 1.53 - sag],
                    [0.45, y, 1.42 - sag],
                    0.045,
                    0.012,
                    c,
                    Mat::Cloth,
                );
            }
            // the board, on legs like roots
            bx(b, [0.0, 0.0, 0.62], [0.3, 0.6, 0.035], 0.0, 0xd8d0c0ff, W);
            for (x, y) in [(-0.2f32, -0.46f32), (0.2, -0.46), (-0.2, 0.46), (0.2, 0.46)] {
                let v = arc(6, |t| {
                    [
                        x * (1.3 - 0.5 * (t * 2.6).sin()),
                        y * (1.12 - 0.14 * (t * 2.6).sin()),
                        t * 0.6,
                    ]
                });
                chain(p, &v, 0.05, 0.035, 0xb8a888ff, W);
            }
            for (j, (x, y)) in [
                (-0.08f32, -0.42f32),
                (0.12, -0.26),
                (-0.12, -0.14),
                (0.14, -0.46),
            ]
            .into_iter()
            .enumerate()
            {
                let h = 0.16 + 0.05 * (j % 3) as f32;
                pr(
                    p,
                    [x, y, 0.66],
                    [x + 0.02, y, 0.66 + h],
                    0.06,
                    0.012,
                    [0x88c8f8ff, 0xc0e8ffff, 0xa0b0ffff][j % 3],
                    G,
                );
            }
            pr(
                p,
                [0.04, 0.14, 0.66],
                [0.04, 0.14, 0.74],
                0.08,
                0.15,
                0xc8d0dcff,
                Mat::Metal,
            );
            for j in 0..9 {
                let a = j as f32 * 2.4;
                let r = 0.03 + 0.011 * j as f32;
                ball(
                    p,
                    [0.04 + a.cos() * r, 0.14 + a.sin() * r, 0.79],
                    0.04,
                    [0xf4e8ffff, 0xd8c8ffff][j % 2],
                    M,
                );
            }
            for (x, y, z) in [
                (0.0f32, 0.42f32, 0.69f32),
                (0.13, 0.44, 0.69),
                (0.06, 0.43, 0.76),
            ] {
                pr(
                    p,
                    [x, y - 0.09, z],
                    [x, y + 0.09, z],
                    0.04,
                    0.04,
                    0xc8dcffff,
                    Mat::Metal,
                );
            }
        }
        // for weighing hearts: a feather in the one pan, and nothing yet in
        // the other
        25 => {
            bx(b, [0.0, 0.0, 0.08], [0.34, 0.34, 0.08], 0.0, 0x8c6c40ff, S);
            pr(
                p,
                [0.0, 0.0, 0.1],
                [0.0, 0.0, 1.9],
                0.07,
                0.05,
                0xd8a83cff,
                Mat::Metal,
            );
            ball(p, [0.0, 0.0, 1.98], 0.1, 0xf0c850ff, Mat::Metal);
            pr(
                p,
                [0.0, -0.86, 1.86],
                [0.0, 0.86, 1.74],
                0.035,
                0.035,
                0xd8a83cff,
                Mat::Metal,
            );
            for (y, top) in [(-0.86f32, 1.86f32), (0.86, 1.74)] {
                let low = top - 0.9;
                for j in 0..3 {
                    let a = j as f32 / 3.0 * TAU;
                    pr(
                        p,
                        [0.0, y, top],
                        [a.cos() * 0.3, y + a.sin() * 0.3, low],
                        0.012,
                        0.012,
                        0xb08c40ff,
                        M,
                    );
                }
                pr(
                    p,
                    [0.0, y, low],
                    [0.0, y, low - 0.05],
                    0.33,
                    0.24,
                    0xe0b448ff,
                    Mat::Metal,
                );
            }
            pr(
                p,
                [-0.16, 0.86, 0.9],
                [0.2, 0.86, 1.06],
                0.05,
                0.02,
                0xf4f0e4ff,
                M,
            );
            for j in 0..5 {
                let t = j as f32 / 4.0;
                pr(
                    p,
                    [-0.1 + t * 0.26, 0.86, 0.94 + t * 0.12],
                    [-0.06 + t * 0.26, 0.96, 1.0 + t * 0.12],
                    0.02,
                    0.01,
                    0xe0dccfff,
                    M,
                );
            }
        }
        // copper, coils, a fire, and what drips out at the end of it
        _ => {
            ball(p, [-0.2, 0.0, 0.5], 0.34, 0xc87040ff, Mat::Metal);
            pr(
                p,
                [-0.2, 0.0, 0.76],
                [-0.2, 0.0, 1.1],
                0.14,
                0.07,
                0xc87040ff,
                Mat::Metal,
            );
            let pipe = arc(10, |t| {
                [
                    -0.2 + t * 0.72,
                    0.0,
                    1.12 + (t * 3.0).sin() * 0.16 - t * t * 0.4,
                ]
            });
            chain(p, &pipe, 0.05, 0.035, 0xd88850ff, Mat::Metal);
            let coil = arc(24, |t| {
                let a = t * TAU * 3.0;
                [0.52 + a.cos() * 0.13, a.sin() * 0.13, 0.72 - t * 0.4]
            });
            chain(p, &coil, 0.03, 0.03, 0xd88850ff, Mat::Metal);
            pr(
                p,
                [0.52, 0.0, 0.0],
                [0.52, 0.0, 0.2],
                0.14,
                0.17,
                0xa85c38ff,
                M,
            );
            ball(p, [0.52, 0.0, 0.2], 0.12, SPICE[1], G);
            for j in 0..5 {
                let a = j as f32 / 5.0 * TAU;
                pr(
                    p,
                    [-0.2 + a.cos() * 0.34, a.sin() * 0.34, 0.03],
                    [-0.2, 0.0, 0.1],
                    0.05,
                    0.05,
                    DARK,
                    W,
                );
                ball(
                    p,
                    [-0.2 + a.cos() * 0.14, a.sin() * 0.14, 0.15],
                    0.1,
                    0xf89030ff,
                    G,
                );
            }
        }
    }
    true
}
