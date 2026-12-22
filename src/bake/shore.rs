//! What the sea has left on the Whale's Shore (`web/studio/plan.txt`), and
//! can be set down on any other in the build studio: a whale's bones, coral,
//! great shells, and a whale made of nothing but light. In tiles, facing +x.
use super::*;

const BONE: u32 = 0xe8dcc0ff;
const BONE_DK: u32 = 0xb8a684ff;
const PEARL: u32 = 0xf4f0ffff;

type P = Vec<Prim>;
fn pr(p: &mut P, a: V3, b: V3, ra: f32, rb: f32, color: u32, mat: Mat) {
    prim(p, a, b, ra, rb, color, mat);
}
fn ball(p: &mut P, c: V3, r: f32, color: u32, mat: Mat) {
    pr(p, c, c, r, r, color, mat);
}
/// A curved bone through points, thick at the root and thin at the tip.
fn bone(p: &mut P, v: &[V3], r0: f32, r1: f32, color: u32) {
    let n = v.len() as f32 - 1.0;
    for (k, w) in v.windows(2).enumerate() {
        let r = |t: f32| r0 + (r1 - r0) * t / n;
        pr(
            p,
            w[0],
            w[1],
            r(k as f32),
            r(k as f32 + 1.0),
            color,
            Mat::Matte,
        );
    }
}
fn arc(n: usize, f: impl Fn(f32) -> V3) -> Vec<V3> {
    (0..=n).map(|k| f(k as f32 / n as f32)).collect()
}

pub(super) fn build(kind: usize, p: &mut P) -> bool {
    match kind {
        k if (P_WHALERIB..P_WHALERIB + 3).contains(&k) => ribs(p, k - P_WHALERIB),
        P_WHALESKULL => skull(p),
        P_WHALETAIL => tail(p),
        k if (P_CORAL..P_CORAL + 3).contains(&k) => coral(p, k - P_CORAL),
        P_CLAM => clam(p, 0.25, false),
        k if k == P_CLAM + 1 => clam(p, 0.95, true),
        P_CONCH => conch(p),
        P_STARFISH => starfish(p),
        P_LIGHTWHALE => light_whale(p),
        _ => return false,
    }
    true
}

/// A pair of ribs standing out of the sand, and the backbone between them.
fn ribs(p: &mut P, v: usize) {
    let (h, w) = [(2.1, 0.8), (2.5, 0.92), (1.9, 0.72)][v];
    for s in [-1.0f32, 1.0] {
        // (one of the last pair is broken off short)
        let whole = if v == 2 && s > 0.0 { 0.55 } else { 1.0 };
        let c = arc(12, |t| {
            let t = t * whole;
            [
                0.18 * t * t,
                s * (0.16 + (t * 2.5).sin() * w - t * 0.02),
                h * t.powf(0.8),
            ]
        });
        bone(p, &c, 0.1, if whole < 1.0 { 0.06 } else { 0.028 }, BONE);
        // the shaded inner side, and sand heaped at the foot
        ball(p, [0.0, s * 0.22, -0.05], 0.14, 0xc8a872ff, Mat::Matte);
    }
    for k in [-1.0f32, 0.0, 1.0] {
        ball(p, [k * 0.32, 0.0, 0.07], 0.13, BONE_DK, Mat::Matte);
        pr(
            p,
            [k * 0.32, 0.0, 0.12],
            [k * 0.32 - 0.06, 0.0, 0.32],
            0.05,
            0.022,
            BONE,
            Mat::Matte,
        );
    }
}

/// The great skull, its long jaws towards +x.
fn skull(p: &mut P) {
    ball(p, [-0.5, 0.0, 0.42], 0.42, BONE, Mat::Matte);
    ball(p, [-0.2, 0.0, 0.5], 0.36, BONE, Mat::Matte);
    for s in [-1.0f32, 1.0] {
        // the upper jaw, coming to a beak
        let up = arc(10, |t| {
            [
                -0.2 + t * 1.65,
                s * 0.26 * (1.0 - t).powf(0.7),
                0.56 + 0.16 * (t * 2.6).sin() - t * 0.3,
            ]
        });
        bone(p, &up, 0.16, 0.06, BONE);
        // the lower, bowed out and resting on the sand
        let low = arc(12, |t| {
            [
                -0.45 + t * 1.85,
                s * (0.4 + (t * 3.1).sin() * 0.24) * (1.0 - t * t * 0.8),
                0.1,
            ]
        });
        bone(p, &low, 0.09, 0.055, BONE_DK);
        // the eye, and the cheek under it
        ball(p, [-0.2, s * 0.33, 0.44], 0.13, 0x3a2c20ff, Mat::Matte);
        pr(
            p,
            [-0.45, s * 0.38, 0.62],
            [0.02, s * 0.36, 0.62],
            0.06,
            0.05,
            BONE,
            Mat::Matte,
        );
        pr(
            p,
            [-0.5, s * 0.36, 0.3],
            [0.05, s * 0.34, 0.26],
            0.06,
            0.045,
            BONE_DK,
            Mat::Matte,
        );
    }
    // the blowhole
    ball(p, [0.0, 0.0, 0.82], 0.07, 0x5a4a38ff, Mat::Matte);
}

/// The last of the backbone, going under the sand.
fn tail(p: &mut P) {
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let c = [0.85 - t * 1.75, (t * 3.0).sin() * 0.12, 0.09 - t * 0.05];
        ball(p, c, 0.14 - t * 0.08, BONE_DK, Mat::Matte);
        pr(
            p,
            [c[0], c[1], 0.1],
            [c[0] - 0.07, c[1], 0.36 - t * 0.24],
            0.05 - t * 0.025,
            0.02,
            BONE,
            Mat::Matte,
        );
        for s in [-1.0f32, 1.0] {
            pr(
                p,
                c,
                [c[0] - 0.03, c[1] + s * (0.3 - t * 0.2), c[2]],
                0.04,
                0.018,
                BONE,
                Mat::Matte,
            );
        }
    }
}

/// Coral: a red fan, a violet tree, and a heap of orange fingers.
fn coral(p: &mut P, v: usize) {
    match v {
        0 => {
            fn grow(p: &mut P, a: V3, ang: f32, l: f32, n: usize) {
                let b = [a[0], a[1] + ang.sin() * l, a[2] + ang.cos() * l];
                let r = 0.012 + n as f32 * 0.011;
                pr(
                    p,
                    a,
                    b,
                    r,
                    r * 0.8,
                    [0xff7a78ff, 0xe04858ff][n % 2],
                    Mat::Matte,
                );
                if n > 0 {
                    grow(p, b, ang - 0.42, l * 0.8, n - 1);
                    grow(p, b, ang + 0.38, l * 0.82, n - 1);
                }
            }
            grow(p, [0.0, 0.0, 0.0], 0.0, 0.3, 5);
        }
        1 => {
            for k in 0..9 {
                let a = k as f32 * 2.4;
                let r = 0.12 + k as f32 * 0.035;
                let h = 0.85 - k as f32 * 0.06;
                let top = [a.cos() * r, a.sin() * r, h];
                let c = arc(5, |t| [top[0] * t.sqrt(), top[1] * t.sqrt(), h * t]);
                bone(p, &c, 0.055, 0.04, 0x8a58c0ff);
                ball(p, top, 0.06, 0xd8a8ffff, Mat::Matte);
            }
        }
        _ => {
            for k in 0..14 {
                let a = k as f32 * 2.4;
                let r = 0.05 + (k as f32).sqrt() * 0.11;
                let h = 0.5 - r * 0.6 + (k % 3) as f32 * 0.06;
                let (x, y) = (a.cos() * r, a.sin() * r);
                pr(
                    p,
                    [x * 0.7, y * 0.7, 0.0],
                    [x, y, h],
                    0.07,
                    0.055,
                    0xe07830ff,
                    Mat::Matte,
                );
                ball(p, [x, y, h + 0.01], 0.05, 0xffc070ff, Mat::Matte);
            }
        }
    }
}

/// A giant clam, ajar or open, its pearl in the open one.
fn clam(p: &mut P, open: f32, full: bool) {
    for (top, tilt) in [(0.0f32, -0.1f32), (1.0, open)] {
        let n = 9;
        for k in 0..n {
            // ridges, fanning from the hinge at the back
            let a = (k as f32 / (n - 1) as f32 - 0.5) * 2.3;
            let l = 0.72 + 0.06 * ((k % 2) as f32);
            let rise = |t: f32| {
                let out = l * t;
                let bow = (t * 3.0).sin() * 0.13 * if top > 0.0 { 1.0 } else { -0.4 };
                let (o, z) = (
                    out * tilt.cos() - bow * tilt.sin(),
                    out * tilt.sin() + bow * tilt.cos(),
                );
                [-0.36 + a.cos() * o, a.sin() * o, 0.16 + z]
            };
            let c = arc(6, rise);
            bone(p, &c, 0.05, 0.085, [0xc8b8a8ff, 0xe8dccaff][k % 2]);
        }
    }
    if full {
        // the soft of it, and the pearl
        for k in 0..7 {
            let a = (k as f32 / 6.0 - 0.5) * 2.0;
            ball(
                p,
                [-0.3 + a.cos() * 0.42, a.sin() * 0.42, 0.2],
                0.1,
                [0x6a58b0ff, 0x4898b0ff][k % 2],
                Mat::Metal,
            );
        }
        ball(p, [0.0, 0.0, 0.34], 0.15, PEARL, Mat::Glow);
        ball(p, [0.04, -0.03, 0.39], 0.1, 0xffffffff, Mat::Glow);
    }
}

/// A sea-snail's shell as high as one's waist, lying on its side.
fn conch(p: &mut P) {
    for k in 0..60 {
        let t = k as f32 / 59.0;
        let a = t * 21.0;
        let r = 0.33 * (1.0 - t).powf(1.1);
        let c = [
            -0.35 + t * 1.0,
            a.cos() * r * 0.5,
            0.34 + a.sin() * r * 0.5 - t * 0.12,
        ];
        let col = [0xf0c8a0ff, 0xe8a888ff, 0xfae4c8ff][(k / 3) % 3];
        ball(p, c, r * 0.72 + 0.02, col, Mat::Matte);
    }
    // horns along the shoulder, and the pink lip
    for k in 0..6 {
        let a = k as f32 * 0.6 + 0.3;
        let r = 0.36;
        pr(
            p,
            [-0.3, a.cos() * r * 0.8, 0.34 + a.sin() * r * 0.8],
            [-0.36, a.cos() * r * 1.3, 0.34 + a.sin() * r * 1.3],
            0.06,
            0.015,
            0xf8e0c0ff,
            Mat::Matte,
        );
    }
    let lip = arc(10, |t| {
        let a = t * 3.6 - 2.2;
        [
            -0.3 + (t * 3.1).sin() * -0.1,
            -0.26 + a.cos() * 0.16,
            0.24 + a.sin() * 0.24,
        ]
    });
    bone(p, &lip, 0.05, 0.05, 0xf090a0ff);
}

fn starfish(p: &mut P) {
    for (x, y, s, c, d) in [
        (0.0f32, 0.0f32, 0.3f32, 0xe86a48ffu32, 0xffc890ffu32),
        (0.42, 0.34, 0.17, 0x7a68d0ff, 0xc8c0ffff),
        (-0.36, 0.38, 0.14, 0xf0b048ff, 0xfff0b0ff),
    ] {
        for k in 0..5 {
            let a = k as f32 * 1.257 + s * 9.0;
            pr(
                p,
                [x, y, 0.03],
                [x + a.cos() * s, y + a.sin() * s, 0.01],
                s * 0.3,
                s * 0.1,
                c,
                Mat::Matte,
            );
            for q in 1..4 {
                let r = s * q as f32 * 0.24;
                ball(
                    p,
                    [
                        x + a.cos() * r,
                        y + a.sin() * r,
                        0.03 + s * (0.27 - q as f32 * 0.05),
                    ],
                    s * 0.055,
                    d,
                    Mat::Matte,
                );
            }
        }
    }
}

/// A whale made of light, swimming to +x: its outline in stars, as the
/// ones in the sky are.
fn light_whale(p: &mut P) {
    let line = 0x88c8f8ff;
    let body = |t: f32| {
        // half width and height of the body, nose (0) to tail (1)
        let r = (t * 3.0).sin().max(0.0).powf(0.6) * 0.42 * (1.0 - t * 0.6);
        ([1.15 - t * 2.1, 0.0, 0.55 + (t * 4.0).sin() * 0.07], r)
    };
    for q in 0..7 {
        let a = q as f32 * 0.898;
        let c = arc(16, |t| {
            let (c, r) = body(t);
            [c[0], a.cos() * r, c[2] + a.sin() * r * 0.8]
        });
        for w in c.windows(2) {
            pr(p, w[0], w[1], 0.012, 0.012, line, Mat::Glow);
        }
        for k in (1..16).step_by(3) {
            ball(p, c[(k + q) % 16], 0.026, 0xf0fcffff, Mat::Glow);
        }
    }
    for s in [-1.0f32, 1.0] {
        // the flukes and the fins
        let fluke = arc(7, |t| {
            [
                -0.93 - (t * 3.0).sin() * 0.16 - t * 0.12,
                s * t * 0.55,
                0.5 + t * 0.12,
            ]
        });
        bone_light(p, &fluke, line);
        let fin = arc(7, |t| {
            [
                0.35 - t * 0.35,
                s * (0.28 + t * 0.5),
                0.42 - (t * 3.0).sin() * 0.08,
            ]
        });
        bone_light(p, &fin, line);
    }
    // the eye, and the breath going up
    ball(p, [0.62, -0.25, 0.52], 0.04, 0xffffffff, Mat::Glow);
    for k in 0..5 {
        let a = k as f32 * 1.257;
        let c = arc(5, |t| {
            [
                0.5 + a.cos() * t * 0.16,
                a.sin() * t * 0.16,
                0.82 + (t * 2.4).sin() * 0.42,
            ]
        });
        for w in c.windows(2) {
            pr(p, w[0], w[1], 0.014, 0.008, 0xc8ecffff, Mat::Glow);
        }
    }
}
fn bone_light(p: &mut P, v: &[V3], c: u32) {
    for w in v.windows(2) {
        pr(p, w[0], w[1], 0.028, 0.024, c, Mat::Glow);
    }
}
