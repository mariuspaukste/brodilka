//! The vines of Greyveil Abbey's vineyards (`world/monastery.rs`): each
//! tile a stretch of one row, the stock gnarled and old, trained along two
//! wires between stakes, in leaf and hung with dark grapes in late summer,
//! green in spring, bare canes in winter.

use super::*;

const STAKE: u32 = 0x5a4228ff;
const STOCK: u32 = 0x4a3424ff;
const WIRE: u32 = 0x6e6a66ff;
const LEAF: [u32; 3] = [0x4a6a2aff, 0x5a7a30ff, 0x3e5a26ff];
const GRAPE: [u32; 2] = [0x3e1a44ff, 0x55264eff];

fn ball(p: &mut Vec<Prim>, c: V3, r: f32, col: u32, mat: Mat) {
    prim(p, c, c, r, r, col, mat);
}

/// a vine: `v` 0 in fruit, 1 in leaf, 2 bare
fn vine(p: &mut Vec<Prim>, b: &mut Vec<BoxP>, v: usize) {
    // the stake at the row's end of this stretch, the two wires along it
    bx(
        b,
        [-0.46, 0.0, 0.62],
        [0.035, 0.035, 0.62],
        STAKE,
        Mat::Wood,
    );
    for z in [0.55f32, 0.98] {
        prim(
            p,
            [-0.5, 0.0, z],
            [0.5, 0.0, z],
            0.008,
            0.008,
            WIRE,
            Mat::Metal,
        );
    }
    // the old twisted stock and the arms trained along the low wire
    let (s0, s1, s2) = ([0.06f32, 0.0, 0.0], [0.0, 0.04, 0.28], [0.08, -0.02, 0.55]);
    prim(p, s0, s1, 0.055, 0.045, STOCK, Mat::Matte);
    prim(p, s1, s2, 0.045, 0.035, STOCK, Mat::Matte);
    prim(p, s2, [-0.5, 0.0, 0.57], 0.03, 0.022, STOCK, Mat::Matte);
    prim(p, s2, [0.5, 0.0, 0.56], 0.03, 0.022, STOCK, Mat::Matte);
    if v == 2 {
        // winter: the pruned canes standing up off the arms
        for k in 0..5 {
            let x = -0.4 + k as f32 * 0.2;
            prim(
                p,
                [x, 0.0, 0.57],
                [x + 0.05, (hsh(k, 41) - 0.5) * 0.1, 0.8 + hsh(k, 42) * 0.2],
                0.012,
                0.006,
                0x5a4030ff,
                Mat::Matte,
            );
        }
        return;
    }
    // the canopy: leaves up the wires and spilling either side
    for k in 0..16 {
        let x = -0.48 + (k % 8) as f32 * 0.135 + (hsh(k, 43) - 0.5) * 0.06;
        let side = if k < 8 { 1.0 } else { -1.0 };
        let z = 0.66 + hsh(k, 44) * 0.42;
        let r = 0.11 + hsh(k, 45) * 0.06;
        ball(
            p,
            [x, side * (0.05 + hsh(k, 46) * 0.07), z],
            r,
            LEAF[k % 3],
            Mat::Leaf,
        );
    }
    if v == 1 {
        return;
    }
    // late summer: dark bunches hanging under the leaves on both sides
    for k in 0..6 {
        let x = -0.38 + (k % 3) as f32 * 0.32 + (hsh(k, 47) - 0.5) * 0.08;
        let side = if k < 3 { 1.0 } else { -1.0 };
        let top = [x, side * 0.15, 0.62];
        for j in 0..9 {
            let row = match j {
                0..=3 => 0,
                4..=6 => 1,
                7 | 8 => 2,
                _ => 3,
            };
            let n = [4.0f32, 3.0, 2.0][row as usize];
            let col = j as f32 - [0.0, 4.0, 7.0][row as usize];
            let off = (col - (n - 1.0) * 0.5) * 0.045;
            let c = add(
                top,
                [off * 0.7, side * off * 0.5, -0.05 - row as f32 * 0.055],
            );
            ball(p, c, 0.032, GRAPE[(j + k) % 2], Mat::Matte);
        }
    }
}

pub(super) fn build(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
    match kind {
        k if (P_VINE..P_VINE + 3).contains(&k) => vine(p, b, k - P_VINE),
        _ => return false,
    }
    true
}
