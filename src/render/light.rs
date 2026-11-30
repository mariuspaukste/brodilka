//! Light and shadow.
//!
//! Everything that stands on the ground casts a shadow: the baked sprite
//! itself, drawn again as a flat silhouette sheared across the ground. Out of
//! doors the sun throws it, swinging round as the sun crosses the sky: long
//! at dawn and dusk, short about midday, fading as the light goes and under
//! grey skies, and gone at night.
//! Near a fire, a lamp or a brazier a second shadow falls straight away from
//! the flame, darker the closer the light. Under a roof there is no sun, only
//! the lamps and hearths.
//!
//! Shadows go down after the ground and before anything standing, so whatever
//! stands in front covers them. The lights themselves pool warm on the ground
//! and on whoever is near them, flickering, and a room is dimmer than the
//! street so its fires tell.

use super::*;
use crate::game::sky::Weather;

/// A light: screen x, y of the flame, radius (at zoom 1) and colour.
pub(super) type Light = (f32, f32, f32, u32);

/// How far the sun's shadow reaches across the ground per unit of height
/// (right and towards the viewer), matching the sprites' upper-left key light.
const SUN: (f32, f32) = (0.5, 0.26);

/// The sprites found in a run of draw commands: (id, frame, fw, fh, ax, ay,
/// x, y, scale, flags) as `Canvas::sprite` wrote them.
fn sprites_in(cmd: &[u32]) -> Vec<[u32; 10]> {
    let mut out = vec![];
    let mut i = 0;
    while i < cmd.len() {
        let op = cmd[i];
        i += 1;
        let n = match op {
            3 | 4 => 1 + cmd.get(i).copied().unwrap_or(0) as usize * 2,
            1 | 9 | 19 | 20 => 1,
            2 | 13 => 2,
            16 | 18 => 3,
            5 | 6 | 7 | 11 | 12 => 4,
            10 => 6,
            8 | 14 => 7,
            15 => {
                if i + 10 <= cmd.len() {
                    let mut s = [0u32; 10];
                    s.copy_from_slice(&cmd[i..i + 10]);
                    out.push(s);
                }
                10
            }
            21 => 13,
            _ => 0,
        };
        i += n;
    }
    out
}

impl Game {
    /// How overcast it is, 0 (clear) to 1.
    fn cloud(&self) -> f32 {
        let (w, k) = self.weather();
        let c = match w {
            Weather::Clear => 0.0,
            Weather::Snow => 0.3,
            Weather::Rain => 0.45,
            Weather::Fog => 0.65,
            Weather::Storm => 0.6,
        };
        c * k
    }

    /// The sun's shadow now: (strength, shx, shy). The sun crosses the sky
    /// from dawn to dusk, so shadows swing round through the day, long and
    /// thin at either end of it and short about midday; they fade as the
    /// light goes and under cloud, and are gone at night.
    fn sun(&self) -> (f32, f32, f32) {
        let (dark, _) = self.view_light();
        let day = (1.0 - dark / 0.52).clamp(0.0, 1.0);
        if day <= 0.0 || self.in_void() {
            return (0.0, SUN.0, SUN.1);
        }
        // how far across the lit part of the day (dawn at 5/6, dusk ends at 2/3)
        let f = (self.time / crate::sim::DAY).fract();
        let u = ((f - 5.0 / 6.0).rem_euclid(1.0) / (5.0 / 6.0)).clamp(0.0, 1.0);
        let a = u * 2.0 - 1.0;
        let th = SUN.1.atan2(SUN.0) + a * 0.95;
        let len = 0.6 + 0.9 * a.abs().powf(1.6);
        let (shx, shy) = (th.cos() * len, th.sin() * len);
        let strength = 0.6 * day * (1.0 - self.cloud()) * (1.0 - 0.3 * a.abs().powi(3));
        (strength, shx, shy)
    }

    /// Is the player under a roof?
    pub(super) fn player_indoors(&self) -> bool {
        let (px, py) = self.ents[0].tile();
        self.map.building_at(px, py).is_some()
    }

    /// Cast the shadows of everything standing in view onto the ground, and
    /// say where the lights are. Drawn straight after the ground.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn shadows(
        &self,
        c: &mut Canvas,
        s0: i32,
        s1: i32,
        d0: i32,
        d1: i32,
        z: f32,
        t: f32,
    ) -> Vec<Light> {
        let mut lights: Vec<Light> = vec![];
        // too far out to see a shadow: don't spend the frame on them
        if z < 0.45 {
            return lights;
        }
        let upstairs = self.floor_view().filter(|&(_, f)| f > 0);
        // the objects, drawn aside: their sprites and their lights
        let mut casters: Vec<([u32; 10], bool)> = vec![];
        let mut scratch = Canvas::default();
        for s in s0..=s1 {
            for d in d0..=d1 {
                if (s + d) & 1 != 0 {
                    continue;
                }
                let (x, y) = ((s + d) / 2, (s - d) / 2);
                if !inb(x, y) {
                    continue;
                }
                let i = idx(x, y);
                let roofed = self.map.building_at(x, y);
                if let (Some((b, _)), Some(r)) = (upstairs, roofed) {
                    if b == r {
                        continue;
                    }
                }
                // lamps and torches on the walls light the room too
                scratch.clear();
                self.thin_walls_at(&mut scratch, x, y, false, true, 0, z, t, &mut lights);
                self.thin_walls_at(&mut scratch, x, y, false, false, 0, z, t, &mut lights);
                let o = self.map.o[i];
                if o == O_NONE || o == O_WALL || o == O_PART {
                    continue;
                }
                let (sx, sy) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
                scratch.clear();
                self.object(
                    &mut scratch,
                    o,
                    x,
                    y,
                    sx,
                    sy,
                    self.map.shade[i],
                    self.map.style[i],
                    z,
                    t,
                    &mut lights,
                );
                for sp in sprites_in(&scratch.cmd) {
                    casters.push((sp, roofed.is_some()));
                }
            }
        }
        // whoever is about
        for e in self.ents.iter() {
            if e.dead || e.fl > 0 || !self.ent_visible(e) {
                continue;
            }
            let (sx, sy) = self.scr_h(e.x, e.y, e.anim.vz);
            if sx < -150.0 || sx > self.w + 150.0 || sy < -150.0 || sy > self.h + 250.0 {
                continue;
            }
            scratch.clear();
            self.entity(&mut scratch, e, sx, sy, z, t);
            let (tx, ty) = e.tile();
            let roofed = self.map.building_at(tx, ty).is_some();
            for sp in sprites_in(&scratch.cmd) {
                casters.push((sp, roofed));
            }
        }
        let (sun, sunx, suny) = self.sun();
        let (dark, _) = self.view_light();
        let cloud = self.cloud();
        let indoors = self.player_indoors();
        for (sp, roofed) in casters {
            let flags = sp[9];
            // ghosts cast none
            if flags & 2 != 0 {
                continue;
            }
            let (fx, fy) = (f32::from_bits(sp[6]), f32::from_bits(sp[7]));
            if !roofed && sun > 0.01 {
                c.shadow_sprite(&sp, sunx, suny, sun);
            }
            // the two nearest lights throw it away from themselves
            let mut near: Vec<(f32, f32, f32)> = lights
                .iter()
                .filter_map(|&(lx, ly, r, _)| {
                    // the flame stands a little above the ground it lights
                    let (gx, gy) = (lx, ly + 12.0 * z);
                    let (dx, dy) = (fx - gx, fy - gy);
                    let dist = (dx * dx + dy * dy).sqrt();
                    let reach = r * z * 0.8;
                    if dist < 6.0 * z || dist > reach {
                        return None;
                    }
                    let k = (1.0 - dist / reach).powf(0.7)
                        * if roofed || indoors {
                            0.5
                        } else {
                            // fires tell more as the day darkens or clouds over
                            (0.2 + dark * 0.6 + cloud * 0.18).min(0.55)
                        };
                    Some((k, dx / dist, dy / dist))
                })
                .collect();
            near.sort_by(|a, b| b.0.total_cmp(&a.0));
            for &(k, ux, uy) in near.iter().take(2) {
                if k > 0.02 {
                    c.shadow_sprite(&sp, ux * 0.75, uy * 0.75, k);
                }
            }
        }
        lights
    }

    /// The fires' light on the ground and on whoever stands near, flickering:
    /// faint in broad day, stronger as the light goes and under a grey sky
    /// (at night the sky pass lights them through the dark), haloed wide in
    /// fog and guttering in wind and rain; and a room dimmer than the street.
    pub(super) fn light_pools(&self, c: &mut Canvas, lights: &[Light], z: f32, t: f32) {
        let indoors = self.player_indoors();
        let (dark, _) = self.view_light();
        let (w, wk) = self.weather();
        let cloud = self.cloud();
        if indoors {
            c.fill(0x0a060430);
            c.rect(-10.0, -10.0, self.w + 20.0, self.h + 20.0);
        }
        let night = (dark / 0.52).clamp(0.0, 1.0);
        let base = if indoors {
            0.62
        } else {
            0.3 + cloud * 0.35 + night * 0.5
        };
        // out of doors at night the sky pass lights them through the dark;
        // a room keeps its fires lit at every hour
        let k = if indoors {
            base
        } else {
            base * (1.0 - night * night)
        };
        if k <= 0.02 {
            return;
        }
        let wide = if w == Weather::Fog && !indoors {
            1.0 + 0.4 * wk
        } else {
            1.0
        };
        let gust = if !indoors && matches!(w, Weather::Rain | Weather::Storm) {
            1.0 + wk
        } else {
            1.0
        };
        for (n, &(lx, ly, r, col)) in lights.iter().enumerate() {
            if lx < -r * z || lx > self.w + r * z || ly < -r * z || ly > self.h + r * z {
                continue;
            }
            let fl = 1.0
                + (t * 9.0 + n as f32 * 1.7).sin() * 0.04 * gust
                + (t * 23.0 + n as f32 * 4.1).sin() * 0.03 * gust;
            c.alpha(k);
            c.glow(lx, ly + 8.0 * z, r * z * 0.55 * fl * wide, col);
        }
        c.alpha(1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_sprites_among_other_commands() {
        let mut c = Canvas::default();
        c.fill(0xffffffff);
        c.poly(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
        c.sprite(7, 3, 64, 72, 32.0, 64.0, 10.0, 20.0, 1.0, 1);
        c.text(0.0, 0.0, 12.0, 0, "hi", 0);
        c.shadow_sprite(&[7, 3, 64, 72, 0, 0, 0, 0, 0, 0], 0.5, 0.2, 0.3);
        c.sprite(9, 0, 128, 128, 64.0, 116.0, 5.0, 6.0, 2.0, 0);
        let s = sprites_in(&c.cmd);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0][0], s[0][1], s[0][9]), (7, 3, 1));
        assert_eq!(f32::from_bits(s[1][8]), 2.0);
    }
}
