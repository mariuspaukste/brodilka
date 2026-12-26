//! What is about in the small hours (`game/thieves.rs`): a full sack, and a
//! dark lantern set down by a coil of rope with its hook. And two things of
//! *The First Thing He Stole*: the Roll on its lectern, a rack of spoons.
use super::*;

const SACK: u32 = 0x8a7450ff;
const SHADE: u32 = 0x6c5a3cff;

pub(super) fn build(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
    if let Some(k) = kind.checked_sub(P_ROLL).filter(|&k| k < N_ROLL) {
        roll(p, b, k);
        return true;
    }
    if let Some(k) = kind.checked_sub(P_POST).filter(|&k| k < N_POST) {
        post(p, b, k == 1);
        return true;
    }
    let Some(k) = kind.checked_sub(P_NIGHT).filter(|&k| k < N_NIGHT) else {
        return false;
    };
    let mut pr = |a: V3, c: V3, r: f32, q: f32, col: u32, m: Mat| prim(p, a, c, r, q, col, m);
    if k == 0 {
        // the sack: lumps in it, a neck tied with cord, and a candlestick
        // that would not go in
        pr(
            [0.0, 0.0, 0.24],
            [0.0, 0.0, 0.44],
            0.29,
            0.22,
            SACK,
            Mat::Cloth,
        );
        pr(
            [0.12, 0.14, 0.2],
            [0.1, 0.12, 0.3],
            0.18,
            0.15,
            SHADE,
            Mat::Cloth,
        );
        pr(
            [0.14, -0.14, 0.22],
            [0.1, -0.1, 0.36],
            0.17,
            0.13,
            SACK,
            Mat::Cloth,
        );
        pr(
            [0.0, 0.0, 0.56],
            [0.0, 0.0, 0.68],
            0.13,
            0.08,
            SACK,
            Mat::Cloth,
        );
        pr(
            [0.0, 0.0, 0.7],
            [0.0, 0.0, 0.72],
            0.095,
            0.095,
            0x3c2c1cff,
            Mat::Matte,
        );
        pr(
            [0.0, 0.0, 0.76],
            [0.0, 0.02, 0.84],
            0.07,
            0.12,
            SACK,
            Mat::Cloth,
        );
        pr(
            [0.02, -0.06, 0.76],
            [0.08, -0.18, 1.04],
            0.025,
            0.025,
            0xd0d4dcff,
            Mat::Metal,
        );
        pr(
            [0.08, -0.18, 1.04],
            [0.085, -0.19, 1.07],
            0.06,
            0.06,
            0xe4e8f0ff,
            Mat::Metal,
        );
        return true;
    }
    // the lantern: shut on three sides, a slit of light on the fourth
    bx(
        b,
        [0.0, -0.1, 0.17],
        [0.11, 0.11, 0.17],
        0x26262cff,
        Mat::Metal,
    );
    bx(
        b,
        [0.112, -0.1, 0.17],
        [0.006, 0.03, 0.1],
        0xffc860ff,
        Mat::Glow,
    );
    pr(
        [0.0, -0.1, 0.34],
        [0.0, -0.1, 0.46],
        0.12,
        0.03,
        0x34343cff,
        Mat::Metal,
    );
    pr(
        [0.0, -0.17, 0.46],
        [0.0, -0.03, 0.46],
        0.015,
        0.015,
        0x50505aff,
        Mat::Metal,
    );
    // the rope, coiled, and the hook
    for q in 0..3 {
        for s in 0..10 {
            let at = |s: usize| {
                let a = s as f32 / 10.0 * std::f32::consts::TAU;
                [
                    0.12 + a.cos() * 0.17,
                    0.28 + a.sin() * 0.17,
                    0.04 + q as f32 * 0.055,
                ]
            };
            pr(
                at(s),
                at(s + 1),
                0.03,
                0.03,
                [0xa08858ff, 0x8a7448ff][(q + s) % 2],
                Mat::Cloth,
            );
        }
    }
    for a in [0.4f32, 2.5, 4.6] {
        let (c, s) = (a.cos() * 0.13, a.sin() * 0.13);
        pr(
            [0.12, 0.28, 0.2],
            [0.12 + c, 0.28 + s, 0.2],
            0.022,
            0.02,
            0x70747cff,
            Mat::Metal,
        );
        pr(
            [0.12 + c, 0.28 + s, 0.2],
            [0.12 + c * 1.1, 0.28 + s * 1.1, 0.32],
            0.02,
            0.008,
            0x90949cff,
            Mat::Metal,
        );
    }
    true
}

fn roll(p: &mut Vec<Prim>, b: &mut Vec<BoxP>, k: usize) {
    if k == 0 {
        // a turned post on a foot, a sloping top, and the book open on it
        bx(b, [0.0, 0.0, 0.05], [0.26, 0.26, 0.05], OAK_DARK, Mat::Wood);
        prim(
            p,
            [0.0, 0.0, 0.1],
            [0.0, 0.0, 0.85],
            0.09,
            0.06,
            OAK_LIT,
            Mat::Wood,
        );
        prim(
            p,
            [0.0, 0.0, 0.45],
            [0.0, 0.0, 0.5],
            0.12,
            0.12,
            OAK_DARK,
            Mat::Wood,
        );
        bx(b, [0.0, 0.0, 0.9], [0.27, 0.42, 0.035], OAK_LIT, Mat::Wood);
        for s in [-1.0f32, 1.0] {
            bx(
                b,
                [0.0, s * 0.18, 0.955],
                [0.22, 0.175, 0.025],
                0x6c2420ff,
                Mat::Cloth,
            );
            bx(
                b,
                [0.0, s * 0.175, 0.985],
                [0.2, 0.16, 0.02],
                0xece0bcff,
                Mat::Matte,
            );
            for q in 0..5 {
                bx(
                    b,
                    [-0.14 + q as f32 * 0.07, s * 0.175, 1.007],
                    [0.012, 0.12, 0.003],
                    0x6c5438ff,
                    Mat::Matte,
                );
            }
        }
        bx(
            b,
            [-0.15, -0.28, 1.009],
            [0.03, 0.03, 0.003],
            0xb83028ff,
            Mat::Matte,
        );
        // a ribbon, and a candle to it
        prim(
            p,
            [0.18, 0.02, 1.0],
            [0.3, 0.03, 0.8],
            0.02,
            0.02,
            0xb83028ff,
            Mat::Cloth,
        );
        prim(
            p,
            [-0.12, 0.4, 0.93],
            [-0.12, 0.4, 1.16],
            0.035,
            0.03,
            0xf0e8d0ff,
            Mat::Matte,
        );
        prim(
            p,
            [-0.12, 0.4, 1.19],
            [-0.12, 0.4, 1.26],
            0.03,
            0.008,
            0xffd060ff,
            Mat::Glow,
        );
        return;
    }
    for y in [-0.6f32, 0.6] {
        prim(
            p,
            [0.12, y, 0.0],
            [0.0, y, 1.45],
            0.035,
            0.03,
            OAK_DARK,
            Mat::Wood,
        );
        prim(
            p,
            [-0.2, y, 0.0],
            [0.0, y, 1.35],
            0.03,
            0.025,
            OAK_DARK,
            Mat::Wood,
        );
    }
    for (row, z) in [1.4f32, 0.88].into_iter().enumerate() {
        prim(
            p,
            [0.02, -0.66, z],
            [0.02, 0.66, z],
            0.03,
            0.03,
            OAK_LIT,
            Mat::Wood,
        );
        for k in 0..7 {
            let y = -0.5 + k as f32 / 6.0;
            let c = [0xd4dce8ff, 0xe0b450ff, 0xb8c0ccff, 0xc08850ff][(k * 3 + row) % 4];
            let l = 0.26 + 0.05 * ((k * 5 + row) % 3) as f32;
            prim(
                p,
                [0.06, y, z - 0.03],
                [0.06, y, z - l],
                0.014,
                0.014,
                c,
                Mat::Metal,
            );
            prim(
                p,
                [0.07, y, z - l - 0.02],
                [0.07, y, z - l - 0.09],
                0.045,
                0.05,
                c,
                Mat::Metal,
            );
        }
    }
}
const OAK_DARK: u32 = 0x5a3c22ff;
const OAK_LIT: u32 = 0x8a6238ff;

/// A watch-lamp: a crooked iron post in a stone, and a lantern on its hook.
fn post(p: &mut Vec<Prim>, b: &mut Vec<BoxP>, lit: bool) {
    const IRON: u32 = 0x3c3e48ff;
    bx(
        b,
        [0.0, 0.0, 0.09],
        [0.17, 0.17, 0.09],
        0x7c7870ff,
        Mat::Stone,
    );
    prim(
        p,
        [0.0, 0.0, 0.15],
        [0.0, 0.0, 1.5],
        0.035,
        0.028,
        IRON,
        Mat::Metal,
    );
    let bend = [
        [0.0, 0.0, 1.5],
        [0.0, 0.08, 1.63],
        [0.0, 0.21, 1.66],
        [0.0, 0.3, 1.58],
    ];
    for w in bend.windows(2) {
        prim(p, w[0], w[1], 0.026, 0.024, IRON, Mat::Metal);
    }
    prim(
        p,
        [0.0, 0.3, 1.58],
        [0.0, 0.3, 1.49],
        0.012,
        0.012,
        IRON,
        Mat::Metal,
    );
    prim(
        p,
        [0.0, 0.3, 1.4],
        [0.0, 0.3, 1.5],
        0.12,
        0.03,
        IRON,
        Mat::Metal,
    );
    bx(b, [0.0, 0.3, 1.14], [0.1, 0.1, 0.025], IRON, Mat::Metal);
    let (glass, m) = if lit {
        (0xffc458ff, Mat::Glow)
    } else {
        (0x4c5864ff, Mat::Matte)
    };
    bx(b, [0.0, 0.3, 1.28], [0.07, 0.07, 0.12], glass, m);
    for (x, y) in [
        (-0.085f32, 0.215f32),
        (0.085, 0.215),
        (-0.085, 0.385),
        (0.085, 0.385),
    ] {
        prim(p, [x, y, 1.15], [x, y, 1.4], 0.012, 0.012, IRON, Mat::Metal);
    }
    // the ladder of the watch, two rungs of it
    for z in [0.55f32, 0.85] {
        prim(
            p,
            [0.0, -0.11, z],
            [0.0, 0.11, z],
            0.018,
            0.018,
            IRON,
            Mat::Metal,
        );
    }
}
