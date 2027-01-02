//! **Grumholm**, which was on the charts as an island (`game/hill.rs`): a mound
//! of black rock and sea-grass on six crooked legs, with weed hanging off it
//! all round. There is a ship stuck fast in its back, and the steeple of some
//! parish or other, the bell still in it. In front, low down, is a face as
//! broad as a barn, and six small lamps of eyes.
//!
//! A sheet of its own, baked when it is first wanted: six steps of its walk
//! and one of it sitting down to listen; seen from before, and from behind
//! (the other two ways are those turned about).
use super::china::{arc, ball, bx, chain, pr, Sheet, B, P};
use super::*;
use crate::render::{h2, shade};
use std::f32::consts::{PI, TAU};

pub const STEPS: usize = 6;
/// sitting, and listening
pub const SITS: usize = STEPS;
/// the first of those from behind
pub const BEHIND: usize = STEPS + 1;
pub const N_HILL: usize = BEHIND * 2;
pub const HILL_FW: usize = 352;
pub const HILL_FH: usize = 328;
pub const HILL_ANCHOR: (f32, f32) = (176.0, 231.0);

const ROCK: [u32; 4] = [0x3c4044ff, 0x4a4e50ff, 0x33383eff, 0x575a56ff];
const TURF: [u32; 3] = [0x4a5e34ff, 0x5c7040ff, 0x3a4c2eff];
const WEED: [u32; 3] = [0x2c4a34ff, 0x3e5c38ff, 0x5a5a2cff];
const SHELL: u32 = 0xc4c0acff;
const PLANK: [u32; 2] = [0x6e5840ff, 0x56442fff];
const STONE: u32 = 0x8c8a82ff;
const SLATE: u32 = 0x3c4a50ff;
const LAMP: u32 = 0xa8ffd0ff;
const S: Mat = Mat::Stone;
const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;

/// how many times larger it is than it is modelled
pub const LARGE: f32 = 1.6;

fn r(j: usize, k: i32) -> f32 {
    h2(j as i32 * 7 + 3, k, 611)
}

/// On the mound, `a` round it and `t` up it (0 the rim, 1 the top).
fn on(a: f32, t: f32, low: f32) -> V3 {
    let c = (t * PI / 2.0).cos();
    [
        a.cos() * 2.75 * c,
        a.sin() * 2.05 * c,
        low + 2.0 + 1.75 * (t * PI / 2.0).sin(),
    ]
}

fn picture(k: usize) -> (P, B) {
    let (mut p, mut b) = (vec![], vec![]);
    let pose = k % BEHIND;
    let sits = pose == SITS;
    let ph = pose as f32 / STEPS as f32 * TAU;
    // (it comes down with each step, and when it sits it sits)
    let low = if sits { -1.05 } else { 0.06 * (ph * 2.0).cos() };
    mound(&mut p, low);
    for leg in 0..6 {
        limb(&mut p, leg, ph, low, sits);
    }
    face(&mut p, low, sits);
    wreck(&mut p, &mut b, low);
    steeple(&mut p, &mut b, low);
    if k >= BEHIND {
        for q in p.iter_mut() {
            for v in [&mut q.a, &mut q.b] {
                (v[0], v[1]) = (-v[0], -v[1]);
            }
        }
        for q in b.iter_mut() {
            (q.c[0], q.c[1]) = (-q.c[0], -q.c[1]);
        }
    }
    for q in p.iter_mut() {
        (q.a, q.b) = (mul(q.a, LARGE), mul(q.b, LARGE));
        (q.ra, q.rb) = (q.ra * LARGE, q.rb * LARGE);
    }
    for q in b.iter_mut() {
        (q.c, q.h) = (mul(q.c, LARGE), mul(q.h, LARGE));
    }
    (p, b)
}

fn mound(p: &mut P, low: f32) {
    // the bulk of it
    for (x, rr, z) in [
        (-1.45f32, 1.35f32, 1.9f32),
        (-0.5, 1.7, 2.0),
        (0.5, 1.7, 2.0),
        (1.4, 1.35, 1.85),
    ] {
        ball(p, [x, 0.0, low + z], rr, ROCK[0], S);
    }
    // crags all over it, bare below and green above
    for j in 0..120 {
        let t = r(j, 1).powf(0.8);
        let q = on(j as f32 * 2.399, t, low);
        let s = 0.24 + 0.26 * r(j, 2);
        let col = if t > 0.45 + 0.25 * r(j, 3) {
            TURF[j % 3]
        } else {
            ROCK[j % 4]
        };
        ball(p, q, s, col, if t > 0.6 { Mat::Leaf } else { M });
    }
    // sea-grass on the top, blown one way
    for j in 0..46 {
        let q = on(j as f32 * 2.399, 0.5 + 0.5 * r(j, 4), low);
        let end = [q[0] - 0.22, q[1] + 0.08, q[2] + 0.5 + 0.2 * r(j, 5)];
        pr(p, q, end, 0.05, 0.015, shade(TURF[j % 3], 1.25), Mat::Leaf);
    }
    // and weed hanging from the rim of it
    for j in 0..38 {
        let a = j as f32 / 38.0 * TAU;
        let q = on(a, 0.06, low);
        let long = 0.5 + 0.9 * r(j, 6);
        let v = arc(4, |t| {
            [
                q[0] * (1.02 + 0.02 * t) + 0.06 * (t * 5.0 + j as f32).sin(),
                q[1] * (1.02 + 0.02 * t),
                (q[2] + 0.1 - long * t).max(0.05),
            ]
        });
        chain(p, &v, 0.09, 0.03, WEED[j % 3], Mat::Leaf);
    }
    // barnacles, in companies
    for j in 0..44 {
        let a = (j / 6) as f32 * 0.95 + 0.13 * r(j, 7) + 0.2;
        let q = on(a + 0.1 * (j % 6) as f32, 0.1 + 0.25 * r(j, 8), low);
        ball(
            p,
            [q[0] * 1.12, q[1] * 1.12, q[2]],
            0.07 + 0.05 * r(j, 9),
            SHELL,
            M,
        );
    }
}

/// A leg: 0..3 down the one side from the front, 3..6 down the other. Three go
/// while three stand.
fn limb(p: &mut P, leg: usize, ph: f32, low: f32, sits: bool) {
    let side = if leg < 3 { 1.0f32 } else { -1.0 };
    let n = (leg % 3) as f32;
    let x = 1.55 - 1.55 * n;
    let at = ph
        + if (leg % 3 + leg / 3).is_multiple_of(2) {
            0.0
        } else {
            PI
        };
    let (go, up) = if sits {
        (0.0, 0.0)
    } else {
        (0.48 * at.cos(), 0.5 * (-at.sin()).max(0.0))
    };
    let hip = [x * 0.9, side * 1.35, low + 1.75];
    let out = if sits { 2.75 } else { 2.45 };
    let foot = [x * 1.25 + go, side * out, 0.16 + up];
    let knee = [
        x * 1.2 + go * 0.5,
        side * (out + 0.1),
        if sits { 1.15 } else { 1.95 + up * 0.7 },
    ];
    pr(p, hip, knee, 0.5, 0.36, ROCK[1], M);
    pr(p, knee, foot, 0.36, 0.3, ROCK[2], M);
    ball(p, knee, 0.42, ROCK[3], M);
    ball(
        p,
        [knee[0], knee[1], knee[2] + 0.25],
        0.26,
        TURF[leg % 3],
        Mat::Leaf,
    );
    // the foot: spread, and with stones under it for toes
    for j in 0..5 {
        let a = (j as f32 - 2.0) * 0.5 + side * PI / 2.0;
        let t = [
            foot[0] + 0.42 * a.cos(),
            foot[1] + 0.42 * a.sin(),
            foot[2] - 0.02,
        ];
        pr(p, foot, t, 0.24, 0.14, ROCK[(j + leg) % 4], M);
    }
    for j in 0..4 {
        let f = 0.2 + 0.2 * j as f32;
        let q = lerp3(knee, foot, f);
        ball(p, [q[0] + 0.28, q[1] + side * 0.1, q[2]], 0.08, SHELL, M);
    }
    let v = arc(3, |t| {
        [knee[0] + 0.1, knee[1] + side * 0.3, knee[2] - 0.7 * t]
    });
    chain(p, &v, 0.09, 0.03, WEED[leg % 3], Mat::Leaf);
}

fn face(p: &mut P, low: f32, sits: bool) {
    let z = low + if sits { 1.75 } else { 1.5 };
    // broad, and mostly mouth
    pr(p, [2.3, -0.95, z], [2.3, 0.95, z], 0.66, 0.66, ROCK[1], M);
    pr(
        p,
        [2.55, -0.85, z - 0.34],
        [2.55, 0.85, z - 0.34],
        0.44,
        0.44,
        ROCK[3],
        M,
    );
    let lip = arc(10, |t| {
        let y = -1.12 + 2.24 * t;
        [2.98 - 0.22 * y * y, y, z - 0.18 - 0.1 * (1.0 - y * y)]
    });
    chain(p, &lip, 0.055, 0.055, 0x14181cff, M);
    // the brow, like a ledge, with turf on it
    pr(
        p,
        [2.5, -0.95, z + 0.52],
        [2.5, 0.95, z + 0.52],
        0.26,
        0.26,
        ROCK[2],
        M,
    );
    for j in 0..9 {
        ball(
            p,
            [2.42, -0.96 + 0.24 * j as f32, z + 0.72],
            0.17,
            TURF[j % 3],
            Mat::Leaf,
        );
    }
    // six small lamps, three and three; half shut when it listens
    for j in 0..6 {
        let s = if j < 3 { 1.0f32 } else { -1.0 };
        let y = s * (0.36 + 0.3 * (j % 3) as f32);
        let e = [2.95 - 0.12 * y * y, y, z + 0.2 + 0.07 * (j % 3) as f32];
        ball(p, e, 0.115, 0x10161aff, M);
        let q = [e[0] + 0.07, e[1], e[2] - if sits { 0.04 } else { 0.0 }];
        ball(p, q, if sits { 0.05 } else { 0.085 }, LAMP, Mat::Glow);
    }
    // a beard of weed
    for j in 0..13 {
        let y = -0.9 + 0.15 * j as f32;
        let long = 0.4 + 0.5 * r(j, 21);
        let v = arc(3, |t| [2.85 - 0.1 * t, y, (z - 0.6 - long * t).max(0.05)]);
        chain(p, &v, 0.08, 0.03, WEED[j % 3], Mat::Leaf);
    }
}

/// A ship, stern down in the back of it, and most of a sail.
fn wreck(p: &mut P, b: &mut B, low: f32) {
    let o = [-1.35, 0.35, low + 3.25];
    for s in [-1.0f32, 1.0] {
        for c in 0..4 {
            let h = c as f32 * 0.17;
            let v = arc(6, |t| {
                [
                    o[0] - 0.85 + 1.7 * t,
                    o[1] + s
                        * (0.2 + 0.08 * c as f32)
                        * (1.0 - (2.0 * t - 0.75).powi(2)).max(0.0).sqrt(),
                    o[2] + h + 0.55 * t,
                ]
            });
            // (strakes are missing)
            let end = if c == 3 { 5 } else { 7 };
            chain(p, &v[..end], 0.085, 0.085, PLANK[c % 2], W);
        }
    }
    bx(
        b,
        [o[0], o[1], o[2] + 0.4],
        [0.6, 0.24, 0.03],
        0.0,
        PLANK[1],
        W,
    );
    let (foot, top) = (
        [o[0], o[1], o[2] + 0.3],
        [o[0] - 0.55, o[1] + 0.1, o[2] + 2.25],
    );
    pr(p, foot, top, 0.08, 0.05, PLANK[0], W);
    let y0 = lerp3(foot, top, 0.86);
    pr(
        p,
        [y0[0], y0[1] - 0.75, y0[2] + 0.1],
        [y0[0], y0[1] + 0.75, y0[2] - 0.1],
        0.04,
        0.04,
        PLANK[1],
        W,
    );
    // rags of a sail
    for j in 0..9 {
        let y = -0.66 + 0.165 * j as f32;
        let long = [1.1, 0.95, 1.15, 0.5, 0.9, 1.05, 0.35, 0.8, 0.6][j];
        let v = arc(4, |t| {
            [
                y0[0] + 0.1 + 0.16 * (t * PI).sin(),
                y0[1] + y,
                y0[2] - long * t,
            ]
        });
        chain(
            p,
            &v,
            0.1,
            0.06,
            [0xb8b098ff, 0xa49c86ff][j % 2],
            Mat::Cloth,
        );
    }
}

/// The steeple of somewhere, leaning a little, and its bell.
fn steeple(p: &mut P, b: &mut B, low: f32) {
    let o = [0.75, -0.3, low + 3.3];
    let w = 0.42;
    bx(b, [o[0], o[1], o[2] + 0.45], [w, w, 0.75], 0.12, STONE, S);
    // the belfry, open on all sides
    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        bx(
            b,
            [o[0] + sx * (w - 0.08), o[1] + sy * (w - 0.08), o[2] + 1.45],
            [0.075, 0.075, 0.28],
            0.0,
            STONE,
            S,
        );
    }
    pr(
        p,
        [o[0], o[1], o[2] + 1.32],
        [o[0], o[1], o[2] + 1.56],
        0.2,
        0.1,
        0xb08a3cff,
        Mat::Metal,
    );
    bx(
        b,
        [o[0], o[1], o[2] + 1.76],
        [w + 0.06, w + 0.06, 0.05],
        0.0,
        shade(STONE, 0.85),
        S,
    );
    pr(
        p,
        [o[0], o[1], o[2] + 1.8],
        [o[0] - 0.05, o[1], o[2] + 2.85],
        0.4,
        0.04,
        SLATE,
        M,
    );
    // a door half way up it, that leads nowhere now
    bx(
        b,
        [o[0] + w, o[1], o[2] + 0.3],
        [0.03, 0.14, 0.26],
        0.12,
        0x241c18ff,
        W,
    );
    for j in 0..6 {
        ball(
            p,
            [
                o[0] + 0.3 * (j as f32).cos(),
                o[1] + 0.42,
                o[2] + 0.1 + 0.16 * j as f32,
            ],
            0.09,
            [SHELL, WEED[0]][j % 2],
            M,
        );
    }
}

pub fn sheet() -> Sheet {
    Sheet::new(N_HILL, BEHIND, (HILL_FW, HILL_FH), HILL_ANCHOR, picture)
}
