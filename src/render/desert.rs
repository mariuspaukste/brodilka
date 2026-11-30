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
        if b.style != WALL_TOWERHOUSE {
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
        c.fill(0xa0805838);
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
        run(c, (x1 - th, y0 + th), (x1 - th, y1 - th), 0.66);
        run(c, (x0 + th, y1 - th), (x1 - th, y1 - th), 1.0);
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
}
