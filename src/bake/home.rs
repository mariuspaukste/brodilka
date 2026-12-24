//! The comforts of the player's own house (`world/house.rs`): modelled in
//! local metres facing +x (their back to -x) like every prop, baked to
//! pixel art with the rest.
//!
//! - on the floor: a bear-skin rug, head and claws and all, and a grey
//!   wolf's pelt;
//! - on the walls: four paintings in their frames (a ship in a gale, the
//!   mountains at dusk, a stern ancestor, a still life), each a little
//!   picture of its own set down cell by cell, and two trophies: a
//!   tiger's head snarling from its oak shield, and a stag's;
//! - the fireside: a great stone fireplace with a fire burning, its mantel
//!   set with candlesticks and pewter, and a deep wing chair;
//! - the kitchen: an iron range on a brick hearth with a pot on the boil,
//!   a dresser of plates and jugs, a scrubbed worktable;
//! - the bedroom: a curtained four-poster under a fur, a washstand;
//! - the garden: roses, cabbages, pumpkins, a straw beehive, a bench and a
//!   woodpile.

use super::*;
use std::f32::consts::{PI, TAU};

/// where a thing hung on a wall has its back: the inner face of the thin
/// wall at the tile's back edge
const WALL: f32 = -0.47;

const OAK: u32 = 0x6a4628ff;
const OAK_DK: u32 = 0x3e2816ff;
const OAK_LT: u32 = 0x8a6440ff;
const GILT: u32 = 0xb89040ff;
const GILT_DK: u32 = 0x7a5a24ff;
const IRON: u32 = 0x2e3034ff;
const PEWTER: u32 = 0x8a8e94ff;
const BRASS: u32 = 0xc89a48ff;
const COPPER: u32 = 0xb06a3aff;
const LINEN: u32 = 0xd8d0b8ff;
const IVORY: u32 = 0xe8e0c8ff;
const SOOT: u32 = 0x0e0a08ff;
const FLAME: [u32; 3] = [0xff8a20ff, 0xffd050ff, 0xff6010ff];

fn bx(b: &mut Vec<BoxP>, c: V3, h: V3, color: u32, mat: Mat) {
    b.push(BoxP {
        c,
        h,
        yaw: 0.0,
        color,
        mat,
    });
}
fn byaw(b: &mut Vec<BoxP>, c: V3, h: V3, yaw: f32, color: u32, mat: Mat) {
    b.push(BoxP {
        c,
        h,
        yaw,
        color,
        mat,
    });
}
fn pr(p: &mut Vec<Prim>, a: V3, b: V3, ra: f32, rb: f32, color: u32, mat: Mat) {
    p.push(Prim {
        a,
        b,
        ra,
        rb,
        color,
        mat,
        vol: None,
    });
}
/// a ball
fn ball(p: &mut Vec<Prim>, c: V3, r: f32, color: u32, mat: Mat) {
    pr(p, c, c, r, r, color, mat);
}
/// a disc standing up, facing +x (a plate on its edge)
fn plate(p: &mut Vec<Prim>, c: V3, r: f32, color: u32, mat: Mat) {
    pr(p, c, [c[0] + 0.012, c[1], c[2]], r, r, color, mat);
}
/// a flat eight-sided disc lying down
fn disc(b: &mut Vec<BoxP>, c: V3, r: f32, thick: f32, color: u32, mat: Mat) {
    for k in 0..4 {
        byaw(
            b,
            c,
            [r, r * 0.4142, thick],
            k as f32 * PI / 4.0,
            color,
            mat,
        );
    }
}
/// a turned vessel: (height, radius) up its profile
fn vessel(p: &mut Vec<Prim>, at: V3, profile: &[(f32, f32)], color: u32, mat: Mat) {
    for w in profile.windows(2) {
        pr(
            p,
            [at[0], at[1], at[2] + w[0].0],
            [at[0], at[1], at[2] + w[1].0],
            w[0].1,
            w[1].1,
            color,
            mat,
        );
    }
}
/// a candle in its stick, lit
fn candle(p: &mut Vec<Prim>, base: V3, tall: f32) {
    pr(
        p,
        base,
        [base[0], base[1], base[2] + 0.03],
        0.04,
        0.02,
        BRASS,
        Mat::Metal,
    );
    let top = [base[0], base[1], base[2] + 0.03 + tall];
    pr(
        p,
        [base[0], base[1], base[2] + 0.03],
        top,
        0.018,
        0.018,
        IVORY,
        Mat::Matte,
    );
    pr(
        p,
        [top[0], top[1], top[2] + 0.02],
        [top[0], top[1], top[2] + 0.055],
        0.014,
        0.004,
        0xffd060ff,
        Mat::Glow,
    );
}
/// flames from `base`, about `size` across
fn fire(p: &mut Vec<Prim>, base: V3, size: f32, seed: usize) {
    for i in 0..8 {
        let a = i as f32 * 2.4;
        let r = size * (0.15 + hsh(i + seed, 70) * 0.3);
        let h = size * (0.6 + hsh(i + seed, 71) * 0.9);
        let b = [base[0] + a.cos() * r * 0.4, base[1] + a.sin() * r, base[2]];
        pr(
            p,
            b,
            [
                b[0] + (hsh(i + seed, 72) - 0.5) * size * 0.2,
                b[1] + (hsh(i + seed, 73) - 0.5) * size * 0.3,
                b[2] + h,
            ],
            size * 0.18,
            size * 0.02,
            FLAME[i % 3],
            Mat::Glow,
        );
    }
}
/// a split log lying along `a`..`b`
fn log(p: &mut Vec<Prim>, a: V3, b: V3, r: f32, k: usize) {
    let bark = [0x4a3420ff, 0x3e2c1cff, 0x56402aff][k % 3];
    pr(p, a, b, r, r, bark, Mat::Wood);
    // the sawn end, pale, toward +x/+y
    let end = if a[0] + a[1] > b[0] + b[1] { a } else { b };
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-3);
    let s = if end == a { -1.0 } else { 1.0 };
    let o = [
        end[0] + d[0] / l * r * 0.2 * s,
        end[1] + d[1] / l * r * 0.2 * s,
        end[2] + d[2] / l * r * 0.2 * s,
    ];
    pr(p, end, o, r * 0.92, r * 0.92, 0xb89464ff, Mat::Matte);
}

/// A picture in its frame, hung on the wall behind: `paint(u, v)` gives the
/// colour at (u across from left to right, v up from the bottom), each in
/// 0..1, set down in `cols`×`rows` cells. `w`×`h` the canvas in metres,
/// its middle `zc` above the floor.
#[allow(clippy::too_many_arguments)]
pub(super) fn picture(
    p: &mut Vec<Prim>,
    b: &mut Vec<BoxP>,
    w: f32,
    h: f32,
    zc: f32,
    cols: usize,
    rows: usize,
    frame: (u32, u32),
    paint: &dyn Fn(f32, f32) -> u32,
) {
    let x = WALL + 0.035;
    // the cord to its nail
    pr(
        p,
        [WALL + 0.01, -w * 0.3, zc + h * 0.5 + 0.03],
        [WALL + 0.005, 0.0, zc + h * 0.5 + 0.16],
        0.006,
        0.006,
        0x2a2018ff,
        Mat::Matte,
    );
    pr(
        p,
        [WALL + 0.01, w * 0.3, zc + h * 0.5 + 0.03],
        [WALL + 0.005, 0.0, zc + h * 0.5 + 0.16],
        0.006,
        0.006,
        0x2a2018ff,
        Mat::Matte,
    );
    ball(
        p,
        [WALL + 0.01, 0.0, zc + h * 0.5 + 0.17],
        0.012,
        IRON,
        Mat::Metal,
    );
    // the frame: a moulding round, its inner lip darker
    let fw = 0.06;
    let (fc, fd) = frame;
    for s in [-1.0f32, 1.0] {
        bx(
            b,
            [x, s * (w * 0.5 + fw * 0.5), zc],
            [0.03, fw * 0.5, h * 0.5 + fw],
            fc,
            Mat::Metal,
        );
        bx(
            b,
            [x, 0.0, zc + s * (h * 0.5 + fw * 0.5)],
            [0.03, w * 0.5 + fw, fw * 0.5],
            fc,
            Mat::Metal,
        );
        bx(
            b,
            [x + 0.015, s * (w * 0.5 + 0.01), zc],
            [0.02, 0.012, h * 0.5 + 0.01],
            fd,
            Mat::Metal,
        );
        bx(
            b,
            [x + 0.015, 0.0, zc + s * (h * 0.5 + 0.01)],
            [0.02, w * 0.5 + 0.01, 0.012],
            fd,
            Mat::Metal,
        );
    }
    // the picture, cell by cell
    let (cw, ch) = (w / cols as f32, h / rows as f32);
    for j in 0..rows {
        for i in 0..cols {
            let u = (i as f32 + 0.5) / cols as f32;
            let v = (j as f32 + 0.5) / rows as f32;
            bx(
                b,
                [
                    x + 0.005,
                    -w * 0.5 + cw * (i as f32 + 0.5),
                    zc - h * 0.5 + ch * (j as f32 + 0.5),
                ],
                [0.012, cw * 0.5, ch * 0.5],
                varnish(paint(u, v)),
                Mat::Matte,
            );
        }
    }
}

/// A picture's colours lifted, so it reads on a wall facing away from the
/// light.
fn varnish(c: u32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 0xff) as f32 * 1.45 + 14.0).min(255.0) as u32) << s;
    ch(24) | ch(16) | ch(8) | 0xff
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |s: u32| {
        let x = ((a >> s) & 0xff) as f32;
        let y = ((b >> s) & 0xff) as f32;
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(24) | ch(16) | ch(8) | 0xff
}

/// A head mounted on an oak shield, looking out from the wall.
fn shield(b: &mut Vec<BoxP>, zc: f32) {
    // an oval of oak: stacked boxes narrowing to the top and bottom
    for k in 0..7 {
        let f = (k as f32 - 3.0) / 3.5;
        let half = 0.2 * (1.0 - f * f).sqrt();
        bx(
            b,
            [WALL + 0.02, 0.0, zc + f * 0.26],
            [0.02, half.max(0.05), 0.045],
            if k % 2 == 0 { OAK } else { OAK_DK },
            Mat::Wood,
        );
    }
    bx(
        b,
        [WALL + 0.045, 0.0, zc],
        [0.01, 0.12, 0.17],
        OAK_LT,
        Mat::Wood,
    );
}

/// Scale what was added since (`p0`, `b0`) by `k` about `pivot`.
fn grow(p: &mut [Prim], b: &mut [BoxP], (p0, b0): (usize, usize), pivot: V3, k: f32) {
    let at = |v: V3| {
        [
            pivot[0] + (v[0] - pivot[0]) * k,
            pivot[1] + (v[1] - pivot[1]) * k,
            pivot[2] + (v[2] - pivot[2]) * k,
        ]
    };
    for q in p[p0..].iter_mut() {
        q.a = at(q.a);
        q.b = at(q.b);
        q.ra *= k;
        q.rb *= k;
        if let Some((c, r)) = q.vol {
            q.vol = Some((at(c), r * k));
        }
    }
    for q in b[b0..].iter_mut() {
        q.c = at(q.c);
        q.h = [q.h[0] * k, q.h[1] * k, q.h[2] * k];
    }
}

/// Builds `kind` if it is one of the house's things; false otherwise.
pub(super) fn build(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
    let start = (p.len(), b.len());
    let made = build_one(kind, p, b);
    // the trophies and the skins are big beasts' heads and hides
    match kind {
        P_TIGERHEAD => grow(p, b, start, [WALL, 0.0, 1.55], 1.7),
        P_ANTLERS => grow(p, b, start, [WALL, 0.0, 1.5], 1.35),
        P_BEARRUG => grow(p, b, start, [0.0, 0.0, 0.0], 1.45),
        P_PELT => grow(p, b, start, [0.0, 0.0, 0.0], 1.2),
        _ => {}
    }
    made
}

fn build_one(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
    match kind {
        P_BEARRUG | P_PELT => {
            let bear = kind == P_BEARRUG;
            let (fur, fur_dk, fur_lt) = if bear {
                (0x4a3020ffu32, 0x2a1a10ffu32, 0x6a4a30ffu32)
            } else {
                (0x6a6a66ff, 0x3e3e3cff, 0x9a9892ff)
            };
            let s = if bear { 1.0 } else { 0.78 };
            // a felt border showing round the hide, red for the bear
            let felt = if bear { 0x6a1a18ff } else { 0x2a3040ff };
            // the hide: the body flat, the legs splayed out from it
            let z = 0.012;
            for (cx, cy, hx, hy, yaw, col) in [
                (-0.05, 0.0, 0.42, 0.27, 0.0, fur),
                (-0.1, 0.0, 0.36, 0.31, 0.0, fur),
                (0.18, 0.0, 0.2, 0.22, 0.0, fur_lt),
                (-0.4, 0.0, 0.16, 0.18, 0.0, fur_dk),
            ] {
                byaw(
                    b,
                    [cx * s, cy * s, z - 0.004],
                    [hx * s + 0.03, hy * s + 0.03, 0.006],
                    yaw,
                    felt,
                    Mat::Cloth,
                );
                byaw(
                    b,
                    [cx * s, cy * s, z],
                    [hx * s, hy * s, 0.012],
                    yaw,
                    col,
                    Mat::Hair,
                );
            }
            // four legs, splayed, each with its paw and claws
            for (lx, side) in [(0.2f32, -1.0f32), (0.2, 1.0), (-0.38, -1.0), (-0.38, 1.0)] {
                let yaw = side * if lx > 0.0 { 0.75 } else { 2.3 };
                let (dx, dy) = (yaw.cos() * 0.5, yaw.sin() * 0.5);
                let c = [lx * s + dx * 0.32 * s, side * 0.2 * s + dy * 0.3 * s, z];
                byaw(
                    b,
                    [c[0], c[1], z - 0.004],
                    [0.18 * s, 0.09 * s, 0.006],
                    yaw,
                    felt,
                    Mat::Cloth,
                );
                byaw(b, c, [0.16 * s, 0.07 * s, 0.012], yaw, fur_dk, Mat::Hair);
                let paw = [
                    c[0] + yaw.cos() * 0.17 * s,
                    c[1] + yaw.sin() * 0.17 * s,
                    z + 0.01,
                ];
                ball(p, paw, 0.05 * s, fur_dk, Mat::Hair);
                for k in -1..=1 {
                    let a = yaw + k as f32 * 0.35;
                    pr(
                        p,
                        [
                            paw[0] + a.cos() * 0.04 * s,
                            paw[1] + a.sin() * 0.04 * s,
                            paw[2],
                        ],
                        [paw[0] + a.cos() * 0.09 * s, paw[1] + a.sin() * 0.09 * s, z],
                        0.009,
                        0.003,
                        IVORY,
                        Mat::Detail,
                    );
                }
            }
            // the tail, a stub for the bear, a brush for the wolf
            if bear {
                ball(p, [-0.58 * s, 0.0, z + 0.01], 0.04, fur_dk, Mat::Hair);
            } else {
                pr(
                    p,
                    [-0.52 * s, 0.0, z + 0.01],
                    [-0.85 * s, 0.12, z + 0.01],
                    0.05,
                    0.03,
                    fur,
                    Mat::Hair,
                );
            }
            // the head, raised off the floor, looking out from the hide
            let h = [0.5 * s, 0.0, 0.1 * s];
            if bear {
                // the great head, raised, the jaws open in a roar
                let hx = 0.5;
                ball(p, [hx, 0.0, 0.13], 0.17, fur, Mat::Hair);
                pr(
                    p,
                    [hx - 0.12, 0.0, 0.04],
                    [hx - 0.02, 0.0, 0.1],
                    0.2,
                    0.17,
                    fur,
                    Mat::Hair,
                );
                // the brow, a little paler
                ball(p, [hx + 0.06, 0.0, 0.2], 0.1, fur_lt, Mat::Hair);
                // the muzzle and the black nose
                pr(
                    p,
                    [hx + 0.1, 0.0, 0.15],
                    [hx + 0.27, 0.0, 0.12],
                    0.09,
                    0.065,
                    0x8a6440ff,
                    Mat::Hair,
                );
                ball(p, [hx + 0.29, 0.0, 0.135], 0.035, SOOT, Mat::Detail);
                // the lower jaw, and the red mouth between
                pr(
                    p,
                    [hx + 0.08, 0.0, 0.05],
                    [hx + 0.24, 0.0, 0.03],
                    0.07,
                    0.05,
                    fur_dk,
                    Mat::Hair,
                );
                pr(
                    p,
                    [hx + 0.12, 0.0, 0.085],
                    [hx + 0.24, 0.0, 0.075],
                    0.05,
                    0.04,
                    0x9a2028ff,
                    Mat::Matte,
                );
                for y in [-0.04f32, 0.04] {
                    pr(
                        p,
                        [hx + 0.25, y, 0.12],
                        [hx + 0.255, y, 0.07],
                        0.014,
                        0.005,
                        IVORY,
                        Mat::Detail,
                    );
                    pr(
                        p,
                        [hx + 0.23, y, 0.035],
                        [hx + 0.235, y, 0.08],
                        0.012,
                        0.004,
                        IVORY,
                        Mat::Detail,
                    );
                    // round ears, and glass eyes catching the light
                    ball(p, [hx - 0.04, y * 3.6, 0.27], 0.055, fur_dk, Mat::Hair);
                    ball(p, [hx - 0.03, y * 3.4, 0.28], 0.025, fur_lt, Mat::Hair);
                    ball(
                        p,
                        [hx + 0.14, y * 2.0, 0.21],
                        0.022,
                        0xe8a828ff,
                        Mat::Detail,
                    );
                }
            } else {
                ball(p, h, 0.1, fur, Mat::Hair);
                pr(
                    p,
                    [0.42, 0.0, 0.08],
                    [0.62, 0.0, 0.06],
                    0.07,
                    0.035,
                    fur_lt,
                    Mat::Hair,
                );
                ball(p, [0.63, 0.0, 0.065], 0.022, SOOT, Mat::Detail);
                for y in [-0.05f32, 0.05] {
                    pr(
                        p,
                        [0.36, y, 0.16],
                        [0.33, y * 1.5, 0.27],
                        0.04,
                        0.01,
                        fur_dk,
                        Mat::Hair,
                    );
                    ball(p, [0.47, y * 0.9, 0.14], 0.014, 0xc8b040ff, Mat::Detail);
                }
            }
        }
        k if (P_PAINT_SHIP..P_PAINT_SHIP + 4).contains(&k) => {
            let v = k - P_PAINT_SHIP;
            match v {
                // a ship in a gale under a cold moon
                0 => picture(p, b, 1.02, 0.7, 1.45, 17, 12, (OAK_DK, SOOT), &|u, v| {
                    let sea = 0.32 + 0.05 * (u * 14.0).sin();
                    let hull = (0.34..0.66).contains(&u)
                        && v > sea - 0.02
                        && v < sea + 0.12
                        && (u - 0.5).abs() < 0.16 - (v - sea) * 0.4;
                    let mast = (u - 0.5).abs() < 0.035 && v > sea && v < 0.9;
                    let sail = (0.38..0.62).contains(&u)
                        && v > sea + 0.18
                        && v < 0.82
                        && (u - 0.5).abs() < 0.12 + (v - sea - 0.18) * 0.12;
                    let moon = ((u - 0.8).powi(2) + (v - 0.8).powi(2)).sqrt() < 0.08;
                    if moon {
                        0xe8e0b8ff
                    } else if mast {
                        0x2a1a10ff
                    } else if hull {
                        0x3a2214ff
                    } else if sail {
                        if u > 0.5 {
                            0xd8ccacff
                        } else {
                            0xb0a488ff
                        }
                    } else if v < sea {
                        let crest = (u * 9.0 + v * 30.0).sin() > 0.75;
                        if crest {
                            0x9ab0a8ff
                        } else {
                            mix(0x1a3a44ff, 0x2a5a5aff, v / sea)
                        }
                    } else {
                        mix(0x3a4a5aff, 0x141c2cff, (v - sea) / (1.0 - sea))
                    }
                }),
                // the mountains at dusk, a dark wood and a still lake
                1 => picture(p, b, 1.06, 0.68, 1.45, 18, 12, (GILT, GILT_DK), &|u, v| {
                    let ridge = 0.52
                        + 0.22 * (1.0 - ((u - 0.35) * 3.2).abs()).max(0.0)
                        + 0.14 * (1.0 - ((u - 0.78) * 4.0).abs()).max(0.0);
                    let snow = ridge - 0.08;
                    let trees = 0.3 + 0.06 * ((u * 40.0).sin().abs());
                    if v < 0.2 {
                        mix(0x2a3a4aff, 0x5a5a6aff, v / 0.2)
                    } else if v < trees {
                        if (u * 40.0).sin() > 0.0 {
                            0x1a2a1eff
                        } else {
                            0x24342aff
                        }
                    } else if v < snow {
                        mix(0x3a3e4aff, 0x5a5a6aff, (v - trees) / (snow - trees))
                    } else if v < ridge {
                        0xd8d4d0ff
                    } else {
                        mix(0xd88a4aff, 0x3a3a5aff, (v - ridge) / (1.0 - ridge))
                    }
                }),
                // a stern ancestor in black, with a white ruff and a red sash
                2 => picture(p, b, 0.62, 0.82, 1.45, 10, 14, (GILT, GILT_DK), &|u, v| {
                    let face = ((u - 0.5) / 0.17).powi(2) + ((v - 0.66) / 0.17).powi(2) < 1.0;
                    let hair =
                        ((u - 0.5) / 0.22).powi(2) + ((v - 0.72) / 0.2).powi(2) < 1.0 && !face;
                    let beard = (u - 0.5).abs() < 0.12 && v > 0.47 && v < 0.58;
                    let ruff = (u - 0.5).abs() < 0.26 && v > 0.42 && v < 0.5;
                    let coat = v < 0.44 && (u - 0.5).abs() < 0.46 - v * 0.2;
                    let sash = coat && (u - v * 0.8 - 0.12).abs() < 0.07;
                    let eye = (v - 0.68).abs() < 0.04
                        && ((u - 0.43).abs() < 0.04 || (u - 0.57).abs() < 0.04);
                    if eye && face {
                        0x1a1410ff
                    } else if beard {
                        0x5a4a3aff
                    } else if face {
                        0xc89a78ff
                    } else if hair {
                        0x3a3028ff
                    } else if ruff {
                        0xe8e0d0ff
                    } else if sash {
                        0x8a1a18ff
                    } else if coat {
                        0x181418ff
                    } else {
                        mix(
                            0x2a2418ff,
                            0x4a3a26ff,
                            1.0 - ((u - 0.5).abs() + (v - 0.6).abs()),
                        )
                    }
                }),
                // bread, a jug and fruit on a dark table
                _ => picture(p, b, 0.82, 0.6, 1.45, 14, 10, (OAK, OAK_DK), &|u, v| {
                    let table = v < 0.3;
                    let jug =
                        (u - 0.3).abs() < 0.1 - (v - 0.55).abs() * 0.15 && v > 0.3 && v < 0.78;
                    let loaf =
                        ((u - 0.62) / 0.16).powi(2) + ((v - 0.36) / 0.1).powi(2) < 1.0 && v > 0.3;
                    let apple = ((u - 0.82) / 0.07).powi(2) + ((v - 0.36) / 0.08).powi(2) < 1.0;
                    let pear = ((u - 0.47) / 0.06).powi(2) + ((v - 0.37) / 0.09).powi(2) < 1.0;
                    if jug {
                        if u < 0.28 {
                            0x8a5a3aff
                        } else {
                            0xb07a4aff
                        }
                    } else if loaf {
                        0xc8904aff
                    } else if apple {
                        0x9a2018ff
                    } else if pear {
                        0xb8a838ff
                    } else if table {
                        if v > 0.26 {
                            0x5a3a22ff
                        } else {
                            0x3a2414ff
                        }
                    } else {
                        mix(0x2a2216ff, 0x5a4a30ff, u * 0.7 + v * 0.3)
                    }
                }),
            }
        }
        P_TIGERHEAD => {
            let zc = 1.55;
            shield(b, zc);
            let orange = 0xd8782aff;
            let orange_dk = 0xa8521aff;
            let white = 0xe8e0d0ff;
            let stripe = 0x1a1410ff;
            // the neck out of the shield, the head thrust forward, snarling
            pr(
                p,
                [WALL + 0.06, 0.0, zc - 0.04],
                [WALL + 0.2, 0.0, zc],
                0.15,
                0.16,
                orange_dk,
                Mat::Hair,
            );
            let hc = [WALL + 0.27, 0.0, zc + 0.02];
            ball(p, hc, 0.15, orange, Mat::Hair);
            // the ruff of white whiskers at the cheeks
            for y in [-1.0f32, 1.0] {
                pr(
                    p,
                    [hc[0] + 0.02, y * 0.1, zc - 0.05],
                    [hc[0] - 0.02, y * 0.19, zc - 0.08],
                    0.07,
                    0.03,
                    white,
                    Mat::Hair,
                );
                // the ears, black-backed with a white spot
                pr(
                    p,
                    [hc[0] - 0.04, y * 0.1, zc + 0.12],
                    [hc[0] - 0.05, y * 0.13, zc + 0.19],
                    0.045,
                    0.02,
                    stripe,
                    Mat::Hair,
                );
                ball(
                    p,
                    [hc[0] - 0.02, y * 0.115, zc + 0.15],
                    0.015,
                    white,
                    Mat::Detail,
                );
                // amber eyes under a white brow
                ball(
                    p,
                    [hc[0] + 0.12, y * 0.06, zc + 0.06],
                    0.022,
                    white,
                    Mat::Hair,
                );
                ball(
                    p,
                    [hc[0] + 0.135, y * 0.055, zc + 0.045],
                    0.016,
                    0xe8b020ff,
                    Mat::Detail,
                );
            }
            // the muzzle, white, with a black nose
            pr(
                p,
                [hc[0] + 0.08, 0.0, zc - 0.0],
                [hc[0] + 0.19, 0.0, zc - 0.02],
                0.09,
                0.07,
                white,
                Mat::Hair,
            );
            ball(
                p,
                [hc[0] + 0.2, 0.0, zc + 0.01],
                0.028,
                0x2a1a18ff,
                Mat::Detail,
            );
            pr(
                p,
                [hc[0] + 0.12, 0.0, zc + 0.04],
                [hc[0] + 0.19, 0.0, zc + 0.03],
                0.04,
                0.03,
                orange,
                Mat::Hair,
            );
            // the jaw dropped open: the red mouth, the great fangs
            pr(
                p,
                [hc[0] + 0.07, 0.0, zc - 0.1],
                [hc[0] + 0.16, 0.0, zc - 0.13],
                0.07,
                0.05,
                white,
                Mat::Hair,
            );
            pr(
                p,
                [hc[0] + 0.1, 0.0, zc - 0.065],
                [hc[0] + 0.17, 0.0, zc - 0.07],
                0.05,
                0.035,
                0x8a1820ff,
                Mat::Matte,
            );
            for y in [-0.04f32, 0.04] {
                pr(
                    p,
                    [hc[0] + 0.17, y, zc - 0.03],
                    [hc[0] + 0.18, y, zc - 0.1],
                    0.014,
                    0.004,
                    IVORY,
                    Mat::Detail,
                );
                pr(
                    p,
                    [hc[0] + 0.15, y, zc - 0.13],
                    [hc[0] + 0.16, y, zc - 0.08],
                    0.011,
                    0.003,
                    IVORY,
                    Mat::Detail,
                );
            }
            // black stripes over the brow and down the cheeks
            for k in 0..5 {
                let a = -0.6 + k as f32 * 0.3;
                let (s, c) = (a.sin(), a.cos());
                pr(
                    p,
                    [hc[0] + 0.03, s * 0.14, zc + c * 0.13],
                    [hc[0] - 0.06, s * 0.15, zc + c * 0.12],
                    0.012,
                    0.008,
                    stripe,
                    Mat::Detail,
                );
            }
            for y in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let zz = zc + 0.06 - k as f32 * 0.06;
                    pr(
                        p,
                        [hc[0] - 0.02, y * 0.145, zz],
                        [hc[0] - 0.09, y * 0.15, zz - 0.03],
                        0.012,
                        0.006,
                        stripe,
                        Mat::Detail,
                    );
                }
            }
            pr(
                p,
                [hc[0] + 0.14, 0.0, zc + 0.09],
                [hc[0] + 0.07, 0.0, zc + 0.14],
                0.01,
                0.008,
                stripe,
                Mat::Detail,
            );
        }
        P_ANTLERS => {
            let zc = 1.5;
            shield(b, zc);
            let hide = 0x7a5232ff;
            pr(
                p,
                [WALL + 0.06, 0.0, zc - 0.08],
                [WALL + 0.17, 0.0, zc],
                0.13,
                0.12,
                hide,
                Mat::Hair,
            );
            pr(
                p,
                [WALL + 0.16, 0.0, zc + 0.02],
                [WALL + 0.38, 0.0, zc - 0.06],
                0.11,
                0.06,
                hide,
                Mat::Hair,
            );
            ball(p, [WALL + 0.4, 0.0, zc - 0.06], 0.03, SOOT, Mat::Detail);
            pr(
                p,
                [WALL + 0.3, 0.0, zc - 0.1],
                [WALL + 0.36, 0.0, zc - 0.1],
                0.035,
                0.03,
                0xc8b8a0ff,
                Mat::Hair,
            );
            for y in [-1.0f32, 1.0] {
                ball(
                    p,
                    [WALL + 0.25, y * 0.06, zc + 0.03],
                    0.016,
                    SOOT,
                    Mat::Detail,
                );
                pr(
                    p,
                    [WALL + 0.14, y * 0.07, zc + 0.08],
                    [WALL + 0.12, y * 0.18, zc + 0.1],
                    0.035,
                    0.015,
                    hide,
                    Mat::Hair,
                );
                // the antlers: a beam sweeping up and out, tines off it
                let bone = 0xc8b48aff;
                let pts = [
                    [WALL + 0.16, y * 0.05, zc + 0.1],
                    [WALL + 0.14, y * 0.16, zc + 0.24],
                    [WALL + 0.12, y * 0.26, zc + 0.42],
                    [WALL + 0.1, y * 0.28, zc + 0.6],
                ];
                for w in pts.windows(2) {
                    pr(p, w[0], w[1], 0.034, 0.024, bone, Mat::Bone);
                }
                for (k, t) in [(1usize, 0.14f32), (2, 0.12), (3, 0.1)] {
                    let a = pts[k];
                    pr(
                        p,
                        a,
                        [a[0] + t, a[1] - y * 0.02, a[2] + t * 0.8],
                        0.022,
                        0.008,
                        bone,
                        Mat::Bone,
                    );
                }
            }
        }
        P_FIREPLACE => {
            let stone = 0x6e6860ff;
            let stone_dk = 0x56524cff;
            // the chimney breast to the ceiling, wider at the hearth
            bx(
                b,
                [-0.3, 0.0, 1.25],
                [0.18, 0.5, 1.25],
                stone_dk,
                Mat::Stone,
            );
            bx(b, [-0.18, 0.0, 0.5], [0.3, 0.68, 0.5], stone, Mat::Stone);
            // the raised hearthstone before it
            bx(
                b,
                [0.18, 0.0, 0.04],
                [0.22, 0.66, 0.04],
                0x5a5650ff,
                Mat::Stone,
            );
            // the firebox, black with soot, and the fire in it
            bx(b, [0.1, 0.0, 0.38], [0.04, 0.4, 0.3], SOOT, Mat::Matte);
            for k in 0..3 {
                let y = -0.14 + k as f32 * 0.14;
                log(
                    p,
                    [0.0, y - 0.1, 0.14],
                    [0.16, y + 0.08, 0.16 + k as f32 * 0.02],
                    0.05,
                    k,
                );
            }
            fire(p, [0.08, 0.0, 0.16], 0.38, 3);
            pr(
                p,
                [0.06, 0.0, 0.12],
                [0.06, 0.0, 0.14],
                0.22,
                0.2,
                0xff6a10ff,
                Mat::Glow,
            );
            // iron firedogs
            for y in [-0.26f32, 0.26] {
                pr(
                    p,
                    [0.2, y, 0.02],
                    [0.2, y, 0.26],
                    0.02,
                    0.016,
                    IRON,
                    Mat::Metal,
                );
                ball(p, [0.2, y, 0.28], 0.03, BRASS, Mat::Metal);
            }
            // the arch over the opening: dressed voussoirs, a keystone
            for k in 0..7 {
                let a = PI * (k as f32 / 6.0);
                bx(
                    b,
                    [0.13, -a.cos() * 0.44, 0.68 + a.sin() * 0.12],
                    [0.04, 0.07, 0.06],
                    if k == 3 { 0x8a847aff } else { 0x7a756cff },
                    Mat::Stone,
                );
            }
            for y in [-0.5f32, 0.5] {
                bx(
                    b,
                    [0.13, y, 0.36],
                    [0.04, 0.09, 0.34],
                    0x7a756cff,
                    Mat::Stone,
                );
            }
            // the oak mantel and what stands on it
            bx(b, [0.14, 0.0, 0.92], [0.12, 0.72, 0.035], OAK, Mat::Wood);
            bx(b, [0.18, 0.0, 0.87], [0.05, 0.7, 0.025], OAK_DK, Mat::Wood);
            for y in [-0.6f32, 0.6] {
                bx(b, [0.2, y, 0.82], [0.04, 0.03, 0.06], OAK_DK, Mat::Wood);
            }
            candle(p, [0.14, -0.55, 0.955], 0.14);
            candle(p, [0.14, 0.55, 0.955], 0.14);
            vessel(
                p,
                [0.12, -0.3, 0.955],
                &[(0.0, 0.035), (0.1, 0.04), (0.12, 0.045)],
                PEWTER,
                Mat::Metal,
            );
            vessel(
                p,
                [0.12, 0.26, 0.955],
                &[(0.0, 0.04), (0.08, 0.06), (0.16, 0.035), (0.2, 0.04)],
                0x3a5a6aff,
                Mat::Bone,
            );
            // a little brass clock in the middle
            bx(b, [0.11, 0.0, 1.06], [0.05, 0.08, 0.1], OAK_DK, Mat::Wood);
            plate(p, [0.165, 0.0, 1.08], 0.055, 0xe0d8c0ff, Mat::Matte);
            pr(
                p,
                [0.18, 0.0, 1.08],
                [0.18, 0.0, 1.12],
                0.006,
                0.006,
                SOOT,
                Mat::Detail,
            );
            pr(
                p,
                [0.18, 0.0, 1.08],
                [0.18, 0.03, 1.08],
                0.006,
                0.006,
                SOOT,
                Mat::Detail,
            );
            // crossed swords on the chimney breast above
            for s in [-1.0f32, 1.0] {
                pr(
                    p,
                    [-0.1, s * 0.28, 1.25],
                    [-0.1, -s * 0.24, 1.85],
                    0.026,
                    0.012,
                    0xb8bcc4ff,
                    Mat::Metal,
                );
                pr(
                    p,
                    [-0.1, s * 0.33, 1.21],
                    [-0.1, s * 0.22, 1.3],
                    0.012,
                    0.012,
                    BRASS,
                    Mat::Metal,
                );
            }
            // a basket of logs, the poker and the bellows by the hearth
            pr(
                p,
                [0.28, 0.6, 0.0],
                [0.28, 0.6, 0.18],
                0.1,
                0.12,
                0x8a6a3aff,
                Mat::Wood,
            );
            log(p, [0.25, 0.53, 0.2], [0.3, 0.68, 0.22], 0.035, 1);
            log(p, [0.31, 0.55, 0.24], [0.26, 0.69, 0.25], 0.03, 2);
            pr(
                p,
                [0.3, -0.62, 0.02],
                [0.25, -0.6, 0.5],
                0.012,
                0.01,
                IRON,
                Mat::Metal,
            );
        }
        P_ARMCHAIR => {
            // a deep wing chair of oxblood leather, studded, on short feet
            let hide = 0x6a1e1aff;
            let hide_dk = 0x4a1210ff;
            for (x, y) in [
                (0.22f32, -0.26f32),
                (0.22, 0.26),
                (-0.22, -0.26),
                (-0.22, 0.26),
            ] {
                pr(p, [x, y, 0.0], [x, y, 0.12], 0.03, 0.025, OAK_DK, Mat::Wood);
            }
            bx(b, [0.0, 0.0, 0.24], [0.28, 0.3, 0.12], hide_dk, Mat::Cloth);
            bx(b, [0.03, 0.0, 0.4], [0.25, 0.25, 0.05], hide, Mat::Cloth);
            // the back, high, and its wings
            bx(b, [-0.24, 0.0, 0.72], [0.07, 0.3, 0.4], hide, Mat::Cloth);
            for y in [-1.0f32, 1.0] {
                bx(
                    b,
                    [-0.1, y * 0.29, 0.82],
                    [0.13, 0.04, 0.24],
                    hide_dk,
                    Mat::Cloth,
                );
                // the rolled arms
                pr(
                    p,
                    [-0.18, y * 0.28, 0.5],
                    [0.26, y * 0.28, 0.5],
                    0.065,
                    0.07,
                    hide,
                    Mat::Cloth,
                );
                for k in 0..4 {
                    ball(
                        p,
                        [0.2 - k as f32 * 0.12, y * 0.33, 0.47],
                        0.008,
                        BRASS,
                        Mat::Detail,
                    );
                }
            }
            // a plaid shawl over the back
            bx(
                b,
                [-0.17, 0.0, 1.0],
                [0.04, 0.22, 0.09],
                0x2a4a3aff,
                Mat::Cloth,
            );
            bx(
                b,
                [-0.15, 0.0, 0.94],
                [0.03, 0.22, 0.012],
                0x8a2a20ff,
                Mat::Cloth,
            );
        }
        P_STOVE => {
            // a brick hearth, an iron range on it with an oven and a firebox,
            // a pot on the boil, a copper kettle, the stovepipe going up
            let brick = 0x7a3a28ff;
            bx(b, [-0.1, 0.0, 0.08], [0.32, 0.62, 0.08], brick, Mat::Stone);
            bx(
                b,
                [-0.14, 0.0, 1.2],
                [0.06, 0.6, 1.2],
                0x6a3424ff,
                Mat::Stone,
            );
            bx(b, [-0.05, 0.0, 0.48], [0.24, 0.5, 0.32], IRON, Mat::Metal);
            bx(
                b,
                [-0.04, 0.0, 0.82],
                [0.26, 0.54, 0.025],
                0x22242aff,
                Mat::Metal,
            );
            // the oven door and the firebox, its grate glowing
            bx(
                b,
                [0.2, -0.2, 0.46],
                [0.015, 0.2, 0.18],
                0x3a3c42ff,
                Mat::Metal,
            );
            pr(
                p,
                [0.22, -0.32, 0.52],
                [0.22, -0.08, 0.52],
                0.012,
                0.012,
                BRASS,
                Mat::Metal,
            );
            bx(
                b,
                [0.2, 0.24, 0.42],
                [0.015, 0.16, 0.14],
                0x3a3c42ff,
                Mat::Metal,
            );
            for k in 0..4 {
                bx(
                    b,
                    [0.215, 0.24, 0.34 + k as f32 * 0.05],
                    [0.006, 0.12, 0.012],
                    if k % 2 == 0 { 0xff7020ff } else { 0xffb040ff },
                    Mat::Glow,
                );
            }
            // the stovepipe
            pr(
                p,
                [-0.1, 0.3, 0.84],
                [-0.1, 0.3, 2.3],
                0.07,
                0.07,
                IRON,
                Mat::Metal,
            );
            pr(
                p,
                [-0.1, 0.3, 1.5],
                [-0.1, 0.3, 1.53],
                0.085,
                0.085,
                BRASS,
                Mat::Metal,
            );
            // the black pot, a lid ajar and steam
            vessel(
                p,
                [0.02, 0.18, 0.85],
                &[(0.0, 0.1), (0.08, 0.15), (0.18, 0.14), (0.2, 0.15)],
                0x1a1a1eff,
                Mat::Metal,
            );
            disc(b, [0.04, 0.16, 1.07], 0.13, 0.01, 0x2a2a30ff, Mat::Metal);
            // the copper kettle
            vessel(
                p,
                [0.0, -0.25, 0.85],
                &[(0.0, 0.08), (0.08, 0.1), (0.15, 0.06), (0.17, 0.03)],
                COPPER,
                Mat::Metal,
            );
            pr(
                p,
                [0.05, -0.25, 0.94],
                [0.16, -0.25, 1.0],
                0.02,
                0.012,
                COPPER,
                Mat::Metal,
            );
            // pans hanging from a rail on the chimney
            pr(
                p,
                [-0.06, -0.5, 1.4],
                [-0.06, 0.1, 1.4],
                0.01,
                0.01,
                IRON,
                Mat::Metal,
            );
            for (y, r) in [(-0.4f32, 0.09f32), (-0.18, 0.07)] {
                pr(
                    p,
                    [-0.05, y, 1.4],
                    [-0.05, y, 1.28],
                    0.008,
                    0.008,
                    IRON,
                    Mat::Metal,
                );
                plate(p, [-0.06, y, 1.18], r, COPPER, Mat::Metal);
            }
        }
        P_CUPBOARD => {
            // a kitchen dresser: a cupboard below, open shelves above set
            // with plates on edge, jugs and cups hanging from hooks
            bx(b, [0.0, 0.0, 0.42], [0.26, 0.52, 0.42], OAK, Mat::Wood);
            bx(b, [0.03, 0.0, 0.86], [0.28, 0.56, 0.025], OAK_LT, Mat::Wood);
            for y in [-0.26f32, 0.26] {
                bx(b, [0.265, y, 0.42], [0.01, 0.22, 0.32], OAK_LT, Mat::Wood);
                ball(
                    p,
                    [0.28, y - y.signum() * 0.16, 0.5],
                    0.015,
                    BRASS,
                    Mat::Detail,
                );
            }
            // the rack: sides, a back, three shelves and a cornice
            bx(b, [-0.2, 0.0, 1.4], [0.02, 0.5, 0.54], OAK_DK, Mat::Wood);
            for y in [-0.51f32, 0.51] {
                bx(b, [-0.08, y, 1.4], [0.13, 0.02, 0.54], OAK, Mat::Wood);
            }
            bx(
                b,
                [-0.06, 0.0, 1.97],
                [0.17, 0.56, 0.035],
                OAK_DK,
                Mat::Wood,
            );
            let blue = 0x3a5a9aff;
            for (row, z) in [1.06f32, 1.38, 1.7].iter().enumerate() {
                bx(
                    b,
                    [-0.08, 0.0, z - 0.02],
                    [0.13, 0.5, 0.015],
                    OAK,
                    Mat::Wood,
                );
                // a lip to keep the plates from sliding
                bx(
                    b,
                    [0.03, 0.0, z + 0.03],
                    [0.01, 0.5, 0.012],
                    OAK_DK,
                    Mat::Wood,
                );
                if row < 2 {
                    for k in 0..5 {
                        let y = -0.38 + k as f32 * 0.19;
                        plate(p, [-0.12, y, z + 0.11], 0.1, IVORY, Mat::Bone);
                        plate(p, [-0.11, y, z + 0.11], 0.065, blue, Mat::Bone);
                        plate(p, [-0.105, y, z + 0.11], 0.035, IVORY, Mat::Bone);
                    }
                } else {
                    for (k, col) in [0xa0582effu32, 0x5a6a5aff, 0xc8b890ff, 0x8a4a2aff]
                        .iter()
                        .enumerate()
                    {
                        let y = -0.36 + k as f32 * 0.24;
                        vessel(
                            p,
                            [-0.05, y, *z],
                            &[(0.0, 0.05), (0.08, 0.065), (0.16, 0.04), (0.2, 0.045)],
                            *col,
                            Mat::Bone,
                        );
                    }
                }
            }
            // cups on hooks under the lowest shelf
            for k in 0..4 {
                let y = -0.33 + k as f32 * 0.22;
                pr(
                    p,
                    [0.0, y, 1.03],
                    [0.0, y, 0.98],
                    0.006,
                    0.006,
                    BRASS,
                    Mat::Metal,
                );
                vessel(
                    p,
                    [0.0, y, 0.9],
                    &[(0.0, 0.03), (0.07, 0.038)],
                    [blue, IVORY][k % 2],
                    Mat::Bone,
                );
            }
        }
        P_WORKTABLE => {
            // a heavy table scrubbed pale: a board with a loaf and a knife,
            // onions, a cabbage, a crock, a cleaver; a shelf of pots below
            let top = 0xb89a70ff;
            bx(b, [0.0, 0.0, 0.84], [0.4, 0.5, 0.05], top, Mat::Wood);
            for (x, y) in [
                (0.34f32, 0.44f32),
                (-0.34, 0.44),
                (0.34, -0.44),
                (-0.34, -0.44),
            ] {
                bx(b, [x, y, 0.4], [0.04, 0.04, 0.4], OAK, Mat::Wood);
            }
            bx(b, [0.0, 0.0, 0.16], [0.36, 0.46, 0.02], OAK, Mat::Wood);
            for k in 0..3 {
                vessel(
                    p,
                    [0.05 - k as f32 * 0.12, -0.25 + k as f32 * 0.25, 0.18],
                    &[(0.0, 0.08), (0.12, 0.1), (0.2, 0.08)],
                    [0xa0582eff, 0x6a5a4aff, 0x8a6a3aff][k],
                    Mat::Bone,
                );
            }
            // the board, the loaf, the knife
            bx(b, [0.1, -0.2, 0.9], [0.14, 0.18, 0.015], OAK_LT, Mat::Wood);
            pr(
                p,
                [0.06, -0.28, 0.96],
                [0.14, -0.12, 0.96],
                0.06,
                0.055,
                0xc0843cff,
                Mat::Matte,
            );
            pr(
                p,
                [0.18, -0.06, 0.925],
                [0.2, 0.08, 0.925],
                0.012,
                0.006,
                0xc8ccd4ff,
                Mat::Metal,
            );
            pr(
                p,
                [0.17, -0.1, 0.925],
                [0.18, -0.06, 0.925],
                0.014,
                0.014,
                OAK_DK,
                Mat::Wood,
            );
            // onions and a cabbage
            for k in 0..3 {
                ball(
                    p,
                    [-0.1 + k as f32 * 0.05, 0.2 + (k % 2) as f32 * 0.05, 0.93],
                    0.04,
                    0xc8a050ff,
                    Mat::Bone,
                );
            }
            ball(p, [-0.2, -0.05, 0.98], 0.09, 0x6a9a4aff, Mat::Leaf);
            ball(p, [-0.18, -0.03, 1.0], 0.06, 0x9ac06aff, Mat::Leaf);
            // the crock of spoons
            vessel(
                p,
                [-0.25, 0.32, 0.89],
                &[(0.0, 0.06), (0.14, 0.065)],
                0xd8d0b0ff,
                Mat::Bone,
            );
            for k in 0..3 {
                pr(
                    p,
                    [-0.25, 0.32, 0.96],
                    [-0.25 + (k as f32 - 1.0) * 0.04, 0.34, 1.15],
                    0.01,
                    0.012,
                    OAK_LT,
                    Mat::Wood,
                );
            }
            // a cleaver laid by
            bx(
                b,
                [0.28, 0.25, 0.9],
                [0.06, 0.05, 0.008],
                0xa8acb4ff,
                Mat::Metal,
            );
            pr(
                p,
                [0.28, 0.3, 0.9],
                [0.28, 0.42, 0.9],
                0.014,
                0.014,
                OAK_DK,
                Mat::Wood,
            );
        }
        P_BIGBED => {
            // a great bed, its head against the wall (-x): four tall posts,
            // a canopy with curtains drawn back, pillows, a quilt and a fur
            let drape = 0x22305aff;
            let drape_dk = 0x141c3aff;
            for (x, y) in [(-0.62f32, -0.5f32), (-0.62, 0.5), (0.62, -0.5), (0.62, 0.5)] {
                pr(p, [x, y, 0.0], [x, y, 1.95], 0.035, 0.03, OAK_DK, Mat::Wood);
                ball(p, [x, y, 1.97], 0.04, OAK, Mat::Wood);
            }
            // the tester over it all, a valance hanging round
            bx(b, [0.0, 0.0, 1.95], [0.66, 0.54, 0.03], OAK_DK, Mat::Wood);
            for y in [-0.54f32, 0.54] {
                bx(b, [0.0, y, 1.85], [0.66, 0.015, 0.09], drape, Mat::Cloth);
            }
            bx(b, [0.66, 0.0, 1.85], [0.015, 0.54, 0.09], drape, Mat::Cloth);
            for k in 0..9 {
                let y = -0.5 + k as f32 * 0.125;
                ball(p, [0.67, y, 1.75], 0.01, GILT, Mat::Detail);
            }
            // the curtains, gathered at the posts
            for (x, y) in [
                (0.6f32, -0.48f32),
                (0.6, 0.48),
                (-0.56, -0.48),
                (-0.56, 0.48),
            ] {
                pr(
                    p,
                    [x, y, 1.82],
                    [x, y, 0.5],
                    0.08,
                    0.06,
                    drape_dk,
                    Mat::Cloth,
                );
                pr(
                    p,
                    [x + 0.01, y, 1.1],
                    [x + 0.01, y, 1.05],
                    0.085,
                    0.085,
                    GILT,
                    Mat::Cloth,
                );
            }
            // the headboard, carved, against the wall
            bx(b, [-0.62, 0.0, 0.8], [0.03, 0.48, 0.5], OAK, Mat::Wood);
            bx(b, [-0.6, 0.0, 1.0], [0.02, 0.3, 0.16], OAK_LT, Mat::Wood);
            bx(b, [0.62, 0.0, 0.32], [0.03, 0.48, 0.16], OAK, Mat::Wood);
            // the frame and the mattress
            for y in [-0.5f32, 0.5] {
                bx(b, [0.0, y, 0.3], [0.6, 0.03, 0.08], OAK_DK, Mat::Wood);
            }
            bx(
                b,
                [0.0, 0.0, 0.42],
                [0.6, 0.48, 0.08],
                0xc8b898ff,
                Mat::Cloth,
            );
            // pillows, the sheet turned down, the quilt
            for y in [-0.22f32, 0.22] {
                pr(
                    p,
                    [-0.46, y - 0.14, 0.55],
                    [-0.46, y + 0.14, 0.55],
                    0.08,
                    0.08,
                    LINEN,
                    Mat::Cloth,
                );
            }
            bx(b, [-0.24, 0.0, 0.51], [0.08, 0.49, 0.02], LINEN, Mat::Cloth);
            bx(
                b,
                [0.18, 0.0, 0.515],
                [0.36, 0.49, 0.025],
                0x7a2a28ff,
                Mat::Cloth,
            );
            for i in 0..3 {
                for j in 0..3 {
                    if (i + j) % 2 == 0 {
                        bx(
                            b,
                            [0.0 + i as f32 * 0.18, -0.32 + j as f32 * 0.32, 0.542],
                            [0.06, 0.1, 0.003],
                            0xb88a3aff,
                            Mat::Cloth,
                        );
                    }
                }
            }
            for y in [-0.5f32, 0.5] {
                bx(
                    b,
                    [0.18, y, 0.43],
                    [0.36, 0.02, 0.11],
                    0x5a1a18ff,
                    Mat::Cloth,
                );
            }
            // a fur thrown over the foot
            bx(
                b,
                [0.48, 0.0, 0.55],
                [0.12, 0.5, 0.03],
                0x5a4030ff,
                Mat::Hair,
            );
            bx(
                b,
                [0.62, 0.0, 0.48],
                [0.02, 0.48, 0.08],
                0x4a3424ff,
                Mat::Hair,
            );
        }
        P_WASHSTAND => {
            // a washstand: a basin and its ewer, a towel on the rail, a
            // looking-glass over it on the wall
            bx(b, [0.0, 0.0, 0.76], [0.22, 0.3, 0.025], OAK, Mat::Wood);
            for (x, y) in [
                (0.18f32, 0.26f32),
                (-0.18, 0.26),
                (0.18, -0.26),
                (-0.18, -0.26),
            ] {
                pr(p, [x, y, 0.0], [x, y, 0.74], 0.022, 0.02, OAK_DK, Mat::Wood);
            }
            bx(b, [0.0, 0.0, 0.2], [0.18, 0.26, 0.012], OAK, Mat::Wood);
            vessel(
                p,
                [0.0, -0.05, 0.785],
                &[(0.0, 0.06), (0.05, 0.13), (0.07, 0.14)],
                IVORY,
                Mat::Bone,
            );
            disc(b, [0.0, -0.05, 0.85], 0.11, 0.004, 0x5a7a8aff, Mat::Metal);
            vessel(
                p,
                [-0.02, 0.18, 0.785],
                &[(0.0, 0.04), (0.1, 0.07), (0.2, 0.04), (0.26, 0.055)],
                IVORY,
                Mat::Bone,
            );
            pr(
                p,
                [0.02, 0.22, 1.02],
                [0.08, 0.24, 1.04],
                0.015,
                0.008,
                IVORY,
                Mat::Bone,
            );
            // the towel
            pr(
                p,
                [0.22, -0.26, 0.6],
                [0.22, 0.26, 0.6],
                0.01,
                0.01,
                OAK_DK,
                Mat::Wood,
            );
            bx(
                b,
                [0.23, 0.05, 0.5],
                [0.01, 0.14, 0.1],
                0xe8e0d0ff,
                Mat::Cloth,
            );
            bx(
                b,
                [0.235, 0.05, 0.44],
                [0.005, 0.14, 0.01],
                0x8a2a20ff,
                Mat::Cloth,
            );
            // the glass
            bx(
                b,
                [WALL + 0.03, 0.0, 1.35],
                [0.02, 0.2, 0.26],
                GILT,
                Mat::Metal,
            );
            bx(
                b,
                [WALL + 0.045, 0.0, 1.35],
                [0.01, 0.16, 0.22],
                0x8a9aa8ff,
                Mat::Metal,
            );
            bx(
                b,
                [WALL + 0.05, 0.06, 1.42],
                [0.006, 0.03, 0.08],
                0xd8e0e8ff,
                Mat::Glow,
            );
        }
        P_ROSES => {
            // a rose bush on a little trellis: dark leaves, red blooms
            for k in 0..4 {
                let y = -0.3 + k as f32 * 0.2;
                pr(
                    p,
                    [-0.2, y, 0.0],
                    [-0.2, y, 1.1],
                    0.012,
                    0.012,
                    OAK_LT,
                    Mat::Wood,
                );
            }
            for z in [0.4f32, 0.75, 1.05] {
                pr(
                    p,
                    [-0.2, -0.35, z],
                    [-0.2, 0.35, z],
                    0.01,
                    0.01,
                    OAK_LT,
                    Mat::Wood,
                );
            }
            for k in 0..14 {
                let a = k as f32 * 2.4;
                let r = 0.1 + hsh(k, 401) * 0.2;
                let c = [
                    -0.05 + a.cos() * r * 0.6,
                    a.sin() * r * 1.4,
                    0.25 + hsh(k, 402) * 0.75,
                ];
                p.push(Prim {
                    a: c,
                    b: c,
                    ra: 0.11,
                    rb: 0.11,
                    color: [0x2a4a24ff, 0x1e3a1cff, 0x3a5a2aff][k % 3],
                    mat: Mat::Foliage,
                    vol: Some(([-0.05, 0.0, 0.6], 0.45)),
                });
            }
            for k in 0..12 {
                let a = k as f32 * 2.1 + 0.5;
                let r = 0.15 + hsh(k, 403) * 0.15;
                ball(
                    p,
                    [
                        0.02 + a.cos() * r * 0.5,
                        a.sin() * r * 1.5,
                        0.3 + hsh(k, 404) * 0.75,
                    ],
                    0.04,
                    [0xb81a2aff, 0xd83a4aff, 0x8a1020ff][k % 3],
                    Mat::Detail,
                );
            }
        }
        P_CABBAGES | P_PUMPKINS => {
            // a raised bed boarded round, dark earth, in rows
            bx(
                b,
                [0.0, 0.0, 0.08],
                [0.62, 0.62, 0.08],
                0x2a1e14ff,
                Mat::Matte,
            );
            for s in [-1.0f32, 1.0] {
                bx(b, [s * 0.62, 0.0, 0.1], [0.025, 0.64, 0.1], OAK, Mat::Wood);
                bx(b, [0.0, s * 0.62, 0.1], [0.64, 0.025, 0.1], OAK, Mat::Wood);
            }
            if kind == P_CABBAGES {
                for i in 0..3 {
                    for j in 0..3 {
                        let c = [-0.38 + i as f32 * 0.38, -0.38 + j as f32 * 0.38, 0.22];
                        let s = 0.9 + hsh(i * 3 + j, 410) * 0.2;
                        ball(p, c, 0.13 * s, 0x5a8a44ff, Mat::Leaf);
                        ball(
                            p,
                            [c[0], c[1], c[2] + 0.04],
                            0.09 * s,
                            0x9ac070ff,
                            Mat::Leaf,
                        );
                        for k in 0..4 {
                            let a = k as f32 * PI / 2.0 + 0.4;
                            pr(
                                p,
                                [c[0], c[1], c[2] - 0.02],
                                [
                                    c[0] + a.cos() * 0.17 * s,
                                    c[1] + a.sin() * 0.17 * s,
                                    c[2] - 0.06,
                                ],
                                0.06,
                                0.02,
                                0x3a6a34ff,
                                Mat::Leaf,
                            );
                        }
                    }
                }
            } else {
                // pumpkins among their broad leaves, and a row of leeks
                for (k, (x, y, r)) in [
                    (-0.3f32, -0.3f32, 0.16f32),
                    (0.25, -0.15, 0.13),
                    (-0.1, 0.25, 0.14),
                ]
                .iter()
                .enumerate()
                {
                    for m in 0..6 {
                        let a = m as f32 / 6.0 * TAU;
                        pr(
                            p,
                            [x + a.cos() * r * 0.3, y + a.sin() * r * 0.3, 0.16 + r],
                            [
                                x + a.cos() * r * 0.45,
                                y + a.sin() * r * 0.45,
                                0.16 + r * 0.5,
                            ],
                            r * 0.55,
                            r * 0.5,
                            if m % 2 == 0 { 0xd8782aff } else { 0xc0621eff },
                            Mat::Matte,
                        );
                    }
                    pr(
                        p,
                        [*x, *y, 0.16 + r * 1.6],
                        [x + 0.02, *y, 0.2 + r * 1.9],
                        0.02,
                        0.015,
                        0x5a6a2aff,
                        Mat::Wood,
                    );
                    for m in 0..3 {
                        let a = m as f32 * 2.1 + k as f32;
                        ball(
                            p,
                            [x + a.cos() * 0.22, y + a.sin() * 0.22, 0.2],
                            0.1,
                            0x3a6a2aff,
                            Mat::Leaf,
                        );
                    }
                }
                for k in 0..5 {
                    let y = -0.45 + k as f32 * 0.22;
                    pr(
                        p,
                        [0.45, y, 0.16],
                        [0.45, y, 0.36],
                        0.03,
                        0.025,
                        0xe0e8d0ff,
                        Mat::Matte,
                    );
                    for s in [-1.0f32, 1.0] {
                        pr(
                            p,
                            [0.45, y, 0.34],
                            [0.45 + s * 0.06, y + s * 0.04, 0.6],
                            0.02,
                            0.008,
                            0x4a7a4aff,
                            Mat::Leaf,
                        );
                    }
                }
            }
        }
        P_BEEHIVE => {
            // a straw skep on a stand, bees about its door
            for (x, y) in [(0.2f32, 0.2f32), (-0.2, 0.2), (0.2, -0.2), (-0.2, -0.2)] {
                pr(
                    p,
                    [x, y, 0.0],
                    [x, y, 0.36],
                    0.025,
                    0.025,
                    OAK_DK,
                    Mat::Wood,
                );
            }
            bx(b, [0.0, 0.0, 0.38], [0.27, 0.27, 0.025], OAK, Mat::Wood);
            for k in 0..7 {
                let f = k as f32 / 7.0;
                let r = 0.22 * (1.0 - f * f).sqrt().max(0.2);
                let z = 0.44 + k as f32 * 0.065;
                for m in 0..10 {
                    let a0 = m as f32 / 10.0 * TAU;
                    let a1 = (m + 1) as f32 / 10.0 * TAU;
                    pr(
                        p,
                        [a0.cos() * r, a0.sin() * r, z],
                        [a1.cos() * r, a1.sin() * r, z],
                        0.04,
                        0.04,
                        if k % 2 == 0 { 0xc89a3aff } else { 0xa87a2aff },
                        Mat::Hair,
                    );
                }
            }
            bx(b, [0.21, 0.0, 0.47], [0.02, 0.05, 0.03], SOOT, Mat::Matte);
            for k in 0..6 {
                ball(
                    p,
                    [
                        0.3 + hsh(k, 420) * 0.25,
                        (hsh(k, 421) - 0.5) * 0.5,
                        0.45 + hsh(k, 422) * 0.4,
                    ],
                    0.012,
                    0x2a2010ff,
                    Mat::Detail,
                );
            }
        }
        P_BENCH => {
            // a garden bench of weathered slats, a high back
            let wood = 0x7a6a52ff;
            let wood_dk = 0x4a3e30ff;
            for y in [-0.55f32, 0.55] {
                bx(b, [0.0, y, 0.22], [0.2, 0.03, 0.22], wood_dk, Mat::Wood);
                bx(b, [-0.18, y, 0.62], [0.03, 0.03, 0.4], wood_dk, Mat::Wood);
                bx(b, [0.02, y, 0.62], [0.2, 0.03, 0.025], wood_dk, Mat::Wood);
            }
            for k in 0..3 {
                bx(
                    b,
                    [0.12 - k as f32 * 0.12, 0.0, 0.45],
                    [0.05, 0.58, 0.018],
                    wood,
                    Mat::Wood,
                );
            }
            for k in 0..3 {
                bx(
                    b,
                    [-0.18, 0.0, 0.62 + k as f32 * 0.14],
                    [0.015, 0.56, 0.045],
                    wood,
                    Mat::Wood,
                );
            }
        }
        P_WOODPILE => {
            // split logs stacked between two stakes against the wall, a
            // chopping block with the axe in it
            for y in [-0.5f32, 0.5] {
                pr(
                    p,
                    [-0.3, y, 0.0],
                    [-0.3, y, 1.05],
                    0.03,
                    0.03,
                    OAK_DK,
                    Mat::Wood,
                );
            }
            let mut k = 0;
            for row in 0..5 {
                let n = 6 - (row % 2);
                for i in 0..n {
                    let y = -0.42 + i as f32 * 0.17 + (row % 2) as f32 * 0.085;
                    let z = 0.07 + row as f32 * 0.13;
                    log(p, [-0.48, y, z], [-0.12, y, z], 0.065, k);
                    k += 1;
                }
            }
            // a little roof of shingles
            for s in [-1.0f32, 1.0] {
                byaw(
                    b,
                    [-0.3, s * 0.3, 1.12],
                    [0.24, 0.3, 0.02],
                    0.0,
                    0x4a3a2cff,
                    Mat::Wood,
                );
            }
            pr(
                p,
                [0.25, 0.0, 0.0],
                [0.25, 0.0, 0.34],
                0.16,
                0.15,
                0x5a4028ff,
                Mat::Wood,
            );
            pr(
                p,
                [0.25, 0.0, 0.34],
                [0.25, 0.0, 0.36],
                0.15,
                0.15,
                0xb89464ff,
                Mat::Matte,
            );
            bx(
                b,
                [0.28, 0.0, 0.39],
                [0.07, 0.012, 0.05],
                0xa8acb4ff,
                Mat::Metal,
            );
            pr(
                p,
                [0.32, 0.0, 0.4],
                [0.5, 0.06, 0.62],
                0.018,
                0.016,
                OAK_LT,
                Mat::Wood,
            );
        }
        _ => return false,
    }
    true
}
