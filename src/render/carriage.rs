//! Drawing the steam carriages (`game/carriage.rs`) and the Proving Ground
//! (`world/course.rs`).
//!
//! A carriage is its baked figure (`bake/carriage.rs`) in the heading
//! nearest its own, its wheels' spokes a half step round as they turn: the
//! whole of it, then whoever drives (the top half of their figure, sat on
//! the bench; on the traction engine they stand on the footplate), then
//! the parts of it nearer the eye than the driver laid over them. Under it
//! its shadow, apart from it when it is in the air; at night its lamps lit.
//! The atlas of each model is baked a slice at a time, a few headings first
//! and the rest after, the first time one is near the player.
//!
//! The course's kickers are timber, planked across with an iron-shod lip;
//! its bank is rammed earth with a kerb of red and cream blocks round its
//! rim and a stone face below. The skid pad shines wet, the mud lies in
//! puddles, and the wheels leave their marks.
use super::*;
use crate::bake::carriage as bc;
use crate::game::carriage::{Car, Mark};
use crate::world::course::{Bank, Kicker, SURF_MUD, SURF_WET};

/// The carriages' atlases, a model each, baked a slice at a time.
#[derive(Default)]
pub struct CarSprites {
    pub id: [Option<u32>; bc::MODELS],
    atlas: [Option<bake::Atlas>; bc::MODELS],
    /// how far through the bake order each is, frame by frame
    next: [usize; bc::MODELS],
    /// the headings the host has (a bit each)
    pub shown: [u32; bc::MODELS],
    pub cells: [Vec<bake::Cell>; bc::MODELS],
}

fn hash2(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ s;
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

/// screen pixels (at zoom 1) a height of `t` tiles stands up in a baked figure
fn up_px(t: f32) -> f32 {
    t * bake::K * 0.8 / bake::ASPECT
}

impl Game {
    // ------------------------------------------------------------ baking

    /// Is there a carriage about whose atlas is not baked yet? (About: as
    /// near as `bake_cars` bakes them, or a carriage across the city still
    /// unbaked would keep asking for a bake that never comes.)
    pub fn near_cars(&self) -> bool {
        if self.garage.cars.is_empty() {
            return false;
        }
        let (tx, ty) = self.ents[0].tile();
        if self.map.realm(tx, ty) != crate::world::R_VELA {
            return false;
        }
        let total = bc::HEADINGS * bc::PHASES;
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        self.garage.cars.iter().any(|c| {
            (c.x - px).abs() < 50.0
                && (c.y - py).abs() < 50.0
                && c.lost.is_none()
                && self.sprites.cars.next[c.model] < total
        })
    }

    /// Bake the carriages' atlases a slice at a time, for up to `ms`
    /// milliseconds (at least one frame of one, if any is wanted). Returns
    /// the frames left to bake of those wanted.
    pub fn bake_cars(&mut self, ms: f64) -> u32 {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let mut want = [false; bc::MODELS];
        for c in self.garage.cars.iter() {
            if (c.x - px).abs() < 50.0 && (c.y - py).abs() < 50.0 && c.lost.is_none() {
                want[c.model] = true;
            }
        }
        let order = bc::bake_order();
        let total = bc::HEADINGS * bc::PHASES;
        let t0 = crate::now_ms();
        let mut left = 0u32;
        let mut first = true;
        for m in 0..bc::MODELS {
            if !want[m] || self.sprites.cars.next[m] >= total {
                continue;
            }
            loop {
                if !first && crate::now_ms() - t0 > ms {
                    break;
                }
                first = false;
                let k = self.sprites.cars.next[m];
                if k >= total {
                    break;
                }
                let atlas = self.sprites.cars.atlas[m].get_or_insert_with(bc::new_car_atlas);
                let h = order[k / bc::PHASES];
                bc::bake_car_frame(m, atlas, h, k % bc::PHASES);
                self.sprites.cars.next[m] = k + 1;
                let done = k + 1;
                // a few headings round are enough to show it: handed over
                // as they stand, the rest after
                if done == 8 * bc::PHASES {
                    let a = self.sprites.cars.atlas[m].as_ref().unwrap();
                    let copy = bake::Atlas {
                        w: a.w,
                        h: a.h,
                        fw: a.fw,
                        fh: a.fh,
                        rgba: a.rgba.clone(),
                    };
                    let id = *self.sprites.cars.id[m].get_or_insert_with(|| {
                        let id = self.sprites.next;
                        self.sprites.next += 1;
                        id
                    });
                    self.sprites.cars.shown[m] = order[..8].iter().fold(0, |b, &h| b | 1 << h);
                    self.sprites.pending.push_back((id, copy));
                } else if done == total {
                    let a = self.sprites.cars.atlas[m].take().unwrap();
                    let (packed, cells) = bake::pack(a);
                    let id = *self.sprites.cars.id[m].get_or_insert_with(|| {
                        let id = self.sprites.next;
                        self.sprites.next += 1;
                        id
                    });
                    self.sprites.cars.cells[m] = cells;
                    self.sprites.cars.shown[m] = u32::MAX;
                    self.sprites.pending.push_back((id, packed));
                    break;
                }
            }
            left += (total - self.sprites.cars.next[m]) as u32;
        }
        left
    }

    /// Where frame `f` of model `m` lies in its atlas, as `sprite_src` takes it.
    fn car_cell(&self, m: usize, f: usize) -> Option<(u32, u32, usize, usize, f32, f32)> {
        let (ax, ay) = bc::CAR_ANCHOR;
        let cells = &self.sprites.cars.cells[m];
        if cells.is_empty() {
            return Some((
                ((f % bake::COLS) * bc::CAR_FW) as u32,
                ((f / bake::COLS) * bc::CAR_FH) as u32,
                bc::CAR_FW,
                bc::CAR_FH,
                ax,
                ay,
            ));
        }
        let c = cells.get(f)?;
        if c.w == 0 {
            return None;
        }
        Some((
            c.sx as u32,
            c.sy as u32,
            c.w as usize,
            c.h as usize,
            ax - c.ox as f32,
            ay - c.oy as f32,
        ))
    }

    // ------------------------------------------------------------ a carriage

    /// The carriages standing or driving on row `s`.
    pub(super) fn cars_row(
        &self,
        c: &mut Canvas,
        s: i32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        for car in self.garage.cars.iter() {
            if car.lost.is_some() || (car.x + car.y).round() as i32 != s {
                continue;
            }
            if !self.seen(car.x.round() as i32, car.y.round() as i32) {
                continue;
            }
            let driver = (Some(car.id) == self.pl.driving).then(|| &self.ents[0]);
            self.car(c, car, driver, z, t, lights);
        }
    }

    /// One carriage, and whoever drives it.
    fn car(
        &self,
        c: &mut Canvas,
        car: &Car,
        driver: Option<&Ent>,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let (sx, sy) = self.scr_h(car.x, car.y, car.z);
        if sx < -160.0 || sx > self.w + 160.0 || sy < -200.0 || sy > self.h + 120.0 {
            return;
        }
        let s = car.spec();
        // its shadow on the ground under it, apart from it in the air
        let g = self.car_ground(car.x, car.y);
        let lift = (car.z - g).max(0.0);
        let k = (1.0 - lift * 0.25).clamp(0.3, 1.0);
        c.outline(0, 0.0);
        c.fill(with_a(0x000000ff, 0.32 * k));
        let pts: Vec<(f32, f32)> = [
            (s.hl, -s.hw),
            (s.hl * 1.06, 0.0),
            (s.hl, s.hw),
            (-s.hl, s.hw),
            (-s.hl * 1.04, 0.0),
            (-s.hl, -s.hw),
        ]
        .iter()
        .map(|&(u, v)| {
            let (x, y) = car.point(u * 0.95, v * 1.05);
            self.scr_h(x, y, g)
        })
        .collect();
        c.poly(&pts);
        let Some(id) = self.sprites.cars.id[car.model] else {
            // not baked yet: the driver at least
            if let Some(e) = driver {
                self.draw_sprite_cut(c, e, sx, sy, z, 0.0);
            }
            return;
        };
        // the heading baked nearest its own
        let want = bc::nearest_heading(car.th);
        let shown = self.sprites.cars.shown[car.model];
        let h = (0..bc::HEADINGS / 2 + 1)
            .flat_map(|d| {
                [
                    (want + d) % bc::HEADINGS,
                    (want + bc::HEADINGS - d) % bc::HEADINGS,
                ]
            })
            .find(|&h| shown & (1 << h) != 0)
            .unwrap_or(0);
        // the spokes: a half step round as it rolls
        let step = if car.model == bc::TRACTION {
            std::f32::consts::PI / 10.0
        } else {
            std::f32::consts::PI / 8.0
        };
        let ph = (car.roll / step).floor().rem_euclid(2.0) as usize;
        // a little up and down as it goes over the setts, and its lean
        let rumble = if car.speed() > 0.5 && lift < 0.05 {
            ((t * 23.0 + car.id as f32).sin() * 0.5 + 0.5) * z * 0.6
        } else {
            0.0
        };
        let (x0, y0) = (sx, sy - rumble);
        if let Some((cx, cy, w, hh, ax, ay)) = self.car_cell(car.model, bc::frame(h, ph, false)) {
            c.sprite_src(id, cx, cy, w, hh, ax, ay, x0, y0, z, 0);
        }
        if let Some(e) = driver {
            let (u, up, seated) = bc::driver_seat(car.model);
            let (dx, dy) = car.point(u, 0.0);
            let (ex, ey) = self.scr_h(dx, dy, car.z);
            let seat = up_px(up) * z;
            if seated {
                // sat on the bench: the figure's hips on it, its legs hidden
                let hips = up_px(0.92 * 1.25 / 1.8) * z;
                self.draw_sprite_cut(c, e, ex, ey - rumble - seat + hips, z, hips / z);
            } else {
                self.draw_sprite_cut(c, e, ex, ey - rumble - seat, z, 0.0);
            }
        }
        if let Some((cx, cy, w, hh, ax, ay)) = self.car_cell(car.model, bc::frame(h, ph, true)) {
            c.sprite_src(id, cx, cy, w, hh, ax, ay, x0, y0, z, 0);
        }
        // its lamps lit at night when it is driven or under way (one left
        // standing has them out), and the fire glowing at the firebox door
        let running = !car.asleep || self.pl.driving == Some(car.id);
        if self.lamps_lit() && running {
            for (u, v, up) in bc::lamps(car.model) {
                let (lx, ly) = car.point(u, v);
                let (lsx, lsy) = self.scr_h(lx, ly, car.z);
                let lsy = lsy - up_px(up) * z - rumble;
                c.alpha(0.55);
                c.glow(lsx, lsy, 9.0 * z, 0xffe0a0ff);
                c.alpha(1.0);
                c.fill(0xfff4c8ff);
                c.ell(lsx, lsy, 1.6 * z, 1.6 * z);
            }
            // the lamps throw their light on the road ahead: a spill about
            // the nose, and a beam fanning out along the road, brightest
            // near and dying away ahead (cut out of the night in bands)
            let (ax, ay) = car.point(car.spec().hl + 0.8, 0.0);
            let (asx, asy) = self.scr_h(ax, ay, car.z);
            lights.push((asx, asy, 38.0, 0xffd890ff));
            if !car.air && car.lost.is_none() {
                let front = car.spec().hl + 0.1;
                let (reach, spread) = (7.5, 0.36);
                let n = 8;
                let cuts = crate::render::pool_bands(n, 0.3);
                let mut bands = vec![];
                for (k, &a) in cuts.iter().enumerate() {
                    let d = reach * (1.0 - k as f32 / n as f32);
                    // from the two lamps out to an arc `d` ahead
                    let mut poly = vec![];
                    for (u, v) in [(front, 0.55), (front, -0.55)] {
                        let (wx, wy) = car.point(u, v);
                        poly.push(self.scr_h(wx, wy, car.z));
                    }
                    // (round the rim from the second lamp's side to the
                    // first's, so the fan's outline never crosses itself)
                    for i in 0..=6 {
                        let t = spread - 2.0 * spread * i as f32 / 6.0;
                        let (wx, wy) = car.point(front + d * t.cos(), -d * t.sin());
                        poly.push(self.scr_h(wx, wy, car.z));
                    }
                    bands.push((poly, a));
                }
                self.beams.borrow_mut().push((bands, 0xffd8a0ff));
            }
            // and a red lamp at the tail
            let (rx, ry) = car.point(-car.spec().hl, 0.0);
            let (rsx, rsy) = self.scr_h(rx, ry, car.z);
            let rsy = rsy - up_px(0.5) * z - rumble;
            c.alpha(0.5);
            c.glow(rsx, rsy, 7.0 * z, 0xff3020ff);
            c.alpha(1.0);
            c.fill(0xff5a40ff);
            c.ell(rsx, rsy, 1.2 * z, 1.2 * z);
            lights.push((rsx, rsy + 6.0 * z, 16.0, 0xff4030ff));
            let back = if car.model == bc::TRACTION {
                -0.4
            } else {
                -1.0
            };
            let (fx, fy) = car.point(back, 0.0);
            let (fsx, fsy) = self.scr_h(fx, fy, car.z);
            let fl = 0.8 + (t * 11.0 + car.id as f32).sin() * 0.2;
            lights.push((fsx, fsy - 6.0 * z, 28.0 * fl, 0xff7a30ff));
        }
    }

    /// Draw the figure of `e` with its feet at (sx, sy), cut off `cut`
    /// atlas pixels above its feet (0: whole). False if it has none baked.
    fn draw_sprite_cut(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, z: f32, cut: f32) -> bool {
        let Some(look) = self.look_for_ent(e) else {
            return false;
        };
        let Some(info) = self.sprites.ids.get(&look.key()) else {
            return false;
        };
        let ph = (self.clock * 0.6).fract();
        let (frame, flip) = bake::frame_index(&look, bake::Anim::Idle, ph, e.anim.vdir);
        let frame = ready_frame(info, &look, frame);
        let Some((cx, cy, w, h, ax, ay)) = info.cell(frame) else {
            return false;
        };
        let h = if cut > 0.0 {
            ((ay - cut).floor().max(0.0) as usize).min(h)
        } else {
            h
        };
        if h == 0 {
            return true;
        }
        c.outline(0, 0.0);
        c.sprite_src(info.id, cx, cy, w, h, ax, ay, sx, sy, z, flip as u32);
        true
    }

    // ------------------------------------------------------------ the course

    /// A kicker, or the bank, whose tile this is first in drawing order:
    /// drawn whole here, so whatever is on it comes after.
    pub(super) fn kicker_tile(&self, c: &mut Canvas, x: i32, y: i32, z: f32) {
        let plan = &self.map.course;
        for (k, &(ax, ay)) in plan.anchors.iter().enumerate() {
            if (ax, ay) != (x, y) {
                continue;
            }
            if k < plan.kickers.len() {
                self.draw_kicker(c, &plan.kickers[k], z);
            } else if let Some(b) = &plan.bank {
                self.draw_bank(c, b, z);
            }
        }
    }

    fn draw_kicker(&self, c: &mut Canvas, k: &Kicker, z: f32) {
        let (tx, ty) = (k.at.0.round() as i32, k.at.1.round() as i32);
        let base = self.map.surface(tx, ty);
        let pt = |u: f32, v: f32, h: f32| {
            let (x, y) = k.point(u, v);
            self.scr_h(x, y, base + h)
        };
        let hgt = |u: f32| {
            let (x, y) = k.point(u, 0.0);
            k.height(x, y).unwrap_or(0.0)
        };
        let n = 8;
        let us: Vec<f32> = (0..=n).map(|i| k.len * i as f32 / n as f32).collect();
        let timber = 0x7a5838ffu32;
        let ink = self.pix.max(z);
        // the side turned to the eye
        let perp = (-k.dir.1, k.dir.0);
        let side = if perp.0 + perp.1 > 0.0 { 1.0 } else { -1.0 };
        let v = side * k.half;
        let mut face: Vec<(f32, f32)> = us.iter().map(|&u| pt(u, v, hgt(u))).collect();
        face.extend(us.iter().rev().map(|&u| pt(u, v, 0.0)));
        c.outline(INK, ink);
        c.fill(shade(timber, 0.62));
        c.poly(&face);
        // its lip, if that faces the eye
        if k.dir.0 + k.dir.1 > 0.0 {
            c.fill(shade(timber, 0.5));
            c.poly(&[
                pt(k.len, -k.half, 0.0),
                pt(k.len, k.half, 0.0),
                pt(k.len, k.half, k.h),
                pt(k.len, -k.half, k.h),
            ]);
        }
        // the planked top, lighter towards the lip as it faces up the sky
        for i in 0..n {
            let (u0, u1) = (us[i], us[i + 1]);
            let f = 0.86 + 0.14 * (i as f32 / n as f32);
            c.outline(0, 0.0);
            c.fill(shade(timber, f));
            c.poly(&[
                pt(u0, -k.half, hgt(u0)),
                pt(u1, -k.half, hgt(u1)),
                pt(u1, k.half, hgt(u1)),
                pt(u0, k.half, hgt(u0)),
            ]);
        }
        // the seams between the planks
        c.stroke(shade(timber, 0.55), ink * 0.8);
        let mut u = 0.3;
        while u < k.len {
            let (a, b) = (pt(u, -k.half, hgt(u)), pt(u, k.half, hgt(u)));
            c.line(a.0, a.1, b.0, b.1);
            u += 0.3;
        }
        // its outline, and the iron on its lip
        c.outline(INK, ink);
        c.stroke(INK, ink);
        let rim: Vec<(f32, f32)> = vec![
            pt(0.0, -k.half, 0.0),
            pt(k.len, -k.half, k.h),
            pt(k.len, k.half, k.h),
            pt(0.0, k.half, 0.0),
        ];
        c.poly_s(&rim);
        c.stroke(0x3a3a40ff, 2.2 * ink);
        let (a, b) = (pt(k.len, -k.half, k.h), pt(k.len, k.half, k.h));
        c.line(a.0, a.1, b.0, b.1);
        c.stroke(0x8a8a90ff, ink);
        c.line(a.0, a.1 - ink, b.0, b.1 - ink);
        // two chevrons painted on it, pointing the way to take it
        c.outline(0, 0.0);
        for j in 0..2 {
            let u = k.len * (0.35 + 0.3 * j as f32);
            let tip = pt(u + 0.25, 0.0, hgt(u + 0.25));
            let l = pt(u, -k.half * 0.5, hgt(u));
            let r = pt(u, k.half * 0.5, hgt(u));
            c.stroke(0xe8dcc0ff, 1.6 * ink);
            c.line(l.0, l.1, tip.0, tip.1);
            c.line(tip.0, tip.1, r.0, r.1);
        }
    }

    fn draw_bank(&self, c: &mut Canvas, b: &Bank, z: f32) {
        let base = self.map.surface(b.c.0.round() as i32, b.c.1.round() as i32);
        let pt = |r: f32, a: f32, h: f32| {
            let (x, y) = b.point(r, a);
            self.scr_h(x, y, base + h)
        };
        let hgt = |r: f32| {
            let (x, y) = b.point(r, (b.a0 + b.a1) * 0.5);
            b.height(x, y).unwrap_or(0.0)
        };
        let na = 16;
        let nr = 5;
        let ink = self.pix.max(z);
        let earth = 0x8a6c4cffu32;
        let stone = 0x6e6458ffu32;
        let ang = |i: usize| b.a0 + (b.a1 - b.a0) * i as f32 / na as f32;
        let rad = |j: usize| b.r0 + (b.r1 - b.r0) * j as f32 / nr as f32;
        // the stone face below its rim, turned to the eye
        c.outline(INK, ink);
        for i in 0..na {
            let (a0, a1) = (ang(i), ang(i + 1));
            let am = (a0 + a1) * 0.5;
            let (nx, ny) = (am.cos(), am.sin());
            if nx + ny <= 0.0 {
                continue;
            }
            c.fill(shade(stone, 0.66 + 0.09 * (nx - ny)));
            c.poly(&[
                pt(b.r1, a0, 0.0),
                pt(b.r1, a1, 0.0),
                pt(b.r1, a1, b.h),
                pt(b.r1, a0, b.h),
            ]);
        }
        // the rammed earth, banked up towards its rim: steeper, darker
        c.outline(0, 0.0);
        for j in 0..nr {
            let (r0, r1) = (rad(j), rad(j + 1));
            let (h0, h1) = (hgt(r0 + 0.001), hgt(r1 - 0.001));
            let slope = (h1 - h0) / (r1 - r0);
            for i in 0..na {
                let (a0, a1) = (ang(i), ang(i + 1));
                let am = (a0 + a1) * 0.5;
                // lit from the north-west: the slope faces in, towards the
                // middle, so the light falls on the far side of the turn
                let face = -(am.cos() + am.sin()) * 0.7;
                let f = 0.9 + slope * 0.12 * face - slope * 0.05;
                let jit = ((i * 7 + j * 3) % 5) as f32 * 0.012;
                c.fill(shade(earth, (f + jit).clamp(0.6, 1.15)));
                c.poly(&[
                    pt(r0, a0, h0),
                    pt(r1, a0, h1),
                    pt(r1, a1, h1),
                    pt(r0, a1, h0),
                ]);
            }
        }
        // ruts worn round it
        c.stroke(with_a(shade(earth, 0.7), 0.7), ink);
        for rr in [b.r0 + (b.r1 - b.r0) * 0.45, b.r0 + (b.r1 - b.r0) * 0.62] {
            let h = hgt(rr);
            for i in 0..na {
                let (p0, p1) = (pt(rr, ang(i), h), pt(rr, ang(i + 1), h));
                c.line(p0.0, p0.1, p1.0, p1.1);
            }
        }
        // the kerb round its rim, red and cream
        for i in 0..na {
            let (p0, p1) = (pt(b.r1, ang(i), b.h), pt(b.r1, ang(i + 1), b.h));
            c.stroke(INK, 4.0 * ink);
            c.line(p0.0, p0.1, p1.0, p1.1);
            c.stroke(if i % 2 == 0 { 0xb02a20ff } else { 0xe8dcc0ff }, 2.4 * ink);
            c.line(p0.0, p0.1 - ink * 0.5, p1.0, p1.1 - ink * 0.5);
        }
    }

    /// The course's wet setts and mud, and every carriage's marks on the
    /// ground: drawn with the ground, under everything standing.
    pub(super) fn course_ground(&self, c: &mut Canvas, z: f32, t: f32) {
        let plan = &self.map.course;
        if plan.parts.is_empty() && self.garage.marks.is_empty() {
            return;
        }
        let ink = self.pix.max(z);
        c.outline(0, 0.0);
        for &(x0, y0, x1, y1, k) in &plan.patches {
            for y in y0..y1 {
                for x in x0..x1 {
                    if !self.seen(x, y) {
                        continue;
                    }
                    let (sx, sy) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
                    if sx < -60.0 || sx > self.w + 60.0 || sy < -40.0 || sy > self.h + 40.0 {
                        continue;
                    }
                    let hsh = |s: u32| hash2(x, y, s);
                    if k == SURF_WET {
                        // a sheen of water over the oiled setts, and the sky in it
                        c.fill(with_a(0x5a7890ff, 0.32));
                        c.poly(&[
                            (sx, sy - 16.0 * z),
                            (sx + 32.0 * z, sy),
                            (sx, sy + 16.0 * z),
                            (sx - 32.0 * z, sy),
                        ]);
                        let sh = 0.3 + 0.2 * (t * 0.8 + hsh(3) * 6.0).sin();
                        c.stroke(with_a(0xd8e8f0ff, sh), ink);
                        let (ox, oy) = ((hsh(5) - 0.5) * 30.0 * z, (hsh(6) - 0.5) * 12.0 * z);
                        c.line(
                            sx + ox - 8.0 * z,
                            sy + oy + 4.0 * z,
                            sx + ox + 8.0 * z,
                            sy + oy - 4.0 * z,
                        );
                    } else if k == SURF_MUD {
                        // puddles in the churned mud, a glint in each
                        for j in 0..2 {
                            let (ox, oy) = (
                                (hsh(10 + j) - 0.5) * 36.0 * z,
                                (hsh(20 + j) - 0.5) * 16.0 * z,
                            );
                            let r = (6.0 + hsh(30 + j) * 8.0) * z;
                            c.fill(with_a(0x2a2018ff, 0.55));
                            c.ell(sx + ox, sy + oy, r, r * 0.5);
                            c.fill(with_a(0x5a6a70ff, 0.5));
                            c.ell(sx + ox - r * 0.2, sy + oy - r * 0.1, r * 0.5, r * 0.22);
                        }
                    }
                }
            }
        }
        // the marks the wheels left
        for m in self.garage.marks.iter() {
            let (tx, ty) = (m.b.0.round() as i32, m.b.1.round() as i32);
            if !self.seen(tx, ty) {
                continue;
            }
            self.mark(c, m, z);
        }
    }

    fn mark(&self, c: &mut Canvas, m: &Mark, z: f32) {
        let g = self.car_ground(m.b.0, m.b.1);
        let (a, b) = (self.scr_h(m.a.0, m.a.1, g), self.scr_h(m.b.0, m.b.1, g));
        if b.0 < -20.0 || b.0 > self.w + 20.0 || b.1 < -20.0 || b.1 > self.h + 20.0 {
            return;
        }
        let fade = (1.0 - m.t / 90.0).clamp(0.0, 1.0);
        // on the wet pad the wheels wipe the setts dry: a paler streak
        let (tx, ty) = (m.b.0.round() as i32, m.b.1.round() as i32);
        let wet = self.map.in_course(tx, ty) && self.map.course_surf(tx, ty) == SURF_WET;
        let col = if wet {
            0x8a98a0ff
        } else if m.rut {
            0x22180eff
        } else {
            0x100c0cff
        };
        c.stroke(
            with_a(col, (m.k * 0.95).min(0.8) * fade),
            3.2 * z.max(self.pix),
        );
        c.line(a.0, a.1, b.0, b.1);
    }
}
