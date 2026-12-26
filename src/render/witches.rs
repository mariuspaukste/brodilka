//! The witches of the woods (`game/witches.rs`): how they and their huts
//! look, the smoke of their pots, the crooked roof of a cottage.
use super::*;

/// A hut on hen's legs. (They are all of one brood.)
pub fn hut_look() -> Look {
    let mut l = Look::creature(bake::Body::Hut, 0xe0b090ff, 230);
    l.eyes = 1;
    l
}
/// A witch on her broom, going over.
pub fn flyer_look() -> Look {
    let mut l = Look::creature(bake::Body::Hut, 0xb8a888ff, 120);
    l.bulk = 1;
    l.body = 0x3a2c48ff;
    l.legs = 0x241c30ff;
    l.hair = 0xb8b0a8ff;
    l
}
/// What a witch has on: a kerchief and a shawl, or a hat with a wide brim.
pub(super) fn witch_dress(l: &mut Look, look: u32) {
    let k = (look / 1013) as usize;
    l.female = true;
    l.long_hair = true;
    l.robe = true;
    l.body = [
        0x4c3048ff, 0x3c4830ff, 0x5c3428ff, 0x303c50ff, 0x40342cff, 0x34283cff,
    ][k % 6];
    l.legs = l.body;
    l.hair = [0xc8c0b8ff, 0xa09890ff, 0xdcd8d0ff][k % 3];
    l.hunch = [14, 8, 11][k % 3];
    l.scale = [84, 90, 87][k % 3];
    l.sash = [0xa83c30ff, 0x8c6c30ff, 0x5c7848ff][k % 3];
    if k % 2 == 0 {
        l.hood = [0xa82c28ff, 0x2c5c6cff, 0x8c5c20ff][k / 2 % 3];
    } else {
        l.douli = 0x241e30ff;
        l.weapon = bake::Weapon::Staff;
    }
}

impl Game {
    /// What moves about a thing of theirs, over its picture.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn witch_prop(
        &self,
        c: &mut Canvas,
        k: usize,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let own = (x * 5 + y * 11) as f32;
        let flick = 0.88 + 0.12 * (t * 9.0 + own).sin() * (t * 5.3 + own * 2.0).cos();
        match k {
            // the pot: a green steam, that goes where it likes
            0 => {
                lights.push((sx, sy - 10.0 * z, 120.0 * flick, 0x90e060ff));
                c.outline(0, 0.0);
                for j in 0..6 {
                    let u = (t * 0.14 + j as f32 / 6.0 + own * 0.37).fract();
                    let r = 5.0 + u * 13.0;
                    c.haze(
                        sx + ((u * 7.0 + own).sin() * (4.0 + u * 9.0)) * z,
                        sy - (30.0 + u * 52.0) * z,
                        r * z,
                        r * 0.8 * z,
                        with_a(0x90c868ff, 0.34 * (1.0 - u) * (u * 5.0).min(1.0)),
                    );
                }
            }
            // a skull on a post, that sees in the dark
            1 if self.lamps_lit() => {
                lights.push((sx, sy - 50.0 * z, 90.0 * flick, 0xffa040ff));
                c.outline(0, 0.0);
                c.alpha(0.55 * flick);
                c.glow(sx, sy - 50.0 * z, 16.0 * z, 0xff8830ff);
                c.alpha(1.0);
            }
            // the egg: a light that goes about in it, and is dimmed now and then
            13 => {
                let beat = 0.75 + 0.25 * (t * 1.1 + own).sin();
                lights.push((sx, sy - 26.0 * z, 110.0 * beat, 0xffc060ff));
                c.outline(0, 0.0);
                c.alpha(if self.lamps_lit() { 0.5 } else { 0.22 } * beat);
                c.glow(sx, sy - 28.0 * z, 26.0 * z, 0xffb850ff);
                c.alpha(1.0);
            }
            8 | 9 if self.lamps_lit() => {
                lights.push((sx, sy - 40.0 * z, 60.0 * flick, 0x70c0d8ff));
            }
            _ => {}
        }
    }

    /// The smoke of a hut that is out walking.
    pub(super) fn hut_smoke(&self, c: &mut Canvas, sx: f32, sy: f32, z: f32, own: u32) {
        let own = own as f32;
        c.outline(0, 0.0);
        for j in 0..5 {
            let u = (self.clock * 0.16 + j as f32 / 5.0 + own * 0.37).fract();
            let r = 4.0 + u * 12.0;
            c.haze(
                sx - (6.0 - (u * 5.0 + own).sin() * 4.0 - u * 16.0) * z,
                sy - (122.0 + u * 46.0) * z,
                r * z,
                r * 0.75 * z,
                with_a(0xb0a8a0ff, 0.34 * (1.0 - u) * (u * 5.0).min(1.0)),
            );
        }
    }

    /// A cottage's roof: thatch, high and steep, its ridge bowed and leaning,
    /// moss and toadstools on it, and a chimney that has begun to fall over
    /// and not finished.
    pub(super) fn crooked_roof(&self, c: &mut Canvas, b: &Building, z: f32) -> bool {
        if b.style & 0x7f != WALL_CROOK {
            return false;
        }
        let ink = self.pix.max(z);
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32 - 5.0 * z;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h * z - eave - floor)
        };
        let snow = self.season_at(b.x, b.y) == Some(3);
        let (x0, x1) = (b.x as f32 - 0.85, (b.x + b.w - 1) as f32 + 0.85);
        let (y0, y1) = (b.y as f32 - 0.95, (b.y + b.h - 1) as f32 + 0.95);
        let ym = (y0 + y1) / 2.0;
        // (the ridge sags, and one end of it is higher than the other)
        let top = |u: f32| 74.0 + 16.0 * u - 34.0 * u * (1.0 - u);
        let pt = |back: bool, u: f32, f: f32| {
            let y = if back { y0 } else { y1 };
            let wave = 2.5 * (u * 11.0 + b.x as f32).sin() * (1.0 - f);
            let flare = -7.0 * (1.0 - f).powi(3);
            sp(
                x0 + (x1 - x0) * u + 0.25 * f * (u - 0.5),
                y + (ym - y) * f,
                top(u) * f.powf(1.12) + wave + flare,
            )
        };
        let (thatch, dark, pale) = if snow {
            (0xdce4eeff_u32, 0x8c9cb0ff_u32, 0xf4f8ffff_u32)
        } else {
            (0x86763eff, 0x4c4224ff, 0xb09c58ff)
        };
        let gable = |c: &mut Canvas, u: f32, light: f32, front: bool| {
            let x = x0 + (x1 - x0) * u;
            let (gy0, gy1) = (b.y as f32 - 0.5, (b.y + b.h - 1) as f32 + 0.5);
            let peak = top(u) - 5.0;
            c.outline(INK, ink);
            c.fill(shade(0xa08c64ff, light));
            c.poly(&[sp(x, gy0, 0.0), sp(x, ym, peak), sp(x, gy1, 0.0)]);
            c.outline(0, 0.0);
            if !front {
                return;
            }
            // crooked timbers, and one round window high up
            for (a, h0, d, h1) in [
                (0.5f32, 0.0f32, 0.47f32, 0.98f32),
                (0.16, 0.24, 0.84, 0.3),
                (0.2, 0.02, 0.46, 0.7),
                (0.82, 0.02, 0.5, 0.62),
            ] {
                let at = |f: f32, h: f32| sp(x, gy0 + (gy1 - gy0) * f, h * peak);
                let (p, q) = (at(a, h0), at(d, h1));
                c.stroke(shade(0x3c2a1cff, light), 3.4 * ink);
                c.line(p.0, p.1, q.0, q.1);
                c.stroke(shade(0x6c4c30ff, light), 1.6 * ink);
                c.line(p.0, p.1, q.0, q.1);
            }
            let m = sp(x, ym, peak * 0.5);
            c.fill(0x2c1e14ff);
            c.ell(m.0, m.1, 6.0 * z, 7.6 * z);
            c.fill(if self.lamps_lit() {
                0xffb848ff
            } else {
                0x38404cff
            });
            c.ell(m.0, m.1, 4.2 * z, 5.8 * z);
            c.stroke(0x2c1e14ff, ink);
            c.line(m.0, m.1 - 6.0 * z, m.0, m.1 + 6.0 * z);
            c.line(m.0 - 4.0 * z, m.1, m.0 + 4.0 * z, m.1);
        };
        gable(c, 0.03, 0.6, false);
        for (back, k) in [(true, 0.72f32), (false, 1.0)] {
            let mut slope = vec![];
            for i in 0..=12 {
                slope.push(pt(back, i as f32 / 12.0, 0.0));
            }
            for j in 1..5 {
                slope.push(pt(back, 1.0, j as f32 / 5.0));
            }
            for i in (0..=12).rev() {
                slope.push(pt(back, i as f32 / 12.0, 1.0));
            }
            for j in (1..5).rev() {
                slope.push(pt(back, 0.0, j as f32 / 5.0));
            }
            c.outline(INK, ink);
            c.fill(shade(thatch, k));
            c.poly(&slope);
            c.outline(0, 0.0);
            if back {
                continue;
            }
            // course upon course, each with its shadow and its ragged edge
            for r in 0..6 {
                let f = r as f32 / 6.0;
                for i in 0..30 {
                    let u = (i as f32 + 0.5 * (r % 2) as f32 + 0.3 * h2(b.x + i, r, 5)) / 30.5;
                    let long = 0.1 + 0.08 * h2(b.x + i, b.y + r, 7);
                    let (p, q) = (pt(false, u, f + 0.005), pt(false, u + 0.004, f + long));
                    let n = h2(b.x + i, b.y + r, 9);
                    c.stroke(
                        match () {
                            _ if n < 0.36 => with_a(dark, 0.55),
                            _ if n < 0.72 => with_a(pale, 0.7),
                            _ => with_a(shade(thatch, 0.8), 0.8),
                        },
                        1.5 * ink,
                    );
                    c.line(p.0, p.1, q.0, q.1);
                }
                if r > 0 {
                    c.stroke(with_a(dark, 0.5), ink);
                    let mut p = pt(false, 0.0, f);
                    for i in 1..=20 {
                        let q = pt(false, i as f32 / 20.0, f + 0.012 * h2(b.x + i, r, 3));
                        c.line(p.0, p.1, q.0, q.1);
                        p = q;
                    }
                }
            }
            if !snow {
                for i in 0..13 {
                    let (u, f) = (h2(b.x + i, b.y, 21), h2(b.x + i, b.y, 22));
                    let (p, q) = pt(false, 0.05 + u * 0.9, 0.04 + f * f * 0.8);
                    let r = 3.5 + 6.0 * h2(b.x + i, b.y, 23);
                    c.fill(with_a(0x4a6630ff, 0.75));
                    c.ell(p, q, r * z, r * 0.5 * z);
                    c.fill(with_a(0x70903eff, 0.8));
                    c.ell(p - z, q - z, r * 0.6 * z, r * 0.26 * z);
                }
                for i in 0..5 {
                    let u = 0.1 + 0.8 * h2(b.x + i, b.y, 31);
                    let (p, q) = pt(false, u, 0.08 + 0.4 * h2(b.x + i, b.y, 32));
                    let r = (2.6 + 1.8 * h2(b.x + i, b.y, 33)) * z;
                    c.fill(0xe8dcc4ff);
                    c.rect(p - 0.7 * z, q - 3.0 * z, 1.5 * z, 3.5 * z);
                    c.fill(0xb83020ff);
                    c.ell(p, q - 3.4 * z, r, r * 0.62);
                    c.fill(0xf4ecdcff);
                    c.rect(p - r * 0.4, q - 4.2 * z, ink, ink);
                    c.rect(p + r * 0.3, q - 3.4 * z, ink, ink);
                }
            }
        }
        gable(c, 0.97, 1.0, true);
        // the edge of the thatch over the gable, thick as a pillow
        let mut p = pt(false, 1.0, 0.0);
        let edge: Vec<(f32, f32)> = (1..=6)
            .map(|j| pt(false, 1.0, j as f32 / 6.0))
            .chain((0..6).rev().map(|j| pt(true, 1.0, j as f32 / 6.0)))
            .collect();
        for q in edge {
            for (w, col) in [(7.0, INK), (5.4, dark), (3.0, thatch), (1.0, pale)] {
                c.stroke(col, w * ink);
                c.line(p.0, p.1, q.0, q.1);
            }
            p = q;
        }
        // the ridge, bound down with withies
        c.stroke(dark, 4.6 * ink);
        let mut p = pt(false, 0.0, 1.0);
        for i in 1..=12 {
            let q = pt(false, i as f32 / 12.0, 1.0);
            c.line(p.0, p.1, q.0, q.1);
            p = q;
        }
        c.stroke(pale, 2.0 * ink);
        let mut p = pt(false, 0.0, 1.0);
        for i in 1..=12 {
            let q = pt(false, i as f32 / 12.0, 1.0);
            c.line(p.0, p.1 - ink, q.0, q.1 - ink);
            p = q;
        }
        // the chimney
        let (cx, cy) = pt(false, 0.24, 0.72);
        for j in 0..9 {
            let u = j as f32;
            let lean = (u * u * 0.22 - u * 0.5) * z;
            let w = (7.5 - u * 0.25) * z;
            c.outline(INK, ink);
            c.fill([0x74706cff, 0x5e5a58ff, 0x868078ff][j % 3]);
            c.rect(cx - w + lean, cy - (u * 4.6 + 2.0) * z, w * 2.0, 5.2 * z);
        }
        c.outline(0, 0.0);
        let (mx, my) = (cx + 14.0 * z, cy - 42.0 * z);
        for j in 0..6 {
            let u = (self.clock * 0.13 + j as f32 / 6.0 + b.x as f32 * 0.37).fract();
            let r = 5.0 + u * 14.0;
            c.haze(
                mx + ((u * 5.0).sin() * 5.0 + u * 14.0) * z,
                my - u * 50.0 * z,
                r * z,
                r * 0.75 * z,
                with_a(0x9cb888ff, 0.32 * (1.0 - u) * (u * 5.0).min(1.0)),
            );
        }
        true
    }
}
