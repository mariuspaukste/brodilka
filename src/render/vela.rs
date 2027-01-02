//! Drawing Velaquara (`world/vela.rs`): the wash of colour on each house's
//! stucco; the faces of its houses, storey on storey (the villas' tall
//! shuttered windows and iron balconies, the shophouses' striped awnings
//! and flower boxes, the Hives' little windows and the washing hung out of
//! them, the palace's arched windows between pilasters); the Hives' flat
//! roofs with their water tanks and roof gardens; the domes of the palace
//! and the temple; and the boats, the café tables and the urns.

use super::*;

/// One of Velaquara's wall styles.
pub fn vela_style(style: u8) -> bool {
    matches!(
        style & 0x7f,
        WALL_VILLA | WALL_SHOP | WALL_VTOWER | WALL_VPALACE
    )
}

/// The wash on a building's stucco, each house its own: the villas'
/// pastels, the shophouses' bright paint, the Hives' faded colours, the
/// palace's white.
pub fn vela_tint(b: &Building) -> u32 {
    let k = (h2(b.x, b.y, 231) * 7.0) as usize % 7;
    match b.style & 0x7f {
        WALL_VILLA => [
            0xe8b85a98, 0xe0887898, 0x88b4d898, 0x98cca498, 0xb49ccc98, 0xe8904c98, 0xf0dca898,
        ][k],
        WALL_SHOP => [
            0x30a4a4a8, 0xf09c2ca8, 0xd04c88a8, 0xa4c43ca8, 0x4878c4a8, 0xe0503aa8, 0xe8c83aa8,
        ][k],
        WALL_VTOWER => [
            0x8898a888, 0xc8ae8c88, 0xc49c9c88, 0x9cb49c88, 0xb4a8c488, 0xd0c49888, 0xa0a4a888,
        ][k],
        WALL_VPALACE => 0xfaf6ee70,
        _ => 0,
    }
}

/// The colour a building's shutters and trim are painted.
fn trim(b: &Building) -> u32 {
    let k = (h2(b.x, b.y, 232) * 5.0) as usize % 5;
    match b.style & 0x7f {
        WALL_VPALACE => 0xc8a040ff,
        WALL_VTOWER => [0x5a5a52ff, 0x4a5a6aff, 0x6a4a3aff, 0x4a5a4aff, 0x5a4a5aff][k],
        _ => [0x2e6a4aff, 0x2a5a8aff, 0xece6d8ff, 0x1e7a7aff, 0x8a2a2aff][k],
    }
}

impl Game {
    /// The face of a Velaquara house on one wall tile: `f(s, h)` is a point
    /// on it (s 0..1 from its left end, h up, in pixels), `out(s, h, d)`
    /// one stood `d` tiles out from it. `door`: the tile has the doorway.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn vela_face(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        b: &Building,
        f: &dyn Fn(f32, f32) -> (f32, f32),
        out: &dyn Fn(f32, f32, f32) -> (f32, f32),
        hgt: f32,
        storeys: u8,
        door: bool,
        corner: (bool, bool),
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let ink = self.pix.max(z);
        let st = hgt / storeys.max(1) as f32;
        let style = b.style & 0x7f;
        let night = self.daylight().0 > 0.18;
        let hv = h2(x, y, 211);
        let quad = |c: &mut Canvas, s0: f32, s1: f32, h0: f32, h1: f32| {
            c.poly(&[f(s0, h0), f(s1, h0), f(s1, h1), f(s0, h1)]);
        };
        let tr = trim(b);
        // a plinth of dark stone at the foot, a cornice where each storey
        // meets the next and under the eaves
        c.outline(0, 0.0);
        if !door {
            c.fill(0x2a201860);
            quad(c, 0.0, 1.0, 0.0, 4.0 * z);
        }
        for k in 1..=storeys {
            let h = k as f32 * st;
            c.fill(0xfff4e040);
            quad(c, 0.0, 1.0, h - 3.0 * z, h - 1.0 * z);
            c.fill(0x00000040);
            quad(c, 0.0, 1.0, h - 4.0 * z, h - 3.0 * z);
        }
        // quoins down the corners: blocks of lighter stone, long and short
        for (on, s0, s1) in [(corner.0, 0.0f32, 0.12f32), (corner.1, 0.88, 1.0)] {
            if !on || style == WALL_VTOWER {
                continue;
            }
            let mut h = 4.0 * z;
            let mut k = 0;
            while h + 6.0 * z < hgt {
                let (a, bb) = if k % 2 == 0 {
                    (s0, s1)
                } else if s0 == 0.0 {
                    (0.0, 0.07)
                } else {
                    (0.93, 1.0)
                };
                c.fill(0xf0ead880);
                quad(c, a, bb, h, h + 5.0 * z);
                h += 6.0 * z;
                k += 1;
            }
        }
        let glass = |c: &mut Canvas, s0: f32, s1: f32, h0: f32, h1: f32, lit: bool| {
            c.fill(if lit { 0xe8a040ff } else { 0x18202aff });
            quad(c, s0, s1, h0, h1);
            if lit {
                c.fill(0xffd890ff);
                quad(
                    c,
                    s0 + (s1 - s0) * 0.2,
                    s0 + (s1 - s0) * 0.5,
                    h0 + (h1 - h0) * 0.3,
                    h0 + (h1 - h0) * 0.7,
                );
            } else {
                // the sky caught in it
                c.fill(0x5a7a9a70);
                c.poly(&[
                    f(s0 + (s1 - s0) * 0.1, h0 + (h1 - h0) * 0.55),
                    f(s0 + (s1 - s0) * 0.35, h1),
                    f(s0 + (s1 - s0) * 0.55, h1),
                    f(s0 + (s1 - s0) * 0.15, h0 + (h1 - h0) * 0.4),
                ]);
            }
        };
        let mut glow = |c: &mut Canvas, s: f32, h: f32| {
            let (gx, gy) = f(s, h);
            c.alpha(0.3);
            c.glow(gx, gy, 10.0 * z, 0xffa040ff);
            c.alpha(1.0);
            lights.push((gx, gy, 22.0, 0xffa050ff));
            // a window on the ground floor (a shopfront most of all) spills
            // onto the pavement before it
            if h < st {
                let (ox, oy) = out(s, 0.0, 0.7);
                lights.push((ox, oy - 4.0 * z, 36.0, 0xffa050ff));
            }
        };
        for k in 0..storeys {
            let base = k as f32 * st;
            if door && k == 0 {
                continue;
            }
            // (a house with a fever in it: `game/halls.rs`)
            if self.shut_up(x, y) && style != WALL_VPALACE {
                if style == WALL_VTOWER {
                    for (s0, s1) in [(0.12f32, 0.42f32), (0.58, 0.88)] {
                        self.nailed_up(c, f, (s0, s1), (base + st * 0.28, base + st * 0.76), z);
                    }
                } else {
                    self.nailed_up(c, f, (0.24, 0.76), (base + st * 0.16, base + st * 0.78), z);
                }
                if k == 0 && hv < 0.6 {
                    self.fever_cross(c, f, 0.5, base + st * 0.46, z);
                }
                continue;
            }
            let lit = night && self.window_lit(x, y, k as usize, 0.6);
            match style {
                WALL_VILLA | WALL_VPALACE => {
                    // a tall window to the floor (an arched one in the palace)
                    let (s0, s1) = (0.32, 0.68);
                    let (h0, h1) = (base + st * 0.14, base + st * 0.8);
                    c.outline(INK, ink);
                    c.fill(if style == WALL_VPALACE {
                        0xe8dcc0ff
                    } else {
                        0xf0e8d8ff
                    });
                    quad(c, s0 - 0.04, s1 + 0.04, h0 - 1.5 * z, h1 + 2.0 * z);
                    c.outline(0, 0.0);
                    glass(c, s0, s1, h0, h1, lit);
                    if style == WALL_VPALACE {
                        // the round head of the arch, gilded
                        let mid = (s0 + s1) / 2.0;
                        let r = (s1 - s0) / 2.0;
                        let mut pts = vec![];
                        for j in 0..=8 {
                            let a = j as f32 / 8.0 * std::f32::consts::PI;
                            pts.push(f(mid - a.cos() * r, h1 + a.sin() * st * 0.12));
                        }
                        c.fill(if lit { 0xe8a040ff } else { 0x18202aff });
                        c.poly(&pts);
                        c.stroke(0xd8b048ff, 1.4 * ink);
                        for w in pts.windows(2) {
                            c.line(w[0].0, w[0].1, w[1].0, w[1].1);
                        }
                        // pilasters at the tile's ends
                        c.fill(0xffffff38);
                        quad(c, 0.0, 0.08, 4.0 * z, base + st);
                        quad(c, 0.92, 1.0, 4.0 * z, base + st);
                    } else {
                        // the shutters, folded back, louvred
                        c.outline(INK, ink);
                        c.fill(tr);
                        quad(c, 0.14, s0 - 0.03, h0, h1);
                        quad(c, s1 + 0.03, 0.86, h0, h1);
                        c.outline(0, 0.0);
                        c.stroke(shade(tr, 0.6), ink);
                        let mut h = h0 + 3.0 * z;
                        while h < h1 - 1.0 * z {
                            for (a, bb) in [(0.15f32, s0 - 0.04), (s1 + 0.04, 0.85)] {
                                let (p, q) = (f(a, h), f(bb, h));
                                c.line(p.0, p.1, q.0, q.1);
                            }
                            h += 3.0 * z;
                        }
                    }
                    // the mullion
                    c.stroke(0x2a1a10ff, ink);
                    let (p, q) = (f(0.5, h0), f(0.5, h1));
                    c.line(p.0, p.1, q.0, q.1);
                    if k > 0 && (style == WALL_VILLA || hv > 0.5) {
                        self.vela_balcony(c, out, base + st * 0.14, 0.24, 0.76, z);
                    }
                    if lit {
                        glow(c, 0.5, (h0 + h1) / 2.0);
                    }
                }
                WALL_SHOP => {
                    if k == 0 {
                        // the shopfront: a wide window full of wares
                        c.outline(INK, ink);
                        c.fill(0x3a2414ff);
                        quad(c, 0.1, 0.9, base + 5.0 * z, base + st * 0.62);
                        c.outline(0, 0.0);
                        let open = self.market_open() || night;
                        c.fill(if night { 0x8a5a2aff } else { 0x1a1410ff });
                        quad(c, 0.14, 0.86, base + 7.0 * z, base + st * 0.58);
                        if open {
                            for i in 0..6 {
                                let s = 0.2 + i as f32 * 0.11;
                                let h = base + st * (0.22 + 0.18 * h2(x + i, y, 212));
                                let (px, py) = f(s, h);
                                c.fill(
                                    [0xe8a02aff, 0xc83a2aff, 0x4a8a3aff, 0xe8d8b0ff, 0x8a4a8aff]
                                        [((hv * 5.0) as usize + i as usize) % 5],
                                );
                                c.ell(px, py, 2.4 * z, 2.0 * z);
                            }
                        }
                        // the striped awning over it, scalloped at its edge
                        let (ha, hb) = (base + st * 0.92, base + st * 0.62);
                        let n = 6;
                        for i in 0..n {
                            let (s0, s1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                            c.outline(INK, ink);
                            c.fill(if i % 2 == 0 { tr } else { 0xf0ece0ff });
                            c.poly(&[f(s0, ha), f(s1, ha), out(s1, hb, 0.42), out(s0, hb, 0.42)]);
                            c.outline(0, 0.0);
                            let (p, q) = (out(s0, hb, 0.42), out(s1, hb, 0.42));
                            c.fill(if i % 2 == 0 {
                                shade(tr, 0.8)
                            } else {
                                0xd8d0c0ff
                            });
                            c.ell(
                                (p.0 + q.0) / 2.0,
                                (p.1 + q.1) / 2.0 + 1.5 * z,
                                3.2 * z,
                                2.0 * z,
                            );
                        }
                        if night {
                            glow(c, 0.5, base + st * 0.35);
                        }
                    } else {
                        // a window above, shuttered, a box of flowers under it
                        let (h0, h1) = (base + st * 0.25, base + st * 0.75);
                        c.outline(INK, ink);
                        c.fill(0xf0e8d8ff);
                        quad(c, 0.3, 0.7, h0 - 1.5 * z, h1 + 1.5 * z);
                        c.outline(0, 0.0);
                        glass(c, 0.33, 0.67, h0, h1, lit);
                        c.outline(INK, ink);
                        c.fill(tr);
                        quad(c, 0.18, 0.3, h0, h1);
                        quad(c, 0.7, 0.82, h0, h1);
                        c.fill(0x5a3a22ff);
                        c.poly(&[
                            f(0.28, h0 - 4.0 * z),
                            f(0.72, h0 - 4.0 * z),
                            out(0.72, h0, 0.1),
                            out(0.28, h0, 0.1),
                        ]);
                        c.outline(0, 0.0);
                        for i in 0..5 {
                            let (px, py) = out(0.32 + i as f32 * 0.09, h0 + 1.0 * z, 0.06);
                            c.fill(0x3a6a2aff);
                            c.ell(px, py + 1.0 * z, 1.8 * z, 1.4 * z);
                            c.fill(
                                [0xe83a3aff, 0xf0e0e8ff, 0xe8c83aff, 0xd04a9aff]
                                    [(i + (hv * 4.0) as usize) % 4],
                            );
                            c.ell(px, py, 1.1 * z, 1.1 * z);
                        }
                        if lit {
                            glow(c, 0.5, (h0 + h1) / 2.0);
                        }
                    }
                }
                WALL_VTOWER => {
                    // two small windows; washing hung out of some, a
                    // balcony crammed with pots on others; grime below
                    let (h0, h1) = (base + st * 0.3, base + st * 0.74);
                    for (s0, s1) in [(0.14f32, 0.4f32), (0.6, 0.86)] {
                        c.outline(INK, ink);
                        c.fill(shade(tr, 0.9));
                        quad(c, s0 - 0.03, s1 + 0.03, h0 - 1.5 * z, h1 + 1.5 * z);
                        c.outline(0, 0.0);
                        let l = lit && h2(x, y + (s0 * 10.0) as i32, k as i32) > 0.35;
                        glass(c, s0, s1, h0, h1, l);
                        if l {
                            glow(c, (s0 + s1) / 2.0, (h0 + h1) / 2.0);
                        }
                        c.fill(0x1a141030);
                        quad(c, s0 + 0.04, s1 - 0.06, base + 3.0 * z, h0 - 1.5 * z);
                    }
                    let r = h2(x, y, 213 + k as i32);
                    if k > 0 && r < 0.3 {
                        // a line of washing out from the window
                        let hl = h1 + 1.0 * z;
                        let (p, q) = (f(0.1, hl), out(0.9, hl, 0.35));
                        c.stroke(0x2a2a2aff, ink);
                        c.line(p.0, p.1, q.0, q.1);
                        for i in 0..4 {
                            let t = 0.15 + i as f32 * 0.22;
                            let (px, py) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                            c.fill(
                                [0xe8e4d8ff, 0xc83a3aff, 0x3a6ac8ff, 0xe8c83aff, 0x4aa86aff]
                                    [(i + (r * 20.0) as usize) % 5],
                            );
                            c.rect(
                                px - 2.0 * z,
                                py,
                                4.0 * z,
                                5.0 * z + 2.0 * z * (i % 2) as f32,
                            );
                        }
                    } else if k > 0 && r > 0.75 {
                        self.vela_balcony(c, out, base + st * 0.18, 0.08, 0.92, z);
                        for i in 0..3 {
                            let (px, py) = out(0.2 + i as f32 * 0.3, base + st * 0.24, 0.12);
                            c.fill(0x8a4a2aff);
                            c.rect(px - 1.6 * z, py - 3.0 * z, 3.2 * z, 3.0 * z);
                            c.fill([0x3a7a2aff, 0x2a5a22ff, 0xc83a6aff][i % 3]);
                            c.ell(px, py - 4.0 * z, 2.6 * z, 2.2 * z);
                        }
                    }
                }
                _ => {}
            }
        }
        c.outline(INK, ink);
    }

    /// A balcony of wrought iron on a face, from s0 to s1, its floor at
    /// `h`: a slab stood out from the wall, a railing round it.
    fn vela_balcony(
        &self,
        c: &mut Canvas,
        out: &dyn Fn(f32, f32, f32) -> (f32, f32),
        h: f32,
        s0: f32,
        s1: f32,
        z: f32,
    ) {
        let ink = self.pix.max(z);
        let d = 0.2;
        c.outline(INK, ink);
        c.fill(0xc8c0b0ff);
        c.poly(&[
            out(s0, h, 0.0),
            out(s1, h, 0.0),
            out(s1, h, d),
            out(s0, h, d),
        ]);
        c.fill(0x8a847aff);
        c.poly(&[
            out(s0, h, d),
            out(s1, h, d),
            out(s1, h - 2.5 * z, d),
            out(s0, h - 2.5 * z, d),
        ]);
        c.outline(0, 0.0);
        let rail = h + 9.0 * z;
        c.stroke(0x1e1e22ff, 1.3 * ink);
        for (a, bb) in [
            (out(s0, rail, d), out(s1, rail, d)),
            (out(s0, rail, 0.0), out(s0, rail, d)),
            (out(s1, rail, 0.0), out(s1, rail, d)),
        ] {
            c.line(a.0, a.1, bb.0, bb.1);
        }
        c.stroke(0x1e1e22ff, ink);
        let n = 7;
        for i in 0..=n {
            let s = s0 + (s1 - s0) * i as f32 / n as f32;
            let (p, q) = (out(s, h, d), out(s, rail, d));
            c.line(p.0, p.1, q.0, q.1);
        }
        // a scroll of iron in the middle
        let (mx, my) = out((s0 + s1) / 2.0, h + 4.5 * z, d);
        c.outline(0x1e1e22ff, ink);
        c.fill(0);
        c.ell(mx, my, 2.2 * z, 2.2 * z);
        c.outline(INK, ink);
    }

    /// The roofs of Velaquara that are not common pitched ones: the Hives'
    /// flat roofs, and the domes of the palace and the temple. True when
    /// drawn.
    pub(super) fn vela_roof(&self, c: &mut Canvas, b: &Building, z: f32, a: f32) -> bool {
        match b.style & 0x7f {
            WALL_VTOWER => {
                if a < 1.0 {
                    c.alpha(a);
                }
                self.flat_roof(c, b, z);
                if a < 1.0 {
                    c.alpha(1.0);
                }
                true
            }
            WALL_VPALACE => {
                if a < 1.0 {
                    c.alpha(a);
                }
                self.dome_roof(c, b, z);
                if a < 1.0 {
                    c.alpha(1.0);
                }
                true
            }
            _ => false,
        }
    }

    /// A tenement's flat roof: tarred, behind a low parapet, a water tank
    /// on legs, the stair-head, and the garden the tenants keep up there.
    fn flat_roof(&self, c: &mut Canvas, b: &Building, z: f32) {
        let ink = self.pix.max(z);
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32;
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h - floor)
        };
        let (x0, y0, x1, y1) = (
            b.x as f32 - 0.5,
            b.y as f32 - 0.5,
            (b.x + b.w) as f32 - 0.5,
            (b.y + b.h) as f32 - 0.5,
        );
        let tint = vela_tint(b);
        let deck = [
            sp(x0, y0, eave),
            sp(x1, y0, eave),
            sp(x1, y1, eave),
            sp(x0, y1, eave),
        ];
        c.outline(INK, ink);
        c.fill(0x4e4a46ff);
        c.poly(&deck);
        c.outline(0, 0.0);
        // patches of fresh tar, and puddles from the afternoon's rain
        for i in 0..5 {
            let (u, v) = (
                x0 + 0.6 + h2(b.x + i, b.y, 221) * (x1 - x0 - 1.2),
                y0 + 0.6 + h2(b.x, b.y + i, 222) * (y1 - y0 - 1.2),
            );
            let (px, py) = sp(u, v, eave);
            c.fill(if i % 2 == 0 { 0x2a282690 } else { 0x5a6a7a60 });
            c.ell(px, py, 9.0 * z, 4.0 * z);
        }
        // the stair-head at the back corner
        let (ux0, uy0, ux1, uy1) = (x0 + 0.3, y0 + 0.3, x0 + 1.5, y0 + 1.4);
        let uh = 14.0 * z;
        self.vela_box(c, &sp, (ux0, uy0, ux1, uy1), eave, uh, 0xb8b0a0ff, z);
        // the garden: pots of herbs and flowers, a little palm in a tub,
        // a bench under a vine on poles
        for i in 0..6 {
            let (u, v) = (
                x0 + 2.2 + (i % 3) as f32 * 1.3 + h2(b.x, i, 223) * 0.3,
                y1 - 0.9 - (i / 3) as f32 * 1.1,
            );
            if u > x1 - 0.6 {
                continue;
            }
            let (px, py) = sp(u, v, eave);
            c.outline(INK, ink);
            c.fill(0x9a5232ff);
            c.rect(px - 3.0 * z, py - 5.0 * z, 6.0 * z, 5.0 * z);
            c.outline(0, 0.0);
            c.fill([0x2e5a22ff, 0x3e7a2aff, 0x2a4a1eff][i as usize % 3]);
            c.ell(px, py - 7.0 * z, 5.0 * z, 4.0 * z);
            if h2(b.x + i, b.y, 224) > 0.5 {
                c.fill([0xe83a3aff, 0xf0d040ff, 0xd84a9aff][i as usize % 3]);
                c.ell(px - 1.5 * z, py - 8.5 * z, 1.4 * z, 1.4 * z);
                c.ell(px + 2.0 * z, py - 7.0 * z, 1.2 * z, 1.2 * z);
            }
        }
        // the water tank on its legs, rusted, at the other back corner
        let (tx, ty) = (x1 - 1.0, y0 + 1.0);
        let legs = 10.0 * z;
        c.stroke(0x2a2622ff, 1.5 * ink);
        for (dx, dy) in [
            (-0.35f32, -0.35f32),
            (0.35, -0.35),
            (-0.35, 0.35),
            (0.35, 0.35),
        ] {
            let (p, q) = (
                sp(tx + dx, ty + dy, eave),
                sp(tx + dx, ty + dy, eave + legs),
            );
            c.line(p.0, p.1, q.0, q.1);
        }
        let (cx, cy) = sp(tx, ty, eave + legs);
        let (rw, rh, hh) = (20.0 * z, 10.0 * z, 16.0 * z);
        c.outline(INK, ink);
        c.fill(0x7a5038ff);
        c.poly(&[
            (cx - rw, cy),
            (cx + rw, cy),
            (cx + rw, cy - hh),
            (cx - rw, cy - hh),
        ]);
        c.ell(cx, cy, rw, rh);
        c.outline(0, 0.0);
        c.fill(0x5a3a28ff);
        c.poly(&[
            (cx + rw * 0.3, cy + rh * 0.95),
            (cx + rw, cy),
            (cx + rw, cy - hh),
            (cx + rw * 0.3, cy - hh),
        ]);
        c.outline(INK, ink);
        c.fill(0x8a6448ff);
        c.ell(cx, cy - hh, rw, rh);
        c.outline(0, 0.0);
        c.stroke(0x4a2e1eff, ink);
        for k in 1..3 {
            let h = hh * k as f32 / 3.0;
            c.line(cx - rw, cy - h, cx + rw, cy - h);
        }
        // the parapet: the back runs, then the front ones over the garden
        let ph = 6.0 * z;
        let th = 0.1;
        let wall = shade(0xc8c0b0ff, 0.95);
        let run = |c: &mut Canvas, p: (f32, f32), q: (f32, f32), k: f32| {
            c.outline(INK, ink);
            c.fill(shade(wall, k));
            c.poly(&[
                sp(p.0, p.1, eave),
                sp(q.0, q.1, eave),
                sp(q.0, q.1, eave + ph),
                sp(p.0, p.1, eave + ph),
            ]);
            c.outline(0, 0.0);
            if tint != 0 {
                c.fill(tint);
                c.poly(&[
                    sp(p.0, p.1, eave),
                    sp(q.0, q.1, eave),
                    sp(q.0, q.1, eave + ph),
                    sp(p.0, p.1, eave + ph),
                ]);
            }
        };
        run(c, (x0 + th, y0 + th), (x1 - th, y0 + th), 0.7);
        run(c, (x0 + th, y0 + th), (x0 + th, y1 - th), 0.8);
        run(c, (x0, y1), (x1, y1), 0.92);
        run(c, (x1, y0), (x1, y1), 0.78);
        // its coping, lit along the top
        c.stroke(0xf0e8dcc0, ink);
        for (p, q) in [((x0, y1), (x1, y1)), ((x1, y0), (x1, y1))] {
            let (a, bq) = (sp(p.0, p.1, eave + ph), sp(q.0, q.1, eave + ph));
            c.line(a.0, a.1, bq.0, bq.1);
        }
        c.outline(INK, ink);
    }

    /// A box on a roof: its two near faces and its top.
    #[allow(clippy::too_many_arguments)]
    fn vela_box(
        &self,
        c: &mut Canvas,
        sp: &dyn Fn(f32, f32, f32) -> (f32, f32),
        (x0, y0, x1, y1): (f32, f32, f32, f32),
        base: f32,
        h: f32,
        col: u32,
        z: f32,
    ) {
        let ink = self.pix.max(z);
        c.outline(INK, ink);
        for (q, k) in [
            (
                [
                    sp(x0, y1, base),
                    sp(x1, y1, base),
                    sp(x1, y1, base + h),
                    sp(x0, y1, base + h),
                ],
                0.86,
            ),
            (
                [
                    sp(x1, y0, base),
                    sp(x1, y1, base),
                    sp(x1, y1, base + h),
                    sp(x1, y0, base + h),
                ],
                0.7,
            ),
            (
                [
                    sp(x0, y0, base + h),
                    sp(x1, y0, base + h),
                    sp(x1, y1, base + h),
                    sp(x0, y1, base + h),
                ],
                1.0,
            ),
        ] {
            c.fill(shade(col, k));
            c.poly(&q);
        }
        c.outline(0, 0.0);
        c.fill(0x2a1a10ff);
        let (dx, dy) = sp((x0 + x1) / 2.0, y1, base);
        c.rect(dx - 3.0 * z, dy - 10.0 * z, 6.0 * z, 9.0 * z);
    }

    /// The palace's roof (and the temple's): a low hipped roof of pale lead
    /// behind a white balustrade, and over its middle a great dome of
    /// copper gone green, gilded ribs running up it to a lantern and a
    /// golden finial.
    fn dome_roof(&self, c: &mut Canvas, b: &Building, z: f32) {
        let ink = self.pix.max(z);
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32;
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h - floor)
        };
        let (x0, y0, x1, y1) = (
            b.x as f32 - 0.5,
            b.y as f32 - 0.5,
            (b.x + b.w) as f32 - 0.5,
            (b.y + b.h) as f32 - 0.5,
        );
        let lead = 0x8a929aff;
        let deck = [
            sp(x0, y0, eave),
            sp(x1, y0, eave),
            sp(x1, y1, eave),
            sp(x0, y1, eave),
        ];
        c.outline(INK, ink);
        c.fill(lead);
        c.poly(&deck);
        c.outline(0, 0.0);
        c.fill(0x00000030);
        c.poly(&deck);
        // the dome: a drum, then the bowl
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let r = ((x1 - x0).min(y1 - y0) * 0.36).min(3.2);
        let drum = 12.0 * z;
        let (px, py) = sp(cx, cy, eave);
        let (rx, ry) = (r * 32.0 * z * 1.41, r * 16.0 * z * 1.41);
        // the drum, white, with windows round it
        c.outline(INK, ink);
        c.fill(0xe8e2d4ff);
        c.poly(&[
            (px - rx, py),
            (px + rx, py),
            (px + rx, py - drum),
            (px - rx, py - drum),
        ]);
        c.ell(px, py, rx, ry);
        c.outline(0, 0.0);
        c.fill(0x00000030);
        c.poly(&[
            (px + rx * 0.3, py + ry * 0.95),
            (px + rx, py),
            (px + rx, py - drum),
            (px + rx * 0.3, py - drum),
        ]);
        c.fill(0x2a3444ff);
        for i in 0..5 {
            let a = (i as f32 + 0.5) / 5.0 * std::f32::consts::PI;
            let (wx, wy) = (
                px - a.cos() * rx * 0.85,
                py + a.sin() * ry * 0.85 - drum * 0.5,
            );
            c.rect(wx - 2.0 * z, wy - 4.0 * z, 4.0 * z, 7.0 * z);
        }
        // the bowl
        let top = py - drum;
        let hh = rx * 0.95;
        let mut bowl = vec![];
        for j in 0..=16 {
            let a = j as f32 / 16.0 * std::f32::consts::PI;
            bowl.push((px - a.cos() * rx, top - a.sin() * hh));
        }
        for j in (0..=8).rev() {
            let a = j as f32 / 8.0 * std::f32::consts::PI;
            bowl.push((px - a.cos() * rx, top + a.sin() * ry * 0.4));
        }
        c.outline(INK, ink);
        c.fill(0x3e8a78ff);
        c.poly(&bowl);
        c.outline(0, 0.0);
        // light on the upper left, shade on the right
        c.fill(0x9ae0c860);
        c.ell(px - rx * 0.35, top - hh * 0.55, rx * 0.35, hh * 0.3);
        c.fill(0x0a1a1850);
        c.poly(&[
            (px + rx * 0.35, top - hh * 0.93),
            (px + rx * 0.8, top - hh * 0.6),
            (px + rx, top),
            (px + rx * 0.4, top + ry * 0.35),
        ]);
        // the gilded ribs
        c.stroke(0xd8b048ff, 1.2 * ink);
        for i in 1..6 {
            let k = i as f32 / 6.0;
            let bx = px - rx + 2.0 * rx * k;
            let mut prev = (bx, top + ((k * std::f32::consts::PI).sin()) * ry * 0.4);
            for j in 1..=6 {
                let t = j as f32 / 6.0;
                let x = bx + (px - bx) * t * t;
                let yy = top + (1.0 - t) * ((k * std::f32::consts::PI).sin()) * ry * 0.4
                    - hh * (t * std::f32::consts::PI / 2.0).sin();
                c.line(prev.0, prev.1, x, yy);
                prev = (x, yy);
            }
        }
        // the lantern and the finial
        let ly = top - hh;
        c.outline(INK, ink);
        c.fill(0xe8e2d4ff);
        c.rect(px - 4.0 * z, ly - 9.0 * z, 8.0 * z, 9.0 * z);
        c.fill(0xd8b048ff);
        c.ell(px, ly - 10.0 * z, 5.0 * z, 2.5 * z);
        c.outline(0, 0.0);
        c.fill(0xf0d060ff);
        c.ell(px, ly - 16.0 * z, 2.2 * z, 2.2 * z);
        c.stroke(0xd8b048ff, ink);
        c.line(px, ly - 10.0 * z, px, ly - 22.0 * z);
        // the balustrade along the near edges
        let bh = 6.0 * z;
        c.outline(INK, ink);
        for (p, q, k) in [((x0, y1), (x1, y1), 0.95f32), ((x1, y0), (x1, y1), 0.8)] {
            c.fill(shade(0xf0eadcff, k));
            c.poly(&[
                sp(p.0, p.1, eave),
                sp(q.0, q.1, eave),
                sp(q.0, q.1, eave + bh),
                sp(p.0, p.1, eave + bh),
            ]);
        }
        c.outline(0, 0.0);
        c.stroke(0x00000050, ink);
        for (p, q) in [((x0, y1), (x1, y1)), ((x1, y0), (x1, y1))] {
            let n = (((q.0 - p.0) + (q.1 - p.1)) * 3.0) as i32;
            for i in 1..n {
                let t = i as f32 / n as f32;
                let (u, v) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                let (a, bq) = (sp(u, v, eave + 1.0 * z), sp(u, v, eave + bh - 1.5 * z));
                c.line(a.0, a.1, bq.0, bq.1);
            }
        }
        c.outline(INK, ink);
    }

    /// The arch under a tile of a bridge, on whichever of its near faces
    /// stands over the water: dark beneath, a ring of dressed stone round
    /// it, a keystone, the waterline's glint.
    pub(super) fn vela_bridge(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32) {
        let ink = self.pix.max(z);
        let lv = self.map.level(x, y) as f32;
        let drop = lv * LH;
        if drop <= 0.0 {
            return;
        }
        let at =
            |u: f32, v: f32, h: f32| (sx + (u - v) * 32.0 * z, sy + (u + v) * 16.0 * z - h * z);
        for along_x in [true, false] {
            let (nx, ny) = if along_x { (x, y + 1) } else { (x + 1, y) };
            if self.map.tile(nx, ny) != T_WATER {
                continue;
            }
            // a point on the face: s across it, h up from the top
            let f = |s: f32, h: f32| {
                if along_x {
                    at(s - 0.5, 0.5, h)
                } else {
                    at(0.5, 0.5 - s, h)
                }
            };
            let (s0, s1) = (0.1f32, 0.9f32);
            let spring = -drop * 0.55;
            let crown = -drop * 0.14;
            let mut pts = vec![f(s0, -drop), f(s0, spring)];
            for j in 1..10 {
                let a = j as f32 / 10.0 * std::f32::consts::PI;
                let s = 0.5 - a.cos() * (s1 - s0) / 2.0;
                pts.push(f(s, spring + a.sin() * (crown - spring)));
            }
            pts.push(f(s1, spring));
            pts.push(f(s1, -drop));
            c.outline(0, 0.0);
            c.fill(0x060a0ce0);
            c.poly(&pts);
            // the voussoirs: a lit ring
            c.stroke(0xc8bca8a0, 1.4 * ink);
            for w in pts[1..pts.len() - 1].windows(2) {
                c.line(w[0].0, w[0].1, w[1].0, w[1].1);
            }
            let k = f(0.5, crown + 1.0);
            c.fill(0xd8ccb8c0);
            c.rect(k.0 - 1.5 * z, k.1 - 1.0 * z, 3.0 * z, 3.5 * z);
            // the water's glint under it
            c.stroke(0x5a8aa080, ink);
            let (p, q) = (f(0.3, -drop + 1.5), f(0.7, -drop + 1.5));
            c.line(p.0, p.1, q.0, q.1);
        }
        c.outline(INK, ink);
    }

    /// A boat in a canal (or drawn up on the beach): a long low hull painted
    /// bright with a white strake, the planking inside, a prow standing up.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn vela_boat(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
        t: f32,
    ) {
        let ink = self.pix.max(z);
        let beach = style & 0x0f == 4;
        let along_y = style & 0x10 != 0;
        let bob = if beach {
            0.0
        } else {
            (t * 1.4 + (x * 3 + y) as f32).sin() * 1.2 * z
        };
        let at = |f: f32, side: f32, h: f32| {
            // f along the keel -1..1, side across -1..1, h up in pixels
            let (l, w) = (0.95f32, 0.26f32);
            let (u, v) = if along_y {
                (side * w, f * l)
            } else {
                (f * l, side * w)
            };
            (
                sx + (u - v) * 32.0 * z,
                sy + (u + v) * 16.0 * z - h * z + bob,
            )
        };
        let hull = [
            [0x1e7a7aff, 0xc83a2aff, 0xe8b02aff, 0x2a5aa8ff],
            [0x1e7a7aff, 0xc83a2aff, 0xe8b02aff, 0x2a5aa8ff],
        ][0][(style & 3) as usize];
        let hull = if beach { 0x6a4a2eff } else { hull };
        let n = 10;
        let half = |f: f32| (1.0 - f * f).max(0.0).sqrt();
        let sheer = |f: f32| 6.0 + 3.0 * f * f;
        // the wash about it
        if !beach {
            c.outline(0, 0.0);
            c.fill(0x06101850);
            c.ell(sx, sy + 2.0 * z, 34.0 * z, 14.0 * z);
        }
        // inside: the far side's inner face and the bottom boards
        let inner: Vec<(f32, f32)> = (0..=n)
            .map(|j| {
                let f = j as f32 / n as f32 * 2.0 - 1.0;
                at(f, -half(f) * 0.9, sheer(f))
            })
            .chain((0..=n).rev().map(|j| {
                let f = j as f32 / n as f32 * 2.0 - 1.0;
                at(f, half(f) * 0.9, sheer(f))
            }))
            .collect();
        c.outline(INK, ink);
        c.fill(0x5a3a22ff);
        c.poly(&inner);
        c.outline(0, 0.0);
        c.stroke(0x3a2414ff, ink);
        for k in [-0.4f32, 0.0, 0.4] {
            let (p, q) = (at(-0.75, k, 2.0), at(0.75, k, 2.0));
            c.line(p.0, p.1, q.0, q.1);
        }
        // a thwart across the middle
        c.stroke(0x8a6a44ff, 1.5 * ink);
        let (p, q) = (at(0.1, -0.85, 4.5), at(0.1, 0.85, 4.5));
        c.line(p.0, p.1, q.0, q.1);
        // the near side: painted, a white strake along the top
        let near: Vec<(f32, f32)> = (0..=n)
            .map(|j| {
                let f = j as f32 / n as f32 * 2.0 - 1.0;
                at(f, half(f), sheer(f))
            })
            .chain((0..=n).rev().map(|j| {
                let f = j as f32 / n as f32 * 2.0 - 1.0;
                at(f * 0.92, half(f) * 0.7, 0.0)
            }))
            .collect();
        c.outline(INK, ink);
        c.fill(hull);
        c.poly(&near);
        c.outline(0, 0.0);
        c.stroke(if beach { 0x8a6a48ff } else { 0xf0ece0ff }, 1.6 * ink);
        let mut prev = at(-1.0, 0.0, sheer(-1.0) - 1.5);
        for j in 1..=n {
            let f = j as f32 / n as f32 * 2.0 - 1.0;
            let p = at(f, half(f), sheer(f) - 1.5);
            c.line(prev.0, prev.1, p.0, p.1);
            prev = p;
        }
        // the prow
        c.stroke(shade(hull, 0.7), 2.0 * ink);
        let (p, q) = (at(1.0, 0.0, sheer(1.0)), at(1.08, 0.0, sheer(1.0) + 6.0));
        c.line(p.0, p.1, q.0, q.1);
        c.outline(INK, ink);
    }

    /// A café table on the walk: a round top on its post, two chairs, and a
    /// parasol over it striped in the café's colours (style).
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn vela_cafe(
        &self,
        c: &mut Canvas,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let ink = self.pix.max(z);
        let at =
            |u: f32, v: f32, h: f32| (sx + (u - v) * 32.0 * z, sy + (u + v) * 16.0 * z - h * z);
        let (a, b) = [
            (0xc83a2aff, 0xf0ece0ff),
            (0x1e7a7aff, 0xf0ece0ff),
            (0xe8a82aff, 0x2a5aa8ff),
            (0x3a8a3aff, 0xf0e0b0ff),
        ][(style & 3) as usize];
        // the shade it throws
        c.outline(0, 0.0);
        c.fill(0x00000030);
        c.ell(sx + 3.0 * z, sy + 2.0 * z, 24.0 * z, 11.0 * z);
        // chairs either side: seat and back of bent cane
        for (u, v) in [(-0.3f32, 0.12f32), (0.12, -0.3)] {
            let (px, py) = at(u, v, 0.0);
            c.stroke(0x3a2418ff, 1.2 * ink);
            c.line(px - 3.0 * z, py, px - 3.0 * z, py - 9.0 * z);
            c.line(px + 3.0 * z, py, px + 3.0 * z, py - 9.0 * z);
            c.outline(INK, ink);
            c.fill(0xb08850ff);
            c.ell(px, py - 9.0 * z, 5.0 * z, 2.5 * z);
            c.outline(0, 0.0);
            c.stroke(0x8a6a3aff, 1.5 * ink);
            c.line(px - 4.0 * z, py - 9.0 * z, px - 4.0 * z, py - 17.0 * z);
            c.line(px - 4.0 * z, py - 17.0 * z, px + 1.0 * z, py - 18.0 * z);
        }
        // the table: a post, a round marble top, a glass on it
        let (tx, ty) = at(0.05, 0.05, 0.0);
        c.stroke(0x1e1e22ff, 1.5 * ink);
        c.line(tx, ty, tx, ty - 14.0 * z);
        c.outline(INK, ink);
        c.fill(0xe8e2d4ff);
        c.ell(tx, ty - 14.0 * z, 8.0 * z, 4.0 * z);
        c.outline(0, 0.0);
        if self.lamps_lit() {
            // after dark, a candle in a glass on the table, and its little
            // pool of light under the parasol
            let fl = 1.0 + (t * 9.0 + sx * 0.37).sin() * 0.08;
            c.fill(0xf0e0c0aa);
            c.rect(tx - 1.6 * z, ty - 20.0 * z, 3.2 * z, 5.5 * z);
            c.alpha(0.6);
            c.glow(tx, ty - 19.0 * z, 7.0 * z * fl, 0xffc060ff);
            c.alpha(1.0);
            c.fill(0xfff0b0ff);
            c.ell(tx, ty - 18.5 * z, 0.9 * z, 1.3 * z * fl);
            lights.push((tx, ty - 18.0 * z, 36.0 * fl, 0xffb060ff));
        } else {
            c.fill(0xe8a02acc);
            c.rect(tx - 1.0 * z, ty - 19.0 * z, 2.2 * z, 4.0 * z);
        }
        // the parasol: a pole, eight gores of canvas, a fringe
        let top = ty - 52.0 * z;
        c.stroke(0x5a4a3aff, 1.5 * ink);
        c.line(tx, ty - 14.0 * z, tx, top);
        let (rx, ry, dip) = (30.0 * z, 13.0 * z, 12.0 * z);
        let sway = (t * 0.8 + sx * 0.01).sin() * 0.6 * z;
        let rim = |k: usize| {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            (tx + a.cos() * rx + sway, top + dip + a.sin() * ry)
        };
        // back gores first
        let mut order: Vec<usize> = (0..8).collect();
        order.sort_by(|&i, &j| {
            let si = (((i as f32 + 0.5) / 8.0) * std::f32::consts::TAU).sin();
            let sj = (((j as f32 + 0.5) / 8.0) * std::f32::consts::TAU).sin();
            si.total_cmp(&sj)
        });
        for k in order {
            let (p, q) = (rim(k), rim((k + 1) % 8));
            let front = (((k as f32 + 0.5) / 8.0) * std::f32::consts::TAU).sin() > 0.0;
            let col = if k % 2 == 0 { a } else { b };
            c.outline(INK, ink);
            c.fill(if front { col } else { shade(col, 0.72) });
            c.poly(&[(tx + sway, top - 4.0 * z), p, q]);
        }
        c.outline(0, 0.0);
        c.stroke(shade(a, 0.7), ink);
        for k in 0..8 {
            let (p, q) = (rim(k), rim((k + 1) % 8));
            let m = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0 + 2.5 * z);
            c.line(p.0, p.1, m.0, m.1);
            c.line(m.0, m.1, q.0, q.1);
        }
        c.fill(0xd8b048ff);
        c.ell(tx + sway, top - 5.0 * z, 1.8 * z, 1.8 * z);
        c.outline(INK, ink);
    }

    /// A round body standing up from (sx, sy): from height h0 to h1 (pixels
    /// at zoom 1), radius r0 at the foot to r1 at the head, filled `col`,
    /// shaded on its right. Returns nothing; draws its front half.
    #[allow(clippy::too_many_arguments)]
    fn drum(
        c: &mut Canvas,
        sx: f32,
        sy: f32,
        h0: f32,
        h1: f32,
        r0: f32,
        r1: f32,
        col: u32,
        z: f32,
    ) {
        let arc = |h: f32, r: f32, back: bool| -> Vec<(f32, f32)> {
            (0..=10)
                .map(|j| {
                    let a = j as f32 / 10.0 * std::f32::consts::PI;
                    let a = if back { std::f32::consts::PI - a } else { a };
                    (sx - a.cos() * r * z, sy - h * z + a.sin() * r * 0.5 * z)
                })
                .collect()
        };
        let mut pts = arc(h0, r0, false);
        let mut top = arc(h1, r1, true);
        pts.append(&mut top);
        c.fill(col);
        c.poly(&pts);
        // the shaded side
        let mut sh: Vec<(f32, f32)> = (6..=10)
            .map(|j| {
                let a = j as f32 / 10.0 * std::f32::consts::PI;
                (sx - a.cos() * r0 * z, sy - h0 * z + a.sin() * r0 * 0.5 * z)
            })
            .collect();
        sh.extend((6..=10).rev().map(|j| {
            let a = j as f32 / 10.0 * std::f32::consts::PI;
            (sx - a.cos() * r1 * z, sy - h1 * z + a.sin() * r1 * 0.5 * z)
        }));
        c.fill(0x0a081050);
        c.poly(&sh);
    }

    /// The lighthouse at the mouth of the Grand Canal: a tapering tower
    /// banded red and white on a stone base, an iron gallery, the lantern
    /// under a dark cupola; by night its light turns, sweeping the sea.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn vela_lighthouse(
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
        let ink = self.pix.max(z);
        let night = self.daylight().0 > 0.18;
        let _ = (x, y);
        c.outline(INK, ink);
        // the base: a squat drum of grey stone, a door in it
        Self::drum(c, sx, sy, 0.0, 16.0, 26.0, 24.0, 0x8a847cff, z);
        c.fill(0x9a948cff);
        c.ell(sx, sy - 16.0 * z, 24.0 * z, 12.0 * z);
        // the tower, banded
        let (h0, h1) = (16.0f32, 170.0f32);
        let (r0, r1) = (17.0f32, 10.5f32);
        let n = 7;
        for k in 0..n {
            let (a, b) = (
                h0 + (h1 - h0) * k as f32 / n as f32,
                h0 + (h1 - h0) * (k + 1) as f32 / n as f32,
            );
            let ra = r0 + (r1 - r0) * (a - h0) / (h1 - h0);
            let rb = r0 + (r1 - r0) * (b - h0) / (h1 - h0);
            c.outline(if k == 0 { INK } else { 0 }, ink);
            Self::drum(
                c,
                sx,
                sy,
                a,
                b,
                ra,
                rb,
                if k % 2 == 0 { 0xf0ece4ff } else { 0xc8302aff },
                z,
            );
        }
        c.outline(INK, ink);
        // the door, and a window or two up the tower
        c.fill(0x3a2414ff);
        c.rect(sx - 4.0 * z, sy - 28.0 * z, 8.0 * z, 12.0 * z);
        c.fill(if night { 0xe8a040ff } else { 0x1a2028ff });
        for h in [70.0f32, 118.0] {
            c.rect(sx - 2.0 * z, sy - (h + 7.0) * z, 4.0 * z, 7.0 * z);
        }
        // the gallery: a ledge and its railing
        c.fill(0x2a2a2eff);
        c.ell(sx, sy - h1 * z, 16.0 * z, 8.0 * z);
        c.stroke(0x1e1e22ff, ink);
        for j in 0..=8 {
            let a = j as f32 / 8.0 * std::f32::consts::PI;
            let (px, py) = (sx - a.cos() * 15.0 * z, sy - h1 * z + a.sin() * 7.5 * z);
            c.line(px, py, px, py - 7.0 * z);
        }
        let mut rail = vec![];
        for j in 0..=8 {
            let a = j as f32 / 8.0 * std::f32::consts::PI;
            rail.push((
                sx - a.cos() * 15.0 * z,
                sy - (h1 + 7.0) * z + a.sin() * 7.5 * z,
            ));
        }
        for w in rail.windows(2) {
            c.line(w[0].0, w[0].1, w[1].0, w[1].1);
        }
        // the lantern: glass, lit by night
        let (lh0, lh1) = (h1, h1 + 20.0);
        c.outline(INK, ink);
        Self::drum(
            c,
            sx,
            sy,
            lh0,
            lh1,
            8.0,
            8.0,
            if night { 0xffe0a0ff } else { 0x8aa8b8ff },
            z,
        );
        c.outline(0, 0.0);
        c.stroke(0x1e1e22ff, ink);
        for s in [-4.0f32, 0.0, 4.0] {
            c.line(
                sx + s * z,
                sy - lh0 * z + 3.5 * z,
                sx + s * z,
                sy - lh1 * z + 3.5 * z,
            );
        }
        // the cupola and its vane
        c.outline(INK, ink);
        c.fill(0x2a3a3aff);
        let mut cup = vec![];
        for j in 0..=10 {
            let a = j as f32 / 10.0 * std::f32::consts::PI;
            cup.push((sx - a.cos() * 10.0 * z, sy - lh1 * z - a.sin() * 9.0 * z));
        }
        c.poly(&cup);
        c.stroke(0x1e1e22ff, ink);
        c.line(sx, sy - (lh1 + 9.0) * z, sx, sy - (lh1 + 17.0) * z);
        c.fill(0xd8b048ff);
        c.ell(sx, sy - (lh1 + 17.0) * z, 1.8 * z, 1.8 * z);
        if night {
            // the beam, turning: two wedges of light swept round
            let (lx, ly) = (sx, sy - (lh0 + 10.0) * z);
            c.outline(0, 0.0);
            c.alpha(0.5);
            c.glow(lx, ly, 26.0 * z, 0xfff0c0ff);
            c.alpha(1.0);
            // (shafts in the dark air: added over the night, which would
            // otherwise all but put them out, `night_layer`; a core inside
            // a wider, fainter sheath, so each has a soft edge)
            for k in 0..2 {
                let a = t * 0.7 + k as f32 * std::f32::consts::PI;
                let sa = a.sin();
                // fainter when pointing away from the eye
                let k2 = 0.2 + 0.25 * (0.5 + 0.5 * sa);
                for (spread, far, share) in [
                    (0.13, 300.0, 0.25),
                    (0.08, 280.0, 0.3),
                    (0.035, 260.0, 0.45),
                ] {
                    let far = far * z;
                    let p1 = (
                        lx + (a - spread).cos() * far,
                        ly + (a - spread).sin() * far * 0.5,
                    );
                    let p2 = (
                        lx + (a + spread).cos() * far,
                        ly + (a + spread).sin() * far * 0.5,
                    );
                    self.rays
                        .borrow_mut()
                        .push((vec![(lx, ly), p1, p2], 0xfff0c0ff, k2 * share));
                }
            }
            lights.push((lx, ly, 220.0, 0xffe0a0ff));
        }
        c.outline(INK, ink);
    }

    /// A kiosk of green iron and glass on the promenade: eight panes under
    /// a little dome with a finial, a striped blind half down, its wares in
    /// the window; lit from within at night.
    pub(super) fn vela_kiosk(
        &self,
        c: &mut Canvas,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let ink = self.pix.max(z);
        let night = self.daylight().0 > 0.18;
        let iron = 0x2e5a44ff;
        c.outline(0, 0.0);
        c.fill(0x00000030);
        c.ell(sx + 2.0 * z, sy + 1.0 * z, 20.0 * z, 9.0 * z);
        c.outline(INK, ink);
        // the counter, then the glazed upper half
        Self::drum(c, sx, sy, 0.0, 16.0, 15.0, 15.0, iron, z);
        Self::drum(
            c,
            sx,
            sy,
            16.0,
            40.0,
            14.0,
            14.0,
            if night { 0xe8b060ff } else { 0x4a6a74ff },
            z,
        );
        c.outline(0, 0.0);
        // the panes' glazing bars
        c.stroke(iron, 1.4 * ink);
        for j in 0..=6 {
            let a = j as f32 / 6.0 * std::f32::consts::PI;
            let px = sx - a.cos() * 14.0 * z;
            let py = sy + a.sin() * 7.0 * z;
            c.line(px, py - 16.0 * z, px, py - 40.0 * z);
        }
        // wares on the counter: coconuts, bottles of juice
        for i in 0..4 {
            let px = sx - 8.0 * z + i as f32 * 5.0 * z;
            c.fill([0x6a4a2aff, 0xe8a02aff, 0x4a8a3aff, 0xd84a3aff][(i + style as usize) % 4]);
            c.ell(px, sy - 18.0 * z + 4.0 * z, 2.2 * z, 2.2 * z);
        }
        // the blind, striped
        let (a, b) = if style % 2 == 0 {
            (0xc83a2aff, 0xf0ece0ff)
        } else {
            (0x2a5aa8ff, 0xf0ece0ff)
        };
        for j in 0..6 {
            let (a0, a1) = (
                j as f32 / 6.0 * std::f32::consts::PI,
                (j + 1) as f32 / 6.0 * std::f32::consts::PI,
            );
            let p = |ang: f32, h: f32, r: f32| {
                (sx - ang.cos() * r * z, sy - h * z + ang.sin() * r * 0.5 * z)
            };
            c.outline(INK, ink);
            c.fill(if j % 2 == 0 { a } else { b });
            c.poly(&[
                p(a0, 40.0, 14.5),
                p(a1, 40.0, 14.5),
                p(a1, 33.0, 17.0),
                p(a0, 33.0, 17.0),
            ]);
        }
        // the dome and the finial
        c.outline(INK, ink);
        c.fill(iron);
        let mut dome = vec![];
        for j in 0..=10 {
            let a = j as f32 / 10.0 * std::f32::consts::PI;
            dome.push((sx - a.cos() * 15.0 * z, sy - 40.0 * z - a.sin() * 11.0 * z));
        }
        c.poly(&dome);
        c.outline(0, 0.0);
        c.fill(0x5a8a6a90);
        c.ell(sx - 5.0 * z, sy - 47.0 * z, 4.0 * z, 3.0 * z);
        c.stroke(iron, ink);
        c.line(sx, sy - 51.0 * z, sx, sy - 58.0 * z);
        c.fill(0xd8b048ff);
        c.ell(sx, sy - 58.0 * z, 1.6 * z, 1.6 * z);
        if night {
            lights.push((sx, sy - 28.0 * z, 90.0, 0xffb060ff));
        }
        c.outline(INK, ink);
    }

    /// The bandstand in the park: an octagon of white iron posts on a
    /// raised stone floor, lace in the arches between them, under a roof of
    /// green copper; a lamp hung within, lit at night.
    pub(super) fn vela_bandstand(
        &self,
        c: &mut Canvas,
        sx: f32,
        sy: f32,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let ink = self.pix.max(z);
        let night = self.daylight().0 > 0.18;
        let (r, floor, eave) = (44.0f32, 10.0f32, 58.0f32);
        let post = |c: &mut Canvas, a: f32| {
            let (px, py) = (sx - a.cos() * r * z, sy - floor * z + a.sin() * r * 0.5 * z);
            c.stroke(0xe8e4dcff, 2.2 * ink);
            c.line(px, py, px, py - (eave - floor) * z);
        };
        // the floor: a stone drum with steps
        c.outline(INK, ink);
        Self::drum(c, sx, sy, 0.0, floor, r + 4.0, r + 3.0, 0x9a948aff, z);
        c.fill(0xb8b0a4ff);
        c.ell(sx, sy - floor * z, (r + 3.0) * z, (r + 3.0) * 0.5 * z);
        // the back posts
        for j in 0..=8 {
            let a = j as f32 / 8.0 * std::f32::consts::TAU;
            if a.sin() < 0.0 {
                post(c, a);
            }
        }
        if night {
            let (lx, ly) = (sx, sy - (eave - 12.0) * z);
            c.outline(0, 0.0);
            c.alpha(0.45);
            c.glow(lx, ly, 18.0 * z, 0xffc070ff);
            c.alpha(1.0);
            lights.push((lx, ly, 150.0, 0xffb060ff));
        }
        c.outline(INK, ink);
        c.fill(if night { 0xffe0a0ff } else { 0x5a5a50ff });
        c.ell(sx, sy - (eave - 12.0) * z, 3.0 * z, 3.5 * z);
        // the front posts, and the lace between them
        for j in 0..8 {
            let a0 = j as f32 / 8.0 * std::f32::consts::TAU;
            let a1 = (j + 1) as f32 / 8.0 * std::f32::consts::TAU;
            if a0.sin() >= 0.0 || a1.sin() > 0.0 {
                let p0 = (
                    sx - a0.cos() * r * z,
                    sy - eave * z + a0.sin() * r * 0.5 * z,
                );
                let p1 = (
                    sx - a1.cos() * r * z,
                    sy - eave * z + a1.sin() * r * 0.5 * z,
                );
                let m = ((p0.0 + p1.0) / 2.0, (p0.1 + p1.1) / 2.0 + 6.0 * z);
                c.stroke(0xe8e4dcff, ink);
                c.line(p0.0, p0.1 + 2.0 * z, m.0, m.1);
                c.line(m.0, m.1, p1.0, p1.1 + 2.0 * z);
            }
        }
        for j in 0..=8 {
            let a = j as f32 / 8.0 * std::f32::consts::TAU;
            if a.sin() >= 0.0 {
                post(c, a);
            }
        }
        // the roof: eight facets to a lantern, green copper
        c.outline(INK, ink);
        let apex = (sx, sy - (eave + 30.0) * z);
        for j in 0..8 {
            let a0 = j as f32 / 8.0 * std::f32::consts::TAU;
            let a1 = (j + 1) as f32 / 8.0 * std::f32::consts::TAU;
            let p0 = (
                sx - a0.cos() * (r + 6.0) * z,
                sy - eave * z + a0.sin() * (r + 6.0) * 0.5 * z,
            );
            let p1 = (
                sx - a1.cos() * (r + 6.0) * z,
                sy - eave * z + a1.sin() * (r + 6.0) * 0.5 * z,
            );
            let lit = (a0 + a1) / 2.0;
            let k = 0.75 + 0.3 * (lit + 2.4).cos().max(-0.5);
            c.fill(shade(0x3e8a6aff, k));
            c.poly(&[p0, p1, apex]);
        }
        c.fill(0xe8e4dcff);
        c.rect(apex.0 - 3.0 * z, apex.1 - 6.0 * z, 6.0 * z, 6.0 * z);
        c.fill(0xd8b048ff);
        c.ell(apex.0, apex.1 - 8.0 * z, 2.0 * z, 2.0 * z);
    }

    /// A terracotta urn on a little plinth, an agave in it.
    pub(super) fn vela_urn(&self, c: &mut Canvas, sx: f32, sy: f32, z: f32) {
        let ink = self.pix.max(z);
        c.outline(0, 0.0);
        c.fill(0x00000030);
        c.ell(sx + 2.0 * z, sy + 1.0 * z, 12.0 * z, 5.0 * z);
        c.outline(INK, ink);
        c.fill(0xb8b0a0ff);
        c.poly(&[
            (sx - 9.0 * z, sy),
            (sx, sy + 4.5 * z),
            (sx + 9.0 * z, sy),
            (sx + 9.0 * z, sy - 4.0 * z),
            (sx, sy + 0.5 * z),
            (sx - 9.0 * z, sy - 4.0 * z),
        ]);
        c.fill(0xd4ccbcff);
        c.poly(&[
            (sx - 9.0 * z, sy - 4.0 * z),
            (sx, sy - 8.5 * z),
            (sx + 9.0 * z, sy - 4.0 * z),
            (sx, sy + 0.5 * z),
        ]);
        // the urn: a swelling bowl, a rolled lip
        let base = sy - 6.0 * z;
        let mut pts = vec![];
        for j in 0..=10 {
            let t = j as f32 / 10.0;
            let w = 5.0 + 4.5 * (t * std::f32::consts::PI).sin();
            pts.push((sx - w * z, base - t * 15.0 * z));
        }
        for j in (0..=10).rev() {
            let t = j as f32 / 10.0;
            let w = 5.0 + 4.5 * (t * std::f32::consts::PI).sin();
            pts.push((sx + w * z, base - t * 15.0 * z));
        }
        c.fill(0xa8562eff);
        c.poly(&pts);
        c.outline(0, 0.0);
        c.fill(0x5a2a1460);
        c.poly(&[
            (sx + 2.0 * z, base),
            (sx + 5.0 * z, base),
            (sx + 9.5 * z, base - 7.5 * z),
            (sx + 5.0 * z, base - 15.0 * z),
            (sx + 3.0 * z, base - 15.0 * z),
        ]);
        c.fill(0xe8905060);
        c.ell(sx - 4.0 * z, base - 8.0 * z, 1.8 * z, 4.0 * z);
        c.outline(INK, ink);
        c.fill(0xb8663aff);
        c.ell(sx, base - 15.0 * z, 6.5 * z, 2.6 * z);
        // the agave: stiff grey-green blades fanned up and out
        c.outline(0, 0.0);
        for i in 0..9 {
            let a = -1.25 + i as f32 / 8.0 * 2.5;
            let len = (16.0 - a.abs() * 4.0) * z;
            let (bx, by) = (sx + a * 2.0 * z, base - 15.0 * z);
            let (ex, ey) = (bx + a.sin() * len, by - a.cos() * len);
            c.fill([0x5a7a5aff, 0x4a6a4eff, 0x6a8a62ff][i % 3]);
            c.poly(&[(bx - 1.6 * z, by), (ex, ey), (bx + 1.6 * z, by)]);
        }
        c.outline(INK, ink);
    }
}
