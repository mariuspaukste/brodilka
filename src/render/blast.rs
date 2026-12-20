//! Drawing black powder and the Powder Yard (`game/blast.rs`,
//! `world/yard.rs`): the bodies a blast throws, turned and lit as the
//! solids they are (kegs as banded cylinders with their ends showing,
//! bottles with their necks, bricks, logs and stone as blocks lit on their
//! faces), their shadows on the ground under them; the flecks (sparks,
//! glass, smoke, dust, splinters, embers, drops); the blast itself, a flash
//! and a ball of fire under a rolling pall, a ring of dust thrown along the
//! ground; and the yard's own things: the test walls, broken down as they
//! are beaten, the rubble of the fallen ones, the berm's sandbags and the
//! red flags.

use super::*;
use crate::game::blast::*;
use crate::world::yard::*;

/// towards the eye: what projects to a single point on the screen
const VIEW: V3 = [0.468, 0.468, 0.749];
/// towards the light, from the upper left as everything else is lit
const SUN: V3 = [-0.34, 0.42, 0.84];

/// A colour lit on a face turned `n`, in the stepped ramp a pixel artist
/// would use: cooler as it darkens, warmer in the light.
fn lit(col: u32, n: V3) -> u32 {
    let d = dot(n, SUN);
    let k = (0.62 + 0.55 * d.max(-0.4)).clamp(0.35, 1.25);
    let k = (k * 5.0).round() / 5.0;
    let c = shade(col, k);
    if k < 0.7 {
        mix(c, 0x2a2440ff, 0.18)
    } else if k > 1.0 {
        mix(c, 0xffe8c0ff, 0.1)
    } else {
        c
    }
}

/// The convex hull of points on the screen (Andrew's monotone chain).
fn hull(mut p: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    p.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if p.len() < 3 {
        return p;
    }
    let cr = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut lo: Vec<(f32, f32)> = vec![];
    for &q in &p {
        while lo.len() >= 2 && cr(lo[lo.len() - 2], lo[lo.len() - 1], q) <= 0.0 {
            lo.pop();
        }
        lo.push(q);
    }
    let mut hi: Vec<(f32, f32)> = vec![];
    for &q in p.iter().rev() {
        while hi.len() >= 2 && cr(hi[hi.len() - 2], hi[hi.len() - 1], q) <= 0.0 {
            hi.pop();
        }
        hi.push(q);
    }
    lo.pop();
    hi.pop();
    lo.extend(hi);
    lo
}

/// A polygon's corners cut off, a part `k` of each edge: a hard block
/// softened into a sack's shape.
fn chamfer(p: &[(f32, f32)], k: f32) -> Vec<(f32, f32)> {
    let n = p.len();
    let mut out = Vec::with_capacity(n * 2);
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        out.push((a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k));
        out.push((b.0 + (a.0 - b.0) * k, b.1 + (a.1 - b.1) * k));
    }
    out
}

impl Game {
    fn pt(&self, p: V3) -> (f32, f32) {
        self.scr_h(p[0], p[1], p[2])
    }

    // ------------------------------------------------------------ bodies

    /// The bodies whose middles stand on row `s` (x + y), with their
    /// shadows, after the row's objects.
    pub(super) fn bodies_row(
        &self,
        c: &mut Canvas,
        s: i32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        for b in self.blast.bodies.iter() {
            if (b.p[0] + b.p[1]).round() as i32 != s {
                continue;
            }
            let (tx, ty) = (b.p[0].round() as i32, b.p[1].round() as i32);
            if !self.seen(tx, ty) {
                continue;
            }
            let (sx, sy) = self.pt(b.p);
            if sx < -80.0 || sx > self.w + 80.0 || sy < -120.0 || sy > self.h + 80.0 {
                continue;
            }
            self.body_shadow(c, b, z);
            // rings spreading on the water about what floats
            if b.wet > 0.0 && b.k.floats() {
                let col = column(&self.map, tx, ty);
                if !col.water.is_nan() {
                    let (wx, wy) = self.scr_h(b.p[0], b.p[1], col.water);
                    let r0 = b.radius() * 40.0 * z;
                    for k in 0..2 {
                        let ph = (t * 0.6 + k as f32 * 0.5 + b.id as f32 * 0.37).fract();
                        c.stroke(with_a(0xb8d0e0ff, 0.55 * (1.0 - ph)), self.pix.max(z * 0.8));
                        c.ell_s(
                            wx,
                            wy + 1.0 * z,
                            r0 * (1.0 + ph * 1.6),
                            r0 * 0.5 * (1.0 + ph * 1.6),
                        );
                    }
                    // and it bobs
                    let _ = wy;
                }
            }
            c.outline(INK, self.pix.max(z * 0.75));
            match b.k {
                BK::Keg | BK::Powder => self.keg(c, b, z, t, lights),
                BK::Bottle => self.bottle(c, b, z),
                BK::Flask => self.flask(c, b, z, t, lights),
                BK::Log => self.log(c, b, z),
                BK::Brick | BK::Block | BK::Stave | BK::Crate => self.block(c, b),
            }
            c.outline(0, 0.0);
            // a wooden thing burning in a fire: flames along it, dying as it
            // chars away
            if b.burnt > 0.0 {
                let (wx, wy) = self.wind_way();
                let lean = (wx - wy) * 0.35;
                let life = (1.0 - b.burnt / 8.0).clamp(0.0, 1.0);
                let top = self.pt([b.p[0], b.p[1], b.p[2] + b.ext()[2] * 0.6]);
                let span = b.radius() * 28.0 * z;
                for k in 0..3 {
                    let ph = b.id as f32 * 1.7 + k as f32 * 2.3;
                    let fl = 0.7 + 0.3 * (t * 9.0 + ph).sin();
                    let bx = top.0 + (k as f32 - 1.0) * span * 0.6;
                    let tall = (10.0 + 22.0 * life) * z * fl * if k == 1 { 1.0 } else { 0.7 };
                    self.tongue(
                        c,
                        bx,
                        top.1 + 2.0 * z,
                        tall,
                        5.0 * z,
                        lean,
                        ph,
                        life > 0.3,
                        z,
                        t,
                    );
                }
                lights.push((top.0, top.1, 60.0 * life, 0xff7a28ff));
            }
        }
    }

    /// A body's shadow on what is under it, fainter and wider the higher it
    /// flies.
    fn body_shadow(&self, c: &mut Canvas, b: &Body, z: f32) {
        let (tx, ty) = (b.p[0].round() as i32, b.p[1].round() as i32);
        let col = column(&self.map, tx, ty);
        let floor = if col.water.is_nan() {
            col.top
        } else {
            col.water
        };
        let e = b.ext();
        let up = (b.p[2] - e[2] - floor).max(0.0);
        if up > 6.0 {
            return;
        }
        let a = (0.42 - up * 0.06).max(0.0);
        let (gx, gy) = self.scr_h(b.p[0], b.p[1], floor);
        let spread = 1.0 + up * 0.12;
        c.outline(0, 0.0);
        c.fill(with_a(0x0a0608ff, a));
        c.ell(
            gx + 2.0 * z,
            gy + 1.0 * z,
            (e[0] + e[1]) * 18.0 * z * spread,
            (e[0] + e[1]) * 9.0 * z * spread,
        );
    }

    /// A ring of `n` points about a cylinder's axis at `along` its half
    /// length, `r` out: the world points, and the screen's.
    fn ring(&self, b: &Body, along: f32, r: f32, n: usize) -> Vec<(V3, (f32, f32))> {
        let (a, u, v) = (b.rot[0], b.rot[1], b.rot[2]);
        let mid = add(b.p, mul(a, along));
        (0..n)
            .map(|k| {
                let th = k as f32 / n as f32 * std::f32::consts::TAU;
                let nrm = add(mul(u, th.cos()), mul(v, th.sin()));
                let q = add(mid, mul(nrm, r));
                (nrm, self.pt(q))
            })
            .collect()
    }

    /// A cylinder's side and its end towards the eye, lit; a band of light
    /// down its lit side; `prof` gives its radius along its length (-1..1).
    fn cylinder(&self, c: &mut Canvas, b: &Body, col: u32, end: u32, prof: &[(f32, f32)]) {
        let a = b.rot[0];
        let l = b.half[0];
        let r = b.half[1];
        let n = 14;
        let rings: Vec<Vec<(V3, (f32, f32))>> = prof
            .iter()
            .map(|&(f, k)| self.ring(b, f * l, r * k, n))
            .collect();
        let pts: Vec<(f32, f32)> = rings.iter().flatten().map(|q| q.1).collect();
        // the side, in the colour of the face across to the eye
        let side_n = norm(sub(VIEW, mul(a, dot(VIEW, a))));
        c.fill(lit(col, side_n));
        c.poly(&hull(pts));
        c.outline(0, 0.0);
        // a band of light down the side turned to the sun, and one of
        // shade down the side turned from it, where the eye can see them
        let (first, last) = (&rings[0], &rings[rings.len() - 1]);
        for (shine, k0, k1, colr) in [
            (true, 0.15, 0.55, lit(col, SUN)),
            (false, 0.6, 1.0, lit(col, mul(SUN, -1.0))),
        ] {
            let mut band = vec![];
            let ok = |nrm: V3| {
                let d = dot(nrm, SUN);
                let d = if shine { d } else { -d };
                dot(nrm, VIEW) > 0.05 && d > k0 && d <= k1 + 0.01
            };
            for q in first.iter() {
                if ok(q.0) {
                    band.push(q.1);
                }
            }
            for q in last.iter().rev() {
                if ok(q.0) {
                    band.push(q.1);
                }
            }
            if band.len() >= 3 {
                c.fill(colr);
                c.poly(&hull(band));
            }
        }
        // the end towards the eye
        let s = if dot(a, VIEW) >= 0.0 { 1.0 } else { -1.0 };
        if dot(a, VIEW).abs() > 0.08 {
            let cap = if s > 0.0 { last } else { first };
            let ring: Vec<(f32, f32)> = cap.iter().map(|q| q.1).collect();
            c.outline(INK, self.pix.max(self.zoom * 0.75));
            c.fill(lit(end, mul(a, s)));
            c.poly(&ring);
            c.outline(0, 0.0);
        }
    }

    /// The visible half of a ring about a cylinder: a hoop, a band.
    fn hoop(&self, c: &mut Canvas, b: &Body, along: f32, r: f32, col: u32, w: f32) {
        let ring = self.ring(b, along, r, 16);
        c.stroke(col, w);
        for k in 0..ring.len() {
            let (p, q) = (&ring[k], &ring[(k + 1) % ring.len()]);
            if dot(p.0, VIEW) > -0.05 && dot(q.0, VIEW) > -0.05 {
                c.line(p.1 .0, p.1 .1, q.1 .0, q.1 .1);
            }
        }
    }

    fn keg(
        &self,
        c: &mut Canvas,
        b: &Body,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let powder = b.k == BK::Powder;
        // bellied, narrower at the ends
        let prof = [
            (-1.0, 0.86),
            (-0.5, 0.97),
            (0.0, 1.0),
            (0.5, 0.97),
            (1.0, 0.86),
        ];
        let end = if powder { 0x2a1c14ff } else { 0x9a6a3aff };
        self.cylinder(c, b, b.col, end, &prof);
        let (l, r) = (b.half[0], b.half[1]);
        let iron = 0x2a2a2eff;
        let w = 1.1 * z.max(self.pix * 0.75);
        for f in [-0.82f32, -0.45, 0.45, 0.82] {
            let k = if f.abs() > 0.6 { 0.89 } else { 0.985 };
            self.hoop(c, b, f * l, r * k, iron, w);
        }
        // the staves' joins down its middle, on the side to the eye
        let (a, u, v) = (b.rot[0], b.rot[1], b.rot[2]);
        c.stroke(shade(b.col, 0.6), (0.7 * z).max(self.pix * 0.5));
        for k in 0..10 {
            let th = k as f32 / 10.0 * std::f32::consts::TAU;
            let nrm = add(mul(u, th.cos()), mul(v, th.sin()));
            if dot(nrm, VIEW) < 0.25 {
                continue;
            }
            let p0 = self.pt(add(add(b.p, mul(a, -0.4 * l)), mul(nrm, r)));
            let p1 = self.pt(add(add(b.p, mul(a, 0.4 * l)), mul(nrm, r)));
            c.line(p0.0, p0.1, p1.0, p1.1);
        }
        if powder {
            // the powder-master's red cross, on one side, turning with it
            let nrm = add(mul(u, 0.4f32.cos()), mul(v, 0.4f32.sin()));
            if dot(nrm, VIEW) > 0.2 {
                let m = add(b.p, mul(nrm, r * 1.01));
                let side = cross(a, nrm);
                let arm = |s1: f32, s2: f32| {
                    self.pt(add(m, add(mul(a, s1 * 0.16), mul(side, s2 * 0.13))))
                };
                c.stroke(0xb8241aff, 2.0 * z.max(self.pix * 0.6));
                let (p, q) = (arm(-1.0, -1.0), arm(1.0, 1.0));
                c.line(p.0, p.1, q.0, q.1);
                let (p, q) = (arm(-1.0, 1.0), arm(1.0, -1.0));
                c.line(p.0, p.1, q.0, q.1);
            }
            // the fuse out of its head, and burning if lit
            let head = add(b.p, mul(a, l * 1.02));
            let tip = add(head, add(mul(a, 0.12), mul(u, 0.06)));
            let (p, q) = (self.pt(head), self.pt(tip));
            c.stroke(0xc8b890ff, 1.2 * z.max(self.pix * 0.6));
            c.line(p.0, p.1, q.0, q.1);
            if b.fuse >= 0.0 {
                let fl = 0.7 + (t * 37.0).sin() * 0.3;
                c.fill(with_a(0xffe090ff, 0.9));
                c.ell(q.0, q.1, 2.2 * z * fl, 2.2 * z * fl);
                c.alpha(0.5);
                c.glow(q.0, q.1, 10.0 * z * fl, 0xff9a30ff);
                c.alpha(1.0);
                lights.push((q.0, q.1, 70.0 * fl, 0xff9030ff));
            }
        }
    }

    fn bottle(&self, c: &mut Canvas, b: &Body, z: f32) {
        // the body of it, its shoulder and neck, and the cork
        let (l, r) = (b.half[0], b.half[1]);
        let glass = b.col;
        let mut body = b.clone();
        body.p = add(b.p, mul(b.rot[0], -0.3 * l));
        body.half = [0.7 * l, r, r];
        self.cylinder(
            c,
            &body,
            glass,
            shade(glass, 1.2),
            &[(-1.0, 1.0), (0.85, 1.0), (1.0, 0.7)],
        );
        let mut neck = b.clone();
        neck.p = add(b.p, mul(b.rot[0], 0.7 * l));
        neck.half = [0.3 * l, r * 0.38, r * 0.38];
        self.cylinder(c, &neck, glass, 0x8a6a40ff, &[(-1.0, 1.0), (1.0, 1.0)]);
        // the glint down its lit side
        let n = norm(sub(SUN, mul(b.rot[0], dot(SUN, b.rot[0]))));
        let p0 = self.pt(add(add(b.p, mul(b.rot[0], -0.8 * l)), mul(n, r * 0.8)));
        let p1 = self.pt(add(add(b.p, mul(b.rot[0], 0.25 * l)), mul(n, r * 0.8)));
        c.stroke(with_a(0xe8fff0ff, 0.8), (0.9 * z).max(self.pix * 0.5));
        c.line(p0.0, p0.1, p1.0, p1.1);
    }

    fn flask(
        &self,
        c: &mut Canvas,
        b: &Body,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let (sx, sy) = self.pt(b.p);
        let r = b.half[1] * 34.0 * z;
        c.fill(lit(b.col, [-0.2, 0.2, 0.9]));
        c.ell(sx, sy, r, r);
        c.outline(0, 0.0);
        c.fill(shade(b.col, 1.35));
        c.ell(sx - r * 0.35, sy - r * 0.35, r * 0.3, r * 0.3);
        let neck = self.pt(add(b.p, mul(b.rot[0], b.half[0] * 1.3)));
        c.stroke(0x9ab0b0ff, 1.8 * z.max(self.pix * 0.6));
        c.line(sx, sy, neck.0, neck.1);
        if b.fuse >= 0.0 {
            let fl = 0.7 + (t * 41.0).sin() * 0.3;
            c.fill(0xffe8a0ff);
            c.ell(neck.0, neck.1, 1.8 * z * fl, 1.8 * z * fl);
            c.alpha(0.45);
            c.glow(neck.0, neck.1, 8.0 * z * fl, 0xd070ffff);
            c.alpha(1.0);
            lights.push((neck.0, neck.1, 50.0 * fl, 0xc060ffff));
        }
    }

    fn log(&self, c: &mut Canvas, b: &Body, z: f32) {
        self.cylinder(c, b, b.col, 0xb08a58ff, &[(-1.0, 1.0), (1.0, 1.0)]);
        // the bark's grain along it
        let (a, u, v) = (b.rot[0], b.rot[1], b.rot[2]);
        c.stroke(shade(b.col, 0.62), (0.7 * z).max(self.pix * 0.5));
        for th in [0.6f32, 2.2, 3.9, 5.2] {
            let nrm = add(mul(u, th.cos()), mul(v, th.sin()));
            if dot(nrm, VIEW) < 0.2 {
                continue;
            }
            let p0 = self.pt(add(
                add(b.p, mul(a, -0.85 * b.half[0])),
                mul(nrm, b.half[1]),
            ));
            let p1 = self.pt(add(add(b.p, mul(a, 0.6 * b.half[0])), mul(nrm, b.half[1])));
            c.line(p0.0, p0.1, p1.0, p1.1);
        }
    }

    /// A box lit on each face the eye can see.
    fn block(&self, c: &mut Canvas, b: &Body) {
        let (r, h) = (b.rot, b.half);
        for j in 0..3 {
            for s in [-1.0f32, 1.0] {
                let nrm = mul(r[j], s);
                if dot(nrm, VIEW) <= 0.02 {
                    continue;
                }
                let (k, l) = ((j + 1) % 3, (j + 2) % 3);
                let mid = add(b.p, mul(nrm, h[j]));
                let quad: Vec<(f32, f32)> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .iter()
                    .map(|&(p, q)| self.pt(add(mid, add(mul(r[k], p * h[k]), mul(r[l], q * h[l])))))
                    .collect();
                c.fill(lit(b.col, nrm));
                c.poly(&quad);
                self.block_face(c, b, &quad, j);
            }
        }
    }

    /// The grain of a box's face: a crate's slats and frame, a stave's or a
    /// plank's grain, a brick's worn arris, a stone's chisel marks.
    fn block_face(&self, c: &mut Canvas, b: &Body, q: &[(f32, f32)], axis: usize) {
        let mix2 =
            |a: (f32, f32), b: (f32, f32), k: f32| (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
        let w = self.pix.max(self.zoom * 0.6);
        let saved = c.ink;
        let _ = saved;
        match b.k {
            BK::Crate => {
                // slats across, a frame round
                c.stroke(with_a(shade(b.col, 0.45), 0.9), w);
                for k in [0.33f32, 0.66] {
                    let (p0, p1) = (mix2(q[0], q[3], k), mix2(q[1], q[2], k));
                    c.line(p0.0, p0.1, p1.0, p1.1);
                }
                c.stroke(with_a(shade(b.col, 1.35), 0.7), w);
                let (p0, p1) = (mix2(q[0], q[3], 0.06), mix2(q[1], q[2], 0.06));
                c.line(p0.0, p0.1, p1.0, p1.1);
            }
            BK::Stave if axis != 0 => {
                // the grain along its length
                c.stroke(with_a(shade(b.col, 0.6), 0.7), w);
                let (p0, p1) = (mix2(q[0], q[3], 0.5), mix2(q[1], q[2], 0.5));
                c.line(p0.0, p0.1, p1.0, p1.1);
            }
            BK::Brick => {
                // the arris worn pale along one edge
                c.stroke(with_a(shade(b.col, 1.4), 0.6), w);
                c.line(q[0].0, q[0].1, q[1].0, q[1].1);
            }
            BK::Block => {
                // chisel marks
                c.stroke(with_a(shade(b.col, 0.7), 0.6), w);
                let (p0, p1) = (mix2(q[0], q[2], 0.3), mix2(q[0], q[2], 0.45));
                c.line(p0.0, p0.1, p1.0, p1.1);
                let (p0, p1) = (mix2(q[1], q[3], 0.55), mix2(q[1], q[3], 0.7));
                c.line(p0.0, p0.1, p1.0, p1.1);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ flecks and fire

    /// The flecks, the blasts' fire and smoke, over everything.
    pub(super) fn blast_fx(
        &self,
        c: &mut Canvas,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        if self.blast.bits.is_empty() && self.blast.flashes.is_empty() {
            return;
        }
        c.outline(0, 0.0);
        let px = self.pix.max(z * 0.9);
        // the smoke and dust first, the fire through them, and the flying
        // flecks over all
        self.bits(c, z, t, lights, true);
        for f in self.blast.flashes.iter() {
            if !self.seen(f.p[0].round() as i32, f.p[1].round() as i32) {
                continue;
            }
            let ground = self
                .map
                .surface(f.p[0].round() as i32, f.p[1].round() as i32);
            let k = (f.t / FLASH_T).min(1.0);
            let (gx, gy) = self.scr_h(f.p[0], f.p[1], ground);
            // the shock thrown along the ground
            if f.t < 0.45 {
                let q = f.t / 0.45;
                let rr = f.r * q * 32.0 * z;
                c.stroke(
                    with_a(0xe8d8b0ff, 0.55 * (1.0 - q)),
                    2.5 * z * (1.0 - q) + px,
                );
                c.ell_s(gx, gy, rr, rr * 0.5);
            }
            if f.t >= FLASH_T {
                continue;
            }
            let (sx, sy) = self.pt(f.p);
            let pw = f.power.sqrt();
            // the flash, for a moment brighter than the day
            if f.t < 0.09 {
                c.alpha(0.85 * (1.0 - f.t / 0.09));
                c.glow(sx, sy, 160.0 * z * pw, 0xfff4d0ff);
                c.alpha(1.0);
            }
            // tongues of flame thrown out every way at the first
            if k < 0.3 {
                let q = k / 0.3;
                for i in 0..10 {
                    let a = i as f32 * 0.628 + h2(i, 5, 11) * 0.5;
                    let l = (20.0 + 26.0 * h2(i, 7, 12)) * z * pw * (0.4 + q);
                    let (dx, dy) = (a.cos() * l, a.sin() * l * 0.55 - l * 0.35);
                    c.stroke(
                        with_a(0xffc050ff, 0.9 * (1.0 - q)),
                        (3.0 - 2.0 * q) * z + px,
                    );
                    c.line(sx + dx * 0.3, sy + dy * 0.3, sx + dx, sy + dy);
                }
            }
            // the ball of fire: rolling out and up, lump on lump, its edge
            // reddening and going to soot, its heart white, then yellow,
            // then out
            let grow = 1.0 - (1.0 - k).powi(3);
            let r0 = (12.0 + 40.0 * grow) * z * pw;
            let rise = k * k * 34.0 * z * pw;
            let fade = if k < 0.6 { 1.0 } else { 1.0 - (k - 0.6) / 0.4 };
            let ramp = |stops: &[u32; 4]| -> u32 {
                let x = (k * 3.0).min(2.999);
                let j = x as usize;
                mix(stops[j], stops[j + 1], x - j as f32)
            };
            let seed = (f.p[0] * 7.0 + f.p[1] * 13.0) as i32;
            for (layer, (n, out, size, stops)) in [
                (
                    11,
                    0.62,
                    0.42,
                    [0xffb040ffu32, 0xd84a14ff, 0x6a2a18ff, 0x2a2220ff],
                ),
                (
                    8,
                    0.4,
                    0.38,
                    [0xffe070ff, 0xff9028ff, 0xb83a12ff, 0x3a2820ff],
                ),
                (
                    5,
                    0.18,
                    0.34,
                    [0xfff8d8ff, 0xffd060ff, 0xff8a28ff, 0x5a3020ff],
                ),
            ]
            .into_iter()
            .enumerate()
            {
                if layer == 2 && k > 0.7 {
                    break;
                }
                for i in 0..n {
                    let r = |j: i32| h2(seed + i * 3 + j, layer as i32 * 17 + 5, 13);
                    let a = i as f32 / n as f32 * std::f32::consts::TAU + r(1) * 0.6;
                    let off = out * r0 * (0.7 + 0.5 * r(2));
                    // the upper lumps rise faster: a mushroom of fire
                    let lift = rise * (1.0 + 0.6 * (-a.sin()).max(0.0)) + r0 * 0.25 * k;
                    let (bx, by) = (sx + a.cos() * off, sy - lift + a.sin() * off * 0.55);
                    let rb = r0 * size * (0.8 + 0.4 * r(3));
                    c.fill(with_a(ramp(&stops), 0.95 * fade));
                    c.ell(bx, by, rb, rb * 0.9);
                }
            }
            if k < 0.35 {
                c.fill(with_a(0xffffeeff, 1.0 - k / 0.35));
                c.ell(sx, sy - rise, r0 * 0.3, r0 * 0.26);
            }
            let fade = (1.0 - k).max(0.0);
            lights.push((sx, sy - rise, 260.0 * pw * fade, 0xff9a40ff));
        }
        self.bits(c, z, t, lights, false);
    }

    /// The flecks: the clouds (smoke and dust) or the rest.
    fn bits(
        &self,
        c: &mut Canvas,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
        clouds: bool,
    ) {
        let px = self.pix.max(z * 0.9);
        for b in self.blast.bits.iter() {
            if matches!(b.k, BIT_SMOKE | BIT_DUST) != clouds {
                continue;
            }
            let k = b.t / b.life;
            let (sx, sy) = self.pt(b.p);
            if sx < -60.0 || sx > self.w + 60.0 || sy < -60.0 || sy > self.h + 60.0 {
                continue;
            }
            match b.k {
                BIT_SMOKE => {
                    let r = b.s * 34.0 * z;
                    let a = (1.0 - k) * 0.5 * (k * 6.0).min(1.0);
                    c.haze(sx, sy, r, r * 0.8, with_a(b.col, a));
                }
                BIT_DUST => {
                    let r = b.s * 32.0 * z;
                    c.haze(sx, sy, r, r * 0.55, with_a(b.col, (1.0 - k) * 0.45));
                }
                BIT_SPARK | BIT_EMBER => {
                    let a = 1.0 - k;
                    let (vx, vy) = self.pt(sub(b.p, mul(b.v, 0.025)));
                    c.stroke(with_a(b.col, a), px);
                    c.line(vx, vy, sx, sy);
                    c.fill(with_a(0xfff0c0ff, a));
                    c.rect(sx - px * 0.5, sy - px * 0.5, px, px);
                    if b.k == BIT_EMBER && (t * 9.0 + b.p[0] * 7.0).sin() > 0.6 {
                        lights.push((sx, sy, 20.0, 0xff7020ff));
                    }
                }
                BIT_SHARD => {
                    // a glint now and then as it turns
                    let glint = (t * 23.0 + b.p[0] * 13.0 + b.p[1] * 7.0).sin() > 0.7;
                    let col = if glint { 0xf8fffaff } else { b.col };
                    let a = ((1.0 - k) * 3.0).min(1.0);
                    let s = (b.s * 40.0 * z).max(px);
                    c.fill(with_a(col, a));
                    c.rect(sx - s * 0.5, sy - s * 0.3, s, s * 0.6);
                }
                BIT_HAIL => {
                    // a stone of ice: a streak as it falls, a white pellet
                    // where it lies, melting
                    let a = (1.0 - k * k).max(0.0);
                    let s = (2.2 * z).max(px * 1.5);
                    if b.v[2] < -4.0 {
                        let (tx, ty) = self.pt(sub(b.p, mul(b.v, 0.03)));
                        c.stroke(with_a(0xd8e8f8ff, 0.7 * a), s * 0.8);
                        c.line(tx, ty, sx, sy);
                    }
                    c.fill(with_a(0x40485aff, 0.5 * a));
                    c.rect(sx - s * 0.5, sy, s, s * 0.5);
                    c.fill(with_a(0xf4f8ffff, a));
                    c.rect(sx - s * 0.5, sy - s * 0.5, s, s);
                }
                BIT_LEAF => {
                    // a leaf turning over as it flies: a little lozenge
                    // that narrows and widens
                    let a = ((1.0 - k) * 4.0).min(1.0);
                    let turn = (b.t * 11.0 + b.p[1] * 7.0).sin();
                    let (w2, h2_) = (3.2 * z * turn.abs().max(0.25), 1.8 * z);
                    c.fill(with_a(b.col, a));
                    c.poly(&[(sx - w2, sy), (sx, sy - h2_), (sx + w2, sy), (sx, sy + h2_)]);
                }
                BIT_SPLINTER => {
                    let a = ((1.0 - k) * 3.0).min(1.0);
                    let ang = b.p[0] * 11.0 + b.t * 9.0 * len(b.v).min(4.0);
                    let l = b.s * 50.0 * z;
                    c.stroke(with_a(b.col, a), px);
                    c.line(
                        sx - ang.cos() * l,
                        sy - ang.sin() * l * 0.6,
                        sx + ang.cos() * l,
                        sy + ang.sin() * l * 0.6,
                    );
                }
                _ => {
                    let s = (b.s * 34.0 * z).max(px);
                    c.fill(with_a(b.col, ((b.col & 255) as f32 / 255.0) * (1.0 - k)));
                    c.rect(sx - s * 0.5, sy - s * 0.5, s, s);
                }
            }
        }
    }

    // ------------------------------------------------------------ the yard

    /// A test wall, as much of it as is left: brick, a log palisade or
    /// dressed stone, its top knocked ragged, cracked and blackened by
    /// what it has taken.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn test_wall(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
    ) {
        let i = idx(x, y);
        let mat = style & 3;
        let full = wall_hp(mat) as f32;
        let frac = (self.map.res[i] as f32 / full).clamp(0.0, 1.0);
        let hurt = 1.0 - frac;
        let lev = LH * z;
        let h = wall_height(mat) * (0.3 + 0.7 * frac) * lev;
        let (hw, hh) = (32.0 * z + 0.6, 16.0 * z + 0.6);
        // the top's corners, bitten down where it has been struck
        let hc = |vx: i32, vy: i32| h * (1.0 - hurt * 0.45 * h2(vx * 3 + 1, vy * 5 + 2, 61));
        let (ht, hr, hb, hl) = (hc(x, y), hc(x + 1, y), hc(x + 1, y + 1), hc(x, y + 1));
        let (pt_, pr, pb, pl) = ((sx, sy - hh), (sx + hw, sy), (sx, sy + hh), (sx - hw, sy));
        let up = |p: (f32, f32), hgt: f32| (p.0, p.1 - hgt);
        let mid = |p: (f32, f32), q: (f32, f32)| ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
        let bite = |a: f32, b: f32, k: i32| {
            a.min(b) * (1.0 - hurt * (0.2 + 0.5 * h2(x * 7 + k, y * 3 - k, 62)))
        };
        let (ml, mr) = (mid(pl, pb), mid(pb, pr));
        let (hml, hmr) = (bite(hl, hb, 1), bite(hb, hr, 2));
        let left = [pl, ml, pb, up(pb, hb), up(ml, hml), up(pl, hl)];
        let right = [pb, mr, pr, up(pr, hr), up(mr, hmr), up(pb, hb)];
        let top = [
            up(pt_, ht),
            up(pr, hr),
            up(mr, hmr),
            up(pb, hb),
            up(ml, hml),
            up(pl, hl),
        ];
        let tex = match mat {
            MAT_TIMBER => TEX_WOODWALL,
            MAT_STONE => TEX_ASHLAR,
            _ => TEX_BRICK,
        };
        let ink = self.pix.max(z);
        c.outline(INK, ink);
        self.face_pat(c, tex, false);
        c.poly(&left);
        self.face_pat(c, tex, true);
        c.poly(&right);
        c.outline(0, 0.0);
        let tint = match mat {
            MAT_TIMBER => 0x3a24104a,
            MAT_STONE => 0x2a283010,
            _ => 0xa8381a68,
        };
        c.fill(tint);
        c.poly(&left);
        c.poly(&right);
        c.fill(0x00000060);
        c.poly(&left);
        c.fill(0x00000020);
        c.poly(&right);
        // soot towards the ground, blacker the more it has been blasted
        let soot = 0.3 + hurt * 0.5;
        for face in [&left, &right] {
            c.fill(with_a(0x0a0604ff, 0.18 + hurt * 0.35));
            c.poly(&[
                face[0],
                face[1],
                face[2],
                (face[2].0, face[2].1 - h * soot),
                (face[1].0, face[1].1 - h * soot),
                (face[0].0, face[0].1 - h * soot),
            ]);
        }
        // the palisade's logs, each its own stake
        if mat == MAT_TIMBER {
            c.stroke(0x1a100aff, ink);
            for k in 1..4 {
                let f = k as f32 / 4.0;
                for (a, b, ha, hb2) in [(pl, pb, hl, hb), (pb, pr, hb, hr)] {
                    let p = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                    let hh2 = ha + (hb2 - ha) * f;
                    c.line(p.0, p.1, p.0, p.1 - hh2);
                }
            }
        }
        // the cracks the blasts have opened in it
        if hurt > 0.15 {
            c.stroke(0x0a0604d0, ink);
            for k in 0..(hurt * 6.0) as i32 + 1 {
                let r = |j: i32| h2(x * 13 + k * 7 + j, y * 11 - k * 5, 63);
                let (face, hf) = if k % 2 == 0 {
                    (&left, hml)
                } else {
                    (&right, hmr)
                };
                let f = 0.15 + 0.7 * r(1);
                let base = (
                    face[0].0 + (face[2].0 - face[0].0) * f,
                    face[0].1 + (face[2].1 - face[0].1) * f,
                );
                let y0 = base.1 - hf * (0.2 + 0.5 * r(2));
                let mut p = (base.0, y0);
                for s in 0..3 {
                    let q = (p.0 + (r(3 + s) - 0.5) * 9.0 * z, p.1 - hf * 0.14);
                    c.line(p.0, p.1, q.0, q.1);
                    p = q;
                }
            }
        }
        // its top: the bricks' tops, the stakes' points, the stone's
        // coping
        c.outline(INK, ink);
        let top_col = match mat {
            // (the palisade's top is the logs' ends, in their own shadow)
            MAT_TIMBER => 0x4a321cff,
            MAT_STONE => 0xa8a294ff,
            _ => 0x8a4430ff,
        };
        c.fill(shade(top_col, 0.95 - hurt * 0.3));
        c.poly(&top);
        c.outline(0, 0.0);
        // a broken top is a jumble of what is left loose on it
        if hurt > 0.2 && mat != MAT_TIMBER {
            c.outline(INK, self.pix.max(z * 0.7));
            for k in 0..(hurt * 7.0) as i32 {
                let r = |j: i32| h2(x * 19 + k * 7 + j, y * 23 - k * 3, 66);
                let (u, v) = (r(1), r(2));
                // a point on the top, between its corners
                let a = (
                    top[0].0 + (top[1].0 - top[0].0) * u,
                    top[0].1 + (top[1].1 - top[0].1) * u,
                );
                let b2 = (
                    top[5].0 + (top[3].0 - top[5].0) * u,
                    top[5].1 + (top[3].1 - top[5].1) * u,
                );
                let p = (a.0 + (b2.0 - a.0) * v, a.1 + (b2.1 - a.1) * v);
                let (w2, hh2) = ((4.0 + 4.0 * r(3)) * z, (2.0 + 2.0 * r(3)) * z);
                let hk = (2.0 + 3.0 * r(4)) * z;
                let col = shade(top_col, 0.7 + 0.4 * r(5));
                c.fill(shade(col, 0.7));
                c.poly(&[
                    (p.0 - w2, p.1),
                    (p.0, p.1 + hh2),
                    (p.0, p.1 + hh2 - hk),
                    (p.0 - w2, p.1 - hk),
                ]);
                c.fill(shade(col, 0.85));
                c.poly(&[
                    (p.0, p.1 + hh2),
                    (p.0 + w2, p.1),
                    (p.0 + w2, p.1 - hk),
                    (p.0, p.1 + hh2 - hk),
                ]);
                c.fill(col);
                c.poly(&[
                    (p.0, p.1 - hh2 - hk),
                    (p.0 + w2, p.1 - hk),
                    (p.0, p.1 + hh2 - hk),
                    (p.0 - w2, p.1 - hk),
                ]);
            }
            c.outline(0, 0.0);
        }
        if mat == MAT_TIMBER {
            // sharpened stakes along it
            c.outline(INK, ink);
            c.fill(0x6a4a2aff);
            for k in 0..4 {
                let f = (k as f32 + 0.5) / 4.0;
                let p = (pl.0 + (pb.0 - pl.0) * f, pl.1 + (pb.1 - pl.1) * f);
                let hk = hl + (hb - hl) * f;
                let q = (pb.0 + (pr.0 - pb.0) * f, pb.1 + (pr.1 - pb.1) * f);
                let hq = hb + (hr - hb) * f;
                for (p, hk) in [(p, hk), (q, hq)] {
                    let w = 4.0 * z;
                    c.poly(&[
                        (p.0 - w, p.1 - hk),
                        (p.0, p.1 - hk - 7.0 * z),
                        (p.0 + w, p.1 - hk),
                    ]);
                }
            }
            c.outline(0, 0.0);
        }
    }

    /// What a blast leaves of a test wall: a broken stub and a heap of its
    /// pieces about it.
    pub(super) fn rubble(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
    ) {
        let mat = style & 3;
        let col = match mat {
            MAT_TIMBER => 0x5a3a20ff,
            MAT_STONE => 0x8a8478ff,
            // what fire leaves of furniture: charcoal and ash
            crate::game::blaze::ASH => 0x5a5048ff,
            _ => 0x8a4430ff,
        };
        c.outline(0, 0.0);
        c.fill(0x14100c70);
        c.ell(sx, sy + 2.0 * z, 30.0 * z, 13.0 * z);
        c.outline(INK, self.pix.max(z * 0.8));
        for k in 0..9 {
            let r = |j: i32| h2(x * 17 + k * 5 + j, y * 13 - k * 3, 64);
            let (ox, oy) = ((r(1) - 0.5) * 0.85, (r(2) - 0.5) * 0.85);
            let s = 0.1 + r(3) * 0.12;
            let hgt = (0.06 + r(4) * 0.12) * LH * z;
            let (px, py) = self.scr_h(x as f32 + ox, y as f32 + oy, self.map.surface(x, y));
            let (w2, h2_) = (s * 32.0 * z, s * 16.0 * z);
            let sh = 0.8 + r(5) * 0.35;
            c.fill(shade(col, sh * 0.75));
            c.poly(&[
                (px - w2, py),
                (px, py + h2_),
                (px, py + h2_ - hgt),
                (px - w2, py - hgt),
            ]);
            c.fill(shade(col, sh * 0.9));
            c.poly(&[
                (px, py + h2_),
                (px + w2, py),
                (px + w2, py - hgt),
                (px, py + h2_ - hgt),
            ]);
            c.fill(shade(col, sh * 1.1));
            c.poly(&[
                (px, py - h2_ - hgt),
                (px + w2, py - hgt),
                (px, py + h2_ - hgt),
                (px - w2, py - hgt),
            ]);
        }
        c.outline(0, 0.0);
    }

    /// A berm's sandbags: three courses of sacks, laid along the berm.
    pub(super) fn sandbags(&self, c: &mut Canvas, x: i32, y: i32, z: f32) {
        let along_x = self.map.obj(x - 1, y) == O_SANDBAG || self.map.obj(x + 1, y) == O_SANDBAG;
        let ground = self.map.surface(x, y);
        let burlap = 0x9a8058ff;
        let ink = self.pix.max(z * 0.8);
        for course in 0..3 {
            let zc = ground + 0.13 + course as f32 * 0.24;
            let stagger = if course % 2 == 0 { 0.0 } else { 0.25 };
            // the far row first, then the near
            for row in [-0.2f32, 0.2] {
                for k in 0..2 {
                    let along = -0.25 + k as f32 * 0.5 + stagger - 0.125;
                    let (cx, cy) = if along_x {
                        (x as f32 + along, y as f32 + row)
                    } else {
                        (x as f32 + row, y as f32 + along)
                    };
                    let (ax, ay) = if along_x { (0.25, 0.19) } else { (0.19, 0.25) };
                    let corners: Vec<(f32, f32)> = [
                        (-ax, -ay, -0.12),
                        (ax, -ay, -0.12),
                        (ax, ay, -0.12),
                        (-ax, ay, -0.12),
                        (-ax, -ay, 0.12),
                        (ax, -ay, 0.12),
                        (ax, ay, 0.12),
                        (-ax, ay, 0.12),
                    ]
                    .iter()
                    .map(|&(dx, dy, dz)| self.scr_h(cx + dx, cy + dy, zc + dz))
                    .collect();
                    let tone =
                        0.88 + 0.22 * h2(x * 5 + k + course * 3, y * 7 + (row * 10.0) as i32, 65);
                    c.outline(INK, ink);
                    c.fill(shade(burlap, tone * 0.8));
                    c.poly(&chamfer(&hull(corners.clone()), 0.22));
                    c.outline(0, 0.0);
                    // its rounded top, in the light
                    c.fill(shade(burlap, tone * 1.05));
                    c.poly(&chamfer(&corners[4..8], 0.25));
                }
            }
        }
    }

    /// A red flag on its pole, standing out in the wind.
    pub(super) fn flagpole(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
    ) {
        let tall = 3.0 * LH * z;
        c.outline(INK, self.pix.max(z * 0.8));
        c.fill(0x4a3420ff);
        c.rect(sx - 1.2 * z, sy - tall, 2.4 * z, tall);
        c.fill(0x6a5a3aff);
        c.ell(sx, sy - tall, 1.8 * z, 1.8 * z);
        let ph = t * 4.0 + (x * 3 + y) as f32;
        let w = 18.0 * z;
        let mut pts = vec![];
        for k in 0..=6 {
            let f = k as f32 / 6.0;
            pts.push((
                sx + f * w,
                sy - tall + 2.0 * z + (ph + f * 3.0).sin() * 2.0 * z * f,
            ));
        }
        for k in (0..=6).rev() {
            let f = k as f32 / 6.0;
            let hgt = 10.0 * z * (1.0 - 0.5 * f);
            pts.push((
                sx + f * w,
                sy - tall + 2.0 * z + hgt + (ph + f * 3.0).sin() * 2.0 * z * f,
            ));
        }
        c.fill(0xb01e14ff);
        c.poly(&pts);
        c.outline(0, 0.0);
    }
}
