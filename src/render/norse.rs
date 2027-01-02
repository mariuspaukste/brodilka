//! Hrimland (`world/norse.rs`): the longhouses' walls and roofs, fires and
//! steam, the look of its people, and the lights over it.
use super::*;

impl Game {
    /// The timbers of a longhouse on one tile of its wall, shields hung on
    /// every third; by a door, a lamp's light.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn longhouse_wall(
        &self,
        c: &mut Canvas,
        b: &Building,
        x: i32,
        y: i32,
        along_x: bool,
        door: bool,
        (fx, fy): (f32, f32),
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        if door {
            if self.lamps_lit() {
                lights.push((fx, fy - 24.0 * z, 80.0, 0xffa050ff));
            }
            return;
        }
        let Some(id) = self.sprites.props else {
            return;
        };
        let k = if along_x { x - b.x } else { y - b.y + 1 };
        let crook = b.style & 0x7f == WALL_CROOK;
        let k = match (b.style & 0x7f == WALL_RORBU, k % 3 == 1) {
            // (a witch's, `render/witches.rs`: a round window in every third)
            (_, window) if crook => {
                if window && self.lamps_lit() {
                    lights.push((fx, fy - 20.0 * z, 70.0, 0xffb860ff));
                }
                bake::P_WITCH + 11 + window as usize
            }
            // (a window in every third length of a red house)
            (true, window) => {
                if window && self.lamps_lit() {
                    lights.push((fx, fy - 20.0 * z, 70.0, 0xffb860ff));
                }
                bake::P_SKAR + 13 + window as usize
            }
            (_, shields) => bake::P_NORSE + if shields { 8 } else { 9 },
        };
        let (ax, ay) = bake::PROP_ANCHOR;
        c.outline(0, 0.0);
        c.sprite(
            id,
            k,
            bake::PROP_FW,
            bake::PROP_FH,
            ax,
            ay,
            fx,
            fy,
            z,
            along_x as u32,
        );
        // a fever in the house (`game/halls.rs`): a red house's windows are
        // nailed up, and a longhouse, which has none, has the sign on it
        if !crook && self.shut_up(x, y) {
            let dir = if along_x { 1.0 } else { -1.0 };
            let f = |s: f32, h: f32| {
                let u = s - 0.5;
                (fx + dir * u * 32.0 * z, fy + u * 16.0 * z - h)
            };
            let at = if along_x { x - b.x } else { y - b.y + 1 };
            if b.style & 0x7f == WALL_RORBU && at % 3 == 1 {
                self.nailed_up(c, &f, (0.2, 0.8), (14.0 * z, 36.0 * z), z);
            } else if at % 3 != 1 && h2(x, y, 79) < 0.35 {
                self.fever_cross(c, &f, 0.5, 24.0 * z, z);
            }
        }
    }

    /// A longhouse's roof: turf from a steep ridge nearly to the ground,
    /// under snow the most of the year; at each gable the boards run on past
    /// the peak, crossed, with beasts' heads; smoke from the middle of it.
    pub(super) fn longhouse_roof(&self, c: &mut Canvas, b: &Building, z: f32) -> bool {
        let red = b.style & 0x7f == WALL_RORBU;
        if !red && b.style & 0x7f != WALL_LONGHOUSE {
            return false;
        }
        let ink = self.pix.max(z);
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32 - 3.0 * z;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h * z - eave - floor)
        };
        let snow = self.season_at(b.x, b.y) == Some(3);
        let (x0, x1) = (b.x as f32 - 0.75, (b.x + b.w - 1) as f32 + 0.75);
        let (y0, y1) = (b.y as f32 - 0.95, (b.y + b.h - 1) as f32 + 0.95);
        let ym = (y0 + y1) / 2.0;
        let rise = 46.0 * (b.h as f32 / 6.0).sqrt();
        // (the ridge bows, as a ship's keel does turned over)
        let top = |u: f32| rise - 5.0 * (2.0 * u - 1.0).powi(2);
        let pt = |back: bool, u: f32, f: f32| {
            let y = if back { y0 } else { y1 };
            sp(x0 + (x1 - x0) * u, y + (ym - y) * f, top(u) * f.powf(0.9))
        };
        let wood = if red { 0x9c3424ff } else { 0x5a3c24ff };
        let gable = |c: &mut Canvas, x: f32, light: f32, front: bool| {
            let (gy0, gy1) = (b.y as f32 - 0.5, (b.y + b.h - 1) as f32 + 0.5);
            let peak = top(0.0);
            c.outline(INK, ink);
            c.fill(shade(wood, light));
            c.poly(&[sp(x, gy0, 0.0), sp(x, ym, peak - 3.0), sp(x, gy1, 0.0)]);
            c.outline(0, 0.0);
            if front {
                // upright boards, and a small round light under the peak
                let n = 12;
                for i in 1..n {
                    let f = i as f32 / n as f32;
                    let y = gy0 + (gy1 - gy0) * f;
                    let h = (peak - 4.0) * (1.0 - (2.0 * f - 1.0).abs());
                    let (p, q) = (sp(x, y, 1.0), sp(x, y, h));
                    c.stroke(
                        shade(wood, light * if i % 2 == 0 { 0.66 } else { 1.25 }),
                        ink,
                    );
                    c.line(p.0, p.1, q.0, q.1);
                }
                let m = sp(x, ym, peak * 0.58);
                c.fill(0x1c120cff);
                c.ell(m.0, m.1, 4.4 * z, 5.6 * z);
                c.fill(if self.lamps_lit() {
                    0xffb858ff
                } else {
                    0x40342cff
                });
                c.ell(m.0, m.1, 3.0 * z, 4.2 * z);
            }
        };
        // the boards along the gable's edge, and the heads they end in
        let barge = |c: &mut Canvas, x: f32, light: f32| {
            let peak = top(0.0);
            for (y, s) in [(y0, 1.0f32), (y1, -1.0)] {
                let a = sp(x, y, 0.0);
                let q = sp(x, ym + s * 0.55, peak + 13.0);
                for (w, col) in [
                    (5.0, INK),
                    (3.2, shade(0x8a5c34ff, light)),
                    (1.0, shade(0xc89048ff, light)),
                ] {
                    c.stroke(col, w * ink);
                    c.line(a.0, a.1, q.0, q.1);
                }
                // the head: a jaw, a brow, a curl behind
                let d = if s > 0.0 { -1.0 } else { 1.0 };
                let at = |u: f32, v: f32| (q.0 + d * u * z, q.1 + v * z);
                c.outline(INK, ink);
                c.fill(shade(0xa8703cff, light));
                c.poly(&[
                    at(-3.0, 2.0),
                    at(-4.0, -4.0),
                    at(1.0, -6.5),
                    at(8.0, -3.5),
                    at(3.0, -1.5),
                    at(7.0, 1.5),
                    at(1.0, 2.5),
                ]);
                c.outline(0, 0.0);
                c.fill(0xf0d880ff);
                let e = at(0.5, -3.6);
                c.rect(e.0, e.1, ink.max(z * 1.4), ink.max(z * 1.4));
            }
        };
        gable(c, x0 + 0.2, 0.62, false);
        let (turf, dark) = if snow {
            (0xe2eaf4ff_u32, 0x9cb0c8ff_u32)
        } else {
            (0x5c7a3cff, 0x3c5228ff)
        };
        for (back, k) in [(true, 0.74f32), (false, 1.0)] {
            c.outline(0, 0.0);
            // one slope, whole: along the eave, and back by the bowed ridge
            let mut slope = vec![];
            for j in 0..=3 {
                slope.push(pt(back, 0.0, j as f32 / 3.0));
            }
            for i in 1..8 {
                slope.push(pt(back, i as f32 / 8.0, 1.0));
            }
            for j in 0..=3 {
                slope.push(pt(back, 1.0, 1.0 - j as f32 / 3.0));
            }
            c.fill(shade(turf, k));
            c.poly(&slope);
            // it lies thicker here and thinner there; low down, where some of
            // it has slid, the turf shows
            for i in 0..b.w * 3 {
                let (u, f) = (h2(b.x + i, b.y, 21), h2(b.x + i, b.y, 22));
                let (u, f) = (0.06 + u * 0.88, 0.1 + f * 0.75);
                let (p, q) = pt(back, u, f);
                let bare = snow && f < 0.34;
                let col = if bare {
                    shade(0x68744cff, k)
                } else {
                    shade(turf, k * 1.07)
                };
                let r = 7.0 + 9.0 * h2(b.x + i, b.y, 23);
                c.fill(with_a(col, if bare { 0.8 } else { 0.5 }));
                c.ell(p, q, r * z, r * 0.42 * z);
            }
            if back {
                continue;
            }
            // tufts and drifts; the cut edge of the sods, and what drips
            for i in 0..b.w * 5 {
                let (u, f) = (h2(b.x + i, b.y, 11), h2(b.x + i, b.y, 12) * 0.9);
                let (p, q) = pt(false, u, f);
                c.fill(with_a(dark, 0.55));
                c.ell(p, q, 5.0 * z, 1.4 * z);
            }
            let n = b.w * 3;
            for (w, col, dy) in [
                (6.0, 0x2c2018ff_u32, 1.5),
                (3.0, if snow { 0xf4f8ffff } else { 0x6c8c48ff }, -0.5),
            ] {
                c.stroke(col, w * ink);
                let (p, q) = (pt(false, 0.0, 0.0), pt(false, 1.0, 0.0));
                c.line(p.0, p.1 + dy * z, q.0, q.1 + dy * z);
            }
            if snow {
                c.stroke(0xc8e4f8d0, ink);
                for i in 0..n {
                    let (x, y) = pt(false, (i as f32 + 0.5) / n as f32, 0.0);
                    let l = 2.0 + 6.0 * h2(b.x + i, b.y, 13);
                    c.line(x, y + 2.0 * z, x, y + (2.0 + l) * z);
                }
            }
        }
        gable(c, x1 - 0.2, 0.95, true);
        // (a fisherman has white boards there, and no dragons)
        let edge = |c: &mut Canvas, x: f32, light: f32| {
            for y in [y0, y1] {
                let (a, q) = (sp(x, y, 0.0), sp(x, ym, top(0.0) + 1.0));
                for (w, col) in [(4.6, INK), (2.8, shade(0xf0ece0ff, light))] {
                    c.stroke(col, w * ink);
                    c.line(a.0, a.1, q.0, q.1);
                }
            }
        };
        if red {
            edge(c, x1, 1.0);
        } else {
            barge(c, x1, 1.0);
        }
        // the ridge
        for (w, col) in [
            (4.4f32, 0x3a2818ff_u32),
            (2.0, if snow { 0xffffffff } else { 0x7c9c50ff }),
        ] {
            c.stroke(col, w * ink);
            let mut p = sp(x0, ym, top(0.0));
            for i in 1..=8 {
                let u = i as f32 / 8.0;
                let q = sp(x0 + (x1 - x0) * u, ym, top(u) + 1.0);
                c.line(p.0, p.1, q.0, q.1);
                p = q;
            }
        }
        if red {
            edge(c, x0, 0.7);
        } else {
            barge(c, x0, 0.7);
        }
        // the smoke-hole, and the smoke going up from the fire below it
        let (hx, hy) = sp((x0 + x1) / 2.0, ym + 0.25, rise - 1.0);
        c.fill(0x1c1410ff);
        c.ell(hx, hy, 6.0 * z, 2.6 * z);
        for j in 0..6 {
            let u = (self.clock * 0.16 + j as f32 / 6.0 + h2(b.x, b.y, 3)).fract();
            let drift = (u * 5.0 + b.x as f32).sin() * 3.0 + u * 16.0;
            c.fill(with_a(0xd0d4dcff, 0.34 * (1.0 - u) * (u * 6.0).min(1.0)));
            c.ell(
                hx + drift * z,
                hy - u * 62.0 * z,
                (3.0 + u * 9.0) * z,
                (2.4 + u * 6.0) * z,
            );
        }
        true
    }

    /// The great howe: a hill that somebody made, a ring of stones about its
    /// foot, and in its side a door.
    pub(super) fn howe_roof(&self, c: &mut Canvas, b: &Building, z: f32) -> bool {
        if b.style & 0x7f != WALL_HOWE {
            return false;
        }
        let ink = self.pix.max(z);
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let snow = self.season_at(b.x, b.y) == Some(3);
        let (cx, cy) = (
            b.x as f32 + (b.w - 1) as f32 / 2.0,
            b.y as f32 + (b.h - 1) as f32 / 2.0,
        );
        let (mx, my) = self.to_screen(cx, cy);
        let r = b.w as f32 / 2.0 + 0.8;
        let (ax, _) = self.to_screen(cx + r, cy - r);
        // (a round of so many tiles, as wide on the screen as that)
        let wide = (ax - mx) / std::f32::consts::SQRT_2;
        let high = 118.0 * z;
        let (turf, dark) = if snow {
            (0xe6eef8ff_u32, 0x8ca4c4ff_u32)
        } else {
            (0x64824aff, 0x3c5230ff)
        };
        // (what is within is square, and the hill is round)
        let (c0, c1) = (
            (b.x as f32 - 0.5, b.y as f32 - 0.5),
            ((b.x + b.w) as f32 - 0.5, (b.y + b.h) as f32 - 0.5),
        );
        for (x, y, u, v) in [
            (c0.0, c0.1, 1.0f32, 1.0f32),
            (c1.0, c0.1, -1.0, 1.0),
            (c1.0, c1.1, -1.0, -1.0),
            (c0.0, c1.1, 1.0, -1.0),
        ] {
            let at = |x: f32, y: f32| {
                let (p, q) = self.to_screen(x, y);
                (p, q - floor)
            };
            self.pat(c, self.grass_tex(b.x, b.y), floor);
            c.poly(&[at(x, y), at(x + u * 3.2, y), at(x, y + v * 3.2)]);
        }
        // the stones at its foot, those behind first
        let stones = |c: &mut Canvas, front: bool| {
            for j in 0..34 {
                let a = j as f32 / 34.0 * std::f32::consts::TAU;
                if (a.sin() > 0.0) != front {
                    continue;
                }
                let (x, y) = (
                    mx + a.cos() * wide * 1.02,
                    my - floor + a.sin() * wide * 0.51,
                );
                let s = (6.0 + 3.0 * h2(j, b.x, 5)) * z;
                c.outline(INK, ink);
                c.fill(shade(0x787e88ff, 0.72 + 0.4 * h2(j, b.y, 6)));
                c.ell(x, y - s * 0.4, s, s * 0.8);
                c.outline(0, 0.0);
                if snow {
                    c.fill(0xf4f8ffff);
                    c.ell(x, y - s * 0.9, s * 0.8, s * 0.36);
                }
            }
        };
        stones(c, false);
        let n = 36;
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let k = (1.0 - t * t).sqrt().max(0.1);
            let y = my - floor - high * t;
            if i == 0 {
                c.outline(INK, ink);
            }
            // (darker low down, and where it turns from the light)
            let f = 0.74 + 0.34 * t.powf(0.6);
            c.fill(mix(dark, turf, f * 0.5));
            c.ell(mx, y, wide * k, wide * 0.5 * k);
            c.outline(0, 0.0);
            for (d, g) in [(0.05f32, 0.68f32), (0.11, 0.85), (0.17, 1.0)] {
                c.fill(mix(dark, turf, (f * g).min(1.0)));
                c.ell(
                    mx - wide * k * d,
                    y - wide * 0.1 * k * d,
                    wide * k * (1.0 - d),
                    wide * 0.5 * k * (1.0 - d),
                );
            }
            c.outline(0, 0.0);
        }
        // drifts, tufts, and where sheep have been
        for j in 0..70 {
            let (u, v) = (h2(j, b.x, 31) * std::f32::consts::TAU, h2(j, b.y, 32));
            let t = v * 0.92;
            let k = (1.0 - t * t).sqrt() * 0.94;
            if u.sin() < -0.2 && t < 0.6 {
                continue;
            }
            let (x, y) = (
                mx + u.cos() * wide * k,
                my - floor - high * t + u.sin() * wide * 0.5 * k,
            );
            let bare = snow && t < 0.4 && j % 3 == 0;
            let col = match (snow, bare) {
                (_, true) => 0x6c7c50ff,
                (true, _) => [0xffffffff, 0xb8c8e0ff][j as usize % 2],
                _ => [0x7c9c5aff, 0x46603aff][j as usize % 2],
            };
            c.fill(with_a(col, 0.55));
            let s = 4.0 + 7.0 * h2(j, b.x, 33);
            c.ell(x, y, s * z, s * 0.4 * z);
        }
        stones(c, true);
        // the door, and a stone on the very top
        if let Some(id) = self.sprites.props {
            let (ax, ay) = bake::PROP_ANCHOR;
            let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
            let mut put = |k: usize, (x, y): (f32, f32), size: f32, flip: u32| {
                c.sprite(id, bake::P_SKAR + k, fw, fh, ax, ay, x, y, size * z, flip);
            };
            put(15, (mx, my - floor - high), 1.0, 0);
            let mid = b.x as f32 + b.w as f32 / 2.0 - 0.5;
            let (x, y) = self.to_screen(mid, cy + r - 0.55);
            put(18, (x, y - floor), 1.5, 1);
        }
        true
    }

    /// Skarvik's things that burn, and what is out in its bay. True if this
    /// was all there is to draw.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn skar_prop(
        &self,
        c: &mut Canvas,
        k: usize,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        flip: u32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) -> bool {
        let own = (x * 5 + y * 11) as f32;
        let flick = 0.88 + 0.12 * (t * 9.0 + own).sin() * (t * 5.3 + own * 2.0).cos();
        match k {
            // the pot: the fire under it, and a smoke one can smell from here
            0 => {
                lights.push((sx, sy - 8.0 * z, 130.0 * flick, 0xff9040ff));
                c.outline(0, 0.0);
                for j in 0..7 {
                    let u = (t * 0.12 + j as f32 / 7.0 + own * 0.37).fract();
                    let r = 6.0 + u * 20.0;
                    c.haze(
                        sx + ((u * 4.0 + own).sin() * 5.0 + u * 22.0) * z,
                        sy - (28.0 + u * 74.0) * z,
                        r * z,
                        r * 0.8 * z,
                        with_a(0x5c5450ff, 0.4 * (1.0 - u) * (u * 5.0).min(1.0)),
                    );
                }
                false
            }
            // the light on the cliff
            8 => {
                let (dx, up) = (if flip != 0 { -16.0 } else { 16.0 }, 72.0);
                c.outline(0, 0.0);
                c.alpha(0.5 * flick);
                c.glow(sx - dx * z, sy - up * z, 26.0 * z, 0xffa040ff);
                c.alpha(1.0);
                lights.push((sx - dx * z, sy - up * z, 260.0 * flick, 0xffa850ff));
                false
            }
            // where there is gold, there is a light, and it does not hold still
            21 => {
                let up = 3.0 * (t * 1.3 + own).sin();
                let night = self.lamps_lit() || self.map.building_at(x, y).is_some();
                if !night {
                    return true;
                }
                c.outline(0, 0.0);
                c.alpha(0.4 * flick);
                c.glow(sx, sy - (22.0 + up) * z, 17.0 * z, 0x50c8e8ff);
                c.alpha(0.8);
                if let Some(id) = self.sprites.props {
                    let (ax, ay) = bake::PROP_ANCHOR;
                    let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
                    let k = bake::P_SKAR + k;
                    c.sprite(id, k, fw, fh, ax, ay, sx, sy - up * z, z, flip);
                }
                c.alpha(1.0);
                lights.push((sx, sy - 20.0 * z, 80.0 * flick, 0x58c0e0ff));
                true
            }
            // a whale: up, a breath, over; its tail; and nothing for a while
            24 | 25 => {
                let u = (t / 34.0 + own * 0.137).fract() * 34.0;
                let (what, from, long) = match u {
                    ..6.0 => (24, 0.0, 6.0),
                    7.0..10.0 => (25, 7.0, 3.0),
                    _ => return true,
                };
                let f = ((u - from) / long).clamp(0.0, 1.0);
                let rise = (f * std::f32::consts::PI).sin();
                c.outline(0, 0.0);
                for j in 0..3 {
                    let r = (18.0 + j as f32 * 9.0) * (0.6 + 0.5 * f) * z;
                    c.haze(sx, sy, r, r * 0.42, with_a(0xe0f0ffff, 0.22 * rise));
                }
                if let Some(id) = self.sprites.props {
                    let (ax, ay) = bake::PROP_ANCHOR;
                    let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
                    c.alpha((rise * 1.6).min(1.0));
                    let k = bake::P_SKAR + what;
                    c.sprite(
                        id,
                        k,
                        fw,
                        fh,
                        ax,
                        ay,
                        sx,
                        sy + 5.0 * (1.0 - rise) * z,
                        z,
                        flip,
                    );
                    c.alpha(1.0);
                }
                if what == 24 && (0.2..0.62).contains(&f) {
                    let g = (f - 0.2) / 0.42;
                    for j in 0..7 {
                        let v = j as f32 / 6.0;
                        let r = (2.0 + 7.0 * v) * (0.6 + g * 0.8) * z;
                        c.haze(
                            sx + ((own + j as f32).sin() * 5.0 * v + g * 8.0 * v) * z,
                            sy - (12.0 + 34.0 * v * (g * 2.4).min(1.0)) * z,
                            r,
                            r,
                            with_a(0xf4faffff, 0.6 * (1.0 - g) * (1.0 - 0.5 * v)),
                        );
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// A boat that is seen by night, and by day is not: the one that goes
    /// round, the one that goes ahead, the jarl's ship.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn lost_boat(
        &self,
        c: &mut Canvas,
        k: usize,
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        if !self.lamps_lit() {
            return;
        }
        let what = k - bake::P_LOST;
        // round, and round; or up and down, as if it had somewhere to go
        let (wide, turn) = [(0.0, 1.0), (62.0, 26.0), (100.0, 48.0), (96.0, 70.0)][what];
        let a = t / turn * std::f32::consts::TAU;
        let (x, y) = (sx + a.cos() * wide * z, sy + a.sin() * wide * 0.3 * z);
        let flip = (a.sin() < 0.0) as u32;
        let bob = (t * 1.6).sin() * 1.6;
        // (it is not there every time that one looks)
        let there = 0.78 + 0.16 * (t * 0.7).sin();
        c.outline(0, 0.0);
        for j in 0..3 {
            let r = (24.0 + 9.0 * j as f32) * z;
            c.haze(x, y, r, r * 0.4, with_a(0x90b0c0ff, 0.09));
        }
        if let Some(id) = self.sprites.props {
            let (ax, ay) = bake::PROP_ANCHOR;
            let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
            c.alpha(there);
            c.sprite(id, k, fw, fh, ax, ay, x, y + bob * z, z, flip);
            c.alpha(1.0);
        }
        for j in 0..4 {
            let u = (t * 0.05 + j as f32 * 0.25).fract();
            let r = (18.0 + 16.0 * u) * z;
            c.haze(
                x + (u * 90.0 - 45.0) * z,
                y - (6.0 + 5.0 * (j as f32 + t * 0.3).sin()) * z,
                r,
                r * 0.4,
                with_a(0xc8d4e0ff, 0.2 * (u * std::f32::consts::PI).sin()),
            );
        }
        let far = [0.0, 60.0, 110.0, 130.0][what];
        lights.push((x, y - 14.0 * z, far, 0x7c8078ff));
    }

    /// Those of Hrimland's things that burn or steam. True if this was all
    /// there is to draw.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn norse_prop(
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
    ) -> bool {
        let own = (x * 5 + y * 11) as f32;
        match k {
            11 | 30 => {
                let gy = if k == 11 { 26.0 } else { 9.0 };
                let f = 0.88 + 0.12 * (t * 9.0 + own).sin() * (t * 5.3 + own * 2.0).cos();
                c.outline(0, 0.0);
                c.alpha(0.42 * f);
                c.glow(sx, sy - gy * z, 24.0 * z, 0xff8830ff);
                c.alpha(1.0);
                lights.push((sx, sy - gy * z, 165.0 * f, 0xffa050ff));
                false
            }
            // a hot spring: the water a shade no other water is, and steam
            24..=27 => {
                c.outline(0, 0.0);
                c.haze(sx, sy, 62.0 * z, 28.0 * z, 0x48d8d070);
                for j in 0..9 {
                    let u = (t * 0.13 + j as f32 / 9.0 + own * 0.37).fract();
                    let a = j as f32 * 2.4 + own;
                    let side = a.cos() * 26.0 + (u * 4.0 + a).sin() * 6.0;
                    let r = 7.0 + u * 17.0;
                    c.haze(
                        sx + side * z,
                        sy + (a.sin() * 8.0 - u * 54.0) * z,
                        r * z,
                        r * 0.8 * z,
                        with_a(0xf0f6ffff, 0.42 * (1.0 - u) * (u * 5.0).min(1.0)),
                    );
                }
                true
            }
            _ => false,
        }
    }

    /// The northern lights: two curtains hung over Hrimland on a clear night,
    /// green at the hem and violet above it; blood-red under that moon.
    pub(super) fn aurora(&self, c: &mut Canvas, t: f32) {
        let (px, py) = self.ents[0].tile();
        if !self.map.in_norse(px, py) || self.map.building_at(px, py).is_some() {
            return;
        }
        let night = ((self.daylight().0 - 0.3) / 0.2).clamp(0.0, 1.0);
        let (w, k) = self.weather();
        let clear = if w == crate::game::sky::Weather::Clear {
            1.0
        } else {
            1.0 - k
        };
        let k = night * clear;
        if k < 0.03 {
            return;
        }
        let (hem, high) = if self.blood_moon_day() {
            (0xff3040ff, 0xa01850ff)
        } else {
            (0x38f890ff, 0x7058e8ff)
        };
        c.outline(0, 0.0);
        c.additive(true);
        let n = 15;
        let step = self.w / n as f32;
        for curtain in 0..2 {
            let q = curtain as f32;
            for i in -1..=n {
                // (hung in the sky, so they slide by slower than the ground)
                let u = i as f32 + 0.5;
                let s = u * 0.55 + self.camx * 0.0012 + q * 2.7;
                let y = self.h
                    * (0.1
                        + 0.13 * q
                        + 0.055 * (s * 1.3 + t * 0.11).sin()
                        + 0.03 * (s * 2.9 - t * 0.17).sin());
                let fold = 0.45
                    + 0.55
                        * (s * 2.1 + t * 0.23 + (s * 0.7 - t * 0.09).sin() * 2.0)
                            .sin()
                            .powi(2);
                let a = k * fold * (0.2 - 0.06 * q);
                c.haze(u * step, y, step * 1.25, self.h * 0.12, with_a(hem, a));
                c.haze(
                    u * step,
                    y - self.h * 0.1,
                    step * 1.4,
                    self.h * 0.17,
                    with_a(high, a * 0.8),
                );
            }
        }
        // and what of it falls on the snow
        c.haze(
            self.w * 0.5,
            self.h * 0.45,
            self.w * 0.9,
            self.h * 0.7,
            with_a(hem, 0.05 * k),
        );
        c.additive(false);
    }
}

/// The people of Hrimland: fair or red, in wool and fur, the men bearded.
/// Dressed from a dozen or so outfits, so that a street of them asks few
/// figures to be baked.
pub(super) fn norse_look(l: &mut Look, v: usize, o: u32) {
    const SKIN: [u32; 4] = [0xe8c0a0ff, 0xf0ccb0ff, 0xdcb090ff, 0xe4b898ff];
    const HAIR: [u32; 6] = [
        0xd8b868ff, 0xc89048ff, 0xa8502cff, 0x7c5030ff, 0xe8d8a0ff, 0xb8b4acff,
    ];
    const WOOL: [u32; 7] = [
        0x8c3a30ff, 0x3a5878ff, 0x4c6a44ff, 0xb08838ff, 0x6c4c60ff, 0x8c7c64ff, 0x3c7470ff,
    ];
    const FUR: [u32; 4] = [0x6c5440ff, 0x9c9088ff, 0x4c3c30ff, 0xc8bca8ff];
    let q = |k: u32| (o.wrapping_mul(0x9e37_79b9).rotate_left(k * 5) >> 8) % 1000;
    let pick = |k: u32, a: &[u32]| a[(q(k) % a.len() as u32) as usize];
    l.female = o % 2 == 0;
    l.skin = pick(1, &SKIN);
    l.hair = pick(3, &HAIR);
    l.long_hair = l.female || q(4) % 2 == 0;
    l.beard = if l.female { 0 } else { l.hair };
    (l.turban, l.sash, l.hat, l.hood, l.helm, l.shield) = (0, 0, 0, 0, 0, 0);
    (l.metal_body, l.skirt, l.robe, l.lantern) = (false, false, l.female, false);
    l.weapon = Weapon::None;
    l.body = WOOL[(o / 2) as usize % WOOL.len()];
    l.legs = if l.female { l.body } else { pick(9, &FUR) };
    l.furs = if q(5) % 4 == 0 { 0 } else { pick(6, &FUR) };
    l.boots = 0x4a3424ff;
    l.basket = l.female && q(12) % 4 == 0;
    l.bulk = 6 + (q(7) % 12) as u8;
    l.scale = 99 + (q(8) % 8) as u16;
    if l.female && q(10) % 3 == 0 {
        l.hood = 0xe4dcccff;
        l.long_hair = false;
    }
    let plain = |l: &mut Look| {
        l.basket = false;
        l.hood = 0;
    };
    match v {
        V_GUARD => {
            plain(l);
            l.robe = false;
            l.metal_body = true;
            l.body = 0x8c9098ff;
            l.legs = 0x4c4038ff;
            l.helm = 0xa8acb4ff;
            l.weapon = Weapon::Axe;
            l.shield = [0xb02c28ff, 0x28486cff, 0xd8a838ff][(o % 3) as usize];
            l.furs = 0x5c4838ff;
            l.bulk = 14;
        }
        V_RAJA => {
            plain(l);
            l.robe = true;
            l.body = 0x7c1c28ff;
            l.legs = l.body;
            l.furs = 0xe8e0d4ff;
            l.sash = 0xd8a83cff;
            l.helm = 0xe0b040ff;
            l.scale = 108;
            l.bulk = 16;
        }
        V_SMITH => {
            plain(l);
            l.robe = false;
            l.furs = 0;
            l.body = 0x5a4030ff;
            l.bulk = 22;
        }
        V_MAGE => {
            plain(l);
            l.female = true;
            l.beard = 0;
            l.robe = true;
            l.body = 0x24344cff;
            l.legs = l.body;
            l.hood = 0x1c2434ff;
            l.furs = 0xc8c4c0ff;
            l.hair = 0xd8d4ccff;
            l.weapon = Weapon::Staff;
        }
        V_HEALER => {
            plain(l);
            l.robe = true;
            l.body = 0x50785cff;
            l.legs = l.body;
            l.hood = 0xe8e0d0ff;
            l.beard = 0;
        }
        V_BARKEEP => l.bulk = 22,
        _ => {}
    }
}
