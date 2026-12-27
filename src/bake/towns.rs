//! What a founded town gives itself as it grows (`game/growth.rs`): a
//! market place of its land's own kind, and, when it has all but become a
//! city, something to be seen from afar. One sheet of great frames, baked
//! only where there is such a town. In tiles, facing +x.
use super::china::{arc, ball, bx, chain, pr, ring, Sheet, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

/// the pictures' numbers begin here, on the warm lands' sheet as the map
/// has it (`world/warm.rs`)
pub const T_TOWNS: usize = 128;
/// the market places, by land (`LOOKS`), and then the landmarks
pub const T_MARKET: usize = 0;
pub const T_MARK: usize = 5;
pub const N_TOWNS: usize = 18;
/// Maidenburg's (`world/magd.rs`), as the map has it
pub const T_RIDER: usize = T_TOWNS + 14;
/// which look each of the `economy::LANDS` has
pub const LOOKS: [usize; 11] = [0, 0, 1, 2, 3, 4, 1, 3, 2, 1, 1];
pub const TOWN_NAMES: [&str; N_TOWNS] = [
    "Tea pavilion",
    "Market cross",
    "Garlanded well",
    "Shaded cistern",
    "Round market",
    "Drum tower",
    "Beacon tower",
    "Hill shrine",
    "Lantern tower",
    "Victory column",
    // (and some that no town founds: `studio/plan.txt`)
    "Witch's adit",
    "Great sundial",
    "Dry stepwell",
    "Elven chessboard",
    "Golden rider",
    "Copper bowls",
    "Hour-seller's cart",
    "Shadow theatre",
];

const WOOD: u32 = 0x7a5432ff;
const WOOD_DK: u32 = 0x4a3020ff;
const WOOD_LT: u32 = 0x9a7448ff;
const STONE: u32 = 0x9a968cff;
const STONE_DK: u32 = 0x6e6a62ff;
const STONE_LT: u32 = 0xbab4a4ff;
const LACQUER: u32 = 0xa83428ff;
const JADE: u32 = 0x3a7466ff;
const JADE_DK: u32 = 0x264e48ff;
const GOLD: u32 = 0xe0b040ff;
const PAPER: u32 = 0xe8583cff;
const SHINGLE: u32 = 0x6a4a3cff;
const SHINGLE_DK: u32 = 0x4e362eff;
const SAND: u32 = 0xc8a878ff;
const SAND_LT: u32 = 0xdcc094ff;
const SAND_DK: u32 = 0x9c7c54ff;
const PINK: u32 = 0xc88468ff;
const PINK_DK: u32 = 0x9a5c48ff;
const PINK_LT: u32 = 0xe0a888ff;
const MARIGOLD: u32 = 0xf0a028ff;
const MARBLE: u32 = 0xe8e2d4ff;
const MARBLE_DK: u32 = 0xb8b0a0ff;
const TILE: u32 = 0xb0583aff;
const TILE_DK: u32 = 0x8a4028ff;
const BRONZE: u32 = 0xb08444ff;
const IRON: u32 = 0x5a5e66ff;
const WATER: u32 = 0x3a7c9cff;
const DARK: u32 = 0x241a16ff;
const LEAF: u32 = 0x4a7a34ff;

pub fn sheet() -> Sheet {
    let at = super::china::CHINA_GREAT_ANCHOR;
    Sheet::new(
        N_TOWNS,
        super::COLS.min(N_TOWNS),
        (GREAT_FW, GREAT_FH),
        at,
        picture,
    )
}

fn picture(k: usize) -> (P, B) {
    let (mut p, mut b) = (vec![], vec![]);
    let (pp, bb) = (&mut p, &mut b);
    match k {
        0 => tea_pavilion(pp, bb),
        1 => market_cross(pp, bb),
        2 => garlanded_well(pp, bb),
        3 => cistern(pp, bb),
        4 => macellum(pp, bb),
        5 => drum_tower(pp, bb),
        6 => beacon(pp, bb),
        7 => shrine(pp, bb),
        8 => lantern_tower(pp, bb),
        9 => column(pp, bb),
        10 => adit(pp, bb),
        11 => gnomon(pp, bb),
        12 => stepwell(pp, bb),
        13 => chessboard(pp, bb),
        14 => rider(pp, bb),
        15 => bowls(pp, bb),
        16 => hour_cart(pp, bb),
        _ => shadows(pp, bb),
    }
    if k >= T_MARK {
        // (a landmark is to be seen from the next valley)
        for v in &mut p {
            for i in 0..3 {
                (v.a[i], v.b[i]) = (v.a[i] * TALL, v.b[i] * TALL);
            }
            (v.ra, v.rb) = (v.ra * TALL, v.rb * TALL);
        }
        for v in &mut b {
            for i in 0..3 {
                (v.c[i], v.h[i]) = (v.c[i] * TALL, v.h[i] * TALL);
            }
        }
    }
    (p, b)
}
const TALL: f32 = 1.24;

// ------------------------------------------------------------- the makings

fn bx0(b: &mut B, c: V3, h: V3, color: u32, mat: Mat) {
    bx(b, c, h, 0.0, color, mat);
}
/// A roof of four slopes from `out` half a side at height `z` to `inn` at
/// `z + h`, hollowed a little, its corners turned up by `lift`.
#[allow(clippy::too_many_arguments)]
fn roof(p: &mut P, z: f32, out: f32, inn: f32, h: f32, lift: f32, a: u32, dark: u32) {
    let rows = ((out - inn) / 0.06).ceil().max(5.0) as i32;
    for k in 0..=rows {
        let t = k as f32 / rows as f32;
        let s = out + (inn - out) * t;
        let up = z + h * t.powf(1.35);
        for side in 0..4 {
            let v = arc(10, |u| {
                let u = u * 2.0 - 1.0;
                let q = [s, u * s];
                let [x, y] = match side {
                    0 => q,
                    1 => [q[1], q[0]],
                    2 => [-q[0], q[1]],
                    _ => [q[1], -q[0]],
                };
                [x, y, up + lift * u.abs().powi(4) * (1.0 - t).powi(2)]
            });
            chain(
                p,
                &v,
                0.05,
                0.05,
                if k % 3 == 1 { dark } else { a },
                Mat::Matte,
            );
        }
    }
    // the hips
    for (x, y) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let v = arc(8, |t| {
            let s = out + (inn - out) * t + 0.02;
            let l = lift * (1.0 - t).powi(2);
            [x * s, y * s, z + h * t.powf(1.35) + l + 0.03]
        });
        chain(p, &v, 0.055, 0.045, dark, Mat::Matte);
    }
}
/// A dome or a spire: rings of the radius `r(t)` over a height `h`.
fn dome(p: &mut P, c: V3, h: f32, n: usize, r: impl Fn(f32) -> f32, col: [u32; 2]) {
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let q = [c[0], c[1], c[2] + h * t];
        ring(
            p,
            q,
            r(t).max(0.0),
            0.055,
            col[(k % 4 == 3) as usize],
            Mat::Matte,
        );
    }
}
/// A flat round: a table's top, still water.
fn disc(p: &mut P, c: V3, r: f32, color: u32, mat: Mat) {
    for k in 0..(r / 0.055) as i32 {
        ring(p, c, 0.02 + k as f32 * 0.055, 0.038, color, mat);
    }
}
fn lantern(p: &mut P, c: V3, color: u32) {
    pr(
        p,
        [c[0], c[1], c[2] + 0.2],
        c,
        0.012,
        0.012,
        DARK,
        Mat::Matte,
    );
    pr(
        p,
        [c[0], c[1], c[2] - 0.03],
        [c[0], c[1], c[2] + 0.05],
        0.075,
        0.075,
        color,
        Mat::Glow,
    );
    ball(p, [c[0], c[1], c[2] - 0.12], 0.025, GOLD, Mat::Matte);
}
fn barrel(p: &mut P, x: f32, y: f32) {
    for k in 0..5 {
        let t = k as f32 / 4.0;
        let r = 0.13 + 0.035 * (t * PI).sin();
        ring(p, [x, y, 0.05 + 0.3 * t], r, 0.045, WOOD, Mat::Wood);
    }
    ring(p, [x, y, 0.12], 0.17, 0.018, IRON, Mat::Metal);
    ring(p, [x, y, 0.28], 0.17, 0.018, IRON, Mat::Metal);
    pr(
        p,
        [x, y, 0.32],
        [x, y, 0.34],
        0.12,
        0.12,
        WOOD_LT,
        Mat::Wood,
    );
}
fn basket(p: &mut P, x: f32, y: f32, fruit: u32) {
    for k in 0..3 {
        let t = k as f32 / 2.0;
        let c = if k == 1 { WOOD } else { WOOD_LT };
        ring(
            p,
            [x, y, 0.05 + 0.1 * t],
            0.12 + 0.04 * t,
            0.035,
            c,
            Mat::Wood,
        );
    }
    for k in 0..7 {
        let a = k as f32 * 2.4;
        let d = if k == 0 { 0.0 } else { 0.09 };
        let z = 0.2 + if k == 0 { 0.05 } else { 0.0 };
        ball(
            p,
            [x + a.cos() * d, y + a.sin() * d, z],
            0.055,
            fruit,
            Mat::Matte,
        );
    }
}
fn jar(p: &mut P, x: f32, y: f32, z: f32, s: f32, color: u32) {
    for k in 0..=6 {
        let t = k as f32 / 6.0;
        let r = 0.06 + 0.085 * (t * 2.9).sin().max(0.0);
        ball(p, [x, y, z + 0.36 * s * t], r * s, color, Mat::Matte);
    }
    ring(
        p,
        [x, y, z + 0.4 * s],
        0.06 * s,
        0.022 * s,
        color,
        Mat::Matte,
    );
}
/// An arched opening on the two faces one sees, `d` from the middle: dark,
/// and framed.
#[allow(clippy::too_many_arguments)]
fn arch(p: &mut P, u: f32, z: f32, w: f32, h: f32, d: f32, frame: u32, dark: u32) {
    for f in 0..2 {
        let at = |u: f32, z: f32, d: f32| if f == 0 { [d, u, z] } else { [u, d, z] };
        let n = (h / 0.045) as i32;
        for j in 0..=n {
            let t = j as f32 / n as f32;
            let half = if t > 0.55 {
                w * (1.0 - ((t - 0.55) / 0.45).powi(2)).max(0.0).sqrt()
            } else {
                w
            };
            let z = z + h * t;
            pr(
                p,
                at(u - half, z, d),
                at(u + half, z, d),
                0.026,
                0.026,
                dark,
                Mat::Matte,
            );
        }
        let v = arc(12, |t| {
            let a = t * PI;
            at(
                u - a.cos() * (w + 0.04),
                z + h * 0.55 + a.sin() * (h * 0.45 + 0.04),
                d + 0.02,
            )
        });
        chain(p, &v, 0.03, 0.03, frame, Mat::Matte);
    }
}
fn flag(p: &mut P, a: V3, h: f32, long: f32, color: u32) {
    let top = [a[0], a[1], a[2] + h];
    pr(p, a, top, 0.025, 0.018, WOOD_DK, Mat::Wood);
    ball(p, top, 0.035, GOLD, Mat::Metal);
    for k in 0..6 {
        let z = top[2] - 0.06 - k as f32 * 0.05;
        let v = arc(7, |t| {
            [
                a[0] - t * long * 0.5,
                a[1] + t * long,
                z - 0.05 * t + 0.035 * (t * 7.0).sin(),
            ]
        });
        chain(p, &v, 0.032, 0.026, color, Mat::Cloth);
    }
}

// ------------------------------------------------------- the market places

/// China: an open pavilion on a stone floor, two roofs one on the other,
/// lanterns at its corners, and a kettle always on.
fn tea_pavilion(p: &mut P, b: &mut B) {
    bx0(b, [0.0, 0.0, 0.07], [1.42, 1.42, 0.07], STONE, Mat::Matte);
    bx0(
        b,
        [0.0, 0.0, 0.17],
        [1.28, 1.28, 0.04],
        STONE_LT,
        Mat::Matte,
    );
    for (x, y) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let (x, y) = (x * 1.05, y * 1.05);
        pr(p, [x, y, 0.2], [x, y, 1.5], 0.07, 0.065, LACQUER, Mat::Wood);
        ring(p, [x, y, 0.24], 0.08, 0.04, STONE_DK, Mat::Matte);
    }
    // beams and a fret under the eaves
    for s in [-1.05f32, 1.05] {
        bx0(b, [0.0, s, 1.44], [1.12, 0.05, 0.07], JADE, Mat::Wood);
        bx0(b, [s, 0.0, 1.44], [0.05, 1.12, 0.07], JADE, Mat::Wood);
    }
    for k in 0..9 {
        let u = -0.92 + k as f32 * 0.23;
        for f in 0..2 {
            let at = |z: f32| if f == 0 { [1.05, u, z] } else { [u, 1.05, z] };
            pr(p, at(1.2), at(1.38), 0.018, 0.018, GOLD, Mat::Wood);
        }
    }
    roof(p, 1.52, 1.52, 0.5, 0.46, 0.24, JADE, JADE_DK);
    bx0(b, [0.0, 0.0, 2.05], [0.44, 0.44, 0.1], LACQUER, Mat::Wood);
    roof(p, 2.12, 0.82, 0.06, 0.5, 0.18, JADE, JADE_DK);
    for (r, z) in [(0.09f32, 2.68f32), (0.11, 2.8), (0.06, 2.93)] {
        ball(p, [0.0, 0.0, z], r, GOLD, Mat::Metal);
    }
    for (x, y) in [(1.4f32, 1.4f32), (1.4, -1.4), (-1.4, 1.4)] {
        lantern(p, [x, y, 1.42], PAPER);
    }
    // the table, the kettle, cups, and stools
    pr(
        p,
        [0.35, 0.3, 0.2],
        [0.35, 0.3, 0.5],
        0.06,
        0.06,
        WOOD_DK,
        Mat::Wood,
    );
    disc(p, [0.35, 0.3, 0.54], 0.33, WOOD, Mat::Wood);
    ball(p, [0.3, 0.26, 0.66], 0.1, 0x3a3e46ff, Mat::Metal);
    for a in [0.4f32, 1.9, 4.6] {
        let q = [0.35 + a.cos() * 0.22, 0.3 + a.sin() * 0.22, 0.6];
        ball(p, q, 0.035, 0xdce8f0ff, Mat::Matte);
    }
    for (x, y) in [(0.85f32, 0.35f32), (0.3, 0.85)] {
        pr(p, [x, y, 0.22], [x, y, 0.4], 0.12, 0.13, LACQUER, Mat::Wood);
    }
    basket(p, 1.62, 0.4, LEAF);
    basket(p, 1.6, -0.2, 0xd8b060ff);
}

/// The North: a stone cross on its steps, a shingled roof about its shaft
/// on oak posts, barrels, and somebody's cabbages.
fn market_cross(p: &mut P, b: &mut B) {
    for (k, r) in [1.4f32, 1.15, 0.9].into_iter().enumerate() {
        let z = 0.06 + k as f32 * 0.12;
        let c = if k == 1 { STONE_LT } else { STONE };
        bx0(b, [0.0, 0.0, z], [r, r, 0.06], c, Mat::Matte);
    }
    bx0(b, [0.0, 0.0, 1.2], [0.16, 0.16, 0.85], STONE_LT, Mat::Matte);
    for (x, y) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let (x, y) = (x * 0.98, y * 0.98);
        pr(p, [x, y, 0.24], [x, y, 1.42], 0.075, 0.07, WOOD, Mat::Wood);
        // a brace each way
        pr(
            p,
            [x, y, 1.05],
            [x * 0.62, y, 1.4],
            0.04,
            0.04,
            WOOD_DK,
            Mat::Wood,
        );
        pr(
            p,
            [x, y, 1.05],
            [x, y * 0.62, 1.4],
            0.04,
            0.04,
            WOOD_DK,
            Mat::Wood,
        );
    }
    for s in [-0.98f32, 0.98] {
        bx0(b, [0.0, s, 1.42], [1.06, 0.06, 0.06], WOOD_DK, Mat::Wood);
        bx0(b, [s, 0.0, 1.42], [0.06, 1.06, 0.06], WOOD_DK, Mat::Wood);
    }
    roof(p, 1.48, 1.32, 0.2, 0.78, 0.0, SHINGLE, SHINGLE_DK);
    // the cross over all, with a ring about its arms
    bx0(b, [0.0, 0.0, 2.7], [0.1, 0.1, 0.5], STONE_LT, Mat::Matte);
    bx0(
        b,
        [0.0, 0.0, 2.92],
        [0.08, 0.36, 0.08],
        STONE_LT,
        Mat::Matte,
    );
    let v = arc(20, |t| {
        let a = t * TAU;
        [0.04, a.cos() * 0.24, 2.92 + a.sin() * 0.24]
    });
    chain(p, &v, 0.035, 0.035, STONE, Mat::Matte);
    // a bell for the opening of the market
    pr(
        p,
        [0.98, 0.0, 1.38],
        [0.98, 0.0, 1.26],
        0.015,
        0.015,
        IRON,
        Mat::Metal,
    );
    pr(
        p,
        [0.98, 0.0, 1.24],
        [0.98, 0.0, 1.1],
        0.06,
        0.1,
        BRONZE,
        Mat::Metal,
    );
    barrel(p, 1.55, 0.55);
    barrel(p, 1.62, 0.12);
    basket(p, 0.5, 1.6, 0x8ab858ff);
    basket(p, 0.05, 1.62, 0xc83c30ff);
    flag(p, [-0.98, 0.98, 1.4], 1.05, 0.5, 0x2c4a8cff);
}

/// The tropics: a well under a small domed kiosk of pink stone, hung with
/// marigolds, lamps on its steps.
fn garlanded_well(p: &mut P, b: &mut B) {
    bx0(b, [0.0, 0.0, 0.07], [1.4, 1.4, 0.07], PINK_DK, Mat::Matte);
    bx0(b, [0.0, 0.0, 0.2], [1.14, 1.14, 0.07], PINK, Mat::Matte);
    // the well
    for k in 0..4 {
        ring(
            p,
            [0.0, 0.0, 0.3 + k as f32 * 0.08],
            0.44,
            0.055,
            PINK_LT,
            Mat::Matte,
        );
    }
    disc(p, [0.0, 0.0, 0.44], 0.42, WATER, Mat::Metal);
    for (x, y) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let (x, y) = (x * 0.92, y * 0.92);
        bx0(b, [x, y, 0.36], [0.12, 0.12, 0.09], PINK_LT, Mat::Matte);
        pr(
            p,
            [x, y, 0.42],
            [x, y, 1.5],
            0.075,
            0.06,
            PINK_LT,
            Mat::Matte,
        );
        bx0(b, [x, y, 1.52], [0.12, 0.12, 0.05], PINK_LT, Mat::Matte);
    }
    // cusped arches between the posts, and the eave
    for f in 0..2 {
        let v = arc(26, |t| {
            let a = t * PI;
            let cusp = 0.05 * (t * PI * 5.0).sin().abs();
            let (u, z) = (-a.cos() * 0.8, 1.16 + a.sin() * 0.3 - cusp);
            if f == 0 {
                [0.92, u, z]
            } else {
                [u, 0.92, z]
            }
        });
        chain(p, &v, 0.05, 0.05, PINK, Mat::Matte);
    }
    bx0(b, [0.0, 0.0, 1.62], [1.05, 1.05, 0.05], PINK, Mat::Matte);
    bx0(b, [0.0, 0.0, 1.7], [1.24, 1.24, 0.035], PINK_LT, Mat::Matte);
    bx0(b, [0.0, 0.0, 1.8], [0.86, 0.86, 0.08], PINK, Mat::Matte);
    let onion = |t: f32| 0.74 * (1.0 - t * t).max(0.0).powf(0.55) * (1.0 + 0.16 * (t * PI).sin());
    dome(p, [0.0, 0.0, 1.88], 0.78, 15, onion, [PINK_LT, PINK]);
    pr(
        p,
        [0.0, 0.0, 2.64],
        [0.0, 0.0, 3.0],
        0.03,
        0.015,
        GOLD,
        Mat::Metal,
    );
    ball(p, [0.0, 0.0, 2.74], 0.07, GOLD, Mat::Metal);
    ball(p, [0.0, 0.0, 2.88], 0.045, GOLD, Mat::Metal);
    for (x, y) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0)] {
        let c = [x * 1.05, y * 1.05, 1.74];
        dome(
            p,
            c,
            0.26,
            5,
            |t| 0.16 * (1.0 - t * t).max(0.0).sqrt(),
            [PINK_LT, PINK],
        );
        ball(p, [c[0], c[1], 2.06], 0.03, GOLD, Mat::Metal);
    }
    // garlands swagged from the eave
    for f in 0..2 {
        for g in 0..3 {
            let u0 = -1.14 + g as f32 * 0.76;
            for k in 0..=10 {
                let t = k as f32 / 10.0;
                let (u, z) = (u0 + t * 0.76, 1.62 - 0.24 * (t * PI).sin());
                let q = if f == 0 { [1.25, u, z] } else { [u, 1.25, z] };
                let c = [MARIGOLD, 0xe86820ff, MARIGOLD, 0xf4e8c8ff][k % 4];
                ball(p, q, 0.05, c, Mat::Matte);
            }
        }
    }
    // brass pots, and lamps on the steps
    for (x, y, s) in [
        (1.5f32, 0.5f32, 0.8f32),
        (1.55, 0.15, 0.65),
        (0.45, 1.52, 0.75),
    ] {
        jar(p, x, y, 0.0, s, 0xc89a44ff);
    }
    for (x, y) in [(1.28f32, -0.6f32), (-0.6, 1.28)] {
        ball(p, [x, y, 0.17], 0.05, 0x8a4e30ff, Mat::Matte);
        ball(p, [x, y, 0.23], 0.03, 0xffd070ff, Mat::Glow);
    }
}

/// The desert: a round cistern in a floor of mud brick, sails of striped
/// cloth over it on palm trunks, water jars, a trough.
fn cistern(p: &mut P, b: &mut B) {
    bx0(b, [0.0, 0.0, 0.05], [1.42, 1.42, 0.05], SAND, Mat::Matte);
    for k in 0..6 {
        let c = if k == 3 { SAND_DK } else { SAND_LT };
        ring(
            p,
            [0.0, 0.0, 0.12 + k as f32 * 0.075],
            0.68,
            0.06,
            c,
            Mat::Matte,
        );
    }
    disc(p, [0.0, 0.0, 0.42], 0.66, WATER, Mat::Metal);
    for a in [0.3f32, 2.2, 4.0] {
        let v = arc(6, |t| {
            let a = a + t * 0.9;
            [a.cos() * 0.36, a.sin() * 0.36, 0.46]
        });
        chain(p, &v, 0.02, 0.01, 0x9cd0e0ff, Mat::Metal);
    }
    let post = [
        (1.2f32, 1.2f32, 1.55f32),
        (1.2, -1.2, 1.75),
        (-1.2, 1.2, 1.75),
        (-1.2, -1.2, 2.35),
    ];
    for (x, y, h) in post {
        for k in 0..9 {
            let z = h * k as f32 / 8.0;
            let c = if k % 2 == 0 { WOOD } else { WOOD_LT };
            pr(
                p,
                [x, y, z],
                [x, y, z + h / 9.0],
                0.085,
                0.065,
                c,
                Mat::Wood,
            );
        }
    }
    // the sail, sagging between its four corners
    let at = |u: f32, v: f32| {
        let z = post[3].2 * (1.0 - u) * (1.0 - v)
            + post[1].2 * u * (1.0 - v)
            + post[2].2 * (1.0 - u) * v
            + post[0].2 * u * v;
        let sag = 0.32 * (u * PI).sin() * (v * PI).sin();
        // (its edges drawn in)
        let (iu, iv) = (0.2 * (v * PI).sin(), 0.2 * (u * PI).sin());
        let (x, y) = ((u * 2.0 - 1.0) * (1.25 - iu), (v * 2.0 - 1.0) * (1.25 - iv));
        [x, y, z - sag]
    };
    for k in 0..=34 {
        let u = k as f32 / 34.0;
        let c = [0xb03a2cff, 0xb03a2cff, 0xf0dcb4ff, 0xc8963cff, 0xf0dcb4ff][(k / 2) % 5];
        chain(p, &arc(16, |v| at(u, v)), 0.05, 0.05, c, Mat::Cloth);
    }
    for u in [0.0f32, 1.0] {
        for k in 1..8 {
            let q = at(u, k as f32 / 8.0);
            pr(
                p,
                q,
                [q[0], q[1], q[2] - 0.12],
                0.02,
                0.012,
                0xc8963cff,
                Mat::Cloth,
            );
        }
    }
    // the bucket on its rope, the jars, a trough of water
    pr(
        p,
        [0.5, 0.45, 0.55],
        [0.5, 0.45, 0.72],
        0.08,
        0.1,
        WOOD,
        Mat::Wood,
    );
    for (x, y, s) in [
        (1.5f32, 0.42f32, 1.0f32),
        (1.52, 0.08, 0.85),
        (1.25, 0.25, 0.9),
    ] {
        jar(p, x, y, 0.05, s, 0xc07848ff);
    }
    bx0(b, [0.1, 1.48, 0.15], [0.5, 0.15, 0.13], SAND_DK, Mat::Matte);
    bx0(b, [0.1, 1.48, 0.28], [0.44, 0.1, 0.012], WATER, Mat::Metal);
}

/// Rome: a round hall of columns under a tiled cone, fish and figs on its
/// marble counters.
fn macellum(p: &mut P, _b: &mut B) {
    for (r, z) in [(1.42f32, 0.05f32), (1.28, 0.14)] {
        for k in 0..12 {
            let q = r * (k as f32 + 0.5) / 12.0;
            ring(
                p,
                [0.0, 0.0, z],
                q,
                0.065,
                if z < 0.1 { MARBLE_DK } else { MARBLE },
                Mat::Matte,
            );
        }
    }
    // the counter within, and what is on it
    for k in 0..5 {
        ring(
            p,
            [0.0, 0.0, 0.24 + k as f32 * 0.07],
            0.55,
            0.05,
            MARBLE_DK,
            Mat::Matte,
        );
    }
    disc(p, [0.0, 0.0, 0.58], 0.64, MARBLE, Mat::Matte);
    for k in 0..14 {
        let a = k as f32 / 14.0 * TAU;
        let c = [0x9cb0c0ff, 0x6a3a5cff, 0xb8c86cff, 0xd8703cff][k / 4 % 4];
        ball(
            p,
            [a.cos() * 0.46, a.sin() * 0.46, 0.67],
            0.06,
            c,
            Mat::Matte,
        );
    }
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU + 0.2;
        let (x, y) = (a.cos() * 1.12, a.sin() * 1.12);
        pr(
            p,
            [x, y, 0.2],
            [x, y, 0.27],
            0.115,
            0.11,
            MARBLE,
            Mat::Matte,
        );
        pr(
            p,
            [x, y, 0.27],
            [x, y, 1.42],
            0.075,
            0.062,
            MARBLE,
            Mat::Matte,
        );
        pr(p, [x, y, 1.42], [x, y, 1.5], 0.08, 0.12, MARBLE, Mat::Matte);
    }
    ring(p, [0.0, 0.0, 1.56], 1.12, 0.075, MARBLE, Mat::Matte);
    ring(p, [0.0, 0.0, 1.66], 1.14, 0.05, TILE_DK, Mat::Matte);
    ring(p, [0.0, 0.0, 1.72], 1.18, 0.06, MARBLE, Mat::Matte);
    let cone = |t: f32| 1.24 * (1.0 - t) + 0.05;
    dome(p, [0.0, 0.0, 1.78], 0.72, 20, cone, [TILE, TILE_DK]);
    // ribs of the tiles, and a bronze dolphin over all
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        let (x, y) = (a.cos(), a.sin());
        pr(
            p,
            [x * 1.27, y * 1.27, 1.83],
            [x * 0.08, y * 0.08, 2.54],
            0.035,
            0.03,
            TILE_DK,
            Mat::Matte,
        );
    }
    let v = arc(10, |t| {
        let a = t * PI * 0.9;
        [0.0, 0.2 - 0.4 * t, 2.58 + a.sin() * 0.24]
    });
    chain(p, &v, 0.075, 0.03, BRONZE, Mat::Metal);
    pr(
        p,
        [0.0, -0.2, 2.66],
        [0.0, -0.3, 2.8],
        0.03,
        0.05,
        BRONZE,
        Mat::Metal,
    );
    basket(p, 1.55, 0.35, 0x6a3a5cff);
    basket(p, 0.4, 1.56, 0xd8b060ff);
}

// ---------------------------------------------------------- the landmarks

/// China: a drum tower, two storeys of red timber on a stone base.
fn drum_tower(p: &mut P, b: &mut B) {
    bx0(b, [0.0, 0.0, 0.4], [1.12, 1.12, 0.4], STONE, Mat::Stone);
    bx0(b, [0.0, 0.0, 0.83], [1.2, 1.2, 0.05], STONE_LT, Mat::Matte);
    arch(p, 0.0, 0.05, 0.24, 0.62, 1.13, STONE_LT, DARK);
    for (z, w, out, h) in [
        (0.88f32, 0.86f32, 1.22f32, 0.86f32),
        (2.1, 0.64, 0.98, 0.72),
    ] {
        bx0(
            b,
            [0.0, 0.0, z + h / 2.0],
            [w * 0.8, w * 0.8, h / 2.0],
            0x7a2820ff,
            Mat::Wood,
        );
        for f in 0..2 {
            for k in 0..4 {
                let u = (k as f32 / 1.5 - 1.0) * w;
                let at = |z: f32| if f == 0 { [w, u, z] } else { [u, w, z] };
                pr(p, at(z), at(z + h), 0.05, 0.05, LACQUER, Mat::Wood);
            }
            // a rail, and paper windows lit from within
            let at = |u: f32, z: f32, d: f32| if f == 0 { [d, u, z] } else { [u, d, z] };
            for r in [0.12f32, 0.24] {
                pr(
                    p,
                    at(-w, z + r, w + 0.1),
                    at(w, z + r, w + 0.1),
                    0.025,
                    0.025,
                    GOLD,
                    Mat::Wood,
                );
            }
            for u in [-0.38f32, 0.0, 0.38] {
                let u = u * w * 1.6;
                pr(
                    p,
                    at(u, z + 0.36, w * 0.82),
                    at(u, z + h - 0.16, w * 0.82),
                    0.08,
                    0.08,
                    0xf0d890ff,
                    Mat::Matte,
                );
            }
        }
        bx0(
            b,
            [0.0, 0.0, z + h + 0.03],
            [w + 0.08, w + 0.08, 0.05],
            JADE,
            Mat::Wood,
        );
        let top = if z < 1.0 { 0.6 } else { 0.07 };
        roof(
            p,
            z + h + 0.06,
            out,
            top,
            if z < 1.0 { 0.34 } else { 0.5 },
            0.2,
            JADE,
            JADE_DK,
        );
    }
    // the great drum, seen on the upper floor
    pr(
        p,
        [0.66, 0.0, 2.5],
        [0.76, 0.0, 2.5],
        0.2,
        0.2,
        0xe8d8b0ff,
        Mat::Matte,
    );
    for (r, z) in [(0.09f32, 3.42f32), (0.11, 3.53), (0.05, 3.66)] {
        ball(p, [0.0, 0.0, z], r, GOLD, Mat::Metal);
    }
    for (x, y) in [(1.2f32, 1.2f32), (1.2, -1.2), (-1.2, 1.2)] {
        lantern(p, [x * 0.96, y * 0.96, 1.66], PAPER);
    }
}

/// The North: a watchtower of oak on splayed legs over a stone foot, a
/// shingled cap, and a fire basket that is lit at dusk.
fn beacon(p: &mut P, b: &mut B) {
    bx0(b, [0.0, 0.0, 0.42], [0.9, 0.9, 0.42], STONE, Mat::Stone);
    bx0(
        b,
        [0.0, 0.0, 0.87],
        [0.98, 0.98, 0.05],
        STONE_LT,
        Mat::Matte,
    );
    arch(p, 0.0, 0.03, 0.2, 0.62, 0.91, STONE_LT, DARK);
    let leg = |t: f32| 0.82 - 0.24 * t;
    for (x, y) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let (a, c) = (leg(0.0), leg(1.0));
        pr(
            p,
            [x * a, y * a, 0.9],
            [x * c, y * c, 2.5],
            0.075,
            0.065,
            WOOD,
            Mat::Wood,
        );
    }
    // braced crosswise, twice
    for k in 0..2 {
        let (t0, t1) = (k as f32 * 0.5, k as f32 * 0.5 + 0.5);
        let (a, c) = (leg(t0), leg(t1));
        let (z0, z1) = (0.9 + 1.6 * t0, 0.9 + 1.6 * t1);
        for f in 0..4 {
            let at = |d: f32, u: f32, z: f32| match f {
                0 => [d, u, z],
                1 => [u, d, z],
                2 => [-d, u, z],
                _ => [u, -d, z],
            };
            pr(
                p,
                at(a, -a, z0),
                at(c, c, z1),
                0.035,
                0.035,
                WOOD_DK,
                Mat::Wood,
            );
            pr(
                p,
                at(a, a, z0),
                at(c, -c, z1),
                0.035,
                0.035,
                WOOD_DK,
                Mat::Wood,
            );
            pr(
                p,
                at(c, -c, z1),
                at(c, c, z1),
                0.04,
                0.04,
                WOOD_LT,
                Mat::Wood,
            );
        }
    }
    // a ladder up the front
    for y in [-0.13f32, 0.13] {
        pr(
            p,
            [1.0, y, 0.9],
            [0.72, y, 2.55],
            0.025,
            0.025,
            WOOD_LT,
            Mat::Wood,
        );
    }
    for k in 0..11 {
        let t = k as f32 / 10.0;
        let (x, z) = (1.0 - 0.28 * t, 0.95 + 1.6 * t);
        pr(
            p,
            [x, -0.13, z],
            [x, 0.13, z],
            0.02,
            0.02,
            WOOD_LT,
            Mat::Wood,
        );
    }
    // the watch room, open above its boards, and its cap
    bx0(b, [0.0, 0.0, 2.55], [0.86, 0.86, 0.05], WOOD_DK, Mat::Wood);
    for s in [-0.8f32, 0.8] {
        bx0(b, [0.0, s, 2.76], [0.84, 0.035, 0.17], WOOD, Mat::Wood);
        bx0(b, [s, 0.0, 2.76], [0.035, 0.84, 0.17], WOOD, Mat::Wood);
    }
    for (x, y) in [
        (0.78f32, 0.78f32),
        (0.78, -0.78),
        (-0.78, 0.78),
        (-0.78, -0.78),
    ] {
        pr(p, [x, y, 2.6], [x, y, 3.3], 0.05, 0.05, WOOD_DK, Mat::Wood);
    }
    roof(p, 3.3, 1.08, 0.06, 0.62, 0.0, SHINGLE, SHINGLE_DK);
    ball(p, [0.0, 0.0, 3.98], 0.06, IRON, Mat::Metal);
    // the basket on its arm (its fire is drawn over it)
    pr(
        p,
        [0.8, 0.5, 2.9],
        [1.25, 0.72, 3.0],
        0.03,
        0.03,
        IRON,
        Mat::Metal,
    );
    for k in 0..3 {
        ring(
            p,
            [1.25, 0.72, 2.98 + k as f32 * 0.07],
            0.07 + k as f32 * 0.025,
            0.018,
            IRON,
            Mat::Metal,
        );
    }
    for (x, y) in [(1.22f32, 0.72f32), (1.28, 0.7), (1.25, 0.76)] {
        ball(p, [x, y, 3.1], 0.05, 0x3a2418ff, Mat::Matte);
    }
    flag(p, [-0.78, 0.78, 3.2], 0.9, 0.55, 0xa82a24ff);
}

/// The tropics: a shrine with a curving spire of many tiers, a flag on it,
/// lions at the door.
fn shrine(p: &mut P, b: &mut B) {
    for (r, z, c) in [
        (1.4f32, 0.08f32, PINK_DK),
        (1.2, 0.24, PINK),
        (1.05, 0.4, PINK_LT),
    ] {
        bx0(b, [0.0, 0.0, z], [r, r, 0.08], c, Mat::Matte);
    }
    bx0(b, [0.0, 0.0, 0.92], [0.8, 0.8, 0.46], PINK, Mat::Matte);
    for f in 0..2 {
        for u in [-0.74f32, -0.5, 0.5, 0.74] {
            let at = |z: f32| if f == 0 { [0.83, u, z] } else { [u, 0.83, z] };
            pr(p, at(0.5), at(1.34), 0.05, 0.045, PINK_LT, Mat::Matte);
        }
    }
    arch(p, 0.0, 0.5, 0.24, 0.66, 0.84, GOLD, DARK);
    bx0(b, [0.0, 0.0, 1.42], [0.98, 0.98, 0.05], PINK_LT, Mat::Matte);
    // the spire: bands that draw in, faster toward the top
    let n = 22;
    for k in 0..n {
        let t = k as f32 / n as f32;
        let r = 0.84 * (1.0 - t.powf(2.1) * 0.78);
        let c = [PINK, PINK_LT, PINK, PINK_DK][k % 4];
        let grow = if k % 4 == 1 { 0.035 } else { 0.0 };
        bx0(
            b,
            [0.0, 0.0, 1.5 + t * 1.75],
            [r + grow, r * 0.72, 0.042],
            c,
            Mat::Matte,
        );
        bx0(
            b,
            [0.0, 0.0, 1.5 + t * 1.75],
            [r * 0.72, r + grow, 0.042],
            c,
            Mat::Matte,
        );
        // a ridge down the middle of each face, with a small niche
        let q = 0.13 * (1.0 - t * 0.6);
        bx0(
            b,
            [0.0, 0.0, 1.5 + t * 1.75],
            [r + 0.07, q, 0.042],
            PINK_LT,
            Mat::Matte,
        );
        bx0(
            b,
            [0.0, 0.0, 1.5 + t * 1.75],
            [q, r + 0.07, 0.042],
            PINK_LT,
            Mat::Matte,
        );
    }
    dome(
        p,
        [0.0, 0.0, 3.24],
        0.18,
        4,
        |t| 0.3 * (t * PI).sin().max(0.2),
        [PINK_LT, PINK],
    );
    ball(p, [0.0, 0.0, 3.52], 0.1, GOLD, Mat::Metal);
    ball(p, [0.0, 0.0, 3.66], 0.055, GOLD, Mat::Metal);
    flag(p, [0.0, 0.0, 3.6], 0.62, 0.45, MARIGOLD);
    for (x, y) in [(1.32f32, 0.42f32), (1.32, -0.42)] {
        // a lion, sitting
        bx0(b, [x, y, 0.12], [0.16, 0.12, 0.1], PINK_LT, Mat::Matte);
        pr(
            p,
            [x - 0.06, y, 0.3],
            [x + 0.04, y, 0.46],
            0.1,
            0.08,
            SAND_LT,
            Mat::Matte,
        );
        ball(p, [x + 0.07, y, 0.58], 0.09, SAND, Mat::Matte);
        ring(p, [x + 0.02, y, 0.56], 0.08, 0.04, MARIGOLD, Mat::Matte);
    }
    for y in [-0.2f32, 0.2] {
        ball(p, [1.12, y, 0.53], 0.045, 0x8a4e30ff, Mat::Matte);
        ball(p, [1.12, y, 0.59], 0.028, 0xffd070ff, Mat::Glow);
    }
}

/// The desert: a tower of mud brick, drawn in as it goes up, white bands
/// of gypsum round it, a lantern room on top for those out on the sands.
fn lantern_tower(p: &mut P, b: &mut B) {
    let n = 30;
    for k in 0..n {
        let t = k as f32 / n as f32;
        let r = 0.98 - 0.36 * t;
        let c = match k {
            9 | 19 | 28 => 0xf0e8d8ff,
            _ if k % 2 == 0 => SAND,
            _ => 0xc0a070ff,
        };
        bx0(b, [0.0, 0.0, 0.05 + t * 2.75], [r, r, 0.048], c, Mat::Matte);
    }
    arch(p, 0.0, 0.04, 0.2, 0.62, 0.99, 0xf0e8d8ff, WOOD_DK);
    for (u, z, d) in [
        (-0.34f32, 1.12f32, 0.86f32),
        (0.34, 1.12, 0.86),
        (0.0, 1.95, 0.745),
    ] {
        arch(p, u, z, 0.1, 0.34, d, 0xf0e8d8ff, 0x5a3a28ff);
    }
    // zigzags in gypsum under the top
    for f in 0..2 {
        let v = arc(14, |t| {
            let (u, z) = (
                (t * 2.0 - 1.0) * 0.6,
                2.42 + 0.07 * ((t * 14.0) as i32 % 2) as f32,
            );
            if f == 0 {
                [0.69, u, z]
            } else {
                [u, 0.69, z]
            }
        });
        chain(p, &v, 0.022, 0.022, 0xf0e8d8ff, Mat::Matte);
    }
    // beam ends, a parapet with horns, and the lantern room
    for f in 0..2 {
        for k in 0..5 {
            let u = -0.5 + k as f32 * 0.25;
            let at = |d: f32| if f == 0 { [d, u, 2.7] } else { [u, d, 2.7] };
            pr(p, at(0.5), at(0.86), 0.03, 0.03, WOOD_DK, Mat::Wood);
        }
    }
    bx0(b, [0.0, 0.0, 2.86], [0.76, 0.76, 0.05], SAND_LT, Mat::Matte);
    for (x, y) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        pr(
            p,
            [x * 0.68, y * 0.68, 2.9],
            [x * 0.7, y * 0.7, 3.2],
            0.08,
            0.02,
            0xf0e8d8ff,
            Mat::Matte,
        );
        pr(
            p,
            [x * 0.36, y * 0.36, 2.9],
            [x * 0.36, y * 0.36, 3.4],
            0.05,
            0.05,
            SAND_LT,
            Mat::Matte,
        );
    }
    pr(
        p,
        [0.0, 0.0, 2.95],
        [0.0, 0.0, 3.15],
        0.14,
        0.1,
        BRONZE,
        Mat::Metal,
    );
    bx0(
        b,
        [0.0, 0.0, 3.43],
        [0.48, 0.48, 0.05],
        0xf0e8d8ff,
        Mat::Matte,
    );
    let cap = |t: f32| 0.42 * (1.0 - t * t).max(0.0).sqrt();
    dome(p, [0.0, 0.0, 3.48], 0.4, 8, cap, [0x4a9a94ff, 0x3a7c80ff]);
    ball(p, [0.0, 0.0, 3.94], 0.05, GOLD, Mat::Metal);
}

/// Rome: a column wound about with a tale in marble, the town's own good
/// fortune in gilded bronze at the top of it.
fn column(p: &mut P, b: &mut B) {
    for (r, z) in [(1.1f32, 0.07f32), (0.95, 0.2), (0.8, 0.32)] {
        bx0(b, [0.0, 0.0, z], [r, r, 0.07], MARBLE_DK, Mat::Matte);
    }
    bx0(b, [0.0, 0.0, 0.72], [0.56, 0.56, 0.34], MARBLE, Mat::Matte);
    bx0(b, [0.0, 0.0, 1.09], [0.66, 0.66, 0.05], MARBLE, Mat::Matte);
    // words nobody has to read
    for f in 0..2 {
        for (k, z) in [0.86f32, 0.74, 0.62].into_iter().enumerate() {
            for j in 0..8 {
                let u = -0.38 + j as f32 * 0.1;
                if (j + k) % 5 == 4 {
                    continue;
                }
                let at = |u: f32| if f == 0 { [0.57, u, z] } else { [u, 0.57, z] };
                pr(p, at(u), at(u + 0.05), 0.016, 0.016, 0x8a5a3cff, Mat::Matte);
            }
        }
    }
    for k in 0..46 {
        let t = k as f32 / 45.0;
        let c = if k % 9 == 4 { MARBLE_DK } else { MARBLE };
        let z = 1.18 + t * 1.75;
        pr(
            p,
            [0.0, 0.0, z],
            [0.0, 0.0, z + 0.02],
            0.34 - 0.05 * t,
            0.34 - 0.05 * t,
            c,
            Mat::Matte,
        );
    }
    // the tale, going round and up, people in it
    for k in 0..260 {
        let t = k as f32 / 260.0;
        let a = t * TAU * 6.0;
        let r = 0.355 - 0.05 * t;
        let q = [a.cos() * r, a.sin() * r, 1.24 + t * 1.66];
        ball(p, q, 0.022, 0xa89c88ff, Mat::Matte);
        if k % 5 == 2 {
            pr(
                p,
                [q[0], q[1], q[2] + 0.07],
                [q[0], q[1], q[2] + 0.17],
                0.03,
                0.022,
                0xd0c6b2ff,
                Mat::Matte,
            );
        }
    }
    bx0(b, [0.0, 0.0, 3.0], [0.42, 0.42, 0.06], MARBLE, Mat::Matte);
    pr(
        p,
        [0.0, 0.0, 3.06],
        [0.0, 0.0, 3.16],
        0.2,
        0.17,
        MARBLE,
        Mat::Matte,
    );
    // Fortune: her gown, her horn of plenty, a wreath held out, wings
    pr(
        p,
        [0.0, 0.0, 3.2],
        [0.0, 0.0, 3.52],
        0.14,
        0.085,
        GOLD,
        Mat::Metal,
    );
    pr(
        p,
        [0.0, 0.0, 3.52],
        [0.0, 0.0, 3.66],
        0.085,
        0.075,
        GOLD,
        Mat::Metal,
    );
    ball(p, [0.0, 0.0, 3.8], 0.07, GOLD, Mat::Metal);
    pr(
        p,
        [0.02, 0.08, 3.66],
        [0.18, 0.2, 3.82],
        0.03,
        0.025,
        GOLD,
        Mat::Metal,
    );
    let v = arc(12, |t| {
        let a = t * TAU;
        [0.2, 0.24 + a.cos() * 0.07, 3.9 + a.sin() * 0.07]
    });
    chain(p, &v, 0.02, 0.02, 0xf4d880ff, Mat::Metal);
    pr(
        p,
        [0.05, -0.1, 3.6],
        [0.1, -0.24, 3.78],
        0.03,
        0.06,
        GOLD,
        Mat::Metal,
    );
    for s in [-1.0f32, 1.0] {
        for k in 0..4 {
            let q = k as f32 * 0.06;
            pr(
                p,
                [-0.05, s * 0.06, 3.62 - q],
                [-0.16, s * (0.3 - q * 0.6), 3.86 - q * 2.0],
                0.03,
                0.02,
                GOLD,
                Mat::Metal,
            );
        }
    }
}

/// The mouth of the Witch's mine: a hill of spoil with a door in it, framed
/// in trunks, a tub on its rails, and her leaning lamps of green glass.
fn adit(p: &mut P, b: &mut B) {
    const EARTH: [u32; 4] = [0x5a4a3cff, 0x6a5644ff, 0x4a3c32ff, 0x766250ff];
    // the hill behind, heaped of lumps
    for k in 0..150 {
        let f = |n: u32| (((k as u32 * 2_654_435_761u32) >> (n * 7)) & 127) as f32 / 127.0;
        let (a, r) = (k as f32 * 2.399, (k as f32 / 150.0).sqrt());
        let (x, y) = (-0.35 + a.cos() * r * 0.92, a.sin() * r * 1.12);
        let h = 1.75 * (1.0 - r * r).max(0.0) + 0.08;
        ball(
            p,
            [x, y, h * 0.85],
            0.22 + 0.12 * f(1),
            EARTH[k % 4],
            Mat::Matte,
        );
        if k % 3 == 0 {
            ball(p, [x, y, h * 0.4], 0.3, EARTH[(k + 1) % 4], Mat::Matte);
        }
    }
    // the way in, dark, and its frame of trunks
    bx0(
        b,
        [0.52, 0.0, 0.5],
        [0.2, 0.42, 0.5],
        0x0c0a0cff,
        Mat::Matte,
    );
    for y in [-0.5f32, 0.5] {
        pr(
            p,
            [0.76, y, 0.0],
            [0.7, y * 0.9, 1.16],
            0.1,
            0.085,
            WOOD_DK,
            Mat::Wood,
        );
        pr(
            p,
            [0.76, y * 0.86, 0.78],
            [0.74, y * 0.4, 1.1],
            0.05,
            0.05,
            WOOD,
            Mat::Wood,
        );
    }
    pr(
        p,
        [0.74, -0.72, 1.2],
        [0.74, 0.72, 1.22],
        0.11,
        0.1,
        WOOD,
        Mat::Wood,
    );
    pr(
        p,
        [0.6, -0.6, 1.36],
        [0.6, 0.6, 1.36],
        0.09,
        0.09,
        WOOD_LT,
        Mat::Wood,
    );
    // a board over it, with a hand painted on
    bx0(b, [0.86, 0.0, 1.42], [0.03, 0.26, 0.13], WOOD_LT, Mat::Wood);
    ball(p, [0.9, 0.0, 1.4], 0.06, 0xb83a28ff, Mat::Matte);
    for k in 0..4 {
        let u = (k as f32 - 1.5) * 0.045;
        pr(
            p,
            [0.9, u, 1.44],
            [0.9, u * 1.3, 1.52],
            0.014,
            0.014,
            0xb83a28ff,
            Mat::Matte,
        );
    }
    // the rails, and a tub of spoil
    for y in [-0.17f32, 0.17] {
        pr(
            p,
            [0.7, y, 0.05],
            [1.62, y, 0.05],
            0.022,
            0.022,
            IRON,
            Mat::Metal,
        );
    }
    for k in 0..5 {
        let x = 0.82 + k as f32 * 0.19;
        pr(
            p,
            [x, -0.25, 0.02],
            [x, 0.25, 0.02],
            0.03,
            0.03,
            WOOD_DK,
            Mat::Wood,
        );
    }
    bx0(b, [1.32, 0.0, 0.3], [0.2, 0.17, 0.14], IRON, Mat::Metal);
    for k in 0..9 {
        let a = k as f32 * 2.4;
        let q = [1.32 + a.cos() * 0.12, a.sin() * 0.1, 0.47];
        ball(p, q, 0.075, EARTH[k % 4], Mat::Matte);
    }
    for (x, y) in [(1.2f32, 0.19f32), (1.44, 0.19), (1.2, -0.19), (1.44, -0.19)] {
        ball(p, [x, y, 0.11], 0.07, DARK, Mat::Metal);
    }
    // the lamps, of glass that leans
    for y in [-0.68f32, 0.68] {
        pr(
            p,
            [0.92, y, 0.0],
            [0.92, y, 0.86],
            0.03,
            0.025,
            WOOD_DK,
            Mat::Wood,
        );
        pr(
            p,
            [0.92, y, 0.88],
            [0.94, y + 0.05, 1.04],
            0.085,
            0.06,
            0x9ce0b8ff,
            Mat::Glow,
        );
        ball(p, [0.95, y + 0.06, 1.1], 0.04, IRON, Mat::Metal);
    }
    barrel(p, 0.85, -1.0);
    // spades, a good many, all worn
    for k in 0..3 {
        let y = 0.92 + k as f32 * 0.1;
        pr(
            p,
            [0.98, y, 0.02],
            [0.7, y + 0.04, 0.72],
            0.02,
            0.02,
            WOOD_LT,
            Mat::Wood,
        );
        ball(p, [0.99, y, 0.06], 0.055, IRON, Mat::Metal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_picture_is_whole_within_its_frame() {
        let a = sheet().whole();
        for k in 0..N_TOWNS {
            // (where `Canvas::sprite` will look for it)
            let c = crate::bake::COLS;
            let (x0, y0) = (k % c * a.fw, k / c * a.fh);
            let full = |x: usize, y: usize| a.rgba[((y0 + y) * a.w + x0 + x) * 4 + 3] == 255;
            let edge = (0..a.fw)
                .filter(|&x| full(x, 0) || full(x, a.fh - 1))
                .count()
                + (0..a.fh)
                    .filter(|&y| full(0, y) || full(a.fw - 1, y))
                    .count();
            assert_eq!(edge, 0, "{} is cut off", TOWN_NAMES[k]);
            let n = (0..a.fw * a.fh)
                .filter(|i| full(i % a.fw, i / a.fw))
                .count();
            assert!(n > 1500, "{}: {n}", TOWN_NAMES[k]);
        }
    }
}

/// Kanakpur's Great Sundial: a stair that goes up to nothing, its edge
/// along the world's own axis, and the two stone wings its shadow walks on.
fn gnomon(p: &mut P, b: &mut B) {
    bx0(b, [0.0, 0.0, 0.04], [1.32, 1.32, 0.04], SAND_DK, Mat::Stone);
    // the stair, going up along y
    let n = 16;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let y = 1.02 - 2.04 * t;
        let h = 0.1 + 1.95 * t;
        let c = if k % 2 == 0 { PINK } else { PINK_LT };
        bx0(
            b,
            [0.0, y, 0.08 + h / 2.0],
            [0.15, 0.066, h / 2.0],
            c,
            Mat::Stone,
        );
        for x in [-0.185f32, 0.185] {
            bx0(
                b,
                [x, y, 0.1 + h / 2.0],
                [0.04, 0.066, h / 2.0 + 0.07],
                PINK_DK,
                Mat::Matte,
            );
        }
    }
    // doors under it, dark
    for (y, z) in [(-0.3f32, 0.42f32), (-0.72, 0.5)] {
        bx0(
            b,
            [0.225, y, 0.08 + z / 2.0],
            [0.012, 0.1, z / 2.0],
            DARK,
            Mat::Matte,
        );
    }
    // the pavilion at the top of it, that the keeper calls the hours from
    for (x, y) in [
        (-0.17f32, -1.1f32),
        (0.17, -1.1),
        (-0.17, -0.8),
        (0.17, -0.8),
    ] {
        pr(
            p,
            [x, y, 2.0],
            [x, y, 2.42],
            0.035,
            0.03,
            SAND_LT,
            Mat::Matte,
        );
    }
    bx0(b, [0.0, -0.95, 2.45], [0.26, 0.24, 0.035], SAND, Mat::Matte);
    dome(
        p,
        [0.0, -0.95, 2.5],
        0.3,
        9,
        |t| 0.2 * (1.0 - t * t).max(0.0).sqrt(),
        [SAND_LT, PINK],
    );
    pr(
        p,
        [0.0, -0.95, 2.78],
        [0.0, -0.95, 2.94],
        0.02,
        0.01,
        GOLD,
        Mat::Metal,
    );
    // the wings: quarter rounds of marble, marked for the hours
    for s in [-1.0f32, 1.0] {
        for r in 0..5 {
            let y = -0.12 + r as f32 * 0.075;
            let v = arc(16, |t| {
                let a = t * PI * 0.47;
                [s * (0.24 + 0.92 * a.sin()), y, 0.2 + 0.92 * (1.0 - a.cos())]
            });
            chain(
                p,
                &v,
                0.05,
                0.05,
                if r == 0 || r == 4 { PINK_DK } else { MARBLE },
                Mat::Matte,
            );
        }
        for k in 1..6 {
            let a = k as f32 / 6.0 * PI * 0.47;
            let (x, z) = (s * (0.24 + 0.92 * a.sin()), 0.25 + 0.92 * (1.0 - a.cos()));
            pr(
                p,
                [x, -0.05, z],
                [x, 0.11, z],
                0.014,
                0.014,
                IRON,
                Mat::Matte,
            );
        }
        // what holds a wing up at its end
        bx0(
            b,
            [s * 1.14, 0.03, 0.5],
            [0.06, 0.2, 0.46],
            PINK,
            Mat::Stone,
        );
    }
    jar(p, 0.75, 1.05, 0.08, 1.0, TILE);
    jar(p, 0.98, 0.95, 0.08, 0.8, TILE_DK);
}

/// A stepwell with no water in it: steps going down on every side to a dark
/// place, and a porch of pillars at the back where people used to sit.
fn stepwell(p: &mut P, b: &mut B) {
    let rings = 6;
    for k in 0..rings {
        let r = 1.25 - k as f32 * 0.19;
        let top = 0.62 - k as f32 * 0.1;
        let c = [SAND_LT, SAND, SAND_DK][k % 3];
        // (each step a square of four walls, lower than the last)
        for s in [-1.0f32, 1.0] {
            bx0(
                b,
                [s * (r - 0.1), 0.0, top / 2.0],
                [0.1, r, top / 2.0],
                c,
                Mat::Stone,
            );
            bx0(
                b,
                [0.0, s * (r - 0.1), top / 2.0],
                [r, 0.1, top / 2.0],
                c,
                Mat::Stone,
            );
        }
    }
    // the little stairs from step to step, by which it is a pattern
    for k in 0..rings - 1 {
        let r = 1.25 - k as f32 * 0.19 - 0.24;
        let z = 0.62 - k as f32 * 0.1 - 0.05;
        for j in -1..=1 {
            let u = j as f32 * (r * 0.62);
            bx0(b, [-r, u, z], [0.06, 0.06, 0.05], PINK_DK, Mat::Matte);
            bx0(b, [u, -r, z], [0.06, 0.06, 0.05], PINK_DK, Mat::Matte);
        }
    }
    bx0(
        b,
        [0.0, 0.0, 0.05],
        [0.14, 0.14, 0.05],
        0x0c0a10ff,
        Mat::Matte,
    );
    // the porch
    for k in 0..4 {
        let y = -0.9 + k as f32 * 0.6;
        pr(
            p,
            [-1.14, y, 0.62],
            [-1.14, y, 1.42],
            0.075,
            0.06,
            PINK,
            Mat::Stone,
        );
        ball(p, [-1.14, y, 1.44], 0.1, PINK_LT, Mat::Matte);
    }
    bx0(
        b,
        [-1.14, 0.0, 1.56],
        [0.2, 1.16, 0.07],
        PINK_DK,
        Mat::Stone,
    );
    bx0(b, [-1.14, 0.0, 1.66], [0.14, 1.04, 0.04], SAND, Mat::Matte);
    for y in [-0.6f32, 0.0, 0.6] {
        let h = if y == 0.0 { 0.34 } else { 0.24 };
        dome(
            p,
            [-1.14, y, 1.7],
            h,
            8,
            |t| 0.17 * (1.0 - t * t).max(0.0).sqrt(),
            [SAND_LT, PINK],
        );
    }
    // weeds in it; somebody's kite, long ago
    for (x, y, z) in [
        (0.9f32, 0.7f32, 0.62f32),
        (0.6, 1.1, 0.62),
        (0.75, -0.5, 0.53),
        (-0.4, 0.93, 0.53),
    ] {
        for k in 0..4 {
            let a = k as f32 * 1.7;
            pr(
                p,
                [x, y, z],
                [x + a.cos() * 0.07, y + a.sin() * 0.07, z + 0.14],
                0.018,
                0.01,
                LEAF,
                Mat::Matte,
            );
        }
    }
    jar(p, 1.12, -0.9, 0.62, 0.8, TILE);
}

/// Starfall Vale's great chessboard: pale stone and green, on a round step,
/// an arch of white boughs over it, lamps in the boughs, and a game standing.
fn chessboard(p: &mut P, b: &mut B) {
    const PALE: u32 = 0xe4e6dcff;
    const GREEN: u32 = 0x5a8a78ff;
    const BOUGH: u32 = 0xd8d4c8ff;
    const JADE_MEN: u32 = 0x2e6a58ff;
    bx0(b, [0.0, 0.0, 0.05], [1.3, 1.3, 0.05], STONE_LT, Mat::Stone);
    bx0(
        b,
        [0.0, 0.0, 0.13],
        [1.12, 1.12, 0.05],
        0xb8bcb0ff,
        Mat::Matte,
    );
    let at = |k: i32| (k as f32 - 3.5) * 0.262;
    for x in 0..8 {
        for y in 0..8 {
            let c = if (x + y) % 2 == 0 { PALE } else { GREEN };
            bx0(b, [at(x), at(y), 0.2], [0.127, 0.127, 0.025], c, Mat::Matte);
        }
    }
    // the men: how it has stood these three hundred years
    let mut man = |x: i32, y: i32, h: f32, color: u32, top: u8| {
        let (x, y) = (at(x), at(y));
        for k in 0..=5 {
            let t = k as f32 / 5.0;
            let r = 0.1 - 0.055 * (t * PI * 0.9).sin();
            ring(p, [x, y, 0.24 + h * t], r * 0.6, 0.045, color, Mat::Matte);
        }
        let z = 0.24 + h;
        ball(p, [x, y, z + 0.05], 0.07, color, Mat::Matte);
        match top {
            1 => {
                // a crown
                for k in 0..5 {
                    let a = k as f32 / 5.0 * TAU;
                    ball(
                        p,
                        [x + a.cos() * 0.07, y + a.sin() * 0.07, z + 0.12],
                        0.028,
                        GOLD,
                        Mat::Metal,
                    );
                }
            }
            2 => {
                pr(
                    p,
                    [x, y, z + 0.1],
                    [x, y, z + 0.24],
                    0.018,
                    0.018,
                    GOLD,
                    Mat::Metal,
                );
                pr(
                    p,
                    [x, y - 0.05, z + 0.19],
                    [x, y + 0.05, z + 0.19],
                    0.018,
                    0.018,
                    GOLD,
                    Mat::Metal,
                );
            }
            3 => {
                for k in 0..4 {
                    let a = k as f32 / 4.0 * TAU + 0.4;
                    ball(
                        p,
                        [x + a.cos() * 0.065, y + a.sin() * 0.065, z + 0.08],
                        0.036,
                        color,
                        Mat::Matte,
                    );
                }
            }
            _ => {}
        }
    };
    man(7, 6, 0.4, PALE, 2);
    for (x, y) in [(6, 5), (6, 6), (6, 7), (2, 7)] {
        man(x, y, 0.2, PALE, 0);
    }
    man(0, 7, 0.4, JADE_MEN, 2);
    man(1, 7, 0.2, JADE_MEN, 0);
    man(3, 1, 0.3, JADE_MEN, 3);
    // the boughs, from the two back corners, meeting
    for s in [0usize, 1] {
        let v = arc(22, |t| {
            let a = t * PI * 0.5;
            let along = 1.18 - 1.18 * (1.0 - a.cos());
            let q = [
                -1.18,
                1.18 - (1.18 - along) - 1.18 + 1.18,
                0.1 + 2.3 * a.sin(),
            ];
            if s == 0 {
                [q[0], q[1], q[2]]
            } else {
                [q[0], -q[1], q[2]]
            }
        });
        chain(p, &v, 0.085, 0.04, BOUGH, Mat::Wood);
        for (k, q) in v.iter().enumerate().skip(6).step_by(3) {
            for j in 0..5 {
                let a = j as f32 * 1.3 + k as f32;
                let c = [
                    q[0] + a.cos() * 0.16,
                    q[1] + a.sin() * 0.18,
                    q[2] + 0.06 + 0.1 * (a * 2.0).sin(),
                ];
                ball(
                    p,
                    c,
                    0.075,
                    [0xe8c860ff, 0xf4e098ff, 0xc8a848ff][j % 3],
                    Mat::Matte,
                );
            }
        }
    }
    for (y, z) in [(-0.62f32, 1.72f32), (0.0, 2.12), (0.62, 1.72)] {
        lantern(p, [-1.1, y, z], 0xc8e8ffff);
    }
    // the two chairs: one of them has a cushion
    for (x, y, c) in [(1.2f32, 0.0f32, 0xa84c50ff), (-0.0, -1.22, 0u32)] {
        bx0(b, [x, y, 0.24], [0.09, 0.09, 0.02], WOOD_LT, Mat::Wood);
        for (dx, dy) in [
            (-0.07f32, -0.07f32),
            (0.07, -0.07),
            (-0.07, 0.07),
            (0.07, 0.07),
        ] {
            pr(
                p,
                [x + dx, y + dy, 0.1],
                [x + dx, y + dy, 0.24],
                0.015,
                0.015,
                WOOD,
                Mat::Wood,
            );
        }
        if c != 0 {
            ball(p, [x, y, 0.28], 0.075, c, Mat::Cloth);
        }
    }
}

/// The Golden Rider of Maidenburg's old market: an emperor on his horse, all
/// gilt, on a tall foot between two maids with a shield and a banner, under
/// a stone canopy.
fn rider(p: &mut P, b: &mut B) {
    bx0(
        b,
        [0.0, 0.0, 0.06],
        [0.86, 0.86, 0.06],
        STONE_DK,
        Mat::Stone,
    );
    bx0(b, [0.0, 0.0, 0.17], [0.7, 0.7, 0.05], STONE, Mat::Stone);
    bx0(
        b,
        [0.0, 0.0, 0.55],
        [0.46, 0.24, 0.36],
        STONE_LT,
        Mat::Stone,
    );
    bx0(b, [0.0, 0.0, 0.93], [0.52, 0.3, 0.035], STONE, Mat::Matte);
    // the horse, walking
    let z = 0.97;
    let g = GOLD;
    pr(
        p,
        [-0.26, 0.0, z + 0.42],
        [0.22, 0.0, z + 0.44],
        0.13,
        0.125,
        g,
        Mat::Metal,
    );
    for (x, y, dx) in [
        (-0.3f32, 0.07f32, -0.06f32),
        (-0.24, -0.07, 0.06),
        (0.22, 0.07, 0.12),
        (0.2, -0.07, -0.02),
    ] {
        pr(
            p,
            [x, y, z + 0.36],
            [x + dx, y, z + 0.18],
            0.055,
            0.04,
            g,
            Mat::Metal,
        );
        let lift = if dx > 0.1 { 0.1 } else { 0.0 };
        pr(
            p,
            [x + dx, y, z + 0.18],
            [x + dx * 0.6, y, z + 0.02 + lift],
            0.036,
            0.034,
            g,
            Mat::Metal,
        );
    }
    pr(
        p,
        [0.24, 0.0, z + 0.48],
        [0.4, 0.0, z + 0.74],
        0.1,
        0.07,
        g,
        Mat::Metal,
    );
    pr(
        p,
        [0.4, 0.0, z + 0.76],
        [0.55, 0.0, z + 0.62],
        0.065,
        0.045,
        g,
        Mat::Metal,
    );
    for y in [-0.035f32, 0.035] {
        pr(
            p,
            [0.39, y, z + 0.8],
            [0.38, y, z + 0.87],
            0.02,
            0.01,
            g,
            Mat::Metal,
        );
    }
    chain(
        p,
        &[
            [-0.38, 0.0, z + 0.46],
            [-0.48, 0.0, z + 0.36],
            [-0.5, 0.0, z + 0.16],
        ],
        0.04,
        0.03,
        BRONZE,
        Mat::Metal,
    );
    // the emperor: cloak, crown, a hand held out
    pr(
        p,
        [-0.04, 0.0, z + 0.52],
        [-0.02, 0.0, z + 0.84],
        0.11,
        0.09,
        g,
        Mat::Metal,
    );
    pr(
        p,
        [-0.1, 0.0, z + 0.82],
        [-0.24, 0.0, z + 0.44],
        0.09,
        0.13,
        0xa83428ff,
        Mat::Cloth,
    );
    for y in [-0.14f32, 0.14] {
        pr(
            p,
            [-0.02, y * 0.6, z + 0.54],
            [0.08, y, z + 0.3],
            0.05,
            0.04,
            g,
            Mat::Metal,
        );
        pr(
            p,
            [0.08, y, z + 0.3],
            [0.05, y, z + 0.14],
            0.04,
            0.035,
            g,
            Mat::Metal,
        );
    }
    pr(
        p,
        [0.0, 0.1, z + 0.78],
        [0.2, 0.16, z + 0.72],
        0.038,
        0.03,
        g,
        Mat::Metal,
    );
    pr(
        p,
        [0.0, -0.1, z + 0.78],
        [0.16, -0.08, z + 0.6],
        0.038,
        0.03,
        g,
        Mat::Metal,
    );
    ball(p, [0.0, 0.0, z + 0.97], 0.07, 0xe8c078ff, Mat::Metal);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        pr(
            p,
            [a.cos() * 0.065, a.sin() * 0.065, z + 1.0],
            [a.cos() * 0.075, a.sin() * 0.075, z + 1.08],
            0.014,
            0.01,
            0xf8d860ff,
            Mat::Metal,
        );
    }
    // the maids at the sides of the foot
    for (y, c) in [(-0.44f32, 0x5a8a68ff), (0.44, 0xa84c40ff)] {
        pr(p, [0.1, y, 0.24], [0.1, y, 0.62], 0.11, 0.06, c, Mat::Cloth);
        ball(p, [0.1, y, 0.74], 0.055, 0xe0b890ff, Mat::Matte);
        ball(p, [0.09, y, 0.765], 0.055, 0xc89040ff, Mat::Matte);
    }
    pr(
        p,
        [0.22, 0.44, 0.24],
        [0.22, 0.44, 1.1],
        0.015,
        0.015,
        WOOD,
        Mat::Wood,
    );
    for k in 0..4 {
        pr(
            p,
            [0.22, 0.44, 1.05 - k as f32 * 0.05],
            [0.22, 0.68, 1.02 - k as f32 * 0.05],
            0.028,
            0.022,
            0x2f7a44ff,
            Mat::Cloth,
        );
    }
    disc(p, [0.24, -0.42, 0.44], 0.1, 0xd8d0c0ff, Mat::Matte);
    // the canopy on its pillars, a steep cap, pinnacles
    for (x, y) in [(0.6f32, 0.6f32), (0.6, -0.6), (-0.6, 0.6), (-0.6, -0.6)] {
        pr(
            p,
            [x, y, 0.2],
            [x, y, 2.18],
            0.055,
            0.045,
            STONE_LT,
            Mat::Matte,
        );
        ring(p, [x, y, 0.28], 0.05, 0.03, STONE, Mat::Matte);
        ring(p, [x, y, 2.12], 0.05, 0.035, STONE, Mat::Matte);
    }
    for f in 0..4 {
        let v = arc(12, |t| {
            let u = t * 1.2 - 0.6;
            let z = 2.14 + 0.16 * (1.0 - (u.abs() / 0.6)).powf(0.6);
            match f {
                0 => [0.6, u, z],
                1 => [u, 0.6, z],
                2 => [-0.6, u, z],
                _ => [u, -0.6, z],
            }
        });
        chain(p, &v, 0.035, 0.035, STONE_LT, Mat::Matte);
    }
    bx0(b, [0.0, 0.0, 2.38], [0.7, 0.7, 0.05], STONE, Mat::Matte);
    roof(p, 2.42, 0.7, 0.05, 0.62, 0.0, 0x4c5a6cff, 0x3a4656ff);
    for (x, y) in [
        (0.66f32, 0.66f32),
        (0.66, -0.66),
        (-0.66, 0.66),
        (-0.66, -0.66),
    ] {
        pr(
            p,
            [x, y, 2.42],
            [x, y, 2.72],
            0.05,
            0.012,
            STONE_LT,
            Mat::Matte,
        );
    }
    pr(
        p,
        [0.0, 0.0, 3.02],
        [0.0, 0.0, 3.24],
        0.022,
        0.012,
        GOLD,
        Mat::Metal,
    );
    ball(p, [0.0, 0.0, 3.1], 0.05, GOLD, Mat::Metal);
}

/// Two copper bowls shut mouth to mouth on a trestle, their rings and
/// chains, and beside them the pump that was a fire-engine.
fn bowls(p: &mut P, b: &mut B) {
    const COPPER: u32 = 0xc87840ff;
    const COPPER_LT: u32 = 0xe89a5cff;
    const COPPER_DK: u32 = 0x94502cff;
    for s in [-1.0f32, 1.0] {
        for y in [-0.24f32, 0.24] {
            pr(
                p,
                [s * 0.34, y, 0.02],
                [s * 0.2, y * 0.7, 0.42],
                0.035,
                0.03,
                WOOD_DK,
                Mat::Wood,
            );
        }
        bx0(
            b,
            [s * 0.2, 0.0, 0.42],
            [0.035, 0.24, 0.03],
            WOOD,
            Mat::Wood,
        );
    }
    pr(
        p,
        [-0.3, 0.0, 0.16],
        [0.3, 0.0, 0.16],
        0.025,
        0.025,
        WOOD,
        Mat::Wood,
    );
    // the bowls: rings of copper either side of the join, across x
    let c = [0.0f32, 0.0, 0.76];
    ball(p, c, 0.42, COPPER, Mat::Metal);
    for (x, r, col) in [
        (0.14f32, 0.402f32, COPPER_LT),
        (-0.14, 0.402, COPPER_DK),
        (0.3, 0.3, COPPER_LT),
    ] {
        ring(p, [c[0] + x, 0.0, c[2]], 0.0, 0.01, col, Mat::Metal);
        for j in 0..40 {
            let a = j as f32 / 40.0 * TAU;
            ball(
                p,
                [x, a.cos() * r, c[2] + a.sin() * r],
                0.012,
                col,
                Mat::Metal,
            );
        }
    }
    for j in 0..44 {
        let a = j as f32 / 44.0 * TAU;
        ball(
            p,
            [0.0, a.cos() * 0.43, c[2] + a.sin() * 0.43],
            0.04,
            BRONZE,
            Mat::Metal,
        );
    }
    // the rings to pull by, and the chains, let down
    for s in [-1.0f32, 1.0] {
        for j in 0..12 {
            let a = j as f32 / 12.0 * TAU;
            ball(
                p,
                [s * 0.5, a.cos() * 0.09, c[2] + a.sin() * 0.09],
                0.022,
                IRON,
                Mat::Metal,
            );
        }
        for j in 0..7 {
            let t = j as f32 / 6.0;
            ball(
                p,
                [s * (0.48 + 0.34 * t), 0.05, 0.66 - 0.63 * t.powf(0.6)],
                0.026,
                IRON,
                Mat::Metal,
            );
        }
    }
    // the tap, the pipe, and the pump
    pr(
        p,
        [0.0, 0.34, 0.92],
        [0.0, 0.52, 1.0],
        0.028,
        0.024,
        GOLD,
        Mat::Metal,
    );
    pr(
        p,
        [-0.06, 0.45, 1.02],
        [0.06, 0.45, 1.02],
        0.018,
        0.018,
        GOLD,
        Mat::Metal,
    );
    chain(
        p,
        &[
            [0.0, 0.52, 1.0],
            [-0.02, 0.72, 0.92],
            [-0.05, 0.82, 0.6],
            [-0.05, 0.84, 0.42],
        ],
        0.03,
        0.03,
        0x6a4a34ff,
        Mat::Cloth,
    );
    pr(
        p,
        [-0.05, 0.86, 0.08],
        [-0.05, 0.86, 0.5],
        0.12,
        0.12,
        BRONZE,
        Mat::Metal,
    );
    ring(p, [-0.05, 0.86, 0.48], 0.12, 0.025, GOLD, Mat::Metal);
    pr(
        p,
        [-0.05, 0.86, 0.5],
        [-0.05, 0.86, 0.78],
        0.022,
        0.022,
        IRON,
        Mat::Metal,
    );
    pr(
        p,
        [-0.34, 0.86, 0.72],
        [0.26, 0.86, 0.86],
        0.028,
        0.028,
        WOOD_LT,
        Mat::Wood,
    );
    bx0(
        b,
        [-0.05, 0.86, 0.04],
        [0.24, 0.18, 0.04],
        WOOD_DK,
        Mat::Wood,
    );
    // a candle on a box, a rag
    bx0(b, [0.42, 0.72, 0.13], [0.13, 0.11, 0.13], WOOD, Mat::Wood);
    pr(
        p,
        [0.42, 0.72, 0.26],
        [0.42, 0.72, 0.36],
        0.022,
        0.022,
        0xf0e8d0ff,
        Mat::Matte,
    );
    ball(p, [0.42, 0.72, 0.4], 0.02, 0xffd070ff, Mat::Glow);
}

/// The hour-seller's cart: clocks of every size under a striped awning, none
/// of them telling the same time, and shelves of corked bottles alight.
fn hour_cart(p: &mut P, b: &mut B) {
    const PLUM: u32 = 0x5a3a6cff;
    const CREAM: u32 = 0xe8dcc0ff;
    bx0(b, [0.0, 0.0, 0.5], [0.34, 0.72, 0.05], WOOD_LT, Mat::Wood);
    bx0(b, [-0.04, 0.0, 0.34], [0.26, 0.66, 0.12], PLUM, Mat::Wood);
    for y in [-0.5f32, 0.5] {
        for x in [-0.3f32, 0.36] {
            ring_up(p, [x, y, 0.24], 0.22, WOOD_DK);
        }
    }
    for y in [-0.13f32, 0.13] {
        pr(
            p,
            [0.3, y - 0.45, 0.44],
            [0.86, y - 0.5, 0.16],
            0.025,
            0.02,
            WOOD,
            Mat::Wood,
        );
    }
    // shelves at the back, bottles on them, each some time of the day
    let day = [
        0xffd870ff, 0xf09a50ff, 0x8ab8f0ff, 0xb890e0ff, 0xf0b0a0ff, 0x90e0c0ff,
    ];
    for (k, z) in [0.56f32, 0.86, 1.14].into_iter().enumerate() {
        bx0(b, [-0.22, 0.0, z], [0.1, 0.66, 0.015], WOOD, Mat::Wood);
        for j in 0..8 {
            let y = -0.56 + j as f32 * 0.16;
            let c = day[(j * 5 + k * 2) % 6];
            pr(
                p,
                [-0.2, y, z + 0.05],
                [-0.2, y, z + 0.13],
                0.045,
                0.045,
                c,
                Mat::Glow,
            );
            pr(
                p,
                [-0.2, y, z + 0.16],
                [-0.2, y, z + 0.22],
                0.016,
                0.016,
                WOOD_LT,
                Mat::Matte,
            );
        }
    }
    // clocks on the counter and hung from the rail
    let mut clock = |x: f32, y: f32, z: f32, r: f32, hand: f32, rim: u32| {
        pr(p, [x, y, z], [x + 0.03, y, z], r, r, rim, Mat::Metal);
        pr(
            p,
            [x + 0.05, y, z],
            [x + 0.055 + r * 0.2, y, z],
            r * 0.8,
            r * 0.78,
            CREAM,
            Mat::Matte,
        );
        let f = x + 0.06 + r;
        pr(
            p,
            [f, y, z],
            [f, y + hand.cos() * r * 0.6, z + hand.sin() * r * 0.6],
            0.012,
            0.012,
            DARK,
            Mat::Detail,
        );
        pr(
            p,
            [f, y, z],
            [
                f,
                y + (hand * 2.3).cos() * r * 0.4,
                z + (hand * 2.3).sin() * r * 0.4,
            ],
            0.014,
            0.014,
            DARK,
            Mat::Detail,
        );
    };
    clock(0.12, -0.44, 0.74, 0.16, 0.6, GOLD);
    clock(0.14, -0.05, 0.69, 0.12, 2.1, BRONZE);
    clock(0.12, 0.38, 0.78, 0.2, 3.9, IRON);
    clock(0.3, -0.6, 1.3, 0.1, 1.2, GOLD);
    clock(0.3, 0.1, 1.28, 0.11, 5.1, BRONZE);
    clock(0.3, 0.62, 1.3, 0.09, 2.8, GOLD);
    for (x, y) in [
        (0.32f32, 0.72f32),
        (0.32, -0.72),
        (-0.32, 0.72),
        (-0.32, -0.72),
    ] {
        pr(
            p,
            [x, y, 0.5],
            [x, y, 1.56],
            0.024,
            0.022,
            WOOD_DK,
            Mat::Wood,
        );
    }
    // the awning
    for k in 0..19 {
        let y = -0.81 + k as f32 * 0.09;
        let c = if k % 4 < 2 { PLUM } else { CREAM };
        let v = arc(9, |t| {
            [-0.44 + t * 0.98, y, 1.62 + 0.24 * (t * PI).sin() - 0.12 * t]
        });
        chain(p, &v, 0.05, 0.05, c, Mat::Cloth);
        ball(p, [0.55, y, 1.46], 0.045, c, Mat::Cloth);
    }
    // one hour-glass, on the top of it
    pr(
        p,
        [0.05, 0.0, 1.86],
        [0.05, 0.0, 1.96],
        0.09,
        0.02,
        0xc8e8f0ff,
        Mat::Matte,
    );
    pr(
        p,
        [0.05, 0.0, 1.98],
        [0.05, 0.0, 2.08],
        0.02,
        0.09,
        0xf0d080ff,
        Mat::Glow,
    );
    ring(p, [0.05, 0.0, 1.85], 0.09, 0.022, GOLD, Mat::Metal);
    ring(p, [0.05, 0.0, 2.11], 0.09, 0.022, GOLD, Mat::Metal);
}
/// A shadow-player's booth: a lit cloth in a red lacquer frame under a small
/// tiled roof, a lady and a gate upon it, and two paper lanterns.
fn shadows(p: &mut P, b: &mut B) {
    const LIT: u32 = 0xffdc90ff;
    bx0(
        b,
        [-0.05, 0.0, 0.05],
        [0.36, 0.86, 0.05],
        MARBLE_DK,
        Mat::Stone,
    );
    bx0(b, [0.0, 0.0, 0.36], [0.24, 0.76, 0.26], LACQUER, Mat::Wood);
    for y in [-0.5f32, 0.0, 0.5] {
        bx0(
            b,
            [0.245, y, 0.36],
            [0.012, 0.2, 0.17],
            0x2c5a50ff,
            Mat::Wood,
        );
        ring(p, [0.27, y, 0.36], 0.07, 0.02, GOLD, Mat::Metal);
    }
    // the cloth, and the lamp behind it
    bx0(b, [0.1, 0.0, 1.06], [0.02, 0.66, 0.4], LIT, Mat::Glow);
    for (y, z, h, w) in [
        (-0.72f32, 1.06f32, 0.46f32, 0.05f32),
        (0.72, 1.06, 0.46, 0.05),
    ] {
        bx0(b, [0.12, y, z], [0.07, w, h], LACQUER, Mat::Wood);
    }
    bx0(b, [0.12, 0.0, 1.5], [0.07, 0.77, 0.05], LACQUER, Mat::Wood);
    bx0(b, [0.14, 0.0, 0.65], [0.09, 0.77, 0.03], GOLD, Mat::Metal);
    // upon it: a gate, a step, a lady sitting
    let mut bar = |a: (f32, f32), c: (f32, f32), r: f32, s: f32| {
        pr(
            p,
            [0.15, a.0, a.1],
            [0.15, c.0, c.1],
            r,
            s,
            DARK,
            Mat::Matte,
        );
    };
    bar((0.52, 0.72), (0.52, 1.24), 0.03, 0.03);
    bar((0.16, 0.72), (0.16, 1.24), 0.03, 0.03);
    bar((0.62, 1.26), (0.06, 1.26), 0.035, 0.035);
    bar((0.56, 1.35), (0.12, 1.35), 0.03, 0.03);
    bar((0.1, 0.74), (-0.5, 0.74), 0.035, 0.035);
    bar((-0.14, 0.84), (-0.12, 1.1), 0.1, 0.05);
    bar((-0.14, 0.84), (-0.36, 0.86), 0.07, 0.05);
    bar((-0.36, 0.86), (-0.38, 0.74), 0.05, 0.05);
    bar((-0.12, 1.2), (-0.12, 1.21), 0.07, 0.07);
    bar((-0.06, 1.2), (-0.03, 0.96), 0.045, 0.03);
    bar((-0.14, 1.04), (-0.34, 0.98), 0.025, 0.02);
    // the roof, its eaves turned up
    for k in 0..23 {
        let y = -0.88 + k as f32 * 0.08;
        let up = (y.abs() / 0.88).powi(4) * 0.14;
        let v = arc(9, |t| {
            let x = -0.42 + t * 0.94;
            let e = (t * 2.0 - 1.0).abs();
            [x, y, 1.94 + up - 0.36 * e.powf(0.8) + 0.08 * e.powi(6)]
        });
        let c = if k % 2 == 0 { 0x3c5a58ff } else { 0x2c4644ff };
        chain(p, &v, 0.042, 0.042, c, Mat::Matte);
    }
    pr(
        p,
        [0.05, -0.86, 1.98],
        [0.05, 0.86, 1.98],
        0.045,
        0.045,
        0x24383aff,
        Mat::Matte,
    );
    for s in [-1.0f32, 1.0] {
        ball(p, [0.05, s * 0.9, 2.1], 0.06, GOLD, Mat::Metal);
        pr(
            p,
            [0.46, s * 0.78, 1.62],
            [0.46, s * 0.78, 1.44],
            0.01,
            0.01,
            DARK,
            Mat::Matte,
        );
        ball(p, [0.46, s * 0.78, 1.32], 0.11, 0xe84830ff, Mat::Glow);
        pr(
            p,
            [0.46, s * 0.78, 1.2],
            [0.46, s * 0.78, 1.08],
            0.02,
            0.03,
            GOLD,
            Mat::Cloth,
        );
    }
}
/// A wheel standing up, across y.
fn ring_up(p: &mut P, c: V3, r: f32, color: u32) {
    for k in 0..22 {
        let a = k as f32 / 22.0 * TAU;
        ball(
            p,
            [c[0] + a.cos() * r, c[1], c[2] + a.sin() * r],
            0.032,
            color,
            Mat::Wood,
        );
    }
    for k in 0..4 {
        let a = k as f32 / 4.0 * PI;
        let (u, v) = (a.cos() * r, a.sin() * r);
        pr(
            p,
            [c[0] - u, c[1], c[2] - v],
            [c[0] + u, c[1], c[2] + v],
            0.016,
            0.016,
            color,
            Mat::Wood,
        );
    }
}
