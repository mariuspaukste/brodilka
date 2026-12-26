//! What is about in the small hours (`game/thieves.rs`): a full sack, and a
//! dark lantern set down by a coil of rope with its hook.
use super::*;

const SACK: u32 = 0x8a7450ff;
const SHADE: u32 = 0x6c5a3cff;

pub(super) fn build(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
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
