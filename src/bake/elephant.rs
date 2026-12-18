//! The elephants of the southern lowlands (`game/elephant.rs`): the
//! eastern kind, a high domed head with twin bumps over the brow, a back
//! that rises to a hump in the middle, small ears with pale freckled
//! edges, and a long trunk. A bull carries a pair of tusks (`Look::tusks`);
//! a calf is a cow drawn small (`Look::scale`).
//!
//! It walks in the elephant's slow amble, one leg after another down each
//! side, the trunk swinging; at a run (its charge) the ears go out, the head
//! comes up and the trunk curls. `Idle` is the ears fanning, `Look` its meal:
//! the trunk reaching down, curling round a tuft of grass and lifting it to
//! the mouth. `Stance` is its warning, ears spread and trunk raised; its
//! `Attack` rears on its hind legs and stamps down. It falls on its side
//! when it dies.
//!
//! The look's `skin` is its hide, `body` the darker grey of its ears and the
//! backs of its legs, `legs` the dried mud caked up to its knees, `patch`
//! the pale pink of its freckles.

use super::*;
use std::f32::consts::{PI, TAU};

/// a bull's tusks
const IVORY: u32 = 0xe4d8b8ff;
/// the nails round the front of each foot
const NAIL: u32 = 0xb8ac94ff;

/// `a` blended `t` of the way to `b`
fn mix_col(a: u32, b: u32, t: f32) -> u32 {
    let ch = |sh: u32| {
        let (x, y) = (((a >> sh) & 255) as f32, ((b >> sh) & 255) as f32);
        ((x + (y - x) * t).round() as u32) << sh
    };
    ch(24) | ch(16) | ch(8) | (a & 255)
}

/// `d` turned about the y axis: positive `n` tips its front down
fn nod(d: V3, n: f32) -> V3 {
    let (s, c) = n.sin_cos();
    [d[0] * c + d[2] * s, d[1], -d[0] * s + d[2] * c]
}

/// The trunk from `root`, in segments: it starts out `a0` from hanging
/// straight down (towards the front, positive) and every segment turns by
/// `curl` more (positive curls it forward and up, negative back under
/// towards the mouth). `sway` swings it to the side. Returns its tip.
#[allow(clippy::too_many_arguments)]
fn trunk(
    v: &mut Vec<Prim>,
    root: V3,
    len: f32,
    a0: f32,
    curl: f32,
    sway: f32,
    skin: u32,
    freckle: u32,
) -> V3 {
    const SEGS: usize = 8;
    let step = len / SEGS as f32;
    let mut p = root;
    let mut ang = a0;
    for k in 0..SEGS {
        let t = k as f32 / SEGS as f32;
        let d = [ang.sin(), sway * 0.12, -ang.cos()];
        let q = add(p, mul(d, step));
        let (r0, r1) = (0.17 - 0.1 * t, 0.17 - 0.1 * (t + 1.0 / SEGS as f32));
        // pale freckles about the root of the trunk
        let col = if k == 1 { freckle } else { skin };
        prim(v, p, q, r0, r1, col, Mat::Matte);
        // the rings of its wrinkles
        if k % 2 == 1 {
            let m = lerp3(p, q, 0.5);
            prim(
                v,
                m,
                m,
                r0 * 1.04,
                r0 * 1.04,
                shade_col(col, 0.9),
                Mat::Matte,
            );
        }
        p = q;
        ang += curl;
    }
    // the fingered tip
    prim(
        v,
        p,
        add(p, [0.0, 0.0, 0.0]),
        0.065,
        0.065,
        freckle,
        Mat::Matte,
    );
    p
}

/// An ear on side `s`, against the head at `root`: a fan of skin hanging
/// down behind the eye, `fan` (0 laid back on the neck, 1 spread out
/// wide) turning it out from the head.
fn ear(v: &mut Vec<Prim>, root: V3, s: f32, fan: f32, size: f32, dark: u32, freckle: u32) {
    let a = s * (0.2 + 1.15 * fan);
    let pt = |d: V3| add(root, rotz(mul([d[0], s * d[1], d[2]], size), a));
    let rim = [
        pt([0.02, 0.05, 0.1]),
        pt([-0.14, 0.06, 0.08]),
        pt([-0.27, 0.05, -0.06]),
        pt([-0.28, 0.04, -0.26]),
        pt([-0.18, 0.03, -0.42]),
        pt([-0.06, 0.02, -0.5]),
    ];
    // the flap itself, filled in from the root
    for (k, &r) in rim.iter().enumerate() {
        let edge = if k >= 3 { freckle } else { dark };
        let mid = lerp3(root, r, 0.55);
        prim(v, root, mid, 0.1 * size, 0.11 * size, dark, Mat::Matte);
        prim(v, mid, r, 0.11 * size, 0.07 * size, edge, Mat::Matte);
    }
    for w in rim.windows(2) {
        prim(
            v,
            w[0],
            w[1],
            0.07 * size,
            0.07 * size,
            shade_col(dark, 0.85),
            Mat::Matte,
        );
    }
}

/// A leg from its top through the knee to the foot: a thick grey column,
/// mud to the knee, a round foot with pale nails at the front.
fn leg(v: &mut Vec<Prim>, top: V3, knee: V3, foot: V3, r: f32, skin: u32, mud: u32) {
    prim(v, top, knee, r * 1.25, r, skin, Mat::Matte);
    prim(v, knee, foot, r, r * 0.95, mud, Mat::Matte);
    let pad = add(foot, [0.02, 0.0, -0.02]);
    prim(v, foot, pad, r * 1.02, r * 1.08, mud, Mat::Matte);
    for k in [-1.0f32, 0.0, 1.0] {
        let n = add(pad, [r * 0.95, k * r * 0.55, -r * 0.45]);
        prim(v, n, n, r * 0.22, r * 0.22, NAIL, Mat::Detail);
    }
}

pub(super) fn elephant(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let mut v = vec![];
    let skin = look.skin;
    let dark = look.body;
    let mud = look.legs;
    let freckle = look.patch;
    let bull = look.tusks;
    let (ph, lunge, recoil, die, _) = creature_phase(a, f, n);
    let lp = f as f32 / n.max(1) as f32;
    let gait = matches!(a, Anim::Walk | Anim::Run);
    let run = a == Anim::Run;
    let rear = if a == Anim::Attack { lunge } else { 0.0 };

    // the body: the hump of the back between hips and shoulders, which
    // rise as it rears
    let bob = if gait {
        (if run { 0.05 } else { 0.025 }) * (2.0 * ph).cos()
    } else {
        0.0
    };
    let dx = -0.22 - recoil * 0.1;
    let hip = [-0.42 + dx, 0.0, 1.42 + bob - rear * 0.12];
    let sho = [0.38 + dx, 0.0, 1.48 + bob + rear * 0.5];
    prim(&mut v, hip, sho, 0.52, 0.56, skin, Mat::Matte);
    let mid = lerp3(hip, sho, 0.5);
    // the back rises to a hump in the middle, and slopes to the tail
    prim(
        &mut v,
        add(mid, [0.0, 0.0, 0.2]),
        add(mid, [0.0, 0.0, 0.2]),
        0.44,
        0.44,
        skin,
        Mat::Matte,
    );
    // the belly sags, the rump falls away round
    prim(
        &mut v,
        add(mid, [-0.1, 0.0, -0.12]),
        add(mid, [0.15, 0.0, -0.14]),
        0.48,
        0.48,
        skin,
        Mat::Matte,
    );
    prim(
        &mut v,
        add(hip, [-0.14, 0.0, -0.08]),
        add(hip, [-0.14, 0.0, -0.06]),
        0.48,
        0.48,
        skin,
        Mat::Matte,
    );
    // the dust of its last bath, dried grey-brown over the back
    let dust = mix_col(skin, mud, 0.45);
    prim(
        &mut v,
        add(mid, [-0.3, 0.0, 0.43]),
        add(mid, [0.2, 0.0, 0.44]),
        0.22,
        0.22,
        dust,
        Mat::Matte,
    );

    // the head: high and domed, carried out before the shoulders
    let (fan, hn) = match a {
        Anim::Idle => ([0.1, 0.4][f.min(1)], 0.0),
        Anim::Look => (0.15 + 0.2 * (lp * TAU).sin().abs(), 0.18),
        Anim::Walk => (0.15 + 0.08 * ph.sin(), 0.04 + 0.03 * (2.0 * ph).sin()),
        Anim::Run => (0.85, -0.12),
        Anim::Stance => ([0.9, 1.0][f.min(1)], -0.25),
        Anim::Attack => (
            0.95,
            -0.35 * lunge + 0.3 * (1.0 - lunge) * (lp > 0.5) as i32 as f32,
        ),
        Anim::Hit => (0.8, -0.3 * recoil),
        Anim::Die => (0.3, 0.3 * die),
        _ => (0.2, 0.0),
    };
    let h = add(sho, [0.5, 0.0, 0.18 - hn * 0.3]);
    let at = |d: V3| add(h, nod(d, hn));
    // the neck, thick and short
    prim(
        &mut v,
        add(sho, [0.15, 0.0, 0.1]),
        h,
        0.5,
        0.4,
        skin,
        Mat::Matte,
    );
    prim(&mut v, h, h, 0.4, 0.4, skin, Mat::Matte);
    // the twin domes over the brow, the forehead, the lower lip
    for s in [-1.0f32, 1.0] {
        let d = at([0.0, s * 0.13, 0.32]);
        prim(&mut v, d, d, 0.23, 0.23, skin, Mat::Matte);
    }
    let brow = at([0.2, 0.0, 0.1]);
    prim(
        &mut v,
        brow,
        add(brow, [0.0, 0.0, -0.12]),
        0.3,
        0.26,
        skin,
        Mat::Matte,
    );
    let lip = at([0.18, 0.0, -0.32]);
    prim(
        &mut v,
        lip,
        add(lip, [0.04, 0.0, -0.02]),
        0.12,
        0.1,
        shade_col(freckle, 0.85),
        Mat::Matte,
    );
    // freckled about the brow and the base of the trunk
    for (x, y, z) in [(0.42, 0.08, 0.0), (0.4, -0.12, 0.08), (0.44, 0.0, -0.14)] {
        let p = at([x, y, z]);
        prim(&mut v, p, p, 0.05, 0.05, freckle, Mat::Matte);
    }
    // the eyes, small and deep set
    for s in [-1.0f32, 1.0] {
        let e = at([0.3, s * 0.27, 0.06]);
        prim(&mut v, e, e, 0.032, 0.032, 0x1a1210ff, Mat::Detail);
    }
    // the ears
    for s in [-1.0f32, 1.0] {
        ear(
            &mut v,
            at([-0.08, s * 0.36, 0.12]),
            s,
            fan,
            1.7,
            dark,
            freckle,
        );
    }
    // the tusks of a bull, out and up from under the lip
    if bull {
        for s in [-1.0f32, 1.0] {
            let r0 = at([0.3, s * 0.14, -0.24]);
            let r1 = at([0.52, s * 0.18, -0.5]);
            let r2 = at([0.78, s * 0.2, -0.46]);
            prim(&mut v, r0, r1, 0.065, 0.05, IVORY, Mat::Bone);
            prim(&mut v, r1, r2, 0.05, 0.028, IVORY, Mat::Bone);
        }
    }
    // the trunk
    let sway = if gait {
        ph.sin()
    } else {
        0.3 * (lp * TAU).sin()
    };
    let (a0, curl, tuft) = match a {
        // feeding: down to the grass, round a tuft, and up to the mouth
        Anim::Look => match f {
            0 => (0.25, 0.02, false),
            1 => (0.3, -0.06, true),
            2 => (0.4, -0.3, true),
            _ => (0.3, -0.52, true),
        },
        Anim::Walk => (0.12 + 0.12 * ph.sin(), 0.04, false),
        Anim::Run => (0.6, 0.38, false),
        Anim::Stance => (1.2 + 0.1 * f as f32, 0.36, false),
        Anim::Attack => (0.4 + 1.4 * lunge, 0.06 + 0.36 * lunge, false),
        Anim::Hit => (0.45 + 0.5 * recoil, 0.34, false),
        Anim::Die => (0.3 + 0.5 * die, 0.1, false),
        _ => (0.1 + 0.05 * f as f32, 0.04, false),
    };
    let tip = trunk(
        &mut v,
        at([0.42, 0.0, -0.12]),
        1.3,
        a0 - hn,
        curl,
        if a == Anim::Look { 0.0 } else { sway },
        skin,
        freckle,
    );
    if tuft {
        for (dy, dz) in [(-0.06f32, 0.08f32), (0.05, 0.1), (0.0, 0.14)] {
            prim(
                &mut v,
                tip,
                add(tip, [0.04, dy, dz]),
                0.03,
                0.015,
                0x6a8a2cff,
                Mat::Matte,
            );
        }
    }

    // the legs: the amble goes hind, fore, down one side and then the other
    let (stride, lift) = if run { (0.32, 0.2) } else { (0.2, 0.1) };
    for (front, side) in [(true, 1.0f32), (true, -1.0), (false, 1.0), (false, -1.0)] {
        let off = match (front, side > 0.0) {
            (false, false) => 0.0,
            (true, false) => 0.5 * PI,
            (false, true) => PI,
            (true, true) => 1.5 * PI,
        };
        let s = ph + off;
        let (mut sx, mut sz) = if gait {
            (stride * s.sin(), lift * s.cos().max(0.0))
        } else {
            (0.0, 0.0)
        };
        let base = if front { sho } else { hip };
        let top = add(base, [0.0, side * 0.3, -0.3]);
        if front && rear > 0.0 {
            // rearing, the forelegs come up off the ground and stamp down
            sx += 0.28 * rear;
            sz += 0.55 * rear + 0.15 * (side > 0.0) as i32 as f32 * rear;
        }
        if die > 0.0 {
            sx += (if front { 0.35 } else { -0.35 }) * die;
            sz += 0.25 * die;
        }
        let foot = [base[0] + sx, side * 0.32, 0.17 + sz];
        // the foreleg's wrist bends back as it lifts, the hind knee forward
        let bend = if front { -0.35 } else { 0.35 } * (sz.min(0.4));
        let knee = add(lerp3(top, foot, 0.5), [bend, 0.0, 0.0]);
        let r = 0.17 + if front { 0.01 } else { 0.0 };
        leg(&mut v, top, knee, foot, r, skin, mud);
    }

    // the tail, a thin rope with a dark tuft, swinging as it goes
    let swish = 0.12 * (ph * 0.5 + lp * TAU).sin();
    let tb = add(hip, [-0.58, 0.0, 0.0]);
    let te = add(tb, [-0.12, swish, -0.6]);
    prim(&mut v, tb, te, 0.045, 0.03, skin, Mat::Matte);
    prim(
        &mut v,
        te,
        add(te, [-0.02, 0.0, -0.1]),
        0.04,
        0.025,
        0x2a2420ff,
        Mat::Hair,
    );

    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 1.25 * die,
        lift: 0.0,
    }
}
