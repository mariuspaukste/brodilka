//! The props of Dolgrim (`world/dolgrim.rs`): veins of ore in the rock,
//! the great carved pillars of its halls (whole and fallen), the Dimgate in
//! the mountain's face and the stair up to it from below, the fissures of
//! molten rock in the Pit of Flame, and the worn statues of the dwarf kings.

use super::*;
use std::f32::consts::{FRAC_PI_4, TAU};

/// dark granite, as the walls of the deep
const GRANITE: u32 = 0x3e3c42ff;
const GRANITE_DK: u32 = 0x2a282eff;
/// the dressed stone of the city's pillars and statues
const DRESSED: u32 = 0x55525aff;
const BRONZE: u32 = 0x8a6a2aff;

fn ball(p: &mut Vec<Prim>, c: V3, r: f32, col: u32, mat: Mat) {
    prim(p, c, c, r, r, col, mat);
}

fn norm(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}

/// a box turned to face the viewer (its length running across the screen)
fn facing(b: &mut Vec<BoxP>, c: V3, h: V3, color: u32, mat: Mat) {
    b.push(BoxP {
        c,
        h,
        yaw: -FRAC_PI_4,
        color,
        mat,
    });
}

/// A vein: a crag of granite pushing out of the rock face, its ore showing
/// in nuggets and seams on the side towards the viewer (mythril as pale,
/// shining shards).
fn vein(p: &mut Vec<Prim>, kind: usize) {
    let crag = [
        ([0.0f32, 0.0, 0.42], 0.5f32),
        ([-0.18, 0.1, 0.86], 0.38),
        ([0.12, -0.16, 1.1], 0.27),
        ([0.2, 0.22, 0.3], 0.26),
        ([-0.05, -0.28, 0.55], 0.3),
    ];
    for (k, &(c, r)) in crag.iter().enumerate() {
        ball(
            p,
            c,
            r,
            if k % 2 == 0 { GRANITE } else { GRANITE_DK },
            Mat::Matte,
        );
    }
    let (col, mat, rust) = match kind {
        0 => (0x6c6e76ffu32, Mat::Metal, 0x9a5030ffu32),
        1 => (0xe4e8eeff, Mat::Metal, 0x8a8c94ff),
        2 => (0xf2c43cff, Mat::Metal, 0x9a7a2aff),
        _ => (0xc8ecffff, Mat::Glow, 0x7aa8d8ff),
    };
    for k in 0..14 {
        let (c, r) = crag[k % crag.len()];
        // towards the viewer (+x +y) and up, scattered
        let d = norm([
            0.5 + hsh(k, 11) * 0.9,
            0.5 + hsh(k, 12) * 0.9 - 0.45,
            hsh(k, 13) * 1.2 - 0.25,
        ]);
        let at = add(c, mul(d, r * 0.93));
        if kind == 3 {
            // a crystal shard standing out of the rock
            let tip = add(
                at,
                mul(norm(add(d, [0.0, 0.0, 0.6])), 0.12 + hsh(k, 14) * 0.1),
            );
            prim(p, at, tip, 0.045, 0.008, col, Mat::Glow);
            ball(p, at, 0.04, 0xe8f6ffff, Mat::Metal);
        } else {
            let s = 0.035 + hsh(k, 15) * 0.045;
            ball(p, at, s, if k % 3 == 0 { rust } else { col }, mat);
            // a seam running from it over the rock
            let along = add(at, mul(norm([-d[1], d[0], 0.4]), 0.1));
            prim(p, at, along, s * 0.45, s * 0.3, col, mat);
        }
    }
}

/// A pillar of the halls: a stepped plinth, a square shaft of dressed
/// stone banded with bronze, a broad capital. Fallen, it stands broken off
/// at a man's height, a drum of it lying beside.
fn pillar(p: &mut Vec<Prim>, b: &mut Vec<BoxP>, broken: bool) {
    bx(
        b,
        [0.0, 0.0, 0.1],
        [0.44, 0.44, 0.1],
        GRANITE_DK,
        Mat::Stone,
    );
    bx(b, [0.0, 0.0, 0.3], [0.35, 0.35, 0.1], DRESSED, Mat::Stone);
    if broken {
        bx(b, [0.0, 0.0, 0.72], [0.25, 0.25, 0.32], DRESSED, Mat::Stone);
        bx(b, [0.0, 0.0, 0.62], [0.28, 0.28, 0.04], BRONZE, Mat::Metal);
        // the jagged break
        b.push(BoxP {
            c: [-0.06, 0.05, 1.1],
            h: [0.17, 0.15, 0.1],
            yaw: 0.35,
            color: DRESSED,
            mat: Mat::Stone,
        });
        b.push(BoxP {
            c: [-0.1, -0.08, 1.24],
            h: [0.1, 0.09, 0.08],
            yaw: 0.8,
            color: shade_col(DRESSED, 0.9),
            mat: Mat::Stone,
        });
        // a drum of the shaft on the floor, and chips of stone
        prim(
            p,
            [0.3, 0.42, 0.21],
            [0.62, 0.02, 0.21],
            0.21,
            0.21,
            DRESSED,
            Mat::Matte,
        );
        for k in 0..5 {
            let a = k as f32 * 1.7;
            ball(
                p,
                [0.1 + a.cos() * 0.4, -0.25 + a.sin() * 0.3, 0.05],
                0.04 + hsh(k, 21) * 0.05,
                shade_col(DRESSED, 0.85),
                Mat::Matte,
            );
        }
        return;
    }
    bx(b, [0.0, 0.0, 1.54], [0.24, 0.24, 1.14], DRESSED, Mat::Stone);
    for z in [0.75f32, 1.6, 2.4] {
        bx(b, [0.0, 0.0, z], [0.27, 0.27, 0.045], BRONZE, Mat::Metal);
    }
    // the knotwork cut in its face, between the bands
    for (k, z) in [1.05f32, 1.25, 1.95, 2.15].iter().enumerate() {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        prim(
            p,
            [0.245, -0.12 * s, *z - 0.07],
            [0.245, 0.12 * s, *z + 0.07],
            0.016,
            0.016,
            shade_col(DRESSED, 0.7),
            Mat::Matte,
        );
        prim(
            p,
            [-0.12 * s, 0.245, *z - 0.07],
            [0.12 * s, 0.245, *z + 0.07],
            0.016,
            0.016,
            shade_col(DRESSED, 0.7),
            Mat::Matte,
        );
    }
    bx(b, [0.0, 0.0, 2.74], [0.32, 0.32, 0.07], DRESSED, Mat::Stone);
    bx(
        b,
        [0.0, 0.0, 2.88],
        [0.4, 0.4, 0.07],
        shade_col(DRESSED, 1.1),
        Mat::Stone,
    );
}

/// The Dimgate: a doorway in the mountain's face, its posts and lintel of
/// dressed stone under a peaked hood, the way into the dark between them,
/// and on the stone the old rune-tree drawn in lines of pale light.
fn dimgate(p: &mut Vec<Prim>, b: &mut Vec<BoxP>) {
    let back = [-0.22f32, -0.22, 0.0];
    let across = [0.5f32, -0.5, 0.0];
    // the steps up to it
    facing(
        b,
        [0.18, 0.18, 0.05],
        [0.78, 0.24, 0.05],
        GRANITE,
        Mat::Stone,
    );
    facing(b, [0.0, 0.0, 0.14], [0.7, 0.2, 0.05], DRESSED, Mat::Stone);
    // the dark of the way in
    facing(
        b,
        add(back, [-0.06, -0.06, 1.15]),
        [0.52, 0.05, 1.0],
        0x050304ff,
        Mat::Matte,
    );
    for s in [-1.0f32, 1.0] {
        let c = add(back, mul(across, s * 1.12));
        facing(
            b,
            add(c, [0.0, 0.0, 1.2]),
            [0.15, 0.2, 1.02],
            DRESSED,
            Mat::Stone,
        );
        facing(
            b,
            add(c, [0.0, 0.0, 2.27]),
            [0.2, 0.24, 0.07],
            BRONZE,
            Mat::Metal,
        );
        facing(
            b,
            add(c, [0.0, 0.0, 0.2]),
            [0.2, 0.24, 0.1],
            GRANITE_DK,
            Mat::Stone,
        );
    }
    facing(
        b,
        add(back, [0.0, 0.0, 2.46]),
        [0.95, 0.24, 0.13],
        DRESSED,
        Mat::Stone,
    );
    // the peaked hood over it
    let apex = add(back, [0.0, 0.0, 3.05]);
    for s in [-1.0f32, 1.0] {
        let foot = add(add(back, mul(across, s * 1.35)), [0.0, 0.0, 2.6]);
        prim(p, foot, apex, 0.11, 0.09, DRESSED, Mat::Matte);
    }
    // the runes: an arch of points over a tree with seven stars above it
    let rune = 0x9cc8ffff;
    let face = add(back, [0.05, 0.05, 0.0]);
    let at = |u: f32, z: f32| add(add(face, mul(across, u)), [0.0, 0.0, z]);
    for k in 0..=12 {
        let a = k as f32 / 12.0 * std::f32::consts::PI;
        let q = at(a.cos() * 0.4, 1.55 + a.sin() * 0.55);
        prim(p, q, q, 0.018, 0.018, rune, Mat::Glow);
    }
    prim(
        p,
        at(0.0, 0.55),
        at(0.0, 1.55),
        0.014,
        0.014,
        rune,
        Mat::Glow,
    );
    for (u, z0, z1) in [
        (-0.2f32, 1.05, 1.3),
        (0.2, 1.05, 1.3),
        (-0.15, 1.3, 1.5),
        (0.15, 1.3, 1.5),
    ] {
        prim(p, at(0.0, z0), at(u, z1), 0.012, 0.012, rune, Mat::Glow);
    }
    for k in 0..7 {
        let a = (k as f32 / 6.0 - 0.5) * 1.6;
        let q = at(a.sin() * 0.28, 1.82 + a.cos() * 0.12);
        prim(p, q, q, 0.02, 0.02, 0xe0f0ffff, Mat::Glow);
    }
}

/// The foot of the long stair up to the Dimgate, seen from Dolgrim: steps
/// climbing away under an arch into the dark.
fn stair_up(p: &mut Vec<Prim>, b: &mut Vec<BoxP>) {
    let back = [-0.08f32, -0.08, 0.0];
    let across = [0.5f32, -0.5, 0.0];
    for k in 0..6 {
        let kf = k as f32;
        let top = 0.13 * (kf + 1.0);
        let c = add(back, [0.3 - kf * 0.1, 0.3 - kf * 0.1, top * 0.5]);
        facing(
            b,
            c,
            [0.55, 0.08, top * 0.5],
            if k % 2 == 0 { DRESSED } else { GRANITE },
            Mat::Stone,
        );
    }
    // the dark the stair goes up into
    facing(
        b,
        add(back, [-0.42, -0.42, 1.45]),
        [0.6, 0.05, 0.75],
        0x050304ff,
        Mat::Matte,
    );
    for s in [-1.0f32, 1.0] {
        let c = add(add(back, mul(across, s * 1.25)), [-0.25, -0.25, 0.0]);
        facing(
            b,
            add(c, [0.0, 0.0, 1.1]),
            [0.14, 0.2, 1.1],
            DRESSED,
            Mat::Stone,
        );
        facing(
            b,
            add(c, [0.0, 0.0, 2.1]),
            [0.19, 0.24, 0.06],
            BRONZE,
            Mat::Metal,
        );
    }
    facing(
        b,
        add(back, [-0.25, -0.25, 2.3]),
        [0.95, 0.22, 0.12],
        DRESSED,
        Mat::Stone,
    );
    let _ = p;
}

/// A fissure in the floor of the Pit: a jagged crack with molten rock
/// glowing in it, crusted black at its lips.
fn fissure(p: &mut Vec<Prim>, v: usize) {
    let n = 6;
    let pts: Vec<V3> = (0..n)
        .map(|k| {
            let t = k as f32 / (n - 1) as f32;
            let a = v as f32 * 1.3;
            let (u, w) = (t - 0.5, (hsh(k + v * 7, 31) - 0.5) * 0.35);
            let (s, c) = a.sin_cos();
            [u * c * 1.1 - w * s, u * s * 1.1 + w * c, 0.02]
        })
        .collect();
    for k in 0..n - 1 {
        let (a, b) = (pts[k], pts[k + 1]);
        let r = 0.07 - (k as f32 - 2.5).abs() * 0.012;
        prim(p, a, b, r, r, 0x2a1410ff, Mat::Matte);
        prim(
            p,
            add(a, [0.0, 0.0, 0.03]),
            add(b, [0.0, 0.0, 0.03]),
            r * 0.75,
            r * 0.75,
            0xff5a14ff,
            Mat::Glow,
        );
        prim(
            p,
            add(a, [0.0, 0.0, 0.05]),
            add(b, [0.0, 0.0, 0.05]),
            r * 0.35,
            r * 0.35,
            0xffd860ff,
            Mat::Glow,
        );
        // the black crust either side
        let d = norm([b[1] - a[1], a[0] - b[0], 0.0]);
        for s in [-1.0f32, 1.0] {
            let c = add(lerp3(a, b, 0.5), mul(d, s * (r + 0.05)));
            ball(
                p,
                c,
                0.05 + hsh(k * 2 + (s > 0.0) as usize, 32 + v) * 0.04,
                0x1e1412ff,
                Mat::Matte,
            );
        }
    }
    // embers spat out about it
    for k in 0..4 {
        let a = hsh(k, 33 + v) * TAU;
        let q = [a.cos() * 0.35, a.sin() * 0.35, 0.03];
        ball(p, q, 0.02, 0xff8a30ff, Mat::Glow);
    }
}

/// A statue of one of the old dwarf kings, worn by the ages: stout and
/// bearded under a crowned helm, hands folded on the haft of an axe set
/// head-down before him, on a high plinth.
fn dwarf_king(p: &mut Vec<Prim>, b: &mut Vec<BoxP>) {
    let stone = 0x6a665eff;
    let pale = 0x7e7a70ff;
    bx(
        b,
        [0.0, 0.0, 0.18],
        [0.42, 0.42, 0.18],
        GRANITE_DK,
        Mat::Stone,
    );
    bx(b, [0.0, 0.0, 0.42], [0.36, 0.36, 0.06], DRESSED, Mat::Stone);
    let f = [0.71f32, 0.71, 0.0];
    let l = [-0.71f32, 0.71, 0.0];
    let o = [0.0f32, 0.0, 0.48];
    let at = |fw: f32, lt: f32, z: f32| add(add(o, mul(f, fw)), add(mul(l, lt), [0.0, 0.0, z]));
    for s in [-1.0f32, 1.0] {
        prim(
            p,
            at(0.0, s * 0.12, 0.0),
            at(0.02, s * 0.12, 0.32),
            0.11,
            0.1,
            stone,
            Mat::Matte,
        );
        ball(p, at(0.06, s * 0.12, 0.03), 0.1, stone, Mat::Matte);
    }
    prim(
        p,
        at(0.0, 0.0, 0.32),
        at(0.0, 0.0, 0.98),
        0.3,
        0.26,
        stone,
        Mat::Matte,
    );
    // the arms, hands folded on the haft
    for s in [-1.0f32, 1.0] {
        prim(
            p,
            at(0.0, s * 0.28, 0.92),
            at(0.14, s * 0.2, 0.62),
            0.09,
            0.08,
            stone,
            Mat::Matte,
        );
        prim(
            p,
            at(0.14, s * 0.2, 0.62),
            at(0.26, s * 0.05, 0.7),
            0.08,
            0.07,
            stone,
            Mat::Matte,
        );
    }
    prim(
        p,
        at(0.3, 0.0, 0.0),
        at(0.3, 0.0, 0.82),
        0.035,
        0.035,
        pale,
        Mat::Matte,
    );
    for s in [-1.0f32, 1.0] {
        prim(
            p,
            at(0.3, 0.0, 0.1),
            at(0.3, s * 0.2, 0.0),
            0.05,
            0.02,
            pale,
            Mat::Matte,
        );
    }
    ball(p, at(0.27, 0.0, 0.7), 0.07, stone, Mat::Matte);
    // head, crowned helm, and the long forked beard
    ball(p, at(0.0, 0.0, 1.14), 0.15, stone, Mat::Matte);
    ball(p, at(-0.02, 0.0, 1.2), 0.155, pale, Mat::Matte);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let q = at(a.cos() * 0.13, a.sin() * 0.13, 1.33);
        prim(
            p,
            q,
            add(q, [0.0, 0.0, 0.06]),
            0.025,
            0.012,
            pale,
            Mat::Matte,
        );
    }
    for s in [-1.0f32, 1.0] {
        prim(
            p,
            at(0.12, s * 0.05, 1.1),
            at(0.25, s * 0.07, 0.72),
            0.08,
            0.035,
            pale,
            Mat::Matte,
        );
    }
}

pub(super) fn build(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
    match kind {
        k if (P_VEIN..P_VEIN + 4).contains(&k) => vein(p, k - P_VEIN),
        P_PILLAR => pillar(p, b, false),
        P_PILLAR_BROKEN => pillar(p, b, true),
        P_DIMGATE => dimgate(p, b),
        P_STAIR_UP => stair_up(p, b),
        k if (P_FISSURE..P_FISSURE + 3).contains(&k) => fissure(p, k - P_FISSURE),
        P_DWARFKING => dwarf_king(p, b),
        _ => return false,
    }
    true
}
