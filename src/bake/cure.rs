//! Doctor Fairweather's (*Good for Everything*, `web/studio/plan.txt`): a blue
//! cart with a sun on it, and shelves let down; and a barrel that is never empty.
//! In tiles, facing +x.
use super::china::{arc, ball, bx, chain, pr, ring, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const I: Mat = Mat::Metal;
const BLUE: [u32; 2] = [0x2c5c9cff, 0x244c88ff];
const GILT: u32 = 0xecb840ff;

fn cart(p: &mut P, b: &mut B) {
    // the body: boards, blue; and an arched roof, striped
    for k in 0..6 {
        let y = -0.4 + k as f32 * 0.16;
        bx(b, [0.0, y, 0.92], [0.34, 0.079, 0.46], 0.0, BLUE[k % 2], W);
    }
    bx(b, [0.0, 0.0, 0.44], [0.4, 0.54, 0.035], 0.0, 0xb07038ff, W);
    for k in 0..7 {
        let y = -0.54 + k as f32 * 0.18;
        let c = if k % 2 == 0 { 0xf0e4c8ff } else { 0xc84434ff };
        let v = arc(9, |t| {
            let a = t * PI;
            [a.cos() * 0.44, y, 1.38 + a.sin() * 0.3]
        });
        chain(p, &v, 0.095, 0.095, c, M);
    }
    for y in [-0.55f32, 0.55] {
        ball(p, [0.0, y, 1.74], 0.05, GILT, I);
    }
    // the sun, on the side that people see
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let r = if k % 2 == 0 { 0.27 } else { 0.2 };
        pr(
            p,
            [0.36, a.cos() * 0.1, 1.16 + a.sin() * 0.1],
            [0.36, a.cos() * r, 1.16 + a.sin() * r],
            0.03,
            0.008,
            GILT,
            I,
        );
    }
    ball(p, [0.35, 0.0, 1.16], 0.12, 0xf8d058ff, I);
    // a shelf let down on two chains, and what is on it
    bx(b, [0.5, 0.0, 0.72], [0.15, 0.44, 0.022], 0.0, 0xd8a054ff, W);
    for y in [-0.42f32, 0.42] {
        pr(
            p,
            [0.62, y, 0.74],
            [0.35, y, 1.02],
            0.012,
            0.012,
            0x90949cff,
            I,
        );
    }
    for k in 0..7 {
        let y = -0.36 + k as f32 * 0.12;
        // (they are not all of them the same blue)
        let c = [
            0x1c48c8ff, 0x3464d4ff, 0x4c80dcff, 0x6c9ce4ff, 0x90b8ecff, 0xb4d4f4ff, 0xd8ecfcff,
        ][k];
        pr(p, [0.52, y, 0.75], [0.52, y, 0.87], 0.042, 0.036, c, I);
        pr(
            p,
            [0.52, y, 0.87],
            [0.52, y, 0.94],
            0.016,
            0.018,
            0xb88850ff,
            W,
        );
    }
    // wheels, red
    for y in [-0.56f32, 0.56] {
        let at = |a: f32, r: f32| [a.cos() * r, y, 0.33 + a.sin() * r];
        let rim = arc(19, |t| at(t * TAU, 0.31));
        chain(p, &rim, 0.036, 0.036, 0xb03828ff, W);
        for j in 0..4 {
            let a = j as f32 / 4.0 * PI;
            pr(p, at(a, -0.29), at(a, 0.29), 0.02, 0.02, 0xd8a054ff, W);
        }
        ball(p, [0.0, y, 0.33], 0.065, GILT, I);
    }
    // the shafts, down; there is a cat in the driver's place, painted or not
    for x in [-0.2f32, 0.2] {
        pr(
            p,
            [x, -0.56, 0.44],
            [x, -1.05, 0.08],
            0.03,
            0.025,
            0x7c4c28ff,
            W,
        );
    }
    // a lantern on the corner
    pr(
        p,
        [0.4, 0.6, 1.36],
        [0.4, 0.6, 1.24],
        0.012,
        0.012,
        0x90949cff,
        I,
    );
    ball(p, [0.4, 0.6, 1.17], 0.07, 0xffc458ff, Mat::Glow);
}

fn barrel(p: &mut P, b: &mut B) {
    // on a block, so that a jug goes under the tap
    bx(b, [0.0, 0.0, 0.08], [0.34, 0.34, 0.08], 0.0, 0x6c4828ff, W);
    for (z, r, s) in [
        (0.2f32, 0.3f32, 0.33f32),
        (0.36, 0.33, 0.35),
        (0.52, 0.35, 0.35),
        (0.68, 0.35, 0.33),
        (0.84, 0.33, 0.3),
    ] {
        for k in 0..14 {
            let a = k as f32 / 14.0 * TAU;
            let c = [0xa86c3cff, 0x986034ff, 0xb87c48ff][k % 3];
            pr(
                p,
                [a.cos() * (r - 0.05), a.sin() * (r - 0.05), z],
                [a.cos() * (s - 0.05), a.sin() * (s - 0.05), z + 0.16],
                0.078,
                0.078,
                c,
                W,
            );
        }
    }
    for (z, r) in [(0.28f32, 0.35f32), (0.52, 0.385), (0.8, 0.36)] {
        ring(p, [0.0, 0.0, z], r, 0.03, 0x5c606aff, I);
    }
    // the lid, with a handle; and a painted label
    for k in 0..5 {
        let r = 0.3 - k as f32 * 0.065;
        ring(
            p,
            [0.0, 0.0, 1.03],
            r,
            0.05,
            [0xc89058ff, 0xb88048ff][k % 2],
            W,
        );
    }
    pr(
        p,
        [0.0, -0.1, 1.11],
        [0.0, 0.1, 1.11],
        0.03,
        0.03,
        0x6c4828ff,
        W,
    );
    bx(
        b,
        [0.375, 0.0, 0.66],
        [0.02, 0.19, 0.09],
        0.0,
        0xf0e4c8ff,
        M,
    );
    for k in 0..3 {
        let z = 0.71 - k as f32 * 0.045;
        pr(
            p,
            [0.4, -0.13, z],
            [0.4, 0.13 - k as f32 * 0.05, z],
            0.008,
            0.008,
            0x2c5c9cff,
            M,
        );
    }
    // the tap; it drips
    pr(
        p,
        [0.34, 0.0, 0.36],
        [0.5, 0.0, 0.36],
        0.03,
        0.024,
        0xd8a840ff,
        I,
    );
    pr(
        p,
        [0.5, 0.0, 0.36],
        [0.5, 0.0, 0.29],
        0.024,
        0.02,
        0xd8a840ff,
        I,
    );
    ball(p, [0.5, 0.0, 0.2], 0.018, 0x90b8ecff, I);
    // a jug, under it
    pr(
        p,
        [0.52, 0.0, 0.02],
        [0.52, 0.0, 0.14],
        0.075,
        0.06,
        0x4c80b0ff,
        I,
    );
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    match kind.checked_sub(P_CURE) {
        Some(0) => {
            cart(p, b);
            // (she has to be able to stand up in it)
            const K: f32 = 1.3;
            for q in p.iter_mut() {
                (q.a, q.b) = (q.a.map(|v| v * K), q.b.map(|v| v * K));
                (q.ra, q.rb) = (q.ra * K, q.rb * K);
            }
            for q in b.iter_mut() {
                (q.c, q.h) = (q.c.map(|v| v * K), q.h.map(|v| v * K));
            }
        }
        Some(1) => barrel(p, b),
        _ => return false,
    }
    true
}
