//! Drawing the old chapel in Hollowmere: soot-black gothic stone with
//! stepped buttresses between tall pointed windows of leaded glass, a steep
//! gabled roof of black slate with iron cresting along the ridge, a rose
//! window in the east gable, pinnacles at the corners, a slender spire with
//! an iron cross, and a crow or two sitting up on the ridge.
//!
//! At night the old mage's candles show green-gold through the glass.

use super::*;

/// the chapel's stone, its shadows, the slate and the iron
const STONE: u32 = 0x4a4c4aff;
pub(super) const SLATE: u32 = 0x30343eff;
const IRON: u32 = 0x141418ff;
/// candlelight through old green glass
const GLASS_LIT: u32 = 0xb8c060ff;
const GLASS_GLOW: u32 = 0xd0e070ff;
const GLASS_DARK: u32 = 0x161c24ff;
/// height of a roof's rise for each tile of its half-span, in pixels at z 1
const PITCH: f32 = 22.0;

impl Game {
    /// Whether the chapel's windows are lit: from dusk until dawn.
    fn chapel_lit(&self) -> bool {
        self.daylight().0 > 0.18
    }

    /// The chapel's own marks on one tile's face of its wall: buttresses at
    /// `piers` (0 its left end, 1 its right), and a lancet window if
    /// `window`. `f(s, h)`
    /// is the point `s` (0..1, left to right on screen) across the face at
    /// height `h`, and `out(s, h, d)` the same stood `d` tiles out from it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn gothic_face(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        f: &dyn Fn(f32, f32) -> (f32, f32),
        out: &dyn Fn(f32, f32, f32) -> (f32, f32),
        hgt: f32,
        bottom: f32,
        outside: bool,
        window: bool,
        piers: &[f32],
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let ink = self.pix.max(z);
        // damp and soot running down from the coping
        c.outline(0, 0.0);
        for k in 0..3 {
            let s = 0.12 + 0.3 * k as f32 + h2(x * 3 + k, y, 91) * 0.2;
            let len = hgt * (0.25 + h2(x, y * 3 + k, 92) * 0.45);
            let (a, b) = (f(s, hgt), f(s, (hgt - len).max(bottom)));
            c.stroke(0x0a140c50, 2.0 * z);
            c.line(a.0, a.1, b.0, b.1);
        }
        // a lancet: a tall pointed arch, a stone surround, leaded glass
        // parted by a mullion, a little round light of tracery in its head
        if window && hgt - bottom > 30.0 * z {
            let (s0, s1) = (0.36, 0.64);
            let (h0, h1) = (bottom.max(hgt * 0.2), hgt * 0.72);
            let arch = |c: &mut Canvas, s0: f32, s1: f32, h0: f32, h1: f32| {
                let sm = (s0 + s1) * 0.5;
                let spring = h1 - (s1 - s0) * 32.0 * z * 0.9;
                let mut pts = vec![f(s0, h0), f(s1, h0), f(s1, spring)];
                // the two arcs meeting in a point
                for k in 1..6 {
                    let t = k as f32 / 6.0;
                    let a = t * std::f32::consts::FRAC_PI_2;
                    pts.push(f(
                        s1 - (s1 - sm) * (1.0 - a.cos()),
                        spring + (h1 - spring) * a.sin(),
                    ));
                }
                pts.push(f(sm, h1));
                for k in (1..6).rev() {
                    let t = k as f32 / 6.0;
                    let a = t * std::f32::consts::FRAC_PI_2;
                    pts.push(f(
                        s0 + (sm - s0) * (1.0 - a.cos()),
                        spring + (h1 - spring) * a.sin(),
                    ));
                }
                pts.push(f(s0, spring));
                c.poly(&pts);
            };
            let lit = outside && self.chapel_lit() && h2(x, y, 93) > 0.2;
            c.outline(INK, ink);
            c.fill(0x5a5c58ff);
            arch(c, s0 - 0.05, s1 + 0.05, h0 - 2.0 * z, h1 + 4.0 * z);
            c.outline(0, 0.0);
            c.fill(if lit { GLASS_LIT } else { GLASS_DARK });
            arch(c, s0, s1, h0, h1);
            if lit {
                c.fill(GLASS_GLOW);
                arch(c, s0 + 0.06, s1 - 0.06, h0 + 4.0 * z, h1 - 8.0 * z);
            } else {
                // a glint of the sky in the old glass
                c.fill(0x5a6a7a50);
                c.poly(&[
                    f(s0 + 0.03, h0 + (h1 - h0) * 0.45),
                    f(s0 + 0.1, h0 + (h1 - h0) * 0.7),
                    f(s0 + 0.14, h0 + (h1 - h0) * 0.7),
                    f(s0 + 0.07, h0 + (h1 - h0) * 0.4),
                ]);
            }
            // the leading: a mullion, transoms, the round light in the head
            c.stroke(0x1a1a1cff, ink);
            let sm = (s0 + s1) * 0.5;
            let (a, b) = (f(sm, h0), f(sm, h1 - 9.0 * z));
            c.line(a.0, a.1, b.0, b.1);
            for k in 1..4 {
                let hh = h0 + (h1 - h0) * k as f32 * 0.2;
                let (a, b) = (f(s0, hh), f(s1, hh));
                c.line(a.0, a.1, b.0, b.1);
            }
            let (rx, ry) = f(sm, h1 - 7.0 * z);
            c.ell_s(rx, ry, 2.2 * z, 2.2 * z);
            // the sill
            c.outline(INK, ink);
            c.fill(0x6a6c66ff);
            c.poly(&[
                f(s0 - 0.07, h0 - 2.0 * z),
                f(s1 + 0.07, h0 - 2.0 * z),
                f(s1 + 0.07, h0 - 4.0 * z),
                f(s0 - 0.07, h0 - 4.0 * z),
            ]);
            if lit {
                let (gx, gy) = f(sm, (h0 + h1) * 0.5);
                c.alpha(0.35);
                c.glow(gx, gy, 14.0 * z, 0xc0e060ff);
                c.alpha(1.0);
                lights.push((gx, gy, 26.0, 0xb0d060ff));
            }
        }
        // a buttress: a pier standing out from the wall, stepped back
        // twice with sloping weatherings on the way up
        let steps = [(0.0, 0.32, 0.3), (0.32, 0.62, 0.21), (0.62, 0.86, 0.12)];
        for &s in piers {
            let (w0, w1) = (s - 0.07, s + 0.07);
            for (k, &(ha, hb, d)) in steps.iter().enumerate() {
                let (ha, hb) = ((hgt * ha).max(bottom), hgt * hb);
                if hb <= ha {
                    continue;
                }
                // its front, and its right-hand side
                let front = [
                    out(w0, ha, d),
                    out(w1, ha, d),
                    out(w1, hb, d),
                    out(w0, hb, d),
                ];
                let side = [
                    out(w1, ha, d),
                    out(w1, ha, 0.0),
                    out(w1, hb, 0.0),
                    out(w1, hb, d),
                ];
                c.outline(INK, ink);
                c.fill(shade(STONE, 0.62));
                c.poly(&side);
                c.fill(shade(STONE, 0.9 - k as f32 * 0.04));
                c.poly(&front);
                // the weathering: a slope from its front back to the next
                let top = [
                    out(w0, hb, d),
                    out(w1, hb, d),
                    out(w1, hb + 6.0 * z, d * 0.4),
                    out(w0, hb + 6.0 * z, d * 0.4),
                ];
                c.fill(shade(STONE, 1.15));
                c.poly(&top);
                c.outline(0, 0.0);
                c.fill(0x0a0e0a30);
                c.poly(&[
                    front[0],
                    front[1],
                    out(w1, ha + 5.0 * z, d),
                    out(w0, ha + 5.0 * z, d),
                ]);
            }
        }
        c.outline(INK, ink);
    }

    /// The chapel's roof, if this is the chapel; true when drawn.
    pub(super) fn gothic_roof(&self, c: &mut Canvas, b: &Building, z: f32, a: f32) -> bool {
        if b.style != WALL_GOTHIC {
            return false;
        }
        let ink = self.pix.max(z);
        // Maidenburg's cathedral: the same work in pale stone, blue slate
        let dom = self.map.in_magd(b.x, b.y);
        let slate = if dom { super::dom::DOM_SLATE } else { SLATE };
        let (bw, bh) = (b.w - 1, b.h - 1);
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32;
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h - floor)
        };
        // the gables stand on the walls' outer faces; the slopes overhang
        // the long walls and run a little past the gables
        let (gx0, gx1) = (b.x as f32 - 0.5, (b.x + bw) as f32 + 0.5);
        let (wy0, wy1) = (b.y as f32 - 0.5, (b.y + bh) as f32 + 0.5);
        let (sx0, sx1) = (gx0 - 0.22, gx1 + 0.22);
        let (y0, y1) = (wy0 - 0.4, wy1 + 0.4);
        let ym = (y0 + y1) * 0.5;
        let ridge = eave + (ym - y0) * PITCH * z;
        let apex = eave + (ym - wy0) * PITCH * z;
        if a < 1.0 {
            c.alpha(a);
        }

        // ---- the far slope
        let north = [
            sp(sx0, y0, eave),
            sp(sx1, y0, eave),
            sp(sx1, ym, ridge),
            sp(sx0, ym, ridge),
        ];
        self.slates(c, &north, 0.55, b, z);
        let snowy = self.snowy(b.x, b.y);
        if snowy {
            self.snow_slope(c, &north, 0.55, b.x * 13 + b.y * 7, z, false, slate);
        }

        // ---- the east gable: stone, with a rose window
        let gable = [sp(gx1, wy0, eave), sp(gx1, wy1, eave), sp(gx1, ym, apex)];
        c.outline(INK, ink);
        self.face_pat(c, TEX_ASHLAR, true);
        c.poly(&gable);
        c.outline(0, 0.0);
        c.fill(if dom { 0xc8b89850 } else { 0x0a100eb0 });
        c.poly(&gable);
        c.fill(if dom { 0x20180c18 } else { 0x0a140c40 });
        c.poly(&[
            sp(gx1, wy0 + 0.6, eave),
            sp(gx1, wy1 - 0.6, eave),
            sp(gx1, ym, apex - 8.0 * z),
        ]);
        self.rose(c, gx1, ym, eave + (apex - eave) * 0.42, sp, z);
        // the coping along the gable's edges
        c.stroke(shade(STONE, 1.2), 2.0 * ink);
        c.line(gable[0].0, gable[0].1, gable[2].0, gable[2].1);
        c.line(gable[1].0, gable[1].1, gable[2].0, gable[2].1);

        // ---- the near slope
        let south = [
            sp(sx0, y1, eave),
            sp(sx1, y1, eave),
            sp(sx1, ym, ridge),
            sp(sx0, ym, ridge),
        ];
        self.slates(c, &south, 1.0, b, z);
        if snowy {
            self.snow_slope(c, &south, 1.0, b.x * 13 + b.y * 7 + 303, z, true, slate);
        }
        // the verge boards where the slopes end over the gable
        c.stroke(shade(SLATE, 0.4), 1.5 * ink);
        for p in [sp(sx1, y0, eave), sp(sx1, y1, eave)] {
            let r = sp(sx1, ym, ridge);
            c.line(p.0, p.1, r.0, r.1);
        }

        // ---- the ridge, crested in iron
        let (r0, r1) = (sp(sx0, ym, ridge), sp(sx1, ym, ridge));
        c.stroke(shade(SLATE, 0.5), 2.5 * ink);
        c.line(r0.0, r0.1, r1.0, r1.1);
        if snowy {
            self.snow_ridge(c, r0, r1, z);
        }
        c.stroke(IRON, ink);
        let n = ((sx1 - sx0) * 2.0) as i32;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (px, py) = (r0.0 + (r1.0 - r0.0) * t, r0.1 + (r1.1 - r0.1) * t);
            let hh = if k % 2 == 0 { 6.0 } else { 4.0 } * z;
            c.line(px, py, px, py - hh);
            if k % 2 == 0 {
                c.fill(IRON);
                c.ell(px, py - hh, 1.0 * z, 1.4 * z);
            }
        }

        // ---- pinnacles on the near corners, over the buttresses
        for (px, py) in [(gx0, wy1), (gx1, wy1), (gx1, wy0)] {
            self.pinnacle(c, sp(px, py, eave), 26.0 * z, 3.2 * z, ink);
        }
        // ---- an iron cross on the east gable's apex, a finial on the west
        let (ex, ey) = sp(gx1 + 0.05, ym, apex);
        c.stroke(IRON, 2.0 * ink);
        c.line(ex, ey, ex, ey - 16.0 * z);
        c.line(ex - 4.5 * z, ey - 11.0 * z, ex + 4.5 * z, ey - 11.0 * z);
        self.pinnacle(c, sp(gx0, ym, ridge), 16.0 * z, 2.6 * z, ink);

        // ---- the spire: a belfry stage on the ridge, then a tall needle
        let (fx, fy) = (gx0 + (gx1 - gx0) * 0.3, ym);
        self.spire(c, fx, fy, ridge, sp, z);

        // ---- crows on the ridge
        for (k, t) in [0.58f32, 0.82].iter().enumerate().filter(|_| !dom) {
            let (px, py) = (r0.0 + (r1.0 - r0.0) * t, r0.1 + (r1.1 - r0.1) * t);
            let bob = ((self.clock * 0.7 + k as f32 * 2.1).sin() > 0.93) as i32 as f32;
            self.crow(c, px, py - 1.0 * z, z, k % 2 == 0, bob);
        }
        if a < 1.0 {
            c.alpha(1.0);
        }
        true
    }

    /// One slope of black slate: courses of fish-scale slates parallel to
    /// the eave, the odd one slipped or green with moss.
    pub(super) fn slates(
        &self,
        c: &mut Canvas,
        pts: &[(f32, f32); 4],
        k: f32,
        b: &Building,
        z: f32,
    ) {
        let ink = self.pix.max(z);
        let slate = if self.map.in_magd(b.x, b.y) {
            super::dom::DOM_SLATE
        } else {
            SLATE
        };
        c.outline(INK, ink);
        c.fill(shade(slate, k));
        c.poly(pts);
        c.outline(0, 0.0);
        let lerp =
            |p: (f32, f32), q: (f32, f32), t: f32| (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
        // pts: eave left, eave right, ridge right, ridge left
        let n = 11;
        for r in 0..n {
            let t0 = r as f32 / n as f32;
            let t1 = (r + 1) as f32 / n as f32;
            let (l0, l1) = (lerp(pts[0], pts[3], t0), lerp(pts[1], pts[2], t0));
            let (m0, m1) = (lerp(pts[0], pts[3], t1), lerp(pts[1], pts[2], t1));
            // the course's lit lower lip, and the dark line above it
            c.stroke(with_a(shade(slate, k * 1.6), 0.55), ink);
            let (o0, o1) = (lerp(l0, m0, 0.15), lerp(l1, m1, 0.15));
            c.line(o0.0, o0.1, o1.0, o1.1);
            if r > 0 {
                c.stroke(shade(slate, k * 0.55), ink);
                c.line(l0.0, l0.1, l1.0, l1.1);
            }
            // the rounded tails of the slates
            let len = ((l1.0 - l0.0).powi(2) + (l1.1 - l0.1).powi(2)).sqrt();
            let m = (len / (6.0 * z)).floor() as i32;
            for j in 0..m {
                let f = (j as f32 + if r % 2 == 0 { 0.5 } else { 1.0 }) / (m as f32 + 0.5);
                if f >= 1.0 {
                    continue;
                }
                let p = lerp(l0, l1, f);
                let hv = h2(b.x * 31 + r, b.y * 17 + j, (k * 10.0) as i32);
                let col = if hv < 0.08 {
                    0x00000060
                } else if hv > 0.93 {
                    0x3a5a2a90
                } else {
                    with_a(shade(slate, k * 0.6), 0.8)
                };
                c.stroke(col, ink);
                c.line(p.0, p.1, p.0, p.1 - 2.5 * z);
            }
        }
        // the eave
        c.stroke(shade(slate, k * 0.35), 1.5 * ink);
        c.line(pts[0].0, pts[0].1, pts[1].0, pts[1].1);
    }

    /// A rose window in the east gable, centred `h` up at (x, y): a ring of
    /// stone, petals of glass about a hub, spokes of tracery.
    fn rose(
        &self,
        c: &mut Canvas,
        x: f32,
        y: f32,
        h: f32,
        sp: impl Fn(f32, f32, f32) -> (f32, f32),
        z: f32,
    ) {
        let ink = self.pix.max(z);
        let ring = |r: f32| -> Vec<(f32, f32)> {
            (0..16)
                .map(|k| {
                    let a = k as f32 / 16.0 * std::f32::consts::TAU;
                    sp(x, y + a.cos() * r, h + a.sin() * r * 32.0 * z)
                })
                .collect()
        };
        let lit = self.chapel_lit();
        c.outline(INK, ink);
        c.fill(0x5a5c58ff);
        c.poly(&ring(0.62));
        c.outline(0, 0.0);
        c.fill(if lit { GLASS_LIT } else { GLASS_DARK });
        c.poly(&ring(0.5));
        if lit {
            c.fill(0xc04a3aff);
            c.poly(&ring(0.18));
        } else {
            c.fill(0x3a1a2280);
            c.poly(&ring(0.18));
        }
        c.stroke(0x1a1a1cff, ink);
        let hub = sp(x, y, h);
        for k in 0..8 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            let p = sp(x, y + a.cos() * 0.5, h + a.sin() * 0.5 * 32.0 * z);
            c.line(hub.0, hub.1, p.0, p.1);
        }
        c.poly_s(&ring(0.3));
        if lit {
            c.alpha(0.3);
            c.glow(hub.0, hub.1, 16.0 * z, 0xc0e060ff);
            c.alpha(1.0);
        }
        c.outline(INK, ink);
    }

    /// A slender stone pinnacle standing on (x, y): `h` tall, `r` wide.
    fn pinnacle(&self, c: &mut Canvas, (x, y): (f32, f32), h: f32, r: f32, ink: f32) {
        c.outline(INK, ink);
        c.fill(shade(STONE, 0.75));
        c.poly(&[
            (x - r, y),
            (x, y + r * 0.5),
            (x, y - h),
            (x - r, y - h * 0.3),
        ]);
        c.fill(shade(STONE, 0.5));
        c.poly(&[
            (x, y + r * 0.5),
            (x + r, y),
            (x + r, y - h * 0.3),
            (x, y - h),
        ]);
        c.outline(0, 0.0);
        // crockets: little knobs up its edges
        c.fill(shade(STONE, 1.1));
        for k in 1..4 {
            let t = k as f32 / 4.0;
            c.ell(
                x - r * (1.0 - t),
                y - h * (0.3 + 0.7 * t),
                r * 0.35,
                r * 0.3,
            );
        }
        c.fill(IRON);
        c.ell(x, y - h, r * 0.4, r * 0.4);
        c.outline(INK, ink);
    }

    /// The spire on the ridge at (x, y): a square belfry of stone with
    /// pointed louvred openings, then a needle of slate and an iron cross.
    fn spire(
        &self,
        c: &mut Canvas,
        x: f32,
        y: f32,
        ridge: f32,
        sp: impl Fn(f32, f32, f32) -> (f32, f32),
        z: f32,
    ) {
        let ink = self.pix.max(z);
        let r = 0.55;
        let base = ridge - 14.0 * z;
        let top = ridge + 20.0 * z;
        let tip = top + 74.0 * z;
        // the belfry: its south and east faces
        let south = [
            sp(x - r, y + r, base),
            sp(x + r, y + r, base),
            sp(x + r, y + r, top),
            sp(x - r, y + r, top),
        ];
        let east = [
            sp(x + r, y + r, base),
            sp(x + r, y - r, base),
            sp(x + r, y - r, top),
            sp(x + r, y + r, top),
        ];
        c.outline(INK, ink);
        c.fill(shade(STONE, 0.85));
        c.poly(&south);
        c.fill(shade(STONE, 0.6));
        c.poly(&east);
        c.outline(0, 0.0);
        // a pointed opening on each face, louvred
        for (face, east) in [(&south, false), (&east, true)] {
            let f = |s: f32, h: f32| {
                let (a, b) = (face[0], face[1]);
                let px = a.0 + (b.0 - a.0) * s;
                let py = a.1 + (b.1 - a.1) * s;
                (px, py - (h - base))
            };
            let (h0, h1) = (base + 12.0 * z, top - 4.0 * z);
            c.fill(0x0c0c10ff);
            c.poly(&[
                f(0.32, h0),
                f(0.68, h0),
                f(0.68, h1 - 7.0 * z),
                f(0.5, h1),
                f(0.32, h1 - 7.0 * z),
            ]);
            c.stroke(if east { 0x2a2a2aff } else { 0x3a3a3aff }, ink);
            for k in 1..4 {
                let hh = h0 + (h1 - 8.0 * z - h0) * k as f32 / 4.0;
                let (a, b) = (f(0.34, hh), f(0.66, hh - 2.0 * z));
                c.line(a.0, a.1, b.0, b.1);
            }
        }
        // a cornice
        c.stroke(shade(STONE, 1.25), 2.0 * ink);
        c.line(south[3].0, south[3].1, south[2].0, south[2].1);
        c.line(east[3].0, east[3].1, east[2].0, east[2].1);
        // the needle: two faces of slate up to the point
        let apex = sp(x, y, tip);
        let (a, b, d) = (
            sp(x - r, y + r, top),
            sp(x + r, y + r, top),
            sp(x + r, y - r, top),
        );
        c.outline(INK, ink);
        c.fill(shade(SLATE, 1.05));
        c.poly(&[a, b, apex]);
        c.fill(shade(SLATE, 0.62));
        c.poly(&[b, d, apex]);
        c.outline(0, 0.0);
        c.stroke(shade(SLATE, 0.45), ink);
        for k in 1..7 {
            let t = k as f32 / 7.0;
            let l = |p: (f32, f32)| (p.0 + (apex.0 - p.0) * t, p.1 + (apex.1 - p.1) * t);
            let (p, q, s) = (l(a), l(b), l(d));
            c.line(p.0, p.1, q.0, q.1);
            c.line(q.0, q.1, s.0, s.1);
        }
        c.stroke(shade(SLATE, 1.6), ink);
        c.line(b.0, b.1, apex.0, apex.1);
        // the cross, and a weathercock gone green
        c.stroke(IRON, 2.0 * ink);
        c.line(apex.0, apex.1, apex.0, apex.1 - 18.0 * z);
        c.line(
            apex.0 - 5.0 * z,
            apex.1 - 12.0 * z,
            apex.0 + 5.0 * z,
            apex.1 - 12.0 * z,
        );
        c.outline(INK, ink);
    }

    /// A crow sitting at (x, y), facing right or left; `bob` lifts its head.
    fn crow(&self, c: &mut Canvas, x: f32, y: f32, z: f32, right: bool, bob: f32) {
        let ink = self.pix.max(z);
        let d = if right { 1.0 } else { -1.0 };
        c.outline(INK, ink);
        c.fill(0x16141cff);
        // the body, the tail, the head and beak
        c.ell(x, y - 3.5 * z, 4.0 * z, 3.0 * z);
        c.poly(&[
            (x - d * 3.0 * z, y - 4.0 * z),
            (x - d * 8.0 * z, y - 1.0 * z),
            (x - d * 7.0 * z, y),
            (x - d * 2.0 * z, y - 2.5 * z),
        ]);
        let hy = y - (7.5 + bob * 1.5) * z;
        c.ell(x + d * 3.0 * z, hy, 2.2 * z, 2.0 * z);
        c.outline(0, 0.0);
        c.fill(0x2a2620ff);
        c.poly(&[
            (x + d * 4.8 * z, hy - 0.6 * z),
            (x + d * 7.5 * z, hy + 0.4 * z),
            (x + d * 4.8 * z, hy + 0.9 * z),
        ]);
        // a sheen on the wing, a glint of an eye
        c.fill(0x3a4a6a90);
        c.ell(x - d * 0.5 * z, y - 4.5 * z, 2.2 * z, 1.0 * z);
        c.fill(0xd8d0a0ff);
        c.rect(x + d * 3.4 * z, hy - 0.8 * z, 0.8 * z, 0.8 * z);
        c.outline(INK, ink);
    }
}
