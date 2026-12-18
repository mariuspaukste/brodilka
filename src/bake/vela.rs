//! Velaquara's own (`world/vela.rs`): its royal palms, tall and grey and
//! smooth as columns under a green crownshaft; the traveller's palm, its
//! leaves spread in one great fan; the flame trees and the bougainvillea
//! (`bake/trees.rs`); and its street lamps of cast iron, two lanterns on a
//! scrolled arm over a fluted post.

use super::*;
use std::f32::consts::{PI, TAU};

/// A frond of a palm from `base`, out along `a` (radians about the trunk),
/// `len` long, rising `rise` before it arches over; leaflets hang from its
/// rib both sides.
#[allow(clippy::too_many_arguments)]
fn frond(p: &mut Vec<Prim>, base: V3, a: f32, len: f32, rise: f32, droop: f32, w0: f32, f: usize) {
    let mut prev = base;
    let segs = 7;
    for s in 1..=segs {
        let t = s as f32 / segs as f32;
        let h = rise * (t * PI * 0.85).sin() - t * t * droop;
        let pt = add(base, [a.cos() * len * t, a.sin() * len * t, h]);
        let w = w0 * (1.0 - t * 0.65);
        let col = [0x2a5a1cff, 0x346a22ff, 0x22481aff, 0x3e7428ff][(f + s) % 4];
        prim(p, prev, pt, w, w * 0.8, col, Mat::Leaf);
        if s > 1 {
            for side in [-1.0f32, 1.0] {
                let sa = a + side * PI / 2.0;
                let tip = add(
                    pt,
                    [
                        sa.cos() * w * 2.0,
                        sa.sin() * w * 2.0,
                        -0.14 * (1.0 - t * 0.3),
                    ],
                );
                prim(p, pt, tip, w * 0.42, 0.014, col, Mat::Leaf);
            }
        }
        prev = pt;
    }
}

pub(super) fn build(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
    match kind {
        k if (P_ROYALPALM..P_ROYALPALM + 2).contains(&k) => {
            // a royal palm: a smooth pale trunk swelling a little below the
            // middle, ringed faintly; a glossy green crownshaft; a crown of
            // long fronds, the lower ones hanging, the upper reaching up
            let v = k - P_ROYALPALM;
            // (as tall as the props' frames allow: a little over four metres
            // to the crown)
            let height = if v == 0 { 3.5 } else { 3.1 };
            let n = 16;
            for i in 0..n {
                let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                let girth = |t: f32| 0.13 - 0.035 * t + 0.025 * (t * PI * 1.4).sin();
                let col = if i % 3 == 0 { 0x8a867eff } else { 0x9a968cff };
                prim(
                    p,
                    [0.0, 0.0, height * t0],
                    [0.0, 0.0, height * t1],
                    girth(t0),
                    girth(t1),
                    col,
                    Mat::Matte,
                );
            }
            let top = [0.0, 0.0, height];
            let shaft = [0.0, 0.0, height + 0.6];
            prim(p, top, shaft, 0.11, 0.09, 0x3e6a2aff, Mat::Matte);
            let fronds = 12;
            for f in 0..fronds {
                let a = f as f32 / fronds as f32 * TAU + hsh(f, v + 21) * 0.4;
                let up = f % 3 == 0;
                let (len, rise, droop) = if up {
                    (1.1, 0.45, 0.3)
                } else {
                    (1.35 + hsh(f, v + 22) * 0.25, 0.25, 0.85)
                };
                frond(p, shaft, a, len, rise, droop, 0.13, f);
            }
            // the spear of the next frond, standing straight up
            prim(
                p,
                shaft,
                add(shaft, [0.0, 0.0, 0.4]),
                0.05,
                0.01,
                0x4a7a2aff,
                Mat::Leaf,
            );
        }
        P_FANPALM => {
            // the traveller's palm: a short ringed trunk, then its leaves in
            // one flat fan across it, each a long stalk and a broad paddle,
            // the outer ones torn by the wind
            for i in 0..6 {
                let (z0, z1) = (i as f32 * 0.22, (i + 1) as f32 * 0.22);
                let col = if i % 2 == 0 { 0x6a6050ff } else { 0x5a5244ff };
                prim(
                    p,
                    [0.0, 0.0, z0],
                    [0.0, 0.0, z1],
                    0.16,
                    0.15,
                    col,
                    Mat::Matte,
                );
            }
            let base = [0.0, 0.0, 1.3];
            let n = 13;
            for i in 0..n {
                // across the fan, -1 to 1: its plane stands along y
                let s = i as f32 / (n - 1) as f32 * 2.0 - 1.0;
                let ang = s * 1.35;
                let dir = [0.0, ang.sin(), ang.cos()];
                let stalk = 1.0 + (1.0 - s * s) * 0.6;
                let foot = add(base, [0.0, dir[1] * 0.1, dir[2] * 0.1]);
                let knee = add(base, [0.02, dir[1] * stalk, dir[2] * stalk]);
                prim(p, foot, knee, 0.045, 0.03, 0x5a7a3aff, Mat::Leaf);
                // the paddle: a long leaf blade, broadest in the middle,
                // drooping a little at its tip
                let blade = 1.1;
                let col = [0x2a5a20ff, 0x346a26ff, 0x24501cff][i % 3];
                let mut prev = knee;
                for j in 1..=5 {
                    let t = j as f32 / 5.0;
                    let pt = add(
                        knee,
                        [
                            0.03 * t,
                            dir[1] * blade * t,
                            dir[2] * blade * t - t * t * 0.25 * dir[1].abs(),
                        ],
                    );
                    let w = 0.19 * (t * PI).sin().max(0.35);
                    let torn = s.abs() > 0.7 && j > 2 && (i + j) % 2 == 0;
                    prim(
                        p,
                        prev,
                        pt,
                        w,
                        if torn { w * 0.4 } else { w * 0.9 },
                        col,
                        Mat::Leaf,
                    );
                    prev = pt;
                }
            }
        }
        k if (P_FLAMETREE..P_FLAMETREE + 3).contains(&k) => {
            super::trees::flame_tree(p, k - P_FLAMETREE)
        }
        k if (P_BOUGAIN..P_BOUGAIN + 2).contains(&k) => {
            super::trees::bougainvillea(p, k - P_BOUGAIN)
        }
        P_VLAMP | P_VLAMP_OUT => {
            // cast iron: a stepped plinth, a fluted post with a collar, a
            // scrolled cross-arm, and a lantern of glass at each end
            let iron = 0x24262aff;
            bx(b, [0.0, 0.0, 0.1], [0.2, 0.2, 0.1], 0x5a5650ff, Mat::Stone);
            prim(
                p,
                [0.0, 0.0, 0.2],
                [0.0, 0.0, 0.5],
                0.11,
                0.08,
                iron,
                Mat::Metal,
            );
            prim(
                p,
                [0.0, 0.0, 0.5],
                [0.0, 0.0, 2.6],
                0.055,
                0.045,
                iron,
                Mat::Metal,
            );
            for z in [0.52f32, 1.4, 2.55] {
                prim(
                    p,
                    [0.0, 0.0, z],
                    [0.0, 0.0, z + 0.06],
                    0.08,
                    0.08,
                    iron,
                    Mat::Metal,
                );
            }
            let lit = kind == P_VLAMP;
            for side in [-1.0f32, 1.0] {
                let end = [0.0, side * 0.42, 2.5];
                prim(p, [0.0, 0.0, 2.45], end, 0.025, 0.025, iron, Mat::Metal);
                // the scroll under the arm
                prim(
                    p,
                    [0.0, side * 0.05, 2.15],
                    [0.0, side * 0.3, 2.42],
                    0.018,
                    0.018,
                    iron,
                    Mat::Metal,
                );
                // the lantern: a cap, glass, a finial
                let gl = [0.0, side * 0.42, 2.3];
                prim(
                    p,
                    add(gl, [0.0, 0.0, -0.18]),
                    gl,
                    0.1,
                    0.12,
                    if lit { 0xffd890ff } else { 0x5a6a6aff },
                    if lit { Mat::Glow } else { Mat::Metal },
                );
                prim(
                    p,
                    add(gl, [0.0, 0.0, 0.0]),
                    add(gl, [0.0, 0.0, 0.1]),
                    0.14,
                    0.03,
                    iron,
                    Mat::Metal,
                );
                prim(
                    p,
                    add(gl, [0.0, 0.0, -0.2]),
                    add(gl, [0.0, 0.0, -0.16]),
                    0.08,
                    0.08,
                    iron,
                    Mat::Metal,
                );
            }
            prim(
                p,
                [0.0, 0.0, 2.62],
                [0.0, 0.0, 2.85],
                0.04,
                0.005,
                iron,
                Mat::Metal,
            );
        }
        _ => return false,
    }
    true
}
