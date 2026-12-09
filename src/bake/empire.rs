//! The empires' own props (`world/empires.rs`): Rome's cypresses, olives
//! and umbrella pines and its white marble columns; China's stone lions
//! and red paper lanterns.

use super::*;
use std::f32::consts::TAU;

fn ball(p: &mut Vec<Prim>, c: V3, r: f32, col: u32, mat: Mat) {
    prim(p, c, c, r, r, col, mat);
}

/// A cypress: a tall dark spire of foliage on a short trunk, as they stand
/// along the Roman roads. `v` varies its height and lean.
fn cypress(p: &mut Vec<Prim>, v: usize) {
    let bark = 0x3e2a1aff;
    let cols = [
        0x142414ffu32,
        0x1a2e1aff,
        0x203820ff,
        0x284228ff,
        0x31502eff,
    ];
    let top = 3.6 + v as f32 * 0.5;
    let lean = 0.03 + v as f32 * 0.03;
    prim(
        p,
        [0.0, 0.0, 0.0],
        [lean, 0.0, 0.6],
        0.09,
        0.06,
        bark,
        Mat::Wood,
    );
    // the spire: clumps stacked up the stem, broad low and pointed at the top
    let n = 9;
    for k in 0..n {
        let f = k as f32 / (n - 1) as f32;
        let z = 0.6 + f * (top - 0.9);
        let r = 0.42 * (1.0 - f * 0.78) * (1.0 - (1.0 - f).powi(6) * 0.4);
        let c = [lean * (1.0 + f), (hsh(k, 700 + v) - 0.5) * 0.06, z];
        trees::clump(
            p,
            c,
            r.max(0.08),
            (r * r * 420.0) as usize + 8,
            0.07,
            &cols,
            710 + v * 31 + k,
        );
    }
}

/// An olive: a gnarled, twisted trunk splitting low, a broad open crown of
/// grey-green leaves.
fn olive(p: &mut Vec<Prim>, v: usize) {
    let bark = 0x5a5244ff;
    let cols = [
        0x3a4632ffu32,
        0x4a563eff,
        0x5a664aff,
        0x6e7a5aff,
        0x8a9474ff,
    ];
    let fork = [0.1 - v as f32 * 0.15, 0.05, 0.7];
    prim(
        p,
        [0.0, 0.0, 0.0],
        [0.05, -0.04, 0.35],
        0.16,
        0.13,
        bark,
        Mat::Wood,
    );
    prim(p, [0.05, -0.04, 0.35], fork, 0.13, 0.1, bark, Mat::Wood);
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU + v as f32;
        let d = 0.55 + hsh(k, 720 + v) * 0.25;
        let end = [
            fork[0] + a.cos() * d * 0.7,
            fork[1] + a.sin() * d * 0.7,
            1.05 + hsh(k, 721) * 0.2,
        ];
        prim(p, fork, end, 0.07, 0.04, bark, Mat::Wood);
        let c = [
            fork[0] + a.cos() * d,
            fork[1] + a.sin() * d,
            1.25 + hsh(k, 722 + v) * 0.25,
        ];
        trees::clump(p, c, 0.38, 50, 0.06, &cols, 730 + v * 17 + k);
    }
    trees::clump(p, [fork[0], fork[1], 1.45], 0.4, 56, 0.06, &cols, 750 + v);
}

/// An umbrella pine: a tall bare trunk and a flat spreading canopy.
fn stone_pine(p: &mut Vec<Prim>) {
    let bark = 0x6a4a34ff;
    let cols = [
        0x1c3018ffu32,
        0x24391eff,
        0x2e4624ff,
        0x3a542cff,
        0x486432ff,
    ];
    let top = [0.25, 0.1, 2.9];
    prim(
        p,
        [0.0, 0.0, 0.0],
        [0.12, 0.05, 1.6],
        0.14,
        0.11,
        bark,
        Mat::Wood,
    );
    prim(p, [0.12, 0.05, 1.6], top, 0.11, 0.08, bark, Mat::Wood);
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU + 0.3;
        let d = 0.75 + hsh(k, 760) * 0.25;
        let c = [
            top[0] + a.cos() * d,
            top[1] + a.sin() * d,
            3.1 + hsh(k, 761) * 0.15,
        ];
        prim(
            p,
            top,
            [c[0] * 0.8, c[1] * 0.8, c[2] - 0.15],
            0.05,
            0.03,
            bark,
            Mat::Wood,
        );
        trees::clump(p, c, 0.45, 70, 0.07, &cols, 770 + k);
    }
    trees::clump(p, [top[0], top[1], 3.25], 0.55, 90, 0.07, &cols, 790);
}

/// A column of white marble: a stepped base, a fluted shaft tapering a
/// little, a capital with its volutes and a square abacus.
fn column(p: &mut Vec<Prim>, b: &mut Vec<BoxP>) {
    let marble = 0xe8e2d6ff;
    let shade = 0xd0c8b8ff;
    bx(b, [0.0, 0.0, 0.06], [0.36, 0.36, 0.06], shade, Mat::Stone);
    bx(b, [0.0, 0.0, 0.16], [0.3, 0.3, 0.04], marble, Mat::Matte);
    prim(
        p,
        [0.0, 0.0, 0.2],
        [0.0, 0.0, 0.26],
        0.27,
        0.25,
        marble,
        Mat::Matte,
    );
    prim(
        p,
        [0.0, 0.0, 0.26],
        [0.0, 0.0, 2.75],
        0.22,
        0.19,
        marble,
        Mat::Matte,
    );
    // the flutes: shallow grooves down the shaft
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU;
        prim(
            p,
            [a.cos() * 0.215, a.sin() * 0.215, 0.32],
            [a.cos() * 0.185, a.sin() * 0.185, 2.7],
            0.018,
            0.016,
            shade,
            Mat::Matte,
        );
    }
    prim(
        p,
        [0.0, 0.0, 2.75],
        [0.0, 0.0, 2.88],
        0.2,
        0.28,
        marble,
        Mat::Matte,
    );
    // the volutes either side, and the abacus over all
    for s in [-1.0f32, 1.0] {
        ball(p, [0.0, s * 0.24, 2.86], 0.07, shade, Mat::Matte);
    }
    bx(b, [0.0, 0.0, 2.95], [0.32, 0.32, 0.06], marble, Mat::Stone);
}

/// A stone lion of a palace gate: sitting up on a plinth, a curled mane,
/// a ball under one forepaw.
fn lion(p: &mut Vec<Prim>, b: &mut Vec<BoxP>) {
    let stone = 0x8a8478ff;
    let dark = 0x6a665eff;
    bx(b, [0.0, 0.0, 0.2], [0.42, 0.32, 0.2], dark, Mat::Stone);
    bx(b, [0.0, 0.0, 0.43], [0.38, 0.28, 0.03], stone, Mat::Stone);
    // haunches and body sitting up
    prim(
        p,
        [-0.15, 0.0, 0.62],
        [-0.15, 0.0, 0.62],
        0.22,
        0.22,
        stone,
        Mat::Matte,
    );
    prim(
        p,
        [-0.1, 0.0, 0.62],
        [0.08, 0.0, 1.05],
        0.18,
        0.15,
        stone,
        Mat::Matte,
    );
    // forelegs, one paw on the ball
    prim(
        p,
        [0.12, 0.12, 0.98],
        [0.2, 0.12, 0.48],
        0.06,
        0.06,
        stone,
        Mat::Matte,
    );
    prim(
        p,
        [0.12, -0.12, 0.98],
        [0.26, -0.12, 0.62],
        0.06,
        0.06,
        stone,
        Mat::Matte,
    );
    ball(p, [0.28, -0.12, 0.55], 0.09, dark, Mat::Matte);
    // the head in its curled mane, the jaws open
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU;
        ball(
            p,
            [0.08, a.cos() * 0.15, 1.2 + a.sin() * 0.15],
            0.07,
            dark,
            Mat::Hair,
        );
    }
    ball(p, [0.14, 0.0, 1.2], 0.14, stone, Mat::Matte);
    prim(
        p,
        [0.2, 0.0, 1.16],
        [0.3, 0.0, 1.14],
        0.07,
        0.06,
        stone,
        Mat::Matte,
    );
    ball(p, [0.3, 0.0, 1.08], 0.045, 0x3a3430ff, Mat::Detail);
    for s in [-1.0f32, 1.0] {
        ball(p, [0.24, s * 0.06, 1.26], 0.02, 0x1a1614ff, Mat::Detail);
    }
}

/// A red paper lantern hung from a post with a little roof over it, lit
/// from within or (by day) dark.
fn lantern(p: &mut Vec<Prim>, b: &mut Vec<BoxP>, lit: bool) {
    let wood = 0x3a2418ff;
    bx(
        b,
        [0.0, 0.0, 0.08],
        [0.16, 0.16, 0.08],
        0x6a665eff,
        Mat::Stone,
    );
    prim(
        p,
        [0.0, 0.0, 0.1],
        [0.0, 0.0, 2.2],
        0.05,
        0.045,
        wood,
        Mat::Wood,
    );
    prim(
        p,
        [0.0, 0.0, 2.05],
        [0.35, 0.0, 2.05],
        0.03,
        0.03,
        wood,
        Mat::Wood,
    );
    prim(
        p,
        [0.35, 0.0, 2.05],
        [0.35, 0.0, 1.92],
        0.01,
        0.01,
        wood,
        Mat::Wood,
    );
    let paper = if lit { 0xff5a2aff } else { 0x9a2a1aff };
    prim(
        p,
        [0.35, 0.0, 1.62],
        [0.35, 0.0, 1.86],
        0.15,
        0.15,
        paper,
        if lit { Mat::Glow } else { Mat::Matte },
    );
    for z in [1.6f32, 1.9] {
        prim(
            p,
            [0.35, 0.0, z],
            [0.35, 0.0, z + 0.03],
            0.1,
            0.1,
            0x2a1a10ff,
            Mat::Matte,
        );
    }
    // a gold tassel below
    prim(
        p,
        [0.35, 0.0, 1.58],
        [0.35, 0.0, 1.42],
        0.02,
        0.01,
        0xd8a840ff,
        Mat::Matte,
    );
}

pub(super) fn build(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
    match kind {
        k if (P_CYPRESS..P_CYPRESS + 2).contains(&k) => cypress(p, k - P_CYPRESS),
        k if (P_OLIVE..P_OLIVE + 2).contains(&k) => olive(p, k - P_OLIVE),
        P_STONEPINE => stone_pine(p),
        P_COLUMN => column(p, b),
        P_LION => lion(p, b),
        P_LANTERN => lantern(p, b, true),
        P_LANTERN_OUT => lantern(p, b, false),
        _ => return false,
    }
    true
}
