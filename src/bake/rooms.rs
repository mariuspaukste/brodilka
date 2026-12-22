//! The things that set one room apart from another (`world/rooms.rs`),
//! modelled in local metres facing +x (their back to -x) like every prop:
//!
//! - a rocking cradle under its hood, for the nursery;
//! - a copper bath on claw feet, a towel over its rim;
//! - an upright loom, its warp weighted with clay, the cloth half woven;
//! - a folding screen of red lacquer, cranes and a mountain on its silk;
//! - a longcase clock, its brass pendulum showing through the glass;
//! - a tapestry on the wall: a hunt in the greenwood;
//! - a coffin on its trestles, shut, or with its lid slid aside.

use super::*;

/// where a thing hung on a wall has its back
const WALL: f32 = -0.47;

const OAK: u32 = 0x6a4628ff;
const OAK_DK: u32 = 0x3e2816ff;
const OAK_LT: u32 = 0x8a6440ff;
const WALNUT: u32 = 0x4a2c1cff;
const BRASS: u32 = 0xc89a48ff;
const COPPER: u32 = 0xb0683aff;
const COPPER_DK: u32 = 0x7a4426ff;
const IRON: u32 = 0x2e3034ff;
const LINEN: u32 = 0xd8d0b8ff;
const IVORY: u32 = 0xe8e0c8ff;
const LACQUER: u32 = 0x8a1c14ff;
const LACQUER_DK: u32 = 0x4a0e0aff;
const GOLD: u32 = 0xd0a040ff;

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
fn ball(p: &mut Vec<Prim>, c: V3, r: f32, color: u32, mat: Mat) {
    pr(p, c, c, r, r, color, mat);
}

pub(super) fn build(kind: usize, p: &mut Vec<Prim>, b: &mut Vec<BoxP>) -> bool {
    match kind {
        k if k == P_COFFIN || k == P_COFFIN + 1 => {
            const EBONY: u32 = 0x3a241aff;
            const EBONY_DK: u32 = 0x22140eff;
            const SILK: u32 = 0x7a1420ff;
            const SILK_LT: u32 = 0xa02430ff;
            // two trestles
            for x in [-0.3f32, 0.3] {
                bx(b, [x, 0.0, 0.05], [0.035, 0.24, 0.05], OAK_DK, Mat::Wood);
            }
            // widest at the shoulders, narrowing to the head and the foot:
            // (from, to, half its width)
            let parts = [
                (-0.5f32, -0.34f32, 0.19f32),
                (-0.34, 0.0, 0.25),
                (0.0, 0.28, 0.21),
                (0.28, 0.5, 0.16),
            ];
            let open = k != P_COFFIN;
            for (x0, x1, w) in parts {
                let (x, h) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0);
                bx(b, [x, 0.0, 0.22], [h, w, 0.12], EBONY, Mat::Wood);
                // brass along its foot
                bx(b, [x, 0.0, 0.115], [h, w + 0.008, 0.012], BRASS, Mat::Metal);
                if open {
                    // the silk within, the side of the bier dark about it
                    bx(b, [x, 0.0, 0.342], [h, w - 0.035, 0.006], SILK, Mat::Cloth);
                }
                // the lid, on it or slid off its near side and leaning there
                let (dy, z) = if open { (0.2, 0.37) } else { (0.0, 0.365) };
                bx(b, [x, dy, z], [h, w + 0.02, 0.026], EBONY_DK, Mat::Wood);
                bx(
                    b,
                    [x, dy, z + 0.035],
                    [h, w - 0.05, 0.014],
                    EBONY,
                    Mat::Wood,
                );
            }
            let (dy, z) = if open { (0.2, 0.425) } else { (0.0, 0.42) };
            // a brass cross on the lid, and handles
            bx(b, [-0.06, dy, z], [0.26, 0.018, 0.008], BRASS, Mat::Metal);
            bx(b, [-0.18, dy, z], [0.018, 0.1, 0.008], BRASS, Mat::Metal);
            for x in [-0.2f32, 0.14] {
                for s in [-1.0f32, 1.0] {
                    let y = s * if x < 0.0 { 0.27 } else { 0.23 };
                    pr(
                        p,
                        [x - 0.05, y, 0.22],
                        [x + 0.05, y, 0.22],
                        0.014,
                        0.014,
                        BRASS,
                        Mat::Metal,
                    );
                }
            }
            if open {
                // the pillow, dented
                pr(
                    p,
                    [-0.4, -0.1, 0.35],
                    [-0.4, 0.04, 0.35],
                    0.045,
                    0.045,
                    SILK_LT,
                    Mat::Cloth,
                );
            }
            true
        }
        P_CRADLE => {
            // the rockers, curved up at either end
            for y in [-0.2f32, 0.2] {
                pr(
                    p,
                    [-0.3, y, 0.05],
                    [0.3, y, 0.05],
                    0.03,
                    0.03,
                    OAK_DK,
                    Mat::Wood,
                );
                pr(
                    p,
                    [-0.3, y, 0.05],
                    [-0.42, y, 0.12],
                    0.03,
                    0.025,
                    OAK_DK,
                    Mat::Wood,
                );
                pr(
                    p,
                    [0.3, y, 0.05],
                    [0.42, y, 0.12],
                    0.03,
                    0.025,
                    OAK_DK,
                    Mat::Wood,
                );
                // posts up to the crib
                for x in [-0.22f32, 0.22] {
                    pr(p, [x, y, 0.06], [x, y, 0.2], 0.02, 0.02, OAK, Mat::Wood);
                }
            }
            // the crib: a floor, sides and ends, open above
            bx(b, [0.0, 0.0, 0.2], [0.32, 0.2, 0.015], OAK, Mat::Wood);
            for s in [-1.0f32, 1.0] {
                bx(b, [0.0, s * 0.2, 0.33], [0.32, 0.015, 0.13], OAK, Mat::Wood);
                bx(
                    b,
                    [s * 0.32, 0.0, 0.33],
                    [0.015, 0.2, 0.13],
                    OAK_LT,
                    Mat::Wood,
                );
                // a little carved rail along the top
                bx(
                    b,
                    [0.0, s * 0.2, 0.47],
                    [0.33, 0.022, 0.015],
                    OAK_DK,
                    Mat::Wood,
                );
            }
            // the hood over the head end (-x)
            bx(b, [-0.24, 0.0, 0.56], [0.09, 0.21, 0.015], OAK, Mat::Wood);
            for s in [-1.0f32, 1.0] {
                bx(
                    b,
                    [-0.24, s * 0.2, 0.5],
                    [0.09, 0.015, 0.07],
                    OAK,
                    Mat::Wood,
                );
            }
            // pillow and quilt, a sprig of lavender knotted on
            pr(
                p,
                [-0.22, -0.12, 0.27],
                [-0.22, 0.12, 0.27],
                0.06,
                0.06,
                LINEN,
                Mat::Cloth,
            );
            bx(
                b,
                [0.06, 0.0, 0.29],
                [0.22, 0.17, 0.04],
                0x6a7aa8ff,
                Mat::Cloth,
            );
            for i in 0..3 {
                bx(
                    b,
                    [-0.08 + i as f32 * 0.12, 0.0, 0.335],
                    [0.03, 0.17, 0.004],
                    0xe8d8a0ff,
                    Mat::Cloth,
                );
            }
            ball(p, [0.33, 0.12, 0.47], 0.025, 0x8a6ab0ff, Mat::Detail);
            true
        }
        P_TUB => {
            // a copper bath, its roll top, on four claw feet
            for (x, y) in [(-0.4f32, -0.2f32), (-0.4, 0.2), (0.4, -0.2), (0.4, 0.2)] {
                pr(
                    p,
                    [x, y, 0.0],
                    [x * 0.95, y * 0.95, 0.12],
                    0.04,
                    0.03,
                    IRON,
                    Mat::Metal,
                );
                ball(p, [x * 1.02, y * 1.04, 0.025], 0.035, IRON, Mat::Metal);
            }
            // its sides, hollow, and the floor of it
            for s in [-1.0f32, 1.0] {
                bx(
                    b,
                    [0.0, s * 0.24, 0.29],
                    [0.5, 0.025, 0.16],
                    COPPER,
                    Mat::Metal,
                );
                bx(
                    b,
                    [s * 0.48, 0.0, 0.29],
                    [0.025, 0.24, 0.16],
                    COPPER,
                    Mat::Metal,
                );
            }
            bx(
                b,
                [0.0, 0.0, 0.15],
                [0.48, 0.24, 0.02],
                COPPER_DK,
                Mat::Metal,
            );
            // the rim, rolled, and the water in it
            for s in [-1.0f32, 1.0] {
                pr(
                    p,
                    [-0.5, s * 0.26, 0.45],
                    [0.5, s * 0.26, 0.45],
                    0.03,
                    0.03,
                    0xd08a54ff,
                    Mat::Metal,
                );
                pr(
                    p,
                    [s * 0.5, -0.26, 0.45],
                    [s * 0.5, 0.26, 0.45],
                    0.03,
                    0.03,
                    0xd08a54ff,
                    Mat::Metal,
                );
            }
            bx(
                b,
                [0.0, 0.0, 0.36],
                [0.46, 0.22, 0.01],
                0x4a6a7aff,
                Mat::Metal,
            );
            bx(
                b,
                [0.1, -0.05, 0.371],
                [0.18, 0.06, 0.002],
                0x8aa8b4ff,
                Mat::Metal,
            );
            // the taps at its foot
            pr(
                p,
                [-0.5, 0.0, 0.45],
                [-0.5, 0.0, 0.62],
                0.02,
                0.02,
                BRASS,
                Mat::Metal,
            );
            pr(
                p,
                [-0.5, 0.0, 0.62],
                [-0.42, 0.0, 0.6],
                0.018,
                0.015,
                BRASS,
                Mat::Metal,
            );
            // a towel over the rim
            bx(
                b,
                [0.25, 0.28, 0.35],
                [0.12, 0.012, 0.12],
                LINEN,
                Mat::Cloth,
            );
            bx(
                b,
                [0.25, 0.24, 0.47],
                [0.12, 0.05, 0.012],
                LINEN,
                Mat::Cloth,
            );
            true
        }
        P_LOOM => {
            // an upright loom against the wall: two posts, the cloth beam
            // over them, the warp hanging down, weighted with clay
            let (x0, top) = (-0.2f32, 1.75f32);
            for y in [-0.48f32, 0.48] {
                pr(
                    p,
                    [x0 - 0.12, y, 0.0],
                    [x0, y, top],
                    0.04,
                    0.035,
                    OAK_DK,
                    Mat::Wood,
                );
            }
            pr(
                p,
                [x0, -0.55, top],
                [x0, 0.55, top],
                0.05,
                0.05,
                OAK,
                Mat::Wood,
            );
            // the woven cloth, wound down from the beam: bands of colour
            let bands = [
                0x7a2a20ffu32,
                0xc8a850ff,
                0x2a3a6aff,
                0x7a2a20ff,
                0xd8d0b8ff,
            ];
            for (k, &c) in bands.iter().enumerate() {
                let z = top - 0.08 - k as f32 * 0.12;
                bx(b, [x0 + 0.02, 0.0, z], [0.012, 0.42, 0.06], c, Mat::Cloth);
            }
            // the heddle rod across, and the warp threads below the cloth
            pr(
                p,
                [x0 + 0.05, -0.46, 0.95],
                [x0 + 0.05, 0.46, 0.95],
                0.015,
                0.015,
                OAK_LT,
                Mat::Wood,
            );
            for k in 0..13 {
                let y = -0.4 + k as f32 * (0.8 / 12.0);
                pr(
                    p,
                    [x0 + 0.02, y, top - 0.68],
                    [x0 + 0.03, y, 0.28],
                    0.004,
                    0.004,
                    0xd8ccaaff,
                    Mat::Matte,
                );
                // a loom weight at the foot of each thread
                ball(p, [x0 + 0.03, y, 0.24], 0.032, 0x8a5a3aff, Mat::Matte);
            }
            // a shuttle and a basket of wool before it
            pr(
                p,
                [x0 + 0.1, -0.2, 0.85],
                [x0 + 0.1, 0.1, 0.85],
                0.018,
                0.012,
                OAK_LT,
                Mat::Wood,
            );
            bx(
                b,
                [0.3, 0.25, 0.1],
                [0.12, 0.12, 0.1],
                0x8a6a3aff,
                Mat::Wood,
            );
            for (dy, c) in [
                (-0.04f32, 0xe8e0c8ffu32),
                (0.05, 0x7a2a20ff),
                (0.0, 0x2a3a6aff),
            ] {
                ball(p, [0.3 + dy, 0.25 - dy, 0.22], 0.06, c, Mat::Cloth);
            }
            true
        }
        P_SCREEN => {
            // four leaves of red lacquer standing in a zigzag, silk panels
            // painted with a mountain and cranes
            let n = 4;
            let wl = 0.27f32;
            let h = 1.55f32;
            for k in 0..n {
                let y = -0.4 + k as f32 * wl;
                let yaw = if k % 2 == 0 { 0.28 } else { -0.28 };
                let xc = -0.05 + if k % 2 == 0 { 0.03 } else { -0.03 };
                // the frame
                byaw(
                    b,
                    [xc, y, h * 0.5 + 0.06],
                    [0.025, wl * 0.5, h * 0.5],
                    yaw,
                    LACQUER,
                    Mat::Wood,
                );
                byaw(
                    b,
                    [xc, y, 0.05],
                    [0.03, wl * 0.5 + 0.01, 0.05],
                    yaw,
                    LACQUER_DK,
                    Mat::Wood,
                );
                byaw(
                    b,
                    [xc, y, h + 0.1],
                    [0.03, wl * 0.5 + 0.01, 0.03],
                    yaw,
                    LACQUER_DK,
                    Mat::Wood,
                );
                // the silk, and on it its part of the picture
                let face = xc + 0.03;
                byaw(
                    b,
                    [face, y, h * 0.5 + 0.1],
                    [0.008, wl * 0.42, h * 0.4],
                    yaw,
                    0xe8dcb8ff,
                    Mat::Matte,
                );
                // a far mountain across the middle leaves, ink-grey
                if k == 1 || k == 2 {
                    let peak = if k == 1 { 0.5 } else { 0.38 };
                    byaw(
                        b,
                        [face + 0.006, y, h * peak + 0.25],
                        [0.004, wl * 0.3, 0.14],
                        yaw,
                        0x6a7078ff,
                        Mat::Matte,
                    );
                }
                // a crane, white with a red crown
                if k == 0 || k == 3 {
                    byaw(
                        b,
                        [face + 0.006, y, h * 0.62],
                        [0.004, 0.05, 0.025],
                        yaw,
                        0xf8f8f0ff,
                        Mat::Matte,
                    );
                    byaw(
                        b,
                        [face + 0.007, y + 0.04, h * 0.66],
                        [0.004, 0.012, 0.012],
                        yaw,
                        0xc81810ff,
                        Mat::Matte,
                    );
                }
                // gilt hinges between the leaves
                if k > 0 {
                    ball(p, [xc, y - wl * 0.5, h * 0.3], 0.018, GOLD, Mat::Metal);
                    ball(p, [xc, y - wl * 0.5, h * 0.8], 0.018, GOLD, Mat::Metal);
                }
            }
            true
        }
        P_CLOCK => {
            // a longcase clock: plinth, the trunk with its glass and the
            // pendulum's brass bob, the hood with the dial, finials
            bx(b, [-0.2, 0.0, 0.14], [0.17, 0.24, 0.14], WALNUT, Mat::Wood);
            bx(b, [-0.2, 0.0, 0.95], [0.13, 0.18, 0.68], WALNUT, Mat::Wood);
            bx(b, [-0.2, 0.0, 1.85], [0.16, 0.22, 0.22], WALNUT, Mat::Wood);
            bx(b, [-0.2, 0.0, 2.1], [0.17, 0.23, 0.03], OAK_DK, Mat::Wood);
            for y in [-0.17f32, 0.0, 0.17] {
                ball(p, [-0.2, y, 2.18], 0.035, GOLD, Mat::Metal);
            }
            // the trunk door's glass, and the pendulum behind it
            bx(
                b,
                [-0.065, 0.0, 0.95],
                [0.01, 0.1, 0.45],
                0x1a2228ff,
                Mat::Metal,
            );
            pr(
                p,
                [-0.06, 0.0, 1.35],
                [-0.06, 0.02, 0.72],
                0.006,
                0.006,
                BRASS,
                Mat::Metal,
            );
            pr(
                p,
                [-0.055, 0.02, 0.68],
                [-0.05, 0.02, 0.7],
                0.06,
                0.06,
                BRASS,
                Mat::Metal,
            );
            // the dial: ivory, its hours in black, two hands
            pr(
                p,
                [-0.04, 0.0, 1.86],
                [-0.035, 0.0, 1.86],
                0.15,
                0.15,
                BRASS,
                Mat::Metal,
            );
            pr(
                p,
                [-0.033, 0.0, 1.86],
                [-0.03, 0.0, 1.86],
                0.12,
                0.12,
                IVORY,
                Mat::Bone,
            );
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                ball(
                    p,
                    [-0.028, a.cos() * 0.1, 1.86 + a.sin() * 0.1],
                    0.008,
                    0x101010ff,
                    Mat::Detail,
                );
            }
            pr(
                p,
                [-0.026, 0.0, 1.86],
                [-0.026, 0.05, 1.92],
                0.007,
                0.006,
                0x101010ff,
                Mat::Detail,
            );
            pr(
                p,
                [-0.026, 0.0, 1.86],
                [-0.026, -0.07, 1.84],
                0.006,
                0.005,
                0x101010ff,
                Mat::Detail,
            );
            true
        }
        P_TAPESTRY => {
            // a hanging on the wall from a pole: a hunt in the greenwood,
            // a stag before the hounds, a border of red and gold
            let (w, h, zc) = (1.05f32, 1.25f32, 1.35f32);
            let x = WALL + 0.03;
            pr(
                p,
                [WALL + 0.06, -w * 0.58, zc + h * 0.5 + 0.04],
                [WALL + 0.06, w * 0.58, zc + h * 0.5 + 0.04],
                0.022,
                0.022,
                OAK_DK,
                Mat::Wood,
            );
            for s in [-1.0f32, 1.0] {
                ball(
                    p,
                    [WALL + 0.06, s * w * 0.6, zc + h * 0.5 + 0.04],
                    0.035,
                    BRASS,
                    Mat::Metal,
                );
            }
            let (cols, rows) = (10usize, 12usize);
            let (cw, ch) = (w / cols as f32, h / rows as f32);
            for j in 0..rows {
                for i in 0..cols {
                    let (u, v) = (
                        (i as f32 + 0.5) / cols as f32,
                        (j as f32 + 0.5) / rows as f32,
                    );
                    let border = i == 0 || j == 0 || i == cols - 1 || j == rows - 1;
                    let c = if border {
                        if (i + j) % 2 == 0 {
                            0x8a2418ff
                        } else {
                            0xc89a3aff
                        }
                    } else if v < 0.28 {
                        // the forest floor
                        if (i * 3 + j) % 4 == 0 {
                            0x6a7a2aff
                        } else {
                            0x3a4a1eff
                        }
                    } else if (0.35..0.6).contains(&v) && (0.3..0.62).contains(&u) {
                        // the stag
                        if v > 0.52 && (u < 0.4 || u > 0.52) {
                            0x2a4a24ff
                        } else {
                            0x9a6a3aff
                        }
                    } else if v > 0.6 && (0.32..0.36).contains(&u)
                        || v > 0.6 && (0.54..0.58).contains(&u)
                    {
                        // its antlers
                        if v < 0.72 {
                            0xd8c8a0ff
                        } else {
                            0x2a4a24ff
                        }
                    } else if v < 0.42 && (0.72..0.9).contains(&u) {
                        // a hound
                        0xd8d0c0ff
                    } else if v > 0.78 {
                        // the leaves overhead
                        if (i + j * 2) % 3 == 0 {
                            0x4a6a2aff
                        } else {
                            0x2a4024ff
                        }
                    } else {
                        0x2a4a24ff
                    };
                    bx(
                        b,
                        [
                            x,
                            -w * 0.5 + cw * (i as f32 + 0.5),
                            zc - h * 0.5 + ch * (j as f32 + 0.5),
                        ],
                        [0.012, cw * 0.5, ch * 0.5],
                        c,
                        Mat::Cloth,
                    );
                }
            }
            // a fringe along the foot
            for k in 0..9 {
                let y = -w * 0.45 + k as f32 * (w * 0.9 / 8.0);
                pr(
                    p,
                    [x, y, zc - h * 0.5],
                    [x + 0.005, y, zc - h * 0.5 - 0.08],
                    0.008,
                    0.006,
                    0xc89a3aff,
                    Mat::Cloth,
                );
            }
            true
        }
        _ => false,
    }
}
