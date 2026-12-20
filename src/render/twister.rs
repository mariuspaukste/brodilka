//! Drawing a tornado (`game/twister.rs`): the funnel, narrow at its foot and
//! widening up into the cloud, bending as it goes, its bands of cloud and
//! dust turning; a skirt of dust (or spray, over water) churning about its
//! foot; and the light gone a sick green-grey while it is near.

use super::*;

impl Game {
    /// The tornadoes standing on row `s`, among what stands about them.
    pub(super) fn twisters_row(&self, c: &mut Canvas, s: i32, z: f32, t: f32) {
        for tw in self.twisters.list.iter() {
            if (tw.x + tw.y).round() as i32 != s
                || !self.seen(tw.x.round() as i32, tw.y.round() as i32)
            {
                continue;
            }
            self.funnel(c, tw, z, t);
        }
    }

    fn funnel(&self, c: &mut Canvas, tw: &crate::game::twister::Twister, z: f32, t: f32) {
        let p = tw.power();
        if p <= 0.01 {
            return;
        }
        let (tx, ty) = (tw.x.round() as i32, tw.y.round() as i32);
        let ground = self.map.surface(tx, ty);
        let water = self.map.tile(tx, ty) == T_WATER;
        let seed = (tw.seed % 1000) as f32;
        let n = 20;
        let tall = if tw.devil { 7.0 } else { 16.0 };
        // each ring of the funnel: its middle on the screen and its radii
        let rings: Vec<(f32, f32, f32, f32)> = (0..=n)
            .map(|k| {
                let f = k as f32 / n as f32;
                let h = f * tall;
                let r = tw.core * (0.35 + 0.15 * p) + tw.core * 2.8 * f.powf(1.8);
                let wob =
                    (t * 1.1 + f * 3.2 + seed).sin() * f * 1.4 + (t * 2.3 + seed).sin() * 0.15;
                let (sx, sy) = self.scr_h(tw.x, tw.y, ground + h);
                (sx + wob * 32.0 * z, sy, r * 45.0 * z, r * 22.0 * z)
            })
            .collect();
        c.outline(0, 0.0);
        // the skirt of dust churning about its foot
        let skirt = if tw.devil {
            0xc8a878ff
        } else if water {
            0xc8d4d8ff
        } else {
            0x8a7658ff
        };
        for k in 0..7 {
            let a = t * 4.0 + k as f32 * 0.9;
            let (sx, sy) = self.scr_h(
                tw.x + a.cos() * tw.core * 1.1,
                tw.y + a.sin() * tw.core * 1.1,
                ground + 0.4,
            );
            c.haze(
                sx,
                sy - 8.0 * z,
                70.0 * z * tw.core / 1.5,
                40.0 * z,
                with_a(skirt, 0.7 * p),
            );
        }
        // the funnel's shape
        let mut sil = vec![];
        for r in rings.iter() {
            sil.push((r.0 - r.2, r.1));
        }
        for r in rings.iter().rev() {
            sil.push((r.0 + r.2, r.1));
        }
        let body = if tw.devil {
            0xb8986aff
        } else if water {
            0x8a969aff
        } else {
            0x6e665cff
        };
        // (a dust devil is thin sand, half seen)
        let p = if tw.devil { p * 0.55 } else { p };
        if !tw.devil {
            c.outline(INK, self.pix.max(z));
        }
        c.fill(with_a(body, 0.95 * p));
        c.poly(&sil);
        c.outline(0, 0.0);
        // its shadowed side, to the right
        let mut dark = vec![];
        for r in rings.iter() {
            dark.push((r.0 + r.2 * 0.3, r.1));
        }
        for r in rings.iter().rev() {
            dark.push((r.0 + r.2, r.1));
        }
        c.fill(with_a(0x1e1a1cff, 0.5 * p));
        c.poly(&dark);
        // its lit side, to the left
        let mut lit = vec![];
        for r in rings.iter() {
            lit.push((r.0 - r.2, r.1));
        }
        for r in rings.iter().rev() {
            lit.push((r.0 - r.2 * 0.35, r.1));
        }
        c.fill(with_a(shade(body, 1.35), 0.55 * p));
        c.poly(&lit);
        // bands of cloud and dust turning round it, the near side of each
        for (k, r) in rings.iter().enumerate().skip(1) {
            let f = k as f32 / n as f32;
            let ph = t * (7.0 - 4.0 * f) + k as f32 * 0.7 + seed;
            for band in 0..2 {
                let a0 =
                    (ph + band as f32 * std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);
                if a0 > std::f32::consts::PI {
                    continue;
                }
                let pts: Vec<(f32, f32)> = (0..6)
                    .map(|j| {
                        let a = a0 + j as f32 * 0.22;
                        (r.0 + a.cos() * r.2, r.1 + a.sin() * r.3 * 0.6)
                    })
                    .collect();
                let col = if band == 0 { 0x2a2420ff } else { 0xb0a898ff };
                c.stroke(with_a(col, 0.75 * p), (2.0 + 3.0 * f) * z);
                for w in pts.windows(2) {
                    c.line(w[0].0, w[0].1, w[1].0, w[1].1);
                }
            }
        }
        // up into the cloud (a dust devil only thins away)
        let top = rings[n];
        if !tw.devil {
            c.haze(
                top.0,
                top.1,
                top.2 * 2.2,
                top.3 * 2.4,
                with_a(0x24222aff, 0.8 * p),
            );
        }
    }

    /// The light going green-grey and dim while a tornado is near.
    pub(super) fn twister_gloom(&self, c: &mut Canvas) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let near = self
            .twisters
            .list
            .iter()
            .filter(|tw| !tw.devil)
            .map(|tw| {
                (
                    ((tw.x - px).powi(2) + (tw.y - py).powi(2)).sqrt(),
                    tw.power(),
                )
            })
            .map(|(d, p)| (1.0 - d / 45.0).clamp(0.0, 1.0) * p)
            .fold(0.0f32, f32::max);
        if near > 0.0 {
            c.fill(with_a(0x1a2414ff, 0.22 * near));
            c.rect(-10.0, -10.0, self.w + 20.0, self.h + 20.0);
        }
    }
}

impl Game {
    /// How far a tree or bush at (x, y) is bent (screen pixels across per
    /// pixel up) by a blast's shock springing back, a tornado's wind about
    /// it, an earthquake's shaking.
    pub(super) fn spring(&self, x: i32, y: i32, t: f32) -> f32 {
        let mut lean = 0.0;
        if !self.blast.sways.is_empty() {
            if let Some(s) = self.blast.sways.iter().find(|s| s.0 == x && s.1 == y) {
                // a damped spring: thrown over, back past upright, settling
                let k = s.3;
                lean += s.2 * (-2.6 * k).exp() * (k * 11.0 + 1.2).cos();
            }
        }
        for tw in self.twisters.list.iter() {
            let (dx, dy) = (x as f32 - tw.x, y as f32 - tw.y);
            if dx.abs() > tw.reach * 1.5 || dy.abs() > tw.reach * 1.5 {
                continue;
            }
            let (wind, _) = tw.wind(dx, dy);
            let gust = 0.8 + 0.2 * (t * 7.0 + (x * 3 + y) as f32).sin();
            lean += (wind[0] - wind[1]) * 0.012 * gust;
        }
        if let Some(q) = self.quakes.now {
            let s = q.now();
            if s > 0.0 && (x as f32 - q.x).abs() < 60.0 && (y as f32 - q.y).abs() < 60.0 {
                lean += (t * 17.0 + (x * 7 + y * 3) as f32).sin() * 0.12 * s;
            }
        }
        lean.clamp(-0.9, 0.9)
    }
}
