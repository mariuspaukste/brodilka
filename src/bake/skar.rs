//! Skarvik and the Howes, the second part of Hrimland (`world/skarvik.rs`):
//! what stands on a whaling quay under a cliff, and what stands about a
//! burial ground. In tiles, facing +x; a whale is laid in lengths of a tile,
//! its head to +x.
use super::china::{arc, ball, bx, chain, pr, ring, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const G: Mat = Mat::Glow;
const S: Mat = Mat::Stone;
const I: Mat = Mat::Metal;
const HALF: f32 = 0.7072;
const OAK: [u32; 3] = [0x7a5230ff, 0x68442aff, 0x8a6038ff];
const DARK: u32 = 0x3e2a1cff;
const SNOW: u32 = 0xeaf0faff;
const GILT: u32 = 0xe0b040ff;
const IRON: u32 = 0x4c5058ff;
const BONE: u32 = 0xe8dcc0ff;
const ROCK: [u32; 3] = [0x6c7078ff, 0x80848cff, 0x585c64ff];
/// a whale: its back, its side, its belly; blubber, and what is under it
const HIDE: [u32; 3] = [0x28303cff, 0x3c4656ff, 0x8c98a8ff];
const FAT: [u32; 2] = [0xf4dcc0ff, 0xe8bca0ff];
const LEAN: u32 = 0x9c3c38ff;
/// the paint of the houses, dark to light; and of their windows
const RED: [u32; 3] = [0x7c241cff, 0x9c3424ff, 0xb4442cff];
const TRIM: u32 = 0xf0ece0ff;

fn h(a: usize, b: usize) -> f32 {
    ((a as f32 * 12.9898 + b as f32 * 78.233).sin() * 43758.547)
        .fract()
        .abs()
}

/// A cask on its end (or lying along y), `r` round.
fn cask(p: &mut P, [x, y, z]: V3, r: f32, lying: bool) {
    let long = r * 2.4;
    let at = |t: f32| {
        if lying {
            [x, y + (t - 0.5) * long, z + r]
        } else {
            [x, y, z + t * long]
        }
    };
    let bulge = |t: f32| r * (0.84 + 0.18 * (t * PI).sin());
    for j in 0..5 {
        let (a, b) = (j as f32 / 5.0, (j + 1) as f32 / 5.0);
        pr(p, at(a), at(b), bulge(a), bulge(b), OAK[j % 3], W);
    }
    for t in [0.16f32, 0.38, 0.62, 0.84] {
        let (c, q) = (at(t), bulge(t) + 0.004);
        let v = arc(16, |u| {
            let (s, k) = (u * TAU).sin_cos();
            if lying {
                [c[0] + k * q, c[1], c[2] + s * q]
            } else {
                [c[0] + k * q, c[1] + s * q, c[2]]
            }
        });
        chain(p, &v, 0.02, 0.02, IRON, I);
    }
    let end = at(1.0);
    pr(p, end, end, r * 0.72, r * 0.72, 0xa87c4cff, W);
}

/// The pot that the fat is boiled in: a ring of stones, a fire, an iron belly
/// as wide as a man is long.
fn trypot(p: &mut P) {
    for j in 0..14 {
        let a = j as f32 / 14.0 * TAU;
        for q in 0..2 {
            if q == 1 && (a.cos() > 0.75) {
                continue;
            }
            ball(
                p,
                [a.cos() * 0.5, a.sin() * 0.5, 0.1 + q as f32 * 0.17],
                0.13,
                ROCK[(j + q) % 3],
                S,
            );
        }
    }
    for j in 0..7 {
        let y = -0.24 + j as f32 * 0.08;
        pr(
            p,
            [0.42, y, 0.08],
            [0.5, y, 0.2 + 0.1 * h(j, 1)],
            0.07,
            0.02,
            0xff9030ff,
            G,
        );
        ball(p, [0.44, y, 0.07], 0.05, 0xffd868ff, G);
    }
    for j in 0..7 {
        let t = j as f32 / 6.0;
        let r = 0.3 + 0.18 * (t * PI * 0.62).sin();
        ring(
            p,
            [0.0, 0.0, 0.3 + t * 0.36],
            r - 0.03,
            0.06,
            [IRON, 0x363a42ff][j % 2],
            I,
        );
    }
    ring(p, [0.0, 0.0, 0.7], 0.47, 0.045, 0x747a84ff, I);
    for (r, c) in [
        (0.38f32, 0xd8a848ff_u32),
        (0.26, 0xe8c068ff),
        (0.12, 0xf0d488ff),
    ] {
        ring(p, [0.0, 0.0, 0.68], r, 0.07, c, I);
    }
    for (x, y) in [(0.14f32, 0.18f32), (-0.2, 0.06), (0.05, -0.24)] {
        ball(p, [x, y, 0.72], 0.09, FAT[0], M);
    }
    // the skimmer, left standing in it
    pr(
        p,
        [0.1, -0.1, 0.7],
        [-0.24, -0.44, 1.5],
        0.022,
        0.022,
        OAK[2],
        W,
    );
}

fn casks(p: &mut P) {
    for (x, y) in [(-0.3f32, -0.34f32), (-0.3, 0.06), (0.16, -0.36)] {
        cask(p, [x, y, 0.0], 0.2, false);
    }
    cask(p, [0.22, 0.24, 0.0], 0.19, true);
    cask(p, [-0.3, -0.14, 0.48], 0.19, false);
    // what has run down one of them
    pr(
        p,
        [0.36, -0.36, 0.44],
        [0.37, -0.36, 0.1],
        0.03,
        0.05,
        0xe8c068ff,
        I,
    );
    ball(p, [0.42, -0.34, 0.02], 0.09, 0xd8a848ff, I);
}

/// Irons, leaned on a rail: each with its line, and a buoy of skin.
fn harpoons(p: &mut P) {
    for y in [-0.6f32, 0.6] {
        pr(p, [0.0, y, 0.0], [0.0, y, 1.1], 0.05, 0.045, OAK[1], W);
        pr(p, [-0.24, y, 0.0], [0.0, y, 0.7], 0.035, 0.035, OAK[1], W);
    }
    pr(
        p,
        [0.0, -0.66, 1.02],
        [0.0, 0.66, 1.02],
        0.04,
        0.04,
        OAK[2],
        W,
    );
    for j in 0..5 {
        let y = -0.46 + j as f32 * 0.23;
        let top = 1.62 + 0.12 * h(j, 3);
        pr(
            p,
            [0.3, y, 0.02],
            [-0.02, y * 0.96, top],
            0.024,
            0.022,
            0xa8804cff,
            W,
        );
        let e = [-0.06, y * 0.95, top + 0.2];
        pr(p, [-0.02, y * 0.96, top], e, 0.02, 0.014, 0xa8b0bcff, I);
        for s in [-1.0f32, 1.0] {
            pr(
                p,
                e,
                [e[0] + 0.03, e[1] + s * 0.07, e[2] - 0.12],
                0.02,
                0.01,
                0xc4ccd8ff,
                I,
            );
        }
    }
    for j in 0..5 {
        ring(
            p,
            [0.36, -0.1, 0.04 + j as f32 * 0.035],
            0.17 - 0.012 * j as f32,
            0.025,
            0xc8b084ff,
            M,
        );
    }
    ball(p, [0.32, 0.36, 0.15], 0.15, 0xc89c70ff, M);
    ball(p, [0.32, 0.5, 0.2], 0.05, DARK, M);
}

/// A whale upon the slip, a tile of it: the tail (0), the middle, where they
/// have begun (1), and the head (2).
fn whale(p: &mut P, k: usize) {
    let body = |p: &mut P, x0: f32, x1: f32, r0: f32, r1: f32| {
        let n = 6;
        for j in 0..n {
            let (a, b) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
            let (xa, xb) = (x0 + (x1 - x0) * a, x0 + (x1 - x0) * b);
            let (ra, rb) = (r0 + (r1 - r0) * a, r0 + (r1 - r0) * b);
            pr(
                p,
                [xa, 0.0, ra * 0.96],
                [xb, 0.0, rb * 0.96],
                ra,
                rb,
                HIDE[1],
                M,
            );
            // the dark of the back, the pale of the belly
            pr(
                p,
                [xa, -0.06, ra * 1.12],
                [xb, -0.06, rb * 1.12],
                ra * 0.92,
                rb * 0.92,
                HIDE[0],
                M,
            );
            pr(
                p,
                [xa, ra * 0.34, ra * 0.56],
                [xb, rb * 0.34, rb * 0.56],
                ra * 0.66,
                rb * 0.66,
                HIDE[2],
                M,
            );
        }
    };
    match k {
        0 => {
            body(p, -0.3, HALF, 0.13, 0.42);
            for s in [-1.0f32, 1.0] {
                let v = arc(6, |t| {
                    [
                        -0.36 - 0.34 * (t * PI * 0.6).sin(),
                        s * 0.62 * t,
                        0.14 + 0.1 * t,
                    ]
                });
                chain(p, &v, 0.11, 0.04, HIDE[0], M);
                chain(
                    p,
                    &v.iter()
                        .map(|q| [q[0] + 0.1, q[1] * 0.9, q[2]])
                        .collect::<Vec<_>>(),
                    0.09,
                    0.03,
                    HIDE[1],
                    M,
                );
            }
        }
        1 => {
            body(p, -HALF, HALF, 0.42, 0.56);
            // strips laid back, like the peel of something
            for j in 0..5 {
                let x = -0.52 + j as f32 * 0.24;
                let r = 0.46 + 0.1 * (x + HALF) / (HALF * 2.0);
                let v = arc(7, |t| {
                    let a = 1.25 - t * 1.75;
                    [x, a.cos() * r * 1.03, r * 0.96 + a.sin() * r * 1.03]
                });
                chain(
                    p,
                    &v,
                    0.085,
                    0.085,
                    if j % 2 == 0 { FAT[0] } else { LEAN },
                    M,
                );
                if j % 2 == 0 {
                    let w = arc(4, |t| [x, 0.5 + 0.26 * t, 0.12 - 0.06 * t]);
                    chain(p, &w, 0.08, 0.1, FAT[1], M);
                }
            }
            // and somebody's long knife, stood in it
            pr(
                p,
                [0.3, -0.1, 1.05],
                [0.36, -0.16, 1.62],
                0.02,
                0.022,
                OAK[2],
                W,
            );
            pr(
                p,
                [0.29, -0.09, 0.98],
                [0.3, -0.1, 1.16],
                0.012,
                0.035,
                0xc4ccd8ff,
                I,
            );
        }
        _ => {
            body(p, -HALF, 0.06, 0.56, 0.54);
            pr(
                p,
                [0.06, 0.0, 0.52],
                [0.5, 0.0, 0.46],
                0.54,
                0.4,
                HIDE[0],
                M,
            );
            pr(
                p,
                [0.06, 0.14, 0.34],
                [0.5, 0.12, 0.3],
                0.36,
                0.28,
                HIDE[2],
                M,
            );
            // a long mouth, not displeased; an eye; barnacles
            let v = arc(8, |t| {
                [
                    -0.1 + 0.86 * t,
                    0.5 - 0.3 * t * t,
                    0.5 - 0.1 * (t * PI).sin(),
                ]
            });
            chain(p, &v, 0.024, 0.024, 0x141a22ff, M);
            ball(p, [-0.12, 0.545, 0.58], 0.05, 0x101418ff, Mat::Detail);
            ball(p, [-0.1, 0.57, 0.6], 0.016, 0xffffffff, Mat::Detail);
            for j in 0..9 {
                let (u, w) = (h(j, 5) * 0.6, h(j, 6) * 0.5);
                ball(
                    p,
                    [u - 0.1, 0.3 * w, 1.02 - 0.2 * w - u * 0.2],
                    0.035,
                    0xd8d4c8ff,
                    S,
                );
            }
            // a fin
            let f = arc(5, |t| [-0.36 - 0.18 * t, 0.46 + 0.3 * t, 0.3 - 0.24 * t]);
            chain(p, &f, 0.12, 0.05, HIDE[0], M);
        }
    }
}

/// A small boat of four oars: turned over on two trestles, or afloat.
fn faering(p: &mut P, afloat: bool) {
    let stripe = if afloat { 0x3c70a0ff } else { 0xd8a838ff };
    let line = |s: f32, v: f32| {
        arc(12, move |t| {
            let u = t * 2.0 - 1.0;
            let b = 0.32 * (1.0 - u.abs().powf(2.4));
            let (out, z) = (b * (0.4 + 0.6 * v), 0.06 + 0.3 * v + 0.16 * u.abs().powi(3));
            if afloat {
                [u * 0.86, s * out, z]
            } else {
                [u * 0.86, s * out, 0.78 - z]
            }
        })
    };
    for s in [-1.0f32, 1.0] {
        for q in 0..5 {
            let c = if q == 4 { stripe } else { OAK[q % 3] };
            chain(p, &line(s, q as f32 / 4.0), 0.06, 0.06, c, W);
        }
    }
    if afloat {
        for x in [-0.36f32, 0.04, 0.4] {
            pr(
                p,
                [x, -0.26, 0.26],
                [x, 0.26, 0.26],
                0.035,
                0.035,
                OAK[2],
                W,
            );
        }
        for s in [-1.0f32, 1.0] {
            pr(
                p,
                [-0.5, s * 0.1, 0.34],
                [0.62, s * 0.18, 0.36],
                0.018,
                0.018,
                0xc8a068ff,
                W,
            );
            pr(
                p,
                [0.44, s * 0.17, 0.36],
                [0.7, s * 0.19, 0.36],
                0.05,
                0.04,
                0xc8a068ff,
                W,
            );
        }
        ring(p, [-0.16, 0.0, 0.14], 0.12, 0.03, 0xc8b084ff, M);
    } else {
        chain(
            p,
            &arc(8, |t| [(t * 2.0 - 1.0) * 0.8, 0.0, 0.76]),
            0.045,
            0.045,
            DARK,
            W,
        );
        for x in [-0.4f32, 0.4] {
            for y in [-0.24f32, 0.24] {
                pr(
                    p,
                    [x, y * 1.2, 0.0],
                    [x, y * 0.6, 0.36],
                    0.035,
                    0.035,
                    OAK[1],
                    W,
                );
            }
        }
        pr(
            p,
            [0.1, 0.5, 0.02],
            [0.2, 0.2, 0.7],
            0.02,
            0.02,
            0xc8a068ff,
            W,
        );
    }
}

/// The light: a basket of coals on one end of a long beam, a stone on the
/// other, so that it can be let down and fed.
fn beacon(p: &mut P, b: &mut B) {
    for (y, x) in [(-0.3f32, -0.16f32), (0.3, -0.16), (-0.3, 0.16), (0.3, 0.16)] {
        pr(
            p,
            [x * 1.6, y * 1.2, 0.0],
            [x * 0.3, y * 0.4, 1.36],
            0.06,
            0.05,
            OAK[1],
            W,
        );
    }
    bx(b, [0.0, 0.0, 0.7], [0.12, 0.24, 0.03], 0.0, OAK[0], W);
    let (low, high) = ([0.12, -0.66, 0.92], [-0.06, 0.52, 2.12]);
    pr(p, low, high, 0.06, 0.045, OAK[2], W);
    ball(p, [0.02, -0.08, 1.46], 0.09, IRON, I);
    ball(p, [low[0], low[1], low[2] - 0.2], 0.17, ROCK[1], S);
    pr(
        p,
        low,
        [low[0], low[1], low[2] - 0.06],
        0.02,
        0.02,
        0xc8b084ff,
        M,
    );
    // the basket
    let c = [high[0], high[1], high[2] + 0.12];
    for j in 0..8 {
        let a = j as f32 / 8.0 * TAU;
        pr(
            p,
            [c[0] + a.cos() * 0.07, c[1] + a.sin() * 0.07, c[2] - 0.1],
            [c[0] + a.cos() * 0.17, c[1] + a.sin() * 0.17, c[2] + 0.14],
            0.018,
            0.018,
            IRON,
            I,
        );
    }
    ring(p, [c[0], c[1], c[2] + 0.12], 0.17, 0.02, IRON, I);
    ball(p, c, 0.13, 0xff7020ff, G);
    for j in 0..5 {
        let a = j as f32 * 2.4;
        let o = [c[0] + a.cos() * 0.07, c[1] + a.sin() * 0.07, c[2] + 0.08];
        pr(
            p,
            o,
            [o[0], o[1], o[2] + 0.2 + 0.12 * h(j, 9)],
            0.07,
            0.015,
            0xffb040ff,
            G,
        );
    }
    ball(p, [c[0], c[1], c[2] + 0.12], 0.07, 0xfff0a0ff, G);
    // the rope that it is let down by
    chain(
        p,
        &arc(6, |t| {
            [low[0] + 0.1 * t, low[1] + 0.12 * t, 0.9 * (1.0 - t) + 0.04]
        }),
        0.014,
        0.014,
        0xc8b084ff,
        M,
    );
}

/// A puffin, in his good coat.
fn puffin(p: &mut P, [x, y, z]: V3, s: f32, turn: f32) {
    let (c, q) = (turn.cos(), turn.sin());
    let at = |u: f32, v: f32, w: f32| [x + (u * c - v * q) * s, y + (u * q + v * c) * s, z + w * s];
    for v in [-0.05f32, 0.05] {
        pr(
            p,
            at(0.0, v, 0.08),
            at(0.05, v, 0.0),
            0.02 * s,
            0.035 * s,
            0xf07828ff,
            M,
        );
    }
    pr(
        p,
        at(-0.02, 0.0, 0.18),
        at(0.0, 0.0, 0.32),
        0.125 * s,
        0.1 * s,
        0x1c2028ff,
        M,
    );
    pr(
        p,
        at(0.06, 0.0, 0.17),
        at(0.06, 0.0, 0.31),
        0.095 * s,
        0.075 * s,
        0xf4f4f0ff,
        M,
    );
    ball(p, at(0.01, 0.0, 0.46), 0.088 * s, 0x1c2028ff, M);
    ball(p, at(0.05, 0.0, 0.45), 0.068 * s, 0xf0f0ecff, M);
    pr(
        p,
        at(0.1, 0.0, 0.45),
        at(0.19, 0.0, 0.42),
        0.045 * s,
        0.016 * s,
        0xf05828ff,
        M,
    );
    ball(p, at(0.105, 0.0, 0.46), 0.036 * s, 0xf0c048ff, M);
    for v in [-0.055f32, 0.055] {
        ball(p, at(0.075, v, 0.475), 0.014 * s, 0x181818ff, Mat::Detail);
    }
}
/// A ledge of rock, and everybody's place upon it.
fn birds(p: &mut P, rock: bool) {
    if !rock {
        for (j, (x, y, t)) in [
            (0.1f32, -0.36f32, 0.3f32),
            (0.2, 0.0, -0.5),
            (-0.2, 0.3, 1.2),
            (-0.3, -0.12, -2.4),
        ]
        .into_iter()
        .enumerate()
        {
            puffin(p, [x, y, 0.0], 1.0 + 0.1 * h(j, 2), t);
        }
        return;
    }
    let top = |j: usize| 0.42 + 0.7 * h(j, 21);
    for j in 0..9 {
        let a = j as f32 / 9.0 * TAU;
        let r = if j == 0 { 0.0 } else { 0.38 };
        let (x, y) = (a.cos() * r - 0.06, a.sin() * r);
        pr(
            p,
            [x, y, 0.1],
            [x * 0.8, y * 0.8, top(j)],
            0.27,
            0.16,
            ROCK[j % 3],
            S,
        );
        ball(p, [x * 0.8, y * 0.8, top(j) + 0.12], 0.09, SNOW, M);
        // (they have been here for some time)
        pr(
            p,
            [x + 0.16, y, top(j)],
            [x + 0.24, y, top(j) - 0.3],
            0.03,
            0.02,
            SNOW,
            M,
        );
        if j % 2 == 0 {
            puffin(p, [x * 0.8 + 0.06, y * 0.8, top(j) + 0.16], 0.86, a * 0.4);
        }
    }
}

/// The hoist at the cliff's edge: an arm, a wheel, a basket of fish.
fn hoist(p: &mut P) {
    pr(
        p,
        [-0.3, 0.0, 0.0],
        [-0.3, 0.0, 1.7],
        0.075,
        0.06,
        OAK[1],
        W,
    );
    pr(
        p,
        [-0.34, 0.0, 1.56],
        [0.56, 0.0, 1.86],
        0.055,
        0.045,
        OAK[2],
        W,
    );
    pr(p, [-0.3, 0.0, 1.0], [0.16, 0.0, 1.7], 0.04, 0.04, OAK[1], W);
    pr(p, [-0.3, -0.2, 0.5], [-0.3, 0.2, 0.5], 0.1, 0.1, OAK[0], W);
    for y in [-0.24f32, 0.24] {
        pr(p, [-0.3, y, 0.5], [-0.12, y, 0.62], 0.025, 0.025, IRON, I);
    }
    let v = arc(12, |t| {
        [
            0.55 + 0.08 * (t * TAU).cos(),
            0.0,
            1.78 + 0.08 * (t * TAU).sin(),
        ]
    });
    chain(p, &v, 0.022, 0.022, IRON, I);
    pr(
        p,
        [0.6, 0.0, 1.74],
        [0.6, 0.0, 0.74],
        0.014,
        0.014,
        0xc8b084ff,
        M,
    );
    pr(
        p,
        [-0.26, 0.0, 0.58],
        [0.5, 0.0, 1.82],
        0.012,
        0.012,
        0xc8b084ff,
        M,
    );
    for j in 0..5 {
        ring(
            p,
            [0.6, 0.0, 0.34 + j as f32 * 0.06],
            0.15 + 0.012 * j as f32,
            0.036,
            [0xb88850ff, 0x946838ff][j % 2],
            W,
        );
    }
    for j in 0..6 {
        let a = j as f32 * 1.1;
        let (x, y) = (0.6 + a.cos() * 0.08, a.sin() * 0.09);
        pr(
            p,
            [x, y, 0.6],
            [x + 0.06, y, 0.78],
            0.045,
            0.012,
            [0xa8b8c8ff, 0xd0dce8ff][j % 2],
            I,
        );
    }
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.6, 0.0, 0.94],
            [0.6, s * 0.18, 0.62],
            0.012,
            0.012,
            0xc8b084ff,
            M,
        );
    }
}

/// A sealskin laced into a frame.
fn skin(p: &mut P) {
    for y in [-0.5f32, 0.5] {
        pr(p, [-0.1, y, 0.0], [0.06, y, 1.5], 0.04, 0.035, OAK[1], W);
    }
    for z in [0.16f32, 1.4] {
        pr(
            p,
            [z * 0.1 - 0.1, -0.58, z],
            [z * 0.1 - 0.1, 0.58, z],
            0.035,
            0.035,
            OAK[2],
            W,
        );
    }
    for j in 0..11 {
        let t = j as f32 / 10.0;
        let z = 0.28 + t * 1.0;
        let w = 0.2 + 0.16 * (t * PI).sin() + if j == 2 || j == 8 { 0.1 } else { 0.0 };
        let x = z * 0.1 - 0.08;
        pr(
            p,
            [x, -w, z],
            [x, w, z],
            0.06,
            0.06,
            [0x98a0a8ff, 0xb0b8c0ff][j % 2],
            Mat::Hair,
        );
        if h(j, 4) > 0.3 {
            ball(
                p,
                [x + 0.05, w * (h(j, 5) * 1.6 - 0.8), z],
                0.045,
                0x545c68ff,
                Mat::Hair,
            );
        }
        for s in [-1.0f32, 1.0] {
            pr(
                p,
                [x, s * w, z],
                [x, s * 0.5, z + 0.03],
                0.009,
                0.009,
                0xd8c8a0ff,
                M,
            );
        }
    }
}

/// A tile of a red house's wall; with a window in it, or without.
fn boards(p: &mut P, b: &mut B, window: bool) {
    let tall = 1.6;
    for j in 0..9 {
        let y = -HALF + (j as f32 + 0.5) * HALF * 2.0 / 9.0;
        let c = RED[(j * 2 + 1) % 3];
        bx(
            b,
            [0.02, y, tall * 0.5],
            [0.03, HALF / 9.0 - 0.012, tall * 0.5],
            0.0,
            c,
            W,
        );
    }
    // its foot is stone; the snow comes that high
    for j in 0..6 {
        let y = -0.6 + j as f32 * 0.24;
        ball(p, [0.05, y, 0.05], 0.11, ROCK[j % 3], S);
    }
    bx(
        b,
        [0.05, 0.0, tall - 0.04],
        [0.03, HALF, 0.035],
        0.0,
        TRIM,
        W,
    );
    if window {
        let (z, hy, hz) = (0.92, 0.3, 0.28);
        bx(b, [0.05, 0.0, z], [0.02, hy, hz], 0.0, 0xffcc70ff, G);
        for y in [-hy, 0.0, hy] {
            bx(b, [0.075, y, z], [0.02, 0.026, hz + 0.03], 0.0, TRIM, W);
        }
        for q in [z - hz, z, z + hz] {
            bx(b, [0.075, 0.0, q], [0.02, hy + 0.03, 0.026], 0.0, TRIM, W);
        }
        bx(
            b,
            [0.11, 0.0, z - hz - 0.05],
            [0.07, hy + 0.08, 0.02],
            0.0,
            SNOW,
            M,
        );
    } else {
        // what is hung on a wall: a coil, an oar, floats
        pr(
            p,
            [0.1, 0.42, 0.14],
            [0.08, 0.3, 1.14],
            0.02,
            0.02,
            0xc8a068ff,
            W,
        );
        pr(
            p,
            [0.1, 0.32, 0.94],
            [0.08, 0.3, 1.16],
            0.05,
            0.045,
            0xc8a068ff,
            W,
        );
        let v = arc(14, |t| {
            [
                0.1,
                -0.24 + 0.15 * (t * TAU).cos(),
                0.78 + 0.18 * (t * TAU).sin(),
            ]
        });
        chain(p, &v, 0.035, 0.035, 0xc8b084ff, M);
        for j in 0..3 {
            ball(
                p,
                [0.11, -0.4 + j as f32 * 0.16, 0.4],
                0.075,
                [0xe8e0d0ff, 0xd87030ff][j % 2],
                W,
            );
        }
    }
}

/// A stone of a stone ship, `n` how tall.
fn standing(p: &mut P, n: usize) {
    let tall = [1.5f32, 0.8][n];
    for j in 0..5 {
        let y = (h(j, n + 11) - 0.5) * 0.24;
        let x = (h(j, n + 12) - 0.5) * 0.14;
        pr(
            p,
            [x, y, 0.1],
            [x * 0.4 + 0.05, y * 0.4, tall * (0.8 + 0.2 * h(j, 13))],
            0.17,
            0.08,
            ROCK[(j + n) % 3],
            S,
        );
    }
    ball(p, [0.05, 0.0, tall + 0.04], 0.1, SNOW, M);
    for j in 0..5 {
        let a = j as f32 * 1.4;
        ball(p, [0.2 * a.cos(), 0.24 * a.sin(), 0.04], 0.12, SNOW, M);
        ball(
            p,
            [0.14, (h(j, 15) - 0.5) * 0.2, tall * h(j, 16) * 0.7 + 0.1],
            0.05,
            [0x7c9458ff, 0xc89840ff][j % 2],
            M,
        );
    }
}

/// A little howe: somebody of no great account, or a child.
fn howe(p: &mut P) {
    for j in 0..5 {
        let t = j as f32 / 4.0;
        let r = 0.6 * (1.0 - t * t).sqrt().max(0.12);
        let c = [0x54683cff, 0x5c7444ff, 0xa8bcb8ff, SNOW, SNOW][j];
        pr(
            p,
            [-0.12, 0.0, t * 0.5],
            [0.1, 0.0, t * 0.5],
            r * 0.56,
            r * 0.56,
            c,
            M,
        );
        ring(p, [0.0, 0.0, t * 0.5], r * 0.66, r * 0.34, c, M);
    }
    for j in 0..12 {
        let a = j as f32 / 12.0 * TAU;
        ball(
            p,
            [a.cos() * 0.62, a.sin() * 0.62, 0.05],
            0.1,
            ROCK[j % 3],
            S,
        );
    }
    pr(
        p,
        [0.0, 0.0, 0.5],
        [0.02, 0.02, 0.92],
        0.07,
        0.04,
        ROCK[1],
        S,
    );
}

/// The way into the great one: two uprights, a lintel, and the dark.
fn doorway(p: &mut P, b: &mut B) {
    bx(b, [-0.06, 0.0, 0.6], [0.06, 0.5, 0.6], 0.0, 0x0c0e14ff, M);
    for s in [-1.0f32, 1.0] {
        for j in 0..4 {
            pr(
                p,
                [0.05, s * 0.6, 0.1 + j as f32 * 0.27],
                [0.07, s * 0.6, 0.3 + j as f32 * 0.27],
                0.18,
                0.15,
                ROCK[(j + (s > 0.0) as usize) % 3],
                S,
            );
        }
    }
    pr(
        p,
        [0.08, -0.66, 1.3],
        [0.08, 0.66, 1.34],
        0.19,
        0.17,
        ROCK[1],
        S,
    );
    pr(p, [0.06, -0.6, 1.5], [0.06, 0.6, 1.52], 0.09, 0.09, SNOW, M);
    // what is cut in it, and it still glimmers
    for j in 0..6 {
        let y = -0.42 + j as f32 * 0.17;
        pr(
            p,
            [0.265, y, 1.22],
            [0.265, y, 1.42],
            0.016,
            0.016,
            0x70d8d0ff,
            G,
        );
        pr(
            p,
            [0.265, y, 1.4 - 0.05 * (j % 3) as f32],
            [0.265, y + 0.07, 1.32],
            0.014,
            0.014,
            0x70d8d0ff,
            G,
        );
    }
}

/// A thorn that has never had a leaf: ravens in it, and rags for wishes.
fn raventree(p: &mut P) {
    let bark = [0x3c3430ff, 0x4c423aff];
    let trunk = arc(8, |t| {
        [
            0.1 * (t * 4.0).sin(),
            0.12 * (t * 3.0).cos() - 0.12,
            t * 1.1,
        ]
    });
    chain(p, &trunk, 0.13, 0.08, bark[0], W);
    for j in 0..7 {
        let a = j as f32 / 7.0 * TAU + 0.5;
        let long = 0.5 + 0.2 * h(j, 31);
        let v = arc(6, |t| {
            [
                a.cos() * long * t + 0.08 * (t * 9.0 + j as f32).sin(),
                a.sin() * long * t,
                1.06 + 0.74 * t.sqrt() * (0.7 + 0.4 * h(j, 32)),
            ]
        });
        chain(p, &v, 0.055, 0.014, bark[j % 2], W);
        let e = v[6];
        for s in [-0.7f32, 0.7] {
            pr(
                p,
                v[4],
                [
                    v[4][0] + (a + s).cos() * 0.2,
                    v[4][1] + (a + s).sin() * 0.2,
                    v[4][2] + 0.14,
                ],
                0.018,
                0.007,
                bark[1],
                W,
            );
        }
        if j % 2 == 0 {
            // a raven
            pr(
                p,
                [e[0] - 0.1, e[1], e[2] + 0.04],
                [e[0] + 0.06, e[1], e[2] + 0.14],
                0.045,
                0.075,
                0x14161eff,
                M,
            );
            pr(
                p,
                [e[0] - 0.1, e[1], e[2] + 0.04],
                [e[0] - 0.24, e[1], e[2] - 0.02],
                0.035,
                0.02,
                0x1c1f2aff,
                M,
            );
            ball(p, [e[0] + 0.1, e[1], e[2] + 0.22], 0.055, 0x14161eff, M);
            pr(
                p,
                [e[0] + 0.14, e[1], e[2] + 0.22],
                [e[0] + 0.23, e[1], e[2] + 0.19],
                0.022,
                0.008,
                0x34384aff,
                M,
            );
        } else {
            let c = [0xb83c30ff, 0xd8c890ff, 0x4878a0ff][j % 3];
            let w = v[3];
            chain(
                p,
                &arc(4, |t| {
                    [
                        w[0] + 0.05 * (t * 5.0).sin(),
                        w[1] + 0.05 * t,
                        w[2] - 0.34 * t,
                    ]
                }),
                0.03,
                0.018,
                c,
                Mat::Cloth,
            );
        }
    }
    for j in 0..6 {
        let a = j as f32 * 1.05;
        ball(p, [a.cos() * 0.24, a.sin() * 0.24, 0.03], 0.12, SNOW, M);
    }
}

/// A horse's skull upon a pole, turned toward somebody's house.
fn skull(p: &mut P) {
    pr(
        p,
        [0.0, 0.0, 0.0],
        [0.02, 0.0, 1.5],
        0.045,
        0.035,
        OAK[1],
        W,
    );
    pr(
        p,
        [-0.06, 0.0, 1.62],
        [0.12, 0.0, 1.56],
        0.12,
        0.1,
        BONE,
        Mat::Bone,
    );
    pr(
        p,
        [0.12, 0.0, 1.56],
        [0.42, 0.0, 1.36],
        0.09,
        0.055,
        BONE,
        Mat::Bone,
    );
    for s in [-1.0f32, 1.0] {
        ball(p, [0.08, s * 0.1, 1.62], 0.04, 0x1c1814ff, Mat::Detail);
        pr(
            p,
            [-0.08, s * 0.05, 1.72],
            [-0.14, s * 0.08, 1.86],
            0.03,
            0.012,
            BONE,
            Mat::Bone,
        );
        pr(
            p,
            [0.0, s * 0.07, 1.46],
            [0.36, s * 0.04, 1.26],
            0.03,
            0.02,
            BONE,
            Mat::Bone,
        );
    }
    for j in 0..5 {
        pr(
            p,
            [0.2 + j as f32 * 0.045, 0.0, 1.36 - j as f32 * 0.03],
            [0.2 + j as f32 * 0.045, 0.0, 1.31 - j as f32 * 0.03],
            0.02,
            0.012,
            0xfff4dcff,
            Mat::Bone,
        );
    }
    // the hide, that nobody has taken down
    for j in 0..5 {
        let y = (j as f32 - 2.0) * 0.07;
        chain(
            p,
            &arc(4, |t| {
                [
                    -0.1 - 0.08 * t,
                    y * (1.0 + t),
                    1.5 - (0.5 + 0.14 * h(j, 8)) * t,
                ]
            }),
            0.05,
            0.02,
            0x6c4c34ff,
            Mat::Hair,
        );
    }
    for z in [0.5f32, 0.8, 1.1] {
        ring(p, [0.01, 0.0, z], 0.045, 0.014, 0xb83c30ff, M);
    }
}

/// Where gold is under the ground, they say, there is a light over it.
fn corpselight(p: &mut P) {
    for j in 0..5 {
        let a = j as f32 * 2.4;
        pr(
            p,
            [a.cos() * 0.09, a.sin() * 0.09, 0.3],
            [a.cos() * 0.03, a.sin() * 0.03, 0.66 + 0.16 * h(j, 17)],
            0.08,
            0.014,
            [0x58c8e8ff, 0x90f0f0ff][j % 2],
            G,
        );
    }
    ball(p, [0.0, 0.0, 0.36], 0.08, 0xe8ffffff, G);
}

/// The bed amidships, and who has it: a helm, a sword on his breast, his
/// hands on that; gold about him.
fn bed(p: &mut P, b: &mut B) {
    for s in [-1.0f32, 1.0] {
        for q in 0..4 {
            pr(
                p,
                [-HALF, s * (0.36 + 0.05 * q as f32), 0.1 + 0.13 * q as f32],
                [HALF, s * (0.36 + 0.05 * q as f32), 0.1 + 0.13 * q as f32],
                0.07,
                0.07,
                OAK[q % 3],
                W,
            );
        }
    }
    bx(
        b,
        [0.0, 0.0, 0.3],
        [0.62, 0.3, 0.06],
        0.0,
        0x6c2430ff,
        Mat::Cloth,
    );
    for x in [-0.6f32, 0.6] {
        bx(b, [x, 0.0, 0.3], [0.03, 0.32, 0.1], 0.0, GILT, I);
    }
    pr(
        p,
        [-0.44, 0.0, 0.46],
        [-0.06, 0.0, 0.46],
        0.12,
        0.13,
        0x586478ff,
        I,
    );
    pr(
        p,
        [0.0, 0.0, 0.44],
        [0.1, 0.0, 0.44],
        0.11,
        0.1,
        0x586478ff,
        I,
    );
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [-0.08, s * 0.08, 0.42],
            [-0.6, s * 0.09, 0.4],
            0.055,
            0.035,
            BONE,
            Mat::Bone,
        );
        pr(
            p,
            [0.08, s * 0.16, 0.46],
            [-0.1, s * 0.05, 0.58],
            0.035,
            0.03,
            BONE,
            Mat::Bone,
        );
    }
    ball(p, [0.32, 0.0, 0.5], 0.11, BONE, Mat::Bone);
    ball(p, [0.36, 0.0, 0.53], 0.115, 0xa8883cff, I);
    for s in [-1.0f32, 1.0] {
        ball(p, [0.26, s * 0.045, 0.59], 0.026, 0x70e8f0ff, G);
        pr(
            p,
            [0.4, s * 0.09, 0.6],
            [0.46, s * 0.2, 0.72],
            0.03,
            0.01,
            BONE,
            Mat::Bone,
        );
    }
    pr(
        p,
        [0.06, 0.0, 0.62],
        [-0.56, 0.0, 0.54],
        0.026,
        0.014,
        0xc4ccd8ff,
        I,
    );
    pr(
        p,
        [0.06, -0.1, 0.62],
        [0.06, 0.1, 0.62],
        0.024,
        0.024,
        GILT,
        I,
    );
    pr(
        p,
        [0.06, 0.0, 0.62],
        [0.17, 0.0, 0.64],
        0.022,
        0.022,
        0x6c2430ff,
        M,
    );
    ring(p, [-0.24, 0.0, 0.6], 0.14, 0.022, GILT, I);
    for j in 0..9 {
        ball(
            p,
            [-0.5 + h(j, 40) * 1.0, (h(j, 41) - 0.5) * 0.5, 0.38],
            0.035,
            GILT,
            I,
        );
    }
}

/// What he took with him: a kettle of coin, a horn, shields, a little dog.
fn goods(p: &mut P) {
    for j in 0..4 {
        let t = j as f32 / 3.0;
        ring(
            p,
            [-0.1, -0.24, 0.1 + 0.26 * t],
            0.16 + 0.07 * (t * PI * 0.7).sin(),
            0.045,
            0x8c5c30ff,
            I,
        );
    }
    for j in 0..16 {
        let a = j as f32 * 2.4;
        let r = 0.05 * (j as f32).sqrt();
        ball(
            p,
            [
                -0.1 + a.cos() * r,
                -0.24 + a.sin() * r,
                0.44 + 0.05 * h(j, 50),
            ],
            0.045,
            [GILT, 0xf8dc88ff][j % 2],
            I,
        );
    }
    for j in 0..7 {
        ball(
            p,
            [0.24 + 0.2 * h(j, 51), -0.4 + 0.5 * h(j, 52), 0.03],
            0.035,
            GILT,
            I,
        );
    }
    for (x, y, c) in [(-0.4f32, 0.3f32, 0xb02c28ff_u32), (-0.34, 0.02, 0x28486cff)] {
        pr(p, [x, y, 0.34], [x + 0.05, y, 0.36], 0.3, 0.3, c, W);
        pr(
            p,
            [x + 0.05, y, 0.36],
            [x + 0.09, y, 0.37],
            0.09,
            0.05,
            0xa8acb4ff,
            I,
        );
    }
    let horn = arc(7, |t| {
        [
            0.1 + t * 0.2,
            0.3 + (t * 2.2).sin() * 0.14,
            0.07 + t * t * 0.14,
        ]
    });
    chain(p, &horn, 0.022, 0.07, 0xd8c8a0ff, Mat::Bone);
    ball(p, horn[7], 0.072, GILT, I);
    // (it is only asleep)
    pr(
        p,
        [0.32, 0.02, 0.09],
        [0.5, 0.1, 0.09],
        0.075,
        0.07,
        BONE,
        Mat::Bone,
    );
    ball(p, [0.55, 0.18, 0.09], 0.055, BONE, Mat::Bone);
}

/// Something out in the bay: its back, and then what it goes down by.
fn afar(p: &mut P, tail: bool) {
    if tail {
        pr(p, [0.0, 0.0, 0.0], [0.0, 0.0, 0.7], 0.2, 0.1, HIDE[0], M);
        for s in [-1.0f32, 1.0] {
            let v = arc(7, |t| {
                [
                    0.0,
                    s * 0.72 * t,
                    0.7 + 0.3 * (t * 2.2).sin() - 0.12 * t * t,
                ]
            });
            chain(p, &v, 0.13, 0.035, HIDE[0], M);
            chain(
                p,
                &v.iter()
                    .map(|q| [q[0] + 0.06, q[1] * 0.92, q[2] - 0.05])
                    .collect::<Vec<_>>(),
                0.09,
                0.025,
                HIDE[2],
                M,
            );
        }
        return;
    }
    let v = arc(12, |t| {
        [(t * 2.0 - 1.0) * 0.95, 0.0, 0.34 * (t * PI).sin() - 0.06]
    });
    chain(p, &v, 0.22, 0.2, HIDE[0], M);
    chain(
        p,
        &v.iter()
            .map(|q| [q[0], 0.09, q[2] - 0.05])
            .collect::<Vec<_>>(),
        0.17,
        0.15,
        HIDE[1],
        M,
    );
    pr(
        p,
        [-0.34, 0.0, 0.44],
        [-0.5, 0.0, 0.62],
        0.08,
        0.02,
        HIDE[0],
        M,
    );
}

/// One who rows, sat at `x`, his back to where he is going.
fn rower(p: &mut P, x: f32, coat: u32, hair: u32, s: f32) {
    let skin = 0xc8d0ccff;
    pr(
        p,
        [x, 0.0, 0.26],
        [x - 0.04, 0.0, 0.62 * s],
        0.12,
        0.13,
        coat,
        M,
    );
    for q in [-1.0f32, 1.0] {
        let e = [x + 0.16, q * 0.2, 0.46];
        pr(p, [x - 0.03, q * 0.13, 0.6 * s], e, 0.055, 0.05, coat, M);
        pr(p, e, [x + 0.28, q * 0.13, 0.46], 0.045, 0.04, skin, M);
        // the oar
        pr(
            p,
            [x + 0.28, q * 0.1, 0.47],
            [x + 0.2, q * 0.95, 0.12],
            0.02,
            0.02,
            0xb8a078ff,
            W,
        );
        pr(
            p,
            [x + 0.21, q * 0.82, 0.16],
            [x + 0.19, q * 1.06, 0.06],
            0.05,
            0.04,
            0xb8a078ff,
            W,
        );
    }
    ball(p, [x - 0.03, 0.0, 0.62 * s + 0.2], 0.1, skin, M);
    ball(p, [x - 0.06, 0.0, 0.62 * s + 0.25], 0.1, hair, Mat::Hair);
}
/// The Sparrow; and who has her tiller.
fn sparrow(p: &mut P, steered: bool) {
    faering(p, true);
    rower(p, 0.14, 0x8c4438ff, 0x9c6c3cff, 1.0);
    rower(p, -0.36, 0x486c84ff, 0xd8c078ff, 0.86);
    pr(
        p,
        [0.86, 0.0, 0.5],
        [0.58, 0.04, 0.52],
        0.025,
        0.025,
        0x8c6840ff,
        W,
    );
    if steered {
        puffin(p, [0.62, 0.03, 0.52], 0.95, PI);
        // (and the light, on a stick, before)
        pr(
            p,
            [-0.8, 0.0, 0.4],
            [-0.84, 0.0, 0.92],
            0.022,
            0.018,
            DARK,
            W,
        );
        ball(p, [-0.84, 0.0, 0.98], 0.08, 0x80e8ffff, Mat::Glow);
    }
}
/// Forty oars, as many of them as there is room for.
fn jarls_ship(p: &mut P) {
    let side = |s: f32, v: f32| {
        arc(12, move |t| {
            let u = t * 2.0 - 1.0;
            let b = 0.26 * (1.0 - u.abs().powf(2.6));
            [
                u * 1.0,
                s * b * (0.4 + 0.6 * v),
                0.06 + 0.24 * v + 0.44 * u.abs().powi(5),
            ]
        })
    };
    for s in [-1.0f32, 1.0] {
        for q in 0..4 {
            chain(p, &side(s, q as f32 / 3.0), 0.06, 0.06, OAK[q % 3], W);
        }
        for k in 0..7 {
            let x = -0.66 + k as f32 * 0.22;
            let y = s * 0.26 * (1.0 - (x.abs()).powf(2.6));
            ball(
                p,
                [x, y * 1.12, 0.32],
                0.075,
                [0xb83828ff, 0xe0b040ff, 0x3c6c94ff][k % 3],
                M,
            );
            pr(
                p,
                [x, y, 0.26],
                [x + 0.08, s * 0.72, 0.04],
                0.016,
                0.02,
                0xb8a078ff,
                W,
            );
        }
    }
    // a DRAGON, at the front; with teeth
    chain(
        p,
        &[
            [-0.98, 0.0, 0.56],
            [-1.02, 0.0, 0.8],
            [-0.96, 0.0, 0.98],
            [-1.1, 0.0, 1.0],
        ],
        0.055,
        0.045,
        0xc89838ff,
        W,
    );
    pr(p, [0.0, 0.0, 0.1], [0.0, 0.0, 1.62], 0.035, 0.025, DARK, W);
    for k in 0..9 {
        let y = -0.56 + k as f32 * 0.14;
        let belly = 0.16 * (1.0 - (y / 0.62).powi(2));
        let c = [0xb03428ff, 0xe8e0ccff][k % 2];
        chain(
            p,
            &[
                [-0.02, y, 1.52],
                [-0.04 - belly, y, 1.14],
                [-0.02, y * 0.94, 0.74],
            ],
            0.075,
            0.075,
            c,
            M,
        );
    }
    pr(
        p,
        [-0.02, -0.64, 1.54],
        [-0.02, 0.64, 1.54],
        0.03,
        0.03,
        DARK,
        W,
    );
    ball(p, [0.8, 0.0, 0.62], 0.07, 0x80e8ffff, Mat::Glow);
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    if let Some(k) = kind.checked_sub(P_LOST).filter(|&k| k < N_LOST) {
        match k {
            0 => {
                for (x, y, r) in [
                    (0.0f32, 0.0f32, 0.2f32),
                    (0.16, 0.1, 0.13),
                    (-0.14, 0.12, 0.12),
                ] {
                    ball(p, [x, y, 0.04], r, 0x7c7c84ff, Mat::Stone);
                }
                // (in profile: one would not know him from behind)
                puffin(p, [0.0, 0.0, 0.22], 1.35, 2.2);
            }
            1 | 2 => sparrow(p, k == 2),
            _ => jarls_ship(p),
        }
        return true;
    }
    let Some(k) = kind.checked_sub(P_SKAR).filter(|&k| k < N_SKAR) else {
        return false;
    };
    match k {
        0 => trypot(p),
        1 => casks(p),
        2 => harpoons(p),
        3..=5 => whale(p, k - 3),
        6 | 7 => faering(p, k == 7),
        8 => beacon(p, b),
        9 | 10 => birds(p, k == 9),
        11 => hoist(p),
        12 => skin(p),
        13 | 14 => boards(p, b, k == 14),
        15 | 16 => standing(p, k - 15),
        17 => howe(p),
        18 => doorway(p, b),
        19 => raventree(p),
        20 => skull(p),
        21 => corpselight(p),
        22 => bed(p, b),
        23 => goods(p),
        _ => afar(p, k == 25),
    }
    true
}
