//! What goes on the North's roads (`game/cargo.rs`): a carter's wagon under
//! its canvas, a horse before it, in four steps of its walk; and what is
//! left of one. A sheet of its own, in frames as large as China's great
//! things (`bake/china.rs`), facing +x.
use super::*;
use std::f32::consts::TAU;

/// the four steps, then the wreck
pub const WAGON_WRECK: usize = 4;
/// an ox-cart of Rome's, four steps
pub const OXCART: usize = 5;
/// an elephant of the tropics under a merchant's load, four steps
pub const TUSKER: usize = 9;
/// a pack pony of Hrimland's under furs, four steps
pub const PONY: usize = 13;
/// a long-horned ox of Nyanza's under baskets, four steps
pub const PACKOX: usize = 17;
/// a white stag of the elves', a lantern on it, four steps
pub const STAG: usize = 21;
/// a sledge of Hrimland's, a reindeer before it, four steps
pub const SLEDGE: usize = 25;
/// a mammoth of the Bonemarch, under furs and red pots, four steps
pub const MAMMOTH: usize = 29;
const N_ROAD: usize = 33;
pub const ROAD_ANCHOR: (f32, f32) = (128.0, 188.0);

const WOOD: u32 = 0x7a5230ff;
const WOOD_DK: u32 = 0x4a3020ff;
const IRON: u32 = 0x5a5e66ff;
const CANVAS: u32 = 0xe4dcc4ff;
const CANVAS_DK: u32 = 0xc4b898ff;
const HORSE: u32 = 0x7a4c2cff;
const HORSE_DK: u32 = 0x3a2418ff;

type P = Vec<Prim>;
fn pr(p: &mut P, a: V3, b: V3, ra: f32, rb: f32, color: u32, mat: Mat) {
    prim(p, a, b, ra, rb, color, mat);
}
fn arc(n: usize, f: impl Fn(f32) -> V3) -> Vec<V3> {
    (0..=n).map(|k| f(k as f32 / n as f32)).collect()
}
fn chain(p: &mut P, v: &[V3], r: f32, color: u32, mat: Mat) {
    for w in v.windows(2) {
        pr(p, w[0], w[1], r, r, color, mat);
    }
}
fn slab(b: &mut Vec<BoxP>, c: V3, h: V3, color: u32) {
    b.push(BoxP {
        c,
        h,
        yaw: 0.0,
        color,
        mat: Mat::Wood,
    });
}

/// A wheel upright beside the wagon, turned so far.
fn wheel(p: &mut P, x: f32, y: f32, r: f32, turn: f32) {
    let rim = arc(20, |t| {
        [x + (t * TAU).cos() * r, y, r + (t * TAU).sin() * r]
    });
    chain(p, &rim, 0.045, WOOD_DK, Mat::Wood);
    let tyre = arc(20, |t| {
        [
            x + (t * TAU).cos() * (r + 0.035),
            y,
            r + (t * TAU).sin() * (r + 0.035),
        ]
    });
    chain(p, &tyre, 0.02, IRON, Mat::Metal);
    for k in 0..8 {
        let a = turn + k as f32 * TAU / 8.0;
        pr(
            p,
            [x, y, r],
            [x + a.cos() * r, y, r + a.sin() * r],
            0.026,
            0.022,
            WOOD,
            Mat::Wood,
        );
    }
    pr(
        p,
        [x, y - 0.05, r],
        [x, y + 0.05, r],
        0.07,
        0.07,
        IRON,
        Mat::Metal,
    );
}

/// The horse in the shafts, `s` of the way through its stride.
fn horse(p: &mut P, x: f32, s: f32) {
    let bob = 0.02 * (s * TAU * 2.0).sin();
    let z = 0.92 + bob;
    pr(
        p,
        [x - 0.42, 0.0, z],
        [x + 0.36, 0.0, z + 0.02],
        0.235,
        0.215,
        HORSE,
        Mat::Matte,
    );
    pr(
        p,
        [x - 0.45, 0.0, z + 0.03],
        [x - 0.3, 0.0, z],
        0.24,
        0.23,
        HORSE,
        Mat::Matte,
    );
    // the four legs, each in its time
    for (k, (dx, y)) in [
        (0.34f32, 0.11f32),
        (0.34, -0.11),
        (-0.42, 0.12),
        (-0.42, -0.12),
    ]
    .into_iter()
    .enumerate()
    {
        let a = (s + [0.0f32, 0.5, 0.75, 0.25][k]) * TAU;
        let (fore, up) = (a.cos() * 0.2, (a.sin() * 0.13).max(0.0));
        let knee = [x + dx + fore * 0.55 + 0.03, y, 0.48 + up * 0.7];
        let hoof = [x + dx + fore, y, 0.07 + up];
        pr(
            p,
            [x + dx, y, z - 0.12],
            knee,
            0.105,
            0.062,
            HORSE,
            Mat::Matte,
        );
        pr(p, knee, hoof, 0.055, 0.045, HORSE_DK, Mat::Matte);
        pr(
            p,
            hoof,
            [hoof[0] + 0.03, y, hoof[2] - 0.03],
            0.06,
            0.065,
            0x201812ff,
            Mat::Matte,
        );
    }
    // neck, head, ears; the mane and the tail
    let nod = 0.03 * (s * TAU).cos();
    let poll = [x + 0.72, 0.0, z + 0.52 + nod];
    pr(
        p,
        [x + 0.36, 0.0, z + 0.08],
        poll,
        0.18,
        0.1,
        HORSE,
        Mat::Matte,
    );
    let nose = [x + 1.0, 0.0, z + 0.28 + nod];
    pr(p, poll, nose, 0.1, 0.062, HORSE, Mat::Matte);
    pr(
        p,
        [nose[0] - 0.05, 0.0, nose[2] + 0.02],
        nose,
        0.066,
        0.06,
        HORSE_DK,
        Mat::Matte,
    );
    pr(
        p,
        [poll[0] + 0.02, 0.0, poll[2] + 0.05],
        [nose[0] - 0.1, 0.0, nose[2] + 0.12],
        0.03,
        0.025,
        0xeee4d4ff,
        Mat::Matte,
    );
    for y in [-0.05f32, 0.05] {
        pr(
            p,
            [poll[0] - 0.02, y, poll[2] + 0.07],
            [poll[0] - 0.01, y * 1.4, poll[2] + 0.17],
            0.03,
            0.01,
            HORSE_DK,
            Mat::Matte,
        );
        pr(
            p,
            [x + 0.86, y * 1.4, z + 0.45 + nod],
            [x + 0.86, y * 1.4, z + 0.45 + nod],
            0.018,
            0.018,
            0x100c0aff,
            Mat::Metal,
        );
    }
    let mane = arc(7, |t| {
        [x + 0.3 + 0.38 * t, 0.0, z + 0.24 + 0.36 * t + nod * t]
    });
    chain(p, &mane, 0.06, HORSE_DK, Mat::Matte);
    let sway = 0.05 * (s * TAU).sin();
    pr(
        p,
        [x - 0.66, 0.0, z + 0.1],
        [x - 0.78, sway, z - 0.4],
        0.05,
        0.03,
        HORSE_DK,
        Mat::Matte,
    );
    // collar, girth and traces
    let collar = arc(12, |t| {
        let a = t * TAU;
        [
            x + 0.36 + 0.05 * a.sin(),
            a.cos() * 0.215,
            z + 0.05 + a.sin() * 0.235,
        ]
    });
    chain(p, &collar, 0.045, 0x8a2c20ff, Mat::Matte);
    let girth = arc(12, |t| {
        let a = t * TAU;
        [x - 0.02, a.cos() * 0.235, z + a.sin() * 0.235]
    });
    chain(p, &girth, 0.022, HORSE_DK, Mat::Matte);
}

fn wagon(k: usize) -> (P, Vec<BoxP>) {
    let (mut p, mut b) = (vec![], vec![]);
    let s = k as f32 / 4.0;
    let turn = s * TAU / 8.0;
    // the bed, its planks, the axles
    slab(&mut b, [-0.75, 0.0, 0.66], [0.98, 0.44, 0.05], WOOD);
    for y in [-0.45f32, 0.45] {
        for (n, z) in [0.78f32, 0.92].into_iter().enumerate() {
            slab(
                &mut b,
                [-0.75, y, z],
                [1.0, 0.03, 0.06],
                [WOOD, 0x8a6038ff][n],
            );
        }
        for x in [-1.7f32, -1.05, -0.4, 0.2] {
            pr(
                &mut p,
                [x, y * 1.08, 0.6],
                [x, y * 1.12, 1.04],
                0.03,
                0.03,
                WOOD_DK,
                Mat::Wood,
            );
        }
    }
    for x in [-1.76f32, 0.24] {
        slab(&mut b, [x, 0.0, 0.85], [0.03, 0.44, 0.14], WOOD_DK);
    }
    for (x, r) in [(-1.35f32, 0.44f32), (-0.05, 0.36)] {
        pr(
            &mut p,
            [x, -0.56, r],
            [x, 0.56, r],
            0.045,
            0.045,
            WOOD_DK,
            Mat::Wood,
        );
        for y in [-0.58f32, 0.58] {
            wheel(&mut p, x, y, r, turn * 0.4 / r);
        }
    }
    // the canvas over its hoops: sagging a little between them
    for k in 0..30 {
        let t = k as f32 / 29.0;
        let x = -1.74 + t * 1.78;
        let sag = 0.05 * (t * 4.0 * std::f32::consts::PI).sin().abs();
        // (drawn in at either end)
        let end = (1.0 - (t * 2.0 - 1.0).abs().powi(6) * 0.13) - sag * 0.6;
        let v = arc(12, |u| {
            let a = u * std::f32::consts::PI;
            [
                x,
                a.cos() * 0.5 * end,
                0.98 + a.sin().powf(0.75) * 0.78 * end,
            ]
        });
        let c = if k % 7 == 3 { CANVAS_DK } else { CANVAS };
        chain(&mut p, &v, 0.042, c, Mat::Matte);
    }
    // (a patch, and the dark inside at the front)
    pr(
        &mut p,
        [-1.1, 0.42, 1.4],
        [-0.9, 0.42, 1.4],
        0.08,
        0.08,
        0xa8946cff,
        Mat::Matte,
    );
    for z in [1.1f32, 1.25, 1.4] {
        pr(
            &mut p,
            [0.05, -0.22, z],
            [0.05, 0.22, z],
            0.09,
            0.09,
            0x2a2018ff,
            Mat::Matte,
        );
    }
    // the box he sits on, a lantern, a barrel slung behind
    slab(&mut b, [0.34, 0.0, 0.98], [0.1, 0.36, 0.05], WOOD_DK);
    pr(
        &mut p,
        [0.26, 0.5, 1.5],
        [0.38, 0.52, 1.5],
        0.015,
        0.015,
        IRON,
        Mat::Metal,
    );
    pr(
        &mut p,
        [0.38, 0.52, 1.28],
        [0.38, 0.52, 1.4],
        0.055,
        0.055,
        0xffc860ff,
        Mat::Glow,
    );
    pr(
        &mut p,
        [-1.95, -0.2, 0.86],
        [-1.95, 0.2, 0.86],
        0.17,
        0.17,
        0x8a5c34ff,
        Mat::Wood,
    );
    for y in [-0.13f32, 0.13] {
        pr(
            &mut p,
            [-1.95, y, 0.86],
            [-1.95, y + 0.02, 0.86],
            0.18,
            0.18,
            IRON,
            Mat::Metal,
        );
    }
    // shafts, reins, and the horse
    for y in [-0.27f32, 0.27] {
        pr(
            &mut p,
            [0.2, y, 0.62],
            [1.72, y, 0.94],
            0.032,
            0.026,
            WOOD,
            Mat::Wood,
        );
        pr(
            &mut p,
            [0.4, y * 0.5, 1.2],
            [2.05, y * 0.35, 1.34],
            0.011,
            0.011,
            HORSE_DK,
            Mat::Matte,
        );
    }
    horse(&mut p, 1.32, s);
    (p, b)
}

/// On its side, one wheel off, the canvas torn over the hoops and what it
/// carried across the road.
fn wreck() -> (P, Vec<BoxP>) {
    let (mut p, mut b) = (vec![], vec![]);
    slab(&mut b, [-0.5, 0.32, 0.36], [0.9, 0.05, 0.36], WOOD);
    slab(&mut b, [-0.5, 0.0, 0.1], [0.94, 0.3, 0.05], 0x8a6038ff);
    wheel(&mut p, -1.1, 0.46, 0.4, 0.3);
    // (the other lies flat)
    let rim = arc(20, |t| {
        [
            0.85 + (t * TAU).cos() * 0.36,
            0.1 + (t * TAU).sin() * 0.36,
            0.06,
        ]
    });
    chain(&mut p, &rim, 0.045, WOOD_DK, Mat::Wood);
    for k in 0..5 {
        let a = k as f32 * TAU / 8.0 + 0.4;
        pr(
            &mut p,
            [0.85, 0.1, 0.07],
            [0.85 + a.cos() * 0.34, 0.1 + a.sin() * 0.34, 0.06],
            0.026,
            0.02,
            WOOD,
            Mat::Wood,
        );
    }
    for (n, x) in [-1.3f32, -0.75, -0.2, 0.3].into_iter().enumerate() {
        let v = arc(9, |u| {
            let a = u * std::f32::consts::PI;
            [x, 0.28 - a.sin() * 0.72, 0.42 + a.cos() * 0.34]
        });
        chain(&mut p, &v, 0.024, WOOD_DK, Mat::Wood);
        for k in 0..(4 - n) * 2 {
            let xx = x + 0.06 + k as f32 * 0.065;
            let v = arc(7, |u| {
                let a = (0.12 + u * (0.7 - 0.12 * n as f32)) * std::f32::consts::PI;
                [xx, 0.28 - a.sin() * 0.7, 0.42 + a.cos() * 0.33]
            });
            chain(
                &mut p,
                &v,
                0.04,
                if k % 3 == 1 { CANVAS_DK } else { CANVAS },
                Mat::Matte,
            );
        }
    }
    for (x, y, c) in [
        (0.35f32, -0.75f32, 0xb8a274ffu32),
        (0.62, -0.5, 0xa89264ff),
        (-0.2, -0.95, 0xb8a274ff),
    ] {
        pr(
            &mut p,
            [x, y, 0.13],
            [x + 0.18, y + 0.06, 0.13],
            0.14,
            0.1,
            c,
            Mat::Matte,
        );
    }
    slab(&mut b, [0.95, -0.55, 0.15], [0.15, 0.15, 0.15], WOOD);
    (p, b)
}

/// The ox itself, its shoulders at 1.6: how high its back is just now.
fn ox(p: &mut P, s: f32) -> f32 {
    let hide = 0xe4dccaff;
    let dk = 0xb4a894ff;
    let (x, bob) = (1.2f32, 0.02 * (s * TAU * 2.0).sin());
    let z = 0.88 + bob;
    pr(
        p,
        [x - 0.5, 0.0, z],
        [x + 0.4, 0.0, z + 0.04],
        0.27,
        0.27,
        hide,
        Mat::Matte,
    );
    pr(
        p,
        [x + 0.3, 0.0, z + 0.24],
        [x + 0.4, 0.0, z + 0.26],
        0.13,
        0.13,
        hide,
        Mat::Matte,
    );
    for (j, (dx, y)) in [
        (0.36f32, 0.14f32),
        (0.36, -0.14),
        (-0.5, 0.15),
        (-0.5, -0.15),
    ]
    .into_iter()
    .enumerate()
    {
        let a = (s + [0.0f32, 0.5, 0.75, 0.25][j]) * TAU;
        let (fore, up) = (a.cos() * 0.15, (a.sin() * 0.1).max(0.0));
        let knee = [x + dx + fore * 0.6 + 0.02, y, 0.42 + up * 0.7];
        let hoof = [x + dx + fore, y, 0.07 + up];
        pr(p, [x + dx, y, z - 0.12], knee, 0.12, 0.07, hide, Mat::Matte);
        pr(p, knee, hoof, 0.06, 0.055, dk, Mat::Matte);
        pr(
            p,
            hoof,
            [hoof[0] + 0.03, y, hoof[2] - 0.03],
            0.065,
            0.07,
            0x2a201aff,
            Mat::Matte,
        );
    }
    let nod = 0.03 * (s * TAU).cos();
    pr(
        p,
        [x + 0.45, 0.0, z + 0.06],
        [x + 0.82, 0.0, z + 0.14 + nod],
        0.2,
        0.14,
        hide,
        Mat::Matte,
    );
    pr(
        p,
        [x + 0.5, 0.0, z - 0.2],
        [x + 0.7, 0.0, z - 0.02],
        0.05,
        0.08,
        dk,
        Mat::Matte,
    );
    let poll = [x + 0.86, 0.0, z + 0.2 + nod];
    pr(
        p,
        poll,
        [x + 1.12, 0.0, z - 0.04 + nod],
        0.13,
        0.085,
        hide,
        Mat::Matte,
    );
    pr(
        p,
        [x + 1.14, 0.0, z - 0.06 + nod],
        [x + 1.16, 0.0, z - 0.07 + nod],
        0.075,
        0.07,
        0x5a4a44ff,
        Mat::Matte,
    );
    for q in [-1.0f32, 1.0] {
        pr(
            p,
            [poll[0], q * 0.1, poll[2] + 0.08],
            [poll[0] - 0.02, q * 0.34, poll[2] + 0.14],
            0.036,
            0.028,
            0xd8c8a0ff,
            Mat::Metal,
        );
        pr(
            p,
            [poll[0] - 0.02, q * 0.34, poll[2] + 0.14],
            [poll[0] + 0.06, q * 0.4, poll[2] + 0.3],
            0.028,
            0.012,
            0x3a2c22ff,
            Mat::Metal,
        );
        pr(
            p,
            [poll[0] - 0.04, q * 0.12, poll[2]],
            [poll[0] - 0.1, q * 0.28, poll[2] - 0.05],
            0.045,
            0.03,
            dk,
            Mat::Matte,
        );
        pr(
            p,
            [poll[0] + 0.1, q * 0.11, poll[2] - 0.03],
            [poll[0] + 0.1, q * 0.11, poll[2] - 0.03],
            0.02,
            0.02,
            0x100c0aff,
            Mat::Metal,
        );
    }
    pr(
        p,
        [x - 0.76, 0.0, z + 0.05],
        [x - 0.84, 0.06 * (s * TAU).sin(), z - 0.42],
        0.03,
        0.02,
        dk,
        Mat::Matte,
    );
    z
}

/// A two-wheeled cart of the Via Ostiensis, solid wheels, jars in straw,
/// and a white ox under the yoke.
fn oxcart(k: usize) -> (P, Vec<BoxP>) {
    let (mut p, mut b) = (vec![], vec![]);
    let s = k as f32 / 4.0;
    slab(&mut b, [-0.75, 0.0, 0.68], [0.82, 0.46, 0.05], WOOD);
    for y in [-0.5f32, 0.5] {
        for x in [-1.5f32, -1.1, -0.7, -0.3, 0.0] {
            pr(
                &mut p,
                [x, y * 0.94, 0.7],
                [x, y * 1.06, 1.12],
                0.03,
                0.026,
                WOOD_DK,
                Mat::Wood,
            );
        }
        pr(
            &mut p,
            [-1.55, y * 1.05, 1.1],
            [0.05, y * 1.05, 1.1],
            0.032,
            0.032,
            WOOD,
            Mat::Wood,
        );
        // a wheel of three planks, iron round it
        for j in 0..6 {
            let r = 0.46 * (j as f32 + 0.5) / 6.0;
            let v = arc(18, |t| {
                [
                    -0.75 + (t * TAU).cos() * r,
                    y * 1.18,
                    0.5 + (t * TAU).sin() * r,
                ]
            });
            chain(&mut p, &v, 0.045, 0x8a6038ff, Mat::Wood);
        }
        let v = arc(22, |t| {
            [
                -0.75 + (t * TAU).cos() * 0.48,
                y * 1.18,
                0.5 + (t * TAU).sin() * 0.48,
            ]
        });
        chain(&mut p, &v, 0.035, IRON, Mat::Metal);
        let a = s * TAU / 6.0;
        for q in [-1.0f32, 1.0] {
            let (c, d) = (a.cos(), a.sin());
            pr(
                &mut p,
                [
                    -0.75 - c * 0.4 - d * 0.14 * q,
                    y * 1.26,
                    0.5 - d * 0.4 + c * 0.14 * q,
                ],
                [
                    -0.75 + c * 0.4 - d * 0.14 * q,
                    y * 1.26,
                    0.5 + d * 0.4 + c * 0.14 * q,
                ],
                0.02,
                0.02,
                WOOD_DK,
                Mat::Wood,
            );
        }
        pr(
            &mut p,
            [-0.75, y * 1.1, 0.5],
            [-0.75, y * 1.34, 0.5],
            0.08,
            0.06,
            IRON,
            Mat::Metal,
        );
    }
    // the load: two rows of amphorae, a sack, straw
    for j in 0..10 {
        let (x, y) = (
            -1.42 + (j % 5) as f32 * 0.32,
            if j < 5 { -0.2 } else { 0.2 },
        );
        let c = [0xc07848ffu32, 0xb06a40ff, 0xd08c5cff][j % 3];
        for q in 0..=8 {
            let t = q as f32 / 8.0;
            let r = if t < 0.68 {
                0.05 + 0.115 * (t * 4.2).sin().max(0.0)
            } else {
                0.05
            };
            pr(
                &mut p,
                [x, y, 0.72 + t * 0.78],
                [x, y, 0.72 + t * 0.78],
                r,
                r,
                c,
                Mat::Matte,
            );
        }
        pr(
            &mut p,
            [x, y, 1.52],
            [x, y, 1.55],
            0.065,
            0.06,
            0x8a4e30ff,
            Mat::Matte,
        );
    }
    for j in 0..30 {
        let f = j as f32;
        let (x, y) = (
            -1.5 + (f * 0.618).fract() * 1.55,
            -0.38 + (f * 0.381).fract() * 0.76,
        );
        pr(
            &mut p,
            [x, y, 0.8],
            [x + 0.12, y + 0.05 * (f * 2.0).sin(), 0.9],
            0.022,
            0.012,
            0xd8b860ff,
            Mat::Matte,
        );
    }
    // the pole, the yoke, the ox
    pr(
        &mut p,
        [0.0, 0.0, 0.7],
        [1.75, 0.0, 1.02],
        0.045,
        0.035,
        WOOD_DK,
        Mat::Wood,
    );
    let z = ox(&mut p, s);
    let x = 1.2f32;
    pr(
        &mut p,
        [x + 0.56, -0.4, z + 0.27],
        [x + 0.56, 0.4, z + 0.27],
        0.05,
        0.05,
        WOOD,
        Mat::Wood,
    );
    (p, b)
}

/// An elephant on the jungle road: bales and brass roped high on a quilted
/// pad, bells at its neck.
fn tusker(k: usize) -> (P, Vec<BoxP>) {
    let look = crate::render::elephant_look(0);
    let mut p = super::elephant::walking(&look, k, 4);
    let mut b = vec![];
    // the pad: quilted red, a yellow border
    for i in 0..=11 {
        let x = -0.95 + i as f32 * 0.085;
        for j in -5..=5i32 {
            let a = j as f32 * 0.23;
            let c = if i == 0 || i == 11 || j.abs() == 5 {
                0xe8b040ff
            } else if (i + j) % 2 == 0 {
                0xb83028ff
            } else {
                0x9a2424ff
            };
            let q = [x, a.sin() * 0.66, 1.42 + a.cos() * 0.66];
            pr(&mut p, q, q, 0.075, 0.075, c, Mat::Cloth);
        }
    }
    // bales of cotton either side, sacks of pepper and pots on top
    for y in [-0.68f32, 0.68] {
        slab(&mut b, [-0.5, y, 1.72], [0.34, 0.2, 0.24], 0xe8e2d2ff);
        for x in [-0.7f32, -0.5, -0.3] {
            pr(
                &mut p,
                [x, y * 1.31, 1.47],
                [x, y * 1.31, 1.97],
                0.02,
                0.02,
                0x7a5a34ff,
                Mat::Matte,
            );
            pr(
                &mut p,
                [x, y * 1.31, 1.97],
                [x, y * 0.6, 2.0],
                0.02,
                0.02,
                0x7a5a34ff,
                Mat::Matte,
            );
        }
    }
    for (x, y, c) in [
        (-0.72f32, -0.2f32, 0xb8965cffu32),
        (-0.72, 0.22, 0xa88450ff),
        (-0.32, 0.0, 0xc0a068ff),
        (-0.52, 0.02, 0xb08c54ff),
    ] {
        let z = if x == -0.52 { 2.5 } else { 2.2 };
        pr(
            &mut p,
            [x, y, z],
            [x, y, z + 0.14],
            0.2,
            0.14,
            c,
            Mat::Matte,
        );
        pr(
            &mut p,
            [x, y, z + 0.3],
            [x, y, z + 0.34],
            0.05,
            0.07,
            0x7a5a34ff,
            Mat::Matte,
        );
    }
    for (x, y) in [(-0.95f32, -0.45f32), (-0.95, 0.42), (-0.98, 0.0)] {
        pr(
            &mut p,
            [x, y, 2.0],
            [x, y, 2.1],
            0.13,
            0.11,
            0xc89a44ff,
            Mat::Metal,
        );
        pr(
            &mut p,
            [x, y, 2.22],
            [x, y, 2.25],
            0.08,
            0.09,
            0xe0b860ff,
            Mat::Metal,
        );
    }
    let v = arc(10, |t| {
        let a = (t - 0.5) * 3.6;
        [0.42 - 0.1 * a.cos(), a.sin() * 0.5, 1.5 - 0.42 * a.cos()]
    });
    for q in &v {
        pr(&mut p, *q, *q, 0.055, 0.055, 0xe0b040ff, Mat::Metal);
    }
    (p, b)
}

/// Change what has been drawn since `from`: its size, its place, its colours.
fn made_over(p: &mut P, size: f32, dx: f32, cols: &[(u32, u32)]) {
    for q in p.iter_mut() {
        for v in [&mut q.a, &mut q.b] {
            *v = [v[0] * size + dx, v[1] * size, v[2] * size];
        }
        q.ra *= size;
        q.rb *= size;
        if let Some(c) = cols.iter().find(|c| c.0 == q.color) {
            q.color = c.1;
        }
    }
}

/// A pony of Hrimland's: small, dun and shaggy, with its mane in its eyes;
/// furs over its back, a red shield to each side, a chest behind.
fn pony(k: usize) -> (P, Vec<BoxP>) {
    let s = k as f32 / 4.0;
    let mut p = vec![];
    horse(&mut p, 0.0, s);
    let (coat, dark, pale) = (0xb48a58ff, 0x3c2c20ff, 0xe4d4acff);
    made_over(
        &mut p,
        0.86,
        0.0,
        &[(HORSE, coat), (HORSE_DK, dark), (0x8a2c20ff, 0x5c4430ff)],
    );
    let z = 0.79 + 0.017 * (s * TAU * 2.0).sin();
    let nod = 0.026 * (s * TAU).cos();
    // a mane that falls on both sides, and a fringe
    for j in 0..14 {
        let t = (j / 2) as f32 / 6.0;
        let q = if j % 2 == 0 { -1.0 } else { 1.0 };
        let top = [0.28 + 0.33 * t, 0.0, z + 0.24 + 0.33 * t + nod * t];
        let c = if j % 4 < 2 { pale } else { dark };
        pr(
            &mut p,
            top,
            [top[0] - 0.05, q * 0.15, top[2] - 0.2],
            0.05,
            0.022,
            c,
            Mat::Matte,
        );
    }
    for y in [-0.03f32, 0.03] {
        pr(
            &mut p,
            [0.62, y, z + 0.52 + nod],
            [0.76, y * 1.6, z + 0.38 + nod],
            0.045,
            0.02,
            pale,
            Mat::Matte,
        );
    }
    // the feathers at its feet, and its belly
    for j in 0..12 {
        let x = -0.4 + j as f32 * 0.065;
        pr(
            &mut p,
            [x, 0.08 * ((j % 3) as f32 - 1.0), z - 0.16],
            [x - 0.02, 0.09 * ((j % 3) as f32 - 1.0), z - 0.27],
            0.04,
            0.015,
            coat,
            Mat::Matte,
        );
    }
    // furs: grey, red, white, one over another, tails hanging
    for (j, (x, c, lit)) in [
        (-0.36f32, 0x8c8c94ffu32, 0xc4c4ccffu32),
        (-0.2, 0xb4602cff, 0xe09050ff),
        (-0.04, 0xe8e4dcff, 0xffffffff),
        (0.11, 0x5c4434ff, 0x8c6c50ff),
    ]
    .into_iter()
    .enumerate()
    {
        let lift = 0.04 * (j % 2) as f32;
        for i in -7..=7i32 {
            let a = i as f32 * 0.2;
            let q = [x, a.sin() * 0.3, z + 0.02 + lift + a.cos() * 0.3];
            let c = if i % 3 == 0 { lit } else { c };
            pr(&mut p, q, q, 0.085, 0.085, c, Mat::Cloth);
        }
        for q in [-1.0f32, 1.0] {
            pr(
                &mut p,
                [x, q * 0.31, z + 0.02],
                [x + 0.03, q * 0.35, z - 0.26],
                0.05,
                0.018,
                lit,
                Mat::Cloth,
            );
        }
    }
    // a roll on top, tied
    pr(
        &mut p,
        [-0.42, 0.0, z + 0.44],
        [0.16, 0.0, z + 0.44],
        0.11,
        0.11,
        0x6c5444ff,
        Mat::Cloth,
    );
    for x in [-0.28f32, 0.02] {
        let v = arc(12, |t| {
            let a = t * TAU;
            [x, a.cos() * 0.12, z + 0.44 + a.sin() * 0.12]
        });
        chain(&mut p, &v, 0.018, 0xd8b868ff, Mat::Matte);
    }
    // the shields
    for y in [-0.42f32, 0.42] {
        for r in 0..5 {
            let r = r as f32 * 0.045;
            let v = arc(14, |t| {
                let a = t * TAU;
                [-0.12 + a.cos() * r, y, z - 0.02 + a.sin() * r]
            });
            let c = if (0.04..0.13).contains(&r) {
                0xa83024ff
            } else {
                0xe0d4b8ff
            };
            chain(&mut p, &v, 0.028, c, Mat::Wood);
        }
        pr(
            &mut p,
            [-0.12, y * 1.02, z - 0.02],
            [-0.12, y * 1.1, z - 0.02],
            0.055,
            0.035,
            0xb0b4bcff,
            Mat::Metal,
        );
    }
    (p, vec![])
}

/// An ox of Nyanza's: white, brown at the neck, with horns as long as a
/// man's arm, bent like a lyre; baskets on both sides, tusk-white salt and a
/// striped cloth, and a small box that nobody mentions.
fn packox(k: usize) -> (P, Vec<BoxP>) {
    let s = k as f32 / 4.0;
    let (mut p, mut b) = (vec![], vec![]);
    let z = ox(&mut p, s);
    // (its own horns are Rome's)
    p.retain(|q| !matches!(q.color, 0xd8c8a0ff | 0x3a2c22ff));
    made_over(
        &mut p,
        1.04,
        -1.25,
        &[(0xe4dccaff, 0xf0e8dcff), (0xb4a894ff, 0xb87848ff)],
    );
    let z = z * 1.04;
    let nod = 0.03 * (s * TAU).cos();
    // brown over the shoulder and along the neck
    for (x, y, dz, r) in [
        (0.32f32, 0.2f32, 0.1f32, 0.13f32),
        (0.32, -0.2, 0.1, 0.13),
        (0.5, 0.12, 0.14, 0.12),
        (0.5, -0.12, 0.14, 0.12),
        (-0.5, 0.2, 0.06, 0.12),
        (-0.46, -0.2, 0.08, 0.13),
    ] {
        pr(
            &mut p,
            [x, y, z + dz],
            [x + 0.05, y, z + dz - 0.08],
            r,
            r * 0.8,
            0xb06c3cff,
            Mat::Matte,
        );
    }
    for q in [-1.0f32, 1.0] {
        let v = arc(12, |t| {
            [
                0.88 - 0.1 * t,
                q * (0.09 + 0.36 * (t * 2.5).sin()),
                z + 0.3 + nod + 0.72 * t,
            ]
        });
        for (j, w) in v.windows(2).enumerate() {
            let r = 0.062 - 0.0042 * j as f32;
            let c = if j > 8 { 0x4c3c30ff } else { 0xe8dcc0ff };
            pr(&mut p, w[0], w[1], r, r - 0.004, c, Mat::Metal);
        }
    }
    // a striped cloth
    for i in 0..9 {
        let x = -0.56 + i as f32 * 0.085;
        for j in -5..=5i32 {
            let a = j as f32 * 0.24;
            let c = [0xc83c28ff, 0xf0b840ff, 0x20685cff][(i / 2) % 3];
            let q = [x, a.sin() * 0.3, z + a.cos() * 0.3];
            pr(&mut p, q, q, 0.06, 0.06, c, Mat::Cloth);
        }
    }
    // baskets, woven
    for y in [-0.46f32, 0.46] {
        for x in [-0.42f32, 0.0] {
            for i in 0..7 {
                let t = i as f32 / 6.0;
                let r = 0.12 + 0.075 * (t * 2.3).sin();
                let v = arc(14, |u| {
                    let a = u * TAU;
                    [x + a.cos() * r, y + a.sin() * r * 0.8, z - 0.24 + t * 0.4]
                });
                let c = [0xc89850ff, 0xa87838ff, 0x7c3c24ff][[0, 1, 0, 2, 0, 1, 0][i]];
                chain(&mut p, &v, 0.036, c, Mat::Matte);
            }
            let c = if x < -0.2 { 0xf4f0e8ff } else { 0xd8a848ff };
            pr(
                &mut p,
                [x, y, z + 0.13],
                [x, y, z + 0.2],
                0.15,
                0.09,
                c,
                Mat::Matte,
            );
        }
    }
    b.push(BoxP {
        c: [-0.22, 0.0, z + 0.42],
        h: [0.17, 0.12, 0.09],
        yaw: 0.0,
        color: 0x5c3420ff,
        mat: Mat::Wood,
    });
    for x in [-0.32f32, -0.12] {
        pr(
            &mut p,
            [x, -0.13, z + 0.42],
            [x, 0.13, z + 0.42],
            0.02,
            0.02,
            0xf0c850ff,
            Mat::Metal,
        );
        pr(
            &mut p,
            [x, -0.12, z + 0.51],
            [x, 0.12, z + 0.51],
            0.018,
            0.018,
            0xf0c850ff,
            Mat::Metal,
        );
    }
    (p, b)
}

/// A stag of the elves': white, with antlers like a winter tree that has been
/// gilded; two silk-wrapped packs, small bells, and a star in a lantern.
fn stag(k: usize) -> (P, Vec<BoxP>) {
    let s = k as f32 / 4.0;
    let mut p = vec![];
    horse(&mut p, 0.0, s);
    // (no mane to speak of, nor a horse's tail)
    let (white, shade) = (0xf4f4f8ff, 0xc4c8d8ff);
    p.retain(|q| !(q.color == HORSE_DK && (q.a[0] > 0.25 && q.a[2] > 1.1 || q.a[0] < -0.6)));
    made_over(
        &mut p,
        0.96,
        0.0,
        &[(HORSE, white), (HORSE_DK, shade), (0x8a2c20ff, 0xc8d4ecff)],
    );
    let z = 0.883 + 0.019 * (s * TAU * 2.0).sin();
    let nod = 0.029 * (s * TAU).cos();
    // the ruff, and a scut
    for j in 0..9 {
        let a = -1.2 + j as f32 * 0.3;
        pr(
            &mut p,
            [0.42, a.sin() * 0.15, z + 0.12],
            [0.44, a.sin() * 0.2, z - 0.16],
            0.07,
            0.02,
            white,
            Mat::Matte,
        );
    }
    pr(
        &mut p,
        [-0.64, 0.0, z + 0.12],
        [-0.72, 0.0, z + 0.0],
        0.07,
        0.03,
        white,
        Mat::Matte,
    );
    // the antlers
    let poll = [0.69, 0.0, z + 0.54 + nod];
    for q in [-1.0f32, 1.0] {
        let beam = |t: f32| {
            [
                poll[0] - 0.24 * (t * 2.4).sin() + 0.12 * t,
                q * (0.05 + 0.34 * (t * 1.9).sin()),
                poll[2] + 0.06 + 0.72 * t,
            ]
        };
        let v = arc(10, beam);
        for (j, w) in v.windows(2).enumerate() {
            let r = 0.04 - 0.0026 * j as f32;
            pr(&mut p, w[0], w[1], r, r, 0xe8c868ff, Mat::Metal);
        }
        for (t, dx, dy, up) in [
            (0.08f32, 0.24f32, 0.02f32, 0.12f32),
            (0.34, 0.24, 0.1, 0.16),
            (0.62, 0.2, 0.14, 0.16),
            (0.84, -0.12, 0.12, 0.16),
        ] {
            let a = beam(t);
            let b = [a[0] + dx * 0.7, a[1] + q * dy * 0.6, a[2] + up * 0.4];
            pr(&mut p, a, b, 0.028, 0.022, 0xe8c868ff, Mat::Metal);
            let c = [a[0] + dx, a[1] + q * dy, a[2] + up];
            pr(&mut p, b, c, 0.022, 0.008, 0xf8ecc0ff, Mat::Metal);
        }
        for t in [0.5f32, 0.95] {
            let a = beam(t);
            let c = [a[0], a[1], a[2] - 0.1];
            pr(&mut p, c, c, 0.025, 0.025, 0xc8e8ffff, Mat::Glow);
        }
    }
    // a cloth of blue, its hem of stars; the packs, in grey silk
    for i in 0..8 {
        let x = -0.42 + i as f32 * 0.085;
        for j in -6..=6i32 {
            let a = j as f32 * 0.22;
            let c = if j.abs() == 6 {
                0xe8ecf8ff
            } else if (i as i32 * 3 + j) % 5 == 0 {
                0xd8e4ffff
            } else {
                0x34549cff
            };
            let q = [x, a.sin() * 0.27, z + 0.01 + a.cos() * 0.27];
            pr(&mut p, q, q, 0.055, 0.055, c, Mat::Cloth);
        }
    }
    for y in [-0.4f32, 0.4] {
        pr(
            &mut p,
            [-0.34, y, z - 0.02],
            [0.06, y, z - 0.02],
            0.16,
            0.16,
            0xa8b8c8ff,
            Mat::Cloth,
        );
        for x in [-0.28f32, -0.02] {
            let v = arc(12, |t| {
                let a = t * TAU;
                [x, y + a.cos() * 0.165, z - 0.02 + a.sin() * 0.165]
            });
            chain(&mut p, &v, 0.016, 0xf0f4ffff, Mat::Metal);
        }
        for j in 0..4 {
            let x = -0.4 + j as f32 * 0.17;
            pr(
                &mut p,
                [x, y * 1.02, z - 0.2],
                [x, y * 1.02, z - 0.24],
                0.025,
                0.03,
                0xe8c868ff,
                Mat::Metal,
            );
        }
    }
    // the lantern, on a silver crook
    let v = arc(9, |t| {
        [
            -0.36 + 0.14 * (t * 3.0).sin(),
            0.0,
            z + 0.24 + 0.62 * t - 0.12 * (t * t),
        ]
    });
    chain(&mut p, &v, 0.022, 0xe0e8f4ff, Mat::Metal);
    let l = [-0.2, 0.0, z + 0.56];
    pr(&mut p, v[9], l, 0.012, 0.012, 0xe0e8f4ff, Mat::Metal);
    pr(
        &mut p,
        l,
        [l[0], 0.0, l[2] - 0.12],
        0.09,
        0.06,
        0xd8f0ffff,
        Mat::Glow,
    );
    for j in 0..4 {
        let a = j as f32 * TAU / 4.0 + 0.4;
        pr(
            &mut p,
            [l[0] + a.cos() * 0.1, a.sin() * 0.1, l[2] + 0.05],
            [l[0] + a.cos() * 0.08, a.sin() * 0.08, l[2] - 0.18],
            0.012,
            0.012,
            0xb8c4d8ff,
            Mat::Metal,
        );
    }
    (p, vec![])
}

/// A reindeer in a collar of bells, and casks behind it on a sledge.
fn sledge(k: usize) -> (P, Vec<BoxP>) {
    let s = k as f32 / 4.0;
    let mut p = vec![];
    horse(&mut p, 0.0, s);
    p.retain(|q| !(q.color == HORSE_DK && (q.a[0] > 0.25 && q.a[2] > 1.1 || q.a[0] < -0.6)));
    made_over(
        &mut p,
        0.84,
        0.0,
        &[
            (HORSE, 0x94806cff),
            (HORSE_DK, 0x5c4c40ff),
            (0x8a2c20ff, 0xb83c30ff),
        ],
    );
    let z = 0.773 + 0.017 * (s * TAU * 2.0).sin();
    let nod = 0.025 * (s * TAU).cos();
    for j in 0..9 {
        let a = -1.2 + j as f32 * 0.3;
        pr(
            &mut p,
            [0.38, a.sin() * 0.14, z + 0.12],
            [0.4, a.sin() * 0.2, z - 0.18],
            0.08,
            0.02,
            0xe8e4dcff,
            Mat::Matte,
        );
        ball_at(
            &mut p,
            [0.3, a.sin() * 0.24, z + 0.02 + a.cos() * 0.22],
            0.03,
            0xe0b040ff,
        );
    }
    let poll = [0.61, 0.0, z + 0.47 + nod];
    for q in [-1.0f32, 1.0] {
        let beam = |t: f32| {
            [
                poll[0] - 0.3 * (t * 2.2).sin() + 0.26 * t,
                q * (0.05 + 0.26 * (t * 1.7).sin()),
                poll[2] + 0.04 + 0.62 * t,
            ]
        };
        chain(&mut p, &arc(9, beam), 0.03, 0xc8b090ff, Mat::Bone);
        for (t, dx, up) in [
            (0.1f32, 0.24f32, 0.08f32),
            (0.5, -0.16, 0.1),
            (0.8, 0.18, 0.12),
        ] {
            let a = beam(t);
            pr(
                &mut p,
                a,
                [a[0] + dx, a[1] + q * 0.06, a[2] + up],
                0.024,
                0.01,
                0xd8c8a8ff,
                Mat::Bone,
            );
        }
    }
    // the traces, the runners, the bed, and what is on it
    for y in [-0.3f32, 0.3] {
        pr(
            &mut p,
            [0.3, y * 0.8, z - 0.06],
            [-0.86, y, 0.24],
            0.016,
            0.016,
            WOOD_DK,
            Mat::Matte,
        );
        let v = arc(10, |t| {
            let u = (t * 3.4 - 2.6).max(0.0);
            [-2.1 + 1.24 * t, y * 1.1, 0.05 + 0.34 * u * u]
        });
        chain(&mut p, &v, 0.035, WOOD, Mat::Wood);
        for x in [-1.9f32, -1.5, -1.1] {
            pr(
                &mut p,
                [x, y * 1.1, 0.05],
                [x, y, 0.24],
                0.03,
                0.03,
                WOOD_DK,
                Mat::Wood,
            );
        }
    }
    let mut b = vec![];
    slab(&mut b, [-1.5, 0.0, 0.26], [0.58, 0.34, 0.03], WOOD);
    for (j, (x, y, up)) in [
        (-1.86f32, -0.16f32, 0.29f32),
        (-1.86, 0.17, 0.29),
        (-1.48, -0.16, 0.29),
        (-1.48, 0.17, 0.29),
        (-1.12, 0.0, 0.29),
        (-1.68, 0.0, 0.62),
    ]
    .into_iter()
    .enumerate()
    {
        for q in 0..4 {
            let r = 0.13 + 0.025 * ((q as f32 + 0.5) / 4.0 * std::f32::consts::PI).sin();
            let zz = up + q as f32 * 0.09;
            let c = [0x8a6038ff, 0x7a5230ff][(q + j) % 2];
            pr(&mut p, [x, y, zz], [x, y, zz + 0.09], r, r, c, Mat::Wood);
        }
        for zz in [up + 0.02, up + 0.26] {
            let v = arc(14, |t| {
                [x + (t * TAU).cos() * 0.15, y + (t * TAU).sin() * 0.15, zz]
            });
            chain(&mut p, &v, 0.016, IRON, Mat::Metal);
        }
        ball_at(
            &mut p,
            [x, y, up + 0.4],
            0.1,
            [0xa87c4cff, 0xb88c58ff][j % 2],
        );
    }
    for x in [-1.76f32, -1.3] {
        let v = arc(8, |t| {
            let a = t * std::f32::consts::PI;
            [x, a.cos() * 0.36, 0.28 + a.sin() * 0.62]
        });
        chain(&mut p, &v, 0.016, 0xc8b084ff, Mat::Matte);
    }
    (p, b)
}
/// A mammoth, and what a clan sends down to market on one: rolls of fur, and
/// red pots in straw; a skull before it, to be let by.
fn mammoth(k: usize) -> (P, Vec<BoxP>) {
    let mut p = vec![];
    super::march::beast(&mut p, "mammoth", k);
    // (the beasts of the wilds are drawn a half as large again)
    made_over(&mut p, 1.3, 0.0, &[]);
    let mut b = vec![];
    // a hide over it, laced, with a red edge
    for i in 0..=12 {
        let x = -0.86 + i as f32 * 0.085;
        for j in -6..=6i32 {
            let a = j as f32 * 0.21;
            let c = match (i, j.abs()) {
                (0 | 12, _) | (_, 6) => 0x9c2c20ff,
                _ if (i * 2 + j) % 5 == 0 => 0xd09038ff,
                _ => [0xb89468ff, 0xa88458ff][((i + j) & 1) as usize],
            };
            let q = [x, a.sin() * 0.76, 1.62 + a.cos() * 0.78];
            pr(&mut p, q, q, 0.08, 0.08, c, Mat::Cloth);
        }
    }
    // furs, rolled, two to a side, and one along the top
    let fur = [0x6c5038ff, 0x8c8478ff, 0xa85c30ff, 0xe4dcccff, 0x3c3430ff];
    for (n, (y, z)) in [
        (-0.86f32, 1.86f32),
        (0.86, 1.86),
        (-0.9, 1.44),
        (0.9, 1.44),
        (0.0, 2.62),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..7 {
            let x = -0.82 + j as f32 * 0.13;
            pr(
                &mut p,
                [x, y, z],
                [x + 0.1, y, z],
                0.2,
                0.2,
                fur[n],
                Mat::Hair,
            );
        }
        for x in [-0.66f32, -0.24] {
            pr(
                &mut p,
                [x, y, z],
                [x + 0.03, y, z],
                0.215,
                0.215,
                0x7a5a34ff,
                Mat::Matte,
            );
        }
    }
    // the pots, in a frame, with straw
    slab(&mut b, [-0.42, 0.0, 2.44], [0.5, 0.56, 0.04], WOOD);
    for (n, (x, y)) in [
        (-0.78f32, -0.36f32),
        (-0.78, 0.36),
        (-0.36, -0.38),
        (-0.36, 0.38),
        (0.0, -0.32),
        (0.0, 0.32),
    ]
    .into_iter()
    .enumerate()
    {
        let c = [0xb4683cff, 0xc87c4cff, 0x9c5630ff][n % 3];
        pr(&mut p, [x, y, 2.6], [x, y, 2.7], 0.15, 0.16, c, Mat::Matte);
        pr(
            &mut p,
            [x, y, 2.82],
            [x, y, 2.92],
            0.07,
            0.09,
            c,
            Mat::Matte,
        );
        ball_at(&mut p, [x, y, 2.97], 0.055, 0x2c1410ff);
        for d in [-1.0f32, 1.0] {
            pr(
                &mut p,
                [x, y + d * 0.09, 2.86],
                [x, y + d * 0.19, 2.76],
                0.024,
                0.024,
                c,
                Mat::Matte,
            );
        }
        for q in 0..4 {
            let a = q as f32 * 1.6 + n as f32;
            pr(
                &mut p,
                [x + a.cos() * 0.1, y + a.sin() * 0.1, 2.5],
                [x + a.cos() * 0.24, y + a.sin() * 0.24, 2.58],
                0.03,
                0.01,
                0xd8b868ff,
                Mat::Matte,
            );
        }
    }
    // girths, and a pole with a rag
    for x in [-0.7f32, -0.1] {
        let v = arc(16, |t| {
            let a = t * TAU;
            [x, a.sin() * 0.8, 1.66 + a.cos() * 0.84]
        });
        chain(&mut p, &v, 0.028, 0x7a5a34ff, Mat::Matte);
    }
    pr(
        &mut p,
        [-0.95, 0.0, 2.3],
        [-1.1, 0.0, 3.5],
        0.035,
        0.03,
        WOOD,
        Mat::Wood,
    );
    let wave = (k as f32 / 4.0 * TAU).sin() * 0.05;
    for j in 0..5 {
        let z = 3.4 - j as f32 * 0.11;
        let l = 0.5 - 0.06 * j as f32;
        pr(
            &mut p,
            [-1.12, 0.0, z],
            [-1.12 - l, wave * (j as f32 - 1.0), z - 0.03],
            0.06,
            0.05,
            [0xb03c2cff, 0xd09038ff][(j == 2) as usize],
            Mat::Cloth,
        );
    }
    (p, b)
}
fn ball_at(p: &mut P, c: V3, r: f32, color: u32) {
    pr(p, c, c, r, r, color, Mat::Metal);
}

pub fn sheet() -> super::china::Sheet {
    super::china::Sheet::new(
        N_ROAD,
        // (in rows: a sheet much wider than this some phones do not take)
        super::COLS.min(N_ROAD),
        (GREAT_FW, GREAT_FH),
        ROAD_ANCHOR,
        |k| match k {
            WAGON_WRECK => wreck(),
            OXCART..=8 => oxcart(k - OXCART),
            TUSKER..=12 => tusker(k - TUSKER),
            PONY..=16 => pony(k - PONY),
            PACKOX..=20 => packox(k - PACKOX),
            STAG..=24 => stag(k - STAG),
            SLEDGE..=28 => sledge(k - SLEDGE),
            MAMMOTH.. => mammoth(k - MAMMOTH),
            _ => wagon(k),
        },
    )
}
