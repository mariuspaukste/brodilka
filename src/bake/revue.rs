//! The Scarlet Parrot, Velaquara's revue house (`web/studio/plan.txt`,
//! `game/shows.rs`): its dancers, three to an act, each in the eight figures
//! of the dance: in sequins and plumes, in silk veils, and barefoot in the
//! low tide's flowers. With them the classical dancers of Suryagarh and
//! Kanakpur, in pleated silk and ankle bells, and those of Kanakpur's Hall of
//! Mirrors, in short bodices and skirts that open when they turn. And what is in the house: the stage,
//! its curtain and its footlights, and the paintings of the dancers on the
//! walls. In tiles, facing +x.
use super::china::{arc, ball, bx, chain, pr, Sheet, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

/// the figures of the dance
pub const FIGURES: usize = 8;
/// to an act
pub const DANCERS: usize = 3;
/// how the revue's acts are dressed
const PLUMES: usize = 0;
const VEILS: usize = 1;
const TIDE: usize = 2;
/// how high the stage is
const BOARDS: f32 = 0.28;
const TALLER: f32 = 1.2;
const GOLD: u32 = 0xf0c048ff;
const BAND: [Dress; 9] = [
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
    // the veils
    Dress {
        main: 0x1c8c98ff,
        lit: 0x70e0e0ff,
        plume: 0x58c0d0ff,
        tip: 0xb8f0f0ff,
        skin: 0xc08860ff,
        hair: 0x1c1014ff,
    },
    Dress {
        main: 0xe09020ff,
        lit: 0xffd070ff,
        plume: 0xf0b050ff,
        tip: 0xffe8b0ff,
        skin: 0x8a5832ff,
        hair: 0x180e0cff,
    },
    Dress {
        main: 0xc03878ff,
        lit: 0xf890b8ff,
        plume: 0xe878a8ff,
        tip: 0xffd0e0ff,
        skin: 0xdca880ff,
        hair: 0x4a2014ff,
    },
    // the low tide
    Dress {
        main: 0xf06040ff,
        lit: 0xffa080ff,
        plume: 0xf8c048ff,
        tip: 0xfff0c0ff,
        skin: 0x6e4428ff,
        hair: 0x120a0aff,
    },
    Dress {
        main: 0xf0e8d8ff,
        lit: 0xffffffff,
        plume: 0xe85070ff,
        tip: 0xffc0c8ff,
        skin: 0xb87850ff,
        hair: 0x2c1810ff,
    },
    Dress {
        main: 0xf0b820ff,
        lit: 0xffe068ff,
        plume: 0x30a878ff,
        tip: 0xa0e8b0ff,
        skin: 0xe0b088ff,
        hair: 0xc07c38ff,
    },
];
/// the silks of the classical dancers
const SILKS: [Dress; DANCERS] = [
    Dress {
        main: 0xb01c38ff,
        lit: 0xe85058ff,
        plume: 0xe8b030ff,
        tip: 0xffe080ff,
        skin: 0x94603cff,
        hair: 0x140c0cff,
    },
    Dress {
        main: 0x14705cff,
        lit: 0x38a880ff,
        plume: 0xe07828ff,
        tip: 0xffc068ff,
        skin: 0x7c4e30ff,
        hair: 0x140c0cff,
    },
    Dress {
        main: 0x5c2c88ff,
        lit: 0x9058c0ff,
        plume: 0xe8b030ff,
        tip: 0xffe080ff,
        skin: 0xa87048ff,
        hair: 0x140c0cff,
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

/// The Hall of Mirrors: the mirror-work skirts, then the monsoon.
const HALL: [Dress; 6] = [
    Dress {
        main: 0xd01868ff,
        lit: 0xff70a0ff,
        plume: 0xf0a020ff,
        tip: 0xffe070ff,
        skin: 0x9c6440ff,
        hair: 0x140c0cff,
    },
    Dress {
        main: 0x1470b0ff,
        lit: 0x50b8e8ff,
        plume: 0xe8407cff,
        tip: 0xffb0c8ff,
        skin: 0x84502fff,
        hair: 0x140c0cff,
    },
    Dress {
        main: 0xe07010ff,
        lit: 0xffb040ff,
        plume: 0x189070ff,
        tip: 0x88e0b0ff,
        skin: 0xb47c54ff,
        hair: 0x1c100cff,
    },
    Dress {
        main: 0x089088ff,
        lit: 0x40d8c8ff,
        plume: 0xe0b040ff,
        tip: 0xfff0a0ff,
        skin: 0x885434ff,
        hair: 0x140c0cff,
    },
    Dress {
        main: 0xc82030ff,
        lit: 0xff6858ff,
        plume: 0xe0b040ff,
        tip: 0xfff0a0ff,
        skin: 0xb07850ff,
        hair: 0x1c100cff,
    },
    Dress {
        main: 0x7030b0ff,
        lit: 0xb878f0ff,
        plume: 0xe0b040ff,
        tip: 0xfff0a0ff,
        skin: 0x74462aff,
        hair: 0x140c0cff,
    },
];

/// The dancers of the revue (0), of the Indian cities (1: those of the
/// temple floors, then those of the hall), or of the elves (2).
pub fn sheet(of: usize) -> Sheet {
    let at = (PROP_FW, PROP_FH);
    if of == 2 {
        return Sheet::new(
            moonhall::WITH_FOURTH * FIGURES,
            COLS,
            at,
            PROP_ANCHOR,
            |k| {
                let mut p = vec![];
                match (k / FIGURES).checked_sub(moonhall::TROUPE) {
                    None => moonhall::dancer(&mut p, k / FIGURES, k % FIGURES),
                    Some(n) => moonhall::fourth(&mut p, n == 1, k % FIGURES),
                }
                grown(p)
            },
        );
    }
    if of == 1 {
        let n = DANCERS + HALL.len();
        Sheet::new(n * FIGURES, COLS, at, PROP_ANCHOR, |k| {
            let mut p = vec![];
            let who = k / FIGURES;
            match who.checked_sub(DANCERS) {
                None => classical(&mut p, SILKS[who], k % FIGURES),
                Some(h) => mirrored(&mut p, HALL[h], k % FIGURES, h / DANCERS == 1),
            }
            grown(p)
        })
    } else {
        Sheet::new(BAND.len() * FIGURES, COLS, at, PROP_ANCHOR, |k| {
            let mut p = vec![];
            let who = k / FIGURES;
            dancer(&mut p, BAND[who], k % FIGURES, who / DANCERS);
            grown(p)
        })
    }
}
/// One of them as she stands in figure `k`: the temple's, then the hall's.
pub(super) fn posed(k: usize) -> P {
    let mut p = vec![];
    if k < FIGURES {
        classical(&mut p, SILKS[0], k);
    } else {
        mirrored(&mut p, HALL[3], k - FIGURES, true);
    }
    p
}
/// As tall as the rest of the town.
fn grown(mut p: P) -> (P, B) {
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

fn dancer(p: &mut P, d: Dress, k: usize, act: usize) {
    let plumed = act == PLUMES;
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
    for j in (0..9).filter(|_| plumed) {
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
        let kick = plumed && ((k == 4 && s > 0.0) || (k == 6 && s < 0.0));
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
        if !plumed {
            // (barefoot, a bracelet at the ankle)
            pr(p, foot, toe, 0.038, 0.028, d.skin, Mat::Matte);
            ball(
                p,
                [foot[0], foot[1], foot[2] + 0.06],
                0.046,
                GOLD,
                Mat::Metal,
            );
            continue;
        }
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
    skirts(p, d, k, act, pel, hip);
    for j in (0..10).filter(|_| act != TIDE) {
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
    // ---- her arms, in long gloves, or bare
    let mut hands = vec![];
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
            // one arm up, the other out
            _ if act == VEILS => {
                if (k < 6) == (s > 0.0) {
                    (
                        [0.04, sho + s * 0.26, sh[2] + 0.2],
                        [0.06, sho + s * 0.1, sh[2] + 0.46],
                    )
                } else {
                    (
                        [0.05, sho + s * 0.36, sh[2] - 0.08],
                        [0.12, sho + s * 0.62, sh[2] - 0.02 + (k % 2) as f32 * 0.08],
                    )
                }
            }
            // both to one side, like weed in the water
            _ if act == TIDE => {
                let to = if k < 6 { 1.0 } else { -1.0 };
                let up = if (k % 2 == 0) == (s > 0.0) {
                    0.12
                } else {
                    -0.06
                };
                let far = if s == to { 0.62 } else { 0.3 };
                (
                    [0.16, sho + (s * 0.14 + to * far) * 0.55, sh[2] - 0.08],
                    [0.22, sho + to * far, sh[2] + up],
                )
            }
            _ => (
                [-0.02, sho + s * 0.35, sh[2] - 0.22],
                [0.06, pel[1] + s * 0.16, pel[2] + 0.07],
            ),
        };
        pr(p, sh, el, 0.047, 0.036, d.skin, Mat::Matte);
        hands.push(ha);
        if !plumed {
            pr(p, el, ha, 0.036, 0.028, d.skin, Mat::Matte);
            ball(p, ha, 0.036, d.skin, Mat::Matte);
            let w = [0, 1, 2].map(|j| ha[j] + (el[j] - ha[j]) * 0.22);
            ball(p, w, 0.038, GOLD, Mat::Metal);
            continue;
        }
        pr(p, el, ha, 0.04, 0.032, d.main, Mat::Cloth);
        ball(p, el, 0.042, GOLD, Mat::Metal);
        ball(p, ha, 0.042, d.main, Mat::Cloth);
    }
    if act == VEILS {
        // the veil, from hand to hand behind her, still going where she was
        for row in 0..3 {
            let low = row as f32 * 0.075;
            let v = arc(12, |t| {
                let b = (t * PI).sin();
                [
                    hands[0][0] * (1.0 - t) + hands[1][0] * t - 0.34 * b,
                    hands[0][1] * (1.0 - t) + hands[1][1] * t - hip * 1.4 * b,
                    hands[0][2] * (1.0 - t) + hands[1][2] * t + (0.16 - low * 2.0) * b - low,
                ]
            });
            let c = [d.tip, d.plume, d.tip][row];
            chain(p, &v, 0.036, 0.036, c, Mat::Cloth);
        }
        for h in hands {
            pr(
                p,
                h,
                [h[0] - 0.05, h[1], h[2] - 0.3],
                0.03,
                0.045,
                d.plume,
                Mat::Cloth,
            );
        }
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
    if act == TIDE {
        // her hair down, a flower in it, and a garland
        for y in [-0.07f32, 0.0, 0.07] {
            let v = [
                [head[0] - 0.07, head[1] + y, head[2]],
                [
                    head[0] - 0.12,
                    head[1] + y * 1.3 - hip * 0.6,
                    head[2] - 0.24,
                ],
                [
                    head[0] - 0.11,
                    head[1] + y * 1.2 - hip * 1.6,
                    head[2] - 0.46,
                ],
            ];
            chain(p, &v, 0.055, 0.03, d.hair, Mat::Hair);
        }
        for j in 0..5 {
            let a = j as f32 / 5.0 * TAU;
            let c = [
                head[0] + 0.03,
                head[1] + 0.1 + a.cos() * 0.035,
                head[2] + 0.06 + a.sin() * 0.035,
            ];
            ball(p, c, 0.026, d.plume, Mat::Cloth);
        }
        ball(
            p,
            [head[0] + 0.05, head[1] + 0.105, head[2] + 0.06],
            0.02,
            d.tip,
            Mat::Cloth,
        );
        for j in 0..11 {
            let a = (j as f32 / 10.0 - 0.5) * PI;
            let c = [
                0.1 + a.cos() * 0.05,
                sho + a.sin() * 0.1,
                chest[2] + 0.13 - a.cos() * 0.13,
            ];
            ball(p, c, 0.026, [d.plume, d.tip][j % 2], Mat::Cloth);
        }
        return;
    }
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
    if !plumed {
        // a long tail of hair, from high up, bound with gold
        let v = [
            [head[0] - 0.07, head[1], head[2] + 0.12],
            [head[0] - 0.2, head[1] - hip * 0.7, head[2] + 0.02],
            [head[0] - 0.2, head[1] - hip * 1.8, head[2] - 0.36],
        ];
        ball(p, v[0], 0.05, GOLD, Mat::Metal);
        chain(p, &v, 0.055, 0.03, d.hair, Mat::Hair);
    }
    for j in (0..7).filter(|_| plumed) {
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

/// What hangs from the belt: long panels of thin silk, open at the sides, or
/// a cloth knotted on one hip.
fn skirts(p: &mut P, d: Dress, k: usize, act: usize, pel: V3, hip: f32) {
    let swing = -hip * 1.5;
    let wide = if k >= 4 { 1.25 } else { 1.0 };
    if act == VEILS {
        for (a, c) in [
            (0.0f32, d.plume),
            (0.22, d.tip),
            (-0.22, d.tip),
            (2.0, d.plume),
            (2.35, d.tip),
            (2.75, d.plume),
            (-2.0, d.plume),
            (-2.35, d.tip),
            (-2.75, d.plume),
        ] {
            let long = if a.abs() < 1.0 { 0.62 } else { 0.78 };
            let v = arc(5, |t| {
                let r = (0.12 + 0.17 * t) * wide;
                [
                    pel[0] + a.cos() * r,
                    pel[1] + a.sin() * r * 1.25 + swing * t * t,
                    pel[2] + 0.05 - long * t,
                ]
            });
            chain(p, &v, 0.036, 0.055, c, Mat::Cloth);
        }
    } else if act == TIDE {
        for j in 0..6 {
            let a = 0.9 - j as f32 * 0.62;
            let long = 0.16 + 0.05 * j as f32;
            let v = arc(3, |t| {
                let r = 0.125 + 0.05 * t;
                [
                    pel[0] + a.cos() * r,
                    pel[1] - a.sin() * r * 1.3 + swing * 0.5 * t,
                    pel[2] + 0.06 - long * t,
                ]
            });
            chain(p, &v, 0.05, 0.055, [d.plume, d.tip][j % 2], Mat::Cloth);
        }
        ball(
            p,
            [pel[0] + 0.08, pel[1] - 0.16, pel[2] + 0.06],
            0.05,
            d.plume,
            Mat::Cloth,
        );
    }
}

/// A classical dancer of the south, `k` figures into it: knees out and low,
/// the pleats opening like a fan between them, a belt of gold, bells at the
/// ankles, jasmine in a long plait, the palms and finger-ends dyed red.
fn classical(p: &mut P, d: Dress, k: usize) {
    const DYE: u32 = 0xc83028ff;
    let z = BOARDS;
    // how low she sits, how far to one side, which leg is out or up
    let (low, side, out, lift) = [
        (0.2, 0.0, 0.0, 0.0),
        (0.2, 0.03, 0.0, 0.0),
        (0.2, -0.03, 0.0, 0.0),
        (0.02, 0.0, 0.0, 0.0),
        (0.24, -0.08, 1.0, 0.0),
        (0.2, 0.0, 0.0, 0.0),
        (0.24, 0.08, -1.0, 0.0),
        (0.12, -0.03, 0.0, 1.0),
    ][k];
    let pel = [0.0, side, z + 0.84 - low];
    let chest = [0.02, side * 1.3, pel[2] + 0.33];
    let neck = [0.02, side * 1.4, pel[2] + 0.51];
    let head = [0.04, side * 1.7, pel[2] + 0.66];
    let mut knees = vec![];
    for s in [-1.0f32, 1.0] {
        let top = [0.0, side + s * 0.08, pel[2] - 0.03];
        let (knee, foot) = if lift == s {
            (
                [0.24, side + s * 0.2, pel[2] - 0.04],
                [0.26, side - s * 0.1, pel[2] - 0.32],
            )
        } else if out == s {
            (
                [0.06, side + s * 0.36, z + 0.32],
                [0.04, side + s * 0.66, z + 0.06],
            )
        } else {
            let w = 0.1 + low * 1.05;
            (
                [0.09, side + s * w, z + 0.42 - low * 0.35],
                [0.0, side + s * 0.13, z + 0.06],
            )
        };
        pr(p, top, knee, 0.1, 0.075, d.main, Mat::Cloth);
        pr(p, knee, foot, 0.075, 0.055, d.main, Mat::Cloth);
        // (three rows of bells)
        for j in 0..3 {
            let t = 0.06 + j as f32 * 0.09;
            let c = [0, 1, 2].map(|i| foot[i] + (knee[i] - foot[i]) * t);
            pr(
                p,
                [c[0], c[1] - 0.03, c[2]],
                [c[0], c[1] + 0.03, c[2]],
                0.05,
                0.05,
                GOLD,
                Mat::Metal,
            );
        }
        pr(
            p,
            foot,
            [foot[0] + 0.12, foot[1] + s * 0.05, foot[2] - 0.03],
            0.038,
            0.028,
            DYE,
            Mat::Matte,
        );
        knees.push(knee);
    }
    // the fan of pleats between her knees, bordered with gold
    for j in 0..9 {
        let t = j as f32 / 8.0;
        let y = knees[0][1] + (knees[1][1] - knees[0][1]) * t;
        let dip = (t * PI).sin();
        let zz = knees[0][2] * (1.0 - t) + knees[1][2] * t - 0.06 - 0.12 * dip;
        let e = [0.13, side + (y - side) * 0.8, zz];
        let c = [d.lit, d.main][j % 2];
        pr(
            p,
            [0.09, side + (y - side) * 0.12, pel[2] + 0.04],
            e,
            0.022,
            0.042,
            c,
            Mat::Cloth,
        );
        ball(
            p,
            [e[0] + 0.01, e[1], e[2] - 0.02],
            0.036,
            d.plume,
            Mat::Metal,
        );
    }
    pr(
        p,
        [0.0, side - 0.06, pel[2]],
        [0.0, side + 0.06, pel[2]],
        0.12,
        0.12,
        d.main,
        Mat::Cloth,
    );
    // the silk wound about her and over one shoulder, the blouse, the belt
    pr(
        p,
        [0.0, side, pel[2] + 0.08],
        [0.01, side * 1.2, chest[2] - 0.08],
        0.1,
        0.105,
        d.main,
        Mat::Cloth,
    );
    pr(
        p,
        [0.01, chest[1] - 0.05, chest[2]],
        [0.01, chest[1] + 0.05, chest[2]],
        0.115,
        0.115,
        d.lit,
        Mat::Cloth,
    );
    pr(
        p,
        [0.09, side - 0.09, pel[2] + 0.1],
        [0.08, chest[1] + 0.1, chest[2] + 0.13],
        0.05,
        0.045,
        d.main,
        Mat::Cloth,
    );
    pr(
        p,
        [0.12, side - 0.09, pel[2] + 0.12],
        [0.11, chest[1] + 0.07, chest[2] + 0.13],
        0.018,
        0.018,
        d.plume,
        Mat::Metal,
    );
    for j in 0..12 {
        let a = j as f32 / 12.0 * TAU;
        ball(
            p,
            [a.cos() * 0.125, side + a.sin() * 0.17, pel[2] + 0.08],
            0.03,
            GOLD,
            Mat::Metal,
        );
    }
    pr(
        p,
        [0.0, chest[1] - 0.1, chest[2] + 0.11],
        [0.0, chest[1] + 0.1, chest[2] + 0.11],
        0.052,
        0.052,
        d.lit,
        Mat::Cloth,
    );
    pr(p, neck, head, 0.042, 0.042, d.skin, Mat::Matte);
    for (r, n, dz) in [(0.075f32, 7, 0.0f32), (0.1, 9, -0.09)] {
        for j in 0..n {
            let a = (j as f32 / (n - 1) as f32 - 0.5) * PI * 0.9;
            let c = [
                0.05 + a.cos() * 0.07,
                chest[1] + a.sin() * r,
                neck[2] - 0.05 + dz * a.cos(),
            ];
            ball(p, c, 0.018, GOLD, Mat::Metal);
        }
    }
    // her arms: elbows high; what the hands say
    let sh = |s: f32| [0.0, chest[1] + s * 0.15, chest[2] + 0.1];
    for s in [-1.0f32, 1.0] {
        let o = sh(s);
        let high = |y: f32, zz: f32, x: f32| [x, chest[1] + s * y, o[2] + zz];
        let (el, ha) = match k {
            0 => (high(0.4, 0.03, 0.08), high(0.62, -0.02, 0.2)),
            1 | 2 => {
                if (k == 1) == (s > 0.0) {
                    (high(0.32, 0.18, 0.05), high(0.12, 0.44, 0.08))
                } else {
                    (high(0.38, 0.02, 0.08), high(0.62, 0.06, 0.16))
                }
            }
            3 => (high(0.28, 0.2, 0.04), high(0.03, 0.5, 0.06)),
            4 | 6 => {
                if out == s {
                    (high(0.36, -0.1, 0.08), high(0.6, -0.26, 0.14))
                } else {
                    (high(0.32, 0.18, 0.05), high(0.5, 0.42, 0.08))
                }
            }
            5 => (high(0.36, -0.06, 0.1), high(0.06, -0.04, 0.24)),
            _ => {
                if s > 0.0 {
                    (high(0.3, 0.0, 0.14), high(0.1, 0.12, 0.28))
                } else {
                    (high(0.34, 0.06, 0.08), high(0.2, -0.16, 0.3))
                }
            }
        };
        // (the sleeve to the elbow, nearly, with an armlet)
        let m = [0, 1, 2].map(|i| o[i] + (el[i] - o[i]) * 0.55);
        pr(p, o, m, 0.052, 0.048, d.lit, Mat::Cloth);
        ball(p, m, 0.05, GOLD, Mat::Metal);
        pr(p, m, el, 0.042, 0.036, d.skin, Mat::Matte);
        pr(p, el, ha, 0.036, 0.028, d.skin, Mat::Matte);
        for t in [0.12f32, 0.24] {
            let w = [0, 1, 2].map(|i| ha[i] + (el[i] - ha[i]) * t);
            ball(p, w, 0.038, GOLD, Mat::Metal);
        }
        ball(p, ha, 0.034, d.skin, Mat::Matte);
        // fingers spread, their ends red
        for j in 0..4 {
            let a = (j as f32 - 1.5) * 0.45;
            let v = [ha[0] - el[0], ha[1] - el[1], ha[2] - el[2]];
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(0.01);
            let u = v.map(|c| c / l);
            let e = [
                ha[0] + u[0] * 0.09,
                ha[1] + (u[1] * a.cos() - u[2] * a.sin()) * 0.1,
                ha[2] + (u[2] * a.cos() + u[1] * a.sin()) * 0.1,
            ];
            pr(p, ha, e, 0.015, 0.012, d.skin, Mat::Matte);
            ball(p, e, 0.018, DYE, Mat::Matte);
        }
    }
    // her head: a jewel at the parting, great painted eyes, the plait
    ball(p, head, 0.1, d.skin, Mat::Matte);
    ball(
        p,
        [head[0] - 0.035, head[1], head[2] + 0.025],
        0.108,
        d.hair,
        Mat::Hair,
    );
    for s in [-1.0f32, 1.0] {
        let e = [head[0] + 0.09, head[1] + s * 0.038, head[2] + 0.012];
        pr(
            p,
            e,
            [e[0] - 0.01, e[1] + s * 0.022, e[2] + 0.006],
            0.014,
            0.008,
            0x140c10ff,
            Mat::Detail,
        );
        ball(
            p,
            [head[0], head[1] + s * 0.105, head[2] - 0.05],
            0.028,
            GOLD,
            Mat::Metal,
        );
    }
    ball(
        p,
        [head[0] + 0.1, head[1], head[2] + 0.045],
        0.011,
        DYE,
        Mat::Detail,
    );
    pr(
        p,
        [head[0] + 0.096, head[1] - 0.016, head[2] - 0.042],
        [head[0] + 0.096, head[1] + 0.016, head[2] - 0.042],
        0.011,
        0.011,
        0xb02030ff,
        Mat::Detail,
    );
    pr(
        p,
        [head[0] + 0.04, head[1], head[2] + 0.125],
        [head[0] + 0.095, head[1], head[2] + 0.075],
        0.014,
        0.018,
        GOLD,
        Mat::Metal,
    );
    let bun = arc(8, |t| {
        let a = (t - 0.5) * PI * 1.1;
        [
            head[0] - 0.08 - a.cos() * 0.03,
            head[1] + a.sin() * 0.11,
            head[2] + 0.04 + a.cos() * 0.1,
        ]
    });
    chain(p, &bun, 0.03, 0.03, 0xf8f4e4ff, Mat::Cloth);
    let plait = [
        [head[0] - 0.12, head[1], head[2] - 0.02],
        [head[0] - 0.15, head[1] - side, head[2] - 0.3],
        [head[0] - 0.13, head[1] - side * 2.0, head[2] - 0.62],
    ];
    chain(p, &plait, 0.05, 0.028, d.hair, Mat::Hair);
    ball(p, plait[2], 0.04, d.plume, Mat::Cloth);
}

/// A dancer of the Hall of Mirrors, `k` figures into it: a short bodice, a
/// bare waist, and a wide skirt sewn with mirrors, low on the hips; or, in
/// the `rain`, a belt of coins with a panel of silk before and behind. In
/// the last four figures she turns, a quarter at a time.
fn mirrored(p: &mut P, d: Dress, k: usize, rain: bool) {
    const DYE: u32 = 0xc83028ff;
    let z = BOARDS;
    // (`render/studio.rs` plays the last four as 5, 4, 7, 6)
    let turn = [0.0, 0.0, 0.0, 0.0, 0.25, 0.0, 0.75, 0.5][k] * TAU;
    let spin = k >= 4;
    let (hip, sho, bob) = [
        (0.08, -0.03, 0.0),
        (-0.08, 0.03, 0.03),
        (-0.08, 0.03, 0.0),
        (0.08, -0.03, 0.03),
        (0.02, 0.0, 0.04),
        (0.02, 0.0, 0.02),
        (0.02, 0.0, 0.04),
        (0.02, 0.0, 0.02),
    ][k];
    let pel = [0.0, hip, z + 0.84 + bob];
    let chest = [0.02, sho, z + 1.17 + bob];
    let neck = [0.02, sho, z + 1.35 + bob];
    let head = [0.03, sho * 1.3, z + 1.5 + bob];
    // ---- her legs, barefoot, three rows of bells
    for s in [-1.0f32, 1.0] {
        let top = [pel[0], pel[1] + s * 0.075, pel[2] - 0.05];
        let fwd = if hip * s < 0.0 { 0.11 } else { 0.0 };
        let (knee, foot) = if rain && spin && s > 0.0 {
            // (one foot drawn up to the other knee)
            (
                [0.2, side(hip, s, 0.12), z + 0.56],
                [0.06, side(hip, s, 0.0), z + 0.4],
            )
        } else {
            (
                [0.03 + fwd, s * 0.085 + hip * 0.5, z + 0.45],
                [fwd * 0.6, s * 0.09, z + 0.06],
            )
        };
        pr(p, top, knee, 0.082, 0.056, d.skin, Mat::Matte);
        pr(p, knee, foot, 0.056, 0.038, d.skin, Mat::Matte);
        for j in 0..3 {
            let t = 0.04 + j as f32 * 0.1;
            let c = [0, 1, 2].map(|i| foot[i] + (knee[i] - foot[i]) * t);
            pr(
                p,
                [c[0], c[1] - 0.02, c[2]],
                [c[0], c[1] + 0.02, c[2]],
                0.05,
                0.05,
                GOLD,
                Mat::Metal,
            );
        }
        pr(
            p,
            foot,
            [foot[0] + 0.11, foot[1], foot[2] - 0.03],
            0.036,
            0.026,
            DYE,
            Mat::Matte,
        );
    }
    pr(
        p,
        [0.0, hip - 0.06, pel[2]],
        [0.0, hip + 0.06, pel[2]],
        0.115,
        0.115,
        d.main,
        Mat::Cloth,
    );
    if rain {
        // ---- the panels, the belt, and what hangs from it
        for (a, c) in [
            (0.0f32, d.main),
            (0.2, d.lit),
            (-0.2, d.lit),
            (PI, d.main),
            (PI + 0.3, d.lit),
            (PI - 0.3, d.lit),
        ] {
            let front = a.abs() < 1.0;
            let out = if spin { 0.42 } else { 0.1 };
            let long = if front { 0.6 } else { 0.72 };
            let v = arc(5, |t| {
                let r = 0.12 + out * t;
                [
                    a.cos() * r,
                    hip + a.sin() * r * 1.1 - hip * 1.6 * t * t,
                    pel[2] + 0.04 - long * t * if spin { 0.8 } else { 1.0 },
                ]
            });
            chain(p, &v, 0.036, 0.05, c, Mat::Cloth);
            ball(p, v[v.len() - 1], 0.05, d.plume, Mat::Metal);
        }
        for j in 0..14 {
            let a = j as f32 / 14.0 * TAU;
            let c = [a.cos() * 0.125, hip + a.sin() * 0.17, pel[2] + 0.06];
            ball(p, c, 0.028, GOLD, Mat::Metal);
            let low = 0.1 + 0.05 * (j % 2) as f32;
            pr(
                p,
                c,
                [c[0] * 1.15, hip + (c[1] - hip) * 1.12, c[2] - low],
                0.012,
                0.016,
                GOLD,
                Mat::Metal,
            );
        }
    } else {
        // ---- the skirt: gores of two colours, a band of mirrors, a gold hem
        let n = 22;
        let (wide, drop) = if spin { (0.6, 0.5) } else { (0.32, 0.68) };
        for j in 0..n {
            let a = j as f32 / n as f32 * TAU;
            let r = |t: f32| 0.12 + (wide - 0.12) * t.powf(if spin { 0.8 } else { 1.2 });
            let at = |t: f32| {
                let ruffle = 1.0 + 0.05 * (a * 5.0).sin() * t;
                [
                    a.cos() * r(t) * ruffle,
                    hip * (1.0 - 1.4 * t) + a.sin() * r(t) * 1.1 * ruffle,
                    pel[2] + 0.05 - drop * t,
                ]
            };
            let c = [d.main, d.lit, d.main, d.plume][j % 4];
            let w = |t: f32| 0.03 + r(t) * 0.12;
            for q in 0..4 {
                let (t0, t1) = (q as f32 / 4.0, (q + 1) as f32 / 4.0);
                pr(p, at(t0), at(t1), w(t0), w(t1), c, Mat::Cloth);
            }
            let m = at(0.68);
            let o = [m[0] + a.cos() * 0.055, m[1] + a.sin() * 0.055, m[2]];
            if j % 2 == 0 {
                ball(p, o, 0.03, 0xe8f8ffff, Mat::Glow);
            }
            ball(p, at(1.0), 0.056, d.plume, Mat::Metal);
        }
        for j in 0..12 {
            let a = j as f32 / 12.0 * TAU;
            ball(
                p,
                [a.cos() * 0.125, hip + a.sin() * 0.17, pel[2] + 0.07],
                0.028,
                GOLD,
                Mat::Metal,
            );
        }
    }
    // ---- a bare waist, a short bodice with a gold edge
    pr(
        p,
        [0.0, hip, pel[2] + 0.08],
        [0.01, sho, chest[2] - 0.08],
        0.092,
        0.1,
        d.skin,
        Mat::Matte,
    );
    pr(
        p,
        [0.01, sho - 0.05, chest[2]],
        [0.01, sho + 0.05, chest[2]],
        0.118,
        0.118,
        d.main,
        Mat::Cloth,
    );
    pr(
        p,
        [0.05, sho - 0.05, chest[2] + 0.02],
        [0.05, sho + 0.05, chest[2] + 0.02],
        0.086,
        0.086,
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
    let m = if rain { d.skin } else { d.main };
    pr(
        p,
        [0.0, sho - 0.1, chest[2] + 0.12],
        [0.0, sho + 0.1, chest[2] + 0.12],
        0.052,
        0.052,
        m,
        Mat::Matte,
    );
    pr(p, neck, head, 0.042, 0.042, d.skin, Mat::Matte);
    for j in 0..9 {
        let a = (j as f32 / 8.0 - 0.5) * PI * 0.9;
        let c = [
            0.06 + a.cos() * 0.07,
            sho + a.sin() * 0.085,
            neck[2] - 0.05 - 0.05 * a.cos(),
        ];
        ball(p, c, 0.02, GOLD, Mat::Metal);
    }
    // ---- her arms, bangles to the elbow, the ends of her fingers red
    for s in [-1.0f32, 1.0] {
        let o = [0.0, sho + s * 0.14, chest[2] + 0.11];
        let at = |x: f32, y: f32, u: f32| [x, sho + s * y, o[2] + u];
        let (el, ha) = match k {
            0 | 2 if (k == 0) == (s > 0.0) => (at(0.05, 0.28, 0.2), at(0.08, 0.1, 0.45)),
            0 | 2 => (at(0.05, 0.34, -0.12), at(0.12, 0.24, -0.34)),
            1 | 3 => {
                let up = if (k == 1) == (s > 0.0) { 0.1 } else { -0.06 };
                (at(0.06, 0.36, up * 0.4), at(0.14, 0.6, up))
            }
            _ if rain => (at(0.03, 0.26, 0.22), at(0.05, 0.04, 0.47)),
            _ if s > 0.0 => (at(0.03, 0.28, 0.2), at(0.05, 0.12, 0.46)),
            _ => (at(0.04, 0.38, 0.02), at(0.08, 0.64, 0.08)),
        };
        if !rain {
            let m = [0, 1, 2].map(|i| o[i] + (el[i] - o[i]) * 0.4);
            pr(p, o, m, 0.054, 0.05, d.main, Mat::Cloth);
            ball(p, m, 0.05, GOLD, Mat::Metal);
        }
        pr(p, o, el, 0.046, 0.036, d.skin, Mat::Matte);
        pr(p, el, ha, 0.036, 0.028, d.skin, Mat::Matte);
        for j in 0..4 {
            let w = [0, 1, 2].map(|i| ha[i] + (el[i] - ha[i]) * (0.14 + j as f32 * 0.13));
            ball(p, w, 0.038, [GOLD, d.lit][j % 2], Mat::Metal);
        }
        ball(p, ha, 0.036, d.skin, Mat::Matte);
        ball(
            p,
            [ha[0] + 0.02, ha[1], ha[2] + 0.05],
            0.022,
            DYE,
            Mat::Matte,
        );
    }
    // ---- her head: a jewel at the parting, painted eyes, jasmine, the plait
    ball(p, head, 0.1, d.skin, Mat::Matte);
    ball(
        p,
        [head[0] - 0.035, head[1], head[2] + 0.025],
        0.108,
        d.hair,
        Mat::Hair,
    );
    for s in [-1.0f32, 1.0] {
        let e = [head[0] + 0.09, head[1] + s * 0.037, head[2] + 0.012];
        pr(
            p,
            e,
            [e[0] - 0.008, e[1] + s * 0.018, e[2] + 0.005],
            0.014,
            0.008,
            0x140c10ff,
            Mat::Detail,
        );
        ball(
            p,
            [head[0], head[1] + s * 0.105, head[2] - 0.05],
            0.03,
            GOLD,
            Mat::Metal,
        );
    }
    ball(
        p,
        [head[0] + 0.1, head[1], head[2] + 0.045],
        0.011,
        DYE,
        Mat::Detail,
    );
    pr(
        p,
        [head[0] + 0.096, head[1] - 0.017, head[2] - 0.042],
        [head[0] + 0.096, head[1] + 0.017, head[2] - 0.042],
        0.011,
        0.011,
        0xc02838ff,
        Mat::Detail,
    );
    pr(
        p,
        [head[0] + 0.03, head[1], head[2] + 0.13],
        [head[0] + 0.095, head[1], head[2] + 0.075],
        0.014,
        0.02,
        GOLD,
        Mat::Metal,
    );
    for j in 0..7 {
        let a = (j as f32 / 6.0 - 0.5) * PI;
        ball(
            p,
            [
                head[0] - 0.1,
                head[1] + a.sin() * 0.09,
                head[2] + 0.03 + a.cos() * 0.07,
            ],
            0.03,
            0xf8f4e4ff,
            Mat::Cloth,
        );
    }
    // (it flies out behind when she turns)
    let end = if spin {
        [-0.5, 0.2, -0.16]
    } else {
        [-0.12, -hip * 2.4, -0.6]
    };
    let v = arc(6, |t| {
        [
            head[0] - 0.1 + end[0] * t,
            head[1] + end[1] * t * t,
            head[2] - 0.02 + end[2] * t - if spin { 0.12 * (t * PI).sin() } else { 0.0 },
        ]
    });
    chain(p, &v, 0.05, 0.03, d.hair, Mat::Hair);
    ball(p, v[v.len() - 1], 0.045, d.plume, Mat::Cloth);
    // ---- and all of her turned as far as she has got
    let (sn, cs) = turn.sin_cos();
    for q in p {
        for v in [&mut q.a, &mut q.b] {
            (v[0], v[1]) = (v[0] * cs - v[1] * sn, v[0] * sn + v[1] * cs);
        }
    }
}
fn side(hip: f32, s: f32, by: f32) -> f32 {
    hip + s * by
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
        // a dancing-floor of pale stone, marigolds hung along its front
        P_DAIS => {
            paving(p, b);
            for j in 0..11 {
                let t = j as f32 / 10.0;
                let y = (t * 2.0 - 1.0) * HALF;
                let zz = 0.25 - 0.13 * (t * PI).sin();
                ball(
                    p,
                    [0.73, y, zz],
                    0.05,
                    [0xf09018ff, 0xf8c030ff][j % 2],
                    Mat::Cloth,
                );
            }
        }
        // the same, with a carved screen at the back of it, lamps behind
        P_JALI => {
            paving(p, b);
            const PALE: u32 = 0xf0e4ccff;
            bx(
                b,
                [-0.64, 0.0, 1.2],
                [0.02, HALF, 0.92],
                0.0,
                0xffb858ff,
                Mat::Glow,
            );
            for y in [-0.64f32, 0.64] {
                bx(
                    b,
                    [-0.57, y, 1.2],
                    [0.05, 0.068, 0.92],
                    0.0,
                    PALE,
                    Mat::Stone,
                );
            }
            bx(
                b,
                [-0.57, 0.0, 2.14],
                [0.06, HALF, 0.09],
                0.0,
                PALE,
                Mat::Stone,
            );
            bx(
                b,
                [-0.57, 0.0, 0.36],
                [0.06, HALF, 0.08],
                0.0,
                PALE,
                Mat::Stone,
            );
            // the arch, in five scallops
            let bow = arc(26, |t| {
                let a = t * PI;
                let r = 1.0 - 0.09 * (t * 5.0 * PI).sin().abs();
                [-0.55, -a.cos() * 0.58 * r, 1.5 + a.sin() * 0.5 * r]
            });
            chain(p, &bow, 0.045, 0.045, PALE, Mat::Stone);
            for v in &bow {
                pr(
                    p,
                    *v,
                    [-0.56, v[1] * 1.04, 2.1],
                    0.05,
                    0.05,
                    PALE,
                    Mat::Stone,
                );
            }
            // the lattice in it
            for j in -5i32..=5 {
                for s in [-1.0f32, 1.0] {
                    let (mut a, mut c) = ([-0.6, 0.0, 0.42], [-0.6, 0.0, 1.9]);
                    a[1] = j as f32 * 0.22 - s * 0.74;
                    c[1] = j as f32 * 0.22 + s * 0.74;
                    // (what of it is within the arch)
                    let q = arc(24, |t| {
                        [a[0], a[1] + (c[1] - a[1]) * t, a[2] + (c[2] - a[2]) * t]
                    });
                    for w in q.windows(2).filter(|w| w.iter().all(|v| v[1].abs() < 0.6)) {
                        pr(p, w[0], w[1], 0.018, 0.018, 0xc89860ff, Mat::Stone);
                    }
                }
            }
            for y in [-0.46f32, -0.23, 0.0, 0.23, 0.46] {
                let n = 5 + (y.abs() * 14.0) as i32;
                for q in 0..n {
                    let c = [0xf09018ff, 0xf8c030ff][q as usize % 2];
                    ball(p, [-0.47, y, 2.04 - q as f32 * 0.075], 0.042, c, Mat::Cloth);
                }
            }
        }
        // cushions to sit against
        P_BOLSTER => {
            for (y, x, c, e) in [
                (0.0f32, -0.12f32, 0xb82850ff, 0xf0b840ff),
                (0.1, 0.2, 0x18807cff, 0xf0b840ff),
            ] {
                pr(
                    p,
                    [x, y - 0.3, 0.16],
                    [x, y + 0.3, 0.16],
                    0.15,
                    0.15,
                    c,
                    Mat::Cloth,
                );
                for s in [-1.0f32, 1.0] {
                    pr(
                        p,
                        [x, y + s * 0.3, 0.16],
                        [x, y + s * 0.34, 0.16],
                        0.13,
                        0.08,
                        e,
                        Mat::Cloth,
                    );
                    ball(p, [x, y + s * 0.4, 0.14], 0.035, e, Mat::Cloth);
                    pr(
                        p,
                        [x, y + s * 0.16, 0.16],
                        [x, y + s * 0.18, 0.16],
                        0.156,
                        0.156,
                        e,
                        Mat::Cloth,
                    );
                }
            }
        }
        k if painting_of(k).is_some() => {
            let k = painting_of(k).unwrap();
            let frame = if k >= 10 {
                (0xc8d4ecff, 0x5c6890ff)
            } else {
                [(0xc89838ff, 0x6a4818ff), (0x5a2020ff, 0xc89838ff)][k % 2]
            };
            home::picture(p, b, 0.9, 1.32, 1.4, 30, 44, frame, &|u, v| {
                painting(k, u * WIDE, v * TALL)
            });
        }
        _ => return false,
    }
    true
}
/// Pale stone, with a flower of coloured powder on each flag.
fn paving(p: &mut P, b: &mut B) {
    let c = 0xe0d4bcff;
    bx(
        b,
        [0.0, 0.0, 0.12],
        [HALF, HALF, 0.12],
        0.0,
        0xc4b494ff,
        Mat::Stone,
    );
    bx(b, [0.0, 0.0, 0.26], [HALF, HALF, 0.022], 0.0, c, Mat::Stone);
    for j in 0..8 {
        let a = j as f32 / 8.0 * TAU;
        let q = [a.cos() * 0.34, a.sin() * 0.34, 0.285];
        let r = [a.cos() * 0.16, a.sin() * 0.16, 0.285];
        pr(
            p,
            r,
            q,
            0.03,
            0.05,
            [0xc84030ff, 0xe89828ff][j % 2],
            Mat::Matte,
        );
    }
    ball(p, [0.0, 0.0, 0.27], 0.07, 0xf4ecd8ff, Mat::Matte);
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

/// Which painting prop `k` is.
pub fn painting_of(k: usize) -> Option<usize> {
    match k {
        P_REVUE..P_STAGE => Some(k - P_REVUE),
        256..=258 => Some(k - P_REVUE2 + 4),
        P_REVUE3..P_BOLSTER => Some(k - P_REVUE3 + 7),
        P_REVUE4..N_PROPS => Some(k - P_REVUE4 + 10),
        _ => None,
    }
}

type V2 = (f32, f32);
/// Is `q` within `r` of the line from a to b?
pub(super) fn by(q: V2, a: V2, b: V2, r: f32) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    (q.0 - a.0 - dx * t).hypot(q.1 - a.1 - dy * t) < r
}
pub(super) fn along(q: V2, v: &[V2], r: f32) -> bool {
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
/// What each of them is called, and who did them.
pub const PAINTINGS: usize = 15;
pub const TITLES: [(&str, &str); PAINTINGS] = [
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
    (
        "Samira, Turning",
        "Oils. The painter asked her to hold still. She asked him to paint faster.",
    ),
    (
        "The Low Tide",
        "Oils, with some sand in them. Jaciara, on the Palm Strand, before anybody was up.",
    ),
    (
        "The Fourth Bell",
        "Sent from Kanakpur, by a dancer there, to say good luck. There are a hundred bells on each foot; he has put them all in.",
    ),
    (
        "Chandni, in the Ninth Turn",
        "Gum and gold on paper. There are four hundred mirrors in the skirt; and in one of them, if one looks, there is a very small painter.",
    ),
    (
        "The First Rain",
        "Gum on paper. Megha went out in it, and he had to follow her with an umbrella and the paints.",
    ),
    (
        "Two Friends upon a Terrace",
        "Gum and silver. Bijli and Saloni, at three in the morning, when they ought to have been asleep.",
    ),
    (
        "The Falling Petals",
        "Berry-juice and snow, on bark. The painter waited eleven years for the wind to be right. She was not even tired.",
    ),
    (
        "The Evening Star",
        "Ground starglass, on silk. If one comes back at dusk, it has moved a little to the west.",
    ),
    (
        "Three upon the Water",
        "Moonsilver, and a very steady boat. There were four of them. The fourth was laughing.",
    ),
    (
        "Mirewen, When She Was Young",
        "Egg and gold leaf. She was six hundred; and is a little vexed that people say how like her daughter she looks.",
    ),
    (
        "Four upon the Water",
        "Moonsilver, and sixty-one years. He has put in the barrel. He has also put in his own sleeve.",
    ),
];
/// Painting `k` seen from close to: a page's worth, `w` by `h`, RGB, on the
/// wall of the house.
pub fn close_to(k: usize, w: usize, h: usize) -> Vec<[f32; 3]> {
    let rgb = |c: u32| [24, 16, 8].map(|s| (c >> s & 255) as f32);
    let elves = usize::from(k >= 10);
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
                [0x6a4818ff, 0x5c6890ff][elves]
            } else if out < 6.0 {
                [0xd8a840ff, 0xc8d4ecff][elves]
            } else if (x / 11.0) as i32 % 2 == 0 {
                [0x5a1c28ff, 0x24346cff][elves]
            } else {
                [0x4c1622ff, 0x1e2c60ff][elves]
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
        10.. => moonhall::painting(k - 10, x, y),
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
        // turning, with a veil
        4 => {
            let v = [
                (0.1, 0.42),
                (0.06, 0.7),
                (0.2, 0.98),
                (0.46, 1.06),
                (0.66, 0.9),
                (0.7, 0.66),
            ];
            if along(q, &[(0.36, 0.74), (0.24, 0.84), (0.21, 0.97)], 0.026)
                || along(q, &[(0.46, 0.74), (0.58, 0.72), (0.69, 0.68)], 0.026)
            {
                return SKIN_LT;
            }
            if along(q, &v, 0.028) {
                return 0xb8f0f0ff;
            }
            if along(q, &v, 0.05) {
                return 0x58c0d0ff;
            }
            if (y - 0.885).abs() < 0.008 && ((x - 0.4).abs() < 0.013 || (x - 0.445).abs() < 0.013) {
                return 0x201018ff;
            }
            if by(q, (0.415, 0.85), (0.435, 0.85), 0.008) {
                return RED;
            }
            if (y - 0.93).abs() < 0.011 && (x - 0.41).abs() < 0.06 {
                return GOLD;
            }
            if (x - 0.42).hypot(y - 0.88) < 0.05 {
                return SKIN_LT;
            }
            if (x - 0.405).hypot(y - 0.9) < 0.068
                || along(q, &[(0.36, 0.95), (0.27, 0.86), (0.28, 0.66)], 0.03)
            {
                return HAIR;
            }
            if along(q, &[(0.415, 0.83), (0.415, 0.78)], 0.025) {
                return SKIN;
            }
            if by(q, (0.37, 0.72), (0.46, 0.72), 0.05) {
                return if y > 0.735 { 0x70e0e0ff } else { 0x1c8c98ff };
            }
            if by(q, (0.415, 0.67), (0.43, 0.57), 0.05) {
                return if x > 0.42 { SKIN_LT } else { SKIN };
            }
            if by(q, (0.38, 0.535), (0.48, 0.535), 0.045) {
                return if y > 0.55 && ((x * 34.0) as i32 % 2 == 0) {
                    GOLD
                } else {
                    0x1c8c98ff
                };
            }
            for (a, b, c) in [
                (0.4f32, 0.12f32, 0x58c0d0ffu32),
                (0.34, 0.2, 0xb8f0f0ff),
                (0.52, 0.66, 0x58c0d0ff),
                (0.5, 0.58, 0xb8f0f0ff),
            ] {
                if along(
                    q,
                    &[(a, 0.52), ((a + b) / 2.0 + 0.02, 0.3), (b, 0.12)],
                    0.042,
                ) {
                    return c;
                }
            }
            if along(q, &[(0.47, 0.5), (0.47, 0.28), (0.45, 0.09)], 0.034) {
                return if (y - 0.13).abs() < 0.012 {
                    GOLD
                } else {
                    SKIN_LT
                };
            }
            if along(q, &[(0.4, 0.5), (0.35, 0.3), (0.38, 0.09)], 0.034) {
                return if (y - 0.13).abs() < 0.012 { GOLD } else { SKIN };
            }
            if y < 0.07 {
                return 0x5a3428ff;
            }
            // (a hall of arches, by lamplight)
            let a = (x * 2.6).fract() - 0.5;
            if y > 0.62 && (a * 0.38).hypot((y - 0.74) * 0.6) < 0.13 {
                0x3c2050ff
            } else {
                0x8a4430ff
            }
        }
        // by the sea, before anybody was up
        5 => {
            if (x - 0.5).hypot(y - 0.93) < 0.026 {
                return 0xe85070ff;
            }
            if (y - 0.885).abs() < 0.008 && ((x - 0.415).abs() < 0.013 || (x - 0.46).abs() < 0.013)
            {
                return 0x201018ff;
            }
            if by(q, (0.43, 0.85), (0.45, 0.852), 0.008) {
                return RED;
            }
            if (x - 0.435).hypot(y - 0.88) < 0.05 {
                return SKIN_LT;
            }
            if by(q, (0.385, 0.71), (0.47, 0.71), 0.05) {
                return if y > 0.74 { 0xff9878ff } else { 0xe05048ff };
            }
            if along(q, &[(0.37, 0.76), (0.25, 0.8), (0.12, 0.9)], 0.027)
                || along(q, &[(0.48, 0.75), (0.6, 0.8), (0.66, 0.93)], 0.027)
            {
                return SKIN_LT;
            }
            if along(q, &[(0.36, 0.78), (0.42, 0.71), (0.48, 0.78)], 0.018) {
                return if ((x * 40.0) as i32) % 2 == 0 {
                    0xe85070ff
                } else {
                    0xffc0c8ff
                };
            }
            if (x - 0.425).hypot(y - 0.9) < 0.07
                || along(q, &[(0.47, 0.9), (0.52, 0.76), (0.5, 0.56)], 0.042)
            {
                return HAIR;
            }
            if along(q, &[(0.43, 0.83), (0.43, 0.78)], 0.025) {
                return SKIN;
            }
            if by(q, (0.38, 0.715), (0.47, 0.715), 0.046) {
                return 0xf0e8d8ff;
            }
            if by(q, (0.42, 0.67), (0.44, 0.56), 0.049) {
                return if x < 0.43 { SKIN_LT } else { SKIN };
            }
            if x > 0.4 && by(q, (0.42, 0.51), (0.52, 0.45), 0.068) {
                return if (y * 30.0) as i32 % 2 == 0 {
                    0xe85070ff
                } else {
                    0xffc0c8ff
                };
            }
            if by(q, (0.4, 0.53), (0.48, 0.53), 0.045) {
                return 0xe05048ff;
            }
            if along(q, &[(0.41, 0.5), (0.36, 0.3), (0.4, 0.12)], 0.035) {
                return SKIN_LT;
            }
            if along(q, &[(0.48, 0.48), (0.5, 0.3), (0.46, 0.11)], 0.035) {
                return SKIN;
            }
            let wet = 0.17 + 0.02 * (x * 14.0).sin();
            if y < wet {
                return if y > wet - 0.018 {
                    0xf8f0e0ff
                } else {
                    0xe0b880ff
                };
            }
            if y < 0.5 {
                return if ((x * 5.0).sin() * 0.6 + y * 34.0).sin() > 0.86 {
                    0xf8d8b0ff
                } else {
                    0x3c8c9cff
                };
            }
            if (x - 0.16).hypot(y - 0.54) < 0.11 {
                return 0xfff0b8ff;
            }
            mix_to(0xf8b080ff, 0x9878b0ff, ((y - 0.5) * 1.7).min(1.0))
        }
        // from Kanakpur: knees out, one hand up
        6 => {
            const SILK: u32 = 0xb01c38ff;
            const SILK_LT: u32 = 0xe85058ff;
            if along(q, &[(0.47, 0.74), (0.6, 0.86), (0.52, 1.0)], 0.024)
                || along(q, &[(0.31, 0.74), (0.17, 0.73), (0.08, 0.66)], 0.024)
            {
                return if y > 0.98 || x < 0.1 {
                    0xc83028ff
                } else if (x - 0.535).hypot(y - 0.97) < 0.02 || (x - 0.115).abs() < 0.012 {
                    GOLD
                } else {
                    SKIN
                };
            }
            if (y - 0.888).abs() < 0.009 && ((x - 0.365).abs() < 0.016 || (x - 0.415).abs() < 0.016)
            {
                return 0x140c10ff;
            }
            if by(q, (0.38, 0.85), (0.4, 0.85), 0.008) || (x - 0.39).hypot(y - 0.91) < 0.008 {
                return 0xc83028ff;
            }
            if (x - 0.39).abs() < 0.01 && y > 0.92 && y < 0.95 {
                return GOLD;
            }
            if (x - 0.39).hypot(y - 0.88) < 0.054 {
                return if x > 0.39 { SKIN_LT } else { SKIN };
            }
            if (x - 0.39).hypot(y - 0.9) < 0.072 {
                return HAIR;
            }
            let r = (x - 0.39).hypot(y - 0.905);
            if r < 0.092 && y > 0.89 {
                return 0xf8f4e4ff;
            }
            if along(q, &[(0.39, 0.83), (0.39, 0.78)], 0.026)
                || by(q, (0.35, 0.775), (0.43, 0.775), 0.012)
            {
                return if y < 0.785 { GOLD } else { SKIN };
            }
            if along(q, &[(0.33, 0.62), (0.45, 0.76)], 0.03) {
                return SILK;
            }
            if by(q, (0.35, 0.72), (0.43, 0.72), 0.052) {
                return SILK_LT;
            }
            if (y - 0.565).abs() < 0.018 && (x - 0.39).abs() < 0.085 {
                return GOLD;
            }
            if by(q, (0.39, 0.66), (0.39, 0.55), 0.062) {
                return SILK;
            }
            // the pleats, between the knees
            let (dx, dy) = (x - 0.39, 0.56 - y);
            if dy > 0.0 && dy < 0.27 - dx * dx * 1.6 && dx.abs() < dy * 1.0 {
                if dy > 0.235 - dx * dx * 1.6 {
                    return GOLD;
                }
                return if ((dx / dy.max(0.02) * 5.0 + 20.0) as i32) % 2 == 0 {
                    SILK_LT
                } else {
                    SILK
                };
            }
            for s in [-1.0f32, 1.0] {
                let at = |a: f32, b: f32| (0.39 + s * a, b);
                if along(q, &[at(0.24, 0.32), at(0.11, 0.12)], 0.042) {
                    return if y < 0.2 && (y * 36.0) as i32 % 2 == 0 {
                        GOLD
                    } else {
                        SILK
                    };
                }
                if along(q, &[at(0.05, 0.52), at(0.24, 0.32)], 0.05) {
                    return SILK;
                }
                if along(q, &[at(0.11, 0.09), at(0.19, 0.075)], 0.022) {
                    return 0xc83028ff;
                }
            }
            if y < 0.065 {
                return 0xc89860ff;
            }
            // (a painted arch, with a border of flowers)
            let a = (x - 0.39).hypot((y - 0.7).max(0.0) * 0.95);
            if a < 0.31 {
                0xf0c878ff
            } else if a < 0.34 {
                if ((x + y) * 26.0) as i32 % 2 == 0 {
                    0xe07828ff
                } else {
                    0xf8e0a0ff
                }
            } else {
                0x1c5a64ff
            }
        }
        // a skirt of mirrors, wide open
        7 => {
            const PINK_DK: u32 = 0xd01868ff;
            const PINK_LT: u32 = 0xff70a0ff;
            const SUN: u32 = 0xf0a020ff;
            // the bodice first of all
            if by(q, (0.35, 0.765), (0.43, 0.765), 0.047) {
                return if y < 0.735 {
                    GOLD
                } else if y > 0.785 {
                    PINK_LT
                } else {
                    PINK_DK
                };
            }
            if along(q, &[(0.45, 0.79), (0.56, 0.87), (0.45, 1.03)], 0.023)
                || along(q, &[(0.33, 0.79), (0.2, 0.78), (0.07, 0.83)], 0.023)
            {
                let far = (x - 0.39).hypot(y - 0.79);
                return if y > 1.01 || x < 0.09 {
                    0xc83028ff
                } else if far > 0.2 && far < 0.27 && (far * 60.0) as i32 % 2 == 0 {
                    GOLD
                } else {
                    SKIN_LT
                };
            }
            if (y - 0.927).abs() < 0.008 && ((x - 0.365).abs() < 0.014 || (x - 0.41).abs() < 0.014)
            {
                return 0x140c10ff;
            }
            if by(q, (0.378, 0.893), (0.398, 0.893), 0.008) || (x - 0.388).hypot(y - 0.945) < 0.008
            {
                return 0xc83028ff;
            }
            if (x - 0.388).hypot(y - 0.92) < 0.048 {
                return SKIN_LT;
            }
            if (x - 0.388).hypot(y - 0.935) < 0.064 {
                return if (x - 0.388).abs() < 0.01 { GOLD } else { HAIR };
            }
            // (the plait, flying)
            let plait = [(0.33, 0.93), (0.22, 0.94), (0.12, 0.99), (0.07, 1.07)];
            if along(q, &plait, 0.022) {
                return if (x * 30.0) as i32 % 3 == 0 {
                    0xf8f4e4ff
                } else {
                    HAIR
                };
            }
            if by(q, (0.39, 0.87), (0.39, 0.82), 0.024) {
                return if y < 0.835 { GOLD } else { SKIN };
            }
            if by(q, (0.39, 0.71), (0.39, 0.61), 0.046) {
                return if x > 0.39 { SKIN_LT } else { SKIN };
            }
            // the skirt, a wheel seen a little from below
            let (dx, dy) = ((x - 0.39) / 0.36, (y - 0.4) / 0.2);
            let r = dx.hypot(dy);
            let gore = (dx.atan2(dy - 0.55) / TAU * 26.0).floor() as i32;
            let cone = y > 0.4 && y < 0.6 && (x - 0.39).abs() < 0.05 + (0.6 - y) * 1.5;
            if y > 0.575 && y < 0.6 && (x - 0.39).abs() < 0.065 {
                return GOLD;
            }
            if r < 1.0 || cone {
                if r > 0.93 && y < 0.42 {
                    return GOLD;
                }
                let e = (r * 9.0) as i32;
                if e == 6 && (gore + e) % 2 == 0 {
                    return 0xe8f8ffff;
                }
                return [PINK_DK, PINK_LT, PINK_DK, SUN][gore.rem_euclid(4) as usize];
            }
            for (a, c) in [(0.36f32, SKIN), (0.43, SKIN_LT)] {
                if along(q, &[(a, 0.22), (a + 0.01, 0.08)], 0.027) {
                    return if (y * 40.0) as i32 % 2 == 0 && y < 0.16 {
                        GOLD
                    } else {
                        c
                    };
                }
            }
            if y < 0.065 {
                return if (x * 13.0).fract() < 0.5 {
                    0xe8dcc0ff
                } else {
                    0xb0483cff
                };
            }
            // a wall of little mirrors in plaster
            let (a, b) = ((x * 9.0).fract() - 0.5, (y * 9.0).fract() - 0.5);
            if a.abs() + b.abs() < 0.24 {
                0xc8e8f0ff
            } else if a.abs() + b.abs() < 0.36 {
                GOLD
            } else {
                0x14506cff
            }
        }
        // out in the first rain
        8 => {
            const TEAL: u32 = 0x089088ff;
            const TEAL_LT: u32 = 0x40d8c8ff;
            if by(q, (0.36, 0.735), (0.45, 0.735), 0.05) {
                return if y < 0.71 {
                    GOLD
                } else if y > 0.755 {
                    TEAL_LT
                } else {
                    TEAL
                };
            }
            if along(q, &[(0.34, 0.77), (0.24, 0.87), (0.3, 1.02)], 0.026)
                || along(q, &[(0.47, 0.77), (0.58, 0.87), (0.53, 1.02)], 0.026)
            {
                return if y > 1.0 {
                    0xc83028ff
                } else if (0.92..0.97).contains(&y) && (y * 60.0) as i32 % 2 == 0 {
                    GOLD
                } else {
                    SKIN_LT
                };
            }
            // (her face up, her eyes shut)
            if by(q, (0.375, 0.9), (0.395, 0.905), 0.006)
                || by(q, (0.425, 0.905), (0.445, 0.9), 0.006)
            {
                return 0x140c10ff;
            }
            if by(q, (0.4, 0.865), (0.42, 0.865), 0.009) {
                return RED;
            }
            if (x - 0.41).hypot(y - 0.89) < 0.052 {
                return SKIN_LT;
            }
            if (x - 0.41).hypot(y - 0.9) < 0.07
                || along(q, &[(0.47, 0.88), (0.51, 0.7), (0.5, 0.48)], 0.034)
            {
                return HAIR;
            }
            if by(q, (0.41, 0.84), (0.41, 0.79), 0.025) {
                return SKIN;
            }
            if by(q, (0.405, 0.68), (0.39, 0.57), 0.05) {
                return if x < 0.4 { SKIN_LT } else { SKIN };
            }
            if by(q, (0.34, 0.545), (0.45, 0.525), 0.046) {
                let c = (x * 40.0) as i32 % 2 == 0;
                return if y > 0.55 || (y > 0.52 && c) {
                    GOLD
                } else {
                    TEAL
                };
            }
            if along(q, &[(0.4, 0.52), (0.42, 0.34), (0.36, 0.17)], 0.05) {
                return if y < 0.15 {
                    GOLD
                } else if x > 0.41 - (0.34 - y).max(0.0) * 0.3 {
                    TEAL
                } else {
                    TEAL_LT
                };
            }
            if along(q, &[(0.45, 0.5), (0.53, 0.32), (0.49, 0.09)], 0.036) {
                return if (0.1..0.17).contains(&y) && (y * 50.0) as i32 % 2 == 0 {
                    GOLD
                } else {
                    SKIN
                };
            }
            if along(q, &[(0.35, 0.5), (0.29, 0.31), (0.31, 0.09)], 0.036) {
                return if (0.1..0.17).contains(&y) && (y * 50.0) as i32 % 2 == 0 {
                    GOLD
                } else {
                    SKIN_LT
                };
            }
            // the rain, and rings in the water she stands in
            if (x * 19.0 + y * 4.0).fract() < 0.13
                && ((x * 19.0 + y * 4.0).floor() * 0.37 + y * 3.1).fract() < 0.5
            {
                return 0xa8c8e8ff;
            }
            if y < 0.15 {
                let r = ((x - 0.4) / 0.13).hypot((y - 0.075) / 0.028);
                return if (r - 1.0).abs() < 0.16 || (r - 2.0).abs() < 0.12 {
                    0xb0d0e8ff
                } else {
                    0x2c5068ff
                };
            }
            for (cx, w) in [(0.05f32, 0.1f32), (0.2, 0.07), (0.62, 0.08), (0.76, 0.1)] {
                if y < 0.34 - w && (x - cx).abs() < w || (x - cx).hypot(y - 0.34 + w) < w {
                    return 0x1c4838ff;
                }
            }
            for (cx, cy, r) in [
                (0.1f32, 1.08f32, 0.13f32),
                (0.32, 1.13, 0.11),
                (0.56, 1.1, 0.12),
                (0.74, 1.05, 0.12),
            ] {
                if (x - cx).hypot(y - cy) < r {
                    return 0x343c5cff;
                }
            }
            mix_to(0x6c8c9cff, 0x3c4c78ff, ((y - 0.15) * 1.1).min(1.0))
        }
        // two of them by night, one dancing and one with a lute
        9 => {
            // she who dances: her bodice, before her arms
            if by(q, (0.23, 0.74), (0.3, 0.74), 0.038) {
                return if y < 0.72 { GOLD } else { 0xe07010ff };
            }
            if along(q, &[(0.32, 0.77), (0.41, 0.84), (0.35, 0.97)], 0.019)
                || along(q, &[(0.21, 0.76), (0.13, 0.69), (0.05, 0.75)], 0.019)
            {
                return if y > 0.955 || x < 0.06 {
                    0xc83028ff
                } else {
                    SKIN_LT
                };
            }
            if (y - 0.882).abs() < 0.008 && ((x - 0.262).abs() < 0.009 || (x - 0.297).abs() < 0.007)
            {
                return 0x140c10ff;
            }
            if (x - 0.275).hypot(y - 0.875) < 0.041 {
                return SKIN_LT;
            }
            if (x - 0.268).hypot(y - 0.888) < 0.056
                || along(q, &[(0.23, 0.87), (0.18, 0.76), (0.17, 0.6)], 0.017)
            {
                return HAIR;
            }
            if by(q, (0.268, 0.84), (0.266, 0.79), 0.021) {
                return SKIN;
            }
            if by(q, (0.265, 0.7), (0.27, 0.62), 0.036) {
                return if x > 0.265 { SKIN_LT } else { SKIN };
            }
            if y < 0.605 && y > 0.17 && (x - 0.27).abs() < 0.045 + (0.605 - y) * 0.42 {
                if y > 0.585 || y < 0.195 {
                    return GOLD;
                }
                let g = ((x - 0.27) / (0.045 + (0.605 - y) * 0.42) * 3.5 + 8.0) as i32;
                if (y - 0.28).abs() < 0.012 && g % 2 == 0 {
                    return 0xe8f8ffff;
                }
                return [0xe07010ff, 0xffb040ff][g as usize % 2];
            }
            if by(q, (0.23, 0.17), (0.23, 0.13), 0.02) || by(q, (0.31, 0.17), (0.31, 0.13), 0.02) {
                return SKIN;
            }
            // she who plays, sitting
            if by(q, (0.44, 0.24), (0.72, 0.5), 0.013) {
                return 0xd8a860ff;
            }
            if (x - 0.47).hypot(y - 0.27) < 0.066 {
                return if (x - 0.47).hypot(y - 0.27) < 0.02 {
                    0x4c2818ff
                } else {
                    0xb87838ff
                };
            }
            if along(q, &[(0.54, 0.46), (0.5, 0.36), (0.48, 0.28)], 0.019)
                || along(q, &[(0.62, 0.47), (0.69, 0.42), (0.67, 0.46)], 0.019)
            {
                return SKIN;
            }
            if by(q, (0.55, 0.45), (0.61, 0.45), 0.037) {
                return if y < 0.43 { GOLD } else { 0x7030b0ff };
            }
            if by(q, (0.58, 0.4), (0.58, 0.33), 0.034) {
                return SKIN_LT;
            }
            if (x - 0.57).hypot(y - 0.57) < 0.04 {
                return if (y - 0.575).abs() < 0.007
                    && ((x - 0.55).abs() < 0.01 || (x - 0.58).abs() < 0.01)
                {
                    0x140c10ff
                } else {
                    SKIN_LT
                };
            }
            if (x - 0.58).hypot(y - 0.582) < 0.055 || by(q, (0.63, 0.57), (0.66, 0.36), 0.018) {
                return HAIR;
            }
            if by(q, (0.58, 0.53), (0.58, 0.48), 0.02) {
                return SKIN;
            }
            if by(q, (0.5, 0.2), (0.69, 0.2), 0.055) || by(q, (0.58, 0.3), (0.58, 0.22), 0.055) {
                return if (x * 22.0 + y * 9.0) as i32 % 2 == 0 {
                    0x7030b0ff
                } else {
                    0xb878f0ff
                };
            }
            // the terrace, its rail, the river and the moon
            if y < 0.15 {
                return if ((x * 8.0) as i32 + (y * 14.0) as i32) % 2 == 0 {
                    0xe0dce8ff
                } else {
                    0xa8a4c0ff
                };
            }
            if (0.31..0.335).contains(&y)
                || (0.15..0.17).contains(&y)
                || (y < 0.31 && (x * 16.0).fract() < 0.3)
            {
                return 0xc8c4d8ff;
            }
            let m = (x - 0.56).hypot(y - 0.93);
            if m < 0.1 {
                return 0xf8f4dcff;
            }
            if y < 0.42 {
                return if (x - 0.56).abs() < 0.08 && (y * 45.0) as i32 % 2 == 0 {
                    0xe8ecf8ff
                } else {
                    0x28407cff
                };
            }
            if (x * 37.0 + (y * 41.0).floor() * 0.61).fract() < 0.035 && (y * 41.0).fract() < 0.45 {
                return 0xd8e0ffff;
            }
            mix_to(
                0x3c5090ff,
                0x141c48ff,
                ((y - 0.42) * 1.8 - (0.2 - m).max(0.0)).clamp(0.0, 1.0),
            )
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
pub(super) fn mix_to(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * t) as u32) << s
    };
    ch(24) | ch(16) | ch(8) | 255
}
