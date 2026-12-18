//! The trees of the north through their year: oaks (fresh in spring, green,
//! turned for the autumn, bare and snowy in winter), pines (snow-laden in
//! winter), silver birches (gold in autumn, bare in winter), cherries (in
//! blossom, in leaf, crimson, bare), dead trees and stumps; and the bushes
//! in autumn colour and under snow.
//!
//! A tree's crown is built of clumps, each a few dozen small leaves on and
//! in a ball, and every leaf is lit as part of its clump (`Mat::Foliage`), so
//! a crown reads as a few solid masses catching the light on their upper
//! left, going deep and cool underneath, rather than a heap of bubbles. Limbs
//! fork from the trunk into the clumps and show through the gaps beneath.

use super::*;
use std::f32::consts::TAU;

/// a leaf of a clump: a small ball lit as part of the clump
fn leaf(p: &mut Vec<Prim>, c: V3, size: f32, color: u32, clump: (V3, f32)) {
    p.push(Prim {
        a: c,
        b: c,
        ra: size,
        rb: size,
        color,
        mat: Mat::Foliage,
        vol: Some(clump),
    });
}

/// A clump of `n` leaves round `c`, radius `r`, mostly on its surface so its
/// edge is ragged with single leaves, its underside flatter than its top.
pub(super) fn clump(
    p: &mut Vec<Prim>,
    c: V3,
    r: f32,
    n: usize,
    size: f32,
    cols: &[u32],
    seed: usize,
) {
    for i in 0..n {
        let k = seed * 977 + i;
        let a = hsh(k, 1) * TAU;
        let e = hsh(k, 2) * 2.0 - 1.0;
        let rr = r * (0.45 + 0.55 * hsh(k, 3).powf(0.4));
        let ce = (1.0 - e * e).sqrt();
        let squash = if e < 0.0 { 0.55 } else { 0.85 };
        let pt = [
            c[0] + a.cos() * ce * rr,
            c[1] + a.sin() * ce * rr,
            c[2] + e * rr * squash,
        ];
        let sz = size * (0.75 + hsh(k, 4) * 0.5);
        // lighter leaves towards the top of the clump, darker below
        let pick = ((hsh(k, 5) * 0.7 + (e + 1.0) * 0.25) * cols.len() as f32) as usize;
        leaf(p, pt, sz, cols[pick.min(cols.len() - 1)], (c, r * 1.05));
    }
}

/// roots spreading from the foot of a trunk of radius `r`
fn roots(p: &mut Vec<Prim>, r: f32, bark: u32, seed: usize) {
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU + hsh(i, seed) * 0.8;
        let l = r * (1.8 + hsh(i, seed + 1) * 1.2);
        prim(
            p,
            [a.cos() * r * 0.4, a.sin() * r * 0.4, r * 1.4],
            [a.cos() * l, a.sin() * l, 0.0],
            r * 0.55,
            r * 0.2,
            bark,
            Mat::Wood,
        );
    }
}

/// What a tree's limbs bear: leaves of these colours (darkest to lightest),
/// or nothing, bare for the winter (with snow lying on them).
#[derive(Clone, Copy)]
pub(super) enum Crown<'a> {
    Leaves(&'a [u32]),
    Bare { snow: bool },
}

/// snow, blue-white in its shadows
pub(super) const SNOW: u32 = 0xe2e6eeff;

/// Snow lying along the top of a limb from `a` to `b`, radius `r`: none on
/// a limb that stands up steeply, where it would slide off.
fn snow_on(p: &mut Vec<Prim>, a: V3, b: V3, r: f32) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len < 1e-3 || d[2].abs() / len > 0.75 {
        return;
    }
    let up = r * 0.8;
    prim(
        p,
        [a[0], a[1], a[2] + up],
        [b[0], b[1], b[2] + up],
        r * 0.85,
        r * 0.65,
        SNOW,
        Mat::Matte,
    );
}

/// A bare crown's twigs: a spray from `from` out to the far side of the
/// clump the leaves would hang on (`c`, radius `r`), each twig forking into
/// two sprigs. `w` scales their thickness (a great tree's are stouter).
#[allow(clippy::too_many_arguments)]
pub(super) fn twigs(
    p: &mut Vec<Prim>,
    from: V3,
    c: V3,
    r: f32,
    bark: u32,
    seed: usize,
    w: f32,
    snow: bool,
) {
    for i in 0..5 {
        let a = hsh(i, seed) * TAU;
        let e = 0.15 + hsh(i, seed + 1) * 0.75;
        let rr = r * (0.75 + 0.35 * hsh(i, seed + 2));
        let ce = (1.0 - e * e).sqrt();
        let tip = [
            c[0] + a.cos() * ce * rr,
            c[1] + a.sin() * ce * rr,
            c[2] + e * rr * 0.8,
        ];
        prim(p, from, tip, 0.028 * w, 0.009 * w, bark, Mat::Wood);
        for j in 0..2 {
            let f = 0.5 + j as f32 * 0.22;
            let m = [
                from[0] + (tip[0] - from[0]) * f,
                from[1] + (tip[1] - from[1]) * f,
                from[2] + (tip[2] - from[2]) * f,
            ];
            let b = a + (j as f32 - 0.5) * 1.5 + (hsh(i * 2 + j, seed + 3) - 0.5) * 0.5;
            let l = (0.18 + hsh(i * 2 + j, seed + 4) * 0.14) * w.sqrt();
            let s = [
                m[0] + b.cos() * l,
                m[1] + b.sin() * l,
                m[2] + l * (0.6 + hsh(j, i + seed) * 0.5),
            ];
            prim(p, m, s, 0.014 * w, 0.005 * w, bark, Mat::Wood);
        }
        if snow {
            let m = [
                from[0] + (tip[0] - from[0]) * 0.45,
                from[1] + (tip[1] - from[1]) * 0.45,
                from[2] + (tip[2] - from[2]) * 0.45,
            ];
            snow_on(p, from, m, 0.03 * w);
        }
    }
    if snow {
        // a lump of snow caught where the twigs fan out
        prim(
            p,
            [from[0], from[1], from[2] + 0.04 * w],
            [from[0], from[1], from[2] + 0.04 * w],
            0.06 * w,
            0.06 * w,
            SNOW,
            Mat::Matte,
        );
    }
}

/// The build of a broadleaf tree.
struct Shape {
    /// height of the fork, its lean, and the trunk's radius at foot and fork
    h: f32,
    lean: [f32; 2],
    trunk: (f32, f32),
    root: f32,
    /// the crown's middle above the fork
    rise: f32,
    /// the outer clumps: how many, a turn of the whole ring, and the spread
    /// of each one's distance out, height about the crown and radius
    /// (least and range)
    n: usize,
    turn: f32,
    out: (f32, f32),
    dz: (f32, f32),
    r: (f32, f32),
    /// the high clump and the heart: height over the crown, radius
    high: (f32, f32),
    heart: (f32, f32),
    /// how far a limb's middle rises above the line from fork to end
    arch: f32,
    leaf: f32,
    density: f32,
}

/// A broadleaf tree: a flared trunk forking into limbs, each bearing a clump,
/// round a central crown; or, bare, a spray of twigs where each clump would
/// be.
fn tree(p: &mut Vec<Prim>, s: &Shape, crown: Crown, bark: u32, seed: usize) {
    let fork = [s.lean[0], s.lean[1], s.h];
    roots(p, s.root, bark, seed + 3);
    prim(
        p,
        [0.0, 0.0, 0.0],
        fork,
        s.trunk.0,
        s.trunk.1,
        bark,
        Mat::Wood,
    );
    let crown_z = s.h + s.rise;
    let n = s.n;
    let mut clumps = vec![];
    for l in 0..n {
        let a = l as f32 / n as f32 * TAU + hsh(l, seed + 7) * 0.9 + s.turn;
        let d = s.out.0 + hsh(l, seed + 8) * s.out.1;
        let z = crown_z + s.dz.0 + hsh(l, seed + 9) * s.dz.1;
        let r = s.r.0 + hsh(l, seed + 10) * s.r.1;
        clumps.push(([fork[0] + a.cos() * d, fork[1] + a.sin() * d, z], r));
    }
    // a high clump over the middle, and the crown's heart
    clumps.push(([fork[0] - 0.05, fork[1], crown_z + s.high.0], s.high.1));
    clumps.push(([fork[0], fork[1], crown_z + s.heart.0], s.heart.1));
    let snow = matches!(crown, Crown::Bare { snow: true });
    // limbs from the fork out under each outer clump, a twig or two beyond
    for (k, &(c, r)) in clumps.iter().enumerate().take(n) {
        let end = [
            fork[0] + (c[0] - fork[0]) * 0.8,
            fork[1] + (c[1] - fork[1]) * 0.8,
            c[2] - r * 0.35,
        ];
        let mid = [
            fork[0] + (end[0] - fork[0]) * 0.5,
            fork[1] + (end[1] - fork[1]) * 0.5,
            fork[2] + (end[2] - fork[2]) * 0.35 + s.arch,
        ];
        let base = [fork[0], fork[1], fork[2] - 0.15];
        prim(p, base, mid, 0.085, 0.06, bark, Mat::Wood);
        prim(p, mid, end, 0.06, 0.03, bark, Mat::Wood);
        if snow {
            snow_on(p, base, mid, 0.07);
            snow_on(p, mid, end, 0.045);
        }
        if hsh(k, seed + 11) > 0.5 {
            let a = hsh(k, seed + 12) * TAU;
            prim(
                p,
                end,
                [
                    end[0] + a.cos() * 0.35,
                    end[1] + a.sin() * 0.35,
                    end[2] + 0.45,
                ],
                0.025,
                0.01,
                bark,
                Mat::Wood,
            );
        }
        if let Crown::Bare { snow } = crown {
            twigs(p, end, c, r, bark, seed * 31 + k * 7, 1.0, snow);
        }
    }
    match crown {
        Crown::Leaves(cols) => {
            for (k, &(c, r)) in clumps.iter().enumerate() {
                let leaves = (r * r * s.density) as usize;
                clump(p, c, r, leaves, s.leaf, cols, seed * 31 + k);
            }
        }
        Crown::Bare { snow } => {
            // the leader up through the middle, twigs off it into the high
            // clump and the heart
            let top = [fork[0], fork[1], crown_z - 0.05];
            prim(p, fork, top, 0.08, 0.04, bark, Mat::Wood);
            for (k, &(c, r)) in clumps.iter().enumerate().skip(n) {
                twigs(p, top, c, r * 0.9, bark, seed * 37 + k * 5, 1.0, snow);
            }
        }
    }
}

/// An oak: `v` varies its shape.
fn broadleaf(p: &mut Vec<Prim>, v: usize, crown: Crown, seed: usize) {
    let s = Shape {
        h: 1.25 + v as f32 * 0.1,
        lean: [0.06 + v as f32 * 0.03, 0.02 * v as f32 - 0.02],
        trunk: (0.17, 0.12),
        root: 0.16,
        rise: 1.05,
        n: 4 + v % 2,
        turn: v as f32,
        out: (0.62, 0.3),
        dz: (-0.25, 0.55),
        r: (0.48, 0.18),
        high: (0.55, 0.5),
        heart: (0.05, 0.62),
        arch: 0.08,
        leaf: 0.085,
        density: 230.0,
    };
    tree(p, &s, crown, 0x4a3524ff, seed);
}

/// A cherry: a short dark trunk and limbs flung out wide and low, a broad
/// flat crown, as the old orchard trees grow. `v` varies its shape.
fn cherry(p: &mut Vec<Prim>, v: usize, crown: Crown) {
    let s = Shape {
        h: 0.8 + v as f32 * 0.12,
        lean: [0.1 - v as f32 * 0.05, 0.04 * v as f32 - 0.03],
        trunk: (0.15, 0.1),
        root: 0.13,
        rise: 0.7,
        n: 5 + v % 2,
        turn: 0.6 + v as f32 * 1.3,
        out: (0.85, 0.3),
        dz: (-0.2, 0.35),
        r: (0.42, 0.14),
        high: (0.42, 0.45),
        heart: (0.0, 0.52),
        arch: 0.0,
        leaf: 0.07,
        density: 290.0,
    };
    tree(p, &s, crown, 0x3a2622ff, 500 + v * 13);
}

/// leaves or petals fallen round a tree's foot
fn fallen(p: &mut Vec<Prim>, n: usize, reach: f32, cols: &[u32], seed: usize) {
    for i in 0..n {
        let (a, d) = (hsh(i, seed) * TAU, 0.3 + hsh(i, seed + 1) * reach);
        let (x, y) = (a.cos() * d, a.sin() * d);
        prim(
            p,
            [x, y, 0.01],
            [x + 0.05, y, 0.01],
            0.045,
            0.04,
            cols[i % cols.len()],
            Mat::Leaf,
        );
    }
}

/// A silver birch: a slender white trunk banded black, thin limbs and a
/// light crown of small leaves, its ends hanging; or bare, its fine twigs
/// weeping.
fn birch(p: &mut Vec<Prim>, v: usize, crown: Crown) {
    let bark = 0xd8d4c8ff;
    let top = [0.08, 0.03, 2.4];
    prim(p, [0.0, 0.0, 0.0], top, 0.09, 0.045, bark, Mat::Matte);
    if v == 1 {
        prim(
            p,
            [0.04, 0.0, 0.25],
            [-0.3, 0.18, 2.0],
            0.06,
            0.035,
            bark,
            Mat::Matte,
        );
    }
    for i in 0..8 {
        let z = 0.15 + i as f32 * 0.26 + hsh(i, 90 + v) * 0.1;
        let x = top[0] * z / top[2];
        prim(
            p,
            [x, 0.01, z],
            [x, 0.01, z + 0.04 + hsh(i, 91) * 0.03],
            0.093 - z * 0.019,
            0.09 - z * 0.019,
            0x2a2620ff,
            Mat::Matte,
        );
    }
    let twig = 0x4a3a30ff;
    let n = 5;
    for l in 0..n {
        let a = l as f32 / n as f32 * TAU + v as f32 * 0.5;
        let d = 0.3 + hsh(l, 95 + v) * 0.15;
        let z = 2.0 + hsh(l, 96 + v) * 0.6;
        let c = [top[0] + a.cos() * d, top[1] + a.sin() * d, z];
        let base = [top[0], top[1], z - 0.5];
        prim(p, base, c, 0.03, 0.012, bark, Mat::Matte);
        match crown {
            Crown::Leaves(cols) => {
                clump(p, c, 0.32, 34, 0.065, cols, 300 + l + v * 10);
                // a few strands hanging from the clump
                for s in 0..3 {
                    let b = hsh(s + l * 5, 97 + v) * TAU;
                    let mut pt = [c[0] + b.cos() * 0.28, c[1] + b.sin() * 0.28, c[2] - 0.1];
                    for _ in 0..4 {
                        pt[2] -= 0.1;
                        leaf(p, pt, 0.05, cols[1 + s % 3], (c, 0.45));
                    }
                }
            }
            Crown::Bare { snow } => {
                // fine dark twigs out and up, and strands weeping from them
                for s in 0..4 {
                    let b = hsh(s + l * 5, 97 + v) * TAU;
                    let tip = [
                        c[0] + b.cos() * 0.3,
                        c[1] + b.sin() * 0.3,
                        c[2] + 0.1 + hsh(s, l + 98) * 0.2,
                    ];
                    prim(p, c, tip, 0.014, 0.006, twig, Mat::Wood);
                    let hang = [
                        tip[0] + b.cos() * 0.08,
                        tip[1] + b.sin() * 0.08,
                        tip[2] - 0.45,
                    ];
                    prim(p, tip, hang, 0.008, 0.004, twig, Mat::Wood);
                }
                if snow {
                    snow_on(p, base, c, 0.03);
                }
            }
        }
    }
    match crown {
        Crown::Leaves(cols) => {
            clump(p, [top[0], top[1], 2.75], 0.36, 40, 0.065, cols, 350 + v);
        }
        Crown::Bare { .. } => {
            for s in 0..4 {
                let b = s as f32 / 4.0 * TAU + 0.4;
                let tip = [top[0] + b.cos() * 0.22, top[1] + b.sin() * 0.22, 2.95];
                prim(p, top, tip, 0.016, 0.006, twig, Mat::Wood);
            }
        }
    }
}

/// A pine: a straight trunk and tiers of drooping boughs, wide at the foot
/// and narrowing to a spire, each tier lit on top and dark beneath; in
/// winter with snow lying along the boughs.
fn pine(p: &mut Vec<Prim>, v: usize, snow: bool) {
    let bark = 0x3e2a1aff;
    let top = 3.3 + v as f32 * 0.3;
    roots(p, 0.12, bark, 40 + v);
    prim(
        p,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, top],
        0.13,
        0.03,
        bark,
        Mat::Wood,
    );
    let cols = [
        0x162a1effu32,
        0x1c3424ff,
        0x223e2aff,
        0x2a4a30ff,
        0x355838ff,
    ];
    let tiers = 7;
    for t in 0..tiers {
        let tf = t as f32 / (tiers - 1) as f32;
        let z = 0.75 + tf * (top - 1.0);
        let rad = (1.05 - tf * 0.85) * (1.0 + v as f32 * 0.08);
        let boughs = 9 - t;
        let mass = ([0.0, 0.0, z - rad * 0.15], rad * 0.95);
        for j in 0..boughs {
            let a = j as f32 / boughs as f32 * TAU + t as f32 * 0.7 + hsh(j, t + 50) * 0.3;
            let tip = [a.cos() * rad, a.sin() * rad, z - rad * 0.35];
            // needles in sprays along the bough, drooping at the tip
            let n = 6 + (rad * 8.0) as usize;
            for i in 0..n {
                let s = (i as f32 + 0.5) / n as f32;
                let jitter = (hsh(i + j * 17, t + 60) - 0.5) * 0.14;
                let pt = [
                    tip[0] * s - a.sin() * jitter,
                    tip[1] * s + a.cos() * jitter,
                    z + (tip[2] - z) * s * s + (hsh(i, j + 70) - 0.3) * 0.12,
                ];
                let sz = 0.11 - s * 0.04;
                let pick =
                    ((hsh(i * 7 + j, t + 80) * 0.6 + tf * 0.3 + (1.0 - s) * 0.2) * 5.0) as usize;
                leaf(p, pt, sz, cols[pick.min(4)], mass);
                // snow heaped on the bough's upper side, thinning at its tip
                if snow && s < 0.85 && hsh(i * 3 + j, t + 90) < 0.6 - s * 0.3 {
                    leaf(p, [pt[0], pt[1], pt[2] + 0.06], sz * 1.05, SNOW, mass);
                }
            }
        }
    }
    leaf(
        p,
        [0.0, 0.0, top + 0.05],
        0.08,
        if snow { SNOW } else { cols[3] },
        ([0.0, 0.0, top - 0.2], 0.3),
    );
}

/// A bush in autumn colour, or bare and capped with snow.
fn bush(p: &mut Vec<Prim>, v: usize, winter: bool) {
    let leaf = if winter {
        [0x3a2c22ffu32, 0x2e241cff, 0x44342aff]
    } else {
        [0x6a2a14ffu32, 0x8a3a1aff, 0xa0581eff]
    };
    for i in 0..14 {
        let a = hsh(i, 40 + v) * TAU;
        let r = hsh(i, 42 + v) * 0.35;
        let zc = 0.18 + hsh(i, 44 + v) * 0.35 - r * 0.3;
        let c = [a.cos() * r, a.sin() * r, zc];
        let rad = 0.14 + hsh(i, 46) * 0.06;
        if winter {
            // a tangle of bare stems, snow lying on the top of it
            prim(p, c, c, rad * 0.8, rad * 0.8, leaf[i % 3], Mat::Hair);
            if zc > 0.3 {
                let s = [c[0], c[1], c[2] + rad * 0.55];
                prim(p, s, s, rad * 0.75, rad * 0.6, SNOW, Mat::Matte);
            }
        } else {
            prim(p, c, c, rad, 0.14, leaf[i % 3], Mat::Hair);
        }
    }
    if winter {
        for i in 0..7 {
            let a = hsh(i, 50 + v) * TAU;
            let b = [a.cos() * 0.15, a.sin() * 0.15, 0.2];
            let e = [a.cos() * 0.42, a.sin() * 0.42, 0.62 + hsh(i, 51) * 0.15];
            prim(p, b, e, 0.02, 0.008, 0x3a2c22ff, Mat::Wood);
        }
    } else if v == 1 {
        // hips and haws, ripe
        for i in 0..6 {
            let a = hsh(i, 48) * TAU;
            let c = [a.cos() * 0.3, a.sin() * 0.3, 0.3 + hsh(i, 49) * 0.2];
            prim(p, c, c, 0.035, 0.035, 0x8a1a1aff, Mat::Metal);
        }
    }
}

/// A village's great tree, the old oak the folk hang their lanterns in (or,
/// `golden`, an elven tree with a silver trunk and leaves of gold): a broad
/// trunk on spreading roots that forks low into great limbs, each bearing
/// a heavy clump, round a high wide crown. Some three times an oak's size.
/// `kind` is the frame of the atlas: 0 the oak in summer, 1 the golden tree
/// (which keeps its leaves the year round), 2 the oak in spring, 3 turned
/// for the autumn, 4 bare under snow.
pub(super) fn great(p: &mut Vec<Prim>, kind: usize) {
    let golden = kind == 1;
    let bark = if golden { 0x9a9a90ff } else { 0x4a3524ff };
    let cols: [u32; 5] = match kind {
        1 => [0x7a5a14ff, 0x9a7420ff, 0xb48e2aff, 0xcaa83aff, 0xe0c456ff],
        2 => [0x2a4418ff, 0x34541eff, 0x426826ff, 0x527c2eff, 0x649038ff],
        3 => [0x6a2410ff, 0x8a3a14ff, 0xa85a1aff, 0xb87020ff, 0xc89030ff],
        _ => [0x1c3014ff, 0x25391aff, 0x2e4620ff, 0x385426ff, 0x44622cff],
    };
    let bare = kind == 4;
    let seed = if golden { 900 } else { 800 };
    // roots and a short thick bole
    for i in 0..7 {
        let a = i as f32 / 7.0 * TAU + hsh(i, seed) * 0.6;
        let l = 0.62 + hsh(i, seed + 1) * 0.35;
        prim(
            p,
            [a.cos() * 0.2, a.sin() * 0.2, 0.38],
            [a.cos() * l, a.sin() * l, 0.0],
            0.2,
            0.06,
            bark,
            Mat::Wood,
        );
    }
    let fork = [0.05, 0.0, 1.7];
    prim(p, [0.0, 0.0, 0.0], fork, 0.42, 0.33, bark, Mat::Wood);
    // great limbs out to the clumps of the crown
    let n = 7;
    let mut clumps = vec![];
    for l in 0..n {
        let a = l as f32 / n as f32 * TAU + hsh(l, seed + 7) * 0.5;
        let d = 1.55 + hsh(l, seed + 8) * 0.55;
        let z = 3.2 + hsh(l, seed + 9) * 0.7;
        let r = 0.85 + hsh(l, seed + 10) * 0.25;
        clumps.push(([fork[0] + a.cos() * d, fork[1] + a.sin() * d, z], r));
        let end = [
            fork[0] + a.cos() * d * 0.8,
            fork[1] + a.sin() * d * 0.8,
            z - r * 0.4,
        ];
        let mid = [
            fork[0] + a.cos() * d * 0.4,
            fork[1] + a.sin() * d * 0.4,
            fork[2] + (end[2] - fork[2]) * 0.3 + 0.15,
        ];
        prim(
            p,
            [fork[0], fork[1], fork[2] - 0.3],
            mid,
            0.2,
            0.14,
            bark,
            Mat::Wood,
        );
        prim(p, mid, end, 0.14, 0.06, bark, Mat::Wood);
        if bare {
            snow_on(p, [fork[0], fork[1], fork[2] - 0.3], mid, 0.17);
            snow_on(p, mid, end, 0.1);
            twigs(
                p,
                end,
                clumps[l].0,
                clumps[l].1,
                bark,
                seed + l * 11,
                2.2,
                true,
            );
        }
    }
    // the high crown over the middle
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.4;
        clumps.push((
            [fork[0] + a.cos() * 0.7, fork[1] + a.sin() * 0.7, 4.3],
            0.95,
        ));
    }
    clumps.push(([fork[0], fork[1], 5.0], 0.9));
    if bare {
        // the leader up the middle, and twigs off it into the high crown
        let top = [fork[0], fork[1], 3.9];
        prim(p, fork, top, 0.26, 0.1, bark, Mat::Wood);
        for (k, &(c, r)) in clumps.iter().enumerate().skip(n) {
            twigs(p, top, c, r, bark, seed + 70 + k * 11, 2.2, true);
        }
        return;
    }
    if kind == 3 {
        fallen(p, 40, 2.2, &cols, 960);
    }
    for (k, &(c, r)) in clumps.iter().enumerate() {
        let leaves = (r * r * 230.0) as usize;
        clump(p, c, r, leaves, 0.09, &cols, seed * 31 + k);
    }
}

pub(super) fn build(kind: usize, p: &mut Vec<Prim>, _b: &mut Vec<BoxP>) -> bool {
    let autumn_oak = [
        0x6a2410ffu32,
        0x8a3a14ff,
        0xa85a1aff,
        0xb87020ff,
        0xc89030ff,
    ];
    match kind {
        k if (P_OAK..P_OAK + 3).contains(&k) => {
            let cols = [
                0x1e3016ffu32,
                0x26391aff,
                0x2e4520ff,
                0x375224ff,
                0x42602aff,
            ];
            broadleaf(p, k - P_OAK, Crown::Leaves(&cols), 100 + k);
        }
        k if (P_SPRING..P_SPRING + 2).contains(&k) => {
            // an oak in its new leaves, a fresher, lighter green
            let cols = [
                0x2a4418ffu32,
                0x34541eff,
                0x426826ff,
                0x527c2eff,
                0x649038ff,
            ];
            broadleaf(
                p,
                k - P_SPRING,
                Crown::Leaves(&cols),
                100 + k - P_SPRING + P_OAK,
            );
        }
        k if (P_AUTUMN..P_AUTUMN + 2).contains(&k) => {
            // an oak turned for the autumn, leaves already down round its foot
            let v = k - P_AUTUMN;
            broadleaf(p, v, Crown::Leaves(&autumn_oak), 200 + k);
            fallen(p, 16, 0.9, &autumn_oak, 70 + v);
        }
        k if (P_WINTER..P_WINTER + 2).contains(&k) => {
            // an oak bare for the winter, snow along its limbs
            let v = k - P_WINTER;
            broadleaf(p, v, Crown::Bare { snow: true }, 100 + v + P_OAK);
        }
        k if (P_PINE..P_PINE + 2).contains(&k) => pine(p, k - P_PINE, false),
        k if (P_PINE_SNOW..P_PINE_SNOW + 2).contains(&k) => pine(p, k - P_PINE_SNOW, true),
        k if (P_BIRCH..P_BIRCH + 2).contains(&k) => {
            let cols = [
                0x3e5a22ffu32,
                0x4e6e28ff,
                0x5e8030ff,
                0x6e9238ff,
                0x84a646ff,
            ];
            birch(p, k - P_BIRCH, Crown::Leaves(&cols));
        }
        k if (P_BIRCH_GOLD..P_BIRCH_GOLD + 2).contains(&k) => {
            // a birch gone butter-yellow in the autumn
            let cols = [
                0x7a5a14ffu32,
                0x9a7420ff,
                0xb48e2aff,
                0xcaa83aff,
                0xe0c456ff,
            ];
            birch(p, k - P_BIRCH_GOLD, Crown::Leaves(&cols));
            fallen(p, 10, 0.7, &cols[2..], 80 + k);
        }
        k if (P_BIRCH_BARE..P_BIRCH_BARE + 2).contains(&k) => {
            birch(p, k - P_BIRCH_BARE, Crown::Bare { snow: true });
        }
        k if (P_CHERRY..P_CHERRY + 5).contains(&k) => {
            // the cherry through its year: in blossom (two shapes), in
            // leaf, turned crimson, and bare under snow
            let phase = k - P_CHERRY;
            let v = phase % 2;
            match phase {
                0 | 1 => {
                    let cols = [
                        0xb04a62ffu32,
                        0xd06a82ff,
                        0xe8889eff,
                        0xf6a8b8ff,
                        0xfdd0dcff,
                    ];
                    cherry(p, v, Crown::Leaves(&cols));
                    fallen(p, 22, 1.1, &cols[2..], 90 + v);
                }
                2 => {
                    let cols = [
                        0x22341affu32,
                        0x2c4220ff,
                        0x365026ff,
                        0x40602cff,
                        0x4c6c32ff,
                    ];
                    cherry(p, v, Crown::Leaves(&cols));
                }
                3 => {
                    let cols = [
                        0x5a1418ffu32,
                        0x7a2020ff,
                        0x9a3024ff,
                        0xb8482aff,
                        0xcc6a34ff,
                    ];
                    cherry(p, 1, Crown::Leaves(&cols));
                    fallen(p, 16, 1.0, &cols[1..], 95);
                }
                _ => cherry(p, 0, Crown::Bare { snow: true }),
            }
        }
        k if (P_BUSH_AUTUMN..P_BUSH_AUTUMN + 2).contains(&k) => bush(p, k - P_BUSH_AUTUMN, false),
        k if (P_BUSH_SNOW..P_BUSH_SNOW + 2).contains(&k) => bush(p, k - P_BUSH_SNOW, true),
        k if (P_DEAD..P_DEAD + 2).contains(&k) => {
            // a dead tree, grey and gnarled: limbs forking twice, crooked
            let v = k - P_DEAD;
            let c = 0x4e4438ff;
            roots(p, 0.14, c, 60 + v);
            let top = [0.1, 0.0, 1.7];
            prim(p, [0.0, 0.0, 0.0], top, 0.15, 0.07, c, Mat::Wood);
            for i in 0..4 + v {
                let a = hsh(i, 40 + v) * TAU;
                let z = 0.9 + hsh(i, 41) * 0.8;
                let base = [top[0] * z / top[2], 0.0, z];
                let l = 0.45 + hsh(i, 42) * 0.35;
                let e = [
                    base[0] + a.cos() * l,
                    base[1] + a.sin() * l,
                    z + 0.35 + hsh(i, 43) * 0.3,
                ];
                prim(p, base, e, 0.055, 0.025, c, Mat::Wood);
                for j in 0..2 {
                    let b = a + (j as f32 - 0.5) * 1.3 + hsh(i * 3 + j, 44) * 0.4;
                    let f = [
                        e[0] + b.cos() * 0.28,
                        e[1] + b.sin() * 0.28,
                        e[2] + 0.12 + hsh(j, i + 45) * 0.2,
                    ];
                    prim(p, e, f, 0.022, 0.008, c, Mat::Wood);
                }
            }
            prim(
                p,
                top,
                [top[0] - 0.1, 0.05, top[2] + 0.45],
                0.06,
                0.015,
                c,
                Mat::Wood,
            );
        }
        P_STUMP => {
            // a felled tree's stump: roots, bark, and the pale cut with its rings
            let bark = 0x4a3220ff;
            roots(p, 0.15, bark, 77);
            prim(
                p,
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 0.3],
                0.21,
                0.18,
                bark,
                Mat::Wood,
            );
            prim(
                p,
                [0.0, 0.0, 0.31],
                [0.0, 0.0, 0.32],
                0.17,
                0.17,
                0x9a7a50ff,
                Mat::Matte,
            );
            prim(
                p,
                [0.0, 0.0, 0.325],
                [0.0, 0.0, 0.33],
                0.1,
                0.1,
                0x7a5a38ff,
                Mat::Matte,
            );
            prim(
                p,
                [0.0, 0.0, 0.333],
                [0.0, 0.0, 0.336],
                0.04,
                0.04,
                0xa88a58ff,
                Mat::Matte,
            );
        }
        _ => return false,
    }
    true
}

/// Velaquara's flame tree (the flamboyant): a short trunk forking low into
/// limbs flung out level, under a broad flat umbrella of a crown, scarlet
/// and orange with blossom over its fern-fine green (`v` 0, 1 in bloom; 2
/// in leaf). Its fallen petals lie red round its foot.
pub(super) fn flame_tree(p: &mut Vec<Prim>, v: usize) {
    let s = Shape {
        h: 0.95 + (v % 2) as f32 * 0.15,
        lean: [0.08 - (v % 2) as f32 * 0.1, 0.05],
        trunk: (0.17, 0.12),
        root: 0.16,
        rise: 0.75,
        n: 6,
        turn: 0.4 + v as f32 * 1.1,
        out: (1.0, 0.35),
        dz: (-0.12, 0.25),
        r: (0.46, 0.12),
        high: (0.25, 0.55),
        heart: (0.0, 0.7),
        arch: 0.18,
        leaf: 0.08,
        density: 210.0,
    };
    let bloom = [
        0x6a1a10ffu32,
        0x2e4a1cff,
        0xa82214ff,
        0xd83a18ff,
        0xe8641eff,
        0xf08a2aff,
    ];
    let leaf = [
        0x1e3a16ffu32,
        0x284a1cff,
        0x325a22ff,
        0x3e6a28ff,
        0xb82a1aff,
    ];
    let cols: &[u32] = if v < 2 { &bloom } else { &leaf };
    tree(p, &s, Crown::Leaves(cols), 0x5a4a3eff, 700 + v * 17);
    if v < 2 {
        fallen(p, 14, 1.1, &[0xc8281aff, 0xe0501eff], 90 + v);
    }
}

/// Bougainvillea, a mound of green smothered in papery bracts: magenta
/// (`v` 0) or coral (1).
pub(super) fn bougainvillea(p: &mut Vec<Prim>, v: usize) {
    let cols: [u32; 5] = if v == 0 {
        [0x1e3a18ff, 0x2a4a1eff, 0x8a1a5aff, 0xb8287aff, 0xd84a9aff]
    } else {
        [0x1e3a18ff, 0x2a4a1eff, 0xb8401eff, 0xe0602aff, 0xf0884aff]
    };
    clump(p, [0.0, 0.0, 0.42], 0.42, 70, 0.075, &cols, 300 + v);
    clump(p, [0.22, 0.12, 0.28], 0.3, 34, 0.07, &cols, 310 + v);
    clump(p, [-0.2, -0.1, 0.3], 0.3, 34, 0.07, &cols, 320 + v);
    for i in 0..4 {
        let a = hsh(i, 330 + v) * TAU;
        prim(
            p,
            [0.0, 0.0, 0.0],
            [a.cos() * 0.25, a.sin() * 0.25, 0.3],
            0.03,
            0.018,
            0x4a3a2aff,
            Mat::Wood,
        );
    }
}
