//! The witches of the woods (`world/witches.rs`): the hut that goes about on
//! hen's legs, a witch upon her broom, and what stands in their clearings.
//!
//! The hut is a figure, like a beast: logs, a thatch that comes down over its
//! eyes, a crooked chimney and a door; under it two scaled legs, bent as a
//! hen's are. It struts. Asked nicely it kneels (`Look`, from standing to
//! down), the legs folded out on either side of it.
use super::china::{arc, ball, bx, chain, pr, ring, B, P};
use super::*;
use std::f32::consts::{PI, TAU};

const M: Mat = Mat::Matte;
const W: Mat = Mat::Wood;
const G: Mat = Mat::Glow;
const S: Mat = Mat::Stone;
const I: Mat = Mat::Metal;
const LOG: [u32; 3] = [0x6e4e32ff, 0x5c4028ff, 0x7e5c3cff];
const DARK: u32 = 0x34241aff;
const THATCH: [u32; 4] = [0x7c6e3eff, 0x685c34ff, 0x8c7e48ff, 0x5c6a34ff];
const MOSS: [u32; 3] = [0x5c7a34ff, 0x4a6630ff, 0x70903eff];
const BONE: u32 = 0xe0d4b8ff;
const LEG: [u32; 3] = [0xd09838ff, 0xb87c2cff, 0xe0b050ff];
const IRON: u32 = 0x40444cff;
const LIT: u32 = 0xffc050ff;

fn h(a: usize, b: usize) -> f32 {
    ((a as f32 * 12.9898 + b as f32 * 78.233).sin() * 43758.547)
        .fract()
        .abs()
}

/// A toadstool: `r` how broad, `t` how tall.
fn toadstool(p: &mut P, [x, y, z]: V3, r: f32, t: f32, cap: u32) {
    let lean = 0.05 * (h((x * 91.0) as usize + 7, (y * 53.0) as usize + 5) - 0.5);
    let top = [x + lean, y + lean, z + t];
    pr(p, [x, y, z], top, r * 0.34, r * 0.24, 0xe8dcc4ff, M);
    let steps = 4;
    for k in 0..steps {
        let u = k as f32 / steps as f32;
        let q = r * (1.0 - u * u).sqrt();
        let c = shade_col(cap, 0.78 + 0.3 * u);
        let e = [top[0], top[1], top[2] + u * r * 0.7];
        ring(p, e, (q - r * 0.2).max(0.004), r * 0.2, c, M);
        ball(p, e, (q - r * 0.15).max(0.01), c, M);
    }
    for k in 0..6 {
        let a = k as f32 * 1.05 + 0.4;
        let d = r * if k % 2 == 0 { 0.78 } else { 0.42 };
        let up = top[2] + r * (0.2 + 0.62 * (1.0 - (d / r).powi(2)).sqrt());
        ball(
            p,
            [top[0] + a.cos() * d, top[1] + a.sin() * d, up],
            r * 0.13,
            0xf4ecdcff,
            M,
        );
    }
}

/// One of the hut's legs: the thigh in its feathers, the shank, three toes
/// and the spur; `lift` curls the toes.
fn hen_leg(v: &mut P, hip: V3, knee: V3, foot: V3, lift: f32, s: f32) {
    let fl = [0x8a4a24ff, 0x743a1cff, 0xa05c30ff];
    // feathers about the thigh
    for k in 0..4 {
        let t = k as f32 / 4.0;
        let a = lerp3(hip, knee, t * 0.8);
        pr(
            v,
            a,
            lerp3(hip, knee, t * 0.8 + 0.24),
            0.105 - 0.05 * t,
            0.075 - 0.045 * t,
            fl[k % 3],
            Mat::Leaf,
        );
    }
    pr(v, lerp3(hip, knee, 0.6), knee, 0.04, 0.036, LEG[0], M);
    ball(v, knee, 0.043, LEG[2], M);
    // the shank, scale over scale
    for k in 0..6 {
        let (a, b) = (k as f32 / 6.0, (k + 1) as f32 / 6.0);
        pr(
            v,
            lerp3(knee, foot, a),
            lerp3(knee, foot, b),
            0.036,
            0.03,
            LEG[k % 2],
            M,
        );
    }
    let curl = (1.0 - lift * 4.0).clamp(0.3, 1.0);
    for (a, l) in [
        (-0.6f32, 0.18f32),
        (0.0, 0.21),
        (0.6, 0.18),
        (PI - 0.3 * s, 0.11),
    ] {
        let mid = [
            foot[0] + a.cos() * l * 0.55 * curl,
            foot[1] + a.sin() * l * 0.55 * curl,
            foot[2] + 0.03,
        ];
        let tip = [
            foot[0] + a.cos() * l * curl,
            foot[1] + a.sin() * l * curl,
            (foot[2] - lift * 0.5).max(0.0) + 0.012,
        ];
        pr(v, foot, mid, 0.032, 0.026, LEG[1], M);
        pr(v, mid, tip, 0.026, 0.018, LEG[0], M);
        let claw = add(tip, [a.cos() * 0.045, a.sin() * 0.045, -0.01]);
        pr(v, tip, claw, 0.015, 0.005, 0x2c2420ff, M);
    }
}

/// What stands on the legs, its floor's middle at `o`, leaning by `tip` to
/// the front and `side` to the side.
fn cabin(v: &mut P, o: V3, tip: f32, side: f32, door: f32, lit: bool) {
    // (put askew: nothing in it was ever straight)
    let at = |q: V3| {
        let (x, z) = (
            q[0] * tip.cos() + q[2] * tip.sin(),
            q[2] * tip.cos() - q[0] * tip.sin(),
        );
        let (y, z) = (
            q[1] * side.cos() + z * side.sin(),
            z * side.cos() - q[1] * side.sin(),
        );
        add(o, [x, y, z])
    };
    let (hx, hy, tall) = (0.33f32, 0.36f32, 0.42f32);
    // the floor, on two beams
    for y in [-0.2f32, 0.2] {
        pr(
            v,
            at([-hx - 0.06, y, -0.03]),
            at([hx + 0.08, y, -0.03]),
            0.045,
            0.045,
            DARK,
            W,
        );
    }
    let n = 7;
    for k in 0..n {
        let z = 0.035 + k as f32 * tall / n as f32;
        let c = LOG[k % 3];
        let out = 0.05 + 0.025 * h(k, 3);
        // front (with the doorway left out of it) and back
        let gap = 0.12;
        if k < 5 {
            pr(
                v,
                at([hx, -hy - out, z]),
                at([hx, -gap, z]),
                0.036,
                0.034,
                c,
                W,
            );
            pr(
                v,
                at([hx, gap, z]),
                at([hx, hy + out, z]),
                0.034,
                0.036,
                c,
                W,
            );
        } else {
            pr(
                v,
                at([hx, -hy - out, z]),
                at([hx, hy + out, z]),
                0.036,
                0.036,
                c,
                W,
            );
        }
        pr(
            v,
            at([-hx, -hy - out, z]),
            at([-hx, hy + out, z]),
            0.036,
            0.036,
            c,
            W,
        );
        for s in [-1.0f32, 1.0] {
            let c = LOG[(k + 1) % 3];
            pr(
                v,
                at([-hx - out, s * hy, z + 0.02]),
                at([hx + out, s * hy, z + 0.02]),
                0.036,
                0.036,
                c,
                W,
            );
        }
        // the ends of the logs, pale where they were cut
        for s in [-1.0f32, 1.0] {
            ball(
                v,
                at([hx + 0.004, s * (hy + out + 0.026), z]),
                0.022,
                0xb08c5cff,
                M,
            );
        }
    }
    // the dark of the inside, the door, and light round it
    for k in 0..4 {
        let z = 0.05 + k as f32 * 0.075;
        let c = if lit && door > 0.1 {
            0xd87828ff
        } else {
            0x18100cff
        };
        pr(
            v,
            at([hx - 0.06, -0.08, z]),
            at([hx - 0.06, 0.08, z]),
            0.05,
            0.05,
            c,
            if lit && door > 0.1 { G } else { M },
        );
    }
    for k in 0..4 {
        let y = -0.09 + k as f32 * 0.06;
        // (it swings out about its left edge)
        let (dx, dy) = (
            (door * 1.5).sin() * (y + 0.1),
            (door * 1.5).cos() * (y + 0.1) - 0.1,
        );
        pr(
            v,
            at([hx + 0.035 + dx, dy, 0.045]),
            at([hx + 0.035 + dx, dy, 0.31]),
            0.03,
            0.03,
            [0x8a5030ff, 0x7a4428ff][k % 2],
            W,
        );
    }
    if door < 0.1 {
        ball(v, at([hx + 0.075, 0.06, 0.18]), 0.016, 0xd8b050ff, I);
    }
    // two small round windows under the eaves: it looks at one with them
    let glass = if lit { LIT } else { 0x48505cff };
    for s in [-1.0f32, 1.0] {
        let c = [hx + 0.04, s * 0.235, 0.255];
        let rim = arc(7, |t| {
            [
                c[0],
                c[1] + 0.066 * (t * TAU).cos(),
                c[2] + 0.066 * (t * TAU).sin(),
            ]
        });
        let rim: Vec<V3> = rim.into_iter().map(&at).collect();
        ball(
            v,
            at([c[0] - 0.035, c[1], c[2]]),
            0.062,
            glass,
            if lit { G } else { M },
        );
        chain(v, &rim, 0.019, 0.019, DARK, W);
        pr(
            v,
            at([c[0] + 0.012, c[1], c[2] - 0.06]),
            at([c[0] + 0.012, c[1], c[2] + 0.06]),
            0.009,
            0.009,
            DARK,
            W,
        );
    }
    // one more in the side
    for s in [-1.0f32, 1.0] {
        let c = at([0.0, s * (hy + 0.01), 0.25]);
        ball(v, c, 0.06, glass, if lit { G } else { M });
        pr(
            v,
            at([-0.08, s * (hy + 0.04), 0.18]),
            at([0.08, s * (hy + 0.04), 0.18]),
            0.02,
            0.02,
            DARK,
            W,
        );
    }
    // the thatch: a steep roof whose ridge runs front to back, bundle upon
    // bundle, sagging in the middle, ragged at the eaves
    let ridge = |x: f32| 0.98 - 0.05 * (1.0 - (x / 0.45).powi(2)) + 0.03 * x;
    let rows = 5;
    for s in [-1.0f32, 1.0] {
        for r in 0..rows {
            let (a, b) = (r as f32 / rows as f32, (r + 1) as f32 / rows as f32);
            for j in 0..13 {
                let x = -0.45 + (j as f32 + 0.5 * (r % 2) as f32) * 0.073;
                let zr = ridge(x);
                let eave = 0.4 - 0.06 * h(j + r * 3, 8 + (s > 0.0) as usize);
                let f = |t: f32| {
                    at([
                        x + 0.02 * (h(j, r) - 0.5),
                        s * (0.03 + 0.47 * t),
                        zr + (eave - zr) * t.powf(0.86) + 0.04 * (1.0 - t) + 0.012 * h(j, r + 4),
                    ])
                };
                let c = THATCH[(h(j + 5, r * 2 + (s > 0.0) as usize) * 3.99) as usize];
                let k = 0.8 + 0.08 * r as f32;
                pr(
                    v,
                    f(a),
                    f(b + 0.03),
                    0.044,
                    0.06,
                    shade_col(c, k),
                    Mat::Hair,
                );
            }
        }
        // moss on it, and what grows in moss
        for k in 0..4 {
            let t = 0.3 + 0.5 * h(k, 31);
            let x = -0.36 + 0.72 * h(k, 32 + (s > 0.0) as usize);
            let z = ridge(x) + (0.38 - ridge(x)) * t.powf(0.86) + 0.04;
            ball(
                v,
                at([x, s * (0.05 + 0.5 * t), z]),
                0.06,
                MOSS[k % 3],
                Mat::Leaf,
            );
        }
    }
    // (a few balls each: this is drawn some two hundred times over)
    for (x, y, z, r) in [(0.2f32, 0.4f32, 0.6f32, 0.045f32), (0.1, 0.36, 0.67, 0.034)] {
        pr(
            v,
            at([x, y, z - 0.05]),
            at([x, y, z]),
            r * 0.4,
            r * 0.3,
            0xe8dcc4ff,
            M,
        );
        ball(v, at([x, y, z + 0.01]), r, 0xc43c2cff, M);
        ball(
            v,
            at([x + r * 0.5, y + r * 0.4, z + r * 0.7]),
            r * 0.3,
            0xf4ecdcff,
            M,
        );
    }
    // the gable: boards to the peak, and a skull with horns over the door
    for k in 0..6 {
        let y = -0.25 + k as f32 * 0.1;
        let up = 0.44 + 0.46 * (1.0 - y.abs() / 0.34).max(0.0);
        for x in [hx - 0.01, -hx + 0.01] {
            pr(
                v,
                at([x, y, 0.42]),
                at([x, y, up]),
                0.056,
                0.05,
                LOG[(k + 1) % 3],
                W,
            );
        }
    }
    ball(v, at([hx + 0.07, 0.0, 0.5]), 0.05, BONE, Mat::Bone);
    pr(
        v,
        at([hx + 0.09, 0.0, 0.48]),
        at([hx + 0.12, 0.0, 0.41]),
        0.034,
        0.024,
        BONE,
        Mat::Bone,
    );
    for s in [-1.0f32, 1.0] {
        ball(
            v,
            at([hx + 0.115, s * 0.022, 0.5]),
            0.013,
            0x1c1410ff,
            Mat::Detail,
        );
        let horn = arc(4, |t| {
            [
                hx + 0.06,
                s * (0.04 + 0.14 * t),
                0.53 + 0.02 * t + 0.1 * t * t,
            ]
        });
        let horn: Vec<V3> = horn.into_iter().map(&at).collect();
        chain(v, &horn, 0.022, 0.007, 0xb8a888ff, Mat::Bone);
    }
    // the chimney, that has thought better of it half way up
    for k in 0..6 {
        let z = 0.72 + k as f32 * 0.085;
        let lean = 0.018 * (k * k) as f32 * 0.4;
        ball(
            v,
            at([-0.2 - lean, -0.2, z]),
            0.075 - 0.003 * k as f32,
            [0x74706cff, 0x5e5a58ff, 0x868078ff][k % 3],
            S,
        );
    }
}

pub(super) fn hut(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let mut v = vec![];
    if look.bulk == 1 {
        return broom_rider(look, f);
    }
    let (ph, lunge, recoil, die, _) = creature_phase(a, f, n);
    let p = if n > 1 {
        f as f32 / (n - 1) as f32
    } else {
        0.0
    };
    let walking = matches!(a, Anim::Walk | Anim::Run);
    // (slain, its legs go from under it)
    let kneel = if a == Anim::Look { p } else { die };
    let bob = if walking {
        0.035 * (ph * 2.0).cos().abs()
    } else if a == Anim::Idle {
        0.014 * p
    } else {
        0.0
    };
    let sway = if walking { 0.05 * ph.sin() } else { 0.0 };
    let up = 0.84 * (1.0 - kneel) + 0.06 * kneel + bob - recoil * 0.06;
    let o = [-0.05 * recoil + 0.05 * lunge, sway, up];
    // the legs: the knee goes back, as a hen's does; kneeling, out to the side
    for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let q = ph + k as f32 * PI;
        let (mut step, mut lift) = if walking {
            (0.24 * q.sin(), 0.16 * q.cos().max(0.0))
        } else {
            (0.03, 0.0)
        };
        // it fights as a cock does: with the foot
        if a == Anim::Attack && s > 0.0 {
            step = 0.62 * lunge;
            lift = 0.34 * lunge;
        }
        let hip = add(o, [-0.04, s * (0.17 + 0.2 * kneel), 0.02]);
        let foot = [step + 0.16 * kneel, s * (0.17 + 0.32 * kneel), 0.035 + lift];
        let knee = [
            (hip[0] + foot[0]) * 0.5 - 0.24 * (1.0 - kneel) - 0.2 * kneel - lift * 0.2,
            s * (0.18 + 0.34 * kneel),
            (hip[2] + foot[2]) * 0.52 + 0.16 * kneel,
        ];
        hen_leg(&mut v, hip, knee, foot, lift, s);
    }
    let tip =
        0.03 + if walking {
            0.05 * (ph * 2.0).sin()
        } else {
            0.0
        } - 0.2 * lunge
            + 0.14 * recoil;
    let side = 0.04 + if walking { 0.05 * ph.cos() } else { 0.0 };
    let side = side + 0.3 * die;
    let door = ((kneel - 0.6) / 0.4).clamp(0.0, 1.0);
    cabin(&mut v, o, tip, side, door, look.eyes != 0 && die < 0.5);
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 0.0,
        lift: 0.0,
    }
}

/// A witch upon a broom, seen from the ground: hat, cloak streaming, twigs.
fn broom_rider(look: &Look, f: usize) -> Figure {
    let mut v = vec![];
    let v_ = &mut v;
    let w = f as f32 * 0.035;
    let cloth = look.body;
    pr(
        v_,
        [0.62, 0.0, 0.62],
        [-0.5, 0.0, 0.5],
        0.022,
        0.022,
        0x8a6038ff,
        W,
    );
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let r = 0.09 + 0.04 * h(k, 2);
        pr(
            v_,
            [-0.44, a.cos() * 0.025, 0.5 + a.sin() * 0.025],
            [-0.88 - 0.1 * h(k, 5), a.cos() * r, 0.45 + a.sin() * r + w],
            0.022,
            0.01,
            [0xa88448ff, 0x8c6c38ff, 0xc09c58ff][k % 3],
            Mat::Hair,
        );
    }
    ring(v_, [-0.47, 0.0, 0.5], 0.035, 0.016, 0x7c2430ff, M);
    // skirts over the stick, the legs hung down before them
    pr(
        v_,
        [-0.12, 0.0, 0.62],
        [0.0, 0.0, 0.94],
        0.15,
        0.11,
        cloth,
        Mat::Cloth,
    );
    for s in [-1.0f32, 1.0] {
        pr(
            v_,
            [-0.06, s * 0.09, 0.6],
            [0.16, s * 0.1, 0.4],
            0.085,
            0.06,
            shade_col(cloth, 0.8),
            Mat::Cloth,
        );
        pr(
            v_,
            [0.16, s * 0.1, 0.4],
            [0.1, s * 0.1, 0.2],
            0.04,
            0.032,
            [0xc04838ff, 0xe8dcc0ff][(s > 0.0) as usize],
            M,
        );
        pr(
            v_,
            [0.1, s * 0.1, 0.18],
            [0.22, s * 0.1, 0.17],
            0.04,
            0.028,
            0x241c1cff,
            M,
        );
        // the arms, to the stick
        pr(
            v_,
            [0.02, s * 0.12, 0.92],
            [0.18, s * 0.1, 0.78],
            0.045,
            0.04,
            cloth,
            Mat::Cloth,
        );
        pr(
            v_,
            [0.18, s * 0.1, 0.78],
            [0.34, s * 0.02, 0.62],
            0.035,
            0.028,
            look.skin,
            M,
        );
    }
    // the cloak
    for k in 0..7 {
        let y = -0.18 + k as f32 * 0.06;
        let flap = w * if k % 2 == 0 { 1.6 } else { -1.0 };
        pr(
            v_,
            [-0.05, y * 0.7, 0.98],
            [-0.36, y * 1.3, 0.78 + flap],
            0.05,
            0.05,
            look.legs,
            Mat::Cloth,
        );
        pr(
            v_,
            [-0.36, y * 1.3, 0.78 + flap],
            [-0.66, y * 1.5, 0.74 - flap],
            0.05,
            0.03,
            look.legs,
            Mat::Cloth,
        );
    }
    // the head: a nose that arrives first, hair behind, the hat
    let hd = [0.08, 0.0, 1.13];
    ball(v_, hd, 0.095, look.skin, M);
    pr(
        v_,
        [0.16, 0.0, 1.13],
        [0.25, 0.0, 1.08],
        0.025,
        0.014,
        look.skin,
        M,
    );
    pr(
        v_,
        [0.13, 0.0, 1.06],
        [0.18, 0.0, 1.04],
        0.03,
        0.016,
        look.skin,
        M,
    );
    for s in [-1.0f32, 1.0] {
        ball(v_, [0.165, s * 0.04, 1.155], 0.014, 0x181014ff, Mat::Detail);
        for k in 0..3 {
            pr(
                v_,
                [0.02, s * 0.07, 1.14],
                [
                    -0.2 - 0.06 * k as f32,
                    s * (0.06 + 0.05 * k as f32),
                    1.0 + w,
                ],
                0.035,
                0.012,
                look.hair,
                Mat::Hair,
            );
        }
    }
    let hat = 0x1e1a28ff;
    ring(v_, [0.06, 0.0, 1.2], 0.13, 0.026, hat, Mat::Cloth);
    ring(v_, [0.06, 0.0, 1.21], 0.09, 0.03, 0x7c3488ff, Mat::Cloth);
    pr(
        v_,
        [0.05, 0.0, 1.21],
        [-0.02, 0.0, 1.4],
        0.085,
        0.045,
        hat,
        Mat::Cloth,
    );
    pr(
        v_,
        [-0.02, 0.0, 1.4],
        [-0.14, 0.0, 1.47],
        0.045,
        0.012,
        hat,
        Mat::Cloth,
    );
    // and a cat, behind, that has done this before
    pr(
        v_,
        [-0.34, 0.0, 0.58],
        [-0.27, 0.0, 0.7],
        0.05,
        0.04,
        0x14121aff,
        M,
    );
    ball(v_, [-0.25, 0.0, 0.76], 0.042, 0x14121aff, M);
    for s in [-1.0f32, 1.0] {
        pr(
            v_,
            [-0.25, s * 0.025, 0.79],
            [-0.25, s * 0.034, 0.83],
            0.014,
            0.004,
            0x14121aff,
            M,
        );
        ball(
            v_,
            [-0.212, s * 0.016, 0.765],
            0.009,
            0xd8f048ff,
            Mat::Detail,
        );
    }
    pr(
        v_,
        [-0.38, 0.0, 0.58],
        [-0.5, 0.05, 0.72 + w],
        0.016,
        0.012,
        0x14121aff,
        M,
    );
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 0.0,
        lift: 0.0,
    }
}

// ------------------------------------------------------------------ props

/// The cauldron, on three stones over a fire.
fn cauldron(p: &mut P) {
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU;
        ball(
            p,
            [a.cos() * 0.44, a.sin() * 0.44, 0.06],
            0.1,
            [0x6c6862ff, 0x545250ff, 0x807a72ff][k % 3],
            S,
        );
    }
    for k in 0..5 {
        let a = k as f32 * 1.3;
        pr(
            p,
            [a.cos() * 0.36, a.sin() * 0.36, 0.06],
            [-a.cos() * 0.1, -a.sin() * 0.1, 0.12],
            0.05,
            0.045,
            [DARK, 0x241814ff][k % 2],
            W,
        );
        pr(
            p,
            [a.cos() * 0.2, a.sin() * 0.2, 0.08],
            [a.cos() * 0.24, a.sin() * 0.24, 0.3 + 0.08 * h(k, 1)],
            0.075,
            0.02,
            [0xff8c28ff, 0xffc850ff][k % 2],
            G,
        );
    }
    for k in 0..8 {
        let t = k as f32 / 7.0;
        let r = 0.2 + 0.23 * (t * PI * 0.68).sin();
        ring(
            p,
            [0.0, 0.0, 0.3 + t * 0.42],
            r - 0.04,
            0.06,
            [IRON, 0x30343cff][k % 2],
            I,
        );
    }
    ring(p, [0.0, 0.0, 0.75], 0.37, 0.045, 0x646a74ff, I);
    for (r, c) in [
        (0.29f32, 0x4c9c38ff_u32),
        (0.2, 0x66b844ff),
        (0.1, 0x8cd858ff),
    ] {
        ring(p, [0.0, 0.0, 0.72], r, 0.07, c, I);
    }
    ball(p, [0.0, 0.0, 0.7], 0.1, 0x8cd858ff, I);
    for (x, y, r) in [
        (0.16f32, 0.1f32, 0.07f32),
        (-0.12, 0.17, 0.05),
        (0.06, -0.2, 0.06),
        (-0.18, -0.08, 0.04),
    ] {
        ball(p, [x, y, 0.79], r, 0xb8f078ff, I);
    }
    // the ladle, and somebody's foot, a frog's by the look of it
    pr(
        p,
        [0.08, 0.05, 0.74],
        [-0.2, -0.38, 1.36],
        0.026,
        0.024,
        0x9c7448ff,
        W,
    );
    let leg = [[-0.22, 0.16, 0.76], [-0.28, 0.2, 0.96], [-0.36, 0.24, 0.92]];
    chain(p, &leg, 0.03, 0.018, 0x86a83cff, M);
    for k in 0..3 {
        pr(
            p,
            leg[2],
            add(leg[2], [-0.07, -0.04 + 0.04 * k as f32, 0.03]),
            0.014,
            0.012,
            0x9cc048ff,
            M,
        );
    }
}

/// A skull upon a pole; its eyes are lit from the dusk on
/// (`render/witches.rs`).
fn skullpost(p: &mut P, b: &mut B) {
    let pole = arc(5, |t| {
        [0.03 * (t * 5.0).sin(), 0.02 * (t * 7.0).cos(), 1.2 * t]
    });
    chain(p, &pole, 0.055, 0.04, 0x6a5844ff, W);
    for k in 0..4 {
        ring(
            p,
            [0.02, 0.02, 0.78 + k as f32 * 0.03],
            0.05,
            0.016,
            0xa88c5cff,
            M,
        );
    }
    ball(p, [-0.02, 0.0, 1.42], 0.2, BONE, Mat::Bone);
    ball(p, [0.05, 0.0, 1.46], 0.17, 0xece2c8ff, Mat::Bone);
    pr(
        p,
        [0.1, -0.07, 1.26],
        [0.1, 0.07, 1.26],
        0.085,
        0.085,
        BONE,
        Mat::Bone,
    );
    for s in [-1.0f32, 1.0] {
        ball(p, [0.17, s * 0.08, 1.42], 0.062, 0x181010ff, Mat::Detail);
        ball(p, [0.12, s * 0.13, 1.33], 0.05, BONE, Mat::Bone);
    }
    pr(
        p,
        [0.215, 0.0, 1.36],
        [0.215, 0.0, 1.32],
        0.022,
        0.026,
        0x241814ff,
        Mat::Detail,
    );
    for k in 0..5 {
        bx(
            b,
            [0.185, -0.06 + k as f32 * 0.03, 1.215],
            [0.012, 0.012, 0.028],
            0.0,
            0xf4ecd4ff,
            Mat::Bone,
        );
    }
    // feathers, and a thing on a string that rattles
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.0, s * 0.06, 0.84],
            [0.04, s * 0.2, 0.58],
            0.03,
            0.012,
            [0x28242cff, 0x8c3428ff][(s > 0.0) as usize],
            Mat::Leaf,
        );
    }
    for k in 0..4 {
        toadstool(
            p,
            [
                0.12 * (k as f32 * 1.9).cos(),
                0.14 * (k as f32 * 1.9).sin(),
                0.0,
            ],
            0.05,
            0.07 + 0.03 * h(k, 4),
            0xb89868ff,
        );
    }
}

/// Herbs hung to dry, and some things that are not herbs.
fn herbs(p: &mut P) {
    for y in [-0.56f32, 0.56] {
        pr(
            p,
            [-0.16, y, 0.0],
            [0.0, y * 0.98, 1.36],
            0.04,
            0.035,
            LOG[0],
            W,
        );
        pr(
            p,
            [0.2, y, 0.0],
            [0.0, y * 0.98, 1.3],
            0.036,
            0.034,
            LOG[1],
            W,
        );
    }
    pr(
        p,
        [0.0, -0.68, 1.33],
        [0.0, 0.68, 1.29],
        0.035,
        0.035,
        LOG[2],
        W,
    );
    let kinds = [0x6c8c3cff, 0x9c78b8ff, 0xc8a048ff, 0x4c7448ff, 0xb85c50ff];
    for k in 0..7 {
        let y = -0.48 + k as f32 * 0.16;
        let top = [0.0, y, 1.29];
        if k == 2 {
            // a string of mushrooms
            for j in 0..5 {
                ball(
                    p,
                    [0.0, y, 1.2 - j as f32 * 0.09],
                    0.045,
                    [0xd8c090ff, 0xc0a070ff][j % 2],
                    M,
                );
            }
            continue;
        }
        if k == 5 {
            // a frog, by one leg. He is only asleep; so she says
            pr(p, top, [0.0, y, 1.1], 0.016, 0.02, 0x8cac40ff, M);
            pr(
                p,
                [0.0, y, 1.08],
                [0.02, y, 0.92],
                0.055,
                0.065,
                0x7c9c38ff,
                M,
            );
            pr(
                p,
                [0.02, y - 0.04, 1.06],
                [0.02, y - 0.1, 0.9],
                0.018,
                0.012,
                0x8cac40ff,
                M,
            );
            ball(p, [0.04, y, 0.84], 0.05, 0x8cac40ff, M);
            for s in [-1.0f32, 1.0] {
                ball(
                    p,
                    [0.075, y + s * 0.03, 0.815],
                    0.014,
                    0x181410ff,
                    Mat::Detail,
                );
            }
            continue;
        }
        let c = kinds[k % 5];
        ring(p, [0.0, y, 1.2], 0.012, 0.022, 0xc8b080ff, M);
        for j in 0..6 {
            let a = j as f32 / 6.0 * TAU;
            pr(
                p,
                [0.0, y, 1.22],
                [a.cos() * 0.08, y + a.sin() * 0.055, 0.86 + 0.08 * h(j, k)],
                0.022,
                0.038,
                shade_col(c, 0.8 + 0.4 * h(j, k + 9)),
                Mat::Leaf,
            );
        }
    }
    // a basket under it
    for k in 0..4 {
        ring(
            p,
            [0.1, 0.1, 0.05 + k as f32 * 0.055],
            0.17 + 0.012 * k as f32,
            0.034,
            [0xa88050ff, 0x8c6840ff][k % 2],
            W,
        );
    }
    for k in 0..6 {
        let a = k as f32 * 1.05;
        ball(
            p,
            [0.1 + a.cos() * 0.09, 0.1 + a.sin() * 0.09, 0.25],
            0.055,
            [0xc43c2cff, 0xd8c090ff, 0x7c9c38ff][k % 3],
            M,
        );
    }
}

fn toadstools(p: &mut P) {
    for (x, y, r, t) in [
        (-0.12f32, -0.06f32, 0.34f32, 0.86f32),
        (0.2, 0.3, 0.2, 0.46),
        (0.3, -0.26, 0.15, 0.3),
        (-0.22, 0.42, 0.12, 0.24),
        (0.42, 0.08, 0.08, 0.13),
    ] {
        toadstool(p, [x, y, 0.0], r, t, 0xc83828ff);
    }
    for k in 0..9 {
        let a = k as f32 * 0.7;
        ball(
            p,
            [a.cos() * 0.46, a.sin() * 0.46, 0.02],
            0.07,
            MOSS[k % 3],
            Mat::Leaf,
        );
    }
}

/// A few of a ring of them: one steps over it, or one does not.
fn fairyring(p: &mut P) {
    for k in 0..7 {
        let a = k as f32 * 0.9 + 0.3;
        let d = 0.18 + 0.3 * h(k, 6);
        let c = [0xe0d0a8ff, 0xc8a878ff, 0xb8d0c0ff][k % 3];
        toadstool(
            p,
            [a.cos() * d, a.sin() * d, 0.0],
            0.055 + 0.03 * h(k, 7),
            0.08 + 0.07 * h(k, 8),
            c,
        );
    }
}

/// Her broom, stood against a stump, and a bucket.
fn broom(p: &mut P) {
    for k in 0..3 {
        pr(
            p,
            [-0.2, 0.0, 0.06 + 0.12 * k as f32],
            [-0.2, 0.0, 0.16 + 0.12 * k as f32],
            0.24 - 0.02 * k as f32,
            0.22 - 0.02 * k as f32,
            LOG[k],
            W,
        );
    }
    for (r, c) in [
        (0.17f32, 0xb08c5cff_u32),
        (0.1, 0xc8a470ff),
        (0.03, 0x9c7848ff),
    ] {
        ring(p, [-0.2, 0.0, 0.44], r, 0.04, c, W);
    }
    pr(
        p,
        [0.12, 0.28, 0.42],
        [-0.22, 0.02, 1.62],
        0.026,
        0.024,
        0x9c7448ff,
        W,
    );
    for k in 0..14 {
        let a = k as f32 / 14.0 * TAU;
        pr(
            p,
            [0.1 + a.cos() * 0.03, 0.27 + a.sin() * 0.03, 0.48],
            [0.2 + a.cos() * 0.13, 0.34 + a.sin() * 0.13, 0.02],
            0.026,
            0.014,
            [0xa88448ff, 0x8c6c38ff, 0xc09c58ff][k % 3],
            Mat::Hair,
        );
    }
    ring(p, [0.11, 0.28, 0.45], 0.05, 0.02, 0x7c2430ff, M);
    for k in 0..4 {
        ring(
            p,
            [0.22, -0.32, 0.05 + 0.07 * k as f32],
            0.13 + 0.012 * k as f32,
            0.04,
            [LOG[0], IRON][(k == 1) as usize],
            W,
        );
    }
    ball(p, [0.22, -0.32, 0.2], 0.12, 0x3c5c74ff, I);
}

/// Her other way of going about: a mortar, and the pestle to push it with.
fn mortar(p: &mut P) {
    for k in 0..9 {
        let t = k as f32 / 8.0;
        let r = 0.24 + 0.16 * t + if k == 0 { 0.08 } else { 0.0 };
        ring(
            p,
            [0.0, 0.0, 0.05 + t * 0.62],
            r - 0.05,
            0.065,
            [0x8a8478ff, 0x787268ff, 0x9a9486ff][k % 3],
            S,
        );
    }
    ring(p, [0.0, 0.0, 0.7], 0.37, 0.05, 0xb0a898ff, S);
    ring(p, [0.0, 0.0, 0.62], 0.2, 0.12, 0x2c2824ff, M);
    ball(p, [0.0, 0.0, 0.58], 0.14, 0x2c2824ff, M);
    pr(
        p,
        [0.1, 0.06, 0.5],
        [-0.24, -0.3, 1.42],
        0.05,
        0.04,
        0xa88050ff,
        W,
    );
    ball(p, [-0.25, -0.31, 1.46], 0.075, 0xc09860ff, W);
    // signs cut in it
    for k in 0..5 {
        let a = -0.9 + k as f32 * 0.45;
        let at = |dy: f32, z: f32| {
            let r = 0.4;
            [(a + dy).cos() * r, (a + dy).sin() * r, z]
        };
        pr(p, at(0.0, 0.32), at(0.0, 0.5), 0.016, 0.016, 0x4c5c3cff, M);
        pr(
            p,
            at(-0.12, 0.44),
            at(0.1, 0.38),
            0.014,
            0.014,
            0x4c5c3cff,
            M,
        );
    }
}

/// An owl upon a stump. It turns its head when one is not looking.
fn owl(p: &mut P) {
    pr(p, [0.0, 0.0, 0.0], [0.03, 0.0, 0.62], 0.24, 0.17, LOG[1], W);
    for k in 0..5 {
        let a = k as f32 * 1.26;
        pr(
            p,
            [a.cos() * 0.16, a.sin() * 0.16, 0.14],
            [a.cos() * 0.38, a.sin() * 0.38, 0.02],
            0.09,
            0.04,
            LOG[k % 3],
            W,
        );
    }
    ring(p, [0.03, 0.0, 0.66], 0.1, 0.05, 0xa88450ff, W);
    let (br, pale) = (0x7a5c3cff, 0xd8c49cff);
    pr(
        p,
        [0.02, 0.0, 0.8],
        [0.02, 0.0, 1.02],
        0.15,
        0.13,
        br,
        Mat::Leaf,
    );
    pr(
        p,
        [0.09, 0.0, 0.8],
        [0.09, 0.0, 0.98],
        0.1,
        0.09,
        pale,
        Mat::Leaf,
    );
    ball(p, [0.03, 0.0, 1.2], 0.145, br, M);
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.0, s * 0.13, 1.0],
            [-0.06, s * 0.13, 0.72],
            0.06,
            0.035,
            shade_col(br, 0.75),
            Mat::Leaf,
        );
        ball(p, [0.12, s * 0.066, 1.22], 0.066, pale, M);
        ball(p, [0.165, s * 0.064, 1.225], 0.036, 0xf0b020ff, Mat::Detail);
        ball(p, [0.196, s * 0.062, 1.225], 0.018, 0x140c08ff, Mat::Detail);
        pr(
            p,
            [0.05, s * 0.09, 1.3],
            [0.03, s * 0.13, 1.41],
            0.03,
            0.008,
            br,
            M,
        );
        pr(
            p,
            [0.1, s * 0.05, 0.66],
            [0.14, s * 0.05, 0.64],
            0.022,
            0.012,
            0xd0a040ff,
            M,
        );
    }
    pr(
        p,
        [0.17, 0.0, 1.19],
        [0.2, 0.0, 1.14],
        0.022,
        0.01,
        0x403428ff,
        M,
    );
}

/// A shelf of jars. It is better not to ask.
fn jars(p: &mut P, b: &mut B) {
    for y in [-0.6f32, 0.6] {
        bx(b, [-0.1, y, 0.72], [0.17, 0.035, 0.72], 0.0, LOG[1], W);
    }
    for (k, z) in [0.12f32, 0.54, 0.96, 1.4].into_iter().enumerate() {
        bx(b, [-0.1, 0.0, z], [0.18, 0.6, 0.025], 0.0, LOG[k % 3], W);
    }
    bx(b, [-0.26, 0.0, 0.72], [0.012, 0.6, 0.7], 0.0, DARK, W);
    let glow = [0x78d868ff, 0xc868d8ff, 0x58b8e0ff, 0xe8a838ff, 0xe05848ff];
    let mut n = 0;
    for z in [0.145f32, 0.565, 0.985] {
        for j in 0..5 {
            n += 1;
            let y = -0.45 + j as f32 * 0.225;
            let c = glow[(n * 3 + j) % 5];
            if n % 5 == 0 {
                // a skull, that is only being kept
                ball(p, [0.0, y, z + 0.1], 0.08, BONE, Mat::Bone);
                for s in [-1.0f32, 1.0] {
                    ball(
                        p,
                        [0.068, y + s * 0.03, z + 0.1],
                        0.02,
                        0x181010ff,
                        Mat::Detail,
                    );
                }
                continue;
            }
            let t = 0.15 + 0.08 * h(n, 2);
            pr(
                p,
                [0.0, y, z + 0.06],
                [0.0, y, z + t],
                0.068,
                0.062,
                c,
                if n % 3 == 0 { G } else { I },
            );
            pr(
                p,
                [0.0, y, z + t + 0.05],
                [0.0, y, z + t + 0.075],
                0.04,
                0.04,
                0xb08c5cff,
                W,
            );
        }
    }
    ball(p, [-0.05, -0.3, 1.5], 0.09, 0xd87828ff, M);
    for k in 0..5 {
        pr(
            p,
            [-0.05, 0.1 + 0.07 * k as f32, 1.44],
            [-0.05, 0.1 + 0.07 * k as f32, 1.6 + 0.03 * h(k, 3)],
            0.032,
            0.032,
            [0x7c3428ff, 0x3c5c4cff, 0x5c3c6cff][k % 3],
            M,
        );
    }
}

/// A dead tree hung with bones and ribbons: the wind plays on it.
fn charmtree(p: &mut P) {
    let bark = 0x5c5046ff;
    let trunk = arc(6, |t| {
        [0.1 * (t * 4.0).sin(), 0.08 * (t * 3.0).sin(), 1.3 * t]
    });
    chain(p, &trunk, 0.13, 0.06, bark, W);
    let tips: [V3; 5] = [
        [0.1, -0.62, 1.72],
        [0.3, 0.6, 1.62],
        [-0.3, 0.2, 1.95],
        [0.36, -0.12, 1.84],
        [-0.2, -0.4, 1.5],
    ];
    for (k, t) in tips.iter().enumerate() {
        let from = trunk[4 + k % 2];
        let mid = add(lerp3(from, *t, 0.5), [0.0, 0.0, 0.12]);
        chain(p, &[from, mid, *t], 0.055, 0.016, bark, W);
        let end = add(*t, [0.05, 0.05 * (k as f32 - 2.0), 0.16]);
        pr(p, *t, end, 0.016, 0.006, bark, W);
        // what hangs from it
        let c = lerp3(mid, *t, 0.7);
        let down = add(c, [0.0, 0.0, -0.3 - 0.12 * h(k, 5)]);
        pr(p, c, down, 0.008, 0.008, 0xc8b890ff, M);
        match k % 3 {
            0 => {
                pr(
                    p,
                    down,
                    add(down, [0.0, 0.0, -0.16]),
                    0.022,
                    0.022,
                    BONE,
                    Mat::Bone,
                );
                for z in [0.0f32, -0.16] {
                    for s in [-1.0f32, 1.0] {
                        ball(p, add(down, [0.0, s * 0.016, z]), 0.024, BONE, Mat::Bone);
                    }
                }
            }
            1 => {
                let v = arc(10, |u| {
                    add(
                        down,
                        [0.0, 0.08 * (u * TAU).sin(), -0.08 + 0.08 * (u * TAU).cos()],
                    )
                });
                chain(p, &v, 0.014, 0.014, 0xa87848ff, W);
                ball(p, add(down, [0.0, 0.0, -0.08]), 0.025, 0x58b8e0ff, G);
            }
            _ => {
                for s in [-1.0f32, 1.0] {
                    chain(
                        p,
                        &[
                            down,
                            add(down, [0.02, s * 0.05, -0.14]),
                            add(down, [0.0, s * 0.03, -0.3]),
                        ],
                        0.026,
                        0.02,
                        [0xa83038ff, 0x7c3488ff][(s > 0.0) as usize],
                        Mat::Cloth,
                    );
                }
            }
        }
    }
    for k in 0..5 {
        let a = k as f32 * 1.26 + 0.3;
        pr(
            p,
            [a.cos() * 0.08, a.sin() * 0.08, 0.1],
            [a.cos() * 0.36, a.sin() * 0.36, 0.02],
            0.07,
            0.03,
            bark,
            W,
        );
    }
}

/// A nest, for something that lays a very big egg.
fn nest(p: &mut P) {
    for k in 0..40 {
        let a = k as f32 * 0.55;
        let r = 0.46 + 0.1 * h(k, 1);
        let z = 0.06 + 0.24 * h(k, 2);
        let d = 0.5 + 0.3 * h(k, 3);
        pr(
            p,
            [a.cos() * r, a.sin() * r, z],
            [
                (a + d).cos() * (r + 0.05),
                (a + d).sin() * (r + 0.05),
                z + 0.05,
            ],
            0.026,
            0.018,
            [0x9c8048ff, 0x7c6438ff, 0xb89c5cff][k % 3],
            Mat::Hair,
        );
    }
    ring(p, [0.0, 0.0, 0.08], 0.28, 0.14, 0x8c7440ff, Mat::Hair);
    great_egg(p, 0xe8dcc0ff, M);
    for s in [-1.0f32, 1.0] {
        pr(
            p,
            [0.3, s * 0.4, 0.2],
            [0.42, s * 0.5, 0.34],
            0.04,
            0.012,
            0x8a4a24ff,
            Mat::Leaf,
        );
    }
}
/// An egg as big as a barrel, in its nest.
fn great_egg(p: &mut P, col: u32, mat: Mat) {
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let r = 0.34 * (t * PI * 0.9 + 0.2).sin().max(0.1) * (1.08 - 0.28 * t);
        ball(p, [0.0, 0.03, 0.3 + t * 0.62], r, col, mat);
    }
    for k in 0..9 {
        let a = -1.2 + k as f32 * 0.32;
        let z = 0.4 + 0.42 * h(k, 7);
        ball(
            p,
            [a.cos() * 0.32, 0.03 + a.sin() * 0.32, z],
            0.026,
            0x9c7c5cff,
            Mat::Detail,
        );
    }
}
/// What a house sits upon: fence-rails and half of a gate, and an egg that
/// somebody has left a lamp in.
fn rails(p: &mut P) {
    for k in 0..15 {
        let a = k as f32 * 0.42;
        let r = 0.44 + 0.06 * h(k, 1);
        let z = 0.05 + 0.16 * h(k, 2);
        let d = 0.62 + 0.3 * h(k, 3);
        pr(
            p,
            [a.cos() * r, a.sin() * r, z],
            [
                (a + d).cos() * (r + 0.06),
                (a + d).sin() * (r + 0.06),
                z + 0.08,
            ],
            0.034,
            0.03,
            [0x7c6248ff, 0x68503aff, 0x94785aff][k % 3],
            W,
        );
    }
    ring(p, [0.0, 0.0, 0.07], 0.28, 0.13, 0x9c8448ff, Mat::Hair);
    for k in 0..12 {
        let a = k as f32 * 0.53;
        pr(
            p,
            [a.cos() * 0.34, a.sin() * 0.34, 0.14],
            [
                (a + 0.5).cos() * 0.52,
                (a + 0.5).sin() * 0.52,
                0.2 + 0.1 * h(k, 4),
            ],
            0.016,
            0.008,
            0xc8b060ff,
            Mat::Hair,
        );
    }
}
fn lit_egg(p: &mut P) {
    rails(p);
    great_egg(p, 0xf0e0b8ff, M);
    // the light within, where the shell is thin: a window's shape
    for (y, z) in [
        (-0.07f32, 0.62f32),
        (0.07, 0.62),
        (-0.07, 0.75),
        (0.07, 0.75),
    ] {
        ball(p, [0.29, 0.03 + y, z], 0.055, 0xffc860ff, G);
        ball(p, [0.03 - y, 0.32, z], 0.055, 0xffc860ff, G);
    }
}
/// And when it is out: what is left standing, a round doorway in it, and the
/// top, that went a little way off.
fn shell(p: &mut P) {
    rails(p);
    let (pale, dark) = (0xeadcbcff, 0xc8b48cff);
    for k in 0..9 {
        let t = k as f32 / 8.0;
        let r = 0.36 * (0.55 + t * 1.25).sin();
        ring(p, [0.0, 0.03, 0.18 + t * 0.44], r, 0.045, pale, M);
    }
    // broken off in points
    for k in 0..13 {
        let a = k as f32 / 13.0 * TAU;
        let up = 0.7 + 0.14 * h(k, 9);
        let at = |r: f32, z: f32| [a.cos() * r, 0.03 + a.sin() * r, z];
        pr(p, at(0.33, 0.6), at(0.31, up), 0.07, 0.012, pale, M);
    }
    ring(p, [0.0, 0.03, 0.56], 0.29, 0.03, dark, M);
    // the way out, upon the side that one sees
    for (k, (r, c)) in [(0.17f32, dark), (0.145, 0x34241aff)]
        .into_iter()
        .enumerate()
    {
        let d = 0.19 + k as f32 * 0.05;
        ball(p, [d, 0.03 + d, 0.4], r, c, M);
    }
    // the top of it
    for k in 0..5 {
        let t = k as f32 / 4.0;
        let r = 0.2 * (t * PI * 0.5).cos().max(0.12);
        ring(p, [0.42, -0.42, 0.05 + t * 0.16], r, 0.045, pale, M);
    }
    ball(p, [0.42, -0.42, 0.2], 0.05, pale, M);
    for k in 0..6 {
        let a = 0.4 + k as f32 * 0.9;
        ball(p, [a.cos() * 0.62, a.sin() * 0.6, 0.02], 0.04, pale, M);
    }
}

/// A length of her cottage's wall: wattle between crooked posts, moss up it,
/// and here and there a round window.
fn wattle(p: &mut P, b: &mut B, window: bool) {
    let tall = 1.6;
    bx(
        b,
        [0.0, 0.0, tall * 0.5],
        [0.03, HALF, tall * 0.5],
        0.0,
        0xa89870ff,
        M,
    );
    for k in 0..7 {
        let (y, z) = (-0.6 + 1.2 * h(k, 41), 0.3 + 1.1 * h(k, 42));
        pr(
            p,
            [0.0, y, z],
            [0.0, y + 0.16, z + 0.04],
            0.05,
            0.05,
            [0x9c8a62ff, 0xb4a47cff][k % 2],
            M,
        );
    }
    for (a, c) in [(-0.66f32, -0.6f32), (0.62, 0.68)] {
        let v = arc(5, |t| {
            [0.05, a + (c - a) * t + 0.03 * (t * 6.0).sin(), tall * t]
        });
        chain(p, &v, 0.06, 0.05, LOG[1], W);
    }
    let v = arc(6, |t| {
        [0.05, -0.66 + 1.32 * t, 0.62 + 0.06 * (t * 5.0).sin()]
    });
    if !window {
        chain(p, &v, 0.045, 0.045, LOG[0], W);
        pr(
            p,
            [0.04, -0.6, 0.66],
            [0.04, 0.55, 1.5],
            0.045,
            0.04,
            LOG[2],
            W,
        );
        // a braid of garlic
        for k in 0..8 {
            let y = 0.34 + 0.035 * if k % 2 == 0 { 1.0 } else { -1.0 };
            ball(
                p,
                [0.12, y, 1.22 - 0.07 * k as f32],
                0.046,
                [0xcabf9cff, 0xb0a07cff, 0xa89880ff][k % 3],
                M,
            );
        }
    } else {
        let c = [0.06f32, 0.0, 0.94];
        ball(p, [-0.16, 0.0, c[2]], 0.26, LIT, G);
        for (r, th, col) in [(0.24f32, 0.045f32, LOG[1]), (0.3, 0.03, LOG[0])] {
            let v = arc(18, |t| {
                [c[0], r * (t * TAU).cos(), c[2] + r * (t * TAU).sin()]
            });
            chain(p, &v, th, th, col, W);
        }
        pr(
            p,
            [0.09, -0.22, c[2]],
            [0.09, 0.22, c[2]],
            0.018,
            0.018,
            DARK,
            W,
        );
        pr(
            p,
            [0.09, 0.0, c[2] - 0.22],
            [0.09, 0.0, c[2] + 0.22],
            0.018,
            0.018,
            DARK,
            W,
        );
        // the cat's place
        bx(b, [0.12, 0.0, 0.6], [0.08, 0.3, 0.025], 0.0, LOG[2], W);
        pr(
            p,
            [0.13, 0.12, 0.68],
            [0.13, -0.02, 0.7],
            0.07,
            0.06,
            0x18161eff,
            M,
        );
        ball(p, [0.17, -0.1, 0.77], 0.055, 0x18161eff, M);
        for s in [-1.0f32, 1.0] {
            pr(
                p,
                [0.17, -0.1 + s * 0.03, 0.81],
                [0.17, -0.1 + s * 0.04, 0.86],
                0.018,
                0.005,
                0x18161eff,
                M,
            );
            ball(
                p,
                [0.215, -0.1 + s * 0.02, 0.78],
                0.012,
                0xd8f048ff,
                Mat::Detail,
            );
        }
        chain(
            p,
            &[[0.14, 0.18, 0.66], [0.17, 0.24, 0.52], [0.18, 0.2, 0.42]],
            0.02,
            0.016,
            0x18161eff,
            M,
        );
    }
    for k in 0..9 {
        let y = -0.62 + k as f32 * 0.155;
        ball(
            p,
            [0.05, y, 0.06 + 0.12 * h(k, 44)],
            0.1,
            MOSS[k % 3],
            Mat::Leaf,
        );
    }
}
const HALF: f32 = 0.7072;

pub(super) fn build(kind: usize, p: &mut P, b: &mut B) -> bool {
    let Some(k) = kind.checked_sub(P_WITCH).filter(|&k| k < N_WITCH) else {
        return false;
    };
    match k {
        0 => cauldron(p),
        1 => skullpost(p, b),
        2 => herbs(p),
        3 => toadstools(p),
        4 => fairyring(p),
        5 => broom(p),
        6 => mortar(p),
        7 => owl(p),
        8 => jars(p, b),
        9 => charmtree(p),
        10 => nest(p),
        13 => lit_egg(p),
        14 => shell(p),
        _ => wattle(p, b, k == 12),
    }
    true
}
