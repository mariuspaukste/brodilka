//! The Burning Sea (`world/erg.rs`): the roofs of its cities, its people,
//! the Three Kings, and the worms (`game/worm.rs`).
use super::*;
use crate::game::worm::{Way, BOIL, RINGS, SPAN};
use crate::world::erg::PYRAMIDS;

/// how high a worm goes at the top of its leap, in pixels at zoom 1
const HIGH: f32 = 175.0;

impl Game {
    /// One face of a wall in the King's House: dressed stone, and round it at
    /// the height of the eye a band of little people, all of them going the
    /// one way, with what they have brought.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn painted_wall(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        face: &[(f32, f32); 4],
        right: bool,
        hgt: f32,
    ) {
        // u along the face, 0 to 1; v up it, 0 to 1
        let (a, b) = (face[0], face[1]);
        let at = |u: f32, v: f32| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u - hgt * v);
        let quad = |c: &mut Canvas, u0: f32, u1: f32, v0: f32, v1: f32| {
            c.poly(&[at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)]);
        };
        self.face_pat(c, TEX_YSTONE, right);
        c.poly(face);
        c.fill(if right { 0x3c1c0838 } else { 0x2010086c });
        c.poly(face);
        // the band, and its two borders
        let shade = if right { 1.0 } else { 0.72 };
        let ink = |v: u32| {
            let k = |s: u32| (((v >> s) & 255) as f32 * shade) as u32;
            k(24) << 24 | k(16) << 16 | k(8) << 8 | 255
        };
        c.fill(ink(0xd8b078ff));
        quad(c, 0.0, 1.0, 0.36, 0.78);
        c.fill(ink(0x2c6480ff));
        quad(c, 0.0, 1.0, 0.78, 0.82);
        c.fill(ink(0xa8382cff));
        quad(c, 0.0, 1.0, 0.32, 0.36);
        for j in 0..2 {
            let k = (hash(x * 2 + j, y * 2 + right as i32, 0x70c) * 64.0) as usize;
            let u = 0.25 + j as f32 * 0.5;
            let coat = [0x8c3020ff, 0x33251eff, 0x24506cff, 0x6c4420ff][k % 4];
            c.fill(ink(coat));
            // a skirt, a chest, a head, an arm held out
            c.poly(&[
                at(u - 0.09, 0.38),
                at(u + 0.10, 0.38),
                at(u + 0.03, 0.53),
                at(u - 0.03, 0.53),
            ]);
            c.poly(&[
                at(u - 0.03, 0.52),
                at(u + 0.03, 0.52),
                at(u + 0.08, 0.645),
                at(u - 0.08, 0.645),
            ]);
            quad(c, u - 0.035, u + 0.05, 0.65, 0.745);
            quad(c, u + 0.04, u + 0.19, 0.585, 0.625);
            c.fill(ink([0xe8c860ff, 0x2c7c80ff, 0xb84430ff][k / 4 % 3]));
            match k / 12 % 4 {
                // a jar; a duck; a feather; the sun
                0 => quad(c, u + 0.13, u + 0.22, 0.625, 0.72),
                1 => {
                    quad(c, u + 0.11, u + 0.23, 0.625, 0.67);
                    quad(c, u + 0.20, u + 0.24, 0.66, 0.71);
                }
                2 => c.poly(&[
                    at(u + 0.15, 0.62),
                    at(u + 0.19, 0.62),
                    at(u + 0.22, 0.75),
                    at(u + 0.15, 0.73),
                ]),
                _ => quad(c, u - 0.05, u + 0.065, 0.735, 0.765),
            }
        }
        // darker toward the floor
        c.fill(0x0a060438);
        quad(c, 0.0, 1.0, 0.0, 0.24);
    }

    /// A mud house's roof: a terrace, and domes that come to a point.
    pub(super) fn beehive_roof(&self, c: &mut Canvas, b: &Building, z: f32) -> bool {
        if b.style & 0x7f != WALL_BEEHIVE {
            return false;
        }
        let ink = self.pix.max(z);
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32;
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let sp = |x: f32, y: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - eave - floor)
        };
        let (x0, y0) = (b.x as f32 - 0.55, b.y as f32 - 0.55);
        let (x1, y1) = (x0 + b.w as f32 + 0.1, y0 + b.h as f32 + 0.1);
        c.outline(INK, ink);
        c.fill(0xc09058ff);
        c.poly(&[sp(x0, y0), sp(x1, y0), sp(x1, y1), sp(x0, y1)]);
        c.outline(0, 0.0);
        c.stroke(0xe0b880ff, 2.2 * ink);
        let (p, q, r) = (sp(x0, y1), sp(x1, y1), sp(x1, y0));
        c.line(p.0, p.1, q.0, q.1);
        c.line(q.0, q.1, r.0, r.1);
        let n = (b.w / 4).max(1);
        let each = b.w as f32 / n as f32;
        let r = each.min(b.h as f32) * 0.46;
        for j in 0..n {
            let (cx, cy) = sp(x0 + (j as f32 + 0.5) * each + 0.05, (y0 + y1) / 2.0);
            let big = if b.vendor == V_RAJA && j == n / 2 {
                1.25
            } else {
                1.0
            };
            let (rx, tall) = (r * 45.0 * z * big, r * 62.0 * z * big);
            // courses of mud, each a little further in: the outline of all
            // of it first, then the light on them
            let m = 11;
            let at = |f: f32| rx * (1.0 - f.powf(1.7)).max(0.0).powf(0.72);
            c.fill(INK);
            for i in 0..=m {
                let f = i as f32 / m as f32;
                let w = at(f) + ink;
                c.ell(cx, cy - tall * f, w, w * 0.5);
            }
            for i in 0..=m {
                let f = i as f32 / m as f32;
                let w = at(f);
                let y = cy - tall * f;
                c.fill(shade(0xb07c48ff, 0.74 + f * 0.2));
                c.ell(cx, y, w, w * 0.5);
                c.fill(shade(0xd0a068ff, 0.84 + f * 0.24));
                c.ell(cx - w * 0.2, y, w * 0.74, w * 0.42);
            }
            // the ends of the poles it was built round
            c.fill(0x4a3020ff);
            for i in [2usize, 4, 6] {
                let f = i as f32 / m as f32;
                for q in 0..4 {
                    let a = 0.35 + q as f32 * 0.8;
                    let (w, y) = (at(f), cy - tall * f);
                    c.rect(
                        cx + a.cos() * w * 0.94,
                        y + a.sin() * w * 0.47,
                        2.0 * ink,
                        1.4 * ink,
                    );
                }
            }
            c.fill(0xe8b040ff);
            c.ell(cx, cy - tall - 2.0 * z, 2.0 * z, 3.0 * z);
        }
        true
    }

    /// The Three Kings, each drawn with its front corner's row: two faces of
    /// stone in courses, the casing left only at the very top.
    fn pyramid(&self, c: &mut Canvas, (x, y, n): (i32, i32, i32), z: f32) {
        let ink = self.pix.max(z);
        let (x0, y0) = (x as f32 - 0.5, y as f32 - 0.5);
        let m = n as f32;
        let tall = m * 27.0;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h * z)
        };
        // a point on the course at height f, along the left face or right
        let at = |left: bool, u: f32, f: f32| {
            let i = m * 0.5 * f;
            let (a, b) = (i, m - i);
            let k = a + (b - a) * u;
            if left {
                sp(x0 + k, y0 + b, tall * f)
            } else {
                sp(x0 + b, y0 + m - k, tall * f)
            }
        };
        let rows = n + 4;
        for left in [true, false] {
            let lit = if left { 0.7 } else { 1.0 };
            c.outline(INK, ink);
            c.fill(shade(0xd0a868ff, lit));
            c.poly(&[at(left, 0.0, 0.0), at(left, 1.0, 0.0), at(left, 0.5, 1.0)]);
            c.outline(0, 0.0);
            for j in 0..rows {
                let (f, g) = (j as f32 / rows as f32, (j as f32 + 1.0) / rows as f32);
                let casing = f > 0.8;
                let tone = 0.94 + 0.1 * h2(x + j, y, left as i32);
                let col = if casing { 0xf0e4c8ff } else { 0xd0a868ff };
                c.fill(shade(col, lit * tone));
                c.poly(&[
                    at(left, 0.0, f),
                    at(left, 1.0, f),
                    at(left, 1.0, g),
                    at(left, 0.0, g),
                ]);
                if casing {
                    continue;
                }
                c.stroke(shade(0x8c6838ff, lit), ink);
                let (p, q) = (at(left, 0.0, f), at(left, 1.0, f));
                c.line(p.0, p.1, q.0, q.1);
                // joints, and stones that have gone
                let blocks = ((1.0 - f) * m * 1.2) as i32;
                for i in 0..blocks {
                    let u = (i as f32 + 0.5 * (j % 2) as f32) / blocks as f32;
                    let (p, q) = (at(left, u, f), at(left, u, g));
                    if h2(x + i, y + j, 7) < 0.5 {
                        c.line(p.0, p.1, q.0, q.1);
                    }
                    if h2(x + i, y + j, 9 + left as i32) < 0.05 && i + 1 < blocks {
                        let v = u + 0.8 / blocks as f32;
                        c.fill(shade(0x7c5830ff, lit));
                        c.poly(&[
                            at(left, u, f),
                            at(left, v, f),
                            at(left, v, g),
                            at(left, u, g),
                        ]);
                    }
                }
            }
        }
        // the edge between the faces catches the sun
        c.stroke(0xf8e0a8c0, ink);
        let (p, q) = (at(true, 1.0, 0.0), at(true, 1.0, 1.0));
        c.line(p.0, p.1, q.0, q.1);
        // a way in, a little above the sand
        c.outline(INK, ink);
        c.fill(0x1c120cff);
        let (u, v, h) = (0.5 - 0.7 / m, 0.5 + 0.7 / m, 26.0 / tall);
        c.poly(&[
            at(false, u, 0.0),
            at(false, v, 0.0),
            at(false, v, h),
            at(false, u, h),
        ]);
        c.outline(0, 0.0);
    }

    /// What of this land is drawn with row `s`: spice, the ridge over a
    /// worm, the worm, the pyramids.
    pub(super) fn erg_row(
        &self,
        c: &mut Canvas,
        s: i32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let (px, py) = self.ents[0].tile();
        if !self.map.in_erg(px, py) {
            return;
        }
        let me = self.ents[0].x + self.ents[0].y;
        for p in PYRAMIDS {
            let (x, y, n) = p;
            if x + y + 2 * n - 2 != s {
                continue;
            }
            let (a, b) = (
                self.to_screen(x as f32, (y + n) as f32),
                self.to_screen((x + n) as f32, y as f32),
            );
            let foot = self.to_screen((x + n) as f32, (y + n) as f32).1;
            if a.0 > self.w || b.0 < 0.0 || foot - n as f32 * 45.0 * z > self.h {
                continue;
            }
            let from = c.cmd.len();
            self.pyramid(c, p, z);
            self.veil(c, from, s as f32 > me + 0.3, None, z);
        }
        let Some(id) = self.sprites.props else {
            return;
        };
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        let on =
            |sx: f32, sy: f32, r: f32| sx > -r && sx < self.w + r && sy > -r && sy < self.h + r;
        let row = |x: f32, y: f32| (x + y).round() as i32 == s;
        let lit = self.lamps_lit();
        for p in &self.worms.spice {
            if !row(p.x, p.y) {
                continue;
            }
            let at = self.map.surface(p.x.round() as i32, p.y.round() as i32);
            let (sx, sy) = self.scr_h(p.x, p.y, at);
            if !on(sx, sy, 60.0) {
                continue;
            }
            c.outline(0, 0.0);
            c.sprite(
                id,
                bake::P_ERG + if p.n > 1 { 7 } else { 6 },
                fw,
                fh,
                ax,
                ay,
                sx,
                sy,
                z,
                0,
            );
            let g = 0.6 + 0.4 * (t * 1.6 + p.x * 3.0 + p.y).sin();
            c.alpha(0.3 * g);
            c.glow(sx, sy - 3.0 * z, 13.0 * z, 0xff9030ff);
            c.alpha(1.0);
            if lit {
                lights.push((sx, sy, 48.0 * (0.7 + 0.3 * g), 0xff8830ff));
            }
        }
        let Some(w) = &self.worms.worm else {
            return;
        };
        let ground = |x: f32, y: f32| self.map.surface(x.round() as i32, y.round() as i32);
        // the ridge, sinking again behind it
        let up = matches!(w.way, Way::Rise(_));
        let n = w.trail.len();
        for (j, &(x, y)) in w.trail.iter().enumerate() {
            if !row(x, y) {
                continue;
            }
            let (sx, sy) = self.scr_h(x, y, ground(x, y));
            if !on(sx, sy, 90.0) {
                continue;
            }
            let k = (j + 1) as f32 / n as f32;
            c.alpha((k * 1.6).min(1.0) * if up { 0.6 } else { 1.0 });
            c.sprite(
                id,
                bake::P_ERG + 5,
                fw,
                fh,
                ax,
                ay,
                sx,
                sy + (1.0 - k) * 9.0 * z,
                z * (0.4 + 0.6 * k),
                0,
            );
            c.alpha(1.0);
            // dust off the crest
            c.fill(with_a(0xe8cc98ff, 0.24 * k));
            let a = (t * 1.7 + j as f32 * 0.37).fract();
            c.ell(
                sx + (j as f32 * 9.0).sin() * 9.0 * z,
                sy - (12.0 + a * 24.0) * z,
                (6.0 + a * 11.0) * z,
                (4.0 + a * 6.0) * z,
            );
        }
        let Way::Rise(rt) = w.way else {
            return;
        };
        // the sand going round before it, and flung up as it comes and goes
        let splash = |c: &mut Canvas, x: f32, y: f32, since: f32| {
            let (sx, sy) = self.scr_h(x, y, ground(x, y));
            for j in 0..26 {
                let a = j as f32 * 2.4;
                let v = 40.0 + 60.0 * h2(j, 3, 1);
                let u = since * (1.0 + 0.5 * h2(j, 5, 2));
                let h = (150.0 * u - 210.0 * u * u) * (0.6 + 0.6 * h2(j, 7, 3));
                if !(0.0..1.2).contains(&u) || h < 0.0 {
                    continue;
                }
                let r = (9.0 - u * 4.0) * z * (0.6 + 0.7 * h2(j, 8, 4));
                c.fill(with_a(
                    [0xd8b478ff, 0xc8a064ff, 0xe8cc98ff][j as usize % 3],
                    0.85 - u * 0.5,
                ));
                c.ell(
                    sx + a.cos() * v * u * z,
                    sy + (a.sin() * v * u * 0.5 - h) * z,
                    r,
                    r * 0.8,
                );
            }
        };
        c.outline(0, 0.0);
        if row(w.x, w.y) && rt < BOIL + 0.2 {
            let (sx, sy) = self.scr_h(w.x, w.y, ground(w.x, w.y));
            let k = (rt / BOIL).min(1.0);
            for j in 0..5 {
                let u = (k * 2.0 + j as f32 / 5.0).fract();
                let r = 78.0 * (1.0 - u) * (0.4 + 0.6 * k) * z;
                c.fill(with_a(
                    if j % 2 == 0 { 0x8c6434ff } else { 0xe8cc98ff },
                    0.5 * u.min(0.8),
                ));
                c.ell(sx, sy + 6.0 * u * z, r, r * 0.5);
            }
            c.fill(with_a(0x3c2414ff, 0.8 * k * k));
            c.ell(sx, sy, 34.0 * k * z, 17.0 * k * z);
        }
        // itself, the last ring first, each on its own row of the ground
        for k in (0..RINGS).rev() {
            let Some(u) = w.along(k) else {
                continue;
            };
            let (gx, gy) = (w.x + w.dx * SPAN * u, w.y + w.dy * SPAN * u);
            if !row(gx, gy) {
                continue;
            }
            let (sx, sy) = self.scr_h(gx, gy, ground(w.x, w.y));
            let h = 4.0 * HIGH * u * (1.0 - u) * z;
            let size = 1.5 * (1.0 - (k as f32 / RINGS as f32).powi(3) * 0.6);
            c.outline(0, 0.0);
            // its shadow
            c.fill(0x20100840);
            c.ell(sx, sy, 34.0 * size * z, 15.0 * size * z);
            let part = match k {
                0 if u < 0.72 => 2,
                1..=15 => 3,
                0 => 3,
                _ => 4,
            };
            let flip = (w.dx - w.dy < 0.0) as u32;
            let grow = if part == 4 { size * 1.5 } else { size };
            c.sprite(
                id,
                bake::P_ERG + part,
                fw,
                fh,
                ax,
                ay,
                sx,
                sy - h,
                z * grow,
                flip,
            );
        }
        if row(w.x, w.y) {
            splash(c, w.x, w.y, rt - BOIL);
        }
        let (ex, ey) = (w.x + w.dx * SPAN, w.y + w.dy * SPAN);
        if row(ex, ey) {
            splash(c, ex, ey, rt - BOIL - crate::game::worm::LEAP * 0.5);
        }
    }
}

/// The people of the Burning Sea, by the place they are of
/// (`Map::erg_place`): each city and people dresses its own way.
pub(super) fn erg_look(l: &mut Look, v: usize, o: u32, place: usize) {
    const SKIN: [u32; 5] = [0xa87850ff, 0x8a5a3aff, 0x9a6a44ff, 0x6e4630ff, 0xb88a5cff];
    const DEEP: [u32; 3] = [0x5a3a26ff, 0x4a2e1eff, 0x6a4630ff];
    let q = |k: u32| (o.wrapping_mul(0x9e37_79b9).rotate_left(k * 5) >> 8) % 1000;
    let pick = |k: u32, a: &[u32]| a[(q(k) % a.len() as u32) as usize];
    l.female = o % 2 == 0;
    l.skin = if place == 4 {
        pick(1, &DEEP)
    } else {
        pick(1, &SKIN)
    };
    l.hair = 0x1a1410ff;
    l.long_hair = false;
    (l.hat, l.helm, l.furs, l.hood, l.shield, l.turban) = (0, 0, 0, 0, 0, 0);
    (l.metal_body, l.skirt, l.robe, l.lantern) = (false, false, true, false);
    l.weapon = Weapon::None;
    l.basket = l.female && q(12) % 4 == 0;
    l.beard = if !l.female && q(4) % 2 == 0 {
        l.hair
    } else {
        0
    };
    l.boots = shade(l.skin, 0.75);
    l.scale = 97 + (q(8) % 8) as u16;
    let (robes, cloths, sash): (&[u32], &[u32], u32) = match place {
        // Zafaran, the colours of what it sells
        0 => (
            &[0xe09030ff, 0xc85828ff, 0xe8c060ff, 0xa83c24ff],
            &[0xf0e0c0ff, 0x7c2418ff, 0xe8a830ff],
            0x5a2c18ff,
        ),
        // Milh, white and the blue of shade on it
        1 => (
            &[0xf0f0ecff, 0xdce4ecff, 0xb8ccdcff],
            &[0xf4f4f0ff, 0x5c84a8ff],
            0x5c84a8ff,
        ),
        // Hajar, the reds of the rock
        2 => (
            &[0x9c4830ff, 0x7c3828ff, 0xc07850ff, 0x5c3428ff],
            &[0xd8b088ff, 0x4c2c24ff],
            0xd0a050ff,
        ),
        // the Azraq, indigo to the eyes
        3 => (
            &[0x28407cff, 0x203468ff, 0x3858a0ff],
            &[0x1c2c5cff, 0x30509cff],
            0xe0a838ff,
        ),
        // the Drum, ochre and bone
        4 => (
            &[0xc87830ff, 0xb8602cff, 0xd89c48ff],
            &[0xe8d8b0ff, 0xa83020ff],
            0xe8d8b0ff,
        ),
        // the Glass, black, and green at the hem
        _ => (
            &[0x24242cff, 0x1c2428ff, 0x2c2c38ff],
            &[0x34343cff, 0x3c8480ff],
            0x7cc8a8ff,
        ),
    };
    l.body = pick(9, robes);
    l.legs = l.body;
    l.sash = sash;
    if place == 3 || place == 5 || (l.female && q(5) % 3 > 0) {
        l.hood = pick(11, cloths);
    } else {
        l.turban = pick(11, cloths);
    }
    if place == 4 && !l.female {
        // (a kilt, and bare arms: one cannot drum in sleeves)
        l.robe = false;
        l.skirt = true;
        l.body = l.skin;
        l.turban = 0;
    }
    match v {
        V_GUARD => {
            l.female = false;
            l.robe = place != 4;
            l.basket = false;
            l.weapon = if place == 4 {
                Weapon::Pole
            } else {
                Weapon::Sword
            };
            l.shield = sash;
            l.bulk = 10;
        }
        V_RAJA => {
            l.female = !matches!(place, 1 | 3);
            l.beard = if l.female { 0 } else { l.hair };
            l.robe = true;
            l.skirt = false;
            l.body = robes[0];
            l.legs = l.body;
            l.sash = 0xe8b840ff;
            l.scale = 105;
            l.basket = false;
        }
        V_MAGE => l.weapon = Weapon::Staff,
        V_SMITH => l.bulk = 18,
        _ => {}
    }
}
