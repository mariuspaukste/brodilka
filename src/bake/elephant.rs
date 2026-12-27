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
//! With a `mane` it is no elephant but a **mammoth** of the Bonemarch
//! (`game/mammoth.rs`): the same bones, under a coat of that colour that hangs
//! to its knees, a high dome to its head, small ears, and tusks that go out,
//! down and round again. Its harness is a painted hide and the clan's rolls.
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
/// the mud caked to its knees, and the pale pink of its freckles
pub const MUD: u32 = 0x6a5442ff;
pub const FRECKLE: u32 = 0xb08c80ff;
/// the war-cloth of the Raja's elephants: crimson, gold, brass
const CLOTH: u32 = 0x7a1a22ff;
const GOLD: u32 = 0xd0a040ff;
const BRASS: u32 = 0xb88a3aff;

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
    let (v, _, die) = body(look, a, f, n);
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 1.25 * die,
        lift: 0.0,
    }
}

/// A rider on an elephant's neck, as a mahout sits, the knees tucked in
/// behind its ears; the elephant (`look.mount` its hide) in its war-cloth
/// walks, charges or flinches beneath them and stands for the rest.
pub(super) fn ridden(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let (ea, ef, en) = match a {
        Anim::Walk | Anim::Run | Anim::Hit | Anim::Idle => (a, f, n),
        _ => (Anim::Idle, 0, 2),
    };
    let mut el = Look::creature(Body::Elephant, look.mount, look.scale);
    el.body = shade_col(look.mount, 0.78);
    el.legs = MUD;
    el.patch = FRECKLE;
    el.tusks = true;
    el.tack = look.tack.max(2);
    if look.mane != 0 {
        (el.mane, el.patch, el.legs) = (look.mane, look.mane, el.body);
    }
    let (mut v, seat, _) = body(&el, ea, ef, en);
    let rest = matches!(a, Anim::Idle | Anim::Look | Anim::Walk | Anim::Run);
    let mut q = pose_for(a, f, n, look);
    if rest {
        // the hands rest forward on the elephant's head
        q.sh = [0.55, 0.55];
        q.el = [0.7, 0.7];
        q.roll = [0.3, 0.3];
        q.wrist = 0.6;
        q.lean = look.hunch as f32 / 100.0
            + match a {
                Anim::Run => 0.25,
                _ => 0.08,
            };
        if a != Anim::Look {
            q.twist = 0.0;
        }
    }
    // astride the broad neck, the knees forward behind the ears
    q.hip = [1.35, 1.35];
    q.knee = [1.9, 1.9];
    q.spread = [0.75, 0.1];
    q.sink = 0.0;
    q.fall = 0.0;
    let off = [seat[0], 0.0, seat[2] + 0.05 - 0.95];
    for mut pr in build(look, &q) {
        pr.a = add(pr.a, off);
        pr.b = add(pr.b, off);
        v.push(pr);
    }
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 0.0,
        lift: 0.0,
    }
}

/// One step of `n` of its walk, for a figure with a load on it.
pub(super) fn walking(look: &Look, f: usize, n: usize) -> Vec<Prim> {
    body(look, Anim::Walk, f, n).0
}

/// An elephant's figure (all of it but the fall: `die` says how far over it
/// is), and the seat on its neck where a mahout sits. With `look.tack` it
/// wears the war-cloth of the Raja's elephants: a crimson caparison over its
/// back, fringed with gold, a cloth on its brow, its tusks capped in brass.
fn body(look: &Look, a: Anim, f: usize, n: usize) -> (Vec<Prim>, V3, f32) {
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
    let woolly = look.mane != 0;
    if woolly {
        shag(&mut v, hip, sho, look.mane);
        if look.tack != 0 {
            harness(&mut v, hip, sho);
        }
        if look.tack == 3 {
            garland(&mut v, add(sho, [0.3, 0.0, 0.12]));
        }
    }
    let dressed = look.tack != 0 && !woolly;
    if dressed {
        caparison(&mut v, hip, sho);
    } else if !woolly {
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
    }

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
    if woolly {
        // the high dome of it, and a fringe that wants cutting
        let d = at([-0.04, 0.0, 0.42]);
        prim(&mut v, d, d, 0.27, 0.27, look.mane, Mat::Hair);
        for k in -3..=3i32 {
            let y = k as f32 * 0.085;
            let c = shade_col(look.mane, if k % 2 == 0 { 1.12 } else { 0.86 });
            prim(
                &mut v,
                at([0.2, y, 0.5]),
                at([0.42, y * 1.2, 0.14 + 0.03 * k.abs() as f32]),
                0.09,
                0.03,
                c,
                Mat::Hair,
            );
        }
    }
    if dressed {
        // a crimson cloth down the brow, edged in gold
        for k in 0..4 {
            let t = k as f32 / 3.0;
            let p = at([0.42 - 0.04 * t, 0.0, 0.3 - 0.4 * t]);
            prim(
                &mut v,
                p,
                p,
                0.15 - 0.03 * t,
                0.15 - 0.03 * t,
                CLOTH,
                Mat::Cloth,
            );
        }
        for s in [-1.0f32, 1.0] {
            prim(
                &mut v,
                at([0.47, s * 0.15, 0.3]),
                at([0.47, s * 0.11, -0.12]),
                0.025,
                0.025,
                GOLD,
                Mat::Metal,
            );
        }
        let b = at([0.43, 0.0, -0.14]);
        prim(&mut v, b, b, 0.05, 0.05, GOLD, Mat::Metal);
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
            if woolly { 0.95 } else { 1.7 },
            dark,
            freckle,
        );
    }
    // the tusks of a bull, out and up from under the lip
    if bull && woolly {
        for s in [-1.0f32, 1.0] {
            const N: usize = 11;
            let on = |t: f32| {
                at([
                    0.3 + 0.62 * (t * PI * 0.62).sin(),
                    s * (0.17 + 0.32 * (t * PI * 0.9).sin()),
                    -0.24 - 0.46 * (t * PI * 0.85).sin() + 0.66 * t * t,
                ])
            };
            for k in 0..N {
                let (t, u) = (k as f32 / N as f32, (k + 1) as f32 / N as f32);
                let r = |t: f32| 0.078 - 0.055 * t;
                prim(&mut v, on(t), on(u), r(t), r(u), IVORY, Mat::Bone);
            }
        }
    } else if bull {
        for s in [-1.0f32, 1.0] {
            let r0 = at([0.3, s * 0.14, -0.24]);
            let r1 = at([0.52, s * 0.18, -0.5]);
            let r2 = at([0.78, s * 0.2, -0.46]);
            prim(&mut v, r0, r1, 0.065, 0.05, IVORY, Mat::Bone);
            prim(&mut v, r1, r2, 0.05, 0.028, IVORY, Mat::Bone);
            if dressed {
                let c = lerp3(r1, r2, 0.75);
                prim(&mut v, c, r2, 0.042, 0.034, BRASS, Mat::Metal);
            }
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

    // (one sits on a mammoth's shoulders, on top of the wool)
    let seat = if woolly {
        [0.02, 0.0, 0.84]
    } else {
        [0.2, 0.0, 0.58]
    };
    (v, add(sho, seat), die)
}

/// A mammoth's coat: locks of three browns down both sides, longest at the
/// belly, and a hump of it over the shoulders.
fn shag(v: &mut Vec<Prim>, hip: V3, sho: V3, coat: u32) {
    let h = |j: usize, k: usize| {
        let q = (j as f32 * 12.9898 + k as f32 * 78.233).sin() * 43758.547;
        q - q.floor()
    };
    let hump = add(sho, [-0.04, 0.0, 0.42]);
    prim(v, hump, hump, 0.3, 0.3, coat, Mat::Hair);
    for j in 0..84 {
        let a = h(j, 1) * PI;
        let c = lerp3(hip, sho, -0.55 + 1.75 * h(j, 2));
        let top = add(c, [0.0, a.cos() * 0.54, 0.02 + a.sin() * 0.5]);
        let l = 0.24 + 0.46 * a.cos().abs();
        let end = [top[0] - 0.04, top[1] * 1.08, (top[2] - l).max(0.3)];
        let col = shade_col(coat, [1.0, 0.82, 1.18, 0.7][j % 4]);
        prim(v, top, end, 0.1, 0.03, col, Mat::Hair);
    }
}

/// What is hung on one that has been first at the gate of Zhurr.
fn garland(v: &mut Vec<Prim>, at: V3) {
    const N: usize = 22;
    for k in 0..N {
        let a = k as f32 / N as f32 * TAU;
        // (it hangs forward, down over the chest)
        let low = (1.0 - a.cos()) * 0.5;
        let q = add(
            at,
            [0.02 + 0.2 * low, 0.56 * a.sin(), 0.5 * a.cos() - 0.12 * low],
        );
        let c = [0xf4ecd8ff, 0xe8b838ff, 0xc83828ff, 0x5c8c3cff][k % 4];
        prim(v, q, q, 0.095, 0.095, c, Mat::Leaf);
        let c = [0xe8b838ff, 0xf4ecd8ff][k % 2];
        let o = add(q, [0.05, 0.05 * a.sin().signum(), 0.03]);
        prim(v, o, o, 0.045, 0.045, c, Mat::Leaf);
    }
}

/// What the clan puts on one: a hide with a red edge, laced round, and
/// behind it two rolls of fur and a string of red pots.
fn harness(v: &mut Vec<Prim>, hip: V3, sho: V3) {
    for i in 0..=8 {
        let c = lerp3(hip, sho, -0.2 + 0.8 * i as f32 / 8.0);
        for k in -9..=9i32 {
            let th = k as f32 * 0.14;
            let q = add(c, [0.0, 0.62 * th.sin(), 0.02 + 0.56 * th.cos()]);
            let col = match (i, k.abs()) {
                (0 | 8, _) | (_, 9) => 0x8c2c20ff,
                _ if k % 6 == 0 && i % 2 == 0 => 0xa87038ff,
                _ => 0x8c6c48ff,
            };
            prim(v, q, q, 0.09, 0.09, col, Mat::Cloth);
        }
    }
    for (s, col) in [(-1.0f32, 0x8c8478ff), (1.0, 0xa85c30ff)] {
        let c = add(hip, [-0.04, s * 0.6, 0.22]);
        prim(
            v,
            add(c, [-0.3, 0.0, 0.0]),
            add(c, [0.34, 0.0, 0.0]),
            0.15,
            0.15,
            col,
            Mat::Hair,
        );
        for x in [-0.14f32, 0.18] {
            let q = add(c, [x, 0.0, 0.0]);
            prim(
                v,
                q,
                add(q, [0.03, 0.0, 0.0]),
                0.165,
                0.165,
                0x6a4a2cff,
                Mat::Matte,
            );
        }
        for x in [-0.2f32, 0.06, 0.32] {
            let q = add(c, [x, s * 0.1, -0.28]);
            prim(
                v,
                q,
                add(q, [0.0, 0.0, 0.08]),
                0.08,
                0.045,
                0xb04c30ff,
                Mat::Matte,
            );
        }
    }
}

/// The war-cloth over the back from behind the neck to the rump: crimson,
/// lying over the hump and hanging down both flanks, a gold border and
/// gold tassels along its hem.
fn caparison(v: &mut Vec<Prim>, hip: V3, sho: V3) {
    const ALONG: usize = 12;
    const ROUND: i32 = 4;
    for i in 0..=ALONG {
        // from over the rump (behind the hips) to just short of the seat
        let u = -0.32 + 1.18 * i as f32 / ALONG as f32;
        let c = add(lerp3(hip, sho, u), [0.0, 0.0, 0.22 * u.min(0.0)]);
        // the hump in the middle of the back
        let hump = 0.17 * (-((u - 0.5) / 0.3).powi(2)).exp();
        let r = 0.52 + 0.04 * u.max(0.0) + 0.025;
        let edge_u = i == 0 || i == ALONG;
        for k in -ROUND..=ROUND {
            let th = k as f32 * 0.32;
            let p = add(
                c,
                [0.0, r * th.sin(), r * th.cos() + hump * th.cos().max(0.0)],
            );
            let col = if edge_u { GOLD } else { CLOTH };
            let mat = if edge_u { Mat::Metal } else { Mat::Cloth };
            prim(v, p, p, 0.1, 0.1, col, mat);
        }
        // hanging straight down the flanks, a gold hem and a tassel
        for s in [-1.0f32, 1.0] {
            let th = ROUND as f32 * 0.32;
            let top = add(c, [0.0, s * r * th.sin(), r * th.cos()]);
            let hem = add(top, [0.0, s * 0.06, -0.42]);
            prim(
                v,
                top,
                hem,
                0.09,
                0.09,
                if edge_u { GOLD } else { CLOTH },
                Mat::Cloth,
            );
            prim(
                v,
                hem,
                add(hem, [0.0, 0.0, -0.02]),
                0.07,
                0.07,
                GOLD,
                Mat::Metal,
            );
            if i % 2 == 1 {
                prim(
                    v,
                    hem,
                    add(hem, [0.0, s * 0.01, -0.14]),
                    0.03,
                    0.02,
                    GOLD,
                    Mat::Metal,
                );
            }
        }
    }
}
