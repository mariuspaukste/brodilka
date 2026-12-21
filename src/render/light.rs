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
            24 => 8,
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
            22 => 11,
            23 => 5,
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
        // (no sun under the ground, nor in the Void)
        if day <= 0.0 || self.in_void() || self.below() {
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

    /// Is tile (x, y) inside a room whose roof is closed over it (a house
    /// the player is not in)? Then the candles and hearths there light only
    /// the room, hidden under the roof: from the street a lit house shows
    /// only at its windows.
    pub(super) fn shut_in(&self, x: i32, y: i32) -> bool {
        let Some(b) = self.map.building_at(x, y) else {
            return false;
        };
        if !self.map.buildings[b].room(x, y) {
            return false;
        }
        let (px, py) = self.ents[0].tile();
        match self.map.building_at(px, py) {
            Some(at) => self.map.house_of(at) != self.map.house_of(b),
            None => true,
        }
    }

    /// Is the window on storey `k` of the wall at (x, y) lit? Of the town's
    /// windows about `share` burn through the evening, coming on one by
    /// one as the light goes; in the deep of the night most go dark, a
    /// third or so still lit; and before the dawn the early risers light
    /// theirs again. Each window keeps its own hour, so a house goes to bed
    /// a window at a time.
    pub(crate) fn window_lit(&self, x: i32, y: i32, k: usize, share: f32) -> bool {
        let (dark, _) = self.daylight();
        if dark <= 0.18 {
            return false;
        }
        let f = (self.time / crate::sim::DAY).fract();
        let ease = |a: f32| {
            let a = a.clamp(0.0, 1.0);
            a * a * (3.0 - 2.0 * a)
        };
        // how many of them are lit, of those that may be
        let up = if (0.5..0.75).contains(&f) {
            // lighting up as the dusk deepens
            ease((dark - 0.18) / 0.2)
        } else {
            1.0
        };
        let awake = if f < 0.75 && f >= 0.5 {
            1.0
        } else if (0.75..0.84).contains(&f) {
            1.0 - 0.68 * ease((f - 0.75) / 0.09)
        } else if (0.84..0.88).contains(&f) {
            0.32
        } else {
            // (till the dawn puts out the need, a little after 0.93)
            0.32 + 0.25 * ease((f - 0.88) / 0.04)
        };
        let k = k as i32;
        h2(x * 3 + k * 17, y * 5 - k * 11, 0x77) < share * up * awake
    }

    /// Fireflies on a warm night: over the grass and the woods about the
    /// player in the North's summer, and all the year in the warm lands
    /// (not the desert), a few in every hundred tiles of open grass, each
    /// hovering about its own spot, rising and dipping, blinking on its own
    /// beat; none in rain or a storm, nor in a town, under the ground or in
    /// the Void.
    pub(super) fn fireflies(
        &self,
        c: &mut Canvas,
        z: f32,
        t: f32,
        night: f32,
        w: crate::game::sky::Weather,
        wk: f32,
    ) {
        use crate::game::sky::Weather;
        if night < 0.5 || self.below() || self.in_void() {
            return;
        }
        if matches!(w, Weather::Rain | Weather::Storm | Weather::Snow) && wk > 0.3 {
            return;
        }
        let (px, py) = self.ents[0].tile();
        let warm = match self.season_at(px, py) {
            Some(s) => s == 1,
            None => !self.map.in_desert(px, py),
        };
        if !warm || self.map.in_town(px, py) {
            return;
        }
        let strength = ((night - 0.5) * 2.0).min(1.0);
        c.outline(0, 0.0);
        c.additive(true);
        for y in py - 14..py + 14 {
            for x in px - 14..px + 14 {
                if !crate::world::inb(x, y) || h2(x, y, 0x5f1) > 0.045 {
                    continue;
                }
                let i = crate::world::idx(x, y);
                if self.map.t[i] != T_GRASS
                    || self.map.road[i]
                    || self.map.building_at(x, y).is_some()
                    || !self.seen(x, y)
                {
                    continue;
                }
                let ph = h2(x, y, 0x5f2) * 40.0;
                let dx = (t * 0.45 + ph).sin() * 0.55 + (t * 0.23 + ph * 1.7).sin() * 0.3;
                let dy = (t * 0.37 + ph * 0.6).cos() * 0.55;
                let up = 14.0 + 10.0 * (t * 0.8 + ph).sin();
                let (sx, sy) = self.scr_h(x as f32 + dx, y as f32 + dy, self.map.surface(x, y));
                let sy = sy - up * z;
                if sx < -10.0 || sx > self.w + 10.0 || sy < -10.0 || sy > self.h + 10.0 {
                    continue;
                }
                // a blink: long dark, a slow swell and fade
                let b = ((t * 0.9 + ph).sin() * 0.5 + 0.5).powf(6.0) * strength;
                if b < 0.03 {
                    continue;
                }
                c.alpha(b * 0.55);
                c.glow(sx, sy, 7.0 * z, 0xc8ff60ff);
                c.alpha(b);
                c.fill(0xf0ffb0ff);
                c.rect(
                    sx - 0.5 * z,
                    sy - 0.5 * z,
                    1.2 * z.max(0.8),
                    1.2 * z.max(0.8),
                );
            }
        }
        c.alpha(1.0);
        c.additive(false);
    }

    /// Sheet lightning in a storm, 0 or the strength of the flash: now and
    /// then, a double flicker (none under the ground, nor under a roof's
    /// shelter from the weather in the Void).
    pub fn sheet_flash(&self, t: f32) -> f32 {
        use crate::game::sky::Weather;
        let (w, k) = self.weather();
        if w != Weather::Storm || k <= 0.0 || self.below() || self.in_void() {
            return 0.0;
        }
        let beat = (t * 0.31).floor() as i32;
        let ph = (t * 0.31).fract();
        if h2(beat, 47, 11) < 0.45 && (ph < 0.015 || (0.03..0.04).contains(&ph)) {
            k
        } else {
            0.0
        }
    }

    /// A lamp at (x, y) whose flame stands `up` pixels high: if water lies
    /// beside it on the near side, its light is broken in the water there,
    /// and in the rain on the wet ground at its foot (`night_layer` draws
    /// it).
    pub(super) fn glint_by(&self, x: i32, y: i32, up: f32, z: f32, col: u32) {
        use crate::game::sky::Weather;
        // (on the near side, as the eye looks: a step or two out)
        let near = [(1, 0), (0, 1), (1, 1), (2, 0), (0, 2), (2, 1), (1, 2)];
        let water = near
            .iter()
            .find(|&&(dx, dy)| self.map.tile(x + dx, y + dy) == T_WATER)
            .copied();
        // (or, in the rain, the wet ground at its own foot shines too, if
        // not as bright as water)
        let (w, k) = self.weather();
        let wet = matches!(w, Weather::Rain | Weather::Storm) && k > 0.3;
        let (tx, ty, len, s) = match water {
            Some((dx, dy)) => (x + dx, y + dy, up * 1.3, 1.0),
            None if wet && self.map.building_at(x, y).is_none() => (x, y, up * 0.9, 0.45 * k),
            None => return,
        };
        let (wx, wy) = self.scr_h(tx as f32, ty as f32, self.map.surface(tx, ty));
        // (the shadow pass draws the lamps too: note each once)
        let g = (wx, wy - 4.0 * z, len, col, s);
        let mut gs = self.glints.borrow_mut();
        if !gs.contains(&g) {
            gs.push(g);
        }
    }

    /// The shadows of clouds drifting over the land on a fair day: soft dark
    /// patches some six to twelve tiles across, a cloud in about every other
    /// stretch of sky, carried along by the wind and fixed to the ground
    /// beneath them (not to the eye); none on a grey day or a day without
    /// cloud, none at night, under the ground or in the Void. Each a few
    /// soft blobs on the screen: (x, y, rx, ry, strength).
    pub(super) fn cloud_shadows(&self, z: f32, t: f32) -> Vec<(f32, f32, f32, f32, f32)> {
        use crate::game::sky::Weather;
        let mut out = vec![];
        let (w, k) = self.weather();
        if self.below() || self.in_void() || (w != Weather::Clear && k > 0.2) {
            return out;
        }
        let (dark, _) = self.view_light();
        let sun = (1.0 - dark / 0.3).clamp(0.0, 1.0);
        // some days have a few clouds sailing over, some none
        let day = crate::sim::Sim::day(self.time);
        let fair = h2(day as i32, 3, 0x6c1);
        if sun <= 0.0 || fair < 0.35 {
            return out;
        }
        let strength = sun * ((fair - 0.35) / 0.3).min(1.0);
        // the wind carries them, a slow walk
        let (wx, wy) = self.wind_way();
        let (dx, dy) = (wx * t * 0.35, wy * t * 0.35);
        const CELL: f32 = 14.0;
        let (px, py) = (self.ents[0].x - dx, self.ents[0].y - dy);
        let (cx0, cy0) = ((px / CELL).floor() as i32, (py / CELL).floor() as i32);
        let base = self
            .map
            .surface(self.ents[0].tile().0, self.ents[0].tile().1);
        for cy in cy0 - 3..=cy0 + 3 {
            for cx in cx0 - 3..=cx0 + 3 {
                if h2(cx, cy, 0x6c2) > 0.55 {
                    continue;
                }
                let ox = (cx as f32 + h2(cx, cy, 0x6c3)) * CELL + dx;
                let oy = (cy as f32 + h2(cx, cy, 0x6c4)) * CELL + dy;
                let r = 3.0 + 3.0 * h2(cx, cy, 0x6c5);
                // a cloud is a few lumps
                for j in 0..3 {
                    let a = h2(cx * 3 + j, cy, 0x6c6) * std::f32::consts::TAU;
                    let d = r * 0.5 * h2(cx, cy * 3 + j, 0x6c7);
                    let (gx, gy) = (ox + a.cos() * d, oy + a.sin() * d);
                    let rr = r * (0.6 + 0.4 * h2(cx + j, cy - j, 0x6c8));
                    let (sx, sy) = self.scr_h(gx, gy, base);
                    // a circle on the ground, as the screen shows it
                    let (ex, _) = self.scr_h(gx + rr, gy - rr, base);
                    let (_, ey) = self.scr_h(gx + rr, gy + rr, base);
                    let (rx, ry) = ((ex - sx).abs(), (ey - sy).abs());
                    if sx + rx < 0.0 || sx - rx > self.w || sy + ry < 0.0 || sy - ry > self.h {
                        continue;
                    }
                    out.push((sx, sy, rx, ry, 0.26 * strength));
                }
            }
        }
        let _ = z;
        out
    }

    /// The moon on the water at night: glints of silver twinkling on the sea
    /// and the canals about the player, the more of them the fuller the moon
    /// and the clearer the sky (none at the new moon, behind cloud, under
    /// the ground or in the Void), added over the night.
    pub(super) fn moon_on_water(&self, c: &mut Canvas, z: f32, t: f32, night: f32) {
        let moon = self.moonlight() * ((night - 0.4) / 0.6).clamp(0.0, 1.0);
        if moon < 0.05 || self.blood_moon() {
            return;
        }
        let (px, py) = self.ents[0].tile();
        let pw = self.pix.max(z);
        c.outline(0, 0.0);
        c.additive(true);
        for y in py - 16..py + 16 {
            for x in px - 16..px + 16 {
                if !crate::world::inb(x, y) || h2(x, y, 0x3e1) > 0.3 * moon {
                    continue;
                }
                if self.map.t[crate::world::idx(x, y)] != T_WATER || !self.seen(x, y) {
                    continue;
                }
                let ph = h2(x, y, 0x3e2) * 30.0;
                // a glint comes and goes as the swell turns it to the moon
                let b = ((t * 1.7 + ph).sin() * 0.5 + 0.5).powf(4.0) * moon;
                if b < 0.05 {
                    continue;
                }
                let (ox, oy) = (h2(x, y, 0x3e3) - 0.5, h2(x, y, 0x3e4) - 0.5);
                let (sx, sy) = self.scr_h(x as f32 + ox, y as f32 + oy, self.map.surface(x, y));
                if sx < -8.0 || sx > self.w + 8.0 || sy < -8.0 || sy > self.h + 8.0 {
                    continue;
                }
                let w = (4.0 + 6.0 * h2(x, y, 0x3e5)) * z;
                c.fill(with_a(0xc8d8ffff, 0.75 * b));
                c.rect(sx - w, sy, w * 2.0, pw);
                c.fill(with_a(0xffffffff, 0.6 * b));
                c.rect(sx - w * 0.35, sy, w * 0.7, pw);
                // and a shorter one on the next swell
                c.fill(with_a(0xc8d8ffff, 0.45 * b));
                c.rect(sx - w * 0.5 + 2.0 * z, sy + 3.0 * z, w, pw);
            }
        }
        c.additive(false);
    }

    /// Note where a roof just drawn (from command `from` on) lies on the
    /// screen, for the night to keep dark and the lights to pass over: but
    /// not one opened see-through about the player (what shows through it
    /// is theirs to light), nor one burning (its own fire lights it).
    pub(super) fn shade_roof(
        &self,
        c: &Canvas,
        b: &crate::world::Building,
        from: usize,
        front: bool,
        seen: Option<&super::see::Seen>,
        z: f32,
    ) {
        let hull = match seen {
            Some(s) => s.hull.clone(),
            None => super::see::hull(&c.cmd[from.min(c.cmd.len())..]),
        };
        if hull.len() < 3 {
            return;
        }
        if front {
            let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for &(x, y) in &hull {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
            if self.reaches_circle((x0, y0, x1, y1), z) {
                return;
            }
        }
        if !self.blaze.burning.is_empty()
            && self
                .blaze
                .burning
                .iter()
                .any(|f| f.x >= b.x && f.x < b.x + b.w && f.y >= b.y && f.y < b.y + b.h)
        {
            return;
        }
        self.roof_shade.borrow_mut().push(hull);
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
        // (sprite, under a roof, the player's own)
        let mut casters: Vec<([u32; 10], bool, bool)> = vec![];
        let mut scratch = Canvas::default();
        for s in s0..=s1 {
            for d in d0..=d1 {
                if (s + d) & 1 != 0 {
                    continue;
                }
                let (x, y) = ((s + d) / 2, (s - d) / 2);
                if !self.seen(x, y) {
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
                let lit = lights.len();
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
                if self.shut_in(x, y) {
                    lights.truncate(lit);
                }
                for sp in sprites_in(&scratch.cmd) {
                    casters.push((sp, roofed.is_some(), false));
                }
            }
        }
        // whoever is about
        for (n, e) in self.ents.iter().enumerate() {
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
                casters.push((sp, roofed, n == 0));
            }
        }
        // the player's lantern throws shadows too, from about knee high: of
        // whatever stands near, and of the player, long across the ground
        // from the side it hangs on
        let lamp = self.lantern_at(z).map(|(lx, ly)| {
            let lift = self.lantern_lift();
            (lx, ly + lift * z)
        });
        let mut shining = lights.clone();
        if let Some((lx, ly)) = lamp {
            shining.push((lx, ly - 12.0 * z, super::LANTERN_R * 0.9, 0));
        }
        let (sun, sunx, suny) = self.sun();
        let (dark, _) = self.view_light();
        let cloud = self.cloud();
        let indoors = self.player_indoors();
        for (sp, roofed, mine) in casters {
            let flags = sp[9];
            // ghosts cast none
            if flags & 2 != 0 {
                continue;
            }
            let (fx, fy) = (f32::from_bits(sp[6]), f32::from_bits(sp[7]));
            if !roofed && sun > 0.01 {
                c.shadow_sprite(&sp, sunx, suny, sun);
            }
            if mine {
                if let Some((gx, gy)) = lamp {
                    let (dx, dy) = (fx - gx, fy - gy);
                    let dist = (dx * dx + dy * dy).sqrt().max(0.01);
                    let k = if roofed || indoors {
                        0.4
                    } else {
                        (0.15 + dark * 0.7).min(0.5)
                    };
                    c.shadow_sprite(&sp, dx / dist * 1.3, dy / dist * 1.3, k);
                }
            }
            // the two nearest lights throw it away from themselves (the
            // player's own lantern aside, cast above)
            let lights_here = if mine && lamp.is_some() {
                &shining[..lights.len()]
            } else {
                &shining[..]
            };
            let mut near: Vec<(f32, f32, f32)> = lights_here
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
    /// (at night the night layer also cuts the dark away round them), haloed wide in
    /// fog and guttering in wind and rain; and a room dimmer than the street.
    pub(super) fn light_pools(
        &self,
        c: &mut Canvas,
        lights: &[Light],
        air: &[Light],
        z: f32,
        t: f32,
    ) {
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
        // out of doors at night the night layer cuts the dark away round
        // them, and the pools keep only their warmth; a room keeps its fires
        // lit at every hour
        let k = if indoors {
            base
        } else {
            base * (1.0 - 0.55 * night * night)
        } * if self.below() {
            // (no glowing air under the ground: see `night_layer`)
            0.35
        } else {
            1.0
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
        // (on the ground and what stands on it: the roofs above aside)
        let roofs = self.roof_shade.borrow();
        let pool = |c: &mut Canvas, n: usize, &(lx, ly, r, col): &Light| {
            if lx < -r * z || lx > self.w + r * z || ly < -r * z || ly > self.h + r * z {
                return;
            }
            let fl = 1.0
                + (t * 9.0 + n as f32 * 1.7).sin() * 0.04 * gust
                + (t * 23.0 + n as f32 * 4.1).sin() * 0.03 * gust;
            c.alpha(k);
            c.glow(lx, ly + 8.0 * z, r * z * 0.55 * fl * wide, col);
        };
        // (by day the pools are faint, and not worth a layer of their own)
        let layer = !roofs.is_empty() && (indoors || night > 0.15) && self.unroofed_begin(c);
        for (n, l) in lights.iter().enumerate() {
            pool(c, n, l);
        }
        c.alpha(1.0);
        if layer {
            self.unroofed_end(c, &roofs);
        }
        // (what is up in the air lights the roofs under it as well)
        for (n, l) in air.iter().enumerate() {
            pool(c, lights.len() + n, l);
        }
        c.alpha(1.0);
    }
}

/// Kinds of smoke: a fire's (wood smoke, grey and rising), a forge's
/// (coal smoke, darker and heavier), a torch's (a thin wisp).
pub(super) const SMOKE_FIRE: u8 = 0;
pub(super) const SMOKE_FORGE: u8 = 1;
pub(super) const SMOKE_TORCH: u8 = 2;

impl Game {
    /// A fire drawn at tile (x, y) smokes from screen sx, sy: noted, to be
    /// drawn over everything once the frame's things are down. Fires under a
    /// roof smoke up their chimneys instead.
    pub(super) fn smoke_from(&self, x: i32, y: i32, sx: f32, sy: f32, size: f32, kind: u8) {
        if self.map.building_at(x, y).is_some() {
            return;
        }
        self.smoke.borrow_mut().push((sx, sy, size, kind));
    }

    /// The wind the smoke goes with: (sideways drift per unit of rise, how
    /// high it climbs before it spreads, how thick it hangs). Still air lets
    /// it stand in a tall column; rain beats it down so it hangs low and
    /// thick; a storm tears it away sideways; fog swallows it.
    fn smoke_air(&self) -> (f32, f32, f32) {
        let (w, k) = self.weather();
        // the breeze veers slowly through the day
        let veer = (self.time * 0.013).sin();
        let (drift, rise, thick) = match w {
            Weather::Clear => (0.25 + veer * 0.2, 1.0, 1.0),
            Weather::Snow => (0.45 + veer * 0.2, 0.8, 1.05),
            Weather::Rain => (0.6 + veer * 0.15, 0.55, 1.3),
            Weather::Storm => (1.6 + veer * 0.2, 0.4, 1.1),
            Weather::Fog => (0.1, 0.65, 0.8),
        };
        // weather comes and goes: blend from the still air by its strength
        (
            (0.25 + veer * 0.2) * (1.0 - k) + drift * k,
            1.0 - (1.0 - rise) * k,
            1.0 + (thick - 1.0) * k,
        )
    }

    /// The smoke of every fire noted this frame: puffs born dark at the
    /// flame, rising, swelling, drifting with the wind and paling as they
    /// thin away. Each source keeps its own beat, so no two fires puff
    /// together.
    pub(super) fn draw_smoke(&self, c: &mut Canvas, z: f32, t: f32) {
        let src = std::mem::take(&mut *self.smoke.borrow_mut());
        if src.is_empty() {
            return;
        }
        let (drift, rise, thick) = self.smoke_air();
        c.outline(0, 0.0);
        for &(sx, sy, size, kind) in src.iter() {
            if sx < -200.0 || sx > self.w + 200.0 || sy < -50.0 || sy > self.h + 300.0 {
                continue;
            }
            let (puffs, height, rate, dark, pale, a0) = match kind {
                SMOKE_FORGE => (12, 130.0, 0.24, 0x24201cffu32, 0x8a847cffu32, 0.8),
                SMOKE_TORCH => (5, 44.0, 0.5, 0x3a3430ff, 0xa8a298ff, 0.5),
                _ => (11, 115.0, 0.28, 0x3a3630ff, 0xb4aea4ff, 0.72),
            };
            // a source's own beat, from where it stands
            let seed = (sx * 0.013 + sy * 0.029).fract().abs() * 7.0;
            let h = height * size * rise * z;
            for k in 0..puffs {
                let ph = (t * rate + k as f32 / puffs as f32 + seed).fract();
                let up = ph * h;
                // wobble as it climbs, then lean with the wind
                let wob =
                    (t * 1.3 + k as f32 * 2.1 + seed * 3.0).sin() * (2.0 + ph * 6.0) * z * size;
                let x = sx + wob + drift * up * (0.4 + ph);
                let y = sy - up;
                let r = (3.5 + ph * 15.0 * (2.0 - rise)) * z * size.max(0.3);
                let a = a0 * thick * (1.0 - ph).powf(1.1) * (0.35 + ph * 12.0).min(1.0);
                // a soft puff: as dense at its heart as the old hard disc,
                // thinning to nothing at its rim
                let col = crate::render::mix(dark, pale, ph.powf(0.6));
                c.haze(x, y, r * 1.35, r * 1.1, with_a(col, (a * 1.25).min(0.9)));
            }
        }
        c.outline(INK, self.pix.max(z));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_roofed_room_keeps_its_candles_to_itself() {
        let mut g = Game::new(1997);
        g.create("Wick", false, 0, "warrior", [0, 0, 0]);
        let b = g
            .map
            .buildings
            .iter()
            .position(|b| b.thin() && b.w >= 4 && b.h >= 4 && b.part_of.is_none())
            .unwrap();
        let (x, y) = (g.map.buildings[b].x + 1, g.map.buildings[b].y + 1);
        // out in the street: what burns in there is shut in under the roof
        g.ents[0].x = (g.map.buildings[b].x - 3) as f32;
        g.ents[0].y = (g.map.buildings[b].y - 3) as f32;
        assert!(g.shut_in(x, y));
        // in the room: it lights the room
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        assert!(!g.shut_in(x, y));
        // and nothing out of doors is ever shut in
        assert!(
            !g.shut_in(g.map.start.0, g.map.start.1)
                || g.map.building_at(g.map.start.0, g.map.start.1).is_some()
        );
    }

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
        // (frame 3 of a grid of 64-wide frames: at x 192)
        assert_eq!((s[0][0], s[0][1], s[0][9]), (7, 192, 1));
        assert_eq!(f32::from_bits(s[1][8]), 2.0);
    }
}

#[cfg(test)]
mod pool_tests {
    use super::super::pool_bands;

    #[test]
    fn a_pool_has_no_hard_rim_and_keeps_its_heart() {
        for (n, keep) in [(12, 0.2), (5, 0.32), (6, 0.8)] {
            let b = pool_bands(n, keep);
            assert_eq!(b.len(), n);
            // the first band, at the rim, barely thins the dark
            assert!(b[0] < 0.03, "{n} {keep}: {b:?}");
            // and all of them together leave the heart at about `keep`
            let left: f32 = b.iter().map(|a| 1.0 - a).product();
            assert!((left - keep).abs() < 0.03, "{n} {keep}: {left}");
            assert!(b.iter().all(|&a| (0.0..1.0).contains(&a)));
        }
    }
}

#[cfg(test)]
mod shade_tests {
    use super::super::night_shade;

    /// Laid over a colour, the one fill gives what the two did.
    #[test]
    fn the_night_as_one_fill_is_the_colour_then_the_dark() {
        let over = |dst: [f32; 3], c: u32, a: f32| {
            let ch = |s: u32| ((c >> s) & 255) as f32;
            [
                dst[0] * (1.0 - a) + ch(24) * a,
                dst[1] * (1.0 - a) + ch(16) * a,
                dst[2] * (1.0 - a) + ch(8) * a,
            ]
        };
        for (tint, ta, deep) in [(0x6a0c18ffu32, 0.72, 0.6), (0x0a1230ff, 0.18, 0.84)] {
            for dst in [[200.0, 180.0, 150.0], [20.0, 30.0, 40.0]] {
                let two = over(over(dst, tint, ta), 0x03040bff, deep);
                let f = night_shade(tint, ta, deep);
                let one = over(dst, f, (f & 255) as f32 / 255.0);
                for k in 0..3 {
                    assert!((two[k] - one[k]).abs() < 1.5, "{two:?} {one:?}");
                }
            }
        }
    }
}

#[cfg(test)]
mod window_tests {
    use crate::game::Game;
    use crate::sim::DAY;

    #[test]
    fn the_windows_go_dark_one_by_one_as_the_night_wears_on() {
        let mut g = Game::new(1997);
        g.create("Owl", false, 0, "warrior", [0, 0, 0]);
        let day = (g.time / DAY).floor() + 1.0;
        let share = |g: &mut Game, h: f32| {
            g.time = (day + h) * DAY;
            let mut n = 0;
            for x in 0..60 {
                for y in 0..60 {
                    n += g.window_lit(x, y, (x + y) as usize % 3, 0.75) as i32;
                }
            }
            n as f32 / 3600.0
        };
        assert_eq!(share(&mut g, 0.3), 0.0, "none by day");
        let evening = share(&mut g, 0.7);
        let deep = share(&mut g, 0.86);
        let early = share(&mut g, 0.92);
        assert!((evening - 0.75).abs() < 0.05, "evening {evening}");
        assert!((deep - 0.24).abs() < 0.05, "deep {deep}");
        assert!(early > deep + 0.08, "early risers {early} vs {deep}");
        // and the ones lit in the deep of the night were lit all evening
        g.time = (day + 0.86) * DAY;
        let late: Vec<(i32, i32)> = (0..60)
            .flat_map(|x| (0..60).map(move |y| (x, y)))
            .filter(|&(x, y)| g.window_lit(x, y, 0, 0.75))
            .collect();
        g.time = (day + 0.7) * DAY;
        assert!(late.iter().all(|&(x, y)| g.window_lit(x, y, 0, 0.75)));
    }
}

#[cfg(test)]
mod watch_tests {
    use crate::data::V_GUARD;
    use crate::game::{Game, EK};
    use crate::sim::DAY;

    #[test]
    fn the_watch_carries_a_lantern_after_dark() {
        let mut g = Game::new(1997);
        g.create("Bell", false, 0, "warrior", [0, 0, 0]);
        let i = (0..g.ents.len())
            .find(|&i| matches!(g.ents[i].k, EK::Npc(V_GUARD)))
            .expect("a guard");
        let day = (g.time / DAY).floor() + 1.0;
        g.time = (day + 0.3) * DAY;
        assert!(!g.look_for_ent(&g.ents[i]).unwrap().lantern, "by day");
        g.time = (day + 0.72) * DAY;
        assert!(g.look_for_ent(&g.ents[i]).unwrap().lantern, "by night");
    }
}
