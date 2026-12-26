//! People asleep (`game/rounds.rs`): in a bed, or on a straw mat under a
//! blanket. Of each, four: by the hair on the pillow and what they lie under.
use super::*;

const HAIR: [u32; 4] = [0x1e1612ff, 0x5c3a1eff, 0xb8904aff, 0xb4b0a8ff];
const SKIN: [u32; 4] = [0xb8845cff, 0xd09c74ff, 0xdcac84ff, 0xd4a888ff];
const OVER: [[u32; 2]; 4] = [
    [0x8a3428ff, 0xc89040ff],
    [0x3c5c7cff, 0x9cb0c0ff],
    [0x54703cff, 0xb8a860ff],
    [0x6c4a6cff, 0xa890a8ff],
];

/// One lying on their side with the head at +x, their back at height `z`.
fn sleeper(p: &mut Vec<Prim>, k: usize, z: f32, turned: bool) {
    let n = p.len();
    let [cloth, band] = OVER[k];
    // the head on its cheek, and the hair over it
    prim(
        p,
        [0.42, -0.03, z + 0.11],
        [0.48, -0.03, z + 0.12],
        0.095,
        0.09,
        SKIN[k],
        Mat::Matte,
    );
    prim(
        p,
        [0.46, 0.03, z + 0.13],
        [0.53, 0.02, z + 0.14],
        0.1,
        0.09,
        HAIR[k],
        Mat::Matte,
    );
    if k % 2 == 1 {
        // (long, and all over the pillow)
        prim(
            p,
            [0.5, 0.06, z + 0.1],
            [0.44, 0.2, z + 0.06],
            0.07,
            0.035,
            HAIR[k],
            Mat::Matte,
        );
    }
    // a hand under the chin
    prim(
        p,
        [0.3, -0.16, z + 0.06],
        [0.37, -0.12, z + 0.08],
        0.04,
        0.045,
        SKIN[k],
        Mat::Matte,
    );
    // shoulder, hip, knees drawn up, feet: under the blanket
    for (a, b, r, q, col) in [
        (
            [0.24f32, 0.0f32],
            [0.02f32, 0.02f32],
            0.18f32,
            0.14f32,
            cloth,
        ),
        ([0.02, 0.02], [-0.16, 0.03], 0.145, 0.17, cloth),
        ([-0.16, 0.03], [-0.3, -0.13], 0.16, 0.11, cloth),
        ([-0.3, -0.13], [-0.48, 0.04], 0.1, 0.09, cloth),
        ([0.26, 0.0], [0.3, 0.0], 0.185, 0.17, band),
    ] {
        prim(
            p,
            [a[0], a[1], z + 0.05],
            [b[0], b[1], z + 0.05],
            r,
            q,
            col,
            Mat::Cloth,
        );
    }
    // (in a bed, with the feet to the headboard, which would hide the face)
    for q in &mut p[n..] {
        if turned {
            (q.a[0], q.b[0]) = (0.04 - q.a[0], 0.04 - q.b[0]);
        }
    }
}

pub(super) fn build(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
    let Some(k) = kind.checked_sub(P_ABED).filter(|&k| k < N_ABED) else {
        return false;
    };
    if k < 4 {
        // (the bed itself, exactly as it stands there by day)
        furniture::build(P_BED, p, b);
        prim(
            p,
            [-0.47, -0.17, 0.5],
            [-0.47, 0.17, 0.5],
            0.075,
            0.075,
            0xe8e0d0ff,
            Mat::Cloth,
        );
        sleeper(p, k, 0.46, true);
        return true;
    }
    let k = k - 4;
    // a pallet of straw, its ends frayed, a rolled coat for a pillow
    bx(
        b,
        [0.02, 0.0, 0.03],
        [0.64, 0.3, 0.03],
        0xb09850ff,
        Mat::Cloth,
    );
    for q in 0..6 {
        let y = -0.25 + 0.1 * q as f32;
        bx(
            b,
            [0.02, y, 0.062],
            [0.65, 0.012, 0.006],
            0x7c6630ff,
            Mat::Cloth,
        );
    }
    bx(
        b,
        [-0.16, 0.0, 0.075],
        [0.42, 0.27, 0.015],
        OVER[k][0],
        Mat::Cloth,
    );
    prim(
        p,
        [0.5, -0.17, 0.1],
        [0.5, 0.2, 0.1],
        0.075,
        0.07,
        0x8c7c64ff,
        Mat::Cloth,
    );
    // and what they put off, beside it
    for y in [-0.06f32, 0.06] {
        prim(
            p,
            [-0.52, -0.42 + y, 0.05],
            [-0.42, -0.42 + y, 0.05],
            0.045,
            0.04,
            0x4c3420ff,
            Mat::Matte,
        );
    }
    sleeper(p, k, 0.09, false);
    true
}
