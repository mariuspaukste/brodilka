//! What stands about in the warm lands: Rome and its port, the cities of
//! the tropics, and the desert. In two sheets of their own, baked when
//! first wanted, as China's are (`bake/china.rs`): small things, and great
//! ones (a merchant ship, a lighthouse, a harbour crane) in frames twice
//! the size. In tiles, facing +x.
use super::china::Sheet;
use super::china::{arc, ball, bx, chain, deck, hull, pr, ring, sheet, B, P};
use super::*;
use crate::render::h2;
use std::f32::consts::{PI, TAU};

// ---- the small sheet. Rome's:
pub const W_AMPHORAE: usize = 0;
pub const W_THERMO: usize = 1; // a cook-shop's counter, its jars let in
pub const W_ROMSTALL: usize = 2; // bread and fruit, fish
pub const W_EAGLE: usize = 4;
pub const W_PRESS: usize = 5;
pub const W_TREADING: usize = 6;
pub const W_RUIN: usize = 7;
pub const W_LITTER: usize = 8;
pub const W_ALTAR: usize = 9;
pub const W_MODIUS: usize = 10; // open sacks, and the measure
pub const W_HERM: usize = 11;
pub const W_SUNDIAL: usize = 12;
// the tropics':
pub const W_SPICES: usize = 13;
pub const W_DYED: usize = 14;
pub const W_GARLANDS: usize = 15;
pub const W_ZEBU: usize = 16;
pub const W_COBRA: usize = 17; // 3 frames of its swaying
pub const W_LAMPTREE: usize = 20;
pub const W_PARASOL: usize = 21;
pub const W_RIVERBOAT: usize = 22;
pub const W_BRASS: usize = 23;
// the desert's:
pub const W_RUGS: usize = 24;
pub const W_CENSER: usize = 25;
pub const W_OLIBANUM: usize = 26; // the tree that weeps it
pub const W_WATERJARS: usize = 27;
pub const W_FALCON: usize = 28;
pub const W_COFFEE: usize = 29;
pub const W_SADDLE: usize = 30;
pub const W_DATES: usize = 31;
pub const N_WARM: usize = 32;
/// from here on the pictures are on the great sheet
pub const W_GREAT: usize = 64;
pub const WG_CORBITA: usize = 64;
pub const WG_PHAROS: usize = 65;
pub const WG_ARCH: usize = 66;
pub const WG_CRANE: usize = 67;
pub const WG_TENT: usize = 68;
pub const WG_BANYAN: usize = 69;
pub const WG_OBELISK: usize = 70;
pub const WG_AWNING: usize = 71; // a sail of cloth over a street
pub const N_WARM_GREAT: usize = 8;

const WOOD: u32 = 0x7a5432ff;
const WOOD_DK: u32 = 0x4a3020ff;
const MARBLE: u32 = 0xe8e2d4ff;
const MARBLE_DK: u32 = 0xb8b0a0ff;
const TRAV: u32 = 0xcdb68eff;
const TRAV_DK: u32 = 0x9a8460ff;
const BRICK: u32 = 0xa4583aff;
const CLAY: u32 = 0xc07848ff;
const CLAY_DK: u32 = 0x8a4e30ff;
const RED: u32 = 0xa82a24ff;
const CREAM: u32 = 0xf0e6ccff;
const GOLD: u32 = 0xe0b040ff;
const BRASS: u32 = 0xc89a44ff;
const IRON: u32 = 0x5a5e66ff;
const LINEN: u32 = 0xe8dcc0ff;
const GOATHAIR: u32 = 0x3a2e28ff;

pub fn small_sheet() -> Sheet {
    sheet(N_WARM, PROP_FW, PROP_FH, PROP_ANCHOR, small)
}
pub fn great_sheet() -> Sheet {
    sheet(
        N_WARM_GREAT,
        GREAT_FW,
        GREAT_FH,
        super::china::CHINA_GREAT_ANCHOR,
        great,
    )
}

fn small(k: usize) -> (P, B) {
    let (mut p, mut b) = (vec![], vec![]);
    let (pp, bb) = (&mut p, &mut b);
    match k {
        W_AMPHORAE => amphorae(pp, bb),
        W_THERMO => thermopolium(pp, bb),
        2 | 3 => rom_stall(pp, bb, k - W_ROMSTALL),
        W_EAGLE => eagle(pp),
        W_PRESS => press(pp, bb),
        W_TREADING => treading(pp),
        W_RUIN => ruin(pp, bb),
        W_LITTER => litter(pp, bb),
        W_ALTAR => altar(pp, bb),
        W_MODIUS => modius(pp),
        W_HERM => herm(pp, bb),
        W_SUNDIAL => sundial(pp, bb),
        W_SPICES => spices(pp, bb),
        W_DYED => dyed(pp),
        W_GARLANDS => garlands(pp, bb),
        W_ZEBU => zebu(pp),
        17..=19 => cobra(pp, k - W_COBRA),
        W_LAMPTREE => lamp_tree(pp, bb),
        W_PARASOL => parasol(pp, bb),
        W_RIVERBOAT => river_boat(pp),
        W_BRASS => brass(pp, bb),
        W_RUGS => rugs(pp),
        W_CENSER => censer(pp, bb),
        W_OLIBANUM => olibanum(pp),
        W_WATERJARS => water_jars(pp),
        W_FALCON => falcon(pp),
        W_COFFEE => coffee(pp),
        W_SADDLE => saddle(pp),
        _ => dates(pp),
    }
    // (what stands widest is set back a little, clear of the frame's edge)
    let back = BACK.iter().find(|v| v.0 == k).map_or(0.0, |v| v.1);
    for v in &mut p {
        for i in 0..2 {
            (v.a[i], v.b[i]) = (v.a[i] - back, v.b[i] - back);
        }
    }
    for v in &mut b {
        for i in 0..2 {
            v.c[i] -= back;
        }
    }
    (p, b)
}
const BACK: [(usize, f32); 13] = [
    (0, 0.12),
    (1, 0.08),
    (2, 0.16),
    (3, 0.24),
    (5, 0.08),
    (6, 0.16),
    (7, 0.08),
    (10, 0.08),
    (13, 0.20),
    (14, 0.08),
    (15, 0.04),
    (24, 0.16),
    (29, 0.12),
];
fn great(k: usize) -> (P, B) {
    let (mut p, mut b) = (vec![], vec![]);
    let (pp, bb) = (&mut p, &mut b);
    match k + W_GREAT {
        WG_CORBITA => corbita(pp, bb),
        WG_PHAROS => {
            pharos(pp, bb);
            for v in pp.iter_mut() {
                (v.a[2], v.b[2]) = (v.a[2] * 0.84, v.b[2] * 0.84);
            }
            for v in bb.iter_mut() {
                (v.c[2], v.h[2]) = (v.c[2] * 0.84, v.h[2] * 0.84);
            }
        }
        WG_ARCH => {
            arch(pp, bb);
            // (wide enough for a street of two tiles, and set over its middle)
            for v in pp.iter_mut() {
                (v.a[1], v.b[1]) = (v.a[1] * 1.34 + 0.5, v.b[1] * 1.34 + 0.5);
            }
            for v in bb.iter_mut() {
                (v.c[1], v.h[1]) = (v.c[1] * 1.34 + 0.5, v.h[1] * 1.34);
            }
        }
        WG_CRANE => crane(pp, bb),
        WG_TENT => tent(pp),
        WG_BANYAN => banyan(pp),
        WG_OBELISK => obelisk(pp, bb),
        _ => awning(pp),
    }
    (p, b)
}

/// A flat round thing, `h` thick.
fn cyl(p: &mut P, c: V3, r: f32, h: f32, color: u32, mat: Mat) {
    let th = (h * 0.6).max(0.02);
    let mut q = r - th * 0.5;
    while q > 0.0 {
        ring(
            p,
            [c[0], c[1], c[2] + h * 0.5],
            q,
            th.max(0.035),
            color,
            mat,
        );
        q -= th.max(0.035) * 1.5;
    }
    ball(p, [c[0], c[1], c[2] + h * 0.5], th.max(0.04), color, mat);
}
/// A turned pot: rings of the radius `r(t)` from `z0` to `z1`.
fn pot(p: &mut P, c: V3, h: f32, n: usize, r: impl Fn(f32) -> f32, color: u32, mat: Mat) {
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let q = [c[0], c[1], c[2] + h * t];
        ball(p, q, r(t).max(0.012), color, mat);
    }
}
/// An amphora, leaning by (lx, ly) at the top.
fn amphora(p: &mut P, c: V3, lx: f32, ly: f32, s: f32, color: u32) {
    let at = |t: f32| [c[0] + lx * t, c[1] + ly * t, c[2] + 0.92 * s * t];
    for k in 0..=12 {
        let t = k as f32 / 12.0;
        let r = if t < 0.66 {
            0.03 + 0.13 * (t / 0.66 * 2.7).sin().max(0.0).powf(0.8)
        } else {
            0.052
        };
        ball(p, at(t), r * s, color, Mat::Matte);
    }
    ball(p, at(1.03), 0.075 * s, CLAY_DK, Mat::Matte);
    for d in [-1.0f32, 1.0] {
        let (a, b) = (at(0.96), at(0.62));
        let m = at(0.86);
        let o = [m[0], m[1] + d * 0.13 * s, m[2]];
        pr(p, a, o, 0.022 * s, 0.022 * s, CLAY_DK, Mat::Matte);
        pr(
            p,
            o,
            [b[0], b[1] + d * 0.1 * s, b[2]],
            0.022 * s,
            0.022 * s,
            CLAY_DK,
            Mat::Matte,
        );
    }
}
/// A striped awning on four poles over a counter.
fn striped(p: &mut P, a: u32, c: u32, front: f32, back: f32) {
    for (x, y) in [
        (0.4f32, 0.74f32),
        (0.4, -0.74),
        (-0.36, 0.74),
        (-0.36, -0.74),
    ] {
        let h = if x > 0.0 { front } else { back };
        pr(p, [x, y, 0.0], [x, y, h], 0.028, 0.028, WOOD_DK, Mat::Wood);
    }
    for k in 0..18 {
        let y = -0.84 + k as f32 * 0.0985;
        let sag = 0.05 * (k as f32 * 0.7).sin().abs();
        chain(
            p,
            &[
                [-0.44, y, back + 0.03],
                [0.0, y, (front + back) / 2.0 - sag],
                [0.5, y, front + 0.02],
                [0.54, y, front - 0.13 - 0.03 * (k % 2) as f32],
            ],
            0.054,
            0.046,
            if (k / 2) % 2 == 0 { a } else { c },
            Mat::Cloth,
        );
    }
}
fn counter(b: &mut B, top: u32, body: u32) {
    bx(b, [0.0, 0.0, 0.22], [0.3, 0.7, 0.22], 0.0, body, Mat::Wood);
    bx(
        b,
        [0.0, 0.0, 0.46],
        [0.35, 0.74, 0.035],
        0.0,
        top,
        Mat::Wood,
    );
}
fn heap(p: &mut P, c: V3, r: f32, h: f32, color: u32, dark: u32) {
    for k in 0..16 {
        let t = k as f32 / 15.0;
        let a = k as f32 * 2.4;
        let d = r * (1.0 - t) * 0.72;
        ball(
            p,
            [c[0] + a.cos() * d, c[1] + a.sin() * d, c[2] + h * t],
            0.05 + r * 0.3 * (1.0 - t),
            if k % 4 == 1 { dark } else { color },
            Mat::Matte,
        );
    }
}

// -------------------------------------------------------------------- Rome

fn amphorae(p: &mut P, b: &mut B) {
    // a rack, two rows deep, and one that has fallen
    for x in [-0.34f32, 0.3] {
        bx(b, [x, 0.0, 0.42], [0.03, 0.72, 0.035], 0.0, WOOD, Mat::Wood);
        for y in [-0.7f32, 0.0, 0.7] {
            pr(
                p,
                [x, y, 0.0],
                [x, y, 0.5],
                0.032,
                0.032,
                WOOD_DK,
                Mat::Wood,
            );
        }
    }
    let c = [CLAY, 0xb06a40ff, 0xd08c5cff, 0xc8a078ff];
    for k in 0..8 {
        let x = if k < 4 { -0.16 } else { 0.14 };
        let y = -0.53 + (k % 4) as f32 * 0.35 + if k < 4 { 0.0 } else { 0.05 };
        amphora(
            p,
            [x, y, 0.02],
            -0.06,
            0.02 * (k as f32).sin(),
            1.0,
            c[k * 5 % 4],
        );
    }
    let v = arc(10, |t| [0.5, -0.5 + t * 0.8, 0.12]);
    for (k, w) in v.windows(2).enumerate() {
        let r = 0.03 + 0.11 * (k as f32 / 6.6 * 2.7).sin().max(0.05);
        pr(p, w[0], w[1], r, r, c[1], Mat::Matte);
    }
    ball(p, [0.62, 0.42, 0.02], 0.16, 0x5a1a24ff, Mat::Matte);
}

fn thermopolium(p: &mut P, b: &mut B) {
    // a counter of patched marble with jars let into it, soup in them
    bx(b, [0.0, 0.0, 0.3], [0.3, 0.8, 0.3], 0.0, BRICK, Mat::Matte);
    bx(
        b,
        [0.02, 0.0, 0.63],
        [0.36, 0.86, 0.04],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    for (k, y) in [-0.66f32, -0.34, -0.02, 0.3, 0.62].into_iter().enumerate() {
        let c = [
            0x8a3a30ffu32,
            0xd0c4a8ff,
            0x4a6a54ff,
            0xb88a50ff,
            0x7a7e88ff,
        ][k];
        bx(
            b,
            [0.31, y, 0.3 + 0.05 * (k % 2) as f32],
            [0.012, 0.13, 0.17],
            0.0,
            c,
            Mat::Matte,
        );
    }
    for (k, y) in [-0.55f32, -0.05, 0.45].into_iter().enumerate() {
        ring(p, [0.0, y, 0.68], 0.16, 0.035, CLAY, Mat::Matte);
        let c = [0x9a5a28ffu32, 0x4a6a30ff, 0xd8b060ff][k];
        cyl(p, [0.0, y, 0.63], 0.14, 0.02, c, Mat::Matte);
        pr(
            p,
            [0.03, y + 0.02, 0.68],
            [0.16, y + 0.1, 0.95],
            0.018,
            0.022,
            WOOD,
            Mat::Wood,
        );
    }
    // the shelf behind, cups on it; loaves and an oil lamp
    bx(
        b,
        [-0.42, 0.0, 0.98],
        [0.1, 0.72, 0.025],
        0.0,
        WOOD,
        Mat::Wood,
    );
    for y in [-0.7f32, 0.7] {
        pr(
            p,
            [-0.42, y, 0.0],
            [-0.42, y, 1.3],
            0.035,
            0.03,
            WOOD_DK,
            Mat::Wood,
        );
    }
    for k in 0..6 {
        let y = -0.55 + k as f32 * 0.22;
        pot(
            p,
            [-0.42, y, 1.03],
            0.14,
            4,
            |t| 0.045 + 0.03 * t,
            [CLAY, CLAY_DK, MARBLE_DK][k % 3],
            Mat::Matte,
        );
    }
    for (x, y) in [(0.2f32, -0.32f32), (0.16, 0.2), (0.24, 0.24)] {
        ball(p, [x, y, 0.71], 0.075, 0xc88a40ff, Mat::Matte);
    }
}

fn rom_stall(p: &mut P, b: &mut B, v: usize) {
    counter(b, WOOD, if v == 0 { 0x8a5c36ff } else { 0x5c6a6cff });
    let (a, c) = if v == 0 {
        (RED, CREAM)
    } else {
        (0x2c6a78ff, CREAM)
    };
    striped(p, a, c, 1.36, 1.62);
    if v == 0 {
        // round loaves scored in eight, figs, grapes, lemons
        for k in 0..6 {
            let (x, y) = (-0.16 + (k % 2) as f32 * 0.2, -0.56 + (k / 2) as f32 * 0.22);
            pr(
                p,
                [x, y, 0.53],
                [x, y, 0.58],
                0.09,
                0.07,
                0xc08440ff,
                Mat::Matte,
            );
            ball(p, [x, y, 0.65], 0.025, 0x8a5424ff, Mat::Matte);
        }
        for k in 0..20 {
            let h = |q| h2(k, 3, q);
            let (x, y) = (
                -0.22 + h(1) * 0.42,
                0.14 + (k / 10) as f32 * 0.27 + h(2) * 0.18,
            );
            let c = if k < 10 { 0x6a2a5aff } else { 0xe8c038ff };
            ball(
                p,
                [x, y, 0.53 + h(3) * 0.06],
                if k < 10 { 0.045 } else { 0.06 },
                c,
                Mat::Hair,
            );
        }
    } else {
        // fish on wet leaves, an octopus over the edge, a tub of oysters
        for k in 0..7 {
            let y = -0.6 + k as f32 * 0.15;
            let c = [0x9ab0b8ffu32, 0xd08a78ff, 0x7a98a8ff][k % 3];
            pr(
                p,
                [-0.2, y, 0.54],
                [0.04, y + 0.02, 0.55],
                0.03,
                0.06,
                c,
                Mat::Metal,
            );
            pr(
                p,
                [0.04, y + 0.02, 0.55],
                [0.2, y + 0.03, 0.54],
                0.06,
                0.012,
                c,
                Mat::Metal,
            );
            pr(
                p,
                [0.2, y + 0.03, 0.54],
                [0.26, y + 0.08, 0.55],
                0.015,
                0.03,
                c,
                Mat::Metal,
            );
        }
        ball(p, [0.12, 0.6, 0.58], 0.09, 0xa85a60ff, Mat::Hair);
        for k in 0..5 {
            let y = 0.48 + k as f32 * 0.06;
            let v = arc(5, |t| {
                [0.2 + 0.19 * (t * 2.0).min(1.0), y, 0.54 - 0.3 * t * t]
            });
            chain(p, &v, 0.03, 0.012, 0xb86a6cff, Mat::Hair);
        }
        cyl(p, [0.62, 0.5, 0.0], 0.17, 0.2, WOOD, Mat::Wood);
        for k in 0..9 {
            let a = k as f32 * 2.4;
            ball(
                p,
                [0.62 + a.cos() * 0.1, 0.5 + a.sin() * 0.1, 0.36],
                0.05,
                0xb0b4a8ff,
                Mat::Matte,
            );
        }
    }
}

fn eagle(p: &mut P) {
    // the legion's standard: discs, a wreath, the red flag, the eagle
    pr(
        p,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 2.35],
        0.035,
        0.03,
        WOOD_DK,
        Mat::Wood,
    );
    for k in 0..4 {
        let z = 0.95 + k as f32 * 0.2;
        pr(
            p,
            [0.03, 0.0, z],
            [0.06, 0.0, z],
            0.095,
            0.085,
            if k % 2 == 0 { GOLD } else { BRASS },
            Mat::Metal,
        );
    }
    let v = arc(16, |t| {
        [0.05, (t * TAU).cos() * 0.13, 1.88 + (t * TAU).sin() * 0.13]
    });
    chain(p, &v, 0.035, 0.035, 0x5a8a3cff, Mat::Leaf);
    pr(
        p,
        [0.0, -0.32, 2.1],
        [0.0, 0.32, 2.1],
        0.025,
        0.025,
        GOLD,
        Mat::Metal,
    );
    for k in 0..11 {
        let y = -0.3 + k as f32 * 0.06;
        let c = if (3..=7).contains(&k) {
            0xb83028ff
        } else {
            RED
        };
        chain(
            p,
            &[
                [0.06, y, 2.07],
                [0.1, y, 1.85],
                [0.07, y, 1.62 - 0.02 * (k % 2) as f32],
            ],
            0.036,
            0.034,
            c,
            Mat::Cloth,
        );
        ball(p, [0.07, y, 1.57], 0.03, GOLD, Mat::Metal);
    }
    pr(
        p,
        [0.0, 0.0, 2.38],
        [0.02, 0.0, 2.56],
        0.07,
        0.05,
        GOLD,
        Mat::Metal,
    );
    pr(
        p,
        [0.03, 0.0, 2.62],
        [0.12, 0.0, 2.61],
        0.05,
        0.015,
        GOLD,
        Mat::Metal,
    );
    for s in [-1.0f32, 1.0] {
        for q in 0..5 {
            let q = q as f32;
            pr(
                p,
                [0.0, s * 0.05, 2.5],
                [-0.02, s * (0.18 + q * 0.05), 2.78 - q * 0.08],
                0.03,
                0.016,
                GOLD,
                Mat::Metal,
            );
        }
    }
}

fn press(p: &mut P, b: &mut B) {
    // a beam pulled down on a stack of rush mats full of olives; the oil
    // runs into a jar
    cyl(p, [0.0, 0.0, 0.05], 0.44, 0.1, TRAV, Mat::Matte);
    ring(p, [0.0, 0.0, 0.22], 0.4, 0.05, TRAV_DK, Mat::Matte);
    for k in 0..6 {
        let z = 0.28 + k as f32 * 0.085;
        cyl(
            p,
            [0.0, 0.0, z],
            0.25,
            0.02,
            [0xb09a58ffu32, 0x8a7a40ff][k % 2],
            Mat::Matte,
        );
    }
    bx(
        b,
        [0.0, 0.0, 0.85],
        [0.26, 0.26, 0.05],
        0.4,
        WOOD_DK,
        Mat::Wood,
    );
    for x in [-0.75f32, 0.72] {
        for y in [-0.14f32, 0.14] {
            pr(p, [x, y, 0.0], [x, y, 1.5], 0.055, 0.05, WOOD_DK, Mat::Wood);
        }
        pr(
            p,
            [x, -0.2, 1.5],
            [x, 0.2, 1.5],
            0.05,
            0.05,
            WOOD,
            Mat::Wood,
        );
    }
    pr(
        p,
        [-0.85, 0.0, 1.22],
        [0.85, 0.0, 0.92],
        0.085,
        0.07,
        WOOD,
        Mat::Wood,
    );
    pr(
        p,
        [0.72, 0.0, 0.25],
        [0.72, 0.0, 0.95],
        0.02,
        0.02,
        LINEN,
        Mat::Matte,
    );
    bx(
        b,
        [0.72, 0.0, 0.17],
        [0.14, 0.16, 0.13],
        0.0,
        TRAV_DK,
        Mat::Matte,
    );
    pr(
        p,
        [0.2, 0.42, 0.2],
        [0.24, 0.62, 0.16],
        0.02,
        0.015,
        0xb8a030ff,
        Mat::Hair,
    );
    pot(
        p,
        [0.26, 0.72, 0.0],
        0.34,
        8,
        |t| 0.07 + 0.11 * (t * 2.9).sin(),
        CLAY,
        Mat::Matte,
    );
}

fn treading(p: &mut P) {
    // a vat of grapes to be trodden, baskets of them beside it
    for k in 0..26 {
        let a = k as f32 / 26.0 * TAU;
        let (x, y) = (a.cos() * 0.56, a.sin() * 0.56);
        pr(
            p,
            [x, y, 0.05],
            [x * 1.05, y * 1.05, 0.46],
            0.07,
            0.07,
            if k % 3 == 0 { WOOD_DK } else { WOOD },
            Mat::Wood,
        );
    }
    for z in [0.14f32, 0.38] {
        ring(p, [0.0, 0.0, z], 0.63, 0.02, IRON, Mat::Metal);
    }
    cyl(p, [0.0, 0.0, 0.25], 0.5, 0.05, 0x4a1430ff, Mat::Matte);
    for k in 0..46 {
        let a = k as f32 * 2.4;
        let d = 0.47 * (k as f32 / 46.0).sqrt();
        let c = [0x5a1e44ffu32, 0x7a2a56ff, 0x3e1434ff][k % 3];
        ball(
            p,
            [a.cos() * d, a.sin() * d, 0.36 + 0.03 * h2(k as i32, 1, 1)],
            0.06,
            c,
            Mat::Hair,
        );
    }
    pr(
        p,
        [0.6, -0.2, 0.1],
        [0.78, -0.26, 0.05],
        0.03,
        0.025,
        WOOD_DK,
        Mat::Wood,
    );
    ball(p, [0.8, -0.27, 0.02], 0.08, 0x6a1a38ff, Mat::Hair);
    for (x, y) in [(-0.3f32, 0.84f32), (0.24, 0.86)] {
        pot(
            p,
            [x, y, 0.0],
            0.24,
            5,
            |t| 0.13 + 0.05 * t,
            0xa8854cff,
            Mat::Matte,
        );
        for k in 0..12 {
            let a = k as f32 * 2.4;
            let d = 0.13 * (k as f32 / 12.0).sqrt();
            let c = if x > 0.0 { 0x9ab040ff } else { 0x5a1e44ff };
            ball(
                p,
                [x + a.cos() * d, y + a.sin() * d, 0.34 - d * 0.3],
                0.048,
                c,
                Mat::Hair,
            );
        }
    }
}

fn fluted(p: &mut P, x: f32, y: f32, z0: f32, z1: f32, r: f32) {
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let (c, s) = (a.cos() * r * 0.8, a.sin() * r * 0.8);
        pr(
            p,
            [x + c, y + s, z0],
            [x + c * 0.9, y + s * 0.9, z1],
            r * 0.3,
            r * 0.27,
            if k % 2 == 0 { MARBLE } else { MARBLE_DK },
            Mat::Matte,
        );
    }
}
fn ruin(p: &mut P, b: &mut B) {
    // two columns, one standing with nothing on it, one down in its drums
    bx(
        b,
        [-0.3, -0.35, 0.06],
        [0.28, 0.28, 0.06],
        0.0,
        MARBLE_DK,
        Mat::Matte,
    );
    fluted(p, -0.3, -0.35, 0.12, 1.75, 0.19);
    ring(p, [-0.3, -0.35, 1.78], 0.17, 0.05, MARBLE, Mat::Matte);
    bx(
        b,
        [-0.3, -0.35, 1.87],
        [0.23, 0.23, 0.05],
        0.15,
        MARBLE,
        Mat::Matte,
    );
    bx(
        b,
        [0.2, 0.42, 0.06],
        [0.28, 0.28, 0.06],
        0.1,
        MARBLE_DK,
        Mat::Matte,
    );
    fluted(p, 0.2, 0.42, 0.12, 0.42, 0.19);
    for (k, x) in [(0i32, 0.18f32), (1, 0.52)] {
        for j in 0..12 {
            let a = j as f32 / 12.0 * TAU;
            let (dy, dz) = (a.cos() * 0.15, a.sin() * 0.15);
            let y = -0.12 - 0.12 * k as f32;
            pr(
                p,
                [x, y + dy, 0.18 + dz],
                [x + 0.26, y + dy + 0.03, 0.18 + dz],
                0.055,
                0.055,
                if j % 2 == 0 { MARBLE } else { MARBLE_DK },
                Mat::Matte,
            );
        }
    }
    for k in 0..16 {
        let (x, y) = (h2(k, 1, 7) * 1.5 - 0.75, h2(k, 2, 7) * 1.5 - 0.75);
        ball(
            p,
            [x, y, 0.03],
            0.05 + 0.03 * h2(k, 3, 7),
            if k % 3 == 0 { 0x6a7a3cff } else { MARBLE_DK },
            Mat::Matte,
        );
    }
    for k in 0..7 {
        let z = 0.2 + k as f32 * 0.16;
        ball(
            p,
            [-0.14 + 0.03 * (z * 9.0).sin(), -0.27, z],
            0.055,
            0x4a6a2cff,
            Mat::Leaf,
        );
    }
}

fn litter(p: &mut P, b: &mut B) {
    // a rich man's lectica, set down on its feet, the curtains half drawn
    for y in [-0.3f32, 0.3] {
        pr(
            p,
            [-0.98, y, 0.42],
            [0.98, y, 0.42],
            0.03,
            0.03,
            WOOD_DK,
            Mat::Wood,
        );
        for x in [-0.98f32, 0.98] {
            ball(p, [x, y, 0.42], 0.045, GOLD, Mat::Metal);
        }
    }
    bx(b, [0.0, 0.0, 0.38], [0.6, 0.3, 0.05], 0.0, WOOD, Mat::Wood);
    bx(
        b,
        [0.0, 0.0, 0.47],
        [0.56, 0.27, 0.05],
        0.0,
        0x7a2048ff,
        Mat::Cloth,
    );
    pr(
        p,
        [-0.42, -0.2, 0.6],
        [-0.42, 0.2, 0.6],
        0.09,
        0.09,
        0xd8a838ff,
        Mat::Cloth,
    );
    for (x, y) in [
        (-0.58f32, -0.28f32),
        (-0.58, 0.28),
        (0.58, -0.28),
        (0.58, 0.28),
    ] {
        pr(p, [x, y, 0.0], [x, y, 1.32], 0.026, 0.024, GOLD, Mat::Metal);
        ball(p, [x, y, 1.38], 0.045, GOLD, Mat::Metal);
    }
    for k in 0..13 {
        let x = -0.62 + k as f32 * 0.103;
        let v = arc(6, |t| [x, -0.32 + t * 0.64, 1.28 + 0.14 * (t * PI).sin()]);
        chain(
            p,
            &v,
            0.055,
            0.055,
            if k % 3 == 1 { 0x9a3058ff } else { 0x7a2048ff },
            Mat::Cloth,
        );
    }
    for (x, w) in [(-0.5f32, 4), (0.42, 3)] {
        for k in 0..w {
            for y in [-0.31f32, 0.31] {
                let x = x + k as f32 * 0.055;
                pr(
                    p,
                    [x, y, 1.24],
                    [x + 0.02, y, 0.52],
                    0.036,
                    0.045,
                    if k % 2 == 0 { LINEN } else { 0xd0bc98ff },
                    Mat::Cloth,
                );
            }
        }
    }
}

fn altar(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.07],
        [0.42, 0.42, 0.07],
        0.0,
        MARBLE_DK,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 0.42],
        [0.3, 0.3, 0.3],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 0.76],
        [0.37, 0.37, 0.05],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    // a garland carved and a garland hung
    for s in 0..2 {
        let v = arc(9, |t| {
            let (u, z) = (-0.27 + 0.54 * t, 0.62 - 0.16 * (t * PI).sin());
            if s == 0 {
                [0.32, u, z]
            } else {
                [u, 0.32, z]
            }
        });
        for (k, q) in v.iter().enumerate() {
            ball(
                p,
                *q,
                0.045,
                [0x4a7a34ffu32, 0xc83a34ff, 0x5a8a3cff][k % 3],
                Mat::Leaf,
            );
        }
    }
    for y in [-0.33f32, 0.33] {
        pr(
            p,
            [-0.3, y, 0.84],
            [0.3, y, 0.84],
            0.045,
            0.045,
            MARBLE,
            Mat::Matte,
        );
    }
    for k in 0..7 {
        let a = k as f32 * 0.9;
        pr(
            p,
            [a.cos() * 0.2, a.sin() * 0.2, 0.84],
            [-a.cos() * 0.08, -a.sin() * 0.08, 0.94],
            0.03,
            0.025,
            WOOD_DK,
            Mat::Wood,
        );
    }
    for (z, r, c) in [
        (0.95f32, 0.1f32, 0xe85a20ffu32),
        (1.04, 0.075, 0xff9a30ff),
        (1.13, 0.045, 0xffe080ff),
    ] {
        ball(p, [0.0, 0.0, z], r, c, Mat::Glow);
    }
}

fn modius(p: &mut P) {
    for (k, (x, y)) in [
        (-0.3f32, -0.42f32),
        (-0.32, 0.1),
        (0.14, -0.2),
        (-0.3, 0.55),
        (0.42, 0.5),
    ]
    .into_iter()
    .enumerate()
    {
        pot(
            p,
            [x, y, 0.0],
            0.34,
            6,
            |t| 0.2 - 0.05 * (t - 0.45).abs(),
            0xb8a070ff,
            Mat::Matte,
        );
        ring(p, [x, y, 0.38], 0.16, 0.05, 0xd0b888ff, Mat::Matte);
        let c = [
            0xe0b850ffu32,
            0xd0a040ff,
            0xe8d8a0ff,
            0x9a6a38ff,
            0xe0b850ff,
        ][k];
        for j in 0..12 {
            let a = j as f32 * 2.4;
            let d = 0.13 * (j as f32 / 12.0).sqrt();
            ball(
                p,
                [x + a.cos() * d, y + a.sin() * d, 0.45 - d * 0.3],
                0.05,
                c,
                Mat::Matte,
            );
        }
    }
    // the measure, bound in bronze, and its scraper; grain spilt
    cyl(p, [0.56, -0.1, 0.02], 0.15, 0.18, WOOD, Mat::Wood);
    for z in [0.05f32, 0.24] {
        ring(p, [0.56, -0.1, z], 0.16, 0.02, BRASS, Mat::Metal);
    }
    ball(p, [0.56, -0.1, 0.28], 0.12, 0xe0b850ff, Mat::Matte);
    pr(
        p,
        [0.42, -0.26, 0.38],
        [0.7, 0.04, 0.38],
        0.022,
        0.022,
        WOOD_DK,
        Mat::Wood,
    );
    for k in 0..18 {
        ball(
            p,
            [0.3 + h2(k, 1, 3) * 0.6, -0.6 + h2(k, 2, 3) * 0.4, 0.015],
            0.022,
            0xe0b850ff,
            Mat::Matte,
        );
    }
}

fn herm(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.05],
        [0.26, 0.26, 0.05],
        0.0,
        TRAV_DK,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 0.62],
        [0.15, 0.17, 0.54],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    bx(
        b,
        [0.155, 0.0, 0.7],
        [0.01, 0.1, 0.12],
        0.0,
        MARBLE_DK,
        Mat::Matte,
    );
    pr(
        p,
        [0.0, -0.17, 1.22],
        [0.0, 0.17, 1.22],
        0.11,
        0.11,
        MARBLE,
        Mat::Matte,
    );
    pr(
        p,
        [0.0, 0.0, 1.26],
        [0.01, 0.0, 1.4],
        0.085,
        0.075,
        MARBLE,
        Mat::Matte,
    );
    ball(p, [0.02, 0.0, 1.55], 0.135, MARBLE, Mat::Matte);
    pr(
        p,
        [0.12, 0.0, 1.55],
        [0.16, 0.0, 1.51],
        0.03,
        0.035,
        MARBLE,
        Mat::Matte,
    );
    for k in 0..9 {
        let a = -1.3 + k as f32 * 0.325;
        ball(
            p,
            [0.09 * a.cos() + 0.04, 0.1 * a.sin(), 1.44 - 0.03 * a.cos()],
            0.045,
            MARBLE_DK,
            Mat::Matte,
        );
        ball(
            p,
            [-0.02 + 0.1 * (a * 0.8).cos(), 0.13 * a.sin(), 1.66],
            0.05,
            0x7a9a54ff,
            Mat::Leaf,
        );
    }
    for y in [-0.05f32, 0.05] {
        ball(p, [0.135, y, 1.57], 0.02, 0x605848ff, Mat::Matte);
    }
}

fn sundial(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.05],
        [0.3, 0.3, 0.05],
        0.0,
        TRAV_DK,
        Mat::Matte,
    );
    fluted(p, 0.0, 0.0, 0.1, 0.78, 0.15);
    bx(
        b,
        [0.0, 0.0, 0.86],
        [0.27, 0.27, 0.05],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        pr(
            p,
            [a.cos() * 0.15, a.sin() * 0.15, 0.915],
            [a.cos() * 0.22, a.sin() * 0.22, 0.915],
            0.012,
            0.012,
            0x5a4a34ff,
            Mat::Matte,
        );
    }
    pr(
        p,
        [-0.1, 0.0, 0.92],
        [0.08, 0.0, 1.16],
        0.02,
        0.012,
        BRASS,
        Mat::Metal,
    );
    pr(
        p,
        [0.08, 0.0, 1.16],
        [0.08, 0.0, 0.92],
        0.014,
        0.014,
        BRASS,
        Mat::Metal,
    );
}

// ------------------------------------------------------------- the tropics

fn spices(p: &mut P, b: &mut B) {
    // cones of colour in brass bowls on a red cloth, scales over them
    bx(
        b,
        [0.0, 0.0, 0.06],
        [0.52, 0.78, 0.06],
        0.0,
        WOOD,
        Mat::Wood,
    );
    bx(
        b,
        [0.0, 0.0, 0.13],
        [0.54, 0.8, 0.012],
        0.0,
        0x8a2438ff,
        Mat::Cloth,
    );
    let c: [(u32, u32); 8] = [
        (0xe8a018ff, 0xc88010ff),
        (0xb82818ff, 0x8a1a10ff),
        (0x6a4424ff, 0x4a2e18ff),
        (0xe8d048ff, 0xc8a830ff),
        (0x5a8a38ff, 0x3e6a28ff),
        (0x2a2422ff, 0x40362eff),
        (0xd86a28ff, 0xb04c18ff),
        (0xe8dcc0ff, 0xc0b090ff),
    ];
    for k in 0..8 {
        let (x, y) = (-0.26 + (k / 4) as f32 * 0.5, -0.57 + (k % 4) as f32 * 0.38);
        ring(p, [x, y, 0.2], 0.155, 0.03, BRASS, Mat::Metal);
        cyl(p, [x, y, 0.14], 0.12, 0.03, BRASS, Mat::Metal);
        heap(p, [x, y, 0.2], 0.17, 0.24, c[k].0, c[k].1);
    }
    pr(
        p,
        [0.0, 0.0, 0.14],
        [0.0, 0.0, 1.0],
        0.022,
        0.018,
        BRASS,
        Mat::Metal,
    );
    pr(
        p,
        [0.0, -0.3, 0.98],
        [0.0, 0.3, 1.03],
        0.016,
        0.016,
        BRASS,
        Mat::Metal,
    );
    for (y, z) in [(-0.3f32, 0.98f32), (0.3, 1.03)] {
        for d in [-0.08f32, 0.08] {
            pr(
                p,
                [0.0, y, z],
                [0.0, y + d, z - 0.3],
                0.007,
                0.007,
                0x5a4420ff,
                Mat::Metal,
            );
        }
        cyl(p, [0.0, y, z - 0.33], 0.1, 0.012, BRASS, Mat::Metal);
    }
}

fn dyed(p: &mut P) {
    // lengths of cotton hung to dry, wet with their colours, a vat below
    for y in [-0.9f32, 0.9] {
        for x in [-0.1f32, 0.1] {
            pr(
                p,
                [x * 2.2, y, 0.0],
                [-x * 0.3, y, 1.9],
                0.03,
                0.026,
                WOOD,
                Mat::Wood,
            );
        }
    }
    pr(
        p,
        [0.0, -0.95, 1.84],
        [0.0, 0.95, 1.84],
        0.024,
        0.024,
        WOOD_DK,
        Mat::Wood,
    );
    let c = [0xd82a5affu32, 0xf0a020ff, 0x1a7a8aff, 0x6a2a8aff];
    for k in 0..24 {
        let y = -0.84 + k as f32 * 0.073;
        let col = c[k / 6];
        let low = [0.42f32, 0.62, 0.35, 0.55][k / 6] + 0.02 * (k as f32 * 1.7).sin();
        let fold = 0.05 * (k as f32 * 1.3).sin();
        if k % 6 == 5 {
            continue;
        }
        chain(
            p,
            &[
                [0.03, y, 1.86],
                [0.06 + fold, y, 1.2],
                [0.05 - fold * 0.7, y, low],
            ],
            0.044,
            0.05,
            if k % 6 == 0 {
                CREAM
            } else if k % 3 == 1 {
                shade_col(col, 0.82)
            } else {
                col
            },
            Mat::Cloth,
        );
        if k % 6 != 0 {
            ball(p, [0.09 + fold, y, 0.8], 0.024, CREAM, Mat::Cloth);
        }
    }
    pot(
        p,
        [0.5, 0.45, 0.0],
        0.3,
        6,
        |t| 0.17 + 0.07 * (t * PI).sin(),
        CLAY_DK,
        Mat::Matte,
    );
    cyl(p, [0.5, 0.45, 0.3], 0.15, 0.02, 0x1a6a8aff, Mat::Hair);
}

fn garlands(p: &mut P, b: &mut B) {
    // marigolds and jasmine on strings, baskets of petals
    counter(b, WOOD, 0x6a3a28ff);
    for y in [-0.74f32, 0.74] {
        pr(
            p,
            [0.0, y, 0.0],
            [0.0, y, 1.62],
            0.03,
            0.026,
            WOOD_DK,
            Mat::Wood,
        );
    }
    pr(
        p,
        [0.0, -0.78, 1.6],
        [0.0, 0.78, 1.6],
        0.024,
        0.024,
        WOOD,
        Mat::Wood,
    );
    for k in 0..9 {
        let y = -0.62 + k as f32 * 0.155;
        let c = [0xf08a10ffu32, 0xf8f4e0ff, 0xf0c020ff, 0xd83048ff][k % 4];
        let n = 7 + (k * 3 % 4);
        for j in 0..n {
            let z = 1.54 - j as f32 * 0.085;
            for d in [-0.035f32, 0.035] {
                ball(
                    p,
                    [0.03, y + d, z],
                    0.046,
                    if j % 4 == 3 { 0x4a8a34ff } else { c },
                    Mat::Leaf,
                );
            }
        }
        ball(
            p,
            [0.03, y, 1.54 - n as f32 * 0.085],
            0.055,
            0xc82838ff,
            Mat::Leaf,
        );
    }
    for (k, y) in [-0.48f32, 0.0, 0.48].into_iter().enumerate() {
        pot(
            p,
            [0.08, y, 0.5],
            0.1,
            3,
            |t| 0.14 + 0.05 * t,
            0xa8854cff,
            Mat::Matte,
        );
        heap(
            p,
            [0.08, y, 0.6],
            0.17,
            0.1,
            [0xf08a10ffu32, 0xd83058ff, 0xf8f0d8ff][k],
            [0xf8b030ffu32, 0xf07a98ff, 0xf0d048ff][k],
        );
    }
}

fn zebu(p: &mut P) {
    // a white cow lying in the way, as she has every right to; horns
    // painted, a string of bells
    let hide = 0xe8e0d0ff;
    let dk = 0xb8ac98ff;
    pr(
        p,
        [-0.5, 0.0, 0.3],
        [0.34, 0.0, 0.34],
        0.27,
        0.25,
        hide,
        Mat::Matte,
    );
    ball(p, [-0.55, 0.05, 0.26], 0.27, hide, Mat::Matte);
    ball(p, [0.2, 0.0, 0.62], 0.15, hide, Mat::Matte);
    pr(
        p,
        [0.34, 0.0, 0.4],
        [0.62, 0.02, 0.72],
        0.18,
        0.12,
        hide,
        Mat::Matte,
    );
    pr(
        p,
        [0.48, 0.0, 0.3],
        [0.56, 0.0, 0.5],
        0.05,
        0.09,
        dk,
        Mat::Matte,
    );
    pr(
        p,
        [0.66, 0.02, 0.78],
        [0.92, 0.04, 0.64],
        0.125,
        0.075,
        hide,
        Mat::Matte,
    );
    ball(p, [0.96, 0.04, 0.62], 0.065, 0x5a4c48ff, Mat::Matte);
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.62, s * 0.08, 0.86],
            [0.56, s * 0.2, 1.06],
            0.034,
            0.028,
            if s > 0.0 { 0x2a7ab0ff } else { 0xc83048ff },
            Mat::Hair,
        );
        pr(
            p,
            [0.56, s * 0.2, 1.06],
            [0.62, s * 0.18, 1.2],
            0.028,
            0.012,
            GOLD,
            Mat::Metal,
        );
        pr(
            p,
            [0.6, s * 0.12, 0.78],
            [0.52, s * 0.3, 0.7],
            0.05,
            0.03,
            dk,
            Mat::Matte,
        );
        ball(p, [0.76, s * 0.1, 0.77], 0.02, 0x1a1410ff, Mat::Metal);
        // the legs tucked under
        pr(
            p,
            [0.28, s * 0.2, 0.2],
            [0.56, s * 0.26, 0.08],
            0.09,
            0.05,
            hide,
            Mat::Matte,
        );
        pr(
            p,
            [0.56, s * 0.26, 0.08],
            [0.32, s * 0.3, 0.05],
            0.05,
            0.045,
            dk,
            Mat::Matte,
        );
        pr(
            p,
            [-0.5, s * 0.22, 0.2],
            [-0.2, s * 0.34, 0.09],
            0.13,
            0.06,
            hide,
            Mat::Matte,
        );
    }
    for k in 0..9 {
        let a = -1.4 + k as f32 * 0.35;
        ball(
            p,
            [0.5 + 0.04 * a.cos(), 0.16 * a.sin(), 0.48 - 0.12 * a.cos()],
            0.034,
            if k % 2 == 0 { 0xf08a10ff } else { BRASS },
            Mat::Metal,
        );
    }
    ball(p, [0.79, 0.04, 0.82], 0.03, 0xc82020ff, Mat::Matte);
    pr(
        p,
        [-0.78, 0.08, 0.28],
        [-0.72, 0.36, 0.05],
        0.03,
        0.02,
        dk,
        Mat::Matte,
    );
    ball(p, [-0.7, 0.4, 0.05], 0.05, 0x3a2c28ff, Mat::Matte);
}

fn cobra(p: &mut P, f: usize) {
    // out of its basket to the pipe, swaying
    let sway = [-0.13f32, 0.0, 0.13][f];
    pot(
        p,
        [0.0, 0.0, 0.0],
        0.24,
        6,
        |t| 0.22 + 0.05 * (t * PI).sin(),
        0xb08a4cff,
        Mat::Matte,
    );
    for z in [0.06f32, 0.15, 0.24] {
        ring(p, [0.0, 0.0, z], 0.27, 0.018, 0x7a5a2cff, Mat::Matte);
    }
    let v = arc(9, |t| {
        [
            0.05 * (t * 5.0).sin(),
            sway * t * t + 0.04 * (t * 7.0).sin() * (1.0 - t),
            0.2 + 0.66 * t,
        ]
    });
    chain(p, &v, 0.058, 0.05, 0x5a5230ff, Mat::Hair);
    let top = v[9];
    // the hood, spread, with its spectacles
    for k in -3i32..=3 {
        let y = k as f32 * 0.034;
        let w = 0.15 - (k as f32 * 0.037).abs();
        pr(
            p,
            [top[0] + 0.03, top[1] + y, top[2] - w],
            [top[0] + 0.03, top[1] + y, top[2] + w * 0.35],
            0.03,
            0.028,
            if k.abs() == 3 { 0x4a4226ff } else { 0x8a7a48ff },
            Mat::Hair,
        );
    }
    for y in [-0.045f32, 0.045] {
        ball(
            p,
            [top[0] + 0.065, top[1] + y, top[2] - 0.02],
            0.022,
            0x201a10ff,
            Mat::Matte,
        );
    }
    pr(
        p,
        [top[0] + 0.02, top[1], top[2] + 0.08],
        [top[0] + 0.14, top[1], top[2] + 0.07],
        0.05,
        0.036,
        0x6a5e38ff,
        Mat::Hair,
    );
    // the lid, a bowl with two coins in it
    cyl(p, [-0.32, 0.36, 0.0], 0.2, 0.04, 0xa07a40ff, Mat::Matte);
    ring(p, [0.45, -0.34, 0.08], 0.11, 0.025, BRASS, Mat::Metal);
    for (x, y) in [(0.43f32, -0.36f32), (0.49, -0.31)] {
        ball(p, [x, y, 0.06], 0.035, GOLD, Mat::Metal);
    }
}

fn lamp_tree(p: &mut P, b: &mut B) {
    // a pillar of brass branches, a wick in every dish
    for (r, z) in [(0.4f32, 0.05f32), (0.3, 0.14)] {
        bx(b, [0.0, 0.0, z], [r, r, 0.05], 0.0, 0x9a5a3cff, Mat::Matte);
    }
    pr(
        p,
        [0.0, 0.0, 0.2],
        [0.0, 0.0, 2.1],
        0.06,
        0.035,
        BRASS,
        Mat::Metal,
    );
    for t in 0..5 {
        let z = 0.62 + t as f32 * 0.32;
        let r = 0.5 - t as f32 * 0.075;
        ring(p, [0.0, 0.0, z - 0.05], 0.09, 0.035, GOLD, Mat::Metal);
        for k in 0..6 {
            let a = (k as f32 + 0.5 * (t % 2) as f32) / 6.0 * TAU;
            let (x, y) = (a.cos() * r, a.sin() * r);
            chain(
                p,
                &[
                    [0.0, 0.0, z - 0.04],
                    [x * 0.6, y * 0.6, z - 0.08],
                    [x, y, z],
                ],
                0.022,
                0.018,
                BRASS,
                Mat::Metal,
            );
            cyl(p, [x, y, z], 0.055, 0.012, BRASS, Mat::Metal);
            ball(p, [x, y, z + 0.06], 0.03, 0xffb040ff, Mat::Glow);
        }
    }
    pr(
        p,
        [0.0, 0.0, 2.1],
        [0.0, 0.0, 2.3],
        0.06,
        0.012,
        GOLD,
        Mat::Metal,
    );
}

fn parasol(p: &mut P, b: &mut B) {
    // a palm-leaf umbrella on the ghats, a mat, a book on its stand
    bx(
        b,
        [0.0, 0.0, 0.08],
        [0.46, 0.46, 0.08],
        0.0,
        WOOD,
        Mat::Wood,
    );
    bx(
        b,
        [0.0, 0.0, 0.17],
        [0.38, 0.38, 0.012],
        0.0,
        0xc85a28ff,
        Mat::Cloth,
    );
    pr(
        p,
        [-0.3, -0.3, 0.0],
        [-0.12, -0.12, 1.72],
        0.03,
        0.026,
        WOOD_DK,
        Mat::Wood,
    );
    for k in 0..28 {
        let a = k as f32 / 28.0 * TAU;
        let (c, s) = (a.cos(), a.sin());
        let o = [-0.12f32, -0.12, 1.74];
        chain(
            p,
            &[
                o,
                [o[0] + c * 0.4, o[1] + s * 0.4, 1.62],
                [o[0] + c * 0.76, o[1] + s * 0.76, 1.4],
            ],
            0.045,
            0.065,
            [0xc8a058ffu32, 0xb08844ff, 0xd8b46cff][k % 3],
            Mat::Matte,
        );
    }
    ball(p, [-0.12, -0.12, 1.8], 0.05, RED, Mat::Matte);
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.18, 0.1 + s * 0.06, 0.18],
            [0.24, 0.1 - s * 0.05, 0.4],
            0.018,
            0.018,
            WOOD_DK,
            Mat::Wood,
        );
    }
    bx(
        b,
        [0.22, 0.1, 0.42],
        [0.09, 0.13, 0.015],
        0.0,
        CREAM,
        Mat::Cloth,
    );
    pot(
        p,
        [0.26, -0.24, 0.18],
        0.2,
        5,
        |t| 0.05 + 0.05 * (t * PI).sin(),
        BRASS,
        Mat::Metal,
    );
}

fn river_boat(p: &mut P) {
    // blunt and painted, an eye on the bow, a canopy of mats
    hull(p, 1.0, 0.34, 0.24, 0.2, 0x2a6a7aff, 0x5a3a24ff);
    deck(p, 0.92, 0.3, 0.15, 0.18, 0xa88050ff);
    for x in [-0.5f32, 0.1] {
        for y in [-0.26f32, 0.26] {
            pr(p, [x, y, 0.2], [x, y, 0.66], 0.02, 0.02, WOOD_DK, Mat::Wood);
        }
    }
    for k in 0..9 {
        let x = -0.56 + k as f32 * 0.09;
        let v = arc(7, |t| [x, -0.3 + t * 0.6, 0.62 + 0.17 * (t * PI).sin()]);
        chain(
            p,
            &v,
            0.05,
            0.05,
            if k % 4 == 0 { 0xd85a28ff } else { 0xe8b048ff },
            Mat::Cloth,
        );
    }
    for s in [-1.0f32, 1.0] {
        ball(p, [0.72, s * 0.24, 0.27], 0.045, 0xf8f4e8ff, Mat::Matte);
        ball(p, [0.735, s * 0.262, 0.27], 0.022, 0x101010ff, Mat::Matte);
    }
    pr(
        p,
        [-0.8, 0.1, 0.3],
        [-1.05, 0.52, 0.02],
        0.02,
        0.035,
        WOOD,
        Mat::Wood,
    );
    for (x, y) in [(0.35f32, 0.06f32), (0.45, -0.08), (0.3, -0.12)] {
        ball(p, [x, y, 0.24], 0.065, 0xf08a10ff, Mat::Leaf);
    }
}

fn brass(p: &mut P, b: &mut B) {
    // pots, trays and a peacock-lamp, stacked on a step
    bx(
        b,
        [-0.15, 0.0, 0.16],
        [0.24, 0.72, 0.16],
        0.0,
        0x7a4a34ff,
        Mat::Wood,
    );
    let gold = [BRASS, 0xd8b058ff, 0xb87838ff];
    for k in 0..5 {
        let y = -0.56 + k as f32 * 0.28;
        let h = 0.22 + 0.06 * (k % 3) as f32;
        pot(
            p,
            [-0.15, y, 0.33],
            h,
            7,
            |t| 0.05 + 0.08 * (t * 2.6).sin().max(0.1),
            gold[k % 3],
            Mat::Metal,
        );
        ring(
            p,
            [-0.15, y, 0.34 + h],
            0.06,
            0.018,
            gold[(k + 1) % 3],
            Mat::Metal,
        );
    }
    for k in 0..4 {
        let y = -0.5 + k as f32 * 0.34;
        pot(
            p,
            [0.32, y, 0.0],
            0.24,
            7,
            |t| 0.06 + 0.1 * (t * 2.7).sin().max(0.1),
            gold[(k + 2) % 3],
            Mat::Metal,
        );
        ring(p, [0.32, y, 0.26], 0.075, 0.02, gold[k % 3], Mat::Metal);
    }
    for (y, r) in [(-0.3f32, 0.24f32), (0.32, 0.28)] {
        let v = arc(18, |t| {
            [-0.42, y + (t * TAU).cos() * r, 0.95 + (t * TAU).sin() * r]
        });
        chain(p, &v, 0.03, 0.03, GOLD, Mat::Metal);
        pr(
            p,
            [-0.43, y, 0.95],
            [-0.42, y, 0.95],
            r * 0.92,
            r * 0.92,
            BRASS,
            Mat::Metal,
        );
        ball(p, [-0.2, y, 0.95], 0.05, GOLD, Mat::Metal);
    }
}

// -------------------------------------------------------------- the desert

fn rug(
    p: &mut P,
    at: impl Fn(f32, f32) -> V3,
    base: u32,
    line: u32,
    dot: u32,
    nu: i32,
    nv: i32,
    r: f32,
) {
    for i in 0..=nu {
        for j in 0..=nv {
            let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
            let edge = i <= 0 || j <= 0 || i == nu || j == nv;
            let frame = i == 1 || j == 1 || i == nu - 1 || j == nv - 1;
            let d = ((u - 0.5).abs() * 2.0 + (v - 0.5).abs() * 2.0) * 3.0;
            let c = if edge {
                line
            } else if frame {
                dot
            } else if (d as i32) % 2 == 0 {
                base
            } else if (i + j) % 3 == 0 {
                line
            } else {
                shade_col(base, 1.25)
            };
            ball(p, at(u, v), r, c, Mat::Cloth);
        }
    }
}
fn rugs(p: &mut P) {
    for y in [-0.84f32, 0.84] {
        pr(
            p,
            [-0.3, y, 0.0],
            [-0.3, y, 1.72],
            0.034,
            0.03,
            WOOD_DK,
            Mat::Wood,
        );
    }
    pr(
        p,
        [-0.3, -0.9, 1.68],
        [-0.3, 0.9, 1.68],
        0.026,
        0.026,
        WOOD,
        Mat::Wood,
    );
    rug(
        p,
        |u, v| {
            [
                -0.25 + 0.03 * (v * 6.0).sin(),
                -0.76 + u * 0.68,
                1.64 - v * 1.3,
            ]
        },
        0x8a1e28ff,
        0xe8d0a0ff,
        0x1e3a5aff,
        9,
        17,
        0.05,
    );
    rug(
        p,
        |u, v| {
            [
                -0.25 + 0.03 * (v * 5.0).cos(),
                0.06 + u * 0.7,
                1.64 - v * 1.42,
            ]
        },
        0x1e4a6aff,
        0xe0b048ff,
        0x8a2a24ff,
        9,
        18,
        0.05,
    );
    rug(
        p,
        |u, v| [0.05 + v * 0.62, -0.62 + u * 0.8, 0.04],
        0x9a4a20ff,
        0xf0e0c0ff,
        0x2a2030ff,
        10,
        8,
        0.05,
    );
    for (k, (x, z)) in [(0.12f32, 0.12f32), (0.36, 0.12), (0.24, 0.32)]
        .into_iter()
        .enumerate()
    {
        let c = [0x7a1e2affu32, 0x2a5a4aff, 0x3a2a5aff][k];
        pr(p, [x, 0.34, z], [x, 0.86, z], 0.12, 0.12, c, Mat::Cloth);
        pr(
            p,
            [x, 0.87, z],
            [x, 0.88, z],
            0.08,
            0.05,
            0xe0c890ff,
            Mat::Cloth,
        );
    }
}

fn censer(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.08],
        [0.32, 0.32, 0.08],
        0.0,
        TRAV,
        Mat::Matte,
    );
    pot(
        p,
        [0.0, 0.0, 0.16],
        0.6,
        10,
        |t| 0.06 + 0.06 * (1.0 - t).powi(3) + 0.03 * (t * 9.0).sin().abs(),
        BRASS,
        Mat::Metal,
    );
    pot(
        p,
        [0.0, 0.0, 0.76],
        0.16,
        5,
        |t| 0.09 + 0.12 * t,
        BRASS,
        Mat::Metal,
    );
    ring(p, [0.0, 0.0, 0.96], 0.23, 0.032, GOLD, Mat::Metal);
    for k in 0..9 {
        let a = k as f32 * 2.4;
        let d = 0.16 * (k as f32 / 9.0).sqrt();
        ball(
            p,
            [a.cos() * d, a.sin() * d, 0.96],
            0.055,
            if k % 3 == 0 { 0xffa040ff } else { 0x4a2a20ff },
            if k % 3 == 0 { Mat::Glow } else { Mat::Matte },
        );
    }
    // a dome of pierced work, tipped back
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU;
        let v = arc(5, |t| {
            let r = 0.22 * (t * PI / 2.0).cos();
            [
                -0.2 + a.cos() * r - t * 0.12,
                a.sin() * r,
                1.12 + 0.24 * (t * PI / 2.0).sin(),
            ]
        });
        chain(p, &v, 0.016, 0.016, GOLD, Mat::Metal);
    }
}

fn olibanum(p: &mut P) {
    // gnarled, papery, thick at the foot; tears of resin on the cuts
    let bark = 0xb09a78ff;
    for k in 0..5 {
        let a = k as f32 * 1.257 + 0.3;
        let (c, s) = (a.cos(), a.sin());
        let h = 1.2 + 0.35 * h2(k, 1, 61);
        let v = [
            [c * 0.06, s * 0.06, 0.0],
            [c * 0.16, s * 0.16, 0.4],
            [c * 0.42, s * 0.42, 0.75],
            [c * 0.4, s * 0.44, h * 0.85],
            [c * 0.66, s * 0.66, h + 0.1],
        ];
        chain(
            p,
            &v,
            0.13,
            0.035,
            if k % 2 == 0 { bark } else { 0x9a8464ff },
            Mat::Wood,
        );
        for q in 0..15 {
            let b = q as f32 * 2.4;
            let d = 0.33 * (q as f32 / 15.0).sqrt();
            let col = [0x5a7a48ffu32, 0x74945aff, 0x46643aff, 0x8aa868ff][(q % 4) as usize];
            ball(
                p,
                [
                    c * 0.62 + b.cos() * d,
                    s * 0.62 + b.sin() * d,
                    h + 0.14 + 0.09 * h2(q, k, 62),
                ],
                0.075,
                col,
                Mat::Leaf,
            );
        }
        for q in 0..7 {
            let b = q as f32 * 2.4 + a;
            ball(
                p,
                [b.cos() * 0.26, b.sin() * 0.26, h + 0.1 + 0.05 * q as f32],
                0.085,
                [0x5a7a48ffu32, 0x74945aff][(q % 2) as usize],
                Mat::Leaf,
            );
        }
        for q in 0..3 {
            let t = 0.35 + q as f32 * 0.2;
            ball(
                p,
                [
                    c * (0.28 + t * 0.12) + 0.06,
                    s * (0.28 + t * 0.12) + 0.05,
                    0.4 + t * 0.45,
                ],
                0.032,
                0xf8e8b8ff,
                Mat::Metal,
            );
        }
    }
}

fn water_jars(p: &mut P) {
    for y in [-0.62f32, 0.0, 0.62] {
        for x in [-0.2f32, 0.2] {
            pr(p, [x, y, 0.0], [x, y, 0.62], 0.032, 0.03, WOOD, Mat::Wood);
        }
    }
    for x in [-0.2f32, 0.2] {
        pr(
            p,
            [x, -0.68, 0.46],
            [x, 0.68, 0.46],
            0.03,
            0.03,
            WOOD_DK,
            Mat::Wood,
        );
    }
    for (k, y) in [-0.32f32, 0.32].into_iter().enumerate() {
        pot(
            p,
            [0.0, y, 0.12],
            0.62,
            10,
            |t| 0.03 + 0.24 * (t * 2.75).sin().max(0.0).powf(0.8),
            [0xc89a6cff, 0xb8885cff][k],
            Mat::Matte,
        );
        ring(p, [0.0, y, 0.78], 0.1, 0.03, CLAY, Mat::Matte);
        cyl(p, [0.0, y, 0.84], 0.12, 0.015, WOOD_DK, Mat::Wood);
        for q in 0..5 {
            ball(
                p,
                [0.22, y - 0.12 + q as f32 * 0.06, 0.4],
                0.018,
                0x5a8aa0ff,
                Mat::Metal,
            );
        }
    }
    // a goatskin, full, on the end
    pr(
        p,
        [0.36, -0.7, 0.5],
        [0.36, -0.42, 0.42],
        0.1,
        0.13,
        0x5a4030ff,
        Mat::Hair,
    );
    pr(
        p,
        [0.36, -0.42, 0.42],
        [0.36, -0.2, 0.52],
        0.12,
        0.03,
        0x5a4030ff,
        Mat::Hair,
    );
    ball(p, [0.1, 0.0, 0.03], 0.16, 0x7a6a54ff, Mat::Matte);
}

fn falcon(p: &mut P) {
    pr(
        p,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.86],
        0.035,
        0.03,
        WOOD_DK,
        Mat::Wood,
    );
    pr(
        p,
        [0.0, -0.2, 0.88],
        [0.0, 0.2, 0.88],
        0.05,
        0.05,
        0x8a2a24ff,
        Mat::Cloth,
    );
    pr(
        p,
        [-0.05, 0.0, 1.0],
        [0.05, 0.0, 1.24],
        0.1,
        0.085,
        0xd8c4a0ff,
        Mat::Hair,
    );
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [-0.02, s * 0.085, 1.26],
            [-0.14, s * 0.05, 0.84],
            0.06,
            0.025,
            0x5a4638ff,
            Mat::Hair,
        );
        pr(
            p,
            [0.03, s * 0.04, 0.92],
            [0.03, s * 0.04, 1.0],
            0.02,
            0.03,
            0xe0b040ff,
            Mat::Matte,
        );
    }
    for k in 0..6 {
        ball(
            p,
            [
                0.12,
                -0.04 + (k % 2) as f32 * 0.08,
                1.04 + (k / 2) as f32 * 0.07,
            ],
            0.016,
            0x6a5040ff,
            Mat::Hair,
        );
    }
    ball(p, [0.06, 0.0, 1.36], 0.08, 0x9a2a24ff, Mat::Cloth);
    pr(
        p,
        [0.12, 0.0, 1.35],
        [0.17, 0.0, 1.31],
        0.03,
        0.012,
        0x3a3430ff,
        Mat::Metal,
    );
    for k in 0..3 {
        pr(
            p,
            [0.03, 0.0, 1.43],
            [-0.02, -0.03 + k as f32 * 0.03, 1.54],
            0.014,
            0.018,
            GOLD,
            Mat::Metal,
        );
    }
    pr(
        p,
        [0.0, 0.18, 0.86],
        [0.02, 0.2, 0.4],
        0.01,
        0.01,
        WOOD,
        Mat::Matte,
    );
}

fn coffee(p: &mut P) {
    // embers in a ring of stones, long-beaked pots, cups on a tray
    for k in 0..11 {
        let a = k as f32 / 11.0 * TAU;
        ball(
            p,
            [a.cos() * 0.34, a.sin() * 0.34, 0.05],
            0.09,
            if k % 2 == 0 { 0x8a7a64ff } else { 0x6a5e50ff },
            Mat::Matte,
        );
    }
    for k in 0..12 {
        let a = k as f32 * 2.4;
        let d = 0.24 * (k as f32 / 12.0).sqrt();
        ball(
            p,
            [a.cos() * d, a.sin() * d, 0.06],
            0.055,
            if k % 2 == 0 { 0xff7a28ff } else { 0x3a2420ff },
            if k % 2 == 0 { Mat::Glow } else { Mat::Matte },
        );
    }
    for (x, y, s) in [(0.0f32, -0.05f32, 1.0f32), (-0.14, 0.24, 0.8)] {
        let c = if s > 0.9 { BRASS } else { 0xb87838ff };
        pot(
            p,
            [x, y, 0.12],
            0.34 * s,
            8,
            |t| (0.12 - 0.075 * (t * PI).sin() * t.sqrt()) * s,
            c,
            Mat::Metal,
        );
        pr(
            p,
            [x, y, 0.46 * s + 0.1],
            [x, y, 0.6 * s + 0.1],
            0.07 * s,
            0.012,
            c,
            Mat::Metal,
        );
        pr(
            p,
            [x + 0.06, y, 0.4 * s + 0.1],
            [x + 0.26 * s, y, 0.5 * s + 0.1],
            0.035 * s,
            0.014,
            c,
            Mat::Metal,
        );
        let v = arc(6, |t| {
            [
                x - 0.08 - 0.12 * (t * PI).sin() * s,
                y,
                0.12 + (0.42 - 0.3 * t) * s,
            ]
        });
        chain(p, &v, 0.018, 0.018, c, Mat::Metal);
    }
    cyl(p, [0.62, 0.25, 0.03], 0.22, 0.015, BRASS, Mat::Metal);
    for k in 0..4 {
        let a = k as f32 * PI / 2.0;
        pot(
            p,
            [0.62 + a.cos() * 0.11, 0.25 + a.sin() * 0.11, 0.05],
            0.07,
            3,
            |t| 0.028 + 0.018 * t,
            CREAM,
            Mat::Matte,
        );
    }
}

fn saddle(p: &mut P) {
    // off the camel: the frame, tasselled bags, a rolled rug, a water-skin
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [-0.3, s * 0.3, 0.05],
            [-0.2, 0.0, 0.62],
            0.035,
            0.035,
            WOOD,
            Mat::Wood,
        );
        pr(
            p,
            [0.3, s * 0.3, 0.05],
            [0.24, 0.0, 0.7],
            0.035,
            0.035,
            WOOD,
            Mat::Wood,
        );
        for k in 0..6 {
            let x = -0.28 + k as f32 * 0.11;
            let c = [0x9a2428ffu32, 0xe8d0a0ff, 0x1e3a5aff][k % 3];
            chain(
                p,
                &[[x, 0.0, 0.52], [x, s * 0.2, 0.42], [x, s * 0.36, 0.12]],
                0.06,
                0.07,
                c,
                Mat::Cloth,
            );
            ball(p, [x, s * 0.4, 0.05], 0.035, GOLD, Mat::Cloth);
        }
    }
    ball(p, [0.24, 0.0, 0.76], 0.05, BRASS, Mat::Metal);
    pr(
        p,
        [-0.34, -0.3, 0.64],
        [-0.34, 0.3, 0.64],
        0.1,
        0.1,
        0x2a5a4aff,
        Mat::Cloth,
    );
    pr(
        p,
        [0.52, -0.3, 0.12],
        [0.56, 0.08, 0.14],
        0.12,
        0.1,
        0x4a3426ff,
        Mat::Hair,
    );
    pr(
        p,
        [0.56, 0.08, 0.14],
        [0.56, 0.22, 0.2],
        0.05,
        0.025,
        0x4a3426ff,
        Mat::Hair,
    );
}

fn dates(p: &mut P) {
    // baskets of dates, a mat of them drying, a heap of melons
    for (k, (x, y)) in [(-0.34f32, -0.46f32), (-0.36, 0.04)]
        .into_iter()
        .enumerate()
    {
        pot(
            p,
            [x, y, 0.0],
            0.26,
            5,
            |t| 0.17 + 0.06 * t,
            0xb8944cff,
            Mat::Matte,
        );
        for z in [0.08f32, 0.18] {
            ring(p, [x, y, z], 0.21, 0.018, 0x8a6a30ff, Mat::Matte);
        }
        heap(
            p,
            [x, y, 0.27],
            0.2,
            0.17,
            [0x6a3018ffu32, 0xc07020ff][k],
            [0x8a4420ffu32, 0xe09a38ff][k],
        );
    }
    for k in 0..48 {
        let (i, j) = (k % 8, k / 8);
        ball(
            p,
            [0.12 + j as f32 * 0.1, -0.56 + i as f32 * 0.11, 0.03],
            0.045,
            [0x7a3a1cffu32, 0x5a2814ff, 0x9a5428ff][(k * 7 % 3) as usize],
            Mat::Hair,
        );
    }
    for (k, (x, y, z)) in [
        (-0.2f32, 0.6f32, 0.13f32),
        (0.1, 0.56, 0.13),
        (0.0, 0.82, 0.12),
        (-0.05, 0.64, 0.34),
    ]
    .into_iter()
    .enumerate()
    {
        ball(
            p,
            [x, y, z],
            0.15,
            if k % 2 == 0 { 0x4a7a34ff } else { 0xd8b048ff },
            Mat::Matte,
        );
    }
}

// --------------------------------------------------------------- the great

fn corbita(p: &mut P, b: &mut B) {
    // a round-bellied Roman merchantman: swan's neck at the stern, one
    // great square sail sewn in squares, a little one raked over the bow
    hull(p, 2.35, 0.86, 0.95, 0.6, 0x9a5c34ff, 0x3a2a22ff);
    deck(p, 2.25, 0.8, 0.72, 0.54, 0xb08a58ff);
    for s in [-1.0f32, 1.0] {
        for (dz, r, c) in [
            (0.0f32, 0.06f32, 0xc83828ffu32),
            (0.13, 0.03, 0xe8c060ff),
            (-0.18, 0.03, 0x6a3a20ff),
        ] {
            let v = arc(14, |t| {
                let u = t * 2.0 - 1.0;
                [
                    u * 2.3,
                    s * (1.0 - u.abs().powi(3) * 0.78) * 0.88,
                    0.74 + dz + u.abs().powi(3) * 0.58,
                ]
            });
            chain(p, &v, r, r, c, Mat::Wood);
        }
        // an eye at the bow, the steering oar at the quarter
        ball(p, [1.95, s * 0.42, 1.06], 0.1, CREAM, Mat::Matte);
        ball(p, [1.98, s * 0.47, 1.06], 0.05, 0x1a2a4aff, Mat::Matte);
        pr(
            p,
            [-1.75, s * 0.72, 1.35],
            [-2.2, s * 0.92, 0.1],
            0.04,
            0.1,
            WOOD,
            Mat::Wood,
        );
    }
    // the stern: a cabin, a rail, and the goose's neck gilded over it
    bx(
        b,
        [-1.6, 0.0, 1.15],
        [0.42, 0.46, 0.3],
        0.0,
        0xc8a878ff,
        Mat::Wood,
    );
    for k in 0..8 {
        let y = -0.49 + k as f32 * 0.14;
        pr(
            p,
            [-2.05, y, 1.5],
            [-1.14, y, 1.44],
            0.07,
            0.07,
            if k % 2 == 0 { 0xb8583cff } else { 0x9a4630ff },
            Mat::Matte,
        );
    }
    let v = arc(12, |t| {
        [
            -2.3 - 0.35 * (t * 2.2).sin() + 0.34 * t,
            0.0,
            1.35 + 1.1 * t.powf(0.8),
        ]
    });
    chain(p, &v, 0.11, 0.055, GOLD, Mat::Metal);
    let top = v[12];
    pr(
        p,
        top,
        [top[0] + 0.26, 0.0, top[2] - 0.04],
        0.075,
        0.03,
        GOLD,
        Mat::Metal,
    );
    // cargo on deck: jars in straw, sacks
    for k in 0..7 {
        amphora(
            p,
            [
                0.75 + (k % 4) as f32 * 0.2,
                -0.25 + (k / 4) as f32 * 0.32,
                0.72,
            ],
            0.0,
            0.0,
            0.62,
            [CLAY, 0xb06a40ff][k % 2],
        );
    }
    for (x, y) in [(-0.62f32, 0.3f32), (-0.7, -0.2), (-0.4, 0.05)] {
        pr(
            p,
            [x, y, 0.86],
            [x + 0.2, y, 0.86],
            0.14,
            0.13,
            0xc0a878ff,
            Mat::Matte,
        );
    }
    // the mast and its yard, the sail bellied, brails down it
    pr(
        p,
        [0.15, 0.0, 0.7],
        [0.15, 0.0, 4.0],
        0.08,
        0.05,
        WOOD_DK,
        Mat::Wood,
    );
    pr(
        p,
        [0.2, -1.3, 3.52],
        [0.2, 1.3, 3.52],
        0.05,
        0.05,
        WOOD,
        Mat::Wood,
    );
    for k in 0..=28 {
        let t = k as f32 / 28.0;
        let z = 1.42 + 2.05 * t;
        let belly = 0.6 * (t * PI).sin().powf(0.7);
        let v = arc(12, |s| {
            let u = s * 2.0 - 1.0;
            [0.24 + belly * (1.0 - u * u * 0.7), u * (1.22 - 0.1 * t), z]
        });
        for (i, g) in v.windows(2).enumerate() {
            let c = if k % 7 == 0 || i % 4 == 0 {
                0xcdb890ff
            } else {
                0xf0e4c8ff
            };
            // (a she-wolf's red sun in the midst of it)
            let (du, dv) = (i as f32 - 5.5, (t - 0.5) * 24.0);
            let r = (du * du + dv * dv * 0.28).sqrt();
            let c = if (1.6..2.7).contains(&r) || r < 0.8 {
                0xb83828ff
            } else {
                c
            };
            pr(p, g[0], g[1], 0.05, 0.05, c, Mat::Cloth);
        }
    }
    for (x, z) in [(2.3f32, 1.2f32), (-2.1, 1.5)] {
        pr(
            p,
            [0.15, 0.0, 3.95],
            [x, 0.0, z],
            0.012,
            0.012,
            WOOD_DK,
            Mat::Matte,
        );
    }
    for s in [-1.0f32, 1.0] {
        for x in [-0.3f32, 0.0] {
            pr(
                p,
                [0.15, 0.0, 3.7],
                [x, s * 0.84, 0.9],
                0.012,
                0.012,
                WOOD_DK,
                Mat::Matte,
            );
        }
    }
    pr(
        p,
        [1.9, 0.0, 1.1],
        [2.72, 0.0, 2.2],
        0.05,
        0.035,
        WOOD_DK,
        Mat::Wood,
    );
    for k in 0..9 {
        let z = 1.42 + k as f32 * 0.08;
        let v = arc(5, |s| {
            [
                2.62 + 0.14 * (1.0 - (s * 2.0 - 1.0).powi(2)),
                (s - 0.5) * 0.9,
                z,
            ]
        });
        chain(
            p,
            &v,
            0.044,
            0.044,
            if k % 4 == 0 { 0xcdb890ff } else { 0xf0e4c8ff },
            Mat::Cloth,
        );
    }
    for k in 0..6 {
        let q = k as f32;
        pr(
            p,
            [0.15, 0.0, 4.05 - q * 0.035],
            [-0.4, 0.08, 3.98 - q * 0.02],
            0.024,
            0.01,
            RED,
            Mat::Cloth,
        );
    }
}

fn pharos(p: &mut P, b: &mut B) {
    // three stages of travertine and brick, a fire at the top
    bx(
        b,
        [0.0, 0.0, 0.14],
        [1.05, 1.05, 0.14],
        0.0,
        TRAV_DK,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 0.98],
        [0.82, 0.82, 0.72],
        0.0,
        TRAV,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 1.74],
        [0.92, 0.92, 0.07],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 2.35],
        [0.6, 0.6, 0.56],
        0.0,
        BRICK,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 2.94],
        [0.68, 0.68, 0.06],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        pr(
            p,
            [a.cos() * 0.34, a.sin() * 0.34, 3.0],
            [a.cos() * 0.32, a.sin() * 0.32, 3.75],
            0.09,
            0.085,
            if k % 2 == 0 { TRAV } else { 0xd8c49cff },
            Mat::Matte,
        );
    }
    cyl(p, [0.0, 0.0, 3.76], 0.42, 0.03, MARBLE, Mat::Matte);
    for f in 0..2 {
        let at = |u: f32, z: f32, d: f32| if f == 0 { [d, u, z] } else { [u, d, z] };
        // a door below, windows above, in arches
        for (u, z, w, h, d) in [
            (0.0f32, 0.3f32, 0.2f32, 0.5f32, 0.83f32),
            (-0.5, 0.95, 0.11, 0.26, 0.83),
            (0.5, 0.95, 0.11, 0.26, 0.83),
            (-0.26, 2.15, 0.09, 0.26, 0.61),
            (0.26, 2.15, 0.09, 0.26, 0.61),
        ] {
            let n = (h / 0.05) as i32;
            for j in 0..=n {
                let t = j as f32 / n as f32;
                let half = if t > 0.6 {
                    w * (1.0 - ((t - 0.6) / 0.4).powi(2)).max(0.0).sqrt()
                } else {
                    w
                };
                pr(
                    p,
                    at(u - half, z + h * t, d),
                    at(u + half, z + h * t, d),
                    0.028,
                    0.028,
                    0x2a201aff,
                    Mat::Matte,
                );
            }
            let v = arc(10, |t| {
                let a = t * PI;
                at(
                    u - a.cos() * (w + 0.05),
                    z + h * 0.62 + a.sin() * (h * 0.42 + 0.03),
                    d + 0.01,
                )
            });
            chain(p, &v, 0.03, 0.03, MARBLE, Mat::Matte);
        }
    }
    // the fire in its iron basket
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU;
        pr(
            p,
            [a.cos() * 0.2, a.sin() * 0.2, 3.8],
            [a.cos() * 0.31, a.sin() * 0.31, 4.02],
            0.025,
            0.02,
            IRON,
            Mat::Metal,
        );
    }
    ring(p, [0.0, 0.0, 4.02], 0.31, 0.022, IRON, Mat::Metal);
    for k in 0..18 {
        let a = k as f32 * 2.4;
        let d = 0.25 * (k as f32 / 18.0).sqrt();
        let h = 0.36 * (1.0 - d * 3.4) + 0.06;
        pr(
            p,
            [a.cos() * d, a.sin() * d, 3.94],
            [a.cos() * d * 0.6, a.sin() * d * 0.6, 4.0 + h],
            0.09,
            0.025,
            [0xffd870ffu32, 0xff9a30ff, 0xf0601cff][k % 3],
            Mat::Glow,
        );
    }
}

fn arch(p: &mut P, b: &mut B) {
    // a triumphal arch across a street that goes along x
    for s in [-1.0f32, 1.0] {
        bx(
            b,
            [0.0, s * 1.12, 0.95],
            [0.42, 0.4, 0.95],
            0.0,
            MARBLE,
            Mat::Matte,
        );
        bx(
            b,
            [0.0, s * 1.12, 0.12],
            [0.5, 0.48, 0.12],
            0.0,
            MARBLE_DK,
            Mat::Matte,
        );
        for y in [0.84f32, 1.4] {
            pr(
                p,
                [0.5, s * y, 0.24],
                [0.5, s * y, 1.86],
                0.07,
                0.06,
                TRAV,
                Mat::Matte,
            );
            ball(p, [0.5, s * y, 1.9], 0.09, MARBLE, Mat::Matte);
        }
        bx(
            b,
            [0.43, s * 1.12, 1.35],
            [0.012, 0.2, 0.2],
            0.0,
            TRAV_DK,
            Mat::Matte,
        );
        ball(p, [0.45, s * 1.12, 1.4], 0.11, MARBLE, Mat::Matte);
    }
    for k in 0..=20 {
        let a = k as f32 / 20.0 * PI;
        for x in [-0.34f32, 0.0, 0.34] {
            ball(
                p,
                [x, a.cos() * 0.8, 1.62 + a.sin() * 0.72],
                0.1,
                if k % 2 == 0 { MARBLE } else { TRAV },
                Mat::Matte,
            );
        }
    }
    for k in 0..7 {
        let z = 1.95 + k as f32 * 0.07;
        let w = ((0.75f32 + 0.09).powi(2) - (z - 1.62).powi(2))
            .max(0.0)
            .sqrt();
        for s in [-1.0f32, 1.0] {
            if w < 1.45 {
                pr(
                    p,
                    [0.0, s * (w + 0.08), z],
                    [0.0, s * 1.45, z],
                    0.05,
                    0.05,
                    MARBLE,
                    Mat::Matte,
                );
                pr(
                    p,
                    [0.36, s * (w + 0.08), z],
                    [0.36, s * 1.45, z],
                    0.05,
                    0.05,
                    MARBLE,
                    Mat::Matte,
                );
            }
        }
    }
    bx(b, [0.0, 0.0, 2.48], [0.5, 1.6, 0.07], 0.0, TRAV, Mat::Matte);
    bx(
        b,
        [0.0, 0.0, 2.82],
        [0.42, 1.48, 0.28],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 3.13],
        [0.5, 1.58, 0.05],
        0.0,
        TRAV,
        Mat::Matte,
    );
    // letters cut in the attic, and gilded
    for k in 0..15 {
        let y = -1.2 + k as f32 * 0.17;
        for z in [2.72f32, 2.92] {
            if (k * 7 + (z * 10.0) as usize) % 5 != 0 {
                pr(
                    p,
                    [0.43, y, z - 0.05],
                    [0.43, y + 0.05 * (k % 2) as f32, z + 0.05],
                    0.018,
                    0.018,
                    GOLD,
                    Mat::Metal,
                );
            }
        }
    }
    // four horses and a car, gilded
    for k in 0..4 {
        let y = -0.45 + k as f32 * 0.3;
        pr(
            p,
            [-0.05, y, 3.45],
            [0.2, y, 3.5],
            0.09,
            0.09,
            GOLD,
            Mat::Metal,
        );
        pr(
            p,
            [0.2, y, 3.52],
            [0.36, y, 3.74],
            0.07,
            0.045,
            GOLD,
            Mat::Metal,
        );
        pr(
            p,
            [0.36, y, 3.74],
            [0.47, y, 3.66],
            0.045,
            0.03,
            GOLD,
            Mat::Metal,
        );
        for x in [-0.08f32, 0.22] {
            pr(
                p,
                [x, y, 3.42],
                [x + 0.04, y, 3.2],
                0.035,
                0.022,
                BRASS,
                Mat::Metal,
            );
        }
    }
    pr(
        p,
        [-0.3, -0.25, 3.4],
        [-0.3, 0.25, 3.4],
        0.13,
        0.13,
        GOLD,
        Mat::Metal,
    );
    pr(
        p,
        [-0.3, 0.0, 3.5],
        [-0.3, 0.0, 3.85],
        0.08,
        0.06,
        GOLD,
        Mat::Metal,
    );
    ball(p, [-0.3, 0.0, 3.97], 0.07, GOLD, Mat::Metal);
}

fn crane(p: &mut P, b: &mut B) {
    // two legs and a treadwheel: a great jar of a load in the air
    bx(
        b,
        [0.0, 0.0, 0.08],
        [0.8, 0.9, 0.08],
        0.0,
        WOOD_DK,
        Mat::Wood,
    );
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [-0.5, s * 0.75, 0.1],
            [0.9, s * 0.08, 3.1],
            0.08,
            0.06,
            WOOD,
            Mat::Wood,
        );
        pr(
            p,
            [-0.9, s * 0.5, 0.1],
            [0.86, 0.0, 3.05],
            0.018,
            0.018,
            0xb09a6cff,
            Mat::Matte,
        );
    }
    for t in [0.35f32, 0.6, 0.82] {
        let (x, w, z) = (-0.5 + 1.4 * t, 0.75 - 0.67 * t, 0.1 + 3.0 * t);
        pr(p, [x, -w, z], [x, w, z], 0.045, 0.045, WOOD_DK, Mat::Wood);
    }
    for y in [-0.98f32, -0.62] {
        let v = arc(26, |t| {
            [
                -0.35 + (t * TAU).cos() * 0.75,
                y,
                0.95 + (t * TAU).sin() * 0.75,
            ]
        });
        chain(p, &v, 0.05, 0.05, WOOD, Mat::Wood);
        for k in 0..4 {
            let a = k as f32 * PI / 4.0;
            pr(
                p,
                [-0.35 + a.cos() * 0.73, y, 0.95 + a.sin() * 0.73],
                [-0.35 - a.cos() * 0.73, y, 0.95 - a.sin() * 0.73],
                0.032,
                0.032,
                WOOD_DK,
                Mat::Wood,
            );
        }
    }
    for k in 0..18 {
        let a = k as f32 / 18.0 * TAU;
        pr(
            p,
            [-0.35 + a.cos() * 0.73, -0.98, 0.95 + a.sin() * 0.73],
            [-0.35 + a.cos() * 0.73, -0.62, 0.95 + a.sin() * 0.73],
            0.03,
            0.03,
            0x9a7044ff,
            Mat::Wood,
        );
    }
    ball(p, [0.95, 0.0, 3.08], 0.13, IRON, Mat::Metal);
    for y in [-0.04f32, 0.04] {
        pr(
            p,
            [1.05, y, 3.0],
            [1.05, y, 1.75],
            0.016,
            0.016,
            0xc8b080ff,
            Mat::Matte,
        );
    }
    pr(
        p,
        [0.9, 0.0, 3.05],
        [-0.3, -0.7, 0.95],
        0.016,
        0.016,
        0xc8b080ff,
        Mat::Matte,
    );
    bx(
        b,
        [1.05, 0.0, 1.45],
        [0.3, 0.3, 0.26],
        0.3,
        MARBLE,
        Mat::Matte,
    );
    for d in [-0.22f32, 0.22] {
        pr(
            p,
            [1.05, 0.0, 1.8],
            [1.05 + d, d, 1.7],
            0.014,
            0.014,
            0xc8b080ff,
            Mat::Matte,
        );
    }
}

fn tent(p: &mut P) {
    // black goat hair on nine poles, the side open, rugs and a lamp within
    for i in 0..=26 {
        let x = -1.25 + i as f32 * 0.096;
        let v = arc(16, |t| {
            let y = -1.45 + t * 2.9;
            let peaks = [(-0.72f32), 0.0, 0.72]
                .iter()
                .map(|c| 0.34 * (-((y - c) / 0.26).powi(2)).exp())
                .fold(0.0, f32::max);
            let ridge = 1.0 - (x / 1.25).abs().powf(1.5) * 0.62;
            [
                x,
                y,
                (0.92 + peaks) * ridge + 0.12 - 0.2 * ((t - 0.5).abs() * 2.0).powi(6),
            ]
        });
        for (j, w) in v.windows(2).enumerate() {
            let c = if j % 5 == 2 {
                0x8a7a68ff
            } else if i % 9 == 4 {
                0x5a4a40ff
            } else {
                GOATHAIR
            };
            pr(p, w[0], w[1], 0.06, 0.06, c, Mat::Cloth);
        }
    }
    // the back and end walls hang
    for k in 0..28 {
        let y = -1.4 + k as f32 * 0.104;
        pr(
            p,
            [-1.22, y, 0.45],
            [-1.3, y, 0.02],
            0.06,
            0.06,
            if k % 6 < 2 { 0x8a2a28ff } else { GOATHAIR },
            Mat::Cloth,
        );
    }
    for x in [-0.6f32, 0.1, 0.8, 1.22] {
        for y in [-1.2f32, 0.0, 1.2] {
            let h = if x > 1.0 { 0.5 } else { 1.05 };
            pr(p, [x, y, 0.0], [x, y, h], 0.03, 0.026, WOOD, Mat::Wood);
        }
    }
    for y in [-1.2f32, 0.0, 1.2] {
        pr(
            p,
            [1.24, y, 0.46],
            [1.75, y * 1.1, 0.0],
            0.014,
            0.014,
            0xc8b080ff,
            Mat::Matte,
        );
        ball(p, [1.75, y * 1.1, 0.02], 0.035, WOOD_DK, Mat::Wood);
    }
    rug(
        p,
        |u, v| [-0.5 + v * 1.4, -1.0 + u * 2.0, 0.03],
        0x8a1e28ff,
        0xe8d0a0ff,
        0x1e3a5aff,
        22,
        15,
        0.056,
    );
    for (y, c) in [
        (-0.8f32, 0xd8a838ffu32),
        (-0.3, 0x2a6a6aff),
        (0.45, 0x9a2a48ff),
    ] {
        pr(
            p,
            [-0.62, y, 0.16],
            [-0.62, y + 0.34, 0.16],
            0.12,
            0.12,
            c,
            Mat::Cloth,
        );
    }
    ball(p, [0.1, 0.0, 0.86], 0.075, 0xffc060ff, Mat::Glow);
}

fn banyan(p: &mut P) {
    // more trunks than one can count, and a village sits under it
    let bark = 0x7a6a58ff;
    for k in 0..9 {
        let a = k as f32 * 0.7;
        chain(
            p,
            &[
                [a.cos() * 0.34, a.sin() * 0.34, 0.0],
                [a.cos() * 0.17, a.sin() * 0.17, 0.5],
                [a.cos() * 0.2, a.sin() * 0.2, 1.4],
            ],
            0.15,
            0.12,
            if k % 2 == 0 { bark } else { 0x65574aff },
            Mat::Wood,
        );
    }
    for k in 0..11 {
        let a = k as f32 * 0.571 + 0.2;
        let r = 1.0 + 0.5 * h2(k, 1, 91);
        let (x, y) = (a.cos() * r, a.sin() * r);
        chain(
            p,
            &[
                [a.cos() * 0.15, a.sin() * 0.15, 1.3],
                [x * 0.6, y * 0.6, 1.75],
                [x, y, 1.95],
            ],
            0.1,
            0.05,
            bark,
            Mat::Wood,
        );
        // roots let down out of the boughs
        for q in 0..2 {
            let f = 0.72 + 0.3 * q as f32;
            pr(
                p,
                [x * f, y * f, 1.85],
                [
                    x * f + 0.05,
                    y * f,
                    if (k + q) % 3 == 0 { 0.0 } else { 0.6 },
                ],
                0.03,
                if (k + q) % 3 == 0 { 0.05 } else { 0.014 },
                0x8a7a64ff,
                Mat::Wood,
            );
        }
    }
    let cols = [0x2e5224ffu32, 0x3e6a2cff, 0x528238ff, 0x6a9a48ff];
    for k in 0..150 {
        let a = k as f32 * 2.4;
        let d = 1.75 * (k as f32 / 150.0).sqrt();
        let z = 2.0 + 0.95 * (1.0 - (d / 1.75).powi(2)).max(0.0).sqrt() + 0.12 * h2(k, 2, 92);
        ball(
            p,
            [a.cos() * d, a.sin() * d, z],
            0.21,
            cols[((h2(k, 3, 93) * 2.0) as usize + (z > 2.6) as usize + (k % 7 == 0) as usize)
                .min(3)],
            Mat::Leaf,
        );
    }
    // threads tied about it, and a small red-daubed stone
    for z in [0.62f32, 0.7, 0.78] {
        ring(
            p,
            [0.0, 0.0, z],
            0.33,
            0.02,
            if z == 0.7 { 0xf0c020ff } else { 0xc82028ff },
            Mat::Cloth,
        );
    }
    pr(
        p,
        [0.55, 0.1, 0.05],
        [0.55, 0.1, 0.22],
        0.13,
        0.09,
        0xd8581cff,
        Mat::Matte,
    );
    for k in 0..7 {
        let a = k as f32 * 0.9;
        ball(
            p,
            [0.55 + a.cos() * 0.17, 0.1 + a.sin() * 0.17, 0.04],
            0.045,
            0xf0a020ff,
            Mat::Leaf,
        );
    }
}

fn obelisk(p: &mut P, b: &mut B) {
    // brought from Egypt, and set up by somebody who could not read it
    for (r, z, h) in [(0.62f32, 0.08f32, 0.08f32), (0.46, 0.24, 0.08)] {
        bx(b, [0.0, 0.0, z], [r, r, h], 0.0, TRAV, Mat::Matte);
    }
    bx(
        b,
        [0.0, 0.0, 0.62],
        [0.32, 0.32, 0.3],
        0.0,
        MARBLE,
        Mat::Matte,
    );
    for k in 0..34 {
        let t = k as f32 / 33.0;
        let r = 0.215 - 0.07 * t;
        bx(
            b,
            [0.0, 0.0, 0.96 + t * 2.7],
            [r, r, 0.045],
            0.0,
            if k % 2 == 0 { 0xb8705aff } else { 0xb06a54ff },
            Mat::Matte,
        );
        if k % 2 == 0 && k < 32 {
            let u = 0.06 * h2(k, 1, 95) - 0.03;
            for f in 0..2 {
                let at = |u: f32, z: f32| {
                    if f == 0 {
                        [r + 0.005, u, z]
                    } else {
                        [u, r + 0.005, z]
                    }
                };
                let z = 0.97 + t * 2.7;
                match (k as usize / 2 + f) % 4 {
                    0 => ring(p, at(u, z), 0.0, 0.03, 0x5a3024ff, Mat::Matte),
                    1 => pr(
                        p,
                        at(-0.07, z),
                        at(0.07, z),
                        0.014,
                        0.014,
                        0x5a3024ff,
                        Mat::Matte,
                    ),
                    2 => pr(
                        p,
                        at(u, z - 0.05),
                        at(u, z + 0.05),
                        0.016,
                        0.016,
                        0x5a3024ff,
                        Mat::Matte,
                    ),
                    _ => pr(
                        p,
                        at(-0.05, z - 0.03),
                        at(0.05, z + 0.03),
                        0.014,
                        0.014,
                        0x5a3024ff,
                        Mat::Matte,
                    ),
                }
            }
        }
    }
    for k in 0..5 {
        let r = 0.14 * (1.0 - k as f32 / 5.0);
        bx(
            b,
            [0.0, 0.0, 3.72 + k as f32 * 0.06],
            [r, r, 0.032],
            0.0,
            GOLD,
            Mat::Metal,
        );
    }
    ball(p, [0.0, 0.0, 4.06], 0.06, GOLD, Mat::Metal);
}

fn awning(p: &mut P) {
    // a length of cloth across a street from roof to roof, sagging
    for i in 0..=22 {
        let x = -1.1 + i as f32 * 0.1;
        let v = arc(14, |t| {
            [
                x,
                -1.35 + t * 2.7,
                1.98 - 0.32 * (t * PI).sin() - 0.05 * (x * 3.0).sin(),
            ]
        });
        let c = [0xd8643cffu32, 0xf0dcb4ff, 0xc8963cff][(i / 2) % 3];
        chain(p, &v, 0.06, 0.06, c, Mat::Cloth);
    }
    for (x, y) in [(-1.1f32, -1.35f32), (-1.1, 1.35), (1.1, -1.35), (1.1, 1.35)] {
        pr(
            p,
            [x, y, 0.0],
            [x, y, 2.02],
            0.04,
            0.035,
            WOOD_DK,
            Mat::Wood,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_picture_is_cut_off_by_its_frame() {
        let mut cut = vec![];
        for (what, a, n) in [
            ("small", small_sheet().whole(), N_WARM),
            ("great", great_sheet().whole(), N_WARM_GREAT),
        ] {
            let cols = a.w / a.fw;
            for k in 0..n {
                let (x0, y0) = (k % cols * a.fw, k / cols * a.fh);
                let full = |x: usize, y: usize| a.rgba[((y0 + y) * a.w + x0 + x) * 4 + 3] == 255;
                let low = (0..a.fw).filter(|&x| full(x, a.fh - 1)).count();
                let top = (0..a.fw).filter(|&x| full(x, 0)).count();
                let left = (0..a.fh).filter(|&y| full(0, y)).count();
                let right = (0..a.fh).filter(|&y| full(a.fw - 1, y)).count();
                if low + top + left + right > 0 {
                    cut.push((what, k, low, top, left, right));
                }
            }
        }
        assert!(cut.is_empty(), "(frame, low, top, left, right): {cut:?}");
    }
}
