//! The Scarlet Parrot, Velaquara's revue house (`web/studio/plan.txt`,
//! `game/shows.rs`): its dancers, in sequins and plumes, three of them, each
//! in the eight figures of the dance; and what is in the house: the stage,
//! its curtain and its footlights, and the paintings of the dancers on the
//! walls. In tiles, facing +x.
use super::china::{arc, ball, bx, chain, pr, Sheet, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

/// the figures of the dance
pub const FIGURES: usize = 8;
pub const DANCERS: usize = 3;
/// how high the stage is
const BOARDS: f32 = 0.28;
const TALLER: f32 = 1.2;
const GOLD: u32 = 0xf0c048ff;
const BAND: [Dress; DANCERS] = [
    Dress {
        main: 0xd02848ff,
        lit: 0xf86878ff,
        plume: 0xf04858ff,
        tip: 0xffc0a8ff,
        skin: 0xb87a50ff,
        hair: 0x241410ff,
    },
    Dress {
        main: 0x189878ff,
        lit: 0x58d8a8ff,
        plume: 0x30b890ff,
        tip: 0xd8f8a0ff,
        skin: 0x80502eff,
        hair: 0x140c0cff,
    },
    Dress {
        main: 0x7048c0ff,
        lit: 0xb090f8ff,
        plume: 0x5878e0ff,
        tip: 0xf8b0e8ff,
        skin: 0xd8a078ff,
        hair: 0x7a3418ff,
    },
];
#[derive(Clone, Copy)]
struct Dress {
    main: u32,
    lit: u32,
    plume: u32,
    tip: u32,
    skin: u32,
    hair: u32,
}

pub fn sheet() -> Sheet {
    let n = DANCERS * FIGURES;
    Sheet::new(n, COLS, (PROP_FW, PROP_FH), PROP_ANCHOR, |k| {
        let mut p = vec![];
        dancer(&mut p, BAND[k / FIGURES], k % FIGURES);
        // (as tall as the rest of the town)
        for q in &mut p {
            for v in [&mut q.a, &mut q.b] {
                *v = [
                    v[0] * TALLER,
                    v[1] * TALLER,
                    (v[2] - BOARDS) * TALLER + BOARDS,
                ];
            }
            q.ra *= TALLER;
            q.rb *= TALLER;
        }
        (p, vec![])
    })
}

/// A plume: a quill through these points, its barbs thick in the middle, a
/// paler tip.
fn plume(p: &mut P, v: &[V3], r: f32, d: Dress) {
    let n = v.len() as f32 - 1.0;
    for (k, w) in v.windows(2).enumerate() {
        let t = k as f32 / n;
        let c = if t > 0.62 { d.tip } else { d.plume };
        let at = |t: f32| r * (0.35 + 0.65 * (t * PI * 0.85).sin());
        pr(p, w[0], w[1], at(t), at(t + 1.0 / n), c, Mat::Cloth);
    }
}

fn dancer(p: &mut P, d: Dress, k: usize) {
    let z = BOARDS;
    // how the hips go, how the shoulders answer, and the bob of it
    let (hip, sho, bob) = [
        (0.07, -0.03, 0.0),
        (-0.07, 0.03, 0.03),
        (-0.07, 0.03, 0.0),
        (0.07, -0.03, 0.03),
        (-0.04, -0.02, 0.02),
        (0.0, 0.0, -0.03),
        (0.04, 0.02, 0.02),
        (0.0, 0.0, -0.03),
    ][k];
    let pel = [0.0, hip, z + 0.84 + bob];
    let chest = [0.02, sho, z + 1.17 + bob];
    let neck = [0.02, sho, z + 1.35 + bob];
    let head = [0.03, sho * 1.2, z + 1.5 + bob];
    // ---- the tail of plumes, behind her
    for j in 0..9 {
        let a = (j as f32 - 4.0) / 4.0 * 1.25;
        let long = 0.72 - 0.05 * (j as f32 - 4.0).abs();
        let v = arc(7, |t| {
            [
                -0.1 - 0.34 * t,
                pel[1] + a.sin() * long * t,
                pel[2] + 0.06 + a.cos() * long * (t - 0.25 * t * t) - 0.12 * t * t,
            ]
        });
        plume(p, &v, 0.07, d);
    }
    // ---- her legs, bare, in gold shoes
    for s in [-1.0f32, 1.0] {
        let top = [pel[0], pel[1] + s * 0.075, pel[2] - 0.05];
        let kick = (k == 4 && s > 0.0) || (k == 6 && s < 0.0);
        let (knee, foot) = if kick {
            ([0.3, s * 0.13, z + 0.98], [0.62, s * 0.17, z + 1.2])
        } else {
            let fwd = if hip * s < 0.0 { 0.09 } else { 0.0 };
            (
                [0.03 + fwd, s * 0.085 + hip * 0.4, z + 0.45],
                [0.0, s * 0.09, z + 0.08],
            )
        };
        pr(p, top, knee, 0.082, 0.056, d.skin, Mat::Matte);
        pr(p, knee, foot, 0.056, 0.036, d.skin, Mat::Matte);
        let toe = if kick {
            [foot[0] + 0.1, foot[1], foot[2] + 0.05]
        } else {
            [foot[0] + 0.1, foot[1], z + 0.03]
        };
        pr(p, foot, toe, 0.042, 0.03, GOLD, Mat::Metal);
        if !kick {
            pr(
                p,
                foot,
                [foot[0] - 0.03, foot[1], z],
                0.02,
                0.014,
                GOLD,
                Mat::Metal,
            );
        }
    }
    // ---- sequinned shorts and a belt of gold, a bare waist, the bodice
    pr(
        p,
        [pel[0], pel[1] - 0.06, pel[2]],
        [pel[0], pel[1] + 0.06, pel[2]],
        0.115,
        0.115,
        d.main,
        Mat::Cloth,
    );
    for j in 0..10 {
        let a = j as f32 / 10.0 * TAU;
        let c = [
            pel[0] + a.cos() * 0.12,
            pel[1] + a.sin() * 0.165,
            pel[2] + 0.075,
        ];
        ball(p, c, 0.024, GOLD, Mat::Metal);
        if a.cos() > -0.2 {
            pr(
                p,
                c,
                [c[0] + 0.02, c[1], c[2] - 0.13],
                0.012,
                0.01,
                d.lit,
                Mat::Metal,
            );
        }
    }
    pr(
        p,
        [0.0, pel[1], pel[2] + 0.08],
        [0.01, sho, chest[2] - 0.08],
        0.092,
        0.1,
        d.skin,
        Mat::Matte,
    );
    pr(
        p,
        [0.01, sho - 0.045, chest[2]],
        [0.01, sho + 0.045, chest[2]],
        0.115,
        0.115,
        d.main,
        Mat::Cloth,
    );
    pr(
        p,
        [0.05, sho - 0.05, chest[2] + 0.02],
        [0.05, sho + 0.05, chest[2] + 0.02],
        0.085,
        0.085,
        d.lit,
        Mat::Cloth,
    );
    pr(
        p,
        [0.03, sho - 0.09, chest[2] - 0.1],
        [0.03, sho + 0.09, chest[2] - 0.1],
        0.03,
        0.03,
        GOLD,
        Mat::Metal,
    );
    pr(
        p,
        [0.0, sho - 0.1, chest[2] + 0.12],
        [0.0, sho + 0.1, chest[2] + 0.12],
        0.052,
        0.052,
        d.skin,
        Mat::Matte,
    );
    pr(p, neck, head, 0.042, 0.042, d.skin, Mat::Matte);
    for j in 0..5 {
        let a = (j as f32 - 2.0) * 0.5;
        ball(
            p,
            [0.03 + a.cos() * 0.06, sho + a.sin() * 0.075, neck[2] - 0.03],
            0.018,
            GOLD,
            Mat::Metal,
        );
    }
    // ---- her arms, in long gloves
    for s in [-1.0f32, 1.0] {
        let sh = [0.0, sho + s * 0.14, chest[2] + 0.11];
        let (el, ha) = match k {
            0 | 2 => {
                let up = if (k == 0) == (s > 0.0) { 0.08 } else { 0.0 };
                (
                    [0.05, sho + s * 0.33, sh[2] + 0.16 + up],
                    [0.08, sho + s * 0.34, sh[2] + 0.42 + up],
                )
            }
            1 | 3 => {
                let up = if (k == 1) == (s > 0.0) { 0.1 } else { -0.05 };
                (
                    [0.04, sho + s * 0.36, sh[2] - 0.02 + up * 0.5],
                    [0.1, sho + s * 0.6, sh[2] + 0.04 + up],
                )
            }
            _ => (
                [-0.02, sho + s * 0.35, sh[2] - 0.22],
                [0.06, pel[1] + s * 0.16, pel[2] + 0.07],
            ),
        };
        pr(p, sh, el, 0.047, 0.036, d.skin, Mat::Matte);
        pr(p, el, ha, 0.04, 0.032, d.main, Mat::Cloth);
        ball(p, el, 0.042, GOLD, Mat::Metal);
        ball(p, ha, 0.042, d.main, Mat::Cloth);
    }
    // ---- her head: dark hair, a smile, a gold band, and the plumes over it
    ball(p, head, 0.1, d.skin, Mat::Matte);
    ball(
        p,
        [head[0] - 0.035, head[1], head[2] + 0.025],
        0.108,
        d.hair,
        Mat::Hair,
    );
    pr(
        p,
        [head[0] - 0.08, head[1], head[2] - 0.02],
        [head[0] - 0.09, head[1], head[2] - 0.17],
        0.07,
        0.04,
        d.hair,
        Mat::Hair,
    );
    for s in [-1.0f32, 1.0] {
        ball(
            p,
            [head[0] + 0.09, head[1] + s * 0.036, head[2] + 0.012],
            0.014,
            0x1c1014ff,
            Mat::Detail,
        );
    }
    pr(
        p,
        [head[0] + 0.096, head[1] - 0.018, head[2] - 0.042],
        [head[0] + 0.096, head[1] + 0.018, head[2] - 0.042],
        0.011,
        0.011,
        0xc02838ff,
        Mat::Detail,
    );
    let band = arc(9, |t| {
        let a = (t - 0.5) * PI * 1.1;
        [
            head[0] + a.cos() * 0.09,
            head[1] + a.sin() * 0.108,
            head[2] + 0.07,
        ]
    });
    chain(p, &band, 0.022, 0.022, GOLD, Mat::Metal);
    ball(
        p,
        [head[0] + 0.1, head[1], head[2] + 0.085],
        0.026,
        d.lit,
        Mat::Glow,
    );
    for j in 0..7 {
        let a = (j as f32 - 3.0) / 3.0 * 0.95;
        let long = 0.5 - 0.035 * (j as f32 - 3.0).abs();
        // (they are a little behind the rest of her)
        let lag = -hip * 0.9;
        let v = arc(6, |t| {
            [
                head[0] - 0.02 - 0.16 * t * t,
                head[1] + a.sin() * long * t + lag * t * t,
                head[2] + 0.09 + a.cos() * long * t - 0.05 * t * t,
            ]
        });
        plume(p, &v, 0.055, d);
    }
}

// ------------------------------------------------------------- in the house

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    match kind {
        P_STAGE => {
            boards(b);
            // a gilt edge, and the footlights behind it
            bx(
                b,
                [0.68, 0.0, 0.14],
                [0.03, HALF, 0.14],
                0.0,
                0x8c2430ff,
                Mat::Wood,
            );
            bx(
                b,
                [0.69, 0.0, 0.27],
                [0.03, HALF, 0.022],
                0.0,
                GOLD,
                Mat::Metal,
            );
            for y in [-0.47f32, 0.0, 0.47] {
                ball(p, [0.715, y, 0.14], 0.035, GOLD, Mat::Metal);
                pr(
                    p,
                    [0.55, y, 0.3],
                    [0.55, y, 0.34],
                    0.06,
                    0.05,
                    0xffe8a0ff,
                    Mat::Glow,
                );
                pr(
                    p,
                    [0.62, y - 0.09, 0.32],
                    [0.62, y + 0.09, 0.32],
                    0.05,
                    0.05,
                    0xc89838ff,
                    Mat::Metal,
                );
            }
        }
        P_CURTAIN => {
            boards(b);
            for j in 0..12 {
                let y = HALF * ((j as f32 + 0.5) / 6.0 - 1.0);
                let c = [0xa81c30ff, 0xc83044ff][j % 2];
                pr(
                    p,
                    [-0.6, y, 0.32],
                    [-0.62, y, 2.2],
                    0.075,
                    0.066,
                    c,
                    Mat::Cloth,
                );
                // (gathered up in a swag at the top, with a gold fringe)
                let dip = 0.14 * ((y / HALF + 1.0) * PI / 2.0).sin();
                pr(
                    p,
                    [-0.54, y, 2.24],
                    [-0.54, y, 2.02 - dip],
                    0.07,
                    0.078,
                    0x881424ff,
                    Mat::Cloth,
                );
                ball(p, [-0.5, y, 1.95 - dip], 0.05, GOLD, Mat::Metal);
            }
            bx(
                b,
                [-0.58, 0.0, 2.28],
                [0.06, HALF, 0.04],
                0.0,
                GOLD,
                Mat::Metal,
            );
        }
        k if (P_REVUE..P_REVUE + 4).contains(&k) => {
            let k = k - P_REVUE;
            let frame = [(0xc89838ff, 0x6a4818ff), (0x5a2020ff, 0xc89838ff)][k % 2];
            home::picture(p, b, 0.9, 1.32, 1.4, 30, 44, frame, &|u, v| {
                painting(k, u * WIDE, v * TALL)
            });
        }
        _ => return false,
    }
    true
}
/// half a tile, as the props have it
const HALF: f32 = 0.7072;
fn boards(b: &mut B) {
    for j in 0..5 {
        let c = [0x9a6c40ff, 0x8e623aff][j % 2];
        let w = HALF / 5.0;
        let x = -HALF + (j as f32 * 2.0 + 1.0) * w;
        bx(b, [x, 0.0, 0.14], [w, HALF, 0.14], 0.0, c, Mat::Wood);
    }
}

type V2 = (f32, f32);
/// Is `q` within `r` of the line from a to b?
fn by(q: V2, a: V2, b: V2, r: f32) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    (q.0 - a.0 - dx * t).hypot(q.1 - a.1 - dy * t) < r
}
fn along(q: V2, v: &[V2], r: f32) -> bool {
    v.windows(2).any(|w| by(q, w[0], w[1], r))
}
/// A fan of plumes from `o`: how it is painted at `q`, if it is there.
fn fan(q: V2, o: V2, long: f32, from: f32, to: f32, n: i32, c: [u32; 3]) -> Option<u32> {
    let (dx, dy) = (q.0 - o.0, q.1 - o.1);
    let (r, a) = (dx.hypot(dy), dx.atan2(dy));
    if r > long || !(from..=to).contains(&a) {
        return None;
    }
    let f = (a - from) / (to - from) * n as f32;
    let edge = (f.fract() - 0.5).abs() * 2.0;
    if r > long * (1.0 - 0.13 * edge * edge) {
        return None;
    }
    Some(if edge > 0.8 {
        c[1]
    } else if r > long * 0.76 {
        c[2]
    } else {
        c[0]
    })
}

/// the size of a painting, as `painting` has it
const WIDE: f32 = 0.78;
const TALL: f32 = 1.14;
/// What the four of them are called, and who did them.
pub const TITLES: [(&str, &str); 4] = [
    (
        "Rosalva, at the Second Bell",
        "Oils. She says that her arm was never that long; and that it felt like it.",
    ),
    (
        "The White Fan",
        "Oils. There were two hundred feathers in it, and one of them moulted all over the painter.",
    ),
    (
        "Three, from the Cheap Seats",
        "Done from memory, by a man who had sat behind five hats.",
    ),
    (
        "The Manager",
        "The parrot of the house, on Iracema's wrist. He has been here longer than anybody, and says so.",
    ),
];
/// Painting `k` seen from close to: a page's worth, `w` by `h`, RGB, on the
/// wall of the house.
pub fn close_to(k: usize, w: usize, h: usize) -> Vec<[f32; 3]> {
    let rgb = |c: u32| [24, 16, 8].map(|s| (c >> s & 255) as f32);
    let (hh, tall) = (h as f32, h as f32 - 16.0);
    let wide = tall * WIDE / TALL;
    let x0 = (w as f32 - wide) / 2.0;
    (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
            let (u, v) = ((x - x0) / wide, (hh - 8.0 - y) / tall);
            let out = (x0 - x).max(x - x0 - wide).max(8.0 - y).max(y - hh + 8.0);
            rgb(if out <= 0.0 {
                painting(k, u * WIDE, v * TALL)
            } else if out < 1.0 || (4.0..5.0).contains(&out) {
                0x6a4818ff
            } else if out < 6.0 {
                0xd8a840ff
            } else if (x / 11.0) as i32 % 2 == 0 {
                0x5a1c28ff
            } else {
                0x4c1622ff
            })
        })
        .collect()
}

/// The colour of painting `k` at (x, y), of 0.78 by 1.14, from below.
fn painting(k: usize, x: f32, y: f32) -> u32 {
    let q = (x, y);
    const SKIN: u32 = 0xb07450ff;
    const SKIN_LT: u32 = 0xd09a70ff;
    const HAIR: u32 = 0x20120eff;
    const RED: u32 = 0xc02438ff;
    const RED_DK: u32 = 0x801428ff;
    const PINK: u32 = 0xf08880ff;
    match k {
        // one arm up, red plumes, on a green ground
        0 => {
            if along(q, &[(0.44, 0.76), (0.56, 0.86), (0.54, 1.04)], 0.028) {
                return if y > 0.9 { RED } else { SKIN_LT };
            }
            if along(q, &[(0.32, 0.74), (0.19, 0.64), (0.31, 0.54)], 0.028) {
                return if x < 0.24 || y < 0.6 { RED } else { SKIN };
            }
            if (y - 0.885).abs() < 0.008 && ((x - 0.365).abs() < 0.013 || (x - 0.41).abs() < 0.013)
            {
                return 0x201018ff;
            }
            if by(q, (0.38, 0.85), (0.4, 0.852), 0.008) {
                return RED;
            }
            if (x - 0.385).hypot(y - 0.88) < 0.052 {
                return if x < 0.37 { SKIN } else { SKIN_LT };
            }
            if (x - 0.375).hypot(y - 0.9) < 0.066 {
                return HAIR;
            }
            if let Some(c) = fan(q, (0.38, 0.92), 0.21, -1.1, 0.9, 6, [RED, RED_DK, PINK]) {
                return c;
            }
            if along(q, &[(0.38, 0.83), (0.38, 0.79)], 0.025) {
                return SKIN;
            }
            if by(q, (0.34, 0.72), (0.43, 0.72), 0.052) {
                return if y > 0.735 { PINK } else { RED };
            }
            if by(q, (0.385, 0.68), (0.4, 0.57), 0.05) {
                return if x > 0.4 { SKIN_LT } else { SKIN };
            }
            if by(q, (0.36, 0.52), (0.44, 0.53), 0.055) {
                return if y > 0.55 { GOLD } else { RED };
            }
            if along(q, &[(0.44, 0.48), (0.48, 0.28), (0.44, 0.09)], 0.036) {
                return if y < 0.12 { GOLD } else { SKIN_LT };
            }
            if along(q, &[(0.37, 0.48), (0.33, 0.28), (0.37, 0.08)], 0.036) {
                return if y < 0.11 { GOLD } else { SKIN };
            }
            if let Some(c) = fan(q, (0.4, 0.5), 0.37, -2.5, -0.9, 6, [RED, RED_DK, PINK]) {
                return c;
            }
            if y < 0.07 {
                return 0x6a4428ff;
            }
            let r = (x - 0.4).hypot(y - 0.7);
            if r < 0.44 {
                0x3a8a74ff
            } else {
                0x1c4a48ff
            }
        }
        // behind a great white fan, looking over it
        1 => {
            const W: [u32; 3] = [0xf0e8dcff, 0xb0a0a8ff, 0xf8c0b0ff];
            if let Some(c) = fan(q, (0.39, 0.2), 0.58, -1.05, 1.05, 9, W) {
                return c;
            }
            if by(q, (0.39, 0.14), (0.39, 0.22), 0.03) {
                return GOLD;
            }
            let (hx, hy) = (0.41, 0.88);
            if (x - hx + 0.075).hypot(y - 0.97) < 0.045 {
                return if (x - hx + 0.075).hypot(y - 0.97) < 0.02 {
                    GOLD
                } else {
                    RED
                };
            }
            if (x - hx).abs() < 0.05 && (y - 0.875).abs() < 0.012 && (x - hx).abs() > 0.015 {
                return 0x201018ff;
            }
            if by(q, (hx - 0.01, 0.835), (hx + 0.015, 0.835), 0.011) {
                return RED;
            }
            if (x - hx).hypot((y - hy) * 0.85) < 0.072 {
                return if x > hx { SKIN_LT } else { SKIN };
            }
            if (x - hx + 0.01).hypot(y - hy - 0.03) < 0.1 {
                return HAIR;
            }
            if by(q, (0.24, 0.74), (0.55, 0.74), 0.05) || by(q, (0.4, 0.74), (0.4, 0.84), 0.035) {
                return SKIN;
            }
            for (a, c) in [(0.33, SKIN), (0.45, SKIN_LT)] {
                if along(q, &[(a, 0.24), (a + 0.02, 0.09)], 0.034) {
                    return if y < 0.1 { GOLD } else { c };
                }
            }
            if y < 0.07 {
                0x4a2038ff
            } else if (x * 9.0 + y * 2.0).sin() > 0.3 {
                0x5a2c5aff
            } else {
                0x4a2048ff
            }
        }
        // three in a row, one leg up, and the heads of the front seats
        2 => {
            for j in 0..5 {
                let c = 0.06 + j as f32 * 0.17;
                if (x - c).hypot(y - 0.13) < 0.055 || by(q, (c, 0.0), (c, 0.05), 0.08) {
                    return 0x180c14ff;
                }
            }
            if (y - 0.24).abs() < 0.018 {
                return if (x * 16.0).fract() < 0.5 {
                    0xffe8a0ff
                } else {
                    GOLD
                };
            }
            for (j, c) in [(0.17f32, RED), (0.39, 0x189878ff), (0.61, 0x7048c0ff)] {
                let at = |a: f32, b: f32| (j + a, b);
                if by(q, at(0.0, 0.8), at(0.0, 0.8), 0.036) {
                    return SKIN_LT;
                }
                if let Some(c) = fan(q, at(0.0, 0.82), 0.16, -0.9, 0.9, 4, [c, HAIR, GOLD]) {
                    return c;
                }
                if along(q, &[at(-0.1, 0.72), at(0.1, 0.72)], 0.02) {
                    return SKIN;
                }
                if by(q, at(0.0, 0.7), at(0.0, 0.67), 0.042)
                    || by(q, at(0.0, 0.55), at(0.0, 0.54), 0.045)
                {
                    return c;
                }
                if by(q, at(0.0, 0.65), at(0.0, 0.56), 0.034) {
                    return SKIN_LT;
                }
                if along(q, &[at(0.02, 0.52), at(0.09, 0.6), at(0.12, 0.7)], 0.024) {
                    return if y > 0.69 { GOLD } else { SKIN_LT };
                }
                if along(q, &[at(-0.01, 0.52), at(-0.015, 0.28)], 0.026) {
                    return if y < 0.31 { GOLD } else { SKIN };
                }
            }
            if y < 0.24 {
                0x3a1c20ff
            } else if y > 0.98 - 0.07 * (x * 8.0).sin().abs() {
                RED_DK
            } else {
                mix_to(
                    0x9a4a6aff,
                    0x2a1438ff,
                    ((x - 0.39).hypot(y - 0.45) * 1.7).min(1.0),
                )
            }
        }
        // the parrot of the house, on a dancer's wrist
        _ => {
            if (x - 0.5).hypot(y - 0.79) < 0.013 {
                return 0x181010ff;
            }
            if by(q, (0.55, 0.785), (0.555, 0.75), 0.022) {
                return 0xf0e0b0ff;
            }
            if (x - 0.5).hypot(y - 0.78) < 0.058 {
                return if x > 0.5 && y < 0.8 { 0xf4f0e8ff } else { RED };
            }
            if along(q, &[(0.4, 0.68), (0.33, 0.42)], 0.045) {
                return if y < 0.5 {
                    0x2858b8ff
                } else if y < 0.58 {
                    0xf0c048ff
                } else {
                    RED_DK
                };
            }
            if by(q, (0.49, 0.72), (0.44, 0.58), 0.075) {
                return RED;
            }
            if along(q, &[(0.4, 0.5), (0.36, 0.2)], 0.028) {
                return if (y * 22.0) as i32 % 2 == 0 {
                    0x2858b8ff
                } else {
                    RED
                };
            }
            if along(q, &[(0.78, 0.36), (0.6, 0.47), (0.44, 0.49)], 0.036) {
                return if x > 0.55 { 0x189878ff } else { SKIN_LT };
            }
            if (x - 0.53).hypot(y - 0.45) < 0.03 {
                return GOLD;
            }
            for (cx, cy, s) in [
                (0.1f32, 0.98f32, 0.2f32),
                (0.7, 1.0, 0.2),
                (0.08, 0.2, 0.22),
                (0.72, 0.12, 0.18),
            ] {
                let r = (x - cx).hypot(y - cy);
                let a = (x - cx).atan2(y - cy);
                if r < s * (0.6 + 0.4 * (a * 5.0).sin().abs()) {
                    return if (a * 5.0).sin().abs() < 0.3 {
                        0x1c5a38ff
                    } else {
                        0x2c8a50ff
                    };
                }
            }
            if (x - 0.42).hypot(y - 0.66) < 0.34 {
                0xf0b860ff
            } else {
                0xd88848ff
            }
        }
    }
}
fn mix_to(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * t) as u32) << s
    };
    ch(24) | ch(16) | ch(8) | 255
}
