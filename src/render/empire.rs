//! Drawing the empires' buildings (`world/empires.rs`): the tints of their
//! walls; the arches of the Colosseum and the aqueduct, tier on tier; and
//! China's roofs, hipped and hollowed, the eaves swept up at the corners,
//! tube tiles running down them, beasts at the ridge's ends, and the
//! pagoda's skirt of eaves round every storey under a spire.

use super::*;

/// A colour washed over a wall's faces in this style (0: none): Rome's
/// ochre stucco, the red of China's palaces and temples.
pub fn style_tint(style: u8) -> u32 {
    match style & !FACE_S {
        WALL_ROMAN => 0xc8883a48,
        WALL_MARBLE => 0xf4f0e870,
        WALL_CHPALACE => 0xa81a14a8,
        WALL_ARENA | WALL_AQUEDUCT => 0xd8b07830,
        WALL_TULOU => 0xb0783c80,
        WALL_JIANGNAN => 0xf4f4f090,
        WALL_LONGHOUSE => 0x3a261860,
        WALL_RORBU => 0x8c302490,
        WALL_HOWE => 0x20242c90,
        WALL_CROOK => 0x8c7c5490,
        WALL_BEEHIVE => 0xb8804890,
        WALL_THATCH => 0xa8603890,
        WALL_SALT => 0xf0f6fcb0,
        WALL_REDROCK => 0xa8442890,
        WALL_GREATWALL | WALL_GREATTOWER => 0x30303020,
        _ => 0,
    }
}

/// The battlements' stone in the empires' walls, if theirs.
pub fn empire_merlon(style: u8) -> Option<u32> {
    match style & !FACE_S {
        WALL_ROMWALL | WALL_ROMTOWER => Some(0x8a4a34ff),
        WALL_GREATWALL | WALL_GREATTOWER => Some(0x6e7074ff),
        _ => None,
    }
}

impl Game {
    /// The arches on the outward faces of a wall tile of the Colosseum (three
    /// tiers of them, an attic over) or of the aqueduct (a tall arch below,
    /// a row of smaller ones above, the channel on top).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn arches(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        hgt: f32,
        style: u8,
        z: f32,
    ) {
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let ink = self.pix.max(z);
        let arena = style == WALL_ARENA;
        // the faces that look out: +y (left on screen) and +x (right)
        let out = |nx: i32, ny: i32| self.map.obj(nx, ny) != O_WALL;
        let faces = [
            (out(x, y + 1), (sx - hw, sy), (sx, sy + hh), 0.62f32),
            (out(x + 1, y), (sx, sy + hh), (sx + hw, sy), 0.8),
        ];
        let tiers: &[(f32, f32, f32)] = if arena {
            // (bottom, top, width) as shares of the height and the face
            &[(0.02, 0.3, 0.56), (0.34, 0.6, 0.5), (0.64, 0.88, 0.44)]
        } else {
            &[(0.0, 0.62, 0.66), (0.68, 0.9, 0.36)]
        };
        for (open, a, b, k) in faces {
            if !open {
                continue;
            }
            let at = |u: f32, h: f32| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u - h * hgt);
            // the cornices between the tiers
            c.stroke(shade(0xe8d8b8ff, k), 1.4 * ink);
            for &(_, top, _) in tiers {
                let (p, q) = (at(0.0, top + 0.02), at(1.0, top + 0.02));
                c.line(p.0, p.1, q.0, q.1);
            }
            for &(lo, top, w) in tiers {
                let (u0, u1) = (0.5 - w / 2.0, 0.5 + w / 2.0);
                let spring = top - (top - lo) * 0.28;
                let mut pts = vec![at(u0, lo), at(u0, spring)];
                for s in 1..8 {
                    let t = s as f32 / 8.0 * std::f32::consts::PI;
                    let u = 0.5 - t.cos() * w / 2.0;
                    let h = spring + t.sin() * (top - spring);
                    pts.push(at(u, h));
                }
                pts.push(at(u1, spring));
                pts.push(at(u1, lo));
                // the dark of the arcade within, or the air through the
                // aqueduct, and a lit edge on the arch's far jamb
                c.outline(INK, ink);
                c.fill(if arena { 0x0a0808f0 } else { 0x2a2a24b0 });
                c.poly(&pts);
                c.outline(0, 0.0);
                c.stroke(shade(0xf0e0c0ff, k), ink);
                let (p, q) = (at(u1, lo), at(u1, spring));
                c.line(p.0, p.1, q.0, q.1);
            }
            if arena {
                // the attic's little square windows
                c.fill(0x2a2018c0);
                for u in [0.3f32, 0.7] {
                    let (p0, p1, p2, p3) = (
                        at(u - 0.06, 0.92),
                        at(u + 0.06, 0.92),
                        at(u + 0.06, 0.97),
                        at(u - 0.06, 0.97),
                    );
                    c.poly(&[p0, p1, p2, p3]);
                }
            }
        }
        if !arena {
            // water running in the channel along the top
            c.outline(0, 0.0);
            c.fill(0x3a6a8ac0);
            let top = sy - hgt;
            c.ell(sx, top, 10.0 * z, 4.0 * z);
        }
        c.outline(INK, ink);
    }

    /// A Chinese roof over a building in one of China's styles, or the
    /// pagoda's eaves and spire. True when drawn.
    pub(super) fn china_roof(&self, c: &mut Canvas, b: &Building, z: f32, a: f32) -> bool {
        if matches!(b.style, WALL_JIANGNAN | WALL_MINNAN) {
            return self.gable_roof(c, b, z, a);
        }
        if !matches!(b.style, WALL_CHINA | WALL_CHPALACE | WALL_PAGODA) {
            return false;
        }
        let ink = self.pix.max(z);
        let (bw, bh) = (b.w - 1, b.h - 1);
        let storeys = b.storeys();
        let st = STOREY_PX * z * wall_h(b.style);
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h - floor)
        };
        // glazed tiles: grey on the houses, yellow on the Emperor's hall,
        // green on the temples and the pagoda
        let base = match b.style {
            WALL_CHPALACE if b.vendor == V_RAJA => 0xc8961eff,
            WALL_CHPALACE | WALL_PAGODA => 0x2e6a4aff,
            _ => 0x4a4e56ff,
        };
        if a < 1.0 {
            c.alpha(a);
        }
        // the pagoda: a skirt of eaves round each storey (its front sides:
        // the back ones are behind the tower)
        if b.style == WALL_PAGODA {
            for k in 1..storeys {
                let h = st * k as f32;
                self.skirt(c, b, &sp, h, base, z, ink);
            }
        }
        let over = if b.style == WALL_PAGODA { 1.0 } else { 1.05 };
        let (x0, y0, x1, y1) = (
            b.x as f32 - over,
            b.y as f32 - over,
            (b.x + bw) as f32 + over,
            (b.y + bh) as f32 + over,
        );
        let eave = st * storeys as f32;
        let ym = (y0 + y1) / 2.0;
        let half = (y1 - y0) / 2.0;
        // a pagoda's roof comes to a point; a hall's to a ridge along it
        // (a hall's hipped ends are short and steep, its ridge long)
        let (rx0, rx1) = if b.style == WALL_PAGODA {
            ((x0 + x1) / 2.0, (x0 + x1) / 2.0)
        } else {
            (x0 + half * 0.55, x1 - half * 0.55)
        };
        let rise = if b.style == WALL_PAGODA {
            44.0 * z
        } else {
            30.0 * z * (b.h as f32 / 6.0).sqrt()
        };
        let lift = 9.0 * z;
        // faces as (eave from, eave to, ridge from, ridge to, light), back
        // ones first
        let faces: [((f32, f32), (f32, f32), (f32, f32), (f32, f32), f32); 4] = [
            ((x0, y0), (x1, y0), (rx0, ym), (rx1, ym), 0.62),
            ((x0, y1), (x0, y0), (rx0, ym), (rx0, ym), 0.9),
            ((x1, y0), (x1, y1), (rx1, ym), (rx1, ym), 0.72),
            ((x0, y1), (x1, y1), (rx0, ym), (rx1, ym), 1.0),
        ];
        // a point of a face: s along the eave, f up toward the ridge; the
        // slope hollowed (flat at the eave, steep near the ridge) and the
        // eave swept up toward the corners
        let pt = |fc: &((f32, f32), (f32, f32), (f32, f32), (f32, f32), f32), s: f32, f: f32| {
            let (e0, e1, r0, r1, _) = *fc;
            let ex = e0.0 + (e1.0 - e0.0) * s;
            let ey = e0.1 + (e1.1 - e0.1) * s;
            let rx = r0.0 + (r1.0 - r0.0) * s;
            let ry = r0.1 + (r1.1 - r0.1) * s;
            let (px, py) = (ex + (rx - ex) * f, ey + (ry - ey) * f);
            let corner = (2.0 * s - 1.0).abs().powi(4);
            let h = eave + rise * f.powf(1.7) + lift * corner * (1.0 - f).powi(2);
            sp(px, py, h)
        };
        let (ns, nf) = (8, 5);
        for fc in faces.iter() {
            let k = fc.4;
            for j in 0..nf {
                let (f0, f1) = (j as f32 / nf as f32, (j + 1) as f32 / nf as f32);
                for i in 0..ns {
                    let (s0, s1) = (i as f32 / ns as f32, (i + 1) as f32 / ns as f32);
                    let tone = [0.97, 1.0, 1.03, 0.99][((i * 3 + j) % 4) as usize];
                    c.outline(0, 0.0);
                    // the flat lower slope catches more of the sky
                    c.fill(shade(base, k * tone * (1.06 - 0.16 * f1)));
                    c.poly(&[
                        pt(fc, s0, f0),
                        pt(fc, s1, f0),
                        pt(fc, s1, f1),
                        pt(fc, s0, f1),
                    ]);
                }
            }
            // the rows of tube tiles running down the slope
            c.stroke(shade(base, k * 0.78), ink);
            let rows = 12;
            for i in 1..rows {
                let s = i as f32 / rows as f32;
                let mut prev = pt(fc, s, 0.0);
                for j in 1..=nf {
                    let q = pt(fc, s, j as f32 / nf as f32);
                    c.line(prev.0, prev.1, q.0, q.1);
                    prev = q;
                }
            }
            // the eave's edge: dark tile ends over a lit fascia
            c.stroke(shade(base, k * 0.35), 2.2 * ink);
            let mut prev = pt(fc, 0.0, 0.0);
            for i in 1..=ns {
                let q = pt(fc, i as f32 / ns as f32, 0.0);
                c.line(prev.0, prev.1, q.0, q.1);
                prev = q;
            }
            c.stroke(0x8a2a1aff, ink);
            let mut prev = pt(fc, 0.0, 0.0);
            for i in 1..=ns {
                let q = pt(fc, i as f32 / ns as f32, 0.0);
                c.line(prev.0, prev.1 + 2.0 * z, q.0, q.1 + 2.0 * z);
                prev = q;
            }
            // the hips: from the corners up to the ridge
            c.stroke(shade(base, 0.5), 2.0 * ink);
            for s in [0.0f32, 1.0] {
                let mut prev = pt(fc, s, 0.0);
                for j in 1..=nf {
                    let q = pt(fc, s, j as f32 / nf as f32);
                    c.line(prev.0, prev.1, q.0, q.1);
                    prev = q;
                }
            }
        }
        let (r0, r1) = (sp(rx0, ym, eave + rise), sp(rx1, ym, eave + rise));
        if b.style == WALL_PAGODA {
            // the spire: a stack of rings on a pole, a jewel at the top
            c.outline(INK, ink);
            c.stroke(0x8a7a4aff, 2.0 * ink);
            c.line(r0.0, r0.1, r0.0, r0.1 - 34.0 * z);
            c.fill(0xb89a4aff);
            for k in 0..5 {
                let w = (6.0 - k as f32) * z;
                c.ell(r0.0, r0.1 - (8.0 + k as f32 * 5.0) * z, w, w * 0.45);
            }
            c.fill(0xe8c050ff);
            c.ell(r0.0, r0.1 - 38.0 * z, 3.0 * z, 3.6 * z);
        } else {
            // the ridge, and a beast curling up at each end
            c.stroke(shade(base, 0.4), 3.0 * ink);
            c.line(r0.0, r0.1, r1.0, r1.1);
            c.outline(INK, ink);
            c.fill(shade(base, 0.55));
            for (p, dir) in [(r0, -1.0f32), (r1, 1.0)] {
                c.poly(&[
                    (p.0 - 2.0 * z * dir, p.1 + 1.0 * z),
                    (p.0 + 2.0 * z * dir, p.1 - 7.0 * z),
                    (p.0 + 5.0 * z * dir, p.1 - 9.0 * z),
                    (p.0 + 3.0 * z * dir, p.1 - 4.0 * z),
                    (p.0 + 2.0 * z * dir, p.1 + 1.0 * z),
                ]);
            }
            if b.vendor == V_RAJA {
                // a flaming pearl at the middle of the Emperor's ridge
                let m = ((r0.0 + r1.0) / 2.0, (r0.1 + r1.1) / 2.0);
                c.fill(0xe8c050ff);
                c.ell(m.0, m.1 - 4.0 * z, 3.0 * z, 3.0 * z);
            }
        }
        if a < 1.0 {
            c.alpha(1.0);
        }
        c.outline(INK, ink);
        true
    }

    /// The south's roofs: two plain slopes between gable walls. In Suzhou
    /// (`WALL_JIANGNAN`) the tiles are black and the gables, whitewashed,
    /// climb over the roof in steps, to keep a neighbour's fire out; in
    /// Quanzhou (`WALL_MINNAN`) the tiles are red and the ridge is a long
    /// curve, its ends split like a swallow's tail.
    fn gable_roof(&self, c: &mut Canvas, b: &Building, z: f32, a: f32) -> bool {
        let ink = self.pix.max(z);
        let port = b.style == WALL_MINNAN;
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h * z - eave - floor)
        };
        let base = if port { 0xa4492cff } else { 0x33383fff };
        let (x0, x1) = (b.x as f32 - 0.55, (b.x + b.w - 1) as f32 + 0.55);
        let (y0, y1) = (b.y as f32 - 0.95, (b.y + b.h - 1) as f32 + 0.95);
        let ym = (y0 + y1) / 2.0;
        let rise = 27.0 * (b.h as f32 / 6.0).sqrt();
        if a < 1.0 {
            c.alpha(a);
        }
        // how high the ridge is at u along it: a sag, and in the port a tail
        let top = |u: f32| {
            let e = (2.0 * u - 1.0).abs();
            rise + if port { 13.0 * e.powi(5) } else { 1.5 * e * e }
        };
        let pt = |back: bool, u: f32, f: f32| {
            let y = if back { y0 } else { y1 };
            sp(x0 + (x1 - x0) * u, y + (ym - y) * f, top(u) * f.powf(1.25))
        };
        // a gable end: the wall from the eaves up, in steps or to a point
        let gable = |c: &mut Canvas, x: f32, light: f32| {
            let (gy0, gy1) = (b.y as f32 - 0.5, (b.y + b.h - 1) as f32 + 0.5);
            c.outline(INK, ink);
            if port {
                c.fill(shade(0xa85a40ff, light));
                c.poly(&[sp(x, gy0, 0.0), sp(x, ym, rise + 4.0), sp(x, gy1, 0.0)]);
                // a pale fret under the peak
                c.outline(0, 0.0);
                c.fill(shade(0xe8d8b8ff, light));
                let m = sp(x, ym, rise * 0.55);
                c.ell(m.0, m.1, 4.0 * z, 5.0 * z);
                return;
            }
            // (each step level, the middle one highest)
            let n = 2;
            let len = gy1 - gy0;
            let mut line: Vec<(f32, f32)> = vec![];
            for k in 0..=2 * n {
                let h = 9.0
                    + (n - (k as i32 - n as i32).unsigned_abs() as usize) as f32
                        * (rise / n as f32);
                let t0 = [0.0, 0.17, 0.35, 0.65, 0.83][k];
                let t1 = [0.17, 0.35, 0.65, 0.83, 1.0][k];
                line.push((gy0 + len * t0, h));
                line.push((gy0 + len * t1, h));
            }
            let mut poly = vec![sp(x, gy0, -2.0)];
            poly.extend(line.iter().map(|&(y, h)| sp(x, y, h)));
            poly.push(sp(x, gy1, -2.0));
            c.fill(shade(0xe4e4deff, light));
            c.poly(&poly);
            // black tiles capping every step, their ends turned up
            for w in line.chunks(2) {
                let (p, q) = (
                    sp(x, w[0].0 - 0.14, w[0].1 + 2.0),
                    sp(x, w[1].0 + 0.14, w[1].1 + 2.0),
                );
                c.stroke(0x1c2024ff, 3.6 * ink);
                c.line(p.0, p.1, q.0, q.1);
                c.stroke(0x50565eff, ink);
                c.line(p.0, p.1 - 1.4 * z, q.0, q.1 - 1.4 * z);
            }
            c.outline(0, 0.0);
        };
        gable(c, x0, 0.7);
        for (back, k) in [(true, 0.62f32), (false, 1.0)] {
            c.outline(0, 0.0);
            let (nu, nf) = (10, 4);
            for i in 0..nu {
                for j in 0..nf {
                    let (u0, u1) = (i as f32 / nu as f32, (i + 1) as f32 / nu as f32);
                    let (f0, f1) = (j as f32 / nf as f32, (j + 1) as f32 / nf as f32);
                    let tone = [0.96, 1.02, 1.0, 1.05][(i * 3 + j) % 4];
                    c.fill(shade(base, k * tone));
                    c.poly(&[
                        pt(back, u0, f0),
                        pt(back, u1, f0),
                        pt(back, u1, f1),
                        pt(back, u0, f1),
                    ]);
                }
            }
            if back {
                continue;
            }
            // the rows of tiles, and the dark edge of the eave
            for i in 1..18 {
                let u = i as f32 / 18.0;
                c.stroke(shade(base, if i % 2 == 0 { 0.72 } else { 1.22 }), ink);
                let mut p = pt(back, u, 0.0);
                for j in 1..=nf {
                    let q = pt(back, u, j as f32 / nf as f32);
                    c.line(p.0, p.1, q.0, q.1);
                    p = q;
                }
            }
            c.stroke(shade(base, 0.35), 2.2 * ink);
            let (p, q) = (pt(back, 0.0, 0.0), pt(back, 1.0, 0.0));
            c.line(p.0, p.1, q.0, q.1);
        }
        gable(c, x1, 0.92);
        // the ridge
        let n = 14;
        for (w, col) in [(3.6f32, shade(base, 0.38)), (1.2, shade(base, 1.3))] {
            c.stroke(col, w * ink);
            let mut p = sp(x0 - if port { 0.35 } else { 0.0 }, ym, top(0.0) + 1.0);
            for i in 1..=n {
                let u = i as f32 / n as f32;
                let over = if port && i == n { 0.35 } else { 0.0 };
                let q = sp(x0 + (x1 - x0) * u + over, ym, top(u) + 1.0);
                c.line(p.0, p.1, q.0, q.1);
                p = q;
            }
        }
        if port {
            // the tails, each split in two
            c.stroke(shade(base, 0.5), 1.8 * ink);
            for (x, d) in [(x0 - 0.35, -1.0f32), (x1 + 0.35, 1.0)] {
                let p = sp(x, ym, rise + 14.0);
                for up in [9.0f32, 4.0] {
                    c.line(p.0, p.1, p.0 + d * 7.0 * z, p.1 - up * z);
                }
            }
        }
        if a < 1.0 {
            c.alpha(1.0);
        }
        c.outline(INK, ink);
        true
    }

    /// A garden's wall in Suzhou: black tiles along its top, and now and
    /// then a window cut like a leaf.
    pub(super) fn garden_wall(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        hgt: f32,
        z: f32,
    ) {
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let ink = self.pix.max(z);
        c.outline(0, 0.0);
        for (open, a, b, k) in [
            (
                self.map.obj(x, y + 1) != O_WALL,
                (sx - hw, sy),
                (sx, sy + hh),
                0.75f32,
            ),
            (
                self.map.obj(x + 1, y) != O_WALL,
                (sx, sy + hh),
                (sx + hw, sy),
                1.0,
            ),
        ] {
            if !open || (x + y) % 4 != 0 {
                continue;
            }
            let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0 - hgt * 0.52);
            c.fill(0x2a3034ff);
            c.ell(m.0, m.1, 8.0 * z, 9.0 * z);
            c.stroke(shade(0xd8dcd8ff, k), ink);
            for d in [-4.0f32, 0.0, 4.0] {
                c.line(m.0 + d * z, m.1 - 7.0 * z, m.0 - d * z, m.1 + 7.0 * z);
            }
        }
        let e = [
            (sx, sy - hh * 1.2 - hgt),
            (sx + hw * 1.2, sy - hgt),
            (sx, sy + hh * 1.2 - hgt),
            (sx - hw * 1.2, sy - hgt),
        ];
        let up = (sx, sy - hgt - 9.0 * z);
        for (i, k) in [(0usize, 0.62f32), (3, 0.8), (1, 0.7), (2, 1.0)] {
            c.fill(shade(0x343a42ff, k));
            c.poly(&[e[i], e[(i + 1) % 4], up]);
        }
        c.stroke(0x16181cff, 1.4 * ink);
        c.line(e[3].0, e[3].1, e[2].0, e[2].1);
        c.line(e[2].0, e[2].1, e[1].0, e[1].1);
        c.outline(INK, ink);
    }

    /// The round house's wall: a dark cap of tiles, a row of little windows
    /// high up, the marks of the boards the earth was beaten between.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tulou_wall(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        hgt: f32,
        z: f32,
    ) {
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let ink = self.pix.max(z);
        c.outline(0, 0.0);
        for (open, a, b, k) in [
            (
                self.map.obj(x, y + 1) != O_WALL,
                (sx - hw, sy),
                (sx, sy + hh),
                0.7f32,
            ),
            (
                self.map.obj(x + 1, y) != O_WALL,
                (sx, sy + hh),
                (sx + hw, sy),
                0.9,
            ),
        ] {
            if !open {
                continue;
            }
            let at = |u: f32, h: f32| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u - h * hgt);
            c.stroke(shade(0x8a6034ff, k), ink);
            for h in [0.2f32, 0.4, 0.6, 0.8] {
                let (p, q) = (at(0.0, h), at(1.0, h));
                c.line(p.0, p.1, q.0, q.1);
            }
            c.fill(0x20140cff);
            for h in [0.5f32, 0.74] {
                c.poly(&[at(0.4, h), at(0.6, h), at(0.6, h + 0.1), at(0.4, h + 0.1)]);
            }
        }
        // the ring of roof, wider than the wall
        let o = 1.28;
        let e = [
            (sx, sy - hh * o - hgt),
            (sx + hw * o, sy - hgt),
            (sx, sy + hh * o - hgt),
            (sx - hw * o, sy - hgt),
        ];
        let up = (sx, sy - hgt - 13.0 * z);
        for (i, k) in [(0usize, 0.62f32), (3, 0.8), (1, 0.7), (2, 1.0)] {
            c.fill(shade(0x454a50ff, k));
            c.poly(&[e[i], e[(i + 1) % 4], up]);
        }
        c.stroke(0x1a1c20ff, 1.6 * ink);
        c.line(e[3].0, e[3].1, e[2].0, e[2].1);
        c.line(e[2].0, e[2].1, e[1].0, e[1].1);
        c.outline(INK, ink);
    }

    /// One storey's skirt of eaves round the pagoda at height `h`: its two
    /// front sides, sloping down and out from the wall, swept up at the
    /// corners.
    #[allow(clippy::too_many_arguments)]
    fn skirt(
        &self,
        c: &mut Canvas,
        b: &Building,
        sp: &dyn Fn(f32, f32, f32) -> (f32, f32),
        h: f32,
        base: u32,
        z: f32,
        ink: f32,
    ) {
        let (bw, bh) = (b.w - 1, b.h - 1);
        let (ix0, iy0, ix1, iy1) = (
            b.x as f32 - 0.5,
            b.y as f32 - 0.5,
            (b.x + bw) as f32 + 0.5,
            (b.y + bh) as f32 + 0.5,
        );
        let o = 0.6;
        let (ox0, oy0, ox1, oy1) = (ix0 - o, iy0 - o, ix1 + o, iy1 + o);
        let (top, low, lift) = (h + 7.0 * z, h - 1.0 * z, 6.0 * z);
        // (outer from, outer to, inner from, inner to, light)
        let sides = [
            ((ox1, oy0), (ox1, oy1), (ix1, iy0), (ix1, iy1), 0.72f32),
            ((ox0, oy1), (ox1, oy1), (ix0, iy1), (ix1, iy1), 1.0),
        ];
        for (e0, e1, i0, i1, k) in sides {
            let n = 6;
            let pt = |s: f32, inner: bool| {
                let (a, bb) = if inner { (i0, i1) } else { (e0, e1) };
                let (x, y) = (a.0 + (bb.0 - a.0) * s, a.1 + (bb.1 - a.1) * s);
                let hh = if inner {
                    top
                } else {
                    low + lift * (2.0 * s - 1.0).abs().powi(4)
                };
                sp(x, y, hh)
            };
            c.outline(0, 0.0);
            for i in 0..n {
                let (s0, s1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                c.fill(shade(base, k * [0.92, 1.04][i % 2]));
                c.poly(&[pt(s0, false), pt(s1, false), pt(s1, true), pt(s0, true)]);
            }
            c.stroke(shade(base, k * 0.35), 2.0 * ink);
            let mut prev = pt(0.0, false);
            for i in 1..=n {
                let q = pt(i as f32 / n as f32, false);
                c.line(prev.0, prev.1, q.0, q.1);
                prev = q;
            }
            c.stroke(0x8a2a1aff, ink);
            let mut prev = pt(0.0, false);
            for i in 1..=n {
                let q = pt(i as f32 / n as f32, false);
                c.line(prev.0, prev.1 + 2.0 * z, q.0, q.1 + 2.0 * z);
                prev = q;
            }
        }
    }
}
