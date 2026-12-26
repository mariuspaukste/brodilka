//! The beasts of Nyanza, the land of the great lake (`world/nyanza.rs`), and
//! what stands about there: a sheet of its own, baked when somebody first
//! comes (`Things::Wilds`). Every beast is seen from before and from behind
//! (the other two ways are those turned about), at four moments of its walk,
//! with its head down, and lying; a flamingo flies instead.
use super::china::{arc, ball, bx, chain, pr, Sheet, B, P};
use super::*;
use crate::render::shade;
use std::f32::consts::{PI, TAU};

/// the beasts, in the order of their rows
pub const KINDS: [&str; 18] = [
    "giraffe",
    "zebra",
    "impala",
    "lion",
    "lioness",
    "hippo",
    "crocodile",
    "flamingo",
    "rhino",
    "buffalo",
    "tembo",
    "gorilla",
    // (two rows that the things take up; they were there first, and what a
    // builder has set down of them is saved by its number)
    "",
    "",
    // the Bonemarch's
    "marchbear",
    "mammoth",
    "bonehound",
    "mireape",
];
/// pictures to a beast: walking (four, and four from behind), head down (and
/// from behind), lying (and from behind)
pub const POSES: usize = 12;
pub const HEAD_DOWN: usize = 8;
pub const LYING: usize = 10;
/// the first of the things that are no beasts
pub const V_THINGS: usize = 12 * POSES;
pub const V_STONES: usize = V_THINGS;
pub const V_BIRD: usize = V_THINGS + 1;
pub const V_DUGOUT: usize = V_THINGS + 2;
pub const V_BASKETS: usize = V_THINGS + 3;
pub const V_FISHMAT: usize = V_THINGS + 4;
pub const V_TERMITES: usize = V_THINGS + 5;
pub const V_REEDS: usize = V_THINGS + 6;
pub const V_PAPYRUS: usize = V_THINGS + 7;
pub const V_ALOE: usize = V_THINGS + 8;
pub const V_POTS: usize = V_THINGS + 9;
pub const V_THORNS: usize = V_THINGS + 10;
pub const V_MASK: usize = V_THINGS + 11;
pub const V_GRANARY: usize = V_THINGS + 12;
pub const V_TALLGRASS: usize = V_THINGS + 13;
pub const V_LILIES: usize = V_THINGS + 14;
pub const V_LOOM: usize = V_THINGS + 15;
pub const N_WILDS: usize = KINDS.len() * POSES;
/// and the great ones, on a sheet of their own: a baobab, thorn trees (two),
/// a tower of stone
pub const VG_BAOBAB: usize = 0;
pub const VG_ACACIA: usize = 1;
pub const VG_TOWER: usize = 3;
/// the Bonemarch's (`bake/march.rs`): a rib over a road, bent the one way
/// and the other; the skull at the Jaw; the one who sits in Ummat; the Kiln
pub const VG_RIB: usize = 4;
pub const VG_RIB2: usize = 5;
pub const VG_JAW: usize = 6;
pub const VG_SITTER: usize = 7;
pub const VG_KILN: usize = 8;
pub const N_WILDS_GREAT: usize = 9;

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const S: Mat = Mat::Stone;
const EYE: u32 = 0x18120eff;

/// What goes on four legs: how long and high its body is, how thick, its
/// legs, its neck (where to), its head, its colours.
pub(super) struct Four {
    /// half the body's length, the height of its back, its girth
    pub(super) len: f32,
    pub(super) high: f32,
    pub(super) girth: f32,
    pub(super) leg: f32,
    /// from the shoulder to the head, up and forward
    pub(super) neck: (f32, f32),
    pub(super) neck_r: f32,
    pub(super) head: f32,
    pub(super) muzzle: f32,
    pub(super) coat: u32,
    pub(super) under: u32,
    pub(super) foot: u32,
    pub(super) tail: f32,
}

/// Where the head is, for what is put on it.
pub(super) struct At {
    pub(super) head: V3,
    pub(super) up: f32,
}

pub(super) fn four(p: &mut P, f: &Four, pose: usize) -> At {
    let lying = pose >= LYING;
    let down = pose == HEAD_DOWN;
    let ph = if pose < 4 {
        pose as f32 / 4.0 * TAU
    } else {
        0.7
    };
    let walks = pose < 4;
    let up = if lying {
        -(f.high - f.girth) + 0.04
    } else {
        0.0
    };
    let body = f.high + up;
    // the barrel of it: haunch, belly, shoulder
    pr(
        p,
        [-f.len, 0.0, body],
        [f.len, 0.0, body + 0.02],
        f.girth,
        f.girth * 1.04,
        f.coat,
        M,
    );
    ball(
        p,
        [-f.len * 0.95, 0.0, body - 0.02],
        f.girth * 1.08,
        f.coat,
        M,
    );
    ball(p, [f.len * 0.9, 0.0, body + 0.03], f.girth * 1.1, f.coat, M);
    pr(
        p,
        [-f.len * 0.6, 0.0, body - f.girth * 0.42],
        [f.len * 0.6, 0.0, body - f.girth * 0.42],
        f.girth * 0.74,
        f.girth * 0.74,
        f.under,
        M,
    );
    let hip = body - f.girth * 0.3;
    for (n, (x, y)) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
        .into_iter()
        .enumerate()
    {
        let (lx, ly) = (x * f.len * 0.88, y * f.girth * 0.62);
        if lying {
            let fwd = if x > 0.0 { 0.34 } else { 0.2 };
            pr(
                p,
                [lx, ly, 0.1],
                [lx + f.high * fwd, ly * 1.35, 0.05],
                f.leg * 1.3,
                f.leg * 0.8,
                f.coat,
                M,
            );
            continue;
        }
        // (left hind with right fore, as they go)
        let a = ph + if n == 0 || n == 3 { 0.0 } else { PI };
        let (swing, lift) = if walks {
            (a.sin() * 0.2, (a.cos() * 0.1).max(0.0))
        } else {
            (0.0, 0.0)
        };
        let knee = [lx + swing * 0.45 * f.high, ly, hip * 0.52 + lift * 0.6];
        let foot = [lx + swing * f.high, ly, 0.04 + lift * f.high];
        pr(p, [lx, ly, hip], knee, f.leg * 1.5, f.leg, f.coat, M);
        pr(
            p,
            knee,
            foot,
            f.leg,
            f.leg * 0.8,
            if f.foot != 0 { f.foot } else { f.coat },
            M,
        );
        ball(
            p,
            foot,
            f.leg * 1.05,
            shade(if f.foot != 0 { f.foot } else { f.coat }, 0.5),
            M,
        );
    }
    // the neck, up, or down to the ground
    let from = [f.len * 0.98, 0.0, body + f.girth * 0.35];
    let mut to = [from[0] + f.neck.0, 0.0, from[2] + f.neck.1];
    let mut tip = -0.25;
    if down {
        let reach = f.neck.0.hypot(f.neck.1);
        let low = (from[2] - f.head * 1.3).min(reach * 0.96);
        to = [
            from[0] + (reach * reach - low * low).max(0.01).sqrt(),
            0.0,
            from[2] - low,
        ];
        tip = -0.8;
    }
    if walks {
        to[2] += (ph * 2.0).sin() * 0.015;
    }
    pr(p, from, to, f.neck_r * 1.5, f.neck_r, f.coat, M);
    ball(p, to, f.head, f.coat, M);
    let nose = [to[0] + f.muzzle, 0.0, to[2] + tip * f.muzzle];
    pr(p, to, nose, f.head * 0.85, f.head * 0.62, f.coat, M);
    ball(p, nose, f.head * 0.58, f.under, M);
    for y in [-1.0f32, 1.0] {
        ball(
            p,
            [
                to[0] + f.head * 0.45,
                y * f.head * 0.72,
                to[2] + f.head * 0.35,
            ],
            f.head * 0.19,
            EYE,
            Mat::Detail,
        );
        ball(
            p,
            [
                nose[0] + f.head * 0.35,
                y * f.head * 0.25,
                nose[2] + f.head * 0.15,
            ],
            f.head * 0.12,
            EYE,
            Mat::Detail,
        );
    }
    if f.tail > 0.0 {
        let a = if walks { (ph + 1.0).sin() * 0.12 } else { 0.05 };
        let t0 = [-f.len - f.girth * 0.9, 0.0, body + f.girth * 0.4];
        let t1 = [t0[0] - 0.08, a, (t0[2] - f.tail).max(0.05)];
        pr(p, t0, t1, 0.03, 0.02, f.coat, M);
        ball(p, t1, 0.05, shade(f.coat, 0.4), Mat::Hair);
    }
    At { head: to, up }
}

pub(super) fn ears(p: &mut P, h: V3, r: f32, long: f32, c: u32) {
    for y in [-1.0f32, 1.0] {
        pr(
            p,
            [h[0] - r * 0.3, y * r * 0.75, h[2] + r * 0.6],
            [
                h[0] - r * 0.5,
                y * (r * 0.8 + long * 0.7),
                h[2] + r * 0.6 + long,
            ],
            r * 0.24,
            r * 0.12,
            c,
            M,
        );
    }
}

/// Spots of `c` over a body, all round it (`n` along, set on its skin).
fn marks(p: &mut P, f: &Four, up: f32, n: usize, r: f32, c: u32) {
    for i in 0..n {
        let x = -f.len * 1.15 + (i as f32 + 0.5) / n as f32 * f.len * 2.3;
        for j in 0..7 {
            let a = -0.5 + j as f32 * 0.7 + (i % 2) as f32 * 0.35;
            let q = f.girth * 1.04 - r * 0.55;
            ball(
                p,
                [x, a.cos() * q, f.high + up + a.sin() * q],
                r * (0.85 + 0.3 * ((i * 5 + j * 3) % 4) as f32 / 3.0),
                c,
                M,
            );
        }
    }
}

fn beast(k: usize, pose: usize) -> P {
    let mut v: P = vec![];
    let p = &mut v;
    match KINDS[k] {
        "giraffe" => {
            let f = Four {
                len: 0.42,
                high: 1.42,
                girth: 0.27,
                leg: 0.06,
                neck: (0.42, 1.28),
                neck_r: 0.095,
                head: 0.12,
                muzzle: 0.24,
                coat: 0xe0b878ff,
                under: 0xf0dcb0ff,
                foot: 0xe8d0a0ff,
                tail: 0.5,
            };
            // (a giraffe's back slopes, and it splays to drink)
            let at = four(p, &f, pose);
            const BROWN: u32 = 0x9c5c2cff;
            marks(p, &f, at.up, 6, 0.095, BROWN);
            let from = [f.len * 0.98, 0.0, f.high + at.up + f.girth * 0.35];
            for j in 0..9 {
                let t = 0.08 + j as f32 * 0.1;
                let c = [
                    from[0] + (at.head[0] - from[0]) * t,
                    0.0,
                    from[2] + (at.head[2] - from[2]) * t,
                ];
                let r = f.neck_r * (1.5 - 0.5 * t);
                for q in 0..3 {
                    let a = q as f32 * 2.1 + j as f32;
                    ball(
                        p,
                        [c[0] + a.sin() * r * 0.55, a.cos() * r * 0.72, c[2]],
                        0.055,
                        BROWN,
                        M,
                    );
                }
            }
            ears(p, at.head, 0.12, 0.1, 0xe0b878ff);
            for y in [-0.05f32, 0.05] {
                pr(
                    p,
                    [at.head[0] - 0.02, y, at.head[2] + 0.08],
                    [at.head[0] - 0.04, y, at.head[2] + 0.24],
                    0.022,
                    0.02,
                    0xc89858ff,
                    M,
                );
                ball(
                    p,
                    [at.head[0] - 0.04, y, at.head[2] + 0.25],
                    0.035,
                    0x2c1c14ff,
                    M,
                );
            }
        }
        "zebra" => {
            let f = Four {
                len: 0.36,
                high: 0.8,
                girth: 0.25,
                leg: 0.055,
                neck: (0.3, 0.38),
                neck_r: 0.12,
                head: 0.125,
                muzzle: 0.24,
                coat: 0xf0ece4ff,
                under: 0xe8e0d4ff,
                foot: 0xe0dcd4ff,
                tail: 0.45,
            };
            let at = four(p, &f, pose);
            const INKY: u32 = 0x1c1a1cff;
            for i in 0..8 {
                let x = -f.len * 1.25 + i as f32 / 7.0 * f.len * 2.5;
                for j in 0..11 {
                    let a = -0.55 + j as f32 / 10.0 * (PI + 1.1);
                    let q = f.girth * 1.06 - 0.02;
                    ball(
                        p,
                        [
                            x + (a.sin() - 0.5) * 0.05,
                            a.cos() * q,
                            f.high + at.up + a.sin() * q,
                        ],
                        0.04,
                        INKY,
                        M,
                    );
                }
            }
            let from = [f.len * 0.98, 0.0, f.high + at.up + f.girth * 0.35];
            for j in 0..5 {
                let t = 0.12 + j as f32 * 0.19;
                let c = [
                    from[0] + (at.head[0] - from[0]) * t,
                    0.0,
                    from[2] + (at.head[2] - from[2]) * t,
                ];
                let r = f.neck_r * (1.5 - 0.5 * t);
                for q in 0..5 {
                    let a = q as f32 / 4.0 * PI;
                    ball(
                        p,
                        [c[0] - 0.02, a.cos() * r * 0.96, c[2] + a.sin() * r * 0.3],
                        0.036,
                        INKY,
                        M,
                    );
                }
                // the mane stands up, like a brush
                pr(
                    p,
                    [c[0] - r * 0.7, 0.0, c[2] + r * 0.5],
                    [c[0] - r * 1.4, 0.0, c[2] + r * 1.1],
                    0.04,
                    0.03,
                    INKY,
                    Mat::Hair,
                );
            }
            ears(p, at.head, 0.12, 0.1, 0xe8e4dcff);
            let n = [
                at.head[0] + 0.26,
                0.0,
                at.head[2] - if pose == HEAD_DOWN { 0.2 } else { 0.07 },
            ];
            ball(p, n, 0.075, 0x2c2828ff, M);
        }
        "impala" => {
            let f = Four {
                len: 0.29,
                high: 0.7,
                girth: 0.17,
                leg: 0.035,
                neck: (0.2, 0.34),
                neck_r: 0.07,
                head: 0.085,
                muzzle: 0.16,
                coat: 0xb87444ff,
                under: 0xf4e8d4ff,
                foot: 0xc88858ff,
                tail: 0.2,
            };
            let at = four(p, &f, pose);
            ears(p, at.head, 0.085, 0.1, 0xb87444ff);
            for y in [-1.0f32, 1.0] {
                // lyre-shaped, and ringed
                let horn = arc(9, |t| {
                    [
                        at.head[0] - 0.02 - t * 0.2,
                        y * (0.04 + (t * PI).sin() * 0.13),
                        at.head[2] + 0.06 + t * 0.44,
                    ]
                });
                chain(p, &horn, 0.026, 0.01, 0x3c2c20ff, M);
            }
            ball(p, [-0.44, 0.0, 0.66 + at.up], 0.07, 0xf8f0e0ff, M);
        }
        "lion" | "lioness" => {
            let he = KINDS[k] == "lion";
            let f = Four {
                len: 0.42,
                high: 0.62,
                girth: if he { 0.23 } else { 0.2 },
                leg: 0.07,
                neck: (0.2, 0.14),
                neck_r: 0.13,
                head: 0.155,
                muzzle: 0.16,
                coat: 0xd0a060ff,
                under: 0xe8cc98ff,
                foot: 0xd0a060ff,
                tail: 0.0,
            };
            let at = four(p, &f, pose);
            let tail = arc(8, |t| {
                [
                    -0.6 - t * 0.42,
                    (t * 3.0).sin() * 0.06,
                    0.66 + at.up.max(-0.42) - (t * PI).sin() * 0.26 + t * 0.1,
                ]
            });
            chain(p, &tail, 0.035, 0.026, 0xd0a060ff, M);
            ball(p, tail[7], 0.06, 0x4c3020ff, Mat::Hair);
            for y in [-0.13f32, 0.13] {
                ball(
                    p,
                    [at.head[0] - 0.04, y, at.head[2] + 0.13],
                    0.055,
                    0xb88850ff,
                    M,
                );
            }
            ball(
                p,
                [
                    at.head[0] + 0.3,
                    0.0,
                    at.head[2] + if pose == HEAD_DOWN { -0.06 } else { 0.0 },
                ],
                0.04,
                0x3c2420ff,
                M,
            );
            if he {
                for j in 0..22 {
                    let a = j as f32 / 11.0 * TAU;
                    let (r, back) = if j < 11 { (0.18, 0.04) } else { (0.23, 0.17) };
                    let c = [0x7c4420ff, 0x5c3018ff, 0x945828ff][j % 3];
                    ball(
                        p,
                        [
                            at.head[0] - back,
                            a.cos() * r,
                            at.head[2] - 0.03 + a.sin() * r,
                        ],
                        0.11,
                        c,
                        Mat::Hair,
                    );
                }
                ball(
                    p,
                    [at.head[0] - 0.12, 0.0, at.head[2] - 0.2],
                    0.16,
                    0x5c3018ff,
                    Mat::Hair,
                );
            }
        }
        "hippo" => {
            let f = Four {
                len: 0.5,
                high: 0.6,
                girth: 0.4,
                leg: 0.12,
                neck: (0.3, 0.02),
                neck_r: 0.26,
                head: 0.25,
                muzzle: 0.32,
                coat: 0x8c7480ff,
                under: 0xc09498ff,
                foot: 0x7c6470ff,
                tail: 0.2,
            };
            let at = four(p, &f, pose);
            let n = [
                at.head[0] + 0.34,
                0.0,
                at.head[2] - if pose == HEAD_DOWN { 0.26 } else { 0.1 },
            ];
            pr(
                p,
                [n[0], -0.1, n[2]],
                [n[0], 0.1, n[2]],
                0.19,
                0.19,
                0x9c808cff,
                M,
            );
            for y in [-0.17f32, 0.17] {
                ball(
                    p,
                    [at.head[0] - 0.08, y, at.head[2] + 0.24],
                    0.06,
                    0xa8808cff,
                    M,
                );
                ball(p, [n[0] + 0.1, y * 0.6, n[2] + 0.16], 0.04, 0x4c3c44ff, M);
            }
        }
        "crocodile" => {
            let low = if pose >= LYING { 0.1 } else { 0.17 };
            let sway = if pose < 4 {
                (pose as f32 / 4.0 * TAU).sin()
            } else {
                0.3
            };
            let c = [0x4c5c38ff, 0x5c6c40ff, 0x3c4c30ff];
            let spine = arc(15, |t| {
                let x = 0.95 - t * 2.1;
                [x, sway * 0.16 * (t * 4.0 + 0.6).sin() * t, low]
            });
            for (j, q) in spine.iter().enumerate() {
                let t = j as f32 / 14.0;
                let r = if t < 0.3 {
                    0.09 + t * 0.22
                } else if t < 0.6 {
                    0.2
                } else {
                    0.2 * (1.0 - (t - 0.6) * 2.1)
                }
                .max(0.03);
                pr(p, *q, [q[0] - 0.12, q[1], q[2]], r, r, c[j % 3], M);
                for y in [-0.45f32, 0.0, 0.45] {
                    ball(p, [q[0], q[1] + y * r, q[2] + r * 0.86], 0.035, c[2], S);
                }
            }
            for y in [-0.07f32, 0.07] {
                ball(p, [0.62, y, low + 0.13], 0.045, 0x74844cff, M);
                ball(
                    p,
                    [0.65, y * 1.1, low + 0.15],
                    0.02,
                    0xe8c840ff,
                    Mat::Detail,
                );
                for j in 0..5 {
                    ball(
                        p,
                        [0.76 + j as f32 * 0.06, y * 1.2, low - 0.02],
                        0.018,
                        0xf0e8d0ff,
                        Mat::Bone,
                    );
                }
            }
            for (n, (x, y)) in [(0.35f32, -1.0f32), (0.35, 1.0), (-0.3, -1.0), (-0.3, 1.0)]
                .into_iter()
                .enumerate()
            {
                let s = if n % 3 == 0 { sway } else { -sway } * 0.1;
                pr(
                    p,
                    [x, y * 0.16, low],
                    [x + s, y * 0.36, 0.05],
                    0.07,
                    0.05,
                    c[1],
                    M,
                );
                pr(
                    p,
                    [x + s, y * 0.36, 0.05],
                    [x + s + 0.1, y * 0.4, 0.02],
                    0.05,
                    0.03,
                    c[2],
                    M,
                );
            }
        }
        "flamingo" => {
            const PINK: [u32; 3] = [0xf09090ff, 0xf8b0a8ff, 0xe86c74ff];
            let flying = pose >= LYING;
            let ph = pose as f32 / 4.0 * TAU;
            let z = if flying { 0.7 } else { 0.72 };
            pr(
                p,
                [-0.2, 0.0, z],
                [0.14, 0.0, z + 0.03],
                0.12,
                0.15,
                PINK[0],
                M,
            );
            pr(
                p,
                [-0.24, 0.0, z],
                [-0.4, 0.0, z - 0.05],
                0.09,
                0.03,
                PINK[1],
                M,
            );
            let neck = if flying {
                arc(10, |t| {
                    [0.14 + t * 0.52, 0.0, z + 0.06 + (t * 3.0).sin() * 0.03]
                })
            } else if pose == HEAD_DOWN {
                arc(12, |t| {
                    [
                        0.16 + (t * PI).sin() * 0.24 + t * 0.06,
                        0.0,
                        z + 0.06 - t * 0.62 + (t * PI).sin() * 0.16,
                    ]
                })
            } else {
                arc(12, |t| {
                    [
                        0.16 + (t * TAU).sin() * 0.11 + t * 0.07,
                        0.0,
                        z + 0.04 + t * 0.56,
                    ]
                })
            };
            chain(p, &neck, 0.05, 0.034, PINK[1], M);
            let h = neck[neck.len() - 1];
            ball(p, h, 0.06, PINK[1], M);
            let d = if pose == HEAD_DOWN {
                [-0.06, -0.08]
            } else {
                [0.12, -0.06]
            };
            pr(
                p,
                h,
                [h[0] + d[0] * 0.7, 0.0, h[2] + d[1] * 0.4],
                0.04,
                0.032,
                0xf4e0d0ff,
                M,
            );
            pr(
                p,
                [h[0] + d[0] * 0.7, 0.0, h[2] + d[1] * 0.4],
                [h[0] + d[0], 0.0, h[2] + d[1]],
                0.034,
                0.014,
                0x201c20ff,
                M,
            );
            for y in [-1.0f32, 1.0] {
                if flying {
                    let lift = if pose == LYING { 0.34 } else { -0.22 };
                    for j in 0..6 {
                        let t = j as f32 / 5.0;
                        let from = [0.1 - t * 0.14, y * (0.1 + t * 0.62), z + 0.06 + lift * t];
                        let c = if t > 0.55 { 0x241c20ff } else { PINK[2] };
                        pr(
                            p,
                            from,
                            [from[0] - 0.26 + t * 0.06, from[1], from[2] - 0.02],
                            0.065,
                            0.03,
                            c,
                            M,
                        );
                    }
                    pr(
                        p,
                        [-0.24, y * 0.03, z - 0.04],
                        [-0.82, y * 0.04, z - 0.03],
                        0.018,
                        0.014,
                        0xe07078ff,
                        M,
                    );
                    continue;
                }
                pr(
                    p,
                    [-0.12, y * 0.1, z + 0.04],
                    [0.08, y * 0.12, z + 0.02],
                    0.07,
                    0.09,
                    PINK[2],
                    M,
                );
                let s = if pose < 4 {
                    (ph + if y > 0.0 { 0.0 } else { PI }).sin() * 0.12
                } else {
                    0.0
                };
                let up = if pose >= 4 && y > 0.0 { 0.3 } else { 0.0 };
                pr(
                    p,
                    [0.0, y * 0.05, z - 0.08],
                    [s * 0.4 - 0.03, y * 0.05, 0.36],
                    0.02,
                    0.016,
                    0xe07078ff,
                    M,
                );
                pr(
                    p,
                    [s * 0.4 - 0.03, y * 0.05, 0.36],
                    [s + up * 0.6, y * 0.05, 0.02 + up],
                    0.016,
                    0.014,
                    0xe07078ff,
                    M,
                );
            }
            if flying {
                // (it keeps its height in its picture)
                ball(p, [0.0, 0.0, 0.0], 0.004, PINK[0], M);
            }
        }
        "rhino" => {
            let f = Four {
                len: 0.55,
                high: 0.78,
                girth: 0.38,
                leg: 0.115,
                neck: (0.3, -0.08),
                neck_r: 0.23,
                head: 0.19,
                muzzle: 0.34,
                coat: 0x8c8880ff,
                under: 0x9c968cff,
                foot: 0x7c7870ff,
                tail: 0.35,
            };
            let at = four(p, &f, pose);
            ears(p, at.head, 0.19, 0.1, 0x8c8880ff);
            let dip = if pose == HEAD_DOWN { 0.24 } else { 0.06 };
            for (x, l) in [(0.4f32, 0.36f32), (0.2, 0.18)] {
                let b = [at.head[0] + x, 0.0, at.head[2] + 0.1 - dip * x * 2.0];
                pr(
                    p,
                    b,
                    [b[0] + l * 0.34, 0.0, b[2] + l],
                    0.07,
                    0.012,
                    0xc8bca0ff,
                    Mat::Bone,
                );
            }
            // the folds of its armour
            for x in [-0.34f32, 0.3] {
                for j in 0..9 {
                    let a = j as f32 / 8.0 * PI;
                    ball(
                        p,
                        [x, a.cos() * 0.39, 0.78 + at.up + a.sin() * 0.39],
                        0.035,
                        0x6c6860ff,
                        M,
                    );
                }
            }
        }
        "buffalo" => {
            let f = Four {
                len: 0.46,
                high: 0.82,
                girth: 0.33,
                leg: 0.08,
                neck: (0.28, 0.02),
                neck_r: 0.2,
                head: 0.17,
                muzzle: 0.26,
                coat: 0x40342eff,
                under: 0x342a26ff,
                foot: 0x342a26ff,
                tail: 0.5,
            };
            let at = four(p, &f, pose);
            for y in [-1.0f32, 1.0] {
                ball(
                    p,
                    [at.head[0] + 0.02, y * 0.08, at.head[2] + 0.15],
                    0.1,
                    0x8c8070ff,
                    Mat::Bone,
                );
                let horn = arc(9, |t| {
                    [
                        at.head[0],
                        y * (0.12 + (t * 2.3).sin() * 0.32),
                        at.head[2] + 0.16 - (t * PI).sin() * 0.14 + t * t * 0.24,
                    ]
                });
                chain(p, &horn, 0.07, 0.016, 0x74685cff, Mat::Bone);
                pr(
                    p,
                    [at.head[0] - 0.06, y * 0.16, at.head[2] + 0.02],
                    [at.head[0] - 0.12, y * 0.36, at.head[2] - 0.06],
                    0.05,
                    0.03,
                    0x40342eff,
                    M,
                );
            }
        }
        "tembo" => {
            let f = Four {
                len: 0.62,
                high: 1.32,
                girth: 0.52,
                leg: 0.15,
                neck: (0.34, 0.2),
                neck_r: 0.3,
                head: 0.33,
                muzzle: 0.12,
                coat: 0x8c8480ff,
                under: 0x7c7470ff,
                foot: 0x7c7470ff,
                tail: 0.7,
            };
            let at = four(p, &f, if pose == HEAD_DOWN { 4 } else { pose });
            let h = at.head;
            let flap = if pose < 4 {
                (pose as f32 / 4.0 * TAU).sin() * 0.1
            } else {
                0.0
            };
            for y in [-1.0f32, 1.0] {
                // ears the shape of the land itself
                for (dx, dy, dz, r) in [
                    (-0.1f32, 0.36f32, 0.12f32, 0.22f32),
                    (-0.2, 0.5, 0.0, 0.22),
                    (-0.16, 0.44, -0.2, 0.18),
                    (-0.12, 0.38, -0.36, 0.1),
                ] {
                    let q = [h[0] + dx - flap, y * dy, h[2] + dz];
                    pr(
                        p,
                        q,
                        [q[0] - 0.05, q[1] + y * 0.04, q[2]],
                        r,
                        r * 0.9,
                        0x7c7470ff,
                        M,
                    );
                }
                let tusk = arc(7, |t| {
                    [
                        h[0] + 0.24 + t * 0.42,
                        y * (0.14 + t * 0.03),
                        h[2] - 0.22 - (t * 2.4).sin() * 0.16 + t * t * 0.16,
                    ]
                });
                chain(p, &tusk, 0.05, 0.015, 0xf4ecd8ff, Mat::Bone);
            }
            let trunk = if pose == HEAD_DOWN {
                arc(12, |t| {
                    [
                        h[0] + 0.28 + (t * PI).sin() * 0.12,
                        0.0,
                        h[2] - 0.05 - t * (h[2] - 0.05),
                    ]
                })
            } else {
                arc(12, |t| {
                    [
                        h[0] + 0.28 + (t * 2.6).sin() * 0.12,
                        flap * t,
                        h[2] - 0.05 - t * (h[2] * 0.76) + (t - 0.6).max(0.0).powi(2) * 0.6,
                    ]
                })
            };
            chain(p, &trunk, 0.15, 0.055, 0x8c8480ff, M);
        }
        "marchbear" | "mammoth" | "bonehound" => super::march::beast(p, KINDS[k], pose),
        _ => {
            // the gorilla: on his knuckles, silver down his back
            let lying = pose >= LYING;
            let ph = if pose < 4 {
                pose as f32 / 4.0 * TAU
            } else {
                0.0
            };
            let low = if lying { -0.18 } else { 0.0 };
            // (the Bonemarch's is of the marsh, and has it all over him)
            let mire = KINDS[k] == "mireape";
            let fur: [u32; 3] = if mire {
                [0x3c4434ff, 0x4c5038ff, 0x2c3028ff]
            } else {
                [0x2c2a2eff, 0x343236ff, 0x242226ff]
            };
            pr(
                p,
                [-0.26, 0.0, 0.5 + low],
                [0.22, 0.0, 0.78 + low],
                0.27,
                0.36,
                fur[0],
                Mat::Hair,
            );
            for j in 0..6 {
                let t = j as f32 / 5.0;
                ball(
                    p,
                    [-0.34 + t * 0.4, 0.0, 0.7 + t * 0.26 + low],
                    0.17,
                    if mire { 0x5c6c3cff } else { 0x9c9ca0ff },
                    Mat::Hair,
                );
            }
            for y in [-1.0f32, 1.0] {
                let s = if pose < 4 {
                    (ph + if y > 0.0 { 0.0 } else { PI }).sin() * 0.16
                } else {
                    0.0
                };
                pr(
                    p,
                    [0.24, y * 0.32, 0.8 + low],
                    [0.38 + s, y * 0.42, 0.4],
                    0.15,
                    0.11,
                    fur[1],
                    Mat::Hair,
                );
                pr(
                    p,
                    [0.38 + s, y * 0.42, 0.4],
                    [0.42 + s, y * 0.36, 0.07],
                    0.11,
                    0.09,
                    fur[1],
                    Mat::Hair,
                );
                pr(
                    p,
                    [-0.28, y * 0.2, 0.4 + low],
                    [-0.2 - s, y * 0.28, 0.08],
                    0.15,
                    0.09,
                    fur[2],
                    Mat::Hair,
                );
            }
            let h = [0.46, 0.0, if pose == HEAD_DOWN { 0.72 } else { 0.98 } + low];
            ball(p, h, 0.18, fur[0], Mat::Hair);
            ball(p, [h[0] - 0.08, 0.0, h[2] + 0.15], 0.13, fur[2], Mat::Hair);
            let face = if mire { 0x9c5c48ff } else { 0x4c4444ff };
            ball(p, [h[0] + 0.12, 0.0, h[2] - 0.04], 0.11, face, M);
            if mire {
                for y in [-0.06f32, 0.06] {
                    let a = [h[0] + 0.2, y, h[2] - 0.12];
                    pr(
                        p,
                        a,
                        [a[0] + 0.03, y * 1.5, a[2] + 0.12],
                        0.025,
                        0.008,
                        0xe8dcc0ff,
                        Mat::Bone,
                    );
                }
            }
            for y in [-0.06f32, 0.06] {
                ball(p, [h[0] + 0.19, y, h[2] + 0.02], 0.022, EYE, Mat::Detail);
                ball(
                    p,
                    [h[0] + 0.22, y * 0.6, h[2] - 0.05],
                    0.018,
                    EYE,
                    Mat::Detail,
                );
            }
        }
    }
    v
}

fn thatch(p: &mut P, z: f32, r: f32, tall: f32) {
    for n in 0..5 {
        let t = n as f32 / 5.0;
        let m = 20 - n * 3;
        for j in 0..m {
            let a = (j as f32 + n as f32 * 0.5) / m as f32 * TAU;
            let (r0, r1) = (r * (1.0 - t * 0.92), r * (1.0 - t * 0.92 - 0.24).max(0.02));
            let c = [0xc8a458ff, 0xb08c48ff, 0xd8b868ff][(j + n) % 3];
            pr(
                p,
                [a.cos() * r1, a.sin() * r1, z + tall * (t + 0.26)],
                [a.cos() * r0, a.sin() * r0, z + tall * t],
                0.06,
                0.07,
                c,
                Mat::Hair,
            );
        }
    }
    ball(p, [0.0, 0.0, z + tall * 1.06], 0.08, 0x8c6c38ff, Mat::Hair);
}

const GRANITE: [u32; 4] = [0xa89c8cff, 0x98907fff, 0xb4a898ff, 0x8c8474ff];

fn thing(k: usize) -> (P, B) {
    let (mut pv, mut bv): (P, B) = (vec![], vec![]);
    let (p, b) = (&mut pv, &mut bv);
    match k {
        // a tile of the great enclosure: no mortar, and a chevron near the top
        V_STONES => {
            for r in 0..9 {
                let z = 0.08 + r as f32 * 0.165;
                for j in 0..5 {
                    let y =
                        -0.7072 + (j as f32 + 0.5) * 0.283 + if r % 2 == 0 { 0.05 } else { -0.05 };
                    let y = y.clamp(-0.6, 0.6);
                    if r == 7 {
                        pr(
                            p,
                            [0.18, y - 0.1, z - 0.06],
                            [0.18, y, z + 0.06],
                            0.045,
                            0.045,
                            0x5c5448ff,
                            S,
                        );
                        pr(
                            p,
                            [0.18, y, z + 0.06],
                            [0.18, y + 0.1, z - 0.06],
                            0.045,
                            0.045,
                            0x5c5448ff,
                            S,
                        );
                    }
                    let d = 0.2 - r as f32 * 0.008;
                    bx(
                        b,
                        [0.0, y, z],
                        [d, 0.136, 0.078],
                        0.0,
                        GRANITE[(r * 3 + j) % 4],
                        S,
                    );
                }
            }
        }
        V_BIRD => {
            pr(
                p,
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.3],
                0.13,
                0.09,
                0x74806cff,
                S,
            );
            for z in [0.3f32, 0.5, 0.7] {
                pr(
                    p,
                    [0.1, -0.06, z],
                    [0.1, 0.06, z + 0.08],
                    0.03,
                    0.03,
                    0x5c6858ff,
                    S,
                );
            }
            pr(
                p,
                [-0.1, 0.0, 1.42],
                [0.08, 0.0, 1.62],
                0.13,
                0.15,
                0x84907cff,
                S,
            );
            pr(
                p,
                [-0.1, 0.0, 1.42],
                [-0.3, 0.0, 1.24],
                0.1,
                0.05,
                0x74806cff,
                S,
            );
            ball(p, [0.12, 0.0, 1.82], 0.11, 0x84907cff, S);
            pr(
                p,
                [0.18, 0.0, 1.84],
                [0.34, 0.0, 1.74],
                0.06,
                0.02,
                0x5c6858ff,
                S,
            );
            for y in [-0.09f32, 0.09] {
                ball(p, [0.17, y, 1.86], 0.025, EYE, Mat::Detail);
                pr(
                    p,
                    [0.0, y * 1.5, 1.6],
                    [-0.2, y * 1.3, 1.36],
                    0.06,
                    0.04,
                    0x5c6858ff,
                    S,
                );
            }
        }
        V_DUGOUT => {
            for y in [-1.0f32, 1.0] {
                for q in 0..3 {
                    let z = 0.08 + q as f32 * 0.09;
                    let hull = arc(12, |t| {
                        let u = t * 2.0 - 1.0;
                        [
                            u * 1.3,
                            y * (0.1 + 0.08 * q as f32) * (1.0 - u * u).max(0.0).sqrt() * 1.3,
                            z + u * u * 0.16,
                        ]
                    });
                    chain(
                        p,
                        &hull,
                        0.06,
                        0.06,
                        [0x6c4c30ff, 0x5c4028ff, 0x7c5838ff][q],
                        W,
                    );
                }
            }
            for x in [-0.5f32, 0.3] {
                pr(
                    p,
                    [x, -0.26, 0.24],
                    [x, 0.26, 0.24],
                    0.05,
                    0.05,
                    0x8c6840ff,
                    W,
                );
            }
            pr(
                p,
                [-0.9, 0.1, 0.3],
                [0.6, -0.12, 0.42],
                0.025,
                0.025,
                0xa88458ff,
                W,
            );
            ball(p, [-0.1, 0.0, 0.2], 0.12, 0xb8b0a0ff, M);
            ball(p, [0.06, 0.08, 0.2], 0.09, 0x90a0a8ff, M);
        }
        V_BASKETS => {
            for (n, (x, y, r)) in [
                (-0.2f32, -0.34f32, 0.26f32),
                (0.1, 0.14, 0.3),
                (-0.3, 0.44, 0.2),
            ]
            .into_iter()
            .enumerate()
            {
                for q in 0..5 {
                    let z = 0.06 + q as f32 * r * 0.3;
                    let c = [0xc89c58ff, 0x8c5830ff][(q + n) % 2];
                    for m in 0..12 {
                        let a = m as f32 / 12.0 * TAU;
                        let d = r * (0.8 + 0.07 * q as f32);
                        ball(p, [x + a.cos() * d, y + a.sin() * d, z], r * 0.24, c, M);
                    }
                }
                for q in 0..7 {
                    let a = q as f32 * 2.4;
                    let d = r * 0.75 * (q as f32 / 7.0).sqrt();
                    ball(
                        p,
                        [x + a.cos() * d, y + a.sin() * d, r * 1.4],
                        r * 0.34,
                        [0xc8482cff, 0xe8c048ff, 0x6c8c3cff][n],
                        M,
                    );
                }
            }
        }
        V_FISHMAT => {
            bx(
                b,
                [0.0, 0.0, 0.02],
                [0.52, 0.66, 0.02],
                0.0,
                0xc8a868ff,
                Mat::Cloth,
            );
            for j in 0..15 {
                let (x, y) = (-0.36 + (j % 3) as f32 * 0.34, -0.52 + (j / 3) as f32 * 0.26);
                let c = [0xa8b4b8ff, 0x90a0a8ff, 0xc0c4c0ff][j % 3];
                pr(
                    p,
                    [x - 0.08, y, 0.07],
                    [x + 0.08, y, 0.07],
                    0.05,
                    0.045,
                    c,
                    Mat::Metal,
                );
                pr(
                    p,
                    [x - 0.1, y, 0.07],
                    [x - 0.17, y, 0.07],
                    0.02,
                    0.05,
                    c,
                    Mat::Metal,
                );
            }
        }
        V_TERMITES => {
            for (x, y, h, r) in [
                (0.0f32, 0.0f32, 1.5f32, 0.3f32),
                (0.22, 0.2, 0.9, 0.2),
                (-0.2, 0.18, 1.1, 0.2),
                (0.1, -0.26, 0.7, 0.2),
            ] {
                for j in 0..8 {
                    let t = j as f32 / 7.0;
                    let c = [0xa85c38ff, 0x984e30ff, 0xb46844ff][j % 3];
                    ball(
                        p,
                        [x + (t * 7.0).sin() * 0.05, y, t * h],
                        r * (1.0 - t * 0.72),
                        c,
                        S,
                    );
                }
            }
        }
        V_REEDS | V_TALLGRASS => {
            let reeds = k == V_REEDS;
            for j in 0..26 {
                let a = j as f32 * 2.4;
                let r = 0.5 * (j as f32 / 26.0).sqrt();
                let h = if reeds { 1.0 } else { 0.62 } + 0.3 * ((j * 7 % 5) as f32 / 4.0);
                let foot = [a.cos() * r, a.sin() * r, 0.0];
                let tip = [foot[0] * 1.3 + 0.06, foot[1] * 1.3, h];
                let c = if reeds {
                    [0x5c7c38ff, 0x74943cff, 0x4c6c34ff]
                } else {
                    [0xc8a858ff, 0xd8bc6cff, 0xb09448ff]
                }[j % 3];
                pr(p, foot, tip, 0.026, 0.012, c, Mat::Leaf);
                if reeds && j % 4 == 0 {
                    pr(
                        p,
                        [tip[0], tip[1], h - 0.04],
                        [tip[0], tip[1], h + 0.16],
                        0.045,
                        0.04,
                        0x6c4424ff,
                        M,
                    );
                }
            }
        }
        V_PAPYRUS => {
            for j in 0..9 {
                let a = j as f32 * 2.4;
                let r = 0.36 * (j as f32 / 9.0).sqrt();
                let h = 1.3 + (j * 5 % 4) as f32 * 0.16;
                let top = [a.cos() * r * 1.6, a.sin() * r * 1.6, h];
                pr(
                    p,
                    [a.cos() * r, a.sin() * r, 0.0],
                    top,
                    0.03,
                    0.022,
                    0x5c8438ff,
                    Mat::Leaf,
                );
                for q in 0..12 {
                    let b = q as f32 / 12.0 * TAU;
                    pr(
                        p,
                        top,
                        [
                            top[0] + b.cos() * 0.24,
                            top[1] + b.sin() * 0.24,
                            h + 0.06 + 0.1 * (q % 3) as f32,
                        ],
                        0.012,
                        0.01,
                        0x8cb04cff,
                        Mat::Leaf,
                    );
                }
            }
        }
        V_ALOE => {
            for j in 0..16 {
                let a = j as f32 * 2.4;
                let l = 0.5 - j as f32 * 0.018;
                pr(
                    p,
                    [a.cos() * 0.06, a.sin() * 0.06, 0.08],
                    [a.cos() * l, a.sin() * l, 0.24 + j as f32 * 0.024],
                    0.075,
                    0.014,
                    [0x5c8c6cff, 0x74a480ff][j % 2],
                    Mat::Leaf,
                );
            }
            for (x, y, h) in [(0.0f32, 0.0f32, 1.1f32), (0.1, 0.12, 0.86)] {
                pr(
                    p,
                    [0.0, 0.0, 0.2],
                    [x, y, h - 0.3],
                    0.025,
                    0.02,
                    0x8c6c44ff,
                    M,
                );
                for q in 0..6 {
                    ball(
                        p,
                        [x, y, h - 0.32 + q as f32 * 0.07],
                        0.07 - q as f32 * 0.008,
                        [0xe84c28ff, 0xf07838ff][q % 2],
                        M,
                    );
                }
            }
        }
        V_POTS => {
            for (x, y, r) in [
                (0.0f32, -0.32f32, 0.24f32),
                (0.1, 0.2, 0.28),
                (-0.28, 0.0, 0.18),
                (-0.2, 0.44, 0.16),
            ] {
                ball(p, [x, y, r * 0.9], r, 0xa05c38ff, M);
                pr(
                    p,
                    [x, y, r * 1.6],
                    [x, y, r * 2.0],
                    r * 0.42,
                    r * 0.55,
                    0x8c4c2cff,
                    M,
                );
                for q in 0..8 {
                    let a = q as f32 / 8.0 * TAU;
                    ball(
                        p,
                        [x + a.cos() * r * 0.96, y + a.sin() * r * 0.96, r * 1.05],
                        r * 0.14,
                        0x3c2820ff,
                        M,
                    );
                }
            }
        }
        V_THORNS => {
            for j in 0..34 {
                let y = -0.7 + j as f32 / 33.0 * 1.4;
                let s = [-1.0f32, 1.0][j % 2];
                let lean = 0.2 + 0.2 * ((j * 5 % 7) as f32 / 6.0);
                pr(
                    p,
                    [-0.14 * s, y, 0.0],
                    [
                        lean * s,
                        y + 0.16 * s,
                        0.5 + 0.3 * ((j * 3 % 5) as f32 / 4.0),
                    ],
                    0.028,
                    0.01,
                    [0x7c6448ff, 0x94785cff, 0x5c4834ff][j % 3],
                    W,
                );
            }
            for y in [-0.6f32, 0.0, 0.6] {
                pr(p, [0.0, y, 0.0], [0.0, y, 0.86], 0.05, 0.04, 0x5c4834ff, W);
            }
        }
        V_MASK => {
            pr(
                p,
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                0.07,
                0.06,
                0x5c4028ff,
                W,
            );
            pr(
                p,
                [0.04, 0.0, 1.0],
                [0.04, 0.0, 1.72],
                0.2,
                0.26,
                0x6c4024ff,
                W,
            );
            for j in 0..9 {
                let a = j as f32 / 8.0 * PI;
                pr(
                    p,
                    [0.0, a.cos() * 0.22, 1.7 + a.sin() * 0.14],
                    [-0.04, a.cos() * 0.46, 1.76 + a.sin() * 0.42],
                    0.04,
                    0.02,
                    [0xe8dcc0ff, 0xc83c28ff, 0x2c2420ff][j % 3],
                    M,
                );
            }
            for y in [-0.1f32, 0.1] {
                pr(
                    p,
                    [0.24, y - 0.05, 1.56],
                    [0.24, y + 0.05, 1.56],
                    0.03,
                    0.03,
                    0xf4ecd8ff,
                    M,
                );
                pr(
                    p,
                    [0.22, y * 1.5, 1.42],
                    [0.2, y * 1.2, 1.16],
                    0.024,
                    0.024,
                    0xe0a838ff,
                    M,
                );
            }
            pr(
                p,
                [0.24, 0.0, 1.58],
                [0.28, 0.0, 1.32],
                0.035,
                0.05,
                0x7c4c2cff,
                W,
            );
            pr(
                p,
                [0.22, -0.07, 1.16],
                [0.22, 0.07, 1.16],
                0.045,
                0.045,
                0x1c1410ff,
                M,
            );
        }
        // a store for grain, up on stones, out of the way of the ants
        V_GRANARY => {
            for j in 0..5 {
                let a = j as f32 / 5.0 * TAU;
                ball(
                    p,
                    [a.cos() * 0.34, a.sin() * 0.34, 0.12],
                    0.13,
                    GRANITE[j % 4],
                    S,
                );
            }
            pr(
                p,
                [0.0, 0.0, 0.34],
                [0.0, 0.0, 0.9],
                0.44,
                0.47,
                0xb07848ff,
                M,
            );
            for q in 0..3 {
                for j in 0..14 {
                    let a = j as f32 / 14.0 * TAU;
                    ball(
                        p,
                        [a.cos() * 0.47, a.sin() * 0.47, 0.4 + q as f32 * 0.22],
                        0.05,
                        0x8c5c38ff,
                        M,
                    );
                }
            }
            bx(b, [0.46, 0.0, 0.72], [0.03, 0.12, 0.13], 0.0, 0x3c2820ff, W);
            thatch(p, 1.02, 0.66, 0.62);
        }
        V_LILIES => {
            for j in 0..7 {
                let a = j as f32 * 2.4;
                let r = 0.52 * (j as f32 / 7.0).sqrt();
                let (x, y) = (a.cos() * r, a.sin() * r);
                for q in 0..3 {
                    bx(
                        b,
                        [x, y, 0.015],
                        [0.17, 0.09, 0.012],
                        q as f32 * PI / 3.0,
                        [0x4c7c3cff, 0x5c8c44ff][j % 2],
                        Mat::Leaf,
                    );
                }
                if j % 3 == 0 {
                    for q in 0..7 {
                        let b = q as f32 / 7.0 * TAU;
                        pr(
                            p,
                            [x, y, 0.05],
                            [x + b.cos() * 0.1, y + b.sin() * 0.1, 0.16],
                            0.035,
                            0.014,
                            0xc0a0e8ff,
                            M,
                        );
                    }
                    ball(p, [x, y, 0.1], 0.03, 0xf0d050ff, M);
                }
            }
        }
        // cloth on a loom, in bands
        _ => {
            for y in [-0.6f32, 0.6] {
                pr(p, [0.0, y, 0.0], [0.0, y, 1.3], 0.045, 0.04, 0x6c4c30ff, W);
            }
            for z in [0.2f32, 1.26] {
                pr(
                    p,
                    [0.0, -0.66, z],
                    [0.0, 0.66, z],
                    0.035,
                    0.035,
                    0x7c5838ff,
                    W,
                );
            }
            for j in 0..9 {
                let z = 0.28 + j as f32 * 0.11;
                let c = [0xe0a030ff, 0x2c6c44ff, 0xb83428ff, 0x241c1cff][j % 4];
                bx(b, [0.02, 0.0, z], [0.02, 0.5, 0.055], 0.0, c, Mat::Cloth);
                for q in 0..4 {
                    let y = -0.36 + q as f32 * 0.24;
                    bx(
                        b,
                        [0.045, y, z],
                        [0.01, 0.05, 0.03],
                        0.0,
                        [0xe0a030ff, 0x2c6c44ff, 0xb83428ff, 0x241c1cff][(j + q + 1) % 4],
                        Mat::Cloth,
                    );
                }
            }
        }
    }
    (pv, bv)
}

fn small(k: usize) -> (P, B) {
    let (kind, pose) = (k / POSES, k % POSES);
    if KINDS[kind].is_empty() {
        return if k < V_THINGS + 16 {
            thing(k)
        } else {
            (vec![], vec![])
        };
    }
    // (a flamingo's two last pictures are its wings, up and down)
    let bird = KINDS[kind] == "flamingo";
    let (pose, behind) = match pose {
        4..=7 => (pose - 4, true),
        9 => (HEAD_DOWN, true),
        11 if !bird => (LYING, true),
        _ => (pose, false),
    };
    let mut p = beast(kind, pose);
    if behind {
        for q in &mut p {
            for v in [&mut q.a, &mut q.b] {
                v[0] = -v[0];
                v[1] = -v[1];
            }
        }
    }
    (p, vec![])
}

fn great(k: usize) -> (P, B) {
    let (mut p, mut b): (P, B) = (vec![], vec![]);
    match k {
        VG_RIB..N_WILDS_GREAT => super::march::great(k - VG_RIB, &mut p, &mut b),
        // the tree that was planted upside down
        VG_BAOBAB => {
            const BARK: [u32; 3] = [0x9c8878ff, 0x8c7868ff, 0xac9888ff];
            for j in 0..11 {
                let a = j as f32 / 11.0 * TAU;
                pr(
                    &mut p,
                    [a.cos() * 0.78, a.sin() * 0.78, 0.0],
                    [a.cos() * 0.5, a.sin() * 0.5, 2.3],
                    0.4,
                    0.34,
                    BARK[j % 3],
                    W,
                );
                pr(
                    &mut p,
                    [a.cos() * 0.9, a.sin() * 0.9, 0.06],
                    [a.cos() * 1.3, a.sin() * 1.3, 0.0],
                    0.2,
                    0.08,
                    BARK[1],
                    W,
                );
            }
            pr(
                &mut p,
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 2.5],
                0.8,
                0.62,
                BARK[0],
                W,
            );
            for j in 0..13 {
                let a = j as f32 * 2.4;
                let up = 0.7 + (j * 5 % 4) as f32 * 0.22;
                let from = [a.cos() * 0.4, a.sin() * 0.4, 2.4];
                let mid = [a.cos() * 1.1, a.sin() * 1.1, 2.6 + up * 0.5];
                let tip = [a.cos() * 1.75, a.sin() * 1.75, 2.8 + up];
                pr(&mut p, from, mid, 0.24, 0.12, BARK[j % 3], W);
                pr(&mut p, mid, tip, 0.12, 0.04, BARK[j % 3], W);
                for q in 0..4 {
                    let c = a + (q as f32 - 1.5) * 0.4;
                    let t = [
                        tip[0] + c.cos() * 0.4,
                        tip[1] + c.sin() * 0.4,
                        tip[2] + 0.16 + 0.1 * q as f32,
                    ];
                    pr(&mut p, tip, t, 0.04, 0.015, BARK[1], W);
                    ball(
                        &mut p,
                        t,
                        0.2,
                        [0x6c8c3cff, 0x84a04cff, 0x5c7c34ff][(j + q) % 3],
                        Mat::Leaf,
                    );
                }
            }
        }
        // flat-topped thorn trees
        VG_ACACIA | 2 => {
            let s = if k == VG_ACACIA { 1.0f32 } else { -1.0 };
            let h = if k == VG_ACACIA { 2.3 } else { 1.8 };
            pr(
                &mut p,
                [0.0, 0.0, 0.0],
                [0.12 * s, 0.05, h * 0.5],
                0.15,
                0.1,
                0x6c5038ff,
                W,
            );
            for j in 0..11 {
                let a = j as f32 * 2.4;
                let r = 1.45 * (j as f32 / 11.0).sqrt();
                let tip = [
                    0.12 * s + a.cos() * r,
                    a.sin() * r,
                    h + 0.05 * (j % 2) as f32,
                ];
                pr(
                    &mut p,
                    [0.12 * s, 0.05, h * 0.48],
                    tip,
                    0.06,
                    0.022,
                    0x74583cff,
                    W,
                );
            }
            // a table of leaves, thin as a cloth, and another over it
            for (n, wide, up) in [(150, 1.75f32, 0.06f32), (60, 1.05, 0.26)] {
                for j in 0..n {
                    let a = j as f32 * 2.4;
                    let r = wide * (j as f32 / n as f32).sqrt();
                    let c = [0x74883cff, 0x8c9c48ff, 0x5c7034ff, 0x809040ff][(j * 7) % 4];
                    let at = [
                        0.12 * s + a.cos() * r,
                        a.sin() * r,
                        h + up + 0.03 * (j % 3) as f32,
                    ];
                    ball(&mut p, at, 0.12, c, Mat::Leaf);
                }
            }
        }
        // the tower that nobody has found a door to
        _ => {
            for r in 0..20 {
                let z = 0.1 + r as f32 * 0.17;
                let wide = 0.92 - r as f32 * 0.022;
                let n = 18;
                for j in 0..n {
                    let a = (j as f32 + 0.5 * (r % 2) as f32) / n as f32 * TAU;
                    let at = [a.cos() * wide, a.sin() * wide, z];
                    if r == 17 {
                        pr(
                            &mut p,
                            [at[0] * 1.08, at[1] * 1.08, z - 0.06],
                            [at[0] * 1.08, at[1] * 1.08, z + 0.07],
                            0.05,
                            0.05,
                            0x5c5448ff,
                            S,
                        );
                    }
                    bx(
                        &mut b,
                        at,
                        [0.14, wide * 0.17, 0.082],
                        a,
                        GRANITE[(r * 7 + j * 3) % 4],
                        S,
                    );
                }
                pr(
                    &mut p,
                    [0.0, 0.0, z],
                    [0.0, 0.0, z + 0.05],
                    wide * 0.94,
                    wide * 0.94,
                    GRANITE[r % 4],
                    S,
                );
            }
        }
    }
    (p, b)
}

pub fn sheet() -> Sheet {
    super::china::sheet(N_WILDS, PROP_FW, PROP_FH, PROP_ANCHOR, small)
}
pub fn great_sheet() -> Sheet {
    super::china::sheet(
        N_WILDS_GREAT,
        GREAT_FW,
        GREAT_FH,
        super::china::CHINA_GREAT_ANCHOR,
        great,
    )
}
/// One of the pictures by itself, and where its feet are in it (for the
/// plates: `bake/plates/nyanza.rs`).
pub(super) fn alone(big: bool, k: usize) -> (super::Atlas, (f32, f32)) {
    if big {
        let at = super::china::CHINA_GREAT_ANCHOR;
        (Sheet::alone(k, (GREAT_FW, GREAT_FH), at, great), at)
    } else {
        (
            Sheet::alone(k, (PROP_FW, PROP_FH), PROP_ANCHOR, small),
            PROP_ANCHOR,
        )
    }
}
/// Which row of the sheet a beast has.
pub fn row_of(id: &str) -> Option<usize> {
    (KINDS.iter().position(|k| *k == id)).filter(|_| !id.is_empty())
}
