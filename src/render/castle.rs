//! Drawing the castles (Gloamhold, and Duskhold in the city) so they read
//! as castles and not stone boxes: round
//! towers under tall conical roofs of blue slate, each with a plum pennant,
//! corbelled out at the top, slit windows lit at night; pepper-pot turrets
//! at the corners of the keep and a steep roof set back behind a
//! battlemented wall-walk; and along the curtain walls a corbel table under
//! the battlements, arrow slits, weather staining and ivy. Gloamhold flies
//! plum under blue slate, Duskhold crimson under grey.

use super::*;
use std::f32::consts::PI;

/// Gloamhold's stone, a little blue; its roofs' slate; its pennants
const STONE: u32 = 0x6a6a70ff;
const CONE: u32 = 0x3a3c52ff;
const PENNANT: u32 = 0x6a2a5aff;
/// Duskhold's slate and its lord's crimson
const DUSK_CONE: u32 = 0x3c3e44ff;
const DUSK_PENNANT: u32 = 0x8a1c18ff;
const IVY: u32 = 0x2e4a24ff;

/// a face of a wall tile: whether it is seen, a point on it (across, up),
/// and which run of tiles it is in
type Face<'a> = (bool, &'a dyn Fn(f32, f32) -> (f32, f32), i32);

/// A round tower or turret: where its axis stands and how it is built.
struct Turret {
    /// screen point of the axis at the foot of the body
    x: f32,
    y: f32,
    /// radius, in tiles
    r: f32,
    /// height of the round body, and of the cone above it, in pixels
    body: f32,
    cone: f32,
    /// a corbelled foot narrowing beneath it (a turret on a wall's corner)
    corbel: bool,
    /// slit windows: how many rows
    slits: u8,
    /// the slate of its cone and the colour it flies
    roof: u32,
    flag: u32,
    /// snow on its cone (the North's winter)
    snow: bool,
}

impl Game {
    /// The slate and the pennant of the castle at (x, y).
    fn castle_colours(&self, x: i32, y: i32) -> (u32, u32) {
        if self.map.in_gloam(x, y) {
            (CONE, PENNANT)
        } else if self.map.in_morv(x, y) {
            // Morvaine: black slate, and the Count's blood-red
            (0x1a181eff, 0x8a0a1aff)
        } else {
            (DUSK_CONE, DUSK_PENNANT)
        }
    }

    /// One tile of a castle's tower: nothing, but for the tower's front
    /// tile, where the whole round tower is drawn.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn gloam_tower_tile(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let Some(&(tx, ty, n)) = self
            .map
            .turrets
            .iter()
            .find(|&&(tx, ty, n)| x >= tx && y >= ty && x < tx + n && y < ty + n)
        else {
            return;
        };
        if (x, y) != (tx + n - 1, ty + n - 1) {
            return;
        }
        // see-through when the player is close behind it
        let (px, py) = self.ents[0].tile();
        let behind = px >= tx - 2 && px <= tx + n + 1 && py < ty + n - 1 && py >= ty - 6;
        if behind {
            c.alpha(0.4);
            c.mute_ink = true;
        }
        let tw = Turret {
            x: sx,
            y: sy - (n - 1) as f32 * 16.0 * z,
            r: if n > 2 { 1.68 } else { 1.0 },
            body: STOREY_PX * z * if n > 2 { 2.3 } else { 2.0 },
            cone: if n > 2 { 70.0 } else { 46.0 } * z,
            corbel: false,
            slits: 2,
            roof: self.castle_colours(tx, ty).0,
            flag: self.castle_colours(tx, ty).1,
            snow: self.snowy(tx, ty),
        };
        self.turret(c, &tw, tx * 7 + ty, z, t, lights);
        if behind {
            c.alpha(1.0);
            c.mute_ink = false;
        }
    }

    /// A round tower: shaded body with slits and a string course, a
    /// corbelled overhang at the top, a cone of slate, a finial and pennant.
    fn turret(
        &self,
        c: &mut Canvas,
        tw: &Turret,
        seed: i32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let ink = self.pix.max(z);
        let (ew, eh) = (tw.r * 45.25 * z, tw.r * 22.63 * z);
        let (cx, cy) = (tw.x, tw.y);
        // a point on the round at angle a (0 right, PI/2 front), h up
        let at = |a: f32, k: f32, h: f32| (cx + ew * k * a.cos(), cy + eh * k * a.sin() - h);
        let n = 14;
        let arc = |k: f32, h: f32| -> Vec<(f32, f32)> {
            (0..=n)
                .map(|i| at(PI * i as f32 / n as f32, k, h))
                .collect()
        };
        let (b0, b1) = (0.0, tw.body);

        // the corbelled foot: an upturned cone under the body
        if tw.corbel {
            let foot = 14.0 * z;
            let mut pts = arc(1.0, b0);
            pts.reverse();
            pts.push((cx, cy + foot));
            c.outline(INK, ink);
            c.fill(shade(STONE, 0.6));
            c.poly(&pts);
            c.outline(0, 0.0);
            c.stroke(shade(STONE, 0.45), ink);
            for k in [0.35f32, 0.7] {
                let a = arc(1.0 - k, b0 - foot * k);
                c.poly_s(&a);
            }
        }

        // ---- the body: stone, lit from the left, darker to the right
        let mut body = arc(1.0, b0);
        body.reverse();
        body.extend(arc(1.0, b1));
        c.outline(INK, ink);
        self.face_pat(c, TEX_ASHLAR, false);
        c.poly(&body);
        c.outline(0, 0.0);
        for i in 0..n {
            let (a0, a1) = (PI * i as f32 / n as f32, PI * (i + 1) as f32 / n as f32);
            // the normal turned toward the light (upper left) or away
            let lit = (((a0 + a1) * 0.5 - PI * 0.2) / PI).clamp(0.0, 1.0);
            let dark = (1.0 - lit) * 0.62;
            c.fill(with_a(0x0c0a14ff, dark * 0.85));
            c.poly(&[
                at(a0, 1.0, b0),
                at(a1, 1.0, b0),
                at(a1, 1.0, b1),
                at(a0, 1.0, b1),
            ]);
        }
        // a cool tint, damp toward the foot, a highlight down the lit side
        c.fill(0x2a304030);
        c.poly(&body);
        c.fill(0x0a140c38);
        let mut damp = arc(1.0, b0);
        damp.reverse();
        damp.extend(arc(1.0, b1 * 0.3));
        c.poly(&damp);
        c.stroke(0xc8ccd030, 2.0 * ink);
        let (h0, h1) = (
            at(PI * 0.78, 1.0, b0 + 4.0 * z),
            at(PI * 0.78, 1.0, b1 - 6.0 * z),
        );
        c.line(h0.0, h0.1, h1.0, h1.1);
        // courses of stone round the body
        c.stroke(0x00000030, ink);
        let rows = (tw.body / (7.0 * z)) as i32;
        for k in 1..rows {
            c.poly_s(&arc(1.0, b0 + tw.body * k as f32 / rows as f32));
        }
        // a string course
        c.stroke(with_a(shade(STONE, 1.1), 0.55), ink);
        c.poly_s(&arc(1.01, tw.body * 0.55));
        // slit windows, staggered round the front
        let night = self.daylight().0 > 0.18;
        for row in 0..tw.slits {
            for (k, a) in [PI * 0.38, PI * 0.72].into_iter().enumerate() {
                let a = a + row as f32 * 0.25;
                let h = tw.body * (0.28 + row as f32 * 0.38);
                if (seed + k as i32 + row as i32) % 3 == 2 {
                    continue;
                }
                let lit = night && h2(seed, row as i32, k as i32) > 0.35;
                let w = 1.6 * z * (0.4 + 0.6 * a.sin());
                let (wx, wy) = at(a, 1.0, h);
                c.outline(INK, ink);
                c.fill(0x5a5a5eff);
                c.rect(wx - w - z, wy - 9.0 * z, 2.0 * (w + z), 11.0 * z);
                c.outline(0, 0.0);
                c.fill(if lit { 0xe8b050ff } else { 0x0c0c10ff });
                c.rect(wx - w, wy - 8.0 * z, 2.0 * w, 9.0 * z);
                if lit {
                    c.alpha(0.3);
                    c.glow(wx, wy - 4.0 * z, 8.0 * z, 0xffa040ff);
                    c.alpha(1.0);
                    lights.push((wx, wy - 4.0 * z, 14.0, 0xffa050ff));
                }
            }
        }

        // ---- the corbelled overhang at the top: a band a little proud of
        // the body on a row of corbels
        let band = 7.0 * z;
        let k2 = 1.1;
        c.outline(INK, ink);
        let mut ring = arc(k2, b1);
        ring.reverse();
        ring.extend(arc(k2, b1 + band));
        c.fill(shade(STONE, 0.9));
        c.poly(&ring);
        c.outline(0, 0.0);
        for i in 0..n {
            let (a0, a1) = (PI * i as f32 / n as f32, PI * (i + 1) as f32 / n as f32);
            let lit = (((a0 + a1) * 0.5 - PI * 0.2) / PI).clamp(0.0, 1.0);
            c.fill(with_a(0x0c0a14ff, (1.0 - lit) * 0.5));
            c.poly(&[
                at(a0, k2, b1),
                at(a1, k2, b1),
                at(a1, k2, b1 + band),
                at(a0, k2, b1 + band),
            ]);
        }
        c.fill(0x00000060);
        for i in 0..=n {
            let a = PI * i as f32 / n as f32;
            let (p, q) = (at(a, 1.0, b1 - 5.0 * z), at(a, k2, b1));
            c.poly(&[
                (p.0 - 1.2 * z, p.1),
                (p.0 + 1.2 * z, p.1),
                (q.0 + 1.2 * z, q.1),
                (q.0 - 1.2 * z, q.1),
            ]);
        }

        // ---- the cone: slate, lit from the left, its eave overhanging
        let top = b1 + band;
        let k3 = 1.22;
        let apex = (cx, cy - top - tw.cone);
        let base = arc(k3, top);
        c.outline(INK, ink);
        c.fill(shade(tw.roof, 0.85));
        let mut cone = base.clone();
        cone.push(apex);
        c.poly(&cone);
        c.outline(0, 0.0);
        for i in 0..n {
            let a = PI * (i as f32 + 0.5) / n as f32;
            let lit = ((a - PI * 0.2) / PI).clamp(0.0, 1.0);
            c.fill(if lit > 0.5 {
                with_a(0xb0b8d8ff, (lit - 0.5) * 0.35)
            } else {
                with_a(0x06060cff, (0.5 - lit) * 0.9)
            });
            c.poly(&[base[i], base[i + 1], apex]);
        }
        // courses of slate, rings shrinking to the point
        c.stroke(shade(tw.roof, 0.55), ink);
        for k in 1..6 {
            let f = k as f32 / 6.0;
            let pts: Vec<(f32, f32)> = base
                .iter()
                .map(|&(x, y)| (x + (apex.0 - x) * f, y + (apex.1 - y) * f))
                .collect();
            c.poly_s(&pts);
        }
        // a few slipped slates, a fleck of lichen
        for k in 0..4 {
            let f = 0.15 + h2(seed, k, 3) * 0.6;
            let a = PI * (0.15 + h2(seed, k, 4) * 0.7);
            let p = at(a, k3 * (1.0 - f), top + tw.cone * f);
            c.fill(if k % 2 == 0 { 0x00000050 } else { 0x6a7a4a70 });
            c.ell(p.0, p.1, 2.0 * z, 1.2 * z);
        }
        if tw.snow {
            self.snow_cone(c, &base, apex, seed);
        }
        // the eave's lip
        c.stroke(shade(tw.roof, 0.4), 1.5 * ink);
        c.poly_s(&base);
        c.outline(INK, ink);

        // ---- the finial and the pennant, streaming in the wind
        c.stroke(0x1a1a1eff, 1.5 * ink);
        let tip = (apex.0, apex.1 - 12.0 * z);
        c.line(apex.0, apex.1, tip.0, tip.1);
        c.fill(0x8a7a50ff);
        c.ell(apex.0, apex.1 - 2.0 * z, 1.6 * z, 1.6 * z);
        let wave = |k: f32| (t * 3.0 + k * 2.2 + seed as f32).sin() * 2.0 * z * k;
        let len = 13.0 * z;
        let pennant = [
            (tip.0, tip.1),
            (tip.0 + len * 0.5, tip.1 + 1.5 * z + wave(0.5)),
            (tip.0 + len, tip.1 + 3.0 * z + wave(1.0)),
            (tip.0 + len * 0.5, tip.1 + 4.0 * z + wave(0.5)),
            (tip.0, tip.1 + 5.0 * z),
        ];
        c.outline(INK, ink);
        c.fill(tw.flag);
        c.poly(&pennant);
        c.outline(INK, ink);
    }

    /// The marks of a castle's curtain walls on one tile: a corbel table
    /// under the battlements, an arrow slit now and then, weather stains,
    /// and ivy climbing from the foot. Only the faces that are seen.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn gloam_wall(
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
        let open = |nx: i32, ny: i32| self.map.obj(nx, ny) != O_WALL;
        // a point on the south-west (+y) face, s from its left end, h up;
        // and on the south-east (+x) face
        let left = |s: f32, h: f32| (sx - hw + s * hw, sy + s * hh - h);
        let right = |s: f32, h: f32| (sx + s * hw, sy + hh - s * hh - h);
        let faces: [Face; 2] = [(open(x, y + 1), &left, x), (open(x + 1, y), &right, y)];
        for (k, &(seen, f, run)) in faces.iter().enumerate() {
            if !seen {
                continue;
            }
            let dim = if k == 0 { 0.8 } else { 0.62 };
            // the corbel table: a darker band, the corbels' lit faces
            c.outline(0, 0.0);
            let (a, b, cc, d) = (
                f(0.0, hgt - 6.0 * z),
                f(1.0, hgt - 6.0 * z),
                f(1.0, hgt),
                f(0.0, hgt),
            );
            c.fill(0x00000048);
            c.poly(&[a, b, cc, d]);
            for i in 0..4 {
                let s = (i as f32 + 0.5) / 4.0;
                let (p0, p1) = (f(s - 0.05, hgt - 7.0 * z), f(s + 0.05, hgt - 1.0 * z));
                c.fill(shade(STONE, dim * 1.2));
                c.poly(&[
                    p0,
                    f(s + 0.05, hgt - 7.0 * z),
                    p1,
                    f(s - 0.05, hgt - 1.0 * z),
                ]);
            }
            c.stroke(shade(STONE, 1.3), ink);
            let (l0, l1) = (f(0.0, hgt), f(1.0, hgt));
            c.line(l0.0, l0.1, l1.0, l1.1);
            // streaks of wet down from the top
            for j in 0..2 {
                let s = 0.2 + 0.55 * h2(x * 3 + j, y + k as i32, 61);
                let len = hgt * (0.2 + 0.4 * h2(x, y * 5 + j, 62));
                let (p, q) = (f(s, hgt - 7.0 * z), f(s, hgt - 7.0 * z - len));
                c.stroke(0x0a100c40, 2.0 * z);
                c.line(p.0, p.1, q.0, q.1);
            }
            // an arrow slit every third tile, a cross-slit for the bowmen
            if run.rem_euclid(3) == 1 {
                let (m, h) = (0.5, hgt * 0.55);
                c.outline(INK, ink);
                c.fill(shade(STONE, dim * 1.1));
                let fr = [
                    f(m - 0.07, h - 13.0 * z),
                    f(m + 0.07, h - 13.0 * z),
                    f(m + 0.07, h + 9.0 * z),
                    f(m - 0.07, h + 9.0 * z),
                ];
                c.poly(&fr);
                c.outline(0, 0.0);
                c.fill(0x0a0a0eff);
                c.poly(&[
                    f(m - 0.025, h - 11.0 * z),
                    f(m + 0.025, h - 11.0 * z),
                    f(m + 0.025, h + 7.0 * z),
                    f(m - 0.025, h + 7.0 * z),
                ]);
                c.poly(&[
                    f(m - 0.06, h - 1.0 * z),
                    f(m + 0.06, h - 1.0 * z),
                    f(m + 0.06, h + 1.0 * z),
                    f(m - 0.06, h + 1.0 * z),
                ]);
            }
            // ivy, climbing from the foot on some stretches
            if h2(x, y, 63 + k as i32) < 0.45 {
                let s0 = h2(x, y, 64 + k as i32) * 0.6;
                let top = hgt * (0.3 + 0.5 * h2(x, y, 66 + k as i32));
                for i in 0..14 {
                    let s = s0 + h2(x * 7 + i, y, 67 + k as i32) * 0.4;
                    let h = top * h2(x, y * 7 + i, 68 + k as i32).powf(0.7);
                    let (lx, ly) = f(s.min(0.98), h);
                    c.fill(shade(IVY, 0.7 + 0.6 * h2(x + i, y, 69)));
                    c.ell(lx, ly, 2.4 * z, 1.8 * z);
                }
            }
        }
        c.outline(INK, ink);
    }

    /// A castle keep (Gloamhold's, or the lord's in Duskhold): a steep
    /// hipped roof set back behind a battlemented wall-walk, with a
    /// pepper-pot turret at each corner. True when drawn (this is a keep).
    pub(super) fn gloam_keep_roof(&self, c: &mut Canvas, b: &Building, z: f32, a: f32) -> bool {
        let keep = self.map.in_gloam(b.x, b.y) || self.map.in_morv(b.x, b.y) || b.vendor == V_LORD;
        if !matches!(b.style, WALL_CASTLE | WALL_TOWER) || !keep {
            return false;
        }
        let (roof, flag) = self.castle_colours(b.x, b.y);
        let (bw, bh) = (b.w - 1, b.h - 1);
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32;
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h - floor)
        };
        if a < 1.0 {
            c.alpha(a);
        }
        // the wall-walk round the top of the walls, and the roof standing
        // back from it on the inner faces
        let (o0, p0, o1, p1) = (
            b.x as f32 - 0.5,
            b.y as f32 - 0.5,
            (b.x + bw) as f32 + 0.5,
            (b.y + bh) as f32 + 0.5,
        );
        let (x0, y0, x1, y1) = (
            b.x as f32 + 0.45,
            b.y as f32 + 0.45,
            (b.x + bw) as f32 - 0.45,
            (b.y + bh) as f32 - 0.45,
        );
        let ym = (y0 + y1) / 2.0;
        let half = (y1 - y0) / 2.0;
        let ridge = eave + half * 21.0 * z;
        let (rx0, rx1) = (x0 + half, x1 - half);
        let mut lights = vec![];
        let corner =
            |c: &mut Canvas, cx: f32, cy: f32, k: i32, lights: &mut Vec<(f32, f32, f32, u32)>| {
                let (px, py) = sp(cx, cy, eave - 22.0 * z);
                let tw = Turret {
                    x: px,
                    y: py,
                    r: 0.85,
                    body: 34.0 * z,
                    cone: 46.0 * z,
                    corbel: true,
                    slits: 1,
                    roof,
                    flag,
                    snow: self.snowy(b.x, b.y),
                };
                self.turret(c, &tw, b.x * 5 + k, z, self.clock, lights);
            };
        let ink = self.pix.max(z);
        // a parapet along one outer edge, from (ax, ay) to (bx, by): a low
        // breastwork with merlons, `k` how lit its face is
        let parapet = |c: &mut Canvas, a: (f32, f32), e: (f32, f32), k: f32| {
            let (low, high) = (eave + 6.0 * z, eave + 12.0 * z);
            let pt = |s: f32, h: f32| sp(a.0 + (e.0 - a.0) * s, a.1 + (e.1 - a.1) * s, h);
            c.outline(INK, ink);
            c.fill(shade(STONE, k));
            c.poly(&[pt(0.0, eave), pt(1.0, eave), pt(1.0, low), pt(0.0, low)]);
            let len = ((e.0 - a.0).abs() + (e.1 - a.1).abs()).max(1.0);
            let n = (len * 2.0).round() as i32;
            for i in 0..n {
                let s0 = (i as f32 + 0.2) / n as f32;
                let s1 = (i as f32 + 0.72) / n as f32;
                c.poly(&[pt(s0, low), pt(s1, low), pt(s1, high), pt(s0, high)]);
            }
            c.outline(0, 0.0);
            c.stroke(shade(STONE, k * 1.35), ink);
            let (l0, l1) = (pt(0.0, low), pt(1.0, low));
            c.line(l0.0, l0.1, l1.0, l1.1);
        };
        // the far turret, the walk and the far parapets, then the roof, then
        // the near parapets and the side and near turrets
        corner(c, b.x as f32, b.y as f32, 0, &mut lights);
        c.outline(INK, ink);
        c.fill(shade(STONE, 0.72));
        c.poly(&[
            sp(o0, p0, eave),
            sp(o1, p0, eave),
            sp(o1, p1, eave),
            sp(o0, p1, eave),
        ]);
        c.outline(0, 0.0);
        // flagstones, and the shadow the roof lays on the walk
        c.stroke(0x00000038, ink);
        for k in 1..((o1 - o0) * 2.0) as i32 {
            let x = o0 + k as f32 * 0.5;
            let (q0, q1) = (sp(x, p0, eave), sp(x, p0 + 0.95, eave));
            c.line(q0.0, q0.1, q1.0, q1.1);
            let (q0, q1) = (sp(x, p1 - 0.95, eave), sp(x, p1, eave));
            c.line(q0.0, q0.1, q1.0, q1.1);
        }
        c.fill(0x0a0a1048);
        c.poly(&[
            sp(x0, y0, eave),
            sp(x0, y1, eave),
            sp(x0 - 0.5, y1 + 0.3, eave),
            sp(x0 - 0.5, y0 - 0.2, eave),
        ]);
        parapet(c, (o0, p0), (o1, p0), 0.55);
        parapet(c, (o0, p1), (o0, p0), 0.9);
        let faces: [([(f32, f32); 4], f32); 4] = [
            (
                [
                    sp(x0, y0, eave),
                    sp(x1, y0, eave),
                    sp(rx1, ym, ridge),
                    sp(rx0, ym, ridge),
                ],
                0.55,
            ),
            (
                [
                    sp(x0, y1, eave),
                    sp(x0, y0, eave),
                    sp(rx0, ym, ridge),
                    sp(rx0, ym, ridge),
                ],
                0.9,
            ),
            (
                [
                    sp(x1, y0, eave),
                    sp(x1, y1, eave),
                    sp(rx1, ym, ridge),
                    sp(rx1, ym, ridge),
                ],
                0.65,
            ),
            (
                [
                    sp(x0, y1, eave),
                    sp(x1, y1, eave),
                    sp(rx1, ym, ridge),
                    sp(rx0, ym, ridge),
                ],
                1.0,
            ),
        ];
        let snowy = self.snowy(b.x, b.y);
        for (fi, (pts, k)) in faces.iter().enumerate() {
            self.slates(c, pts, *k, b, z);
            if snowy {
                let seed = b.x * 13 + b.y * 7 + fi as i32 * 101;
                self.snow_slope(c, pts, *k, seed, z, fi >= 2, super::gothic::SLATE);
            }
        }
        let (r0, r1) = (sp(rx0, ym, ridge), sp(rx1, ym, ridge));
        c.stroke(0x1a1a22ff, 2.5 * self.pix.max(z));
        c.line(r0.0, r0.1, r1.0, r1.1);
        if snowy {
            self.snow_ridge(c, r0, r1, z);
        }
        // a chimney with a thread of smoke, for the supper nobody eats
        let (cx, cy) = sp(rx1 - 1.0, ym - 0.3, ridge - 8.0 * z);
        c.outline(INK, self.pix.max(z));
        c.fill(0x5a5a60ff);
        c.rect(cx - 4.0 * z, cy - 18.0 * z, 8.0 * z, 22.0 * z);
        c.fill(0x2a2a30ff);
        c.rect(cx - 5.0 * z, cy - 20.0 * z, 10.0 * z, 3.0 * z);
        c.outline(0, 0.0);
        for k in 0..3 {
            let kf = k as f32;
            let t = (self.clock * 0.3 + kf / 3.0).fract();
            c.fill(with_a(0x9a98a0ff, 0.3 * (1.0 - t)));
            c.ell(
                cx + (t * 7.0 + kf).sin() * 4.0 * z,
                cy - 24.0 * z - t * 34.0 * z,
                (3.0 + t * 6.0) * z,
                (2.0 + t * 4.0) * z,
            );
        }
        parapet(c, (o1, p0), (o1, p1), 0.65);
        parapet(c, (o0, p1), (o1, p1), 1.0);
        corner(c, (b.x + bw) as f32, b.y as f32, 1, &mut lights);
        corner(c, b.x as f32, (b.y + bh) as f32, 2, &mut lights);
        corner(c, (b.x + bw) as f32, (b.y + bh) as f32, 3, &mut lights);
        if a < 1.0 {
            c.alpha(1.0);
        }
        c.outline(INK, self.pix.max(z));
        true
    }

    /// A trapdoor in a floor: oak boards in iron straps with a ring to
    /// lift it by; standing open, a black square with steps going down and
    /// the lid propped back against the wall.
    pub(super) fn hatch(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32) {
        let ink = self.pix.max(z);
        // a point on the floor, u to the right-down, v to the left-down
        let k = 0.36;
        let pt = |u: f32, v: f32| (sx + (u - v) * 32.0 * z, sy + (u + v) * 16.0 * z);
        let quad = [pt(-k, -k), pt(k, -k), pt(k, k), pt(-k, k)];
        // open once it has been opened, and always from below
        let open = self.quests.cellar >= 1 || self.map.in_under(x, y);
        c.outline(INK, ink);
        if open {
            c.fill(0x050406ff);
            c.poly(&quad);
            c.outline(0, 0.0);
            // the top steps, catching what light there is
            for i in 0..3 {
                let f = i as f32 * 0.2;
                c.fill(with_a(0x5a5048ff, 0.7 - f));
                c.poly(&[
                    pt(-k + 0.04, -k + 0.04 + f),
                    pt(k - 0.04, -k + 0.04 + f),
                    pt(k - 0.04, -k + 0.12 + f),
                    pt(-k + 0.04, -k + 0.12 + f),
                ]);
            }
            // the lid, swung up and back
            let lift = 2.0 * k * 32.0 * z;
            let (a, b) = (pt(-k, -k), pt(k, -k));
            c.outline(INK, ink);
            c.fill(0x5a3a22ff);
            c.poly(&[a, b, (b.0, b.1 - lift * 0.9), (a.0, a.1 - lift * 0.9)]);
            c.outline(0, 0.0);
            c.stroke(0x2a2a30ff, 2.0 * z);
            for f in [0.25f32, 0.75] {
                c.line(
                    a.0 + (b.0 - a.0) * f,
                    a.1 + (b.1 - a.1) * f,
                    a.0 + (b.0 - a.0) * f,
                    a.1 + (b.1 - a.1) * f - lift * 0.9,
                );
            }
            c.outline(INK, ink);
            return;
        }
        c.fill(0x5a3a22ff);
        c.poly(&quad);
        c.outline(0, 0.0);
        // the boards
        c.stroke(0x2a1a10a0, ink);
        for i in 1..4 {
            let u = -k + 2.0 * k * i as f32 / 4.0;
            let (p, q) = (pt(u, -k), pt(u, k));
            c.line(p.0, p.1, q.0, q.1);
        }
        // two iron straps across, and the ring
        c.stroke(0x2a2a30ff, 2.2 * z);
        for v in [-0.2f32, 0.2] {
            let (p, q) = (pt(-k, v), pt(k, v));
            c.line(p.0, p.1, q.0, q.1);
        }
        let (rx, ry) = pt(0.0, 0.05);
        c.stroke(0x6a6a70ff, 1.5 * z);
        c.ell_s(rx, ry, 4.0 * z, 2.2 * z);
        c.outline(INK, ink);
    }
}
