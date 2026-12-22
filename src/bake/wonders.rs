//! What stands in the beautiful places (`web/studio/plan.txt`), and can be
//! set down anywhere in the build studio: the white stone and silver of the
//! Moonwell in the north, and the glass of the oasis in the desert, where
//! the lightning struck the sand. Modelled like every other prop, in tiles,
//! facing +x.
use super::*;
use crate::render::h2;

const MARBLE: u32 = 0xe4e8f0ff;
const MARBLE_DK: u32 = 0xa8b0c4ff;
const SILVER: u32 = 0xc4d0e4ff;
const MOON: u32 = 0xc8e4ffff;
const LEAF: u32 = 0x3e7a5aff;
const LEAF_DK: u32 = 0x24543eff;
const BRASS: u32 = 0xc89a48ff;
const BRASS_DK: u32 = 0x8a6428ff;

type P = Vec<Prim>;
fn pr(p: &mut P, a: V3, b: V3, ra: f32, rb: f32, color: u32, mat: Mat) {
    prim(p, a, b, ra, rb, color, mat);
}
fn ball(p: &mut P, c: V3, r: f32, color: u32, mat: Mat) {
    pr(p, c, c, r, r, color, mat);
}
fn bx(b: &mut Vec<BoxP>, c: V3, h: V3, yaw: f32, color: u32, mat: Mat) {
    b.push(BoxP {
        c,
        h,
        yaw,
        color,
        mat,
    });
}
fn mix(a: V3, b: V3, t: f32) -> V3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
/// A line through points, of a thickness.
fn chain(p: &mut P, v: &[V3], r: f32, color: u32, mat: Mat) {
    for w in v.windows(2) {
        pr(p, w[0], w[1], r, r, color, mat);
    }
}
/// A ring about the upright through (x, y), at height z.
fn ring(p: &mut P, c: V3, r: f32, th: f32, color: u32, mat: Mat) {
    let n = 28;
    let at = |k: usize| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        [c[0] + a.cos() * r, c[1] + a.sin() * r, c[2]]
    };
    for k in 0..n {
        pr(p, at(k), at(k + 1), th, th, color, mat);
    }
}

pub(super) fn build(kind: usize, p: &mut P, b: &mut Vec<BoxP>) -> bool {
    match kind {
        P_MOONARCH => arch(p, b),
        k if k == P_MOONFLOWER || k == P_MOONFLOWER + 1 => moonflowers(p, k - P_MOONFLOWER),
        P_ELFLAMP => elf_lamp(p, b),
        P_SWANLADY => swan_lady(p, b),
        P_STARMOSAIC => star_mosaic(p, b),
        P_MOONMOSAIC => moon_mosaic(p, b),
        k if (P_SPIRE..P_SPIRE + 3).contains(&k) => spire(p, k - P_SPIRE),
        k if (P_STARWHEEL..P_STARWHEEL + 8).contains(&k) => orrery(p, b, k - P_STARWHEEL),
        P_DESERTROSE => desert_rose(p),
        P_WATERLILY => water_lily(p),
        P_GLASSTREE => glass_tree(p),
        P_MOONWATER => moon_on_water(p),
        _ => return false,
    }
    true
}

/// A slender arch of white stone one can walk under, a moon at its crown.
fn arch(p: &mut P, b: &mut Vec<BoxP>) {
    let w = 0.72f32;
    for s in [-1.0f32, 1.0] {
        let x = [0.0, s * w];
        bx(
            b,
            [x[0], x[1], 0.05],
            [0.17, 0.17, 0.05],
            0.0,
            MARBLE_DK,
            Mat::Matte,
        );
        bx(
            b,
            [x[0], x[1], 0.13],
            [0.13, 0.13, 0.04],
            0.0,
            MARBLE,
            Mat::Matte,
        );
        pr(
            p,
            [x[0], x[1], 0.16],
            [x[0], x[1], 1.75],
            0.095,
            0.07,
            MARBLE,
            Mat::Matte,
        );
        // silver bands, and a vine going up it
        for z in [0.32, 1.05, 1.68] {
            pr(
                p,
                [0.0, x[1] - 0.02, z],
                [0.0, x[1] + 0.02, z],
                0.105,
                0.105,
                SILVER,
                Mat::Metal,
            );
        }
        let mut last = [0.1, x[1], 0.12];
        for k in 1..18 {
            let a = k as f32 * 0.75 * s;
            let z = 0.12 + k as f32 * 0.082;
            let q = [a.cos() * 0.105, x[1] + a.sin() * 0.105, z];
            pr(p, last, q, 0.013, 0.013, LEAF_DK, Mat::Matte);
            if k % 2 == 0 {
                ball(
                    p,
                    [q[0] * 1.35, x[1] + a.sin() * 0.145, z],
                    0.034,
                    LEAF,
                    Mat::Leaf,
                );
            }
            if k % 6 == 3 {
                ball(
                    p,
                    [q[0] * 1.5, x[1] + a.sin() * 0.16, z + 0.03],
                    0.03,
                    MOON,
                    Mat::Glow,
                );
            }
            last = q;
        }
    }
    // the two halves lean together, as elven work does, to a point
    let half = |s: f32, r: f32| -> Vec<V3> {
        (0..=10)
            .map(|k| {
                let t = k as f32 / 10.0;
                let a = t * std::f32::consts::FRAC_PI_2;
                [0.0, s * w * a.cos().powf(0.8), 1.75 + r * a.sin()]
            })
            .collect()
    };
    for s in [-1.0f32, 1.0] {
        chain(p, &half(s, 0.82), 0.075, MARBLE, Mat::Matte);
        let inner: Vec<V3> = half(s, 0.62)
            .iter()
            .map(|v| [0.05, v[1] * 0.84, v[2] - 0.02])
            .collect();
        chain(p, &inner, 0.022, SILVER, Mat::Metal);
    }
    // the moon hung in the crown
    ball(p, [0.04, 0.0, 2.2], 0.115, MOON, Mat::Glow);
    ring_upright(p, [0.02, 0.0, 2.2], 0.17, 0.02, SILVER);
    pr(
        p,
        [0.0, 0.0, 2.55],
        [0.0, 0.0, 2.84],
        0.045,
        0.006,
        SILVER,
        Mat::Metal,
    );
}
/// A ring standing in the plane across x.
fn ring_upright(p: &mut P, c: V3, r: f32, th: f32, color: u32) {
    let n = 24;
    let at = |k: usize| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        [c[0], c[1] + a.cos() * r, c[2] + a.sin() * r]
    };
    for k in 0..n {
        pr(p, at(k), at(k + 1), th, th, color, Mat::Metal);
    }
}

/// Pale bells that shine by night, on arching stems among broad leaves.
fn moonflowers(out: &mut P, v: usize) {
    let p = &mut vec![];
    let seed = 40 + v as i32 * 17;
    for k in 0..11 {
        let a = k as f32 / 11.0 * std::f32::consts::TAU + v as f32;
        let r = 0.2 + h2(k, seed, 1) * 0.12;
        let tip = [a.cos() * r, a.sin() * r, 0.08 + h2(k, seed, 2) * 0.12];
        pr(
            p,
            [0.0, 0.0, 0.02],
            tip,
            0.03,
            0.012,
            if k % 3 == 0 { LEAF_DK } else { LEAF },
            Mat::Leaf,
        );
    }
    for k in 0..6 + v as i32 * 2 {
        let a = k as f32 * 2.4 + v as f32 * 0.7;
        let r = 0.1 + h2(k, seed, 3) * 0.22;
        let z = 0.28 + h2(k, seed, 4) * 0.3;
        let (x, y) = (a.cos() * r, a.sin() * r);
        let mid = [x * 0.5, y * 0.5, z + 0.03];
        pr(
            p,
            [x * 0.15, y * 0.15, 0.03],
            mid,
            0.012,
            0.01,
            LEAF_DK,
            Mat::Matte,
        );
        pr(p, mid, [x, y, z], 0.01, 0.01, LEAF_DK, Mat::Matte);
        // the bell hangs open, its lip turned out
        pr(
            p,
            [x, y, z],
            [x * 1.1, y * 1.1, z - 0.075],
            0.026,
            0.05,
            0x9cb4f4ff,
            Mat::Cloth,
        );
        for q in 0..5 {
            let b = q as f32 / 5.0 * std::f32::consts::TAU;
            ball(
                p,
                [
                    x * 1.1 + b.cos() * 0.045,
                    y * 1.1 + b.sin() * 0.045,
                    z - 0.095,
                ],
                0.022,
                0xd0dcffff,
                Mat::Cloth,
            );
        }
        ball(
            p,
            [x * 1.12, y * 1.12, z - 0.12],
            0.02,
            0xf4f8ffff,
            Mat::Glow,
        );
    }
    // (drawn a third larger than they were set out)
    const K: f32 = 1.35;
    let big = |v: V3| [v[0] * K, v[1] * K, v[2] * K];
    for q in p.drain(..) {
        pr(out, big(q.a), big(q.b), q.ra * K, q.rb * K, q.color, q.mat);
    }
}

/// A crook of silver with a lantern like a seed-pod hung from it.
fn elf_lamp(p: &mut P, b: &mut Vec<BoxP>) {
    bx(
        b,
        [0.0, 0.0, 0.04],
        [0.12, 0.12, 0.04],
        0.785,
        MARBLE_DK,
        Mat::Matte,
    );
    let stem: Vec<V3> = (0..=16)
        .map(|k| {
            let t = k as f32 / 16.0;
            if t < 0.6 {
                [0.0, -0.12 - (t * 4.0).sin() * 0.03, 0.08 + t / 0.6 * 1.5]
            } else {
                // over, and down in a curl
                let a = (t - 0.6) / 0.4 * 3.6;
                [
                    0.0,
                    -0.12 + 0.24 * (1.0 - a.cos()) * 0.62,
                    1.58 + 0.24 * a.sin(),
                ]
            }
        })
        .collect();
    for (k, w) in stem.windows(2).enumerate() {
        let r = 0.04 - k as f32 * 0.0014;
        pr(p, w[0], w[1], r, r - 0.0014, SILVER, Mat::Metal);
    }
    for (z, s) in [(0.55f32, 1.0f32), (0.95, -1.0), (1.3, 1.0)] {
        pr(
            p,
            [0.0, -0.13, z],
            [0.05, -0.13 + s * 0.14, z + 0.13],
            0.022,
            0.006,
            0x8ab4a0ff,
            Mat::Metal,
        );
    }
    let y = 0.14;
    pr(
        p,
        [0.0, y, 1.62],
        [0.0, y, 1.4],
        0.008,
        0.008,
        SILVER,
        Mat::Metal,
    );
    pr(
        p,
        [0.0, y, 1.4],
        [0.0, y, 1.34],
        0.02,
        0.075,
        SILVER,
        Mat::Metal,
    );
    pr(
        p,
        [0.0, y, 1.3],
        [0.0, y, 1.15],
        0.085,
        0.06,
        0xb0f0e8ff,
        Mat::Glow,
    );
    for k in 0..4 {
        let a = k as f32 * 1.571 + 0.4;
        let q = |r: f32, z: f32| [a.cos() * r, y + a.sin() * r, z];
        chain(
            p,
            &[q(0.075, 1.34), q(0.105, 1.24), q(0.07, 1.12), q(0.0, 1.04)],
            0.012,
            SILVER,
            Mat::Metal,
        );
    }
}

/// She who first sang to the well: robed, a bowl held up, two swans' wings
/// behind her.
fn swan_lady(p: &mut P, b: &mut Vec<BoxP>) {
    bx(
        b,
        [0.0, 0.0, 0.09],
        [0.36, 0.36, 0.09],
        0.0,
        MARBLE_DK,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 0.23],
        [0.29, 0.29, 0.05],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    bx(
        b,
        [0.3, 0.0, 0.23],
        [0.006, 0.2, 0.02],
        0.0,
        SILVER,
        Mat::Metal,
    );
    // the gown, falling in folds
    pr(
        p,
        [0.0, 0.0, 0.36],
        [0.0, 0.0, 1.02],
        0.21,
        0.1,
        MARBLE,
        Mat::Cloth,
    );
    for k in 0..10 {
        let a = k as f32 / 10.0 * std::f32::consts::TAU;
        pr(
            p,
            [a.cos() * 0.22, a.sin() * 0.22, 0.29],
            [a.cos() * 0.09, a.sin() * 0.09, 0.98],
            0.035,
            0.02,
            if k % 2 == 0 { MARBLE } else { MARBLE_DK },
            Mat::Cloth,
        );
    }
    pr(
        p,
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.22],
        0.1,
        0.12,
        MARBLE,
        Mat::Cloth,
    );
    pr(
        p,
        [0.0, 0.0, 1.32],
        [0.01, 0.0, 1.4],
        0.04,
        0.04,
        MARBLE,
        Mat::Matte,
    );
    ball(p, [0.02, 0.0, 1.5], 0.095, MARBLE, Mat::Matte);
    // hair down her back
    chain(
        p,
        &[
            [-0.04, 0.0, 1.55],
            [-0.12, 0.0, 1.35],
            [-0.13, 0.0, 1.05],
            [-0.14, 0.0, 0.8],
        ],
        0.07,
        MARBLE_DK,
        Mat::Cloth,
    );
    ring(p, [0.01, 0.0, 1.56], 0.095, 0.014, SILVER, Mat::Metal);
    for s in [-1.0f32, 1.0] {
        chain(
            p,
            &[
                [0.0, s * 0.14, 1.27],
                [0.14, s * 0.24, 1.36],
                [0.24, s * 0.1, 1.62],
            ],
            0.036,
            MARBLE,
            Mat::Matte,
        );
        // a wing: long feathers fanned from the shoulder
        for k in 0..8 {
            let t = k as f32 / 7.0;
            let root = [-0.12, s * (0.1 + t * 0.12), 1.24 - t * 0.06];
            let tip = [-0.2, s * (0.2 + t * 0.62), 1.98 - t * t * 1.02];
            let c = if k % 2 == 0 { MARBLE } else { 0xccd4e2ff };
            pr(p, root, mix(root, tip, 0.55), 0.035, 0.055, c, Mat::Cloth);
            pr(p, mix(root, tip, 0.55), tip, 0.055, 0.015, c, Mat::Cloth);
        }
    }
    // the bowl, brimming with light
    pr(
        p,
        [0.26, 0.0, 1.66],
        [0.26, 0.0, 1.73],
        0.05,
        0.125,
        SILVER,
        Mat::Metal,
    );
    pr(
        p,
        [0.26, 0.0, 1.77],
        [0.26, 0.0, 1.785],
        0.1,
        0.1,
        MOON,
        Mat::Glow,
    );
}

fn disc(b: &mut Vec<BoxP>, r: f32, z: f32, color: u32) {
    // a round slab of thin boxes turned about its middle
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::PI / 8.0;
        bx(b, [0.0, 0.0, z], [r, r * 0.2, 0.008], a, color, Mat::Matte);
    }
}
/// A star of eight points set in the ground, gold on night blue.
fn star_mosaic(p: &mut P, b: &mut Vec<BoxP>) {
    disc(b, 0.5, 0.004, 0x9a7a40ff);
    disc(b, 0.46, 0.01, 0x1c2c5aff);
    ring(p, [0.0, 0.0, 0.012], 0.4, 0.014, 0x5a8ac0ff, Mat::Matte);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        let long = if k % 2 == 0 { 0.42 } else { 0.27 };
        pr(
            p,
            [0.0, 0.0, 0.012],
            [a.cos() * long, a.sin() * long, 0.012],
            0.06,
            0.006,
            if k % 2 == 0 { 0xe8c060ff } else { 0xb88838ff },
            Mat::Matte,
        );
        let c = a + 0.39;
        ball(
            p,
            [c.cos() * 0.34, c.sin() * 0.34, 0.014],
            0.024,
            0x58d0c8ff,
            Mat::Matte,
        );
    }
    ball(p, [0.0, 0.0, 0.01], 0.07, 0xf4e4a8ff, Mat::Matte);
}
/// The moon in her quarters, silver on slate.
fn moon_mosaic(p: &mut P, b: &mut Vec<BoxP>) {
    disc(b, 0.5, 0.004, 0x8a94acff);
    disc(b, 0.46, 0.01, 0x323c5cff);
    ball(p, [0.0, 0.0, -0.07], 0.2, 0xdce8faff, Mat::Matte);
    ball(p, [0.05, -0.06, -0.045], 0.19, 0x3a4668ff, Mat::Matte);
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        let q = [a.cos() * 0.37, a.sin() * 0.37, 0.014];
        ball(
            p,
            q,
            if k % 3 == 0 { 0.042 } else { 0.02 },
            if k % 3 == 0 { 0xf0f4ffff } else { 0x98a8ccff },
            Mat::Matte,
        );
    }
}

/// Sand turned to glass where the lightning struck: tall splinters leaning
/// from one root. 0 sea-green, 1 rose, 2 amber.
fn spire(p: &mut P, v: usize) {
    let (dark, mid, light) = [
        (0x2c8ca4ff, 0x5ce4e4ff, 0xd8fffaff),
        (0xb8488aff, 0xff96c4ff, 0xffe8f4ff),
        (0xc87828ff, 0xffc860ff, 0xfff8d0ff),
    ][v];
    let s = 7 + v as i32 * 11;
    for k in 0..7 {
        let a = k as f32 * 2.4 + v as f32 * 1.3;
        let main = k == 0;
        let r = if main { 0.0 } else { 0.13 + h2(k, s, 1) * 0.13 };
        let (x, y) = (a.cos() * r, a.sin() * r);
        let h = if main {
            [2.1, 1.6, 1.85][v]
        } else {
            0.45 + h2(k, s, 2) * 0.85
        };
        let lean = if main { 0.06 } else { 0.5 };
        let root = [x, y, 0.0];
        let tip = [
            x + a.cos() * h * lean * 0.5,
            y + a.sin() * h * lean * 0.5,
            h,
        ];
        let w = if main {
            0.15
        } else {
            0.06 + h2(k, s, 3) * 0.045
        };
        let waist = mix(root, tip, 0.3);
        pr(
            p,
            root,
            waist,
            w * 0.8,
            w,
            if k % 2 == 0 { mid } else { dark },
            Mat::Metal,
        );
        pr(p, waist, tip, w, 0.008, mid, Mat::Metal);
        // the light caught along one edge, and burning inside
        let o = [0.7 * w, -0.35 * w, 0.0];
        let e = |q: V3, k: f32| [q[0] + o[0] * k, q[1] + o[1] * k, q[2]];
        pr(
            p,
            e(waist, 1.0),
            e(mix(waist, tip, 0.72), 0.5),
            0.014,
            0.008,
            light,
            Mat::Glow,
        );
    }
    for k in 0..9 {
        let a = k as f32 * 0.7 + 0.3;
        let r = 0.3 + h2(k, s, 5) * 0.12;
        ball(
            p,
            [a.cos() * r, a.sin() * r, 0.015],
            0.025 + h2(k, s, 6) * 0.03,
            if k % 2 == 0 { dark } else { mid },
            Mat::Metal,
        );
    }
}

/// The old star-machine: a sun of glass in turning hoops of brass, and the
/// wanderers on their arms about it. Frame `f` of eight.
fn orrery(p: &mut P, b: &mut Vec<BoxP>, f: usize) {
    let tau = std::f32::consts::TAU;
    let t = f as f32 / 8.0;
    bx(
        b,
        [0.0, 0.0, 0.07],
        [0.42, 0.42, 0.07],
        0.0,
        0xb89a70ff,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 0.07],
        [0.42, 0.42, 0.065],
        0.785,
        0xa4865eff,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 0.18],
        [0.28, 0.28, 0.05],
        0.39,
        0xcbb084ff,
        Mat::Matte,
    );
    pr(
        p,
        [0.0, 0.0, 0.2],
        [0.0, 0.0, 0.62],
        0.1,
        0.05,
        BRASS_DK,
        Mat::Metal,
    );
    pr(
        p,
        [0.0, 0.0, 0.62],
        [0.0, 0.0, 1.35],
        0.035,
        0.03,
        BRASS,
        Mat::Metal,
    );
    for z in [0.32, 0.62, 0.95] {
        ball(p, [0.0, 0.0, z], 0.07, BRASS, Mat::Metal);
    }
    let sun = [0.0, 0.0, 1.45];
    ball(p, sun, 0.17, 0xffd870ff, Mat::Glow);
    // two hoops, each turning about its own lean
    for (r, lean, k, col) in [
        (0.86f32, 0.38f32, 1.0f32, BRASS),
        (0.7, -0.62, -1.0, BRASS_DK),
    ] {
        let n = 36;
        let turn = t * tau * k / 4.0;
        let at = |i: usize| {
            let a = i as f32 / n as f32 * tau;
            let (x, y) = (a.cos() * r, a.sin() * r);
            // leant about an axis that goes slowly round
            let (c, s) = (turn.cos(), turn.sin());
            let along = x * c + y * s;
            [x, y, sun[2] + along * lean]
        };
        for i in 0..n {
            pr(p, at(i), at(i + 1), 0.022, 0.022, col, Mat::Metal);
            if i % 9 == 0 {
                ball(p, at(i), 0.036, BRASS, Mat::Metal);
            }
        }
    }
    // the wanderers: so far out, so fast round (whole turns, or the round
    // would jump), so big
    for (r, turns, from, size, col, z) in [
        (0.36f32, 2.0f32, 0.0f32, 0.05f32, 0xd86048ff, 0.02f32),
        (0.55, 1.0, 2.1, 0.075, 0x58c0d0ff, -0.05),
        (0.98, 1.0, 4.4, 0.095, 0xc8a0e0ff, 0.06),
    ] {
        let a = from + t * tau * turns;
        let q = [a.cos() * r, a.sin() * r, sun[2] + z];
        pr(
            p,
            [0.0, 0.0, sun[2] + z - 0.12],
            [q[0], q[1], q[2] - size],
            0.012,
            0.012,
            BRASS_DK,
            Mat::Metal,
        );
        ball(p, q, size, col, Mat::Metal);
        if size > 0.09 {
            ring(p, q, size * 1.75, 0.014, 0xe8d8a0ff, Mat::Metal);
        }
    }
}

/// A low bush of the desert's roses, pink on grey-green.
fn desert_rose(p: &mut P) {
    for k in 0..9 {
        let a = k as f32 * 2.4;
        let r = 0.12 + h2(k, 91, 1) * 0.12;
        let q = [a.cos() * r, a.sin() * r, 0.16 + h2(k, 91, 2) * 0.22];
        pr(p, [0.0, 0.0, 0.0], q, 0.03, 0.016, 0x7a6248ff, Mat::Wood);
        ball(
            p,
            q,
            0.1 + h2(k, 91, 3) * 0.04,
            if k % 2 == 0 { 0x6a8a5cff } else { 0x4c6c48ff },
            Mat::Leaf,
        );
    }
    for k in 0..13 {
        let a = k as f32 * 2.4 + 0.5;
        let r = 0.08 + h2(k, 92, 1) * 0.22;
        let z = 0.27 + h2(k, 92, 2) * 0.22 - r * 0.25;
        let (x, y) = (a.cos() * r, a.sin() * r);
        for q in 0..5 {
            let c = q as f32 / 5.0 * std::f32::consts::TAU + a;
            ball(
                p,
                [x + c.cos() * 0.042, y + c.sin() * 0.042, z],
                0.03,
                if k % 3 == 0 { 0xf8b0c4ff } else { 0xe8608aff },
                Mat::Cloth,
            );
        }
        ball(p, [x, y, z + 0.022], 0.018, 0xfff0d0ff, Mat::Matte);
    }
}

/// Pads on still water, and one flower open with a light in it.
fn water_lily(p: &mut P) {
    for (x, y, r) in [
        (-0.2f32, 0.12f32, 0.15f32),
        (0.14, 0.2, 0.12),
        (0.1, -0.16, 0.17),
        (-0.18, -0.2, 0.1),
    ] {
        for k in 0..7 {
            // a round leaf with a slit in it
            let a = 0.35 + k as f32 / 6.0 * 5.55;
            pr(
                p,
                [x, y, 0.012],
                [x + a.cos() * r * 0.8, y + a.sin() * r * 0.8, 0.012],
                0.022,
                r * 0.36,
                if k % 2 == 0 { 0x3e7a4eff } else { 0x357046ff },
                Mat::Leaf,
            );
        }
    }
    let c = [0.02, 0.02];
    for (n, r, z, col) in [
        (8, 0.125f32, 0.06f32, 0xc0ccf8ff),
        (6, 0.075, 0.1, 0xe4eaffff),
    ] {
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            pr(
                p,
                [c[0], c[1], 0.035],
                [c[0] + a.cos() * r, c[1] + a.sin() * r, z],
                0.03,
                0.02,
                col,
                Mat::Cloth,
            );
        }
    }
    ball(p, [c[0], c[1], 0.11], 0.034, 0xfff0a8ff, Mat::Glow);
}

/// The moon looking up out of a pool: her face, and rings going out from it.
fn moon_on_water(p: &mut P) {
    // her face lies flat, a stroke at a time, the darker seas on it
    const R: f32 = 0.52;
    let n = 22;
    for k in 0..=n {
        let y = (k as f32 / n as f32 * 2.0 - 1.0) * R;
        let half = (R * R - y * y).max(0.0).sqrt();
        let m = 10;
        for q in 0..m {
            let at = |q: i32| [(q as f32 / m as f32 * 2.0 - 1.0) * half, y, 0.0];
            let (a, b) = (at(q), at(q + 1));
            let x = (a[0] + b[0]) * 0.5;
            let sea = [
                (-0.16f32, -0.12f32, 0.17f32),
                (0.12, -0.2, 0.1),
                (0.06, 0.14, 0.13),
            ]
            .iter()
            .any(|s| (x - s.0).hypot(y - s.1) < s.2);
            let c = if sea { 0xb4c4e8ff } else { 0xf0f4ffff };
            pr(p, a, b, 0.03, 0.03, c, Mat::Glow);
        }
    }
    // and rings going out from her, broken, as ripples are
    for (r, c) in [(0.62f32, 0xa0bcf0ff), (0.76, 0x6c8cc8ff)] {
        let n = 30;
        for k in 0..n {
            if h2(k, (r * 100.0) as i32, 8) < 0.3 {
                continue;
            }
            let at = |k: i32| {
                let a = k as f32 / n as f32 * std::f32::consts::TAU;
                [a.cos() * r, a.sin() * r, 0.0]
            };
            pr(p, at(k), at(k + 1), 0.014, 0.014, c, Mat::Glow);
        }
    }
}

/// A tree the lightning made: a trunk of smoked glass, and every twig ending
/// in a drop of colour.
fn glass_tree(p: &mut P) {
    let bark = [0x4a5a78ff, 0x5c7090ff];
    chain(
        p,
        &[
            [0.0, 0.0, 0.0],
            [0.05, -0.03, 0.4],
            [-0.02, 0.03, 0.85],
            [0.03, 0.0, 1.2],
        ],
        0.085,
        bark[0],
        Mat::Metal,
    );
    for k in 0..5 {
        let a = k as f32 * 1.257;
        pr(
            p,
            [0.0, 0.0, 0.1],
            [a.cos() * 0.24, a.sin() * 0.24, 0.0],
            0.06,
            0.02,
            bark[0],
            Mat::Metal,
        );
    }
    let drops = [0x58e0d0ff, 0xff90b8ff, 0xffd060ff, 0x90b0ffff, 0xc090ffff];
    for k in 0..13 {
        let a = k as f32 * 2.4;
        let up = k as f32 / 12.0;
        let root = [0.02, 0.0, 0.75 + up * 0.45];
        let r = 0.75 - up * 0.32;
        let fork = [
            a.cos() * r * 0.55,
            a.sin() * r * 0.55,
            root[2] + 0.28 + up * 0.18,
        ];
        pr(
            p,
            root,
            fork,
            0.04,
            0.022,
            bark[(k % 2) as usize],
            Mat::Metal,
        );
        for q in 0..4 {
            let b = a + (q as f32 - 1.5) * 0.42;
            let z = fork[2] + 0.12 + h2(k, q, 6) * 0.3 - (q % 2) as f32 * 0.16;
            let tip = [b.cos() * r, b.sin() * r, z];
            pr(p, fork, tip, 0.018, 0.009, bark[1], Mat::Metal);
            // the drop, hanging
            let c = drops[((k * 3 + q) % 5) as usize];
            pr(
                p,
                [tip[0], tip[1], tip[2] - 0.03],
                [tip[0], tip[1], tip[2] - 0.1],
                0.02,
                0.042,
                c,
                if (k + q) % 3 == 0 {
                    Mat::Glow
                } else {
                    Mat::Metal
                },
            );
        }
    }
}
