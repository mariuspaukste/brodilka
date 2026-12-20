//! Velaquara's steam carriages (`game/carriage.rs`), baked as every figure
//! is: built from 3D shapes, lit from the upper left and gone over as a
//! pixel artist would, in 32 headings so a carriage turning on the setts
//! turns smoothly.
//!
//! - The **steam phaeton**: a gentleman's open carriage of Velaquara, its
//!   coachwork lacquered oxblood and lined in gold, buttoned leather on the
//!   bench, big red-spoked wheels behind and small ones before, a brass
//!   boiler standing up at the back with its tall black chimney, and over
//!   the bench a canopy in the city's cream and teal stripes, fringed.
//! - The **traction engine**: the arsenal's iron hauler, a long green-black
//!   boiler banded in brass, a smokebox and chimney at the front, a
//!   flywheel at its side, great iron driving wheels with strakes across
//!   their rims, and a black canopy on twisted brass posts over the whole,
//!   the driver standing on the footplate behind.
//!
//! Each heading is baked twice over for the wheels' turning (the spokes a
//! half step round), and each of those twice: the whole carriage, and only
//! the parts of it that stand nearer the eye than the driver, laid over the
//! driver after, so whoever drives sits in it rather than on it.
use super::*;

/// the steam phaeton, and the traction engine
pub const PHAETON: usize = 0;
pub const TRACTION: usize = 1;
pub const MODELS: usize = 2;
/// headings baked, a full turn round
pub const HEADINGS: usize = 32;
/// how many steps of the wheels' turning
pub const PHASES: usize = 2;
pub const CAR_FW: usize = 144;
pub const CAR_FH: usize = 128;
/// where the middle of the carriage, between its axles, stands in a frame
pub const CAR_ANCHOR: (f32, f32) = (72.0, 92.0);
/// frames per model: heading by phase by (whole, the front of it)
pub const FRAMES: usize = HEADINGS * PHASES * 2;

/// a figure metre in tiles (`render_frame`'s scale)
const M2T: f32 = 1.25 / 1.8;

/// Frame of heading `h`, wheel phase `ph`, whole or front.
pub fn frame(h: usize, ph: usize, front: bool) -> usize {
    (h * PHASES + ph) * 2 + front as usize
}

/// Where the driver is, in tiles from the carriage's middle along it (+
/// forward) and up from the ground, and how high their seat stands: the
/// phaeton's driver sits on the bench, the engine's stands on the footplate.
pub fn driver_seat(m: usize) -> (f32, f32, bool) {
    match m {
        TRACTION => (-1.0 * M2T, 0.72 * M2T, false),
        _ => (-0.05 * M2T, 1.16 * M2T, true),
    }
}
/// Where the chimney's top is: along the carriage (tiles) and up (tiles).
pub fn chimney_top(m: usize) -> (f32, f32) {
    match m {
        TRACTION => (1.5 * M2T, 2.88 * M2T),
        _ => (-1.08 * M2T, 2.6 * M2T),
    }
}
/// The carriage lamps, along and across (tiles) and up (tiles).
pub fn lamps(m: usize) -> [(f32, f32, f32); 2] {
    match m {
        TRACTION => [
            (1.66 * M2T, 0.3 * M2T, 1.05 * M2T),
            (1.66 * M2T, -0.3 * M2T, 1.05 * M2T),
        ],
        _ => [
            (1.0 * M2T, 0.68 * M2T, 1.28 * M2T),
            (1.0 * M2T, -0.68 * M2T, 1.28 * M2T),
        ],
    }
}

// colours
const BRASS: u32 = 0xc89a3cff;
const IRON: u32 = 0x24242aff;
const TYRE: u32 = 0x1c1a1cff;
const OXBLOOD: u32 = 0x7a1c24ff;
const GOLD: u32 = 0xd8b048ff;
const LEATHER: u32 = 0x5a2618ff;
const CREAM: u32 = 0xe8dcbcff;
const TEAL: u32 = 0x1f6a6cff;
const SPOKE_RED: u32 = 0x9a2a1cff;
const ENGINE: u32 = 0x1e3328ff;
const COPPER: u32 = 0xb0603aff;
const GLASS: u32 = 0xe8d8a0ff;

/// The shapes of a model, in figure metres, front along +x, its right
/// side along +y, with its wheels turned to phase `ph`.
fn shapes(m: usize, ph: usize) -> (Vec<Prim>, Vec<BoxP>) {
    let mut p = vec![];
    let mut b = vec![];
    if m == TRACTION {
        traction(&mut p, &mut b, ph);
    } else {
        phaeton(&mut p, &mut b, ph);
    }
    (p, b)
}

/// A spoked wheel at `c`, its axle across (along y), of radius `r`, its
/// tyre `t` thick and `w` wide; `n` spokes turned by `turn`.
#[allow(clippy::too_many_arguments)]
fn wheel(
    p: &mut Vec<Prim>,
    c: V3,
    r: f32,
    t: f32,
    w: f32,
    n: usize,
    turn: f32,
    tyre: u32,
    spoke: u32,
    hub: u32,
) {
    let tau = std::f32::consts::TAU;
    let seg = 22;
    // the rim, as one ring or (wide) two side by side
    let rings: &[f32] = if w > 0.12 { &[-0.5, 0.5] } else { &[0.0] };
    for &k in rings {
        let y = c[1] + k * (w - t);
        for j in 0..seg {
            let a = j as f32 / seg as f32 * tau;
            let a2 = (j + 1) as f32 / seg as f32 * tau;
            prim(
                p,
                [c[0] + a.cos() * r, y, c[2] + a.sin() * r],
                [c[0] + a2.cos() * r, y, c[2] + a2.sin() * r],
                t,
                t,
                tyre,
                Mat::Metal,
            );
        }
    }
    for j in 0..n {
        let a = turn + j as f32 / n as f32 * tau;
        let r0 = r * 0.18;
        prim(
            p,
            [c[0] + a.cos() * r0, c[1], c[2] + a.sin() * r0],
            [c[0] + a.cos() * (r - t), c[1], c[2] + a.sin() * (r - t)],
            t * 0.5,
            t * 0.38,
            spoke,
            Mat::Wood,
        );
    }
    prim(
        p,
        [c[0], c[1] - w * 0.6, c[2]],
        [c[0], c[1] + w * 0.6, c[2]],
        r * 0.17,
        r * 0.13,
        hub,
        Mat::Metal,
    );
}

/// An upright cylinder from `a` to `b` of radius `r`.
fn rod(p: &mut Vec<Prim>, a: V3, b: V3, r: f32, col: u32, mat: Mat) {
    prim(p, a, b, r, r, col, mat);
}

/// Two unit vectors square to the unit vector `d`.
fn across(d: V3) -> (V3, V3) {
    let up = if d[2].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = norm3(cross3(d, up));
    (u, cross3(d, u))
}
fn norm3(v: V3) -> V3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}
fn cross3(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A cylinder from `a` to `b` of radius `r` with near-flat ends: staves
/// round a core (a single shape's ends would bulge out as balls).
fn cyl(p: &mut Vec<Prim>, a: V3, b: V3, r: f32, col: u32, mat: Mat) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let dn = norm3(d);
    let (u, v) = across(dn);
    let n = ((std::f32::consts::TAU * r / 0.07).ceil() as usize).clamp(10, 40);
    let sr = (r * (std::f32::consts::PI / n as f32).sin() * 1.35).max(0.02);
    let inset = |t: f32| [a[0] + dn[0] * t, a[1] + dn[1] * t, a[2] + dn[2] * t];
    let (a1, b1) = (inset(sr), inset(l - sr));
    for k in 0..n {
        let ang = k as f32 / n as f32 * std::f32::consts::TAU;
        let o = [
            (u[0] * ang.cos() + v[0] * ang.sin()) * (r - sr),
            (u[1] * ang.cos() + v[1] * ang.sin()) * (r - sr),
            (u[2] * ang.cos() + v[2] * ang.sin()) * (r - sr),
        ];
        prim(
            p,
            [a1[0] + o[0], a1[1] + o[1], a1[2] + o[2]],
            [b1[0] + o[0], b1[1] + o[1], b1[2] + o[2]],
            sr,
            sr,
            col,
            mat,
        );
    }
    // the core, and the ends' faces as rings within rings
    let rc = (r - sr * 1.5).max(0.01);
    if l > 2.0 * rc {
        prim(p, inset(rc), inset(l - rc), rc, rc, col, mat);
    }
    for t in [sr, l - sr] {
        let c = inset(t);
        let mut rr = r - sr * 2.5;
        while rr > sr {
            ring(p, c, dn, rr, sr, col, mat);
            rr -= sr * 1.6;
        }
    }
}

/// A ring round the axis `dn` at `c`, of radius `r`, its section `t`.
fn ring(p: &mut Vec<Prim>, c: V3, dn: V3, r: f32, t: f32, col: u32, mat: Mat) {
    let (u, v) = across(dn);
    let n = ((std::f32::consts::TAU * r / 0.06).ceil() as usize).clamp(8, 48);
    let at = |k: usize| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        [
            c[0] + (u[0] * a.cos() + v[0] * a.sin()) * r,
            c[1] + (u[1] * a.cos() + v[1] * a.sin()) * r,
            c[2] + (u[2] * a.cos() + v[2] * a.sin()) * r,
        ]
    };
    for k in 0..n {
        prim(p, at(k), at(k + 1), t, t, col, mat);
    }
}

fn phaeton(p: &mut Vec<Prim>, b: &mut Vec<BoxP>, ph: usize) {
    let turn = ph as f32 * std::f32::consts::PI / 8.0;
    // the wheels: big ones behind, under the boiler, small ones before
    for s in [-1.0f32, 1.0] {
        wheel(
            p,
            [-0.82, s * 0.8, 0.62],
            0.62,
            0.05,
            0.08,
            8,
            turn,
            TYRE,
            SPOKE_RED,
            BRASS,
        );
        wheel(
            p,
            [1.02, s * 0.72, 0.42],
            0.42,
            0.045,
            0.07,
            8,
            turn * 1.4,
            TYRE,
            SPOKE_RED,
            BRASS,
        );
        // mudguards over them, black leather on iron
        for (cx, r, a0, a1) in [(-0.82f32, 0.7f32, 0.35f32, 2.3f32), (1.02, 0.5, 0.5, 2.2)] {
            let k = 7;
            for j in 0..k {
                let a = a0 + (a1 - a0) * j as f32 / k as f32;
                let a2 = a0 + (a1 - a0) * (j + 1) as f32 / k as f32;
                let h = if cx < 0.0 { 0.62 } else { 0.42 };
                prim(
                    p,
                    [cx + a.cos() * r, s * 0.8, h + a.sin() * r],
                    [cx + a2.cos() * r, s * 0.8, h + a2.sin() * r],
                    0.05,
                    0.05,
                    0x18141aff,
                    Mat::Matte,
                );
            }
        }
    }
    // the axles and the perch between them
    rod(
        p,
        [-0.82, -0.8, 0.62],
        [-0.82, 0.8, 0.62],
        0.04,
        IRON,
        Mat::Metal,
    );
    rod(
        p,
        [1.02, -0.72, 0.42],
        [1.02, 0.72, 0.42],
        0.035,
        IRON,
        Mat::Metal,
    );
    bx(b, [0.1, 0.0, 0.56], [1.0, 0.16, 0.05], IRON, Mat::Metal);
    // the body: a lacquered tub under the bench, a step before it, gold
    // lines along its sides
    bx(
        b,
        [0.18, 0.0, 0.86],
        [0.56, 0.62, 0.24],
        OXBLOOD,
        Mat::Matte,
    );
    bx(
        b,
        [0.84, 0.0, 0.74],
        [0.18, 0.56, 0.12],
        OXBLOOD,
        Mat::Matte,
    );
    for s in [-1.0f32, 1.0] {
        rod(
            p,
            [-0.36, s * 0.63, 0.98],
            [0.72, s * 0.63, 0.98],
            0.018,
            GOLD,
            Mat::Metal,
        );
        rod(
            p,
            [-0.36, s * 0.63, 0.7],
            [0.72, s * 0.63, 0.7],
            0.014,
            GOLD,
            Mat::Metal,
        );
    }
    // the dashboard, curving up before the driver's knees
    for k in 0..5 {
        let a = k as f32 / 4.0;
        bx(
            b,
            [0.98 + a * 0.08, 0.0, 0.9 + a * 0.26],
            [0.03, 0.56, 0.06],
            0x1a1416ff,
            Mat::Matte,
        );
    }
    // the bench, buttoned leather, and its back
    bx(b, [-0.1, 0.0, 1.14], [0.3, 0.58, 0.07], LEATHER, Mat::Cloth);
    bx(b, [-0.42, 0.0, 1.42], [0.06, 0.6, 0.3], LEATHER, Mat::Cloth);
    for s in [-1.0f32, 1.0] {
        // the armrests, rolled
        rod(
            p,
            [-0.4, s * 0.58, 1.3],
            [0.18, s * 0.58, 1.3],
            0.06,
            LEATHER,
            Mat::Cloth,
        );
    }
    // the tiller, brass, with its wheel
    rod(
        p,
        [0.72, 0.0, 0.9],
        [0.5, 0.0, 1.45],
        0.025,
        BRASS,
        Mat::Metal,
    );
    for j in 0..10 {
        let a = j as f32 / 10.0 * std::f32::consts::TAU;
        let a2 = (j + 1) as f32 / 10.0 * std::f32::consts::TAU;
        prim(
            p,
            [0.5 + a.cos() * 0.05, a.sin() * 0.17, 1.47 + a.cos() * 0.1],
            [
                0.5 + a2.cos() * 0.05,
                a2.sin() * 0.17,
                1.47 + a2.cos() * 0.1,
            ],
            0.022,
            0.022,
            0x3a2414ff,
            Mat::Wood,
        );
    }
    // the carriage lamps at the front corners
    for s in [-1.0f32, 1.0] {
        rod(
            p,
            [0.98, s * 0.62, 0.95],
            [1.0, s * 0.68, 1.18],
            0.02,
            BRASS,
            Mat::Metal,
        );
        bx(
            b,
            [1.0, s * 0.68, 1.28],
            [0.07, 0.07, 0.1],
            BRASS,
            Mat::Metal,
        );
        bx(
            b,
            [1.075, s * 0.68, 1.28],
            [0.01, 0.05, 0.07],
            GLASS,
            Mat::Matte,
        );
        rod(
            p,
            [1.0, s * 0.68, 1.38],
            [1.0, s * 0.68, 1.44],
            0.03,
            BRASS,
            Mat::Metal,
        );
    }
    // the boiler, standing up at the back: a brass drum banded in iron, the
    // firebox under it, a dome and whistle on top, the chimney
    cyl(
        p,
        [-1.08, 0.0, 0.52],
        [-1.08, 0.0, 0.8],
        0.36,
        0x2a2224ff,
        Mat::Metal,
    );
    cyl(
        p,
        [-1.08, 0.0, 0.8],
        [-1.08, 0.0, 1.6],
        0.38,
        BRASS,
        Mat::Metal,
    );
    for z in [0.86f32, 1.2, 1.54] {
        ring(
            p,
            [-1.08, 0.0, z],
            [0.0, 0.0, 1.0],
            0.385,
            0.022,
            IRON,
            Mat::Metal,
        );
    }
    prim(
        p,
        [-1.08, 0.0, 1.58],
        [-1.08, 0.0, 1.66],
        0.3,
        0.16,
        BRASS,
        Mat::Metal,
    );
    // the firedoor, glowing a little
    bx(
        b,
        [-1.44, 0.0, 0.66],
        [0.02, 0.12, 0.08],
        0x8a3410ff,
        Mat::Matte,
    );
    rod(
        p,
        [-0.92, 0.18, 1.7],
        [-0.92, 0.18, 1.86],
        0.035,
        BRASS,
        Mat::Metal,
    );
    rod(
        p,
        [-1.08, 0.0, 1.66],
        [-1.08, 0.0, 2.5],
        0.08,
        IRON,
        Mat::Metal,
    );
    // its crown, flared, and a brass band
    for (z, r) in [(2.5f32, 0.1f32), (2.54, 0.12), (2.58, 0.14)] {
        ring(
            p,
            [-1.08, 0.0, z],
            [0.0, 0.0, 1.0],
            r,
            0.028,
            IRON,
            Mat::Metal,
        );
    }
    ring(
        p,
        [-1.08, 0.0, 2.26],
        [0.0, 0.0, 1.0],
        0.085,
        0.022,
        BRASS,
        Mat::Metal,
    );
    // the hood, folded half back over the bench, in the city's cream and
    // teal stripes: ribbed, with a fringe along its edge
    let (hx, hz, hr) = (-0.38f32, 1.3f32, 0.58f32);
    let n = 12;
    for k in 0..n {
        let a0 = (45.0 + 55.0 * k as f32 / n as f32).to_radians();
        let a1 = (45.0 + 55.0 * (k + 1) as f32 / n as f32).to_radians();
        let col = if (k / 2) % 2 == 0 { CREAM } else { TEAL };
        for a in [a0, (a0 + a1) * 0.5] {
            let (x, z) = (hx - hr * a.cos(), hz + hr * a.sin());
            prim(p, [x, -0.6, z], [x, 0.6, z], 0.04, 0.04, col, Mat::Cloth);
        }
        let _ = a1;
    }
    // its iron bows at the sides, and the fringe along its front edge
    for s in [-1.0f32, 1.0] {
        for k in 0..6 {
            let a0 = (45.0 + 55.0 * k as f32 / 6.0).to_radians();
            let a1 = (45.0 + 55.0 * (k + 1) as f32 / 6.0).to_radians();
            prim(
                p,
                [hx - hr * a0.cos(), s * 0.62, hz + hr * a0.sin()],
                [hx - hr * a1.cos(), s * 0.62, hz + hr * a1.sin()],
                0.022,
                0.022,
                0x1a1416ff,
                Mat::Metal,
            );
        }
        rod(
            p,
            [hx, s * 0.62, hz],
            [hx - hr * 0.7, s * 0.62, hz + hr * 0.7],
            0.018,
            BRASS,
            Mat::Metal,
        );
    }
    let a = 100.0f32.to_radians();
    let (fx, fz) = (hx - hr * a.cos(), hz + hr * a.sin());
    for k in 0..9 {
        let y = -0.56 + k as f32 * 0.14;
        prim(
            p,
            [fx, y, fz - 0.02],
            [fx + 0.02, y, fz - 0.12],
            0.045,
            0.03,
            if k % 2 == 0 { CREAM } else { TEAL },
            Mat::Cloth,
        );
    }
}

fn traction(p: &mut Vec<Prim>, b: &mut Vec<BoxP>, ph: usize) {
    let turn = ph as f32 * std::f32::consts::PI / 10.0;
    // the great driving wheels behind, with strakes across their rims, and
    // the steering wheels before
    for s in [-1.0f32, 1.0] {
        let c = [-0.85, s * 0.86, 0.86];
        wheel(
            p, c, 0.86, 0.07, 0.34, 10, turn, 0x26262aff, IRON, 0xa82a1aff,
        );
        for j in 0..14 {
            let a = turn + j as f32 / 14.0 * std::f32::consts::TAU;
            bx(
                b,
                [c[0] + a.cos() * 0.92, c[1], c[2] + a.sin() * 0.92],
                [0.035, 0.2, 0.03],
                0x34343aff,
                Mat::Metal,
            );
        }
        wheel(
            p,
            [1.25, s * 0.72, 0.5],
            0.5,
            0.06,
            0.18,
            8,
            turn * 1.6,
            0x26262aff,
            IRON,
            0xa82a1aff,
        );
    }
    rod(
        p,
        [-0.85, -0.86, 0.86],
        [-0.85, 0.86, 0.86],
        0.07,
        IRON,
        Mat::Metal,
    );
    rod(
        p,
        [1.25, -0.72, 0.5],
        [1.25, 0.72, 0.5],
        0.06,
        IRON,
        Mat::Metal,
    );
    // the boiler lying along it, banded in brass, the smokebox before it
    cyl(
        p,
        [-0.6, 0.0, 1.12],
        [1.3, 0.0, 1.12],
        0.44,
        ENGINE,
        Mat::Metal,
    );
    for x in [-0.35f32, 0.25, 0.85] {
        ring(
            p,
            [x, 0.0, 1.12],
            [1.0, 0.0, 0.0],
            0.45,
            0.025,
            BRASS,
            Mat::Metal,
        );
    }
    cyl(
        p,
        [1.3, 0.0, 1.12],
        [1.62, 0.0, 1.12],
        0.47,
        0x161618ff,
        Mat::Metal,
    );
    // the smokebox door, with its brass hinges and dog
    cyl(
        p,
        [1.62, 0.0, 1.12],
        [1.66, 0.0, 1.12],
        0.36,
        0x222226ff,
        Mat::Metal,
    );
    rod(
        p,
        [1.67, 0.0, 1.0],
        [1.67, 0.0, 1.24],
        0.025,
        BRASS,
        Mat::Metal,
    );
    // its chimney, with a copper cap
    rod(
        p,
        [1.5, 0.0, 1.5],
        [1.5, 0.0, 2.7],
        0.11,
        0x161618ff,
        Mat::Metal,
    );
    for (z, r) in [(2.72f32, 0.12f32), (2.78, 0.14), (2.84, 0.16)] {
        ring(
            p,
            [1.5, 0.0, z],
            [0.0, 0.0, 1.0],
            r,
            0.03,
            COPPER,
            Mat::Metal,
        );
    }
    // the steam dome, brass, and the safety valves
    cyl(
        p,
        [0.35, 0.0, 1.45],
        [0.35, 0.0, 1.7],
        0.17,
        BRASS,
        Mat::Metal,
    );
    prim(
        p,
        [0.35, 0.0, 1.68],
        [0.35, 0.0, 1.74],
        0.15,
        0.08,
        BRASS,
        Mat::Metal,
    );
    rod(
        p,
        [-0.2, 0.0, 1.52],
        [-0.2, 0.0, 1.72],
        0.04,
        BRASS,
        Mat::Metal,
    );
    // the cylinder on top and the crank, the flywheel on the right side
    bx(
        b,
        [0.65, 0.0, 1.62],
        [0.32, 0.14, 0.1],
        0x2a3a30ff,
        Mat::Metal,
    );
    let fw = [0.15f32, 0.68, 1.5];
    for j in 0..18 {
        let a = j as f32 / 18.0 * std::f32::consts::TAU;
        let a2 = (j + 1) as f32 / 18.0 * std::f32::consts::TAU;
        prim(
            p,
            [fw[0] + a.cos() * 0.46, fw[1], fw[2] + a.sin() * 0.46],
            [fw[0] + a2.cos() * 0.46, fw[1], fw[2] + a2.sin() * 0.46],
            0.06,
            0.06,
            0x2a2a30ff,
            Mat::Metal,
        );
    }
    for j in 0..6 {
        let a = turn * 2.0 + j as f32 / 6.0 * std::f32::consts::TAU;
        rod(
            p,
            fw,
            [fw[0] + a.cos() * 0.42, fw[1], fw[2] + a.sin() * 0.42],
            0.025,
            0x2a2a30ff,
            Mat::Metal,
        );
    }
    rod(
        p,
        [fw[0], 0.4, fw[2]],
        [fw[0], 0.74, fw[2]],
        0.06,
        BRASS,
        Mat::Metal,
    );
    // the frame under it all, and the footplate and coal bunker behind
    bx(
        b,
        [0.35, 0.0, 0.62],
        [1.3, 0.34, 0.07],
        0x1a1a1eff,
        Mat::Metal,
    );
    bx(
        b,
        [-1.08, 0.0, 0.66],
        [0.36, 0.58, 0.05],
        0x3a2a1eff,
        Mat::Wood,
    );
    for s in [-1.0f32, 1.0] {
        bx(
            b,
            [-1.08, s * 0.56, 0.98],
            [0.34, 0.04, 0.3],
            ENGINE,
            Mat::Metal,
        );
        rod(
            p,
            [-1.42, s * 0.54, 1.28],
            [-0.72, s * 0.54, 1.28],
            0.018,
            BRASS,
            Mat::Metal,
        );
    }
    bx(b, [-1.42, 0.0, 0.98], [0.04, 0.58, 0.3], ENGINE, Mat::Metal);
    for k in 0..6 {
        let (x, y) = (-1.3 + (k % 3) as f32 * 0.12, -0.36 + (k / 3) as f32 * 0.14);
        prim(
            p,
            [x, y, 1.02],
            [x, y, 1.04],
            0.08,
            0.06,
            0x18181cff,
            Mat::Stone,
        );
    }
    // the firebox door, and the regulator
    bx(
        b,
        [-0.58, 0.0, 1.0],
        [0.03, 0.16, 0.12],
        0x8a3410ff,
        Mat::Matte,
    );
    rod(
        p,
        [-0.6, 0.12, 1.3],
        [-0.72, 0.12, 1.55],
        0.02,
        BRASS,
        Mat::Metal,
    );
    // the headlamps on the smokebox
    for s in [-1.0f32, 1.0] {
        bx(
            b,
            [1.66, s * 0.3, 1.05],
            [0.06, 0.07, 0.08],
            BRASS,
            Mat::Metal,
        );
        bx(
            b,
            [1.725, s * 0.3, 1.05],
            [0.01, 0.05, 0.06],
            GLASS,
            Mat::Matte,
        );
    }
}

/// The middle of a shape, in figure metres.
fn mid_p(pr: &Prim) -> V3 {
    [
        (pr.a[0] + pr.b[0]) * 0.5,
        (pr.a[1] + pr.b[1]) * 0.5,
        (pr.a[2] + pr.b[2]) * 0.5,
    ]
}

/// Mark as in front (the colour's alpha 0xfe) what stands nearer the eye
/// than the driver, seen at heading `th`: everything over the driver's
/// head too (the canopy).
fn mark_front(m: usize, th: f32, p: &mut [Prim], b: &mut [BoxP]) {
    let (sx, sz, _) = driver_seat(m);
    let seat = [sx / M2T, 0.0, sz / M2T];
    let (c, s) = th.sin_cos();
    let (c, s) = (s, c);
    // nearer the eye: further along world x + y
    let depth = |v: V3| {
        let (x, y) = (v[0] - seat[0], v[1] - seat[1]);
        let wx = x * c - y * s;
        let wy = x * s + y * c;
        wx + wy
    };
    let roof = 9.0;
    let front = |v: V3, reach: f32| depth(v) > 0.2 + reach || v[2] > roof;
    for pr in p.iter_mut() {
        let v = mid_p(pr);
        if front(v, pr.ra.max(pr.rb) * 0.5) {
            pr.color = (pr.color & !0xff) | 0xfe;
        }
    }
    for bx in b.iter_mut() {
        if front(bx.c, 0.0) {
            bx.color = (bx.color & !0xff) | 0xfe;
        }
    }
}

/// A fresh atlas for a model: its frames in a grid.
pub fn new_car_atlas() -> Atlas {
    let rows = FRAMES.div_ceil(COLS);
    let (w, h) = (CAR_FW * COLS, CAR_FH * rows);
    Atlas {
        w,
        h,
        fw: CAR_FW,
        fh: CAR_FH,
        rgba: vec![0u8; w * h * 4],
    }
}

/// The heading of frame-heading `h`, in radians (world, from +x towards +y).
pub fn heading_of(h: usize) -> f32 {
    h as f32 / HEADINGS as f32 * std::f32::consts::TAU
}

/// The frame heading nearest `th`.
pub fn nearest_heading(th: f32) -> usize {
    let k = (th / std::f32::consts::TAU * HEADINGS as f32).round() as i64;
    k.rem_euclid(HEADINGS as i64) as usize
}

/// Bake heading `h`, wheel phase `ph` of model `m` into its atlas: the
/// whole carriage, and the parts of it before the driver.
pub fn bake_car_frame(m: usize, atlas: &mut Atlas, h: usize, ph: usize) {
    let th = heading_of(h);
    let (mut p, mut b) = shapes(m, ph);
    mark_front(m, th, &mut p, &mut b);
    let fig = Figure {
        prims: p,
        boxes: b,
        pitch: 0.0,
        roll: 0.0,
        lift: 0.0,
    };
    let (fw, fh, w) = (atlas.fw, atlas.fh, atlas.w);
    let whole = frame(h, ph, false);
    let fr = frame(h, ph, true);
    FRONT_OUT.with(|f| *f.borrow_mut() = Some(vec![0u8; fw * fh * 4]));
    render_frame(
        1.0,
        CAR_ANCHOR,
        fig,
        (th.cos(), th.sin()),
        &mut atlas.rgba,
        w,
        (whole % COLS) * fw,
        (whole / COLS) * fh,
        fw,
        fh,
    );
    let front = FRONT_OUT
        .with(|f| f.borrow_mut().take())
        .unwrap_or_default();
    let (ox, oy) = ((fr % COLS) * fw, (fr / COLS) * fh);
    for y in 0..fh {
        let o = ((oy + y) * w + ox) * 4;
        atlas.rgba[o..o + fw * 4].copy_from_slice(&front[y * fw * 4..(y + 1) * fw * 4]);
    }
}

/// The order headings are baked in: every eighth first, so a carriage
/// shows in some heading near its own at once, then the gaps filled.
pub fn bake_order() -> Vec<usize> {
    let mut v = vec![];
    for step in [8usize, 4, 2, 1] {
        for h in (0..HEADINGS).step_by(step) {
            if !v.contains(&h) {
                v.push(h);
            }
        }
    }
    v
}

/// Bake a whole model at once (the tests and the dev sheet).
pub fn bake_car(m: usize) -> Atlas {
    let mut a = new_car_atlas();
    for h in 0..HEADINGS {
        for ph in 0..PHASES {
            bake_car_frame(m, &mut a, h, ph);
        }
    }
    a
}
