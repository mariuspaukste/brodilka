//! The look of Shabwa's tower houses, after the stone cities of the Yemeni
//! highlands: dressed brown stone storey on storey (the upper storeys a
//! little darker, as if of fired brick), each storey marked off by a band
//! of white gypsum, windows framed in white with a coloured fanlight (a
//! qamariya) in the arch above, and a flat roof behind a white parapet
//! stepped along its top and rising to a horn at each corner.

use super::*;

/// white gypsum, lime-plastered
const GYPSUM: u32 = 0xece6d8ff;
/// the coloured glass of the fanlights
const GLASS: [u32; 4] = [0xc8302aff, 0x2a5ab0ff, 0xe8b830ff, 0x3a9a4aff];

impl Game {
    /// The white gypsum and the windows on one outward face of a tower
    /// house: `at(u, h)` is a point on the face, u from 0 to 32 along it and
    /// h up from the ground in pixels (at zoom 1); `storeys` high.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tower_face(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        at: &dyn Fn(f32, f32) -> (f32, f32),
        storeys: u8,
        windows: bool,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let ink = self.pix.max(z);
        let st = STOREY_PX;
        let top = st * storeys as f32;
        let quad = |c: &mut Canvas, u0: f32, u1: f32, h0: f32, h1: f32| {
            c.poly(&[at(u0, h0), at(u1, h0), at(u1, h1), at(u0, h1)]);
        };
        c.outline(0, 0.0);
        // the upper storeys darker, of brick
        if storeys > 1 {
            c.fill(0x4a201430);
            quad(c, 0.0, 32.0, st, top);
        }
        // a white band at each storey, a little zigzag of gypsum along it,
        // and a broad one under the parapet
        for k in 1..=storeys {
            let h = k as f32 * st - if k == storeys { 4.0 } else { 1.5 };
            c.fill(GYPSUM);
            quad(c, 0.0, 32.0, h, h + if k == storeys { 4.0 } else { 2.0 });
            if k < storeys {
                c.stroke(0xd8d0c0ff, ink);
                for i in 0..8 {
                    let u = i as f32 * 4.0;
                    let (a, b) = (at(u, h + 2.0), at(u + 2.0, h + 4.0));
                    let d = at(u + 4.0, h + 2.0);
                    c.line(a.0, a.1, b.0, b.1);
                    c.line(b.0, b.1, d.0, d.1);
                }
            }
        }
        if !windows {
            return;
        }
        // the windows: one in the middle of the face on every storey, but
        // the ground floor's (shuttered, for the stores)
        let dark = self.daylight().0;
        for k in 0..storeys {
            let b = k as f32 * st;
            let lit = dark > 0.18 && (x * 5 + y * 3 + k as i32) % 3 != 0;
            let (u0, u1) = (11.0, 21.0);
            let (h0, h1) = if k == 0 {
                (b + 14.0, b + 24.0)
            } else {
                (b + 9.0, b + 24.0)
            };
            // the white frame
            c.fill(GYPSUM);
            quad(c, u0 - 2.0, u1 + 2.0, h0 - 2.0, h1 + 7.0);
            // the window: dark wooden shutters, or lamplight
            c.fill(if lit { 0xe8a040ff } else { 0x2a1a12ff });
            quad(c, u0, u1, h0, h1);
            if !lit {
                c.stroke(0x4a3020ff, ink);
                let (a, bq) = (at(16.0, h0), at(16.0, h1));
                c.line(a.0, a.1, bq.0, bq.1);
            }
            if k > 0 {
                // the qamariya: a half-round fanlight of coloured glass
                // over the window, in a white tracery
                let (cu, ch) = (16.0, h1 + 0.8);
                let n = 4;
                for s in 0..n {
                    let a0 = std::f32::consts::PI * s as f32 / n as f32;
                    let a1 = std::f32::consts::PI * (s + 1) as f32 / n as f32;
                    let r = 4.6;
                    c.fill(GLASS[(s + (x + y + k as i32) as usize) % 4]);
                    c.poly(&[
                        at(cu, ch),
                        at(cu + r * a0.cos(), ch + r * a0.sin()),
                        at(cu + r * a1.cos(), ch + r * a1.sin()),
                    ]);
                }
                c.stroke(GYPSUM, ink);
                let (l, rr) = (at(cu - 5.0, ch), at(cu + 5.0, ch));
                c.line(l.0, l.1, rr.0, rr.1);
            }
            if lit {
                let (gx, gy) = at(16.0, (h0 + h1) / 2.0);
                c.alpha(0.3);
                c.glow(gx, gy, 9.0 * z, 0xffa040ff);
                c.alpha(1.0);
                lights.push((gx, gy, 18.0, 0xffa050ff));
            }
        }
        c.outline(INK, ink);
    }

    /// A tower house's flat roof: a terrace of mud plaster behind a white
    /// parapet, stepped along its top, a horn rising at each corner, and
    /// the little whitewashed head of the stair. True when drawn.
    pub(super) fn tower_roof(&self, c: &mut Canvas, b: &Building, z: f32, a: f32) -> bool {
        if !matches!(b.style, WALL_TOWERHOUSE | WALL_SALT | WALL_REDROCK) {
            return false;
        }
        let ink = self.pix.max(z);
        let (bw, bh) = (b.w - 1, b.h - 1);
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32;
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let sp = |x: f32, y: f32, h: f32| {
            let (p, q) = self.to_screen(x, y);
            (p, q - h - floor)
        };
        let (x0, y0, x1, y1) = (
            b.x as f32 - 0.5,
            b.y as f32 - 0.5,
            (b.x + bw) as f32 + 0.5,
            (b.y + bh) as f32 + 0.5,
        );
        if a < 1.0 {
            c.alpha(a);
        }
        let deck = [
            sp(x0, y0, eave),
            sp(x1, y0, eave),
            sp(x1, y1, eave),
            sp(x0, y1, eave),
        ];
        c.outline(INK, ink);
        self.pat(c, TEX_HAMADA, eave + floor);
        c.poly(&deck);
        c.outline(0, 0.0);
        c.fill(match b.style {
            WALL_SALT => 0xf0f4f8c0,
            WALL_REDROCK => 0xa04c30b0,
            _ => 0xa0805838,
        });
        c.poly(&deck);
        // the head of the stair, whitewashed, its door dark
        let (ux0, uy0, ux1, uy1) = (x0 + 0.5, y0 + 0.5, x0 + 1.7, y0 + 1.6);
        let uh = 15.0 * z;
        c.outline(INK, ink);
        for (q, k) in [
            (
                [
                    sp(ux0, uy1, eave),
                    sp(ux1, uy1, eave),
                    sp(ux1, uy1, eave + uh),
                    sp(ux0, uy1, eave + uh),
                ],
                0.86,
            ),
            (
                [
                    sp(ux1, uy0, eave),
                    sp(ux1, uy1, eave),
                    sp(ux1, uy1, eave + uh),
                    sp(ux1, uy0, eave + uh),
                ],
                0.7,
            ),
            (
                [
                    sp(ux0, uy0, eave + uh),
                    sp(ux1, uy0, eave + uh),
                    sp(ux1, uy1, eave + uh),
                    sp(ux0, uy1, eave + uh),
                ],
                1.0,
            ),
        ] {
            c.fill(shade(GYPSUM, k));
            c.poly(&q);
        }
        c.outline(0, 0.0);
        c.fill(0x2a1a10ff);
        let (dxa, dya) = sp(ux0 + 0.6, uy1, eave);
        c.rect(dxa - 3.0 * z, dya - 11.0 * z, 6.0 * z, 9.0 * z);
        // the parapet: the back runs first, the front ones last
        let ph = 8.0 * z;
        let th = 0.12;
        let run = |c: &mut Canvas, p: (f32, f32), q: (f32, f32), k: f32| {
            let quad = [
                sp(p.0, p.1, eave),
                sp(q.0, q.1, eave),
                sp(q.0, q.1, eave + ph),
                sp(p.0, p.1, eave + ph),
            ];
            c.outline(INK, ink);
            c.fill(shade(GYPSUM, k));
            c.poly(&quad);
            c.outline(0, 0.0);
            // stepped crenels along the top
            let n = (((q.0 - p.0).abs() + (q.1 - p.1).abs()) * 3.0) as i32;
            c.fill(shade(GYPSUM, k));
            for i in 0..n {
                let f0 = (i as f32 + 0.2) / n as f32;
                let f1 = (i as f32 + 0.8) / n as f32;
                let fm = (f0 + f1) / 2.0;
                let pt = |f: f32, h: f32| {
                    sp(p.0 + (q.0 - p.0) * f, p.1 + (q.1 - p.1) * f, eave + ph + h)
                };
                c.poly(&[pt(f0, 0.0), pt(f1, 0.0), pt(fm, 4.0 * z)]);
            }
        };
        run(c, (x0 + th, y0 + th), (x1 - th, y0 + th), 0.72);
        run(c, (x0 + th, y0 + th), (x0 + th, y1 - th), 0.86);
        // the life of the roof, between its back walls and its front
        self.roof_life(c, b, (x0, y0, x1, y1), eave, &sp, z);
        run(c, (x1 - th, y0 + th), (x1 - th, y1 - th), 0.66);
        run(c, (x0 + th, y1 - th), (x1 - th, y1 - th), 1.0);
        // a rug or two put out to air over the front parapet
        self.roof_rugs(c, b, (x0, y0, x1, y1), eave + ph, &sp, z);
        // and kites wheeling high over the tallest
        if b.storeys() >= 4 {
            self.kites(c, b, eave, &sp, z);
        }
        // a horn at each corner: a little white pinnacle
        for (u, v) in [
            (x0 + th, y0 + th),
            (x1 - th, y0 + th),
            (x0 + th, y1 - th),
            (x1 - th, y1 - th),
        ] {
            let (hx, hy) = sp(u, v, eave + ph);
            c.outline(INK, ink);
            c.fill(GYPSUM);
            c.poly(&[
                (hx - 3.0 * z, hy),
                (hx + 3.0 * z, hy),
                (hx + 1.5 * z, hy - 9.0 * z),
                (hx, hy - 12.0 * z),
                (hx - 1.5 * z, hy - 9.0 * z),
            ]);
        }
        if a < 1.0 {
            c.alpha(1.0);
        }
        c.outline(INK, ink);
        true
    }

    /// What goes on on a tower house's roof, where the household lives
    /// half the day: washing on a line between two poles, flapping; water
    /// jars in a huddle; dates or chillies drying on a mat; pots of basil
    /// along the parapet; a pigeon loft, its birds about it. Each house has
    /// its own few.
    #[allow(clippy::too_many_arguments)]
    fn roof_life(
        &self,
        c: &mut Canvas,
        b: &Building,
        (x0, y0, x1, y1): (f32, f32, f32, f32),
        eave: f32,
        sp: &dyn Fn(f32, f32, f32) -> (f32, f32),
        z: f32,
    ) {
        let ink = self.pix.max(z);
        let hv = |k: i32| h2(b.x, b.y, k);
        let t = self.clock;
        // the deck's free part: east of the stair head, or south of it
        let (ax0, ay0, ax1, ay1) = (x0 + 0.45, y0 + 0.45, x1 - 0.45, y1 - 0.45);
        // a mat of dates (brown) or chillies (red) drying in the sun
        if hv(1) < 0.7 {
            let (mx, my) = (ax0 + 0.3 + hv(2) * 0.8, ay1 - 0.9);
            let col = if hv(3) < 0.5 { 0x6a2a14ff } else { 0xb8281aff };
            c.outline(INK, ink);
            c.fill(0xb89a62ff);
            c.poly(&[
                sp(mx, my, eave),
                sp(mx + 1.1, my, eave),
                sp(mx + 1.1, my + 0.7, eave),
                sp(mx, my + 0.7, eave),
            ]);
            c.outline(0, 0.0);
            c.fill(col);
            for i in 0..14 {
                let (u, v) = (
                    mx + 0.1 + h2(b.x + i, b.y, 5) * 0.9,
                    my + 0.1 + h2(b.x, b.y + i, 6) * 0.5,
                );
                let (px, py) = sp(u, v, eave + 0.5 * z);
                c.rect(px - ink, py - ink, 2.0 * ink, 1.5 * ink);
            }
        }
        // water jars, in a huddle by the back wall
        if hv(4) < 0.9 {
            let (jx, jy) = (ax1 - 0.3 - hv(5) * 1.5, ay0 + 0.15);
            for k in 0..(2 + (hv(6) * 3.0) as i32) {
                let (u, v) = (jx - k as f32 * 0.4, jy + (k % 2) as f32 * 0.3);
                let (px, py) = sp(u, v, eave);
                let r = (6.0 + h2(b.x + k, b.y, 8) * 2.0) * z;
                c.outline(INK, ink);
                c.fill(0x9a5a34ff);
                c.ell(px, py - r * 1.2, r, r * 1.25);
                c.fill(0x7a4426ff);
                c.rect(px - r * 0.45, py - r * 2.6, r * 0.9, r * 0.5);
                c.outline(0, 0.0);
                c.fill(0xffffff28);
                c.ell(px - r * 0.35, py - r * 1.5, r * 0.3, r * 0.5);
            }
        }
        // pots of basil along the side
        if hv(7) < 0.65 {
            for k in 0..3 {
                let (u, v) = (ax0 + 0.05, ay0 + 1.5 + k as f32 * 0.45);
                if v > ay1 {
                    break;
                }
                let (px, py) = sp(u, v, eave);
                c.outline(INK, ink);
                c.fill(0xa8603aff);
                c.rect(px - 2.5 * z, py - 5.0 * z, 5.0 * z, 5.0 * z);
                c.fill(0x3a6a2aff);
                c.ell(px, py - 7.0 * z, 4.0 * z, 3.0 * z);
                c.outline(0, 0.0);
            }
        }
        // the sitting place: a rug laid out with cushions round it, a brass
        // tray and the coffee pot on it, where the family takes the cool of
        // the evening
        if hv(16) < 0.8 {
            let (rx, ry) = (ax0 + 1.5 + hv(17) * (ax1 - ax0 - 3.2).max(0.0), ay0 + 1.3);
            let (rw, rh) = (1.3, 1.0);
            let rug = [0x8a1c14ffu32, 0x2a2a5aff, 0x6a2a4aff][(hv(18) * 3.0) as usize % 3];
            c.outline(INK, ink);
            c.fill(0xd8a838ff);
            c.poly(&[
                sp(rx, ry, eave),
                sp(rx + rw, ry, eave),
                sp(rx + rw, ry + rh, eave),
                sp(rx, ry + rh, eave),
            ]);
            c.outline(0, 0.0);
            c.fill(rug);
            c.poly(&[
                sp(rx + 0.08, ry + 0.08, eave),
                sp(rx + rw - 0.08, ry + 0.08, eave),
                sp(rx + rw - 0.08, ry + rh - 0.08, eave),
                sp(rx + 0.08, ry + rh - 0.08, eave),
            ]);
            // the cushions, along its back and its left
            let cush = [0x2a6a4aff, 0xb8382aff, 0xd8a838ff, 0x2a3a7aff];
            let mut k = 0;
            for (u, v) in [
                (rx + 0.25, ry + 0.12),
                (rx + 0.65, ry + 0.12),
                (rx + 1.05, ry + 0.12),
                (rx + 0.12, ry + 0.5),
                (rx + 0.12, ry + 0.85),
            ] {
                let (px, py) = sp(u, v, eave);
                c.outline(INK, ink);
                c.fill(cush[(k + (hv(19) * 4.0) as usize) % 4]);
                c.ell(px, py - 3.0 * z, 6.0 * z, 3.5 * z);
                c.outline(0, 0.0);
                k += 1;
            }
            // the tray and the pot
            let (px, py) = sp(rx + rw * 0.55, ry + rh * 0.55, eave);
            c.outline(INK, ink);
            c.fill(0xc89a48ff);
            c.ell(px, py - 2.0 * z, 7.0 * z, 3.5 * z);
            c.fill(0xb8863aff);
            c.ell(px + 1.0 * z, py - 6.0 * z, 2.5 * z, 3.5 * z);
            c.poly(&[
                (px + 3.0 * z, py - 7.0 * z),
                (px + 6.0 * z, py - 10.0 * z),
                (px + 4.0 * z, py - 6.0 * z),
            ]);
            c.outline(0, 0.0);
            for j in 0..3 {
                c.fill(0xe8e0c8ff);
                c.rect(
                    px - 5.0 * z + j as f32 * 2.5 * z,
                    py - 4.0 * z,
                    1.6 * z,
                    1.6 * z,
                );
            }
            // and over it, as often as not, an awning on four poles
            if hv(20) < 0.6 {
                let hh = 30.0 * z;
                let (cx0, cy0, cx1, cy1) = (rx - 0.05, ry - 0.05, rx + rw + 0.05, ry + rh + 0.05);
                let sag = (t * 1.7 + b.x as f32).sin() * 1.0 * z;
                let corners = [(cx0, cy0), (cx1, cy0), (cx1, cy1), (cx0, cy1)];
                for &(u, v) in &corners[..2] {
                    c.ink_line(sp(u, v, eave), sp(u, v, eave + hh), 0x5a3a22ff, 1.3 * ink);
                }
                let (ca, cb) = [
                    (0xe8e0ccffu32, 0x2a6a4aff),
                    (0xe8e0ccff, 0xa82a1eff),
                    (0xd8a838ff, 0x2a3a7aff),
                ][(hv(21) * 3.0) as usize % 3];
                let stripes = 6;
                for k in 0..stripes {
                    let (f0, f1) = (k as f32 / stripes as f32, (k + 1) as f32 / stripes as f32);
                    let u = |f: f32| cx0 + (cx1 - cx0) * f;
                    let q = [
                        sp(u(f0), cy0, eave + hh),
                        sp(u(f1), cy0, eave + hh),
                        sp(u(f1), cy1, eave + hh - 3.0 * z),
                        sp(u(f0), cy1, eave + hh - 3.0 * z),
                    ];
                    let q = [q[0], q[1], (q[2].0, q[2].1 + sag), (q[3].0, q[3].1 + sag)];
                    c.outline(if k == 0 || k == stripes - 1 { INK } else { 0 }, ink);
                    c.fill(if k % 2 == 0 { ca } else { cb });
                    c.poly(&q);
                }
                c.outline(0, 0.0);
                // the valance along its front
                c.fill(cb);
                let (a, e) = (
                    sp(cx0, cy1, eave + hh - 3.0 * z),
                    sp(cx1, cy1, eave + hh - 3.0 * z),
                );
                c.poly(&[
                    (a.0, a.1 + sag),
                    (e.0, e.1 + sag),
                    (e.0, e.1 + sag + 4.0 * z),
                    (a.0, a.1 + sag + 4.0 * z),
                ]);
                for &(u, v) in &corners[2..] {
                    c.ink_line(
                        sp(u, v, eave),
                        sp(u, v, eave + hh - 3.0 * z),
                        0x5a3a22ff,
                        1.3 * ink,
                    );
                }
            }
        }
        // a brazier of clay in a corner, its coals glowing: coffee on the
        // boil, or frankincense, its smoke going up
        if hv(25) < 0.4 {
            let (bx_, by_) = (ax1 - 0.2, ay1 - 0.15 - hv(26) * 0.8);
            let (px, py) = sp(bx_, by_, eave);
            c.outline(INK, ink);
            c.fill(0x5a3a26ff);
            c.poly(&[
                (px - 5.0 * z, py - 7.0 * z),
                (px + 5.0 * z, py - 7.0 * z),
                (px + 3.0 * z, py),
                (px - 3.0 * z, py),
            ]);
            c.outline(0, 0.0);
            let glow = 0.75 + 0.25 * (t * 7.0 + b.x as f32).sin();
            c.fill(with_a(0xff7a20ff, glow));
            c.ell(px, py - 7.0 * z, 4.0 * z, 1.6 * z);
            c.fill(with_a(0xffd060ff, glow));
            c.ell(px, py - 7.3 * z, 2.0 * z, 0.8 * z);
            self.smoke
                .borrow_mut()
                .push((px, py - 8.0 * z, 0.55, super::light::SMOKE_TORCH));
        }
        // a pigeon loft, whitewashed, its birds on its roof
        if hv(9) > 0.6 {
            let (lx, ly) = (ax1 - 0.6, ay1 - 0.5);
            let hh = 10.0 * z;
            c.outline(INK, ink);
            c.fill(0xd8d0c0ff);
            c.poly(&[
                sp(lx - 0.35, ly + 0.3, eave),
                sp(lx + 0.35, ly + 0.3, eave),
                sp(lx + 0.35, ly + 0.3, eave + hh),
                sp(lx - 0.35, ly + 0.3, eave + hh),
            ]);
            c.fill(0xb8b0a0ff);
            c.poly(&[
                sp(lx + 0.35, ly - 0.3, eave),
                sp(lx + 0.35, ly + 0.3, eave),
                sp(lx + 0.35, ly + 0.3, eave + hh),
                sp(lx + 0.35, ly - 0.3, eave + hh),
            ]);
            c.fill(0xece6d8ff);
            c.poly(&[
                sp(lx - 0.35, ly - 0.3, eave + hh),
                sp(lx + 0.35, ly - 0.3, eave + hh),
                sp(lx + 0.35, ly + 0.3, eave + hh),
                sp(lx - 0.35, ly + 0.3, eave + hh),
            ]);
            c.outline(0, 0.0);
            c.fill(0x1a1410ff);
            for k in 0..3 {
                let (px, py) = sp(lx - 0.22 + k as f32 * 0.22, ly + 0.3, eave + hh * 0.55);
                c.rect(px - 1.2 * z, py - 1.5 * z, 2.4 * z, 2.4 * z);
            }
            for k in 0..3 {
                let bob = ((t * 3.0 + k as f32 * 1.7).sin() * 0.8).max(0.0) * z;
                let (px, py) = sp(lx - 0.2 + k as f32 * 0.2, ly, eave + hh);
                c.fill(0x8a8c98ff);
                c.ell(px, py - 2.0 * z - bob, 2.2 * z, 1.6 * z);
                c.fill(0x6a6c78ff);
                c.ell(px + 1.6 * z, py - 3.2 * z - bob, 1.1 * z, 1.1 * z);
            }
        }
        // washing on a line between two poles, flapping in the wind
        if hv(11) < 0.85 {
            let vy = ay0 + 1.0 + hv(12) * (ay1 - ay0 - 1.4).max(0.0);
            let (u0, u1) = (ax0 + 1.3, ax1);
            if u1 - u0 > 1.0 {
                let ph = 34.0 * z;
                c.outline(INK, ink);
                for u in [u0, u1] {
                    let (a, e) = (sp(u, vy, eave), sp(u, vy, eave + ph));
                    c.ink_line(a, e, 0x5a3a22ff, 1.4 * ink);
                }
                let (a, e) = (
                    sp(u0, vy, eave + ph - 2.0 * z),
                    sp(u1, vy, eave + ph - 2.0 * z),
                );
                c.outline(0, 0.0);
                c.stroke(0x2a2018ff, 0.8 * ink);
                c.line(a.0, a.1, e.0, e.1);
                let cloths = [
                    0xe8e4dcffu32,
                    0x2a3a7aff,
                    0xa82a1eff,
                    0xd8a838ff,
                    0x2a6a4aff,
                    0xe8e4dcff,
                ];
                let n = ((u1 - u0) / 0.6) as i32;
                for k in 0..n {
                    let f = (k as f32 + 0.5) / n as f32;
                    let u = u0 + (u1 - u0) * f;
                    let w = 0.2 + h2(b.x + k, b.y, 13) * 0.12;
                    let len = (13.0 + h2(b.x, b.y + k, 14) * 13.0) * z;
                    let flap = (t * 2.3 + k as f32).sin() * 2.5 * z;
                    let top = eave + ph - 2.0 * z;
                    let (p0, p1) = (sp(u - w, vy, top), sp(u + w, vy, top));
                    let col = cloths[(h2(b.x + k, b.y + 3, 15) * 6.0) as usize % 6];
                    let lo = |p: (f32, f32), dx: f32, f: f32| (p.0 + flap * f + dx, p.1 + len * f);
                    c.outline(INK, ink);
                    c.fill(col);
                    match (h2(b.x + k, b.y, 16) * 3.0) as i32 {
                        // a robe, long, flaring to its hem
                        0 => c.poly(&[p0, p1, lo(p1, 2.0 * z, 1.25), lo(p0, -2.0 * z, 1.25)]),
                        // a shirt, its sleeves out to either side
                        1 => {
                            c.poly(&[p0, p1, lo(p1, 0.0, 0.8), lo(p0, 0.0, 0.8)]);
                            c.poly(&[
                                p0,
                                lo(p0, -4.0 * z, 0.15),
                                lo(p0, -4.0 * z, 0.4),
                                lo(p0, 0.0, 0.35),
                            ]);
                            c.poly(&[
                                p1,
                                lo(p1, 4.0 * z, 0.15),
                                lo(p1, 4.0 * z, 0.4),
                                lo(p1, 0.0, 0.35),
                            ]);
                        }
                        // a cloth, folded over the line, a stripe across it
                        _ => {
                            c.poly(&[p0, p1, lo(p1, 0.0, 0.6), lo(p0, 0.0, 0.6)]);
                            c.outline(0, 0.0);
                            c.fill(shade(col, 0.6));
                            c.poly(&[
                                lo(p0, 0.0, 0.35),
                                lo(p1, 0.0, 0.35),
                                lo(p1, 0.0, 0.45),
                                lo(p0, 0.0, 0.45),
                            ]);
                        }
                    }
                    c.outline(0, 0.0);
                    // the pegs
                    c.fill(0x3a2a1aff);
                    for p in [p0, p1] {
                        c.rect(p.0 - 0.6 * ink, p.1 - 1.5 * ink, 1.2 * ink, 2.2 * ink);
                    }
                }
            }
        }
    }

    /// Kites wheeling high over a tower: two dark birds on the wing,
    /// circling, now and then a wingbeat.
    fn kites(
        &self,
        c: &mut Canvas,
        b: &Building,
        top: f32,
        sp: &dyn Fn(f32, f32, f32) -> (f32, f32),
        z: f32,
    ) {
        if h2(b.x, b.y, 31) > 0.3 {
            return;
        }
        let t = self.clock;
        let (cx, cy) = (b.x as f32 + b.w as f32 * 0.5, b.y as f32 + b.h as f32 * 0.5);
        for k in 0..2 {
            let a = t * (0.35 + 0.07 * k as f32) + k as f32 * 2.6 + h2(b.x, b.y, 32) * 6.0;
            let r = 2.2 + k as f32 * 0.9;
            let (u, v) = (cx + a.cos() * r, cy + a.sin() * r * 0.8);
            let (px, py) = sp(u, v, top + (70.0 + 12.0 * k as f32) * z);
            let beat = ((t * 9.0 + k as f32).sin() * 0.5 + 0.5)
                * if (t * 0.4 + k as f32).sin() > 0.6 {
                    1.0
                } else {
                    0.25
                };
            let span = 7.0 * z;
            let lift = (1.5 + 3.0 * beat) * z;
            c.outline(0, 0.0);
            c.stroke(0x1a120cff, 1.6 * self.pix.max(z));
            c.line(px - span, py - lift, px - span * 0.35, py);
            c.line(px - span * 0.35, py, px, py + 0.8 * z);
            c.line(px, py + 0.8 * z, px + span * 0.35, py);
            c.line(px + span * 0.35, py, px + span, py - lift);
        }
    }

    /// A rug or two put out to air over a tower house's front parapet,
    /// hanging down its face.
    #[allow(clippy::too_many_arguments)]
    fn roof_rugs(
        &self,
        c: &mut Canvas,
        b: &Building,
        (x0, _y0, x1, y1): (f32, f32, f32, f32),
        top: f32,
        sp: &dyn Fn(f32, f32, f32) -> (f32, f32),
        z: f32,
    ) {
        if h2(b.x, b.y, 21) > 0.55 {
            return;
        }
        let ink = self.pix.max(z);
        let rugs = [
            (0x8a1c14ffu32, 0x2a2a5aff, 0xe8b040ff),
            (0x2a2a5aff, 0xa83a1aff, 0xe8d8b0ff),
            (0xc87a2aff, 0x5a1a1aff, 0x2a3a6aff),
        ];
        let n = 1 + (h2(b.x, b.y, 22) * 2.0) as i32;
        for k in 0..n {
            let (f, bo, m) = rugs[(h2(b.x + k, b.y, 23) * 3.0) as usize % 3];
            let u = x0
                + 1.0
                + (x1 - x0 - 2.2) * (k as f32 + 0.5 + h2(b.x, b.y + k, 24) * 0.3) / n as f32;
            let (w, d) = (0.38, 26.0 * z);
            let yy = y1 + 0.02;
            let q = |a: f32, h: f32| sp(u + a, yy, top - h);
            c.outline(INK, ink);
            c.fill(bo);
            c.poly(&[q(-w, 0.0), q(w, 0.0), q(w, d), q(-w, d)]);
            c.outline(0, 0.0);
            c.fill(f);
            c.poly(&[
                q(-w + 0.06, 2.5 * z),
                q(w - 0.06, 2.5 * z),
                q(w - 0.06, d - 2.5 * z),
                q(-w + 0.06, d - 2.5 * z),
            ]);
            c.fill(m);
            for j in 0..3 {
                let hh = d * (0.25 + 0.25 * j as f32);
                c.poly(&[
                    q(0.0, hh - 3.0 * z),
                    q(0.1, hh),
                    q(0.0, hh + 3.0 * z),
                    q(-0.1, hh),
                ]);
            }
            // the fringe
            c.stroke(m, 0.8 * ink);
            for j in 0..6 {
                let a = -w + 0.05 + j as f32 * (2.0 * w - 0.1) / 5.0;
                let (p0, p1) = (q(a, d), q(a, d + 3.0 * z));
                c.line(p0.0, p0.1, p1.0, p1.1);
            }
        }
    }
}
