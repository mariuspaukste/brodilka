//! The walking trees of the old woods (`game/treefolk.rs`): tree-folk as
//! tall as an oak, a bark-clad trunk striding on two root-legs, long
//! branch-arms with twig fingers, a face in the bark (deep-set eyes with a
//! green glimmer under a heavy brow, a crack of a mouth and a beard of grey
//! moss) and a crown of leaves on the head, built of clumps like the oaks'.
//!
//! It walks slowly, swaying, the roots of each foot lifting and spreading
//! again. It strikes by raising one great arm and bringing it down like a
//! falling bough. Struck, it rocks back; slain, it topples like a felled
//! tree.
//!
//! The look's `skin` is the bark, `hair` the leaves (0: bare for the
//! winter, with snow on the twigs), `beard` the moss, and `bulk` picks one
//! of a few shapes, so no two in a wood are quite alike.

use super::trees::{clump, twigs};
use super::*;
use std::f32::consts::{PI, TAU};

/// how many shapes the tree-folk come in (`Look::bulk`)
pub const SHAPES: u8 = 3;

/// A root-leg from the hip through the knee to the foot, its roots spread
/// out over the ground from the foot (curled under while it is lifted).
fn leg(v: &mut Vec<Prim>, hip: V3, knee: V3, foot: V3, lift: f32, bark: u32, seed: usize) {
    let dark = shade_col(bark, 0.8);
    prim(v, hip, knee, 0.105, 0.085, bark, Mat::Wood);
    prim(v, knee, foot, 0.085, 0.07, bark, Mat::Wood);
    // a burl on the knee
    prim(v, knee, knee, 0.095, 0.095, dark, Mat::Wood);
    for k in 0..4 {
        let a = (k as f32 - 1.5) * 0.7 + (hsh(k, seed) - 0.5) * 0.4;
        let l = 0.2 + hsh(k, seed + 1) * 0.08;
        let curl = 1.0 - lift * 3.0;
        let tip = [
            foot[0] + a.cos() * l * curl.max(0.35),
            foot[1] + a.sin() * l * curl.max(0.35),
            (foot[2] - 0.05 - lift * 0.4).max(0.0),
        ];
        prim(
            v,
            add(foot, [0.0, 0.0, 0.02]),
            tip,
            0.06,
            0.018,
            dark,
            Mat::Wood,
        );
    }
}

/// A branch-arm from the shoulder through the elbow to the hand, three
/// twig fingers spread from the hand and a tuft of leaves at the elbow.
#[allow(clippy::too_many_arguments)]
fn arm(
    v: &mut Vec<Prim>,
    sh: V3,
    el: V3,
    hand: V3,
    bark: u32,
    leaves: &[u32],
    side: f32,
    seed: usize,
) {
    prim(v, sh, el, 0.075, 0.06, bark, Mat::Wood);
    prim(v, el, hand, 0.06, 0.045, bark, Mat::Wood);
    let d = [hand[0] - el[0], hand[1] - el[1], hand[2] - el[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-3);
    let u = mul(d, 1.0 / len);
    for k in 0..3 {
        let spread = (k as f32 - 1.0) * 0.35;
        let dir = add(rotz(u, spread * side), [0.0, 0.0, (k as f32 - 1.0) * 0.12]);
        let tip = add(hand, mul(dir, 0.17 + hsh(k, seed) * 0.05));
        prim(v, hand, tip, 0.03, 0.01, bark, Mat::Wood);
    }
    // a twig sprouting from the elbow, with leaves on it
    let sprig = add(el, [-0.05, side * 0.1, 0.16]);
    prim(v, el, sprig, 0.025, 0.01, bark, Mat::Wood);
    if !leaves.is_empty() {
        clump(v, sprig, 0.09, 9, 0.04, leaves, seed + 5);
    }
}

pub(super) fn walking_tree(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let mut v = vec![];
    let bark = look.skin;
    let dark = shade_col(bark, 0.62);
    let pale = shade_col(bark, 1.3);
    let moss = if look.beard != 0 {
        look.beard
    } else {
        0x6a7458ff
    };
    let shape = (look.bulk % SHAPES) as usize;
    let seed = 300 + shape * 17;
    // the leaves, darkest to lightest, from the one colour
    let leaves: Vec<u32> = if look.hair == 0 {
        vec![]
    } else {
        [0.62, 0.76, 0.9, 1.04, 1.2]
            .iter()
            .map(|&k| shade_col(look.hair, k))
            .collect()
    };
    let (ph, lunge, recoil, die, crouch) = creature_phase(a, f, n);
    let p = if n > 1 {
        f as f32 / (n - 1) as f32
    } else {
        0.0
    };
    // a slow stride: one foot at a time, the body swaying over it
    let walking = matches!(a, Anim::Walk | Anim::Run);
    let stride = if walking { 0.2 } else { 0.0 };
    let sway = if walking { 0.035 * ph.sin() } else { 0.0 };
    // breathing, or the creak of a tree in the wind
    let idle = if a == Anim::Idle {
        0.012 * (p * PI).sin()
    } else {
        0.0
    };
    let bob = if walking {
        0.025 * (ph * 2.0).cos().abs()
    } else {
        0.0
    };
    let tall = 1.0 + (shape as f32 - 1.5) * 0.05;
    let lean = 0.06 + crouch * 0.05 + lunge * 0.12 - recoil * 0.14;
    let hip_z = 0.75 * tall - crouch * 0.04 + bob;
    let hips = [0.0, sway, hip_z];
    // the legs
    for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let q = ph + k as f32 * PI;
        let (step, lift) = if walking {
            (stride * q.sin(), 0.09 * q.cos().max(0.0))
        } else {
            (0.0, 0.0)
        };
        let hip = add(hips, [0.0, s * 0.13, -0.02]);
        let foot = [step + crouch * 0.05 * s, s * 0.22, lift];
        let knee = [
            (hip[0] + foot[0]) / 2.0 + 0.08 + lift * 0.6,
            (hip[1] + foot[1]) / 2.0 + s * 0.04,
            (hip[2] + foot[2]) / 2.0,
        ];
        leg(&mut v, hip, knee, foot, lift, bark, seed + k * 11);
    }
    // the trunk, bending forward over the hips
    let chest = add(hips, [lean * 0.6, 0.0, 0.62 * tall + idle]);
    let neck = add(chest, [lean * 0.35, 0.0, 0.3 * tall]);
    prim(&mut v, hips, chest, 0.2, 0.17, bark, Mat::Wood);
    prim(&mut v, chest, neck, 0.17, 0.14, bark, Mat::Wood);
    // ridges of bark down the trunk, and a pale scar where a bough came off
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU + 0.4;
        let o = [a.cos() * 0.17, a.sin() * 0.17, 0.0];
        prim(
            &mut v,
            add(hips, add(o, [0.0, 0.0, 0.05])),
            add(chest, mul(o, 0.85)),
            0.045,
            0.035,
            shade_col(bark, 0.85 + 0.1 * (k % 2) as f32),
            Mat::Wood,
        );
    }
    let scar = add(lerp3(hips, chest, 0.55), [0.1, -0.13, 0.0]);
    prim(&mut v, scar, scar, 0.04, 0.04, pale, Mat::Wood);
    // the face, high on the trunk facing forward: a heavy brow over two
    // deep-set eyes with a green glimmer, a long nose like a burl, a crack
    // of a mouth and a beard of grey moss hanging over the chest
    let face = add(lerp3(chest, neck, 0.55), [0.13, 0.0, 0.0]);
    let brow = add(face, [0.04, 0.0, 0.07]);
    prim(
        &mut v,
        add(brow, [0.0, -0.1, -0.01]),
        add(brow, [0.0, 0.1, -0.01]),
        0.045,
        0.045,
        shade_col(bark, 1.1),
        Mat::Wood,
    );
    let glow = if die > 0.5 { 0x202010ff } else { 0xd8f070ff };
    for s in [-1.0f32, 1.0] {
        let e = add(face, [0.04, s * 0.06, 0.025]);
        prim(&mut v, e, e, 0.032, 0.032, 0x120c08ff, Mat::Matte);
        let g = add(e, [0.02, 0.0, 0.0]);
        prim(&mut v, g, g, 0.014, 0.014, glow, Mat::Detail);
    }
    let nose = add(face, [0.07, 0.0, -0.01]);
    prim(
        &mut v,
        nose,
        add(nose, [0.05, 0.0, -0.06]),
        0.035,
        0.022,
        pale,
        Mat::Wood,
    );
    let mouth = add(face, [0.06, 0.0, -0.1]);
    let open = if a == Anim::Attack || a == Anim::Cast {
        0.02 * lunge.max(0.5)
    } else {
        0.0
    };
    prim(
        &mut v,
        add(mouth, [0.0, -0.05, 0.0]),
        add(mouth, [0.0, 0.05, 0.0]),
        0.014 + open,
        0.014 + open,
        0x140c08ff,
        Mat::Matte,
    );
    // the beard: a ragged hank of moss, thick under the mouth and hanging
    // in uneven tails, some longer than others
    let swing = sway * 2.0 - lunge * 0.06;
    let root = add(mouth, [-0.02, 0.0, -0.05]);
    prim(
        &mut v,
        add(root, [0.0, -0.05, 0.02]),
        add(root, [0.0, 0.05, 0.02]),
        0.05,
        0.05,
        shade_col(moss, 0.8),
        Mat::Matte,
    );
    for k in 0..4 {
        let y = (k as f32 - 1.5) * 0.045 + (hsh(k, seed + 2) - 0.5) * 0.02;
        let top = add(root, [0.0, y, 0.0]);
        let len = 0.12 + hsh(k, seed + 3) * 0.2;
        let tip = add(top, [0.03 + swing, y * 0.5, -len]);
        let tone = 0.8 + 0.25 * hsh(k, seed + 4);
        prim(
            &mut v,
            top,
            tip,
            0.04,
            0.012,
            shade_col(moss, tone),
            Mat::Matte,
        );
    }
    // the arms: long branches, hanging low; in the attack the right one
    // rises overhead and comes down like a falling bough
    for s in [-1.0f32, 1.0] {
        let right = s > 0.0;
        let sh = add(lerp3(chest, neck, 0.6), [-0.02, s * 0.17, 0.0]);
        let swing = if walking {
            -0.12 * (ph + if right { 0.0 } else { PI }).sin()
        } else {
            0.0
        };
        let (el, hand) = if right && a == Anim::Attack {
            // wound up behind the head, then down before it
            let up = (1.0 - p * 1.6).max(0.0);
            let down = ((p - 0.35) / 0.65).clamp(0.0, 1.0);
            let el = add(
                sh,
                [
                    0.1 + down * 0.2 - up * 0.1,
                    0.12,
                    0.3 * up + 0.12 - down * 0.25,
                ],
            );
            let hand = add(
                el,
                [0.15 + down * 0.3 - up * 0.2, 0.0, 0.4 * up - down * 0.25],
            );
            (el, hand)
        } else if a == Anim::Cast {
            // arms raised: the tree-folk's war-cry
            let el = add(sh, [0.08, s * 0.18, 0.18]);
            (el, add(el, [0.06, s * 0.08, 0.32]))
        } else {
            let rec = recoil * 0.12;
            let el = add(sh, [0.04 + swing - rec, s * 0.17, -0.32]);
            let hand = add(
                el,
                [
                    0.1 + swing * 1.4 - rec,
                    s * 0.06,
                    -0.3 + crouch * 0.08 + idle,
                ],
            );
            (el, hand)
        };
        arm(
            &mut v,
            sh,
            el,
            hand,
            bark,
            &leaves,
            s,
            seed + if right { 1 } else { 2 },
        );
    }
    // the crown: a few clumps of leaves upon the head, like an oak's but
    // smaller, with twigs reaching up through them; bare in the winter
    let head = add(neck, [0.0, 0.0, 0.06]);
    prim(&mut v, neck, head, 0.14, 0.11, bark, Mat::Wood);
    let crown = add(head, [lean * 0.4 - 0.03, sway * 0.6, 0.26 * tall]);
    let nc = 4 + shape % 2;
    let mut clumps = vec![(crown, 0.24 + shape as f32 * 0.01)];
    for k in 0..nc {
        let a = k as f32 / nc as f32 * TAU + hsh(k, seed + 7) * 0.8 + shape as f32;
        let d = 0.22 + hsh(k, seed + 8) * 0.08;
        let z = -0.06 + hsh(k, seed + 9) * 0.14;
        let r = 0.15 + hsh(k, seed + 10) * 0.06;
        clumps.push((add(crown, [a.cos() * d * 0.8, a.sin() * d, z]), r));
    }
    for (k, &(c, r)) in clumps.iter().enumerate() {
        let end = lerp3(head, c, 0.75);
        prim(&mut v, head, end, 0.05, 0.022, bark, Mat::Wood);
        if leaves.is_empty() {
            twigs(&mut v, end, c, r, bark, seed * 31 + k * 7, 0.7, true);
        } else {
            let n = (r * r * 700.0) as usize;
            clump(&mut v, c, r, n.max(10), 0.05, &leaves, seed * 31 + k);
        }
    }
    let _ = dark;
    Figure {
        prims: v,
        boxes: vec![],
        // falls back like a felled tree
        pitch: 1.45 * die * die,
        roll: 0.15 * die,
        lift: 0.0,
    }
}
