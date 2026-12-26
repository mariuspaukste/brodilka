//! China's scenery (`world/china.rs`), in two sheets of its own, baked when
//! first wanted: the small things in frames as the other props' are, and the
//! great ones (a junk under sail, a memorial arch, a dragon kiln) in frames
//! twice the size. In tiles, facing +x.
use super::*;
use crate::render::h2;
use std::f32::consts::TAU;

// the small sheet
pub const C_WILLOW: usize = 0; // 2
pub const C_CLOUDPINE: usize = 2;
pub const C_MAPLE: usize = 3;
pub const C_LOTUS: usize = 4;
pub const C_SCHOLAR: usize = 5; // a scholar's rock
pub const C_TEA: usize = 6;
pub const C_PADDY: usize = 7; // flooded, green, ripe
pub const C_PORCELAIN: usize = 10; // crated for the road
pub const C_VASE: usize = 11;
pub const C_SILK: usize = 12; // red, blue, on the racks
pub const C_DING: usize = 14;
pub const C_BELL: usize = 15;
pub const C_DRUM: usize = 16;
pub const C_WARRIOR: usize = 17;
pub const C_STELE: usize = 18;
pub const C_SAMPAN: usize = 19;
pub const C_WHEEL: usize = 20; // 8 frames of its turning
pub const C_RAILING: usize = 28;
pub const C_LANTERNS: usize = 29;
pub const C_SEDAN: usize = 30;
pub const C_BUFFALO: usize = 31;
pub const C_STALL: usize = 32; // silks, fruit
pub const C_BANNER: usize = 34;
pub const C_CAMEL: usize = 35;
pub const C_STONELAMP: usize = 36;
pub const C_MOONGATE: usize = 37;
pub const C_BARRICADE: usize = 38;
pub const C_RELIEF: usize = 39;
pub const N_CHINA: usize = 40;
// the great sheet
pub const G_JUNK: usize = 0;
pub const G_PAIFANG: usize = 1;
pub const G_KILN: usize = 2;
pub const G_PAVILION: usize = 3;
pub const G_BUDDHA: usize = 4;
/// (Velaquara's, but it calls at Quanzhou)
pub const G_CARRACK: usize = 5;
pub const N_CHINA_GREAT: usize = 6;

const WOOD: u32 = 0x6a4428ff;
const WOOD_DK: u32 = 0x3e2616ff;
const RED: u32 = 0xa82a1cff;
const RED_LT: u32 = 0xd84a30ff;
const GOLD: u32 = 0xe0b040ff;
const TILE: u32 = 0x2e6a5aff;
const TILE_LT: u32 = 0x4a9078ff;
const STONE: u32 = 0xb4b0a4ff;
const STONE_DK: u32 = 0x807c74ff;
const BRONZE: u32 = 0x5a7a5aff;
const BRONZE_LT: u32 = 0x8aaa78ff;
const PORC: u32 = 0xeef2f8ff;
const COBALT: u32 = 0x2848a0ff;

pub(super) type P = Vec<Prim>;
pub(super) type B = Vec<BoxP>;
pub(super) fn pr(p: &mut P, a: V3, b: V3, ra: f32, rb: f32, color: u32, mat: Mat) {
    prim(p, a, b, ra, rb, color, mat);
}
pub(super) fn ball(p: &mut P, c: V3, r: f32, color: u32, mat: Mat) {
    pr(p, c, c, r, r, color, mat);
}
pub(super) fn bx(b: &mut B, c: V3, h: V3, yaw: f32, color: u32, mat: Mat) {
    b.push(BoxP {
        c,
        h,
        yaw,
        color,
        mat,
    });
}
pub(super) fn chain(p: &mut P, v: &[V3], r0: f32, r1: f32, color: u32, mat: Mat) {
    let n = (v.len() - 1).max(1) as f32;
    for (k, w) in v.windows(2).enumerate() {
        let r = |k: f32| r0 + (r1 - r0) * k / n;
        pr(p, w[0], w[1], r(k as f32), r(k as f32 + 1.0), color, mat);
    }
}
pub(super) fn arc(n: usize, f: impl Fn(f32) -> V3) -> Vec<V3> {
    (0..=n).map(|k| f(k as f32 / n as f32)).collect()
}
pub(super) fn ring(p: &mut P, c: V3, r: f32, th: f32, color: u32, mat: Mat) {
    let v = arc(24, |t| {
        [c[0] + (t * TAU).cos() * r, c[1] + (t * TAU).sin() * r, c[2]]
    });
    chain(p, &v, th, th, color, mat);
}
pub(super) fn cyl(p: &mut P, c: V3, r: f32, h: f32, color: u32, mat: Mat) {
    pr(p, c, [c[0], c[1], c[2] + h], r, r, color, mat);
}

/// Small prop `k` as a figure.
fn small(k: usize) -> (P, B) {
    let (mut p, mut b) = (vec![], vec![]);
    let (pp, bb) = (&mut p, &mut b);
    match k {
        0 | 1 => willow(pp, k),
        C_CLOUDPINE => cloud_pine(pp),
        C_MAPLE => maple(pp),
        C_LOTUS => lotus(pp),
        C_SCHOLAR => scholar_rock(pp, bb),
        C_TEA => tea(pp),
        7..=9 => paddy(pp, bb, k - C_PADDY),
        C_PORCELAIN => porcelain(pp, bb),
        C_VASE => {
            bx(
                bb,
                [0.0, 0.0, 0.05],
                [0.24, 0.24, 0.05],
                0.0,
                WOOD_DK,
                Mat::Wood,
            );
            vase(pp, [0.0, 0.0, 0.1], 1.0);
        }
        12 | 13 => silk(pp, k - C_SILK),
        C_DING => ding(pp),
        C_BELL => bell(pp, bb),
        C_DRUM => drum(pp),
        C_WARRIOR => warrior(pp, bb),
        C_STELE => stele(pp, bb),
        C_SAMPAN => sampan(pp),
        20..=27 => water_wheel(pp, bb, k - C_WHEEL),
        C_RAILING => railing(bb, pp),
        C_LANTERNS => lanterns(pp),
        C_SEDAN => sedan(pp, bb),
        C_BUFFALO => buffalo(pp),
        32 | 33 => stall(pp, bb, k - C_STALL),
        C_BANNER => banner(pp),
        C_CAMEL => camel(pp),
        C_STONELAMP => stone_lamp(pp, bb),
        C_BARRICADE => barricade(pp, bb),
        C_RELIEF => relief(pp, bb),
        _ => moon_gate(pp, bb),
    }
    (p, b)
}
fn great(k: usize) -> (P, B) {
    let (mut p, mut b) = (vec![], vec![]);
    match k {
        G_JUNK => junk(&mut p, &mut b),
        G_PAIFANG => paifang(&mut p, &mut b),
        G_KILN => kiln(&mut p, &mut b),
        G_PAVILION => pavilion(&mut p, &mut b),
        G_CARRACK => carrack(&mut p, &mut b),
        _ => buddha(&mut p, &mut b),
    }
    (p, b)
}
pub(super) fn sheet(
    n: usize,
    fw: usize,
    fh: usize,
    at: (f32, f32),
    f: fn(usize) -> (P, B),
) -> Sheet {
    Sheet::new(n, COLS.min(n), (fw, fh), at, f)
}

/// A sheet of pictures in the making: baked one at a time, so that coming
/// into a new land never holds the game up.
pub struct Sheet {
    n: usize,
    cols: usize,
    at: (f32, f32),
    f: fn(usize) -> (P, B),
    done: usize,
    pub atlas: Atlas,
}
impl Sheet {
    pub(super) fn new(
        n: usize,
        cols: usize,
        (fw, fh): (usize, usize),
        at: (f32, f32),
        f: fn(usize) -> (P, B),
    ) -> Sheet {
        let (w, h) = (fw * cols, fh * n.div_ceil(cols));
        let rgba = vec![0u8; w * h * 4];
        Sheet {
            n,
            cols,
            at,
            f,
            done: 0,
            atlas: Atlas { w, h, fw, fh, rgba },
        }
    }
    /// How many pictures there are still to bake.
    pub fn left(&self) -> usize {
        self.n - self.done
    }
    /// Bake the next one.
    pub fn step(&mut self) {
        if self.left() == 0 {
            return;
        }
        let k = self.done;
        let (prims, boxes) = (self.f)(k);
        let fig = Figure {
            prims,
            boxes,
            pitch: 0.0,
            roll: 0.0,
            lift: 0.0,
        };
        let a = &mut self.atlas;
        render_frame(
            1.0,
            self.at,
            fig,
            (1.0, 0.0),
            &mut a.rgba,
            a.w,
            (k % self.cols) * a.fw,
            (k / self.cols) * a.fh,
            a.fw,
            a.fh,
        );
        self.done += 1;
    }
    /// One picture of it by itself.
    pub(super) fn alone(
        k: usize,
        (fw, fh): (usize, usize),
        at: (f32, f32),
        f: fn(usize) -> (P, B),
    ) -> Atlas {
        let (prims, boxes) = f(k);
        let fig = Figure {
            prims,
            boxes,
            pitch: 0.0,
            roll: 0.0,
            lift: 0.0,
        };
        let mut rgba = vec![0u8; fw * fh * 4];
        render_frame(1.0, at, fig, (1.0, 0.0), &mut rgba, fw, 0, 0, fw, fh);
        Atlas {
            w: fw,
            h: fh,
            fw,
            fh,
            rgba,
        }
    }
    /// All of it, whatever is left baked at once.
    pub fn whole(mut self) -> Atlas {
        while self.left() > 0 {
            self.step();
        }
        self.atlas
    }
}
pub fn small_sheet() -> Sheet {
    sheet(N_CHINA, PROP_FW, PROP_FH, PROP_ANCHOR, small)
}
pub fn great_sheet() -> Sheet {
    sheet(N_CHINA_GREAT, GREAT_FW, GREAT_FH, CHINA_GREAT_ANCHOR, great)
}
/// the feet of the great ones: they are as wide as they are tall
pub const CHINA_GREAT_ANCHOR: (f32, f32) = (128.0, 188.0);

// ------------------------------------------------------------------ plants

fn willow(p: &mut P, v: usize) {
    let bark = 0x4e4030ff;
    let s = if v == 0 { 1.0f32 } else { -1.0 };
    chain(
        p,
        &[
            [0.0, 0.0, 0.0],
            [0.05 * s, 0.04, 0.5],
            [0.14 * s, -0.03, 1.0],
            [0.08 * s, 0.0, 1.5],
        ],
        0.17,
        0.1,
        bark,
        Mat::Wood,
    );
    let cols = [0x3a5a22ffu32, 0x5a7e30ff, 0x7ea044ff, 0xa4c060ff];
    for k in 0..34 {
        // a bough up and out, then its long hair falling to the water
        let a = k as f32 * 2.4;
        let r = 0.35 + 0.75 * h2(k, v as i32, 31);
        let top = 1.9 + 0.55 * h2(k, v as i32, 32);
        let (c, d) = (a.cos(), a.sin());
        if k % 4 == 0 {
            chain(
                p,
                &[
                    [0.08 * s, 0.0, 1.45],
                    [c * r * 0.5, d * r * 0.5, top],
                    [c * r, d * r, top - 0.05],
                ],
                0.05,
                0.02,
                bark,
                Mat::Wood,
            );
        }
        ball(
            p,
            [c * r * 0.7, d * r * 0.7, top + 0.05],
            0.2,
            cols[(k % 3) as usize],
            Mat::Leaf,
        );
        let low = 0.35 + 0.7 * h2(k, v as i32, 33);
        for q in 0..3 {
            let (ox, oy) = ((h2(k, q, 34) - 0.5) * 0.22, (h2(k, q, 35) - 0.5) * 0.22);
            let v = arc(5, |t| {
                [
                    c * r * (0.85 + 0.3 * (t * 2.0).min(1.0)) + ox,
                    d * r * (0.85 + 0.3 * (t * 2.0).min(1.0)) + oy,
                    top - (top - low) * t * t.sqrt(),
                ]
            });
            chain(p, &v, 0.05, 0.022, cols[((k + q) % 4) as usize], Mat::Leaf);
        }
    }
}

/// A pine of the Yellow Mountains: bent by the wind, its needles in flat
/// shelves of cloud.
fn cloud_pine(p: &mut P) {
    let bark = 0x5a4030ff;
    chain(
        p,
        &[
            [0.0, 0.0, 0.0],
            [-0.12, 0.0, 0.45],
            [0.06, 0.05, 0.95],
            [0.3, 0.0, 1.4],
            [0.24, -0.05, 1.95],
        ],
        0.13,
        0.05,
        bark,
        Mat::Wood,
    );
    let cols = [0x16301eff, 0x20442aff, 0x2e5a34ff, 0x4a7a44ff];
    for (n, (cx, cy, z, r)) in [
        (0.85f32, 0.1f32, 1.3f32, 0.5f32),
        (-0.45, -0.2, 1.1, 0.4),
        (0.0, 0.35, 1.7, 0.45),
        (0.55, -0.3, 1.95, 0.42),
        (0.2, 0.0, 2.3, 0.4),
    ]
    .into_iter()
    .enumerate()
    {
        chain(
            p,
            &[
                [0.12, 0.0, z - 0.3],
                [cx * 0.6, cy * 0.6, z - 0.1],
                [cx, cy, z],
            ],
            0.05,
            0.03,
            bark,
            Mat::Wood,
        );
        for k in 0..18 {
            let a = k as f32 * 2.4;
            let d = r * (k as f32 / 18.0).sqrt();
            ball(
                p,
                [cx + a.cos() * d, cy + a.sin() * d, z + 0.06 - d * 0.1],
                0.11,
                cols[(k + n) % 4],
                Mat::Leaf,
            );
        }
    }
}

fn maple(p: &mut P) {
    let bark = 0x4a3428ff;
    chain(
        p,
        &[[0.0; 3], [0.04, 0.0, 0.6], [-0.03, 0.02, 1.1]],
        0.12,
        0.08,
        bark,
        Mat::Wood,
    );
    let cols = [
        0x7a1810ffu32,
        0xa82a18ff,
        0xd04424ff,
        0xf07a34ff,
        0xf8a850ff,
    ];
    for k in 0..7 {
        let a = k as f32 * 0.898 * 1.1;
        let c = [
            a.cos() * 0.55 * (1.0 - k as f32 * 0.06),
            a.sin() * 0.55 * (1.0 - k as f32 * 0.06),
            1.25 + k as f32 * 0.16,
        ];
        pr(p, [-0.03, 0.02, 1.0], c, 0.05, 0.02, bark, Mat::Wood);
        trees::clump(p, c, 0.42, 46, 0.075, &cols, 900 + k * 7);
    }
}

fn lotus(p: &mut P) {
    let green = [0x2e6a3cffu32, 0x3e8048ff, 0x5a9a54ff];
    for k in 0..9 {
        let a = k as f32 * 2.4;
        let d = 0.12 + 0.19 * (k as f32).sqrt();
        let (x, y) = (a.cos() * d, a.sin() * d);
        let up = if k % 3 == 0 { 0.2 } else { 0.03 };
        if up > 0.1 {
            pr(
                p,
                [x, y, 0.0],
                [x, y, up],
                0.014,
                0.014,
                0x4a7a3aff,
                Mat::Matte,
            );
        }
        for q in 0..10 {
            let b = q as f32 * 0.628;
            let r = 0.15;
            pr(
                p,
                [x, y, up],
                [x + b.cos() * r, y + b.sin() * r, up + 0.02],
                0.03,
                0.035,
                green[k % 3],
                Mat::Matte,
            );
        }
    }
    for (x, y, z) in [
        (0.2f32, -0.2f32, 0.42f32),
        (-0.28, 0.12, 0.34),
        (0.05, 0.36, 0.5),
    ] {
        pr(
            p,
            [x, y, 0.0],
            [x, y, z],
            0.016,
            0.014,
            0x4a7a3aff,
            Mat::Matte,
        );
        for q in 0..8 {
            let b = q as f32 * 0.785;
            pr(
                p,
                [x, y, z],
                [x + b.cos() * 0.1, y + b.sin() * 0.1, z + 0.1],
                0.03,
                0.022,
                [0xf4a0b8ffu32, 0xffd0dcff][q % 2],
                Mat::Matte,
            );
        }
        ball(p, [x, y, z + 0.06], 0.035, 0xf0d060ff, Mat::Matte);
    }
}

fn scholar_rock(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.06],
        [0.42, 0.34, 0.06],
        0.0,
        STONE,
        Mat::Matte,
    );
    // a grey stone the lake has eaten full of holes: strands about gaps
    let cols = [0x6a7078ffu32, 0x8a9098ff, 0xa8aeb4ff];
    for k in 0..7 {
        let a = k as f32 * 0.9;
        let v = arc(9, |t| {
            let w = (t * 7.0 + a * 2.0).sin() * 0.16;
            let r = 0.26 * (1.0 - t * 0.35) + w * 0.5;
            [
                (a + t * 1.4).cos() * r + t * 0.14,
                (a + t * 1.4).sin() * r * 0.8,
                0.1 + t * (1.5 + 0.12 * (k % 3) as f32),
            ]
        });
        chain(p, &v, 0.12, 0.075, cols[k % 3], Mat::Matte);
    }
    ball(p, [0.14, 0.0, 1.62], 0.16, cols[2], Mat::Matte);
}

/// A clipped row of tea.
fn tea(p: &mut P) {
    let cols = [0x24502affu32, 0x34682fff, 0x4a8038ff, 0x78a848ff];
    for k in 0..80 {
        let x = (h2(k, 1, 51) - 0.5) * 1.4;
        let y = (h2(k, 2, 51) - 0.5) * 0.5;
        let z = 0.12 + 0.3 * (1.0 - (y * 2.6).powi(2)).max(0.0).sqrt() * h2(k, 3, 51).sqrt();
        ball(p, [x, y, z], 0.1, cols[(k % 3) as usize], Mat::Leaf);
        if k % 3 == 0 {
            ball(p, [x, y, z + 0.08], 0.035, cols[3], Mat::Leaf);
        }
    }
}

/// A square of rice field, brim to brim: flooded and new planted, green, ripe.
fn paddy(p: &mut P, b: &mut B, v: usize) {
    let water = [0x4a7088ff, 0x3e6a58ff, 0x6a6a34ff][v];
    bx(
        b,
        [0.0, 0.0, 0.015],
        [0.71, 0.71, 0.015],
        0.0,
        water,
        Mat::Matte,
    );
    for i in 0..8 {
        for j in 0..8 {
            let (x, y) = (-0.6 + i as f32 * 0.172, -0.6 + j as f32 * 0.172);
            let h = [0.1, 0.24, 0.3][v];
            for q in 0..[2, 4, 4][v] {
                let a = q as f32 * 1.57 + h2(i, j, 61) * 6.0;
                let c = match v {
                    0 => 0x8ac070ff,
                    1 => [0x4a9a3affu32, 0x70b84cff][(q % 2) as usize],
                    _ => [0xc89a34ffu32, 0xe8c460ff][(q % 2) as usize],
                };
                pr(
                    p,
                    [x, y, 0.02],
                    [x + a.cos() * 0.05, y + a.sin() * 0.05, h],
                    0.018,
                    0.014,
                    c,
                    Mat::Leaf,
                );
            }
        }
    }
}

// ------------------------------------------------------------- made things

/// A jar of blue and white, `s` its size.
fn vase(p: &mut P, at: V3, s: f32) {
    let r = |t: f32| {
        // foot, belly, neck, lip
        (0.1 + 0.2 * (t * 3.3).sin().max(0.0).powf(0.7) + if t > 0.9 { 0.03 } else { 0.0 }) * s
    };
    let n = 16;
    for k in 0..n {
        let t = k as f32 / n as f32;
        let z = at[2] + t * 0.95 * s;
        let blue = matches!(k, 1 | 5 | 10 | 14);
        cyl(
            p,
            [at[0], at[1], z],
            r(t),
            0.03 * s,
            if blue { COBALT } else { PORC },
            Mat::Metal,
        );
    }
    // a dragon going round it, or at least his coils
    for k in 0..16 {
        let a = k as f32 * 0.39;
        let t = 0.42 + 0.07 * (a * 3.0).sin();
        let q = r(t) * 1.0;
        ball(
            p,
            [
                at[0] + a.cos() * q,
                at[1] + a.sin() * q,
                at[2] + t * 0.95 * s + 0.01,
            ],
            0.034 * s,
            COBALT,
            Mat::Matte,
        );
    }
}

fn porcelain(p: &mut P, b: &mut B) {
    for (x, y, z) in [(-0.22f32, -0.2f32, 0.0f32), (0.26, 0.16, 0.0)] {
        bx(
            b,
            [x, y, z + 0.16],
            [0.24, 0.2, 0.16],
            0.1,
            0x9a7444ff,
            Mat::Wood,
        );
        for k in 0..9 {
            let a = k as f32 * 0.7;
            pr(
                p,
                [x + a.cos() * 0.14, y + a.sin() * 0.12, z + 0.32],
                [x + a.cos() * 0.22, y + a.sin() * 0.18, z + 0.4],
                0.02,
                0.012,
                0xd8b868ff,
                Mat::Matte,
            );
        }
        vase(p, [x - 0.07, y, z + 0.28], 0.36);
        vase(p, [x + 0.11, y + 0.03, z + 0.28], 0.3);
    }
    // bowls, one in another
    for k in 0..6 {
        let z = 0.03 + k as f32 * 0.045;
        ring(
            p,
            [-0.2, 0.34, z],
            0.1,
            0.026,
            [PORC, COBALT][k % 2],
            Mat::Metal,
        );
    }
}

fn silk(p: &mut P, v: usize) {
    for y in [-0.62f32, 0.62] {
        pr(
            p,
            [0.14, y, 0.0],
            [0.0, y, 1.7],
            0.035,
            0.03,
            WOOD,
            Mat::Wood,
        );
        pr(
            p,
            [-0.14, y, 0.0],
            [0.0, y, 1.7],
            0.035,
            0.03,
            WOOD,
            Mat::Wood,
        );
    }
    pr(
        p,
        [0.0, -0.75, 1.68],
        [0.0, 0.75, 1.68],
        0.03,
        0.03,
        WOOD,
        Mat::Wood,
    );
    let cols: [[u32; 2]; 3] = if v == 0 {
        [
            [0xb02430ff, 0xe05058ff],
            [0xd8a030ff, 0xf4d070ff],
            [0xa83a78ff, 0xe078b0ff],
        ]
    } else {
        [
            [0x2850a0ff, 0x5a88d8ff],
            [0xc8d4e8ff, 0xf4f8ffff],
            [0x2a8078ff, 0x60c0b0ff],
        ]
    };
    for (n, c) in cols.iter().enumerate() {
        // each length hanging in folds, stirred by the air
        let y0 = -0.52 + n as f32 * 0.36;
        for q in 0..8 {
            let y = y0 + q as f32 * 0.042;
            let sway = (q as f32 * 1.1 + n as f32).sin() * 0.05;
            let low = 0.28 + 0.1 * (n % 2) as f32;
            chain(
                p,
                &[
                    [0.0, y, 1.7],
                    [0.03 + sway, y, 1.1],
                    [0.08 + sway * 1.6, y, low],
                ],
                0.028,
                0.03,
                c[(q / 2) % 2],
                Mat::Matte,
            );
        }
    }
}

fn ding(p: &mut P) {
    for k in 0..3 {
        let a = k as f32 * 2.094 + 0.5;
        pr(
            p,
            [a.cos() * 0.3, a.sin() * 0.3, 0.0],
            [a.cos() * 0.24, a.sin() * 0.24, 0.45],
            0.06,
            0.08,
            BRONZE,
            Mat::Metal,
        );
    }
    for k in 0..7 {
        let t = k as f32 / 6.0;
        ring(
            p,
            [0.0, 0.0, 0.42 + t * 0.36],
            0.24 + 0.12 * (t * 1.9).sin(),
            0.05,
            if k == 4 { BRONZE_LT } else { BRONZE },
            Mat::Metal,
        );
    }
    cyl(p, [0.0, 0.0, 0.42], 0.24, 0.02, BRONZE, Mat::Metal);
    for s in [-1.0f32, 1.0] {
        let v = arc(6, |t| [0.0, s * (0.33 + (t * 3.14).sin() * 0.03), 0.8]);
        let _ = v;
        let h = arc(8, |t| {
            let a = t * 3.14;
            [a.cos() * 0.12, s * 0.35, 0.8 + a.sin() * 0.2]
        });
        chain(p, &h, 0.035, 0.035, BRONZE_LT, Mat::Metal);
    }
    // sand in it, and the incense burning
    cyl(p, [0.0, 0.0, 0.74], 0.28, 0.01, 0xb8a888ff, Mat::Matte);
    for k in 0..5 {
        let a = k as f32 * 1.257;
        let (x, y) = (a.cos() * 0.12, a.sin() * 0.12);
        pr(
            p,
            [x, y, 0.75],
            [x, y, 1.08],
            0.012,
            0.012,
            0xa83828ff,
            Mat::Matte,
        );
        ball(p, [x, y, 1.1], 0.022, 0xffa040ff, Mat::Glow);
    }
}

fn frame(p: &mut P, b: &mut B, h: f32, w: f32) {
    for y in [-w, w] {
        bx(
            b,
            [0.0, y, 0.07],
            [0.2, 0.12, 0.07],
            0.0,
            STONE_DK,
            Mat::Matte,
        );
        pr(p, [0.0, y, 0.1], [0.0, y, h], 0.065, 0.065, RED, Mat::Wood);
    }
    pr(
        p,
        [0.0, -w - 0.18, h],
        [0.0, w + 0.18, h],
        0.06,
        0.06,
        RED_LT,
        Mat::Wood,
    );
}
/// A small tiled roof along y, its eaves lifted.
fn eaves(p: &mut P, z: f32, w: f32, d: f32, th: f32) {
    let n = (w * 2.0 / 0.11) as i32;
    for k in 0..=n {
        let t = k as f32 / n as f32 * 2.0 - 1.0;
        let y = t * w;
        let lift = t.abs().powi(4) * 0.2;
        for s in [-1.0f32, 1.0] {
            chain(
                p,
                &[
                    [0.0, y * 0.94, z + 0.26 + lift * 0.4],
                    [s * d * 0.5, y * 0.97, z + 0.1 + lift * 0.7],
                    [s * d, y, z + lift],
                ],
                th,
                th * 0.9,
                if k % 2 == 0 { TILE } else { TILE_LT },
                Mat::Matte,
            );
        }
    }
    let ridge = arc(10, |t| {
        let t = t * 2.0 - 1.0;
        [0.0, t * w * 0.98, z + 0.32 + t.abs().powi(4) * 0.2]
    });
    chain(p, &ridge, 0.055, 0.055, 0x1e443aff, Mat::Matte);
    for t in [-1.0f32, 1.0] {
        ball(p, [0.0, t * w, z + 0.58], 0.07, GOLD, Mat::Metal);
    }
}

fn bell(p: &mut P, b: &mut B) {
    frame(p, b, 1.75, 0.62);
    eaves(p, 1.85, 0.95, 0.36, 0.05);
    for k in 0..9 {
        let t = k as f32 / 8.0;
        cyl(
            p,
            [0.0, 0.0, 0.62 + t * 0.78],
            0.4 - 0.16 * t * t - if k == 0 { -0.03 } else { 0.0 },
            0.06,
            if k % 3 == 0 { BRONZE_LT } else { BRONZE },
            Mat::Metal,
        );
    }
    pr(
        p,
        [0.0, 0.0, 1.4],
        [0.0, 0.0, 1.75],
        0.04,
        0.04,
        GOLD,
        Mat::Metal,
    );
    // the beam it is struck with
    pr(
        p,
        [0.5, 0.0, 0.8],
        [1.0, 0.0, 0.85],
        0.07,
        0.07,
        WOOD,
        Mat::Wood,
    );
}

fn drum(p: &mut P) {
    for (x, y) in [(-0.3f32, -0.3f32), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)] {
        pr(
            p,
            [x, y, 0.0],
            [x * 0.6, y * 0.6, 0.62],
            0.05,
            0.05,
            WOOD_DK,
            Mat::Wood,
        );
    }
    let c = 0.98;
    for k in 0..9 {
        let t = k as f32 / 8.0 * 2.0 - 1.0;
        let r = 0.42 + 0.08 * (1.0 - t * t);
        pr(
            p,
            [t * 0.34, 0.0, c],
            [t * 0.34 + 0.04, 0.0, c],
            r,
            r,
            if k == 0 || k == 8 { 0xe8dcc0ff } else { RED },
            Mat::Matte,
        );
    }
    for s in [-0.3f32, 0.3] {
        for k in 0..18 {
            let a = k as f32 * 0.349;
            ball(
                p,
                [s, a.cos() * 0.46, c + a.sin() * 0.46],
                0.025,
                GOLD,
                Mat::Metal,
            );
        }
    }
}

fn warrior(p: &mut P, b: &mut B) {
    let clay = 0xa87c5cff;
    let dark = 0x7e583eff;
    let lt = 0xc89c78ff;
    bx(
        b,
        [0.0, 0.0, 0.05],
        [0.26, 0.26, 0.05],
        0.0,
        dark,
        Mat::Matte,
    );
    for y in [-0.11f32, 0.11] {
        pr(
            p,
            [0.0, y, 0.1],
            [0.0, y, 0.75],
            0.085,
            0.1,
            dark,
            Mat::Matte,
        );
        pr(
            p,
            [0.0, y, 0.12],
            [0.14, y, 0.12],
            0.07,
            0.05,
            dark,
            Mat::Matte,
        );
    }
    pr(
        p,
        [0.0, 0.0, 0.62],
        [0.0, 0.0, 0.9],
        0.26,
        0.22,
        clay,
        Mat::Matte,
    );
    pr(
        p,
        [0.0, 0.0, 0.9],
        [0.0, 0.0, 1.32],
        0.2,
        0.21,
        clay,
        Mat::Matte,
    );
    // the scales of his armour
    for r in 0..5 {
        for k in 0..12 {
            let a = k as f32 * 0.5236 + r as f32 * 0.26;
            ball(
                p,
                [a.cos() * 0.215, a.sin() * 0.215, 0.84 + r as f32 * 0.1],
                0.05,
                if (k + r) % 2 == 0 { lt } else { clay },
                Mat::Matte,
            );
        }
    }
    for y in [-1.0f32, 1.0] {
        chain(
            p,
            &[
                [0.0, y * 0.22, 1.35],
                [0.02, y * 0.32, 1.05],
                [0.2, y * 0.22, 0.95],
            ],
            0.08,
            0.055,
            clay,
            Mat::Matte,
        );
    }
    pr(
        p,
        [0.0, 0.0, 1.35],
        [0.0, 0.0, 1.48],
        0.07,
        0.07,
        clay,
        Mat::Matte,
    );
    ball(p, [0.01, 0.0, 1.6], 0.135, lt, Mat::Matte);
    ball(p, [-0.02, 0.07, 1.77], 0.06, dark, Mat::Matte);
    pr(
        p,
        [0.13, -0.04, 1.56],
        [0.13, 0.04, 1.56],
        0.014,
        0.014,
        dark,
        Mat::Matte,
    );
    pr(
        p,
        [0.24, 0.2, 0.1],
        [0.24, 0.2, 1.75],
        0.02,
        0.02,
        WOOD,
        Mat::Wood,
    );
    pr(
        p,
        [0.24, 0.2, 1.75],
        [0.24, 0.2, 1.98],
        0.04,
        0.005,
        BRONZE_LT,
        Mat::Metal,
    );
}

/// The tortoise that carries a stone on its back, as it was told to.
fn stele(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.05],
        [0.62, 0.4, 0.05],
        0.0,
        STONE_DK,
        Mat::Matte,
    );
    for k in 0..5 {
        let t = k as f32 / 4.0;
        pr(
            p,
            [-0.34 + t * 0.6, 0.0, 0.22],
            [-0.28 + t * 0.6, 0.0, 0.24],
            0.2 + 0.1 * (t * 3.1).sin(),
            0.2 + 0.1 * (t * 3.1).sin(),
            STONE_DK,
            Mat::Matte,
        );
    }
    pr(
        p,
        [0.36, 0.0, 0.26],
        [0.64, 0.0, 0.42],
        0.1,
        0.12,
        STONE,
        Mat::Matte,
    );
    for (x, y) in [(0.3f32, 0.34f32), (0.3, -0.34), (-0.3, 0.34), (-0.3, -0.34)] {
        pr(
            p,
            [x, y * 0.7, 0.16],
            [x + 0.08, y, 0.12],
            0.09,
            0.07,
            STONE,
            Mat::Matte,
        );
    }
    bx(
        b,
        [-0.02, 0.0, 1.05],
        [0.09, 0.3, 0.62],
        0.0,
        STONE,
        Mat::Matte,
    );
    for k in 0..4 {
        for q in 0..6 {
            // the writing, which nobody has read for some time
            ball(
                p,
                [0.08, -0.18 + k as f32 * 0.12, 0.66 + q as f32 * 0.13],
                0.022,
                STONE_DK,
                Mat::Matte,
            );
        }
    }
    let top = arc(10, |t| {
        let a = t * 3.14;
        [-0.02, a.cos() * 0.28, 1.68 + a.sin() * 0.16]
    });
    chain(p, &top, 0.1, 0.1, STONE, Mat::Matte);
}

pub(super) fn hull(p: &mut P, l: f32, w: f32, h: f32, up: f32, color: u32, dark: u32) {
    let n = 7;
    for j in 0..n {
        let f = j as f32 / (n - 1) as f32;
        for s in [-1.0f32, 1.0] {
            let v = arc(14, |t| {
                let x = (t * 2.0 - 1.0) * l;
                let k = (1.0 - (t * 2.0 - 1.0).abs().powi(3) * 0.72) * w;
                let e = (t * 2.0 - 1.0).abs().powi(3) * up;
                [x, s * k * (0.35 + 0.65 * f.sqrt()), 0.02 + f * h + e]
            });
            chain(
                p,
                &v,
                h / n as f32 * 0.85,
                h / n as f32 * 0.85,
                if j % 2 == 0 { color } else { dark },
                Mat::Wood,
            );
        }
    }
}
pub(super) fn deck(p: &mut P, l: f32, w: f32, z: f32, up: f32, color: u32) {
    let n = (l * 2.0 / 0.09) as i32;
    for k in 1..n {
        let t = k as f32 / n as f32 * 2.0 - 1.0;
        let y = (1.0 - t.abs().powi(3) * 0.72) * w * 0.95;
        let z = z + t.abs().powi(3) * up;
        pr(
            p,
            [t * l, -y, z],
            [t * l, y, z],
            0.05,
            0.05,
            color,
            Mat::Wood,
        );
    }
}

fn sampan(p: &mut P) {
    hull(p, 1.15, 0.36, 0.26, 0.2, 0x7a5434ff, 0x5e3e26ff);
    deck(p, 1.1, 0.34, 0.14, 0.18, 0x94704aff);
    // the hooped mat over the middle
    for k in 0..9 {
        let x = -0.42 + k as f32 * 0.1;
        let v = arc(8, |t| {
            let a = t * 3.14;
            [x, a.cos() * 0.33, 0.24 + a.sin() * 0.44]
        });
        chain(
            p,
            &v,
            0.05,
            0.05,
            [0xb8985cff, 0xd0b478ff][k % 2],
            Mat::Matte,
        );
    }
    pr(
        p,
        [-0.95, 0.1, 0.35],
        [-1.5, 0.35, 0.0],
        0.025,
        0.03,
        WOOD,
        Mat::Wood,
    );
    pr(
        p,
        [0.8, 0.0, 0.3],
        [0.8, 0.0, 0.85],
        0.018,
        0.018,
        WOOD,
        Mat::Wood,
    );
    ball(p, [0.8, 0.0, 0.8], 0.09, RED_LT, Mat::Glow);
}

/// The wheel that lifts the stream to the fields, `f` of 8 round.
fn water_wheel(p: &mut P, b: &mut B, f: usize) {
    let c = [0.0f32, 0.0, 1.12];
    for y in [-0.36f32, 0.36] {
        pr(
            p,
            [-0.35, y, 0.0],
            [0.0, y, 1.14],
            0.05,
            0.05,
            WOOD_DK,
            Mat::Wood,
        );
        pr(
            p,
            [0.35, y, 0.0],
            [0.0, y, 1.14],
            0.05,
            0.05,
            WOOD_DK,
            Mat::Wood,
        );
    }
    pr(
        p,
        [0.0, -0.42, 1.12],
        [0.0, 0.42, 1.12],
        0.055,
        0.055,
        WOOD,
        Mat::Wood,
    );
    // (it has 16 paddles: a sixteenth of a turn brings it round to itself)
    let turn = f as f32 / 8.0 * TAU / 16.0;
    for y in [-0.18f32, 0.18] {
        for r in [1.02f32, 0.8] {
            let v = arc(32, |t| {
                [c[0] + (t * TAU).cos() * r, y, c[2] + (t * TAU).sin() * r]
            });
            chain(p, &v, 0.028, 0.028, 0x8a6440ff, Mat::Wood);
        }
    }
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU + turn;
        let q = |r: f32, y: f32| [a.cos() * r, y, c[2] + a.sin() * r];
        if k % 2 == 0 {
            pr(p, q(0.0, 0.0), q(0.95, 0.0), 0.022, 0.022, WOOD, Mat::Wood);
        }
        pr(
            p,
            q(0.98, -0.18),
            q(0.98, 0.18),
            0.05,
            0.05,
            0xa47c50ff,
            Mat::Wood,
        );
        if a.sin() > -0.4 && a.cos() > 0.0 {
            // what it carries up, and spills
            ball(p, q(1.06, 0.0), 0.05, 0x9cc8e0ff, Mat::Metal);
        }
    }
    bx(
        b,
        [-0.7, 0.32, 1.72],
        [0.55, 0.1, 0.04],
        0.0,
        WOOD,
        Mat::Wood,
    );
    bx(
        b,
        [-0.7, 0.32, 1.77],
        [0.52, 0.06, 0.02],
        0.0,
        0x6a9ab8ff,
        Mat::Metal,
    );
}

/// A length of white balustrade, along x at the tile's near edge.
fn railing(b: &mut B, p: &mut P) {
    for x in [-0.46f32, 0.46] {
        bx(
            b,
            [x, 0.42, 0.34],
            [0.06, 0.06, 0.34],
            0.0,
            0xd8d8d0ff,
            Mat::Matte,
        );
        ball(p, [x, 0.42, 0.74], 0.08, 0xe8e8e0ff, Mat::Matte);
    }
    bx(
        b,
        [0.0, 0.42, 0.5],
        [0.42, 0.035, 0.05],
        0.0,
        0xe8e8e0ff,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.42, 0.18],
        [0.42, 0.03, 0.14],
        0.0,
        0xc4c4bcff,
        Mat::Matte,
    );
}

fn lanterns(p: &mut P) {
    for y in [-0.95f32, 0.95] {
        pr(
            p,
            [0.0, y, 0.0],
            [0.0, y, 1.95],
            0.04,
            0.035,
            WOOD_DK,
            Mat::Wood,
        );
    }
    let sag = |t: f32| [0.0, -0.95 + 1.9 * t, 1.92 - 0.3 * (t * 3.14).sin()];
    chain(p, &arc(12, sag), 0.012, 0.012, WOOD_DK, Mat::Matte);
    for (k, t) in [0.14f32, 0.38, 0.62, 0.86].into_iter().enumerate() {
        let a = sag(t);
        let c = [a[0], a[1], a[2] - 0.2];
        for q in 0..5 {
            let f = q as f32 / 4.0 * 2.0 - 1.0;
            cyl(
                p,
                [c[0], c[1], c[2] + f * 0.1 - 0.01],
                0.135 * (1.0 - f * f * 0.35),
                0.02,
                [0xe83a24ff, 0xf0703cff][(k + q) % 2],
                Mat::Glow,
            );
        }
        pr(
            p,
            [c[0], c[1], c[2] - 0.13],
            [c[0], c[1], c[2] - 0.3],
            0.02,
            0.028,
            GOLD,
            Mat::Matte,
        );
    }
}

fn sedan(p: &mut P, b: &mut B) {
    for y in [-0.28f32, 0.28] {
        pr(
            p,
            [-1.1, y, 0.5],
            [1.1, y, 0.5],
            0.03,
            0.03,
            WOOD,
            Mat::Wood,
        );
    }
    bx(
        b,
        [0.0, 0.0, 0.55],
        [0.32, 0.25, 0.42],
        0.0,
        RED,
        Mat::Matte,
    );
    bx(
        b,
        [0.325, 0.0, 0.6],
        [0.01, 0.16, 0.3],
        0.0,
        GOLD,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.255, 0.68],
        [0.16, 0.01, 0.14],
        0.0,
        0x2a1410ff,
        Mat::Matte,
    );
    for k in 0..5 {
        let t = k as f32 / 4.0;
        bx(
            b,
            [0.0, 0.0, 0.99 + t * 0.2],
            [0.38 * (1.0 - t * 0.9), 0.31 * (1.0 - t * 0.9), 0.03],
            0.0,
            if k % 2 == 0 { 0x2a5a9aff } else { GOLD },
            Mat::Matte,
        );
    }
    ball(p, [0.0, 0.0, 1.26], 0.05, GOLD, Mat::Metal);
    for (x, y) in [(0.36f32, 0.3f32), (0.36, -0.3), (-0.36, 0.3), (-0.36, -0.3)] {
        pr(
            p,
            [x, y, 0.98],
            [x, y, 0.78],
            0.018,
            0.03,
            RED_LT,
            Mat::Matte,
        );
    }
}

fn buffalo(p: &mut P) {
    let (hide, dk, horn) = (0x5a5650ff, 0x3e3a36ff, 0x2a2622ff);
    pr(
        p,
        [-0.5, 0.0, 0.66],
        [0.38, 0.0, 0.7],
        0.3,
        0.31,
        hide,
        Mat::Matte,
    );
    ball(p, [0.0, 0.0, 0.52], 0.32, dk, Mat::Matte);
    for (x, y) in [
        (0.36f32, 0.17f32),
        (0.36, -0.17),
        (-0.5, 0.17),
        (-0.5, -0.17),
    ] {
        pr(p, [x, y, 0.5], [x, y, 0.06], 0.1, 0.07, dk, Mat::Matte);
    }
    pr(
        p,
        [0.5, 0.0, 0.78],
        [0.85, 0.0, 0.64],
        0.17,
        0.12,
        hide,
        Mat::Matte,
    );
    ball(p, [0.92, 0.0, 0.6], 0.1, dk, Mat::Matte);
    for s in [-1.0f32, 1.0] {
        let v = arc(8, |t| {
            [
                0.62 - t * 0.38,
                s * (0.12 + (t * 2.2).sin() * 0.38),
                0.86 + t * 0.24,
            ]
        });
        chain(p, &v, 0.055, 0.012, horn, Mat::Matte);
        pr(
            p,
            [0.6, s * 0.15, 0.76],
            [0.54, s * 0.32, 0.7],
            0.05,
            0.03,
            hide,
            Mat::Matte,
        );
        ball(p, [0.78, s * 0.1, 0.72], 0.022, 0x100c0aff, Mat::Metal);
    }
    pr(
        p,
        [-0.78, 0.0, 0.74],
        [-0.86, 0.05, 0.3],
        0.03,
        0.025,
        dk,
        Mat::Matte,
    );
    // the boy who minds it, asleep on its back under his hat
    pr(
        p,
        [-0.18, 0.0, 1.05],
        [0.12, 0.0, 1.08],
        0.11,
        0.1,
        0x3a5a8aff,
        Mat::Matte,
    );
    pr(
        p,
        [0.24, 0.0, 1.1],
        [0.24, 0.0, 1.26],
        0.24,
        0.02,
        0xd0b070ff,
        Mat::Matte,
    );
}

fn stall(p: &mut P, b: &mut B, v: usize) {
    bx(
        b,
        [0.0, 0.0, 0.42],
        [0.34, 0.72, 0.04],
        0.0,
        WOOD,
        Mat::Wood,
    );
    bx(
        b,
        [0.0, 0.0, 0.2],
        [0.3, 0.68, 0.2],
        0.0,
        WOOD_DK,
        Mat::Wood,
    );
    for (x, y) in [
        (0.34f32, 0.74f32),
        (0.34, -0.74),
        (-0.34, 0.74),
        (-0.34, -0.74),
    ] {
        let h = if x > 0.0 { 1.35 } else { 1.62 };
        pr(p, [x, y, 0.0], [x, y, h], 0.03, 0.03, WOOD, Mat::Wood);
    }
    let cloth = if v == 0 {
        [0x2a5a8affu32, 0xe8e0ccff]
    } else {
        [0xa83028ff, 0xe8c060ff]
    };
    for k in 0..16 {
        let y = -0.82 + k as f32 * 0.109;
        chain(
            p,
            &[
                [-0.42, y, 1.64],
                [0.0, y, 1.46],
                [0.48, y, 1.32],
                [0.52, y, 1.18],
            ],
            0.058,
            0.05,
            cloth[(k / 2) % 2],
            Mat::Matte,
        );
    }
    for k in 0..6 {
        let y = -0.58 + k as f32 * 0.23;
        if v == 0 {
            // bolts of silk, end on
            let c = [
                0xc03040ffu32,
                0xe0a838ff,
                0x3a8a6aff,
                0x7a4aa0ff,
                0xe88098ff,
                0x3a68b0ff,
            ][k];
            pr(
                p,
                [-0.22, y, 0.55],
                [0.26, y, 0.55],
                0.09,
                0.09,
                c,
                Mat::Matte,
            );
            if k < 5 {
                pr(
                    p,
                    [-0.2, y + 0.11, 0.7],
                    [0.2, y + 0.11, 0.7],
                    0.08,
                    0.08,
                    cloth[1],
                    Mat::Matte,
                );
            }
        } else {
            let c = [
                0xe87830ffu32,
                0xd03a30ff,
                0x8ab040ff,
                0xf0c848ff,
                0x9a3a6aff,
                0xe8a060ff,
            ][k];
            for q in 0..5 {
                let (x, dy) = (-0.16 + (q % 3) as f32 * 0.16, (q / 3) as f32 * 0.1 - 0.05);
                ball(
                    p,
                    [x, y + dy, 0.53 + (q / 3) as f32 * 0.03],
                    0.075,
                    c,
                    Mat::Matte,
                );
            }
        }
    }
}

/// Stakes lashed crosswise and an upturned cart, across a road that goes
/// along x, and the rebels' red rag over it.
fn barricade(p: &mut P, b: &mut B) {
    for k in 0..5 {
        let y = -0.8 + k as f32 * 0.4;
        let l = 0.95 + 0.12 * (k as f32 * 2.1).sin();
        for s in [-1.0f32, 1.0] {
            let tip = [s * 0.52, y + 0.05 * s, l];
            pr(p, [-s * 0.4, y, 0.0], tip, 0.055, 0.045, WOOD, Mat::Wood);
            // the sharpened end, white
            pr(
                p,
                tip,
                [s * 0.62, y + 0.06 * s, l + 0.2],
                0.045,
                0.008,
                0xd8b884ff,
                Mat::Wood,
            );
        }
        ball(p, [0.0, y, 0.48], 0.085, 0xb89c68ff, Mat::Matte);
    }
    pr(
        p,
        [0.0, -1.0, 0.5],
        [0.0, 1.0, 0.52],
        0.06,
        0.05,
        WOOD_DK,
        Mat::Wood,
    );
    // sacks and a crate at its foot
    for (x, y, z, c) in [
        (0.42f32, -0.55f32, 0.12f32, 0xa89468ffu32),
        (0.46, -0.2, 0.12, 0x9a8458ff),
        (0.44, -0.38, 0.32, 0xb4a078ff),
    ] {
        pr(
            p,
            [x, y - 0.1, z],
            [x, y + 0.1, z],
            0.13,
            0.12,
            c,
            Mat::Matte,
        );
    }
    bx(
        b,
        [0.46, 0.5, 0.17],
        [0.17, 0.2, 0.17],
        0.2,
        WOOD,
        Mat::Wood,
    );
    bx(
        b,
        [0.46, 0.5, 0.35],
        [0.19, 0.22, 0.015],
        0.2,
        WOOD_DK,
        Mat::Wood,
    );
    // the rag
    pr(
        p,
        [0.0, 0.86, 0.0],
        [0.05, 0.9, 2.3],
        0.04,
        0.028,
        WOOD_DK,
        Mat::Wood,
    );
    for k in 0..10 {
        let z = 2.22 - k as f32 * 0.07;
        let w = 0.75 - 0.35 * ((k * 5 % 7) as f32 / 7.0) * (k as f32 / 9.0);
        let v = arc(6, |t| {
            [
                0.05 + 0.07 * (t * 5.0 + k as f32 * 0.3).sin(),
                0.88 - t * w,
                z - 0.08 * t,
            ]
        });
        chain(
            p,
            &v,
            0.04,
            0.034,
            if k % 4 == 1 { RED_LT } else { RED },
            Mat::Matte,
        );
    }
}

/// Where a town's relief is given out: a cauldron on its fire, sacks of
/// corn, and an awning with the office's lantern.
fn relief(p: &mut P, b: &mut B) {
    for (x, y, h) in [
        (-0.6f32, -0.72f32, 1.75f32),
        (-0.6, 0.72, 1.75),
        (0.35, -0.72, 1.45),
        (0.35, 0.72, 1.45),
    ] {
        pr(p, [x, y, 0.0], [x, y, h], 0.035, 0.03, WOOD, Mat::Wood);
    }
    for k in 0..17 {
        let y = -0.84 + k as f32 * 0.105;
        let c = if (k / 2) % 2 == 0 {
            0xe4dcc4ff
        } else {
            0x3a6a58ff
        };
        chain(
            p,
            &[
                [-0.72, y, 1.76],
                [-0.1, y, 1.56],
                [0.44, y, 1.42],
                [0.48, y, 1.26],
            ],
            0.056,
            0.05,
            c,
            Mat::Matte,
        );
    }
    // the sacks, one of them open
    for (x, y, z) in [
        (-0.42f32, -0.48f32, 0.0f32),
        (-0.42, -0.12, 0.0),
        (-0.44, -0.3, 0.34),
        (-0.1, -0.5, 0.0),
    ] {
        pr(
            p,
            [x, y, z + 0.14],
            [x, y, z + 0.28],
            0.17,
            0.13,
            0xb8a274ff,
            Mat::Matte,
        );
        ball(p, [x, y, z + 0.43], 0.05, 0x8a7448ff, Mat::Matte);
    }
    pr(
        p,
        [0.2, -0.42, 0.12],
        [0.2, -0.42, 0.24],
        0.17,
        0.16,
        0xa89264ff,
        Mat::Matte,
    );
    for k in 0..12 {
        let a = k as f32 * 2.4;
        let d = 0.12 * (k as f32 / 12.0).sqrt();
        ball(
            p,
            [0.2 + a.cos() * d, -0.42 + a.sin() * d, 0.4],
            0.035,
            [0xe8c060ffu32, 0xf4d888ff][k % 2],
            Mat::Matte,
        );
    }
    // the cauldron of gruel, on three stones over the embers
    let (cx, cy) = (0.18f32, 0.32f32);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + 0.4;
        ball(
            p,
            [cx + a.cos() * 0.2, cy + a.sin() * 0.2, 0.08],
            0.09,
            STONE_DK,
            Mat::Stone,
        );
    }
    for k in 0..5 {
        let a = k as f32 * 1.3;
        ball(
            p,
            [cx + a.cos() * 0.1, cy + a.sin() * 0.1, 0.06],
            0.05,
            [0xff7a28ffu32, 0xffb040ff][k % 2],
            Mat::Glow,
        );
    }
    pr(
        p,
        [cx, cy, 0.3],
        [cx, cy, 0.42],
        0.2,
        0.25,
        0x34343aff,
        Mat::Metal,
    );
    ring(p, [cx, cy, 0.56], 0.24, 0.03, 0x4a4a52ff, Mat::Metal);
    pr(
        p,
        [cx, cy, 0.52],
        [cx, cy, 0.545],
        0.19,
        0.19,
        0xe8dcb8ff,
        Mat::Matte,
    );
    pr(
        p,
        [cx, cy + 0.06, 0.5],
        [cx + 0.14, cy + 0.26, 0.98],
        0.02,
        0.016,
        WOOD,
        Mat::Wood,
    );
    // the lantern of the office
    pr(
        p,
        [0.4, 0.72, 1.3],
        [0.4, 0.72, 1.18],
        0.012,
        0.012,
        WOOD_DK,
        Mat::Wood,
    );
    pr(
        p,
        [0.4, 0.72, 1.0],
        [0.4, 0.72, 1.1],
        0.1,
        0.1,
        0xf0583aff,
        Mat::Glow,
    );
    bx(
        b,
        [0.4, 0.72, 0.89],
        [0.06, 0.06, 0.012],
        0.0,
        GOLD,
        Mat::Metal,
    );
}

fn banner(p: &mut P) {
    pr(
        p,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 2.7],
        0.045,
        0.03,
        WOOD_DK,
        Mat::Wood,
    );
    pr(
        p,
        [0.0, -0.05, 2.55],
        [0.0, 0.42, 2.55],
        0.022,
        0.022,
        WOOD,
        Mat::Wood,
    );
    for k in 0..9 {
        let y = 0.05 + k as f32 * 0.045;
        let s = (k as f32 * 0.8).sin() * 0.03;
        chain(
            p,
            &[[0.0, y, 2.54], [0.04 + s, y, 1.8], [0.1 + s * 2.0, y, 1.0]],
            0.03,
            0.028,
            if k == 0 || k == 8 { GOLD } else { RED },
            Mat::Matte,
        );
    }
    for z in [2.2f32, 1.8, 1.4] {
        // three words, whichever they are
        for (dy, dz) in [
            (-0.08f32, 0.0f32),
            (0.0, 0.08),
            (0.08, 0.0),
            (0.0, -0.08),
            (0.0, 0.0),
        ] {
            ball(
                p,
                [0.1 + (2.2 - z) * 0.04, 0.23 + dy, z + dz],
                0.03,
                0xf4e8c8ff,
                Mat::Matte,
            );
        }
    }
    ball(p, [0.0, 0.0, 2.75], 0.06, GOLD, Mat::Metal);
}

/// A camel couched under its load, off the western road.
fn camel(p: &mut P) {
    let (fur, dk) = (0xb08850ff, 0x84602eff);
    pr(
        p,
        [-0.5, 0.0, 0.42],
        [0.35, 0.0, 0.46],
        0.3,
        0.28,
        fur,
        Mat::Matte,
    );
    for x in [-0.32f32, 0.14] {
        pr(
            p,
            [x, 0.0, 0.62],
            [x - 0.02, 0.0, 0.98],
            0.17,
            0.08,
            dk,
            Mat::Matte,
        );
    }
    for (x, y) in [
        (0.3f32, 0.24f32),
        (0.3, -0.24),
        (-0.45, 0.28),
        (-0.45, -0.28),
    ] {
        pr(
            p,
            [x - 0.2, y, 0.1],
            [x + 0.22, y, 0.1],
            0.09,
            0.07,
            dk,
            Mat::Matte,
        );
    }
    chain(
        p,
        &[
            [0.42, 0.0, 0.5],
            [0.72, 0.0, 0.52],
            [0.86, 0.0, 0.85],
            [0.84, 0.0, 1.12],
        ],
        0.16,
        0.09,
        fur,
        Mat::Matte,
    );
    pr(
        p,
        [0.84, 0.0, 1.16],
        [1.08, 0.0, 1.08],
        0.1,
        0.065,
        fur,
        Mat::Matte,
    );
    for s in [-1.0f32, 1.0] {
        ball(p, [0.92, s * 0.08, 1.2], 0.02, 0x100c0aff, Mat::Metal);
        // its load, roped on
        pr(
            p,
            [-0.34, s * 0.36, 0.56],
            [0.16, s * 0.36, 0.56],
            0.17,
            0.17,
            0xa83a30ff,
            Mat::Matte,
        );
        pr(
            p,
            [-0.24, s * 0.38, 0.8],
            [0.06, s * 0.38, 0.8],
            0.11,
            0.11,
            0x3a6a9aff,
            Mat::Matte,
        );
        for x in [-0.22f32, 0.04] {
            pr(
                p,
                [x, s * 0.54, 0.6],
                [x, s * 0.1, 0.94],
                0.018,
                0.018,
                0xe0c890ff,
                Mat::Matte,
            );
        }
    }
    pr(
        p,
        [-0.09, -0.2, 0.86],
        [-0.09, 0.2, 0.86],
        0.12,
        0.12,
        GOLD,
        Mat::Matte,
    );
}

fn stone_lamp(p: &mut P, b: &mut B) {
    bx(
        b,
        [0.0, 0.0, 0.05],
        [0.22, 0.22, 0.05],
        0.0,
        STONE_DK,
        Mat::Matte,
    );
    cyl(p, [0.0, 0.0, 0.1], 0.09, 0.55, STONE, Mat::Matte);
    bx(
        b,
        [0.0, 0.0, 0.7],
        [0.19, 0.19, 0.04],
        0.0,
        STONE,
        Mat::Matte,
    );
    bx(
        b,
        [0.0, 0.0, 0.88],
        [0.12, 0.12, 0.14],
        0.0,
        0xffd890ff,
        Mat::Glow,
    );
    for (x, y) in [
        (0.14f32, 0.14f32),
        (0.14, -0.14),
        (-0.14, 0.14),
        (-0.14, -0.14),
    ] {
        cyl(p, [x, y, 0.74], 0.03, 0.28, STONE, Mat::Matte);
    }
    for k in 0..4 {
        let t = k as f32 / 3.0;
        bx(
            b,
            [0.0, 0.0, 1.06 + t * 0.14],
            [0.28 * (1.0 - t * 0.75), 0.28 * (1.0 - t * 0.75), 0.03],
            0.0,
            [STONE_DK, STONE][k % 2],
            Mat::Matte,
        );
    }
    ball(p, [0.0, 0.0, 1.27], 0.05, STONE, Mat::Matte);
}

/// A round door in a white garden wall.
fn moon_gate(p: &mut P, b: &mut B) {
    let (r, w, h, cz) = (0.78f32, 1.3f32, 2.0f32, 0.86f32);
    let n = 26;
    for k in 0..n {
        // the wall in upright strips, with the round left out of them
        let y = (k as f32 + 0.5) / n as f32 * 2.0 * w - w;
        let half = (r * r - y * y).max(0.0).sqrt();
        let hw = w / n as f32;
        let mut strip = |z0: f32, z1: f32| {
            if z1 > z0 + 0.01 {
                bx(
                    b,
                    [0.0, y, (z0 + z1) / 2.0],
                    [0.1, hw, (z1 - z0) / 2.0],
                    0.0,
                    0xe8e8e2ff,
                    Mat::Matte,
                );
            }
        };
        if half <= 0.0 {
            strip(0.0, h);
        } else {
            strip(0.0, cz - half);
            strip(cz + half, h);
        }
    }
    let v = arc(34, |t| {
        [0.06, (t * TAU).cos() * r, cz + (t * TAU).sin() * r]
    });
    chain(p, &v, 0.05, 0.05, 0x5a6068ff, Mat::Matte);
    // tiles along the top
    for k in 0..24 {
        let y = -w + (k as f32 + 0.5) * w / 12.0;
        for s in [-1.0f32, 1.0] {
            pr(
                p,
                [0.0, y, h + 0.16],
                [s * 0.22, y, h + 0.02],
                0.05,
                0.05,
                [0x34383eff, 0x4a4e56ff][k % 2],
                Mat::Matte,
            );
        }
    }
    pr(
        p,
        [0.0, -w, h + 0.2],
        [0.0, w, h + 0.2],
        0.05,
        0.05,
        0x24282cff,
        Mat::Matte,
    );
}

// --------------------------------------------------------- the great ones

fn junk(p: &mut P, b: &mut B) {
    hull(p, 2.5, 0.78, 0.8, 0.55, 0x7a4a2cff, 0x5a3420ff);
    deck(p, 2.4, 0.74, 0.62, 0.5, 0xa07a4cff);
    // the high stern, its gallery, and the eye at the bow
    bx(b, [-1.95, 0.0, 1.2], [0.42, 0.5, 0.36], 0.0, RED, Mat::Wood);
    bx(
        b,
        [-1.95, 0.0, 1.6],
        [0.52, 0.58, 0.05],
        0.0,
        WOOD_DK,
        Mat::Wood,
    );
    for y in [-0.54f32, 0.54] {
        for k in 0..5 {
            let x = -2.4 + k as f32 * 0.22;
            pr(p, [x, y, 1.62], [x, y, 1.86], 0.022, 0.022, GOLD, Mat::Wood);
        }
        pr(
            p,
            [-2.42, y, 1.88],
            [-1.5, y, 1.88],
            0.028,
            0.028,
            GOLD,
            Mat::Wood,
        );
    }
    for s in [-1.0f32, 1.0] {
        ball(p, [1.98, s * 0.5, 0.86], 0.15, 0xf4f0e0ff, Mat::Matte);
        ball(p, [2.03, s * 0.58, 0.87], 0.085, 0x181410ff, Mat::Matte);
    }
    // three masts, their sails of matting stiffened with battens
    for (x, h, w, lean) in [
        (1.35f32, 2.9f32, 0.66f32, 0.18f32),
        (-0.1, 3.9, 0.98, 0.0),
        (-1.55, 2.7, 0.56, -0.12),
    ] {
        pr(
            p,
            [x, 0.0, 0.6],
            [x + lean, 0.0, h],
            0.06,
            0.035,
            WOOD_DK,
            Mat::Wood,
        );
        let (z0, z1) = (1.35f32.min(h * 0.45), h - 0.15);
        let n = 8;
        for k in 0..n {
            let t = k as f32 / (n - 1) as f32;
            let z = z0 + (z1 - z0) * t;
            // (wide at the middle and fanned toward the peak)
            let half = w * (0.8 + 0.35 * (t * 2.6).sin());
            let bow = |u: f32| 0.16 * (1.0 - u * u) + 0.05;
            let tilt = 0.24 * t;
            let row = |u: f32, z: f32| {
                [
                    x + lean * t + u * half * 0.82 - 0.1,
                    bow(u) + u * half * 0.45,
                    z + u * tilt * half,
                ]
            };
            if k + 1 < n {
                let dz = (z1 - z0) / (n - 1) as f32;
                for q in 0..5 {
                    let zz = z + dz * (q as f32 + 0.5) / 5.0;
                    let v = arc(8, |s| row(s * 2.0 - 1.0, zz));
                    chain(
                        p,
                        &v,
                        0.05,
                        0.05,
                        [0xb0643cff, 0xc87c4cff][(k + q / 3) % 2],
                        Mat::Matte,
                    );
                }
            }
            let v = arc(8, |s| row(s * 2.0 - 1.0, z));
            chain(p, &v, 0.03, 0.03, 0x5a3820ff, Mat::Wood);
        }
        // a pennant
        for q in 0..4 {
            pr(
                p,
                [x + lean, 0.0, h + 0.02 - q as f32 * 0.04],
                [x + lean - 0.42, 0.05, h - 0.03 - q as f32 * 0.03],
                0.025,
                0.012,
                RED_LT,
                Mat::Matte,
            );
        }
    }
    for (x, y, c) in [
        (0.6f32, 0.25f32, 0x9a7444ffu32),
        (0.75, -0.2, 0x8a6234ff),
        (-0.9, 0.3, 0x9a7444ff),
    ] {
        bx(b, [x, y, 0.82], [0.18, 0.16, 0.16], 0.2, c, Mat::Wood);
    }
    pr(
        p,
        [-2.42, 0.0, 1.9],
        [-2.42, 0.0, 2.2],
        0.02,
        0.02,
        WOOD,
        Mat::Wood,
    );
    ball(p, [-2.42, 0.0, 2.1], 0.12, 0xf07038ff, Mat::Glow);
}

/// A ship of Velaquara: a white hull with a coral strake, blue and gold at
/// the stern, and big-bellied sails with the city's wave on them.
fn carrack(p: &mut P, b: &mut B) {
    const CORAL: u32 = 0xe8705cff;
    const SEA: u32 = 0x2a7a9cff;
    const SAIL: u32 = 0xf4ecd8ff;
    hull(p, 2.45, 0.8, 0.9, 0.62, 0xe6dcc8ff, 0x4a6a78ff);
    deck(p, 2.35, 0.76, 0.7, 0.56, 0xb08a58ff);
    // the coral strake, and a gilt line over it
    for s in [-1.0f32, 1.0] {
        for (dz, r, c) in [(0.0f32, 0.05f32, CORAL), (0.09, 0.022, GOLD)] {
            let v = arc(14, |t| {
                let u = t * 2.0 - 1.0;
                [
                    u * 2.4,
                    s * (1.0 - u.abs().powi(3) * 0.78) * 0.83,
                    0.72 + dz + u.abs().powi(3) * 0.6,
                ]
            });
            chain(p, &v, r, r, c, Mat::Wood);
        }
        // round ports along the side
        for k in 0..5 {
            let x = -1.1 + k as f32 * 0.52;
            let y = s * (0.8 - (x / 2.4f32).abs().powi(3) * 0.6);
            ball(p, [x, y, 0.55], 0.055, 0x1c2a34ff, Mat::Matte);
        }
    }
    // the stern castle: two decks of windows, and a rail
    bx(b, [-1.9, 0.0, 1.22], [0.46, 0.52, 0.4], 0.0, SEA, Mat::Wood);
    bx(
        b,
        [-1.9, 0.0, 1.66],
        [0.54, 0.6, 0.045],
        0.0,
        0xf0e4ccff,
        Mat::Wood,
    );
    bx(
        b,
        [-2.05, 0.0, 1.86],
        [0.3, 0.46, 0.18],
        0.0,
        0xe6dcc8ff,
        Mat::Wood,
    );
    bx(
        b,
        [-2.05, 0.0, 2.07],
        [0.38, 0.54, 0.035],
        0.0,
        CORAL,
        Mat::Wood,
    );
    for s in [-1.0f32, 1.0] {
        for k in 0..3 {
            let x = -2.2 + k as f32 * 0.3;
            ball(p, [x, s * 0.52, 1.26], 0.075, 0xf8d080ff, Mat::Glow);
            ring(p, [x, s * 0.53, 1.26], 0.02, 0.02, GOLD, Mat::Metal);
        }
        for k in 0..4 {
            let x = -1.62 + k as f32 * 0.09;
            pr(
                p,
                [x, s * 0.56, 1.7],
                [x, s * 0.56, 1.88],
                0.02,
                0.02,
                GOLD,
                Mat::Wood,
            );
        }
    }
    // the bowsprit, and a gilt dolphin under it
    pr(
        p,
        [2.1, 0.0, 1.25],
        [3.0, 0.0, 1.95],
        0.05,
        0.028,
        WOOD_DK,
        Mat::Wood,
    );
    let v = arc(8, |t| [2.3 + t * 0.45, 0.0, 1.12 + 0.22 * (t * 3.0).sin()]);
    chain(p, &v, 0.075, 0.03, GOLD, Mat::Metal);
    // two masts with square sails full of wind, and a lateen astern
    for (x, h, w, tiers) in [(1.05f32, 3.5f32, 0.92f32, 2usize), (-0.35, 4.1, 1.08, 2)] {
        pr(
            p,
            [x, 0.0, 0.7],
            [x, 0.0, h],
            0.065,
            0.035,
            WOOD_DK,
            Mat::Wood,
        );
        for q in 0..tiers {
            let (z0, z1) = if q == 0 {
                (1.35, 0.68 * h)
            } else {
                (0.71 * h, 0.95 * h)
            };
            let half = if q == 0 { w } else { w * 0.68 };
            let n = ((z1 - z0) / 0.075) as i32;
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let z = z0 + (z1 - z0) * t;
                let belly = 0.42 * (t * 3.14159).sin().powf(0.7) * (half / 1.0);
                let wide = half * (1.0 - 0.14 * t);
                let v = arc(9, |s| {
                    let u = s * 2.0 - 1.0;
                    [x + 0.06 + belly * (1.0 - u * u * 0.75), u * wide, z]
                });
                // (the wave: three crests across the great sails)
                for (i, sg) in v.windows(2).enumerate() {
                    let u = (i as f32 + 0.5) / 9.0;
                    let crest = 0.45 + 0.16 * (u * 14.0).sin().abs();
                    let c = if q == 0 && t > crest - 0.2 && t < crest {
                        SEA
                    } else if k == 0 || k == n {
                        0xd8c8a4ff
                    } else if i % 3 == 2 {
                        0xe8dec4ff
                    } else {
                        SAIL
                    };
                    pr(p, sg[0], sg[1], 0.046, 0.046, c, Mat::Matte);
                }
            }
            pr(
                p,
                [x + 0.04, -half * 0.92, z1 + 0.05],
                [x + 0.04, half * 0.92, z1 + 0.05],
                0.035,
                0.035,
                WOOD,
                Mat::Wood,
            );
        }
        for q in 0..5 {
            let q = q as f32;
            pr(
                p,
                [x, 0.0, h + 0.05 - q * 0.035],
                [x - 0.55, 0.08, h - 0.02 - q * 0.02],
                0.024,
                0.01,
                CORAL,
                Mat::Matte,
            );
        }
    }
    pr(
        p,
        [-1.5, 0.0, 1.6],
        [-1.5, 0.0, 3.1],
        0.05,
        0.03,
        WOOD_DK,
        Mat::Wood,
    );
    pr(
        p,
        [-0.95, 0.0, 1.95],
        [-2.3, 0.0, 3.3],
        0.032,
        0.022,
        WOOD,
        Mat::Wood,
    );
    for k in 0..16 {
        let t = k as f32 / 15.0;
        let top = [-0.95 - 1.35 * t, 0.03, 1.95 + 1.35 * t];
        let foot = [-1.15 - 1.05 * t, 0.12, 1.98 + 0.12 * t];
        let mid = [
            (top[0] + foot[0]) / 2.0,
            0.03 + 0.2 * (t * 3.0).sin(),
            (top[2] + foot[2]) / 2.0,
        ];
        let c = if k % 5 == 4 { CORAL } else { SAIL };
        chain(p, &[top, mid, foot], 0.05, 0.05, c, Mat::Matte);
    }
    // shrouds, and what is lashed on deck
    for s in [-1.0f32, 1.0] {
        for (x, h) in [(1.05f32, 2.5f32), (-0.35, 2.9)] {
            for d in [-0.3f32, 0.0, 0.3] {
                pr(
                    p,
                    [x + d - 0.1, s * 0.74, 0.95],
                    [x - 0.02, s * 0.03, h],
                    0.011,
                    0.009,
                    0x4a3a28ff,
                    Mat::Wood,
                );
            }
        }
    }
    for (x, y, c) in [
        (0.4f32, 0.3f32, 0x9a7444ffu32),
        (0.55, -0.28, 0xc8b890ff),
        (0.3, 0.0, 0x8a6234ff),
    ] {
        bx(b, [x, y, 0.9], [0.17, 0.15, 0.15], 0.3, c, Mat::Wood);
    }
    pr(
        p,
        [-2.45, 0.0, 2.1],
        [-2.45, 0.0, 2.4],
        0.02,
        0.02,
        GOLD,
        Mat::Metal,
    );
    ball(p, [-2.45, 0.0, 2.44], 0.1, 0xffd070ff, Mat::Glow);
}

/// A memorial arch over the road: four red pillars, three roofs.
fn paifang(p: &mut P, b: &mut B) {
    for (y, h) in [(-1.75f32, 2.3f32), (-0.8, 3.0), (0.8, 3.0), (1.75, 2.3)] {
        bx(b, [0.0, y, 0.14], [0.2, 0.17, 0.14], 0.0, STONE, Mat::Matte);
        pr(p, [0.0, y, 0.2], [0.0, y, h], 0.1, 0.095, RED, Mat::Wood);
        for s in [-1.0f32, 1.0] {
            // the drum-stones that brace them
            pr(
                p,
                [s * 0.24, y - 0.04, 0.42],
                [s * 0.24, y + 0.04, 0.42],
                0.17,
                0.17,
                STONE,
                Mat::Matte,
            );
        }
    }
    let beam = |b: &mut B, y: f32, w: f32, z: f32| {
        bx(b, [0.0, y, z], [0.09, w, 0.1], 0.0, 0x2a5a8aff, Mat::Wood);
        bx(
            b,
            [0.0, y, z + 0.3],
            [0.07, w, 0.12],
            0.0,
            0x2e6a5aff,
            Mat::Wood,
        );
        bx(
            b,
            [0.0, y, z + 0.55],
            [0.1, w + 0.05, 0.08],
            0.0,
            RED_LT,
            Mat::Wood,
        );
    };
    beam(b, 0.0, 0.8, 2.3);
    beam(b, -1.28, 0.42, 1.65);
    beam(b, 1.28, 0.42, 1.65);
    bx(
        b,
        [0.1, 0.0, 2.6],
        [0.03, 0.42, 0.16],
        0.0,
        0x1a3060ff,
        Mat::Matte,
    );
    for k in 0..4 {
        // the name of the place, in gold
        let y = -0.27 + k as f32 * 0.18;
        for (dy, dz) in [(0.0f32, 0.06f32), (-0.045, 0.0), (0.045, 0.0), (0.0, -0.06)] {
            ball(p, [0.14, y + dy, 2.6 + dz], 0.028, GOLD, Mat::Metal);
        }
    }
    for y in [-1.28f32, 1.28, 0.0] {
        for k in 0..5 {
            let q = if y == 0.0 { 0.32 } else { 0.18 };
            let z = if y == 0.0 { 2.3 } else { 1.65 };
            ball(
                p,
                [0.1, y + (k as f32 - 2.0) * q / 1.2, z],
                0.04,
                GOLD,
                Mat::Metal,
            );
        }
    }
    let at = |p: &mut P, y: f32, z: f32, w: f32| {
        let mut q = vec![];
        eaves(&mut q, z, w, 0.42, 0.06);
        for mut e in q {
            e.a[1] += y;
            e.b[1] += y;
            p.push(e);
        }
    };
    at(p, -1.36, 2.3, 0.72);
    at(p, 1.36, 2.3, 0.72);
    at(p, 0.0, 3.0, 1.15);
}

/// A dragon kiln: a long brick back climbing the hill, fire in its mouth
/// and smoke-holes down its spine.
fn kiln(p: &mut P, b: &mut B) {
    let brick = [0x9a5638ffu32, 0xb46a48ff, 0x844630ff];
    let n = 26;
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let x = 2.1 - t * 4.2;
        let z = t * 0.95;
        let r = 0.56 + 0.06 * (t * 9.0).sin();
        bx(
            b,
            [x, 0.0, z * 0.5],
            [0.09, 0.62, z * 0.5 + 0.02],
            0.0,
            0x8a7458ff,
            Mat::Matte,
        );
        let v = arc(12, |s| {
            let a = s * 3.14;
            [x, a.cos() * r, z + a.sin() * r * 1.05]
        });
        chain(p, &v, 0.09, 0.09, brick[k % 3], Mat::Matte);
        if k % 4 == 2 {
            // stoke-holes, each with its light
            pr(
                p,
                [x, r * 0.72, z + r * 0.72],
                [x, r * 0.86, z + r * 0.8],
                0.1,
                0.1,
                0x3a2418ff,
                Mat::Matte,
            );
            ball(p, [x, r * 0.86, z + r * 0.82], 0.065, 0xff9038ff, Mat::Glow);
        }
    }
    // the mouth
    for (r, c, m) in [
        (0.4f32, 0x2a1810ffu32, Mat::Matte),
        (0.3, 0xe85a18ff, Mat::Glow),
        (0.17, 0xffd060ff, Mat::Glow),
    ] {
        pr(
            p,
            [2.12 + (0.4 - r) * 0.3, 0.0, 0.32],
            [2.2 + (0.4 - r) * 0.3, 0.0, 0.32],
            r,
            r,
            c,
            m,
        );
    }
    // the chimney at the top end
    for k in 0..7 {
        bx(
            b,
            [-2.2, 0.0, 1.05 + k as f32 * 0.2],
            [0.27 - k as f32 * 0.012, 0.27 - k as f32 * 0.012, 0.1],
            0.0,
            brick[k % 3],
            Mat::Matte,
        );
    }
    // wood stacked at its side, and pots cooling
    for k in 0..12 {
        let (r, c) = (k / 4, k % 4);
        pr(
            p,
            [
                0.9 + c as f32 * 0.16 + r as f32 * 0.05,
                0.86,
                0.08 + r as f32 * 0.15,
            ],
            [
                0.9 + c as f32 * 0.16 + r as f32 * 0.05,
                1.4,
                0.08 + r as f32 * 0.15,
            ],
            0.075,
            0.075,
            [0x8a6238ff, 0xa87c4cff][k % 2],
            Mat::Wood,
        );
    }
    for (x, y, s) in [
        (-0.4f32, 0.95f32, 0.5f32),
        (-0.05, 1.05, 0.38),
        (-0.75, 1.05, 0.42),
    ] {
        vase(p, [x, y, 0.0], s);
    }
}

/// An open pavilion of eight pillars under a double roof.
fn pavilion(p: &mut P, b: &mut B) {
    for k in 0..3 {
        let r = 1.45 - k as f32 * 0.12;
        bx(
            b,
            [0.0, 0.0, 0.05 + k as f32 * 0.08],
            [r, r, 0.05],
            0.0,
            [STONE_DK, STONE, 0xc8c4b8ff][k],
            Mat::Matte,
        );
    }
    for (x, y) in [
        (1.05f32, 1.05f32),
        (1.05, -1.05),
        (-1.05, 1.05),
        (-1.05, -1.05),
        (1.05, 0.0),
        (-1.05, 0.0),
        (0.0, 1.05),
        (0.0, -1.05),
    ] {
        pr(p, [x, y, 0.2], [x, y, 1.75], 0.075, 0.07, RED, Mat::Wood);
    }
    for z in [0.55f32, 1.66] {
        for s in [-1.05f32, 1.05] {
            pr(
                p,
                [-1.05, s, z],
                [1.05, s, z],
                0.045,
                0.045,
                RED_LT,
                Mat::Wood,
            );
            if z > 1.0 || s < 0.0 {
                pr(
                    p,
                    [s, -1.05, z],
                    [s, 1.05, z],
                    0.045,
                    0.045,
                    RED_LT,
                    Mat::Wood,
                );
            }
        }
    }
    // a table for the chess, and two who have not moved
    cyl(p, [0.0, 0.0, 0.22], 0.12, 0.4, STONE, Mat::Matte);
    cyl(p, [0.0, 0.0, 0.62], 0.34, 0.05, STONE, Mat::Matte);
    let mut hip = |z: f32, w: f32, top: f32, rise: f32| {
        let n = 26;
        for side in 0..4 {
            for k in 0..=n {
                let t = k as f32 / n as f32 * 2.0 - 1.0;
                let lift = t.abs().powi(5) * 0.26;
                let e = |f: f32| {
                    let r = w + (top - w) * f;
                    let (u, v) = (t * r, r);
                    let (x, y) = match side {
                        0 => (v, u),
                        1 => (-u, v),
                        2 => (-v, -u),
                        _ => (u, -v),
                    };
                    [x, y, z + rise * f.powf(1.6) + lift * (1.0 - f)]
                };
                chain(
                    p,
                    &[e(0.0), e(0.33), e(0.66), e(1.0)],
                    0.075,
                    0.035,
                    [0xb8862aff, 0xe0b04aff][k % 2],
                    Mat::Matte,
                );
            }
        }
    };
    hip(1.78, 1.55, 0.72, 0.5);
    hip(2.4, 1.02, 0.05, 0.72);
    bx(b, [0.0, 0.0, 2.28], [0.68, 0.68, 0.1], 0.0, RED, Mat::Wood);
    cyl(p, [0.0, 0.0, 3.1], 0.09, 0.14, GOLD, Mat::Metal);
    ball(p, [0.0, 0.0, 3.38], 0.12, GOLD, Mat::Metal);
}

/// The Sitting One, cut out of the mountain, as tall as three houses.
fn buddha(p: &mut P, b: &mut B) {
    let (st, dk, lt) = (0xa89878ffu32, 0x7c6e54ffu32, 0xc8b898ffu32);
    bx(b, [0.0, 0.0, 0.16], [1.2, 1.7, 0.16], 0.0, dk, Mat::Matte);
    for k in 0..15 {
        // the lotus he sits on
        let a = k as f32 / 15.0 * TAU;
        pr(
            p,
            [a.cos() * 0.85, a.sin() * 1.25, 0.36],
            [a.cos() * 1.05, a.sin() * 1.5, 0.6],
            0.2,
            0.12,
            [st, lt][k % 2],
            Mat::Matte,
        );
    }
    for s in [-1.0f32, 1.0] {
        chain(
            p,
            &[
                [0.1, s * 1.1, 0.78],
                [0.62, s * 0.75, 0.74],
                [0.8, -s * 0.1, 0.74],
            ],
            0.32,
            0.24,
            st,
            Mat::Matte,
        );
        chain(
            p,
            &[
                [-0.1, s * 0.68, 2.15],
                [0.05, s * 0.98, 1.6],
                [0.45, s * 0.6, 1.12],
                [0.72, s * 0.08, 1.08],
            ],
            0.24,
            0.15,
            st,
            Mat::Matte,
        );
    }
    pr(
        p,
        [-0.1, 0.0, 0.85],
        [-0.12, 0.0, 1.5],
        0.78,
        0.62,
        st,
        Mat::Matte,
    );
    pr(
        p,
        [-0.12, 0.0, 1.5],
        [-0.1, 0.0, 2.1],
        0.62,
        0.58,
        st,
        Mat::Matte,
    );
    for k in 0..6 {
        // the folds of the robe
        let v = arc(12, |t| {
            let a = -1.3 + t * 2.6;
            [
                a.cos() * 0.62 - 0.06,
                a.sin() * 0.66,
                1.2 + k as f32 * 0.15 + (t * 3.14).sin() * -0.16,
            ]
        });
        chain(p, &v, 0.05, 0.05, dk, Mat::Matte);
    }
    pr(
        p,
        [-0.05, 0.0, 2.5],
        [-0.05, 0.0, 2.75],
        0.26,
        0.24,
        st,
        Mat::Matte,
    );
    ball(p, [0.0, 0.0, 3.05], 0.46, lt, Mat::Matte);
    ball(p, [0.05, 0.0, 2.9], 0.42, lt, Mat::Matte);
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.0, s * 0.45, 3.1],
            [0.0, s * 0.47, 2.68],
            0.075,
            0.09,
            st,
            Mat::Matte,
        );
        pr(
            p,
            [0.44, s * 0.08, 3.06],
            [0.38, s * 0.27, 3.08],
            0.022,
            0.018,
            dk,
            Mat::Matte,
        );
    }
    pr(
        p,
        [0.47, 0.0, 3.06],
        [0.52, 0.0, 2.92],
        0.045,
        0.06,
        lt,
        Mat::Matte,
    );
    pr(
        p,
        [0.47, -0.1, 2.78],
        [0.47, 0.1, 2.78],
        0.025,
        0.025,
        dk,
        Mat::Matte,
    );
    ball(p, [0.47, 0.0, 3.22], 0.04, dk, Mat::Matte);
    for k in 0..60 {
        // his hair, curl by curl
        let a = k as f32 * 2.4;
        let t = k as f32 / 60.0;
        let (e, r) = (0.35 + t * 1.2, 0.46);
        let (x, y, z) = (a.cos() * e.cos() * r, a.sin() * e.cos() * r, e.sin() * r);
        if x < 0.28 || z > 0.3 {
            ball(p, [x, y, 3.08 + z], 0.075, dk, Mat::Matte);
        }
    }
    ball(p, [-0.03, 0.0, 3.58], 0.17, dk, Mat::Matte);
}
