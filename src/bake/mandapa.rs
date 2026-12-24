//! The carved stone of a temple dance hall (`WALL_MANDAPA`), after the
//! Hoysala temples of Belur and Halebidu: round the foot of the wall bands of
//! elephants, creepers, lions and geese; over them, between lathe-turned
//! pillars, dancers and musicians in their niches, or a pierced window; a deep
//! eave hung with garlands, and a dancer leaning out upon a bracket under it.
//! And what stands about it: a stone elephant, a dancer on her pedestal, and
//! a turned pillar. In tiles, facing +x.
use super::china::{arc, ball, bx, chain, pr, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

/// how high the wall is (`wall_h`), and half a tile, as the props have them
const TALL: f32 = 2.3;
const HALF: f32 = 0.7072;
/// where the face of a wall stands (drawn at the edge of its tile)
const FACE: f32 = 0.0;
/// the stone from its deepest cut to its worn edges
const STONE: [u32; 6] = [
    0x2c2018ff, 0x54402eff, 0x7c6248ff, 0xa08462ff, 0xc4a880ff, 0xe4cca0ff,
];
const GILT: u32 = 0xd8a840ff;

/// A figure of the dance turned to stone, `size` of life, her feet at `at`.
fn figure(p: &mut P, k: usize, size: f32, at: V3) {
    let mut q = revue::posed(k);
    let low = q.iter().map(|q| (q.a[2] - q.ra).min(q.b[2] - q.rb));
    let low = low.fold(f32::INFINITY, f32::min);
    for q in &mut q {
        for v in [&mut q.a, &mut q.b] {
            *v = [
                at[0] + v[0] * size,
                at[1] + v[1] * size,
                at[2] + (v[2] - low) * size,
            ];
        }
        q.ra *= size;
        q.rb *= size;
        // (as light or dark as what she wore)
        let c = q.color;
        let l = ((c >> 24) * 3 + (c >> 16 & 255) * 5 + (c >> 8 & 255) * 2) / 10;
        q.color = STONE[3 + (l as usize * 3 / 256).min(2)];
        q.mat = Mat::Stone;
    }
    p.append(&mut q);
}

/// How deep the carving is at (u, v) of a bay of the wall, both 0 to 1, from
/// 0, the deepest, to 5; `k` which bay it is.
fn relief(k: usize, u: f32, v: f32) -> usize {
    let x = u * 32.0;
    let y = v * 54.0;
    let near = |a: f32, b: f32, rx: f32, ry: f32| ((x - a) / rx).hypot((y - b) / ry) < 1.0;
    // mouldings of the foot
    if y < 2.0 {
        return 3;
    }
    if y < 3.0 {
        return 5;
    }
    // elephants, nose to tail
    if y < 10.0 {
        let a = (x % 10.7) - 5.3;
        let q = y - 3.0;
        let e = |cx: f32, cy: f32, rx: f32, ry: f32| ((a - cx) / rx).hypot((q - cy) / ry) < 1.0;
        let leg = q < 2.6 && [-2.4f32, -0.8, 1.4].iter().any(|l| (a - l).abs() < 0.62);
        let trunk = q < 4.4 && (a - 4.3 - (q * 0.9).sin() * 0.3).abs() < 0.6;
        return if e(3.0, 4.2, 1.7, 1.8) {
            if e(2.2, 4.0, 0.8, 1.2) {
                3
            } else {
                5
            }
        } else if e(-0.6, 3.9, 3.0, 2.2) {
            if q > 4.8 {
                5
            } else {
                4
            }
        } else if leg || trunk {
            4
        } else {
            1
        };
    }
    if y < 11.0 {
        return 5;
    }
    // a creeper, curling
    if y < 15.0 {
        let q = y - 13.0;
        let w = (x * PI / 5.33).sin() * 1.2;
        let c = (x % 5.33) - 2.66;
        return if (q - w).abs() < 0.7 {
            5
        } else if c.hypot(q) < 1.0 {
            4
        } else {
            1
        };
    }
    if y < 16.0 {
        return 4;
    }
    // lions, and geese between
    if y < 20.5 {
        let a = x % 8.0;
        let q = y - 16.0;
        let hit = (a - 2.6).abs() < 1.9 && (1.3..3.1).contains(&q)
            || (a - 4.8).hypot(q - 3.1) < 1.2
            || q < 1.4 && ((a - 1.2).abs() < 0.5 || (a - 4.0).abs() < 0.5)
            || (a - 0.4).abs() < 0.5 && q > 2.2;
        return if hit { 4 } else { 1 };
    }
    if y < 21.5 {
        return 5;
    }
    // the bay
    if y < 44.0 {
        // half a turned pillar at either side, ring upon ring
        let e = x.min(32.0 - x);
        let ring = [22.0f32, 25.0, 28.0, 33.5, 35.0, 38.0, 41.0, 43.0]
            .iter()
            .any(|r| (y - r).abs() < 0.9);
        let bell = (y - 31.0).abs() < 2.6;
        let w = if ring {
            4.2
        } else if bell {
            3.8
        } else {
            2.6
        };
        if e < w {
            return if e > w - 1.0 {
                2
            } else if ring {
                5
            } else if x < 16.0 {
                4
            } else {
                3
            };
        }
        if k == 3 {
            // a pierced window: stars and lozenges
            let (a, b) = ((x + y).rem_euclid(5.6) - 2.8, (x - y).rem_euclid(5.6) - 2.8);
            if x < 6.0 || x > 26.0 || y < 24.0 || y > 42.0 {
                return 4;
            }
            return if a.abs() < 0.75 || b.abs() < 0.75 {
                4
            } else {
                6
            };
        }
        // the niche under its scalloped arch, a creeper of leaves over it
        let r = ((x - 16.0) / 9.0).hypot((y - 34.0).max(0.0) / 8.6);
        let a = (y - 34.0).atan2(x - 16.0);
        let edge = 1.0 - 0.07 * (a * 4.0).sin().abs();
        return if r < edge {
            if r > edge - 0.09 {
                1
            } else {
                0
            }
        } else if r < edge + 0.16 {
            5
        } else if ((x * 1.1).sin() * (y * 1.3).cos()) > 0.25 {
            4
        } else {
            2
        };
    }
    // garlands of beads
    if y < 48.0 {
        let c = (x % 8.0) - 4.0;
        let dip = 47.2 - 2.6 * (1.0 - (c / 4.0).powi(2));
        return if (y - dip).abs() < 0.8 || near((x / 8.0).floor() * 8.0 + 4.0, 44.9, 0.9, 0.9) {
            5
        } else {
            1
        };
    }
    3 + (y > 51.0) as usize
}

/// A run of the wall's face, one tile of it.
fn bay(k: usize, p: &mut P, b: &mut B) {
    let (nx, ny) = (32, 54);
    let (w, h) = (HALF * 2.0 / nx as f32, TALL / ny as f32);
    for j in 0..ny {
        let v = (j as f32 + 0.5) / ny as f32;
        // (as long a stone as there is of one depth)
        let mut i = 0;
        while i < nx {
            let at = |i: usize| relief(k, (i as f32 + 0.5) / nx as f32, v);
            let l = at(i);
            let from = i;
            while i < nx && at(i) == l {
                i += 1;
            }
            let (c, mat) = match l {
                6 => (0xffb048ff, Mat::Glow),
                l => (STONE[l], Mat::Stone),
            };
            let out = 0.012 * l.min(5) as f32;
            let y = -HALF + (from + i) as f32 * 0.5 * w;
            let z = (j as f32 + 0.5) * h;
            let half = [0.01 + out, (i - from) as f32 * 0.5 * w, h * 0.5];
            bx(b, [FACE + out, y, z], half, 0.0, c, mat);
        }
    }
    // the eave, deep and curved, beads along its lip
    for (x, z, hx, hz, c) in [
        (0.12f32, 2.12f32, 0.13f32, 0.03f32, STONE[4]),
        (0.09, 2.18, 0.1, 0.03, STONE[3]),
        (0.05, 2.25, 0.06, 0.05, STONE[4]),
    ] {
        bx(b, [FACE + x, 0.0, z], [hx, HALF, hz], 0.0, c, Mat::Stone);
    }
    for j in 0..12 {
        let y = -HALF + (j as f32 + 0.5) * HALF / 6.0;
        ball(p, [FACE + 0.25, y, 2.09], 0.034, STONE[5], Mat::Stone);
    }
    if k == 3 {
        return;
    }
    // whoever is in the niche: a dancer, or one who plays for them
    let who = [0, 8 + 5, 4, 0, 8 + 7, 7][k];
    figure(p, who, 0.62, [FACE + 0.1, 0.0, 0.94]);
    if k == 1 {
        // (a drum, across her)
        let (x, z) = (FACE + 0.22, 1.42);
        pr(
            p,
            [x, -0.2, z],
            [x, 0.2, z - 0.05],
            0.09,
            0.075,
            STONE[4],
            Mat::Stone,
        );
        for y in [-0.2f32, 0.2] {
            pr(
                p,
                [x, y, z],
                [x, y + 0.02, z],
                0.1,
                0.1,
                STONE[5],
                Mat::Stone,
            );
        }
    }
    if k == 4 {
        // (and a long lute)
        let x = FACE + 0.22;
        pr(
            p,
            [x, -0.3, 1.86],
            [x, 0.16, 1.32],
            0.022,
            0.026,
            STONE[5],
            Mat::Stone,
        );
        ball(p, [x, 0.18, 1.3], 0.1, STONE[4], Mat::Stone);
        ball(p, [x, -0.3, 1.86], 0.065, STONE[4], Mat::Stone);
    }
    bx(
        b,
        [FACE + 0.12, 0.0, 0.92],
        [0.14, 0.3, 0.03],
        0.0,
        STONE[5],
        Mat::Stone,
    );
}

/// Over the doorway: the lintel, with two sea-beasts and a dancer between.
fn lintel(p: &mut P, b: &mut B) {
    // (the sill, which also keeps the rest at its height)
    bx(
        b,
        [FACE, 0.0, 0.02],
        [0.06, HALF, 0.02],
        0.0,
        STONE[3],
        Mat::Stone,
    );
    let low = 1.52;
    bx(
        b,
        [FACE + 0.02, 0.0, low + 0.3],
        [0.05, HALF, 0.3],
        0.0,
        STONE[2],
        Mat::Stone,
    );
    for (z, c) in [(low + 0.03, STONE[5]), (low + 0.12, STONE[3])] {
        bx(
            b,
            [FACE + 0.08, 0.0, z],
            [0.06, HALF, 0.03],
            0.0,
            c,
            Mat::Stone,
        );
    }
    let bow = arc(20, |t| {
        let a = t * PI;
        [FACE + 0.12, -a.cos() * 0.52, low + 0.14 + a.sin() * 0.4]
    });
    chain(p, &bow, 0.045, 0.045, STONE[5], Mat::Stone);
    for (j, v) in bow.iter().enumerate().step_by(2) {
        let up = [
            v[0],
            v[1] * 1.13,
            v[2] + 0.05 + 0.04 * (j as f32 / 19.0 * PI).sin(),
        ];
        ball(p, up, 0.04, [STONE[4], GILT][j / 2 % 2], Mat::Stone);
    }
    for s in [-1.0f32, 1.0] {
        ball(
            p,
            [FACE + 0.14, s * 0.56, low + 0.18],
            0.1,
            STONE[4],
            Mat::Stone,
        );
        pr(
            p,
            [FACE + 0.16, s * 0.6, low + 0.2],
            [FACE + 0.18, s * 0.68, low + 0.34],
            0.05,
            0.025,
            STONE[5],
            Mat::Stone,
        );
        ball(
            p,
            [FACE + 0.22, s * 0.53, low + 0.22],
            0.025,
            STONE[0],
            Mat::Stone,
        );
    }
    figure(p, 3, 0.26, [FACE + 0.14, 0.0, low + 0.14]);
    for (x, z, hx, c) in [
        (0.12f32, 2.12f32, 0.13f32, STONE[4]),
        (0.07, 2.21, 0.08, STONE[3]),
    ] {
        bx(b, [FACE + x, 0.0, z], [hx, HALF, 0.05], 0.0, c, Mat::Stone);
    }
}

/// An elephant of stone, harnessed with garlands and bells, on a plinth.
fn elephant(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.1],
        [0.62, 0.42, 0.1],
        0.0,
        STONE[3],
        Mat::Stone,
    );
    bx(
        b,
        [0.0, 0.0, 0.22],
        [0.57, 0.37, 0.025],
        0.0,
        STONE[5],
        Mat::Stone,
    );
    let (c, d, l) = (STONE[3], STONE[2], STONE[5]);
    for (x, y) in [
        (-0.3f32, -0.17f32),
        (-0.3, 0.17),
        (0.22, -0.17),
        (0.22, 0.17),
    ] {
        pr(
            p,
            [x, y, 0.7],
            [x, y, 0.28],
            0.13,
            0.115,
            if y < 0.0 { d } else { c },
            Mat::Stone,
        );
        pr(
            p,
            [x, y - 0.02, 0.34],
            [x, y + 0.02, 0.34],
            0.13,
            0.13,
            l,
            Mat::Stone,
        );
    }
    pr(
        p,
        [-0.28, 0.0, 0.88],
        [0.16, 0.0, 0.92],
        0.31,
        0.3,
        c,
        Mat::Stone,
    );
    ball(p, [0.44, 0.0, 1.1], 0.23, c, Mat::Stone);
    for y in [-0.09f32, 0.09] {
        ball(p, [0.46, y, 1.25], 0.12, STONE[4], Mat::Stone);
        ball(p, [0.62, y * 1.5, 1.12], 0.024, STONE[0], Mat::Stone);
        let s = y.signum();
        pr(
            p,
            [0.34, s * 0.22, 1.16],
            [0.28, s * 0.34, 0.94],
            0.12,
            0.09,
            STONE[4],
            Mat::Stone,
        );
        pr(
            p,
            [0.6, s * 0.1, 0.96],
            [0.78, s * 0.13, 0.9],
            0.035,
            0.018,
            l,
            Mat::Stone,
        );
    }
    let trunk = [
        [0.62, 0.0, 1.04],
        [0.74, 0.0, 0.84],
        [0.74, 0.0, 0.58],
        [0.64, 0.0, 0.42],
        [0.74, 0.0, 0.34],
    ];
    chain(p, &trunk, 0.1, 0.05, c, Mat::Stone);
    pr(
        p,
        [-0.56, 0.0, 0.94],
        [-0.62, 0.0, 0.5],
        0.03,
        0.02,
        d,
        Mat::Stone,
    );
    // a carved cloth, and chains of bells
    for j in 0..9 {
        let a = (j as f32 / 8.0 - 0.5) * PI * 1.15;
        for (x, c) in [(-0.3f32, l), (0.12, l), (-0.09, STONE[4])] {
            ball(
                p,
                [x, a.sin() * 0.31, 0.9 + a.cos() * 0.31],
                0.036,
                c,
                Mat::Stone,
            );
        }
        let f = (j as f32 / 8.0 - 0.5) * 2.0;
        ball(
            p,
            [0.62 - f * f * 0.1, f * 0.2, 1.3 - f * f * 0.12],
            0.025,
            GILT,
            Mat::Metal,
        );
    }
    pr(
        p,
        [-0.09, 0.0, 1.22],
        [-0.09, 0.0, 1.3],
        0.16,
        0.05,
        l,
        Mat::Stone,
    );
}

/// The pedestal of a statue: steps, a waist, and a row of flowers.
fn plinth(p: &mut P, b: &mut B) {
    for (z, r, c) in [
        (0.06f32, 0.42f32, STONE[3]),
        (0.16, 0.35, STONE[2]),
        (0.26, 0.33, STONE[4]),
        (0.4, 0.27, STONE[3]),
        (0.54, 0.34, STONE[5]),
    ] {
        bx(b, [0.0, 0.0, z], [r, r, 0.06], 0.0, c, Mat::Stone);
    }
    for j in 0..5 {
        ball(
            p,
            [0.29, -0.2 + j as f32 * 0.1, 0.4],
            0.045,
            STONE[5],
            Mat::Stone,
        );
        ball(
            p,
            [-0.2 + j as f32 * 0.1, 0.29, 0.4],
            0.045,
            STONE[4],
            Mat::Stone,
        );
    }
}

/// A dancer, near the size of life, under a stone creeper on a pedestal.
fn apsara(p: &mut P, b: &mut B, k: usize) {
    plinth(p, b);
    // the tree that they always stand under, and its leaves
    let bow = arc(18, |t| {
        let a = -0.25 * PI + t * 1.5 * PI;
        [-0.16, -a.cos() * 0.46, 1.36 + a.sin() * 0.62]
    });
    chain(p, &bow, 0.04, 0.04, STONE[2], Mat::Stone);
    for (j, v) in bow.iter().enumerate() {
        ball(
            p,
            [v[0] + 0.03, v[1] * 1.1, v[2] + 0.02],
            0.055,
            [STONE[3], STONE[4]][j % 2],
            Mat::Stone,
        );
    }
    figure(p, k, 0.86, [0.04, 0.0, 0.6]);
}

/// A pillar turned upon a lathe, as bright as glass.
fn pillar(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.1],
        [0.3, 0.3, 0.1],
        0.0,
        STONE[2],
        Mat::Stone,
    );
    bx(
        b,
        [0.0, 0.0, 0.24],
        [0.25, 0.25, 0.04],
        0.0,
        STONE[4],
        Mat::Stone,
    );
    let cut = [
        (0.3f32, 0.2f32, 3),
        (0.4, 0.13, 2),
        (0.5, 0.2, 4),
        (0.58, 0.12, 2),
        (0.68, 0.17, 3),
        (0.82, 0.22, 4),
        (0.96, 0.23, 3),
        (1.08, 0.16, 2),
        (1.16, 0.24, 5),
        (1.24, 0.13, 2),
        (1.34, 0.19, 4),
        (1.44, 0.12, 2),
        (1.54, 0.2, 3),
        (1.64, 0.27, 4),
        (1.72, 0.3, 5),
    ];
    for w in cut.windows(2) {
        pr(
            p,
            [0.0, 0.0, w[0].0],
            [0.0, 0.0, w[1].0],
            w[0].1,
            w[1].1,
            STONE[w[0].2],
            Mat::Stone,
        );
    }
    for j in 0..14 {
        let a = j as f32 / 14.0 * TAU;
        ball(
            p,
            [a.cos() * 0.24, a.sin() * 0.24, 0.9],
            0.03,
            STONE[5],
            Mat::Stone,
        );
    }
    bx(
        b,
        [0.0, 0.0, 1.86],
        [0.34, 0.34, 0.05],
        0.0,
        STONE[4],
        Mat::Stone,
    );
    figure(p, 2, 0.3, [0.3, 0.0, 1.34]);
}

/// What becomes of the stone at the corner of the Hall of Mirrors.
fn told(k: usize, p: &mut P, b: &mut B) {
    let st = Mat::Stone;
    match k {
        // nobody: the hole for a pin, and a wet foot, always the left
        0 => {
            plinth(p, b);
            ball(p, [0.0, 0.0, 0.6], 0.05, STONE[0], st);
            for (x, y) in [(0.1f32, 0.14f32), (0.46, 0.2), (0.62, -0.12)] {
                let z = if x < 0.4 { 0.61 } else { 0.02 };
                pr(
                    p,
                    [x, y, z],
                    [x + 0.12, y, z],
                    0.035,
                    0.05,
                    0x3c4c54ff,
                    Mat::Metal,
                );
            }
        }
        // the girl who looked round, a lamp held out on her palm
        1 => {
            plinth(p, b);
            figure(p, 8 + 1, 0.92, [0.0, 0.0, 0.6]);
            let (x, y, z) = (0.1, -0.57, 1.47);
            pr(
                p,
                [x, y, z + 0.02],
                [x, y, z + 0.08],
                0.05,
                0.1,
                STONE[5],
                st,
            );
            ball(p, [x + 0.05, y, z + 0.2], 0.065, 0xffb040ff, Mat::Glow);
            ball(p, [x + 0.05, y, z + 0.31], 0.04, 0xffe890ff, Mat::Glow);
        }
        // sixty-one, and sitting down
        2 => {
            plinth(p, b);
            bx(
                b,
                [0.0, 0.0, 0.66],
                [0.32, 0.36, 0.07],
                0.0,
                0xa83848ff,
                Mat::Cloth,
            );
            for y in [-0.36f32, 0.36] {
                ball(p, [0.3, y, 0.66], 0.05, GILT, Mat::Metal);
            }
            // her skirts, one knee up, the other tucked under
            pr(
                p,
                [-0.06, 0.0, 0.8],
                [-0.06, 0.0, 1.04],
                0.27,
                0.17,
                STONE[3],
                st,
            );
            pr(
                p,
                [0.0, -0.12, 0.86],
                [0.26, -0.2, 0.84],
                0.13,
                0.12,
                STONE[4],
                st,
            );
            pr(
                p,
                [0.0, 0.12, 0.9],
                [0.22, 0.16, 1.06],
                0.12,
                0.1,
                STONE[4],
                st,
            );
            pr(
                p,
                [0.22, 0.16, 1.06],
                [0.24, 0.15, 0.78],
                0.1,
                0.1,
                STONE[4],
                st,
            );
            pr(
                p,
                [0.24, 0.15, 0.77],
                [0.34, 0.15, 0.76],
                0.05,
                0.04,
                STONE[5],
                st,
            );
            // body, thrown back; a scarf over it
            pr(
                p,
                [-0.06, 0.0, 1.02],
                [-0.12, 0.0, 1.32],
                0.15,
                0.17,
                STONE[4],
                st,
            );
            pr(
                p,
                [0.04, -0.12, 1.36],
                [0.06, 0.12, 1.1],
                0.06,
                0.06,
                STONE[2],
                st,
            );
            // one hand upon the knee, one to her side
            pr(
                p,
                [-0.1, 0.18, 1.32],
                [0.06, 0.26, 1.16],
                0.055,
                0.045,
                STONE[4],
                st,
            );
            pr(
                p,
                [0.06, 0.26, 1.16],
                [0.24, 0.18, 1.15],
                0.045,
                0.04,
                STONE[5],
                st,
            );
            pr(
                p,
                [-0.1, -0.18, 1.32],
                [0.0, -0.32, 1.14],
                0.055,
                0.045,
                STONE[4],
                st,
            );
            pr(
                p,
                [0.0, -0.32, 1.14],
                [0.08, -0.12, 1.1],
                0.045,
                0.04,
                STONE[5],
                st,
            );
            // her head back, laughing
            pr(
                p,
                [-0.12, 0.0, 1.38],
                [-0.13, 0.0, 1.46],
                0.055,
                0.055,
                STONE[4],
                st,
            );
            ball(p, [-0.12, 0.0, 1.56], 0.13, STONE[5], st);
            ball(p, [-0.2, 0.0, 1.6], 0.13, STONE[3], st);
            ball(p, [-0.33, 0.0, 1.55], 0.08, STONE[3], st);
            ball(p, [0.0, 0.0, 1.54], 0.028, STONE[0], st);
            for y in [-0.05f32, 0.05] {
                ball(p, [-0.01, y, 1.6], 0.016, STONE[0], st);
                ball(p, [-0.11, y * 2.7, 1.49], 0.03, GILT, Mat::Metal);
            }
            pr(
                p,
                [0.27, -0.3, 0.74],
                [0.27, -0.3, 0.79],
                0.05,
                0.08,
                GILT,
                Mat::Metal,
            );
            ball(p, [0.29, -0.3, 0.86], 0.042, 0xffb040ff, Mat::Glow);
        }
        // a glass as tall as a girl
        3 => {
            plinth(p, b);
            bx(
                b,
                [0.0, 0.0, 1.32],
                [0.05, 0.32, 0.68],
                0.0,
                0x8c5c20ff,
                Mat::Metal,
            );
            bx(
                b,
                [0.05, 0.0, 1.3],
                [0.02, 0.25, 0.6],
                0.0,
                0x8cb4c8ff,
                Mat::Metal,
            );
            for t in [-0.32f32, -0.1, 0.18] {
                let up = |y: f32| 1.3 + t + y * 1.1;
                pr(
                    p,
                    [0.07, -0.2, up(-0.2)],
                    [0.07, 0.2, up(0.2)],
                    0.02,
                    0.02,
                    0xe4f4f8ff,
                    Mat::Metal,
                );
            }
            for j in 0..9 {
                let z = 0.68 + j as f32 * 0.16;
                for y in [-0.31f32, 0.31] {
                    ball(p, [0.05, y, z], 0.045, GILT, Mat::Metal);
                }
            }
            let top = arc(9, |t| {
                let a = t * PI;
                [0.05, -a.cos() * 0.31, 1.98 + a.sin() * 0.2]
            });
            chain(p, &top, 0.045, 0.045, GILT, Mat::Metal);
            ball(p, [0.06, 0.0, 2.05], 0.08, 0xc83848ff, Mat::Metal);
        }
        // a stone with somebody as far as the waist out of it
        4 => {
            bx(b, [0.0, 0.0, 0.34], [0.36, 0.34, 0.34], 0.0, STONE[3], st);
            bx(b, [-0.12, 0.02, 0.86], [0.2, 0.3, 0.24], 0.0, STONE[2], st);
            for j in 0..26 {
                let h = |n: u32| {
                    let v = (j as u32 * 7919 + n * 104729).wrapping_mul(2654435761);
                    let v = (v ^ v >> 15).wrapping_mul(2246822519);
                    (v >> 16 & 255) as f32 / 255.0
                };
                let c = STONE[2 + j % 3];
                ball(p, [0.34, h(1) * 0.6 - 0.3, h(2) * 0.66], 0.045, c, st);
                ball(p, [h(3) * 0.6 - 0.3, 0.32, h(4) * 0.66], 0.045, c, st);
                // (and chips about it)
                ball(
                    p,
                    [0.4 + h(5) * 0.22, h(6) - 0.5, 0.02],
                    0.035,
                    STONE[4],
                    st,
                );
            }
            let mut q: P = vec![];
            figure(&mut q, 8 + 1, 0.86, [0.04, 0.0, 0.12]);
            q.retain(|q| q.a[2].min(q.b[2]) > 0.62);
            p.append(&mut q);
            // the mallet and the chisel, left upon it
            pr(
                p,
                [0.24, -0.26, 0.72],
                [0.3, -0.04, 0.72],
                0.025,
                0.025,
                0x7c8890ff,
                Mat::Metal,
            );
            pr(
                p,
                [0.2, 0.2, 0.74],
                [0.32, 0.26, 0.74],
                0.07,
                0.07,
                0x8c5c34ff,
                Mat::Wood,
            );
        }
        // somebody's aunt
        _ => {
            const S: u32 = 0x5c3c6cff;
            for (z0, z1, r0, r1) in [
                (0.1f32, 0.5f32, 0.36f32, 0.3f32),
                (0.5, 0.95, 0.3, 0.2),
                (0.95, 1.25, 0.2, 0.23),
                (1.25, 1.42, 0.23, 0.1),
            ] {
                pr(p, [0.0, 0.0, z0], [0.0, 0.0, z1], r0, r1, S, Mat::Cloth);
            }
            ball(p, [0.0, 0.0, 1.55], 0.16, S, Mat::Cloth);
            // an elbow, or a lamp
            pr(
                p,
                [0.0, 0.1, 1.3],
                [0.14, 0.32, 1.3],
                0.13,
                0.08,
                S,
                Mat::Cloth,
            );
            for j in 0..11 {
                let a = j as f32 / 11.0 * TAU;
                let (x, y) = (a.cos(), a.sin());
                pr(
                    p,
                    [x * 0.2, y * 0.2, 0.9],
                    [x * 0.36, y * 0.36, 0.1],
                    0.03,
                    0.05,
                    0x74508cff,
                    Mat::Cloth,
                );
                ball(p, [x * 0.38, y * 0.38, 0.05], 0.04, GILT, Mat::Cloth);
            }
            for (y, z) in [
                (-0.1f32, 1.2f32),
                (0.06, 0.95),
                (-0.14, 0.7),
                (0.12, 0.5),
                (0.0, 1.52),
            ] {
                ball(
                    p,
                    [0.17 + (1.3 - z).max(0.0) * 0.14, y, z],
                    0.035,
                    0xe8a848ff,
                    Mat::Cloth,
                );
            }
        }
    }
}

/// What is brought out for the Night of Lamps.
fn feast(k: usize, p: &mut P, b: &mut B) {
    let (m, w) = (Mat::Matte, Mat::Wood);
    match k {
        // a leaf pinned up into a cup, marigolds round it, a wick
        0 => {
            for j in 0..7 {
                let a = j as f32 / 7.0 * TAU;
                let (x, y) = (a.cos(), a.sin());
                pr(
                    p,
                    [x * 0.05, y * 0.05, 0.03],
                    [x * 0.2, y * 0.2, 0.09],
                    0.05,
                    0.035,
                    0x4c7c34ff,
                    m,
                );
                let c = [0xf09820ff, 0xf8c030ff][j % 2];
                ball(p, [x * 0.14, y * 0.14, 0.12], 0.05, c, m);
            }
            ball(p, [0.0, 0.0, 0.13], 0.05, 0x9c5428ff, m);
            ball(p, [0.0, 0.0, 0.22], 0.05, 0xffb040ff, Mat::Glow);
            ball(p, [0.0, 0.0, 0.29], 0.03, 0xfff0a0ff, Mat::Glow);
        }
        // a lotus of pink paper, lit from within
        1 => {
            for (n, r, z, c) in [
                (8, 0.25f32, 0.08f32, 0xd85888ff_u32),
                (7, 0.16, 0.16, 0xf088acff),
                (5, 0.08, 0.2, 0xf8b8ccff),
            ] {
                for j in 0..n {
                    let a = (j as f32 + r * 2.0) / n as f32 * TAU;
                    let (x, y) = (a.cos(), a.sin());
                    pr(
                        p,
                        [x * r * 0.4, y * r * 0.4, 0.04],
                        [x * r, y * r, z + 0.05],
                        0.07,
                        0.025,
                        c,
                        m,
                    );
                }
            }
            ball(p, [0.0, 0.0, 0.24], 0.06, 0xffd870ff, Mat::Glow);
        }
        // the raft: logs, racks of rockets, a man's stool, a brazier
        2 => {
            for j in 0..7 {
                let y = -0.5 + j as f32 * 0.167;
                let c = [0x7c5834ff, 0x6a4828ff][j % 2];
                pr(p, [-0.74, y, 0.06], [0.74, y, 0.06], 0.1, 0.1, c, w);
            }
            for x in [-0.6f32, 0.6] {
                bx(b, [x, 0.0, 0.17], [0.05, 0.58, 0.03], 0.0, 0x4c3420ff, w);
            }
            for (r, y) in [(0usize, -0.36f32), (1, 0.0), (2, 0.36)] {
                bx(b, [-0.1, y, 0.5], [0.52, 0.03, 0.03], 0.0, 0x8c6438ff, w);
                for x in [-0.6f32, 0.4] {
                    pr(p, [x, y, 0.16], [x, y, 0.52], 0.03, 0.03, 0x8c6438ff, w);
                }
                for j in 0..6 {
                    let x = -0.54 + j as f32 * 0.18;
                    let c = [0xd83838ff, 0xe8a828ff, 0x3878c0ff, 0x48a050ff][(j + r) % 4];
                    pr(p, [x, y, 0.2], [x, y, 0.62], 0.014, 0.014, 0xc8a870ff, w);
                    pr(p, [x, y, 0.62], [x, y, 0.86], 0.05, 0.05, c, m);
                    pr(p, [x, y, 0.86], [x, y, 0.97], 0.05, 0.008, 0xf0e0c0ff, m);
                }
            }
            pr(
                p,
                [0.6, 0.32, 0.16],
                [0.6, 0.32, 0.36],
                0.05,
                0.12,
                0x4c4850ff,
                Mat::Metal,
            );
            ball(p, [0.6, 0.32, 0.42], 0.09, 0xff8020ff, Mat::Glow);
            ball(p, [0.6, 0.32, 0.52], 0.05, 0xffe080ff, Mat::Glow);
        }
        // two poles, marigolds slung from one to the other, lamps under them
        _ => {
            for y in [-0.68f32, 0.68] {
                pr(p, [0.0, y, 0.0], [0.0, y, 1.9], 0.045, 0.035, 0xa88848ff, w);
                for j in 0..12 {
                    let a = j as f32 * 1.3;
                    let c = [0xf09820ff, 0xf8c838ff, 0xd84830ff][j % 3];
                    ball(
                        p,
                        [a.cos() * 0.05, y + a.sin() * 0.05, 0.25 + j as f32 * 0.14],
                        0.055,
                        c,
                        m,
                    );
                }
                for s in [-1.0f32, 0.0, 1.0] {
                    pr(
                        p,
                        [0.0, y, 1.9],
                        [0.06, y + s * 0.2, 2.06 - s.abs() * 0.12],
                        0.05,
                        0.012,
                        0x4c8c38ff,
                        m,
                    );
                }
            }
            for (n, dip, z, c) in [
                (15, 0.42f32, 1.86f32, [0xf09820ff_u32, 0xf8c838ff]),
                (13, 0.2, 1.84, [0xd84830ff, 0xf09820ff]),
            ] {
                for j in 0..n {
                    let u = j as f32 / (n - 1) as f32 * 2.0 - 1.0;
                    ball(
                        p,
                        [0.02, u * 0.66, z - dip * (1.0 - u * u)],
                        0.055,
                        c[j % 2],
                        m,
                    );
                }
            }
            for y in [-0.34f32, 0.0, 0.34] {
                let z = 1.86 - 0.42 * (1.0 - (y / 0.66) * (y / 0.66));
                pr(
                    p,
                    [0.02, y, z],
                    [0.02, y, z - 0.18],
                    0.01,
                    0.01,
                    0x4c3420ff,
                    w,
                );
                ball(p, [0.02, y, z - 0.24], 0.075, 0xc85c28ff, m);
                ball(p, [0.05, y, z - 0.23], 0.06, 0xffc050ff, Mat::Glow);
            }
        }
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    match kind {
        _ if (P_CARVED..P_LINTEL).contains(&kind) => bay(kind - P_CARVED, p, b),
        P_LINTEL => lintel(p, b),
        P_STONE_ELEPHANT => elephant(p, b),
        P_APSARA => apsara(p, b, 1),
        _ if kind == P_APSARA + 1 => apsara(p, b, 8 + 5),
        P_TURNED => pillar(p, b),
        _ if (P_FEAST..P_FEAST + 4).contains(&kind) => feast(kind - P_FEAST, p, b),
        _ if (P_EMPTY..P_EMPTY + 6).contains(&kind) => told(kind - P_EMPTY, p, b),
        _ => return false,
    }
    true
}
