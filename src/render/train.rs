//! Drawing the railway (`world/railway.rs`) and its train (`game/train.rs`):
//! rails of steel on wooden sleepers, and the train itself, a dark green
//! steam locomotive at either end, red driving wheels and brass bands, a
//! chimney smoking at the head, and two maroon carriages lined in gold
//! between, their windows lit after dark.

use super::*;
use crate::game::train::{Car, CARS};
use light::SMOKE_FIRE;

const GREEN: u32 = 0x1e4030ff;
const IRON: u32 = 0x1c1c20ff;
const BRASS: u32 = 0xc8a040ff;
const MAROON: u32 = 0x6a1a1eff;
const ROOF: u32 = 0x34343aff;

impl Game {
    /// The rails on a tile: from its middle out toward each tile the line
    /// runs to, two lines of steel on three sleepers.
    pub(super) fn rails(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32) {
        let bits = self.map.rail[idx(x, y)];
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let at = |u: f32, v: f32| (sx + (u - v) * hw, sy + (u + v) * hh);
        let ink = self.pix.max(z);
        c.outline(0, 0.0);
        for (k, &(dx, dy)) in DIRS.iter().enumerate() {
            if bits & (1 << k) == 0 {
                continue;
            }
            let n = ((dx * dx + dy * dy) as f32).sqrt();
            let (ux, uy) = (dx as f32 / n, dy as f32 / n);
            let (px, py) = (-uy, ux);
            let reach = 0.5 * n;
            for j in 0..3 {
                let t = (j as f32 + 0.5) / 3.0 * reach;
                let (cx, cy) = (ux * t, uy * t);
                let q = |a: f32, b: f32| at(cx + ux * a + px * b, cy + uy * a + py * b);
                c.fill(0x4a3424ff);
                c.poly(&[q(-0.06, -0.3), q(0.06, -0.3), q(0.06, 0.3), q(-0.06, 0.3)]);
            }
            for b in [-0.17f32, 0.17] {
                let (a0, a1) = (
                    at(px * b, py * b),
                    at(ux * reach + px * b, uy * reach + py * b),
                );
                c.stroke(0x2a2a2eff, 2.2 * ink);
                c.line(a0.0, a0.1 + 0.6 * z, a1.0, a1.1 + 0.6 * z);
                c.stroke(0xa8b0b8ff, 1.2 * ink);
                c.line(a0.0, a0.1, a1.0, a1.1);
            }
        }
        c.outline(INK, ink);
    }

    /// One car of the train.
    pub(super) fn train_car(
        &self,
        c: &mut Canvas,
        k: usize,
        car: &Car,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let (tx, ty) = (car.x.round() as i32, car.y.round() as i32);
        let g = self.map.surface(tx, ty);
        // a locomotive faces out from the train's end it stands at
        let (ux, uy) = if k == 0 {
            (-car.hx, -car.hy)
        } else {
            (car.hx, car.hy)
        };
        let (px, py) = (-uy, ux);
        let pt = |a: f32, b: f32, h: f32| {
            let (sx, sy) = self.scr_h(car.x + ux * a + px * b, car.y + uy * a + py * b, g);
            (sx, sy - h * z)
        };
        let ink = self.pix.max(z);
        let night = self.lamps_lit();
        // a box along the car: a0..a1 along it, b0..b1 across, h0..h1 up
        let block =
            |c: &mut Canvas, a0: f32, a1: f32, b0: f32, b1: f32, h0: f32, h1: f32, col: u32| {
                c.outline(INK, ink);
                // the faces turned to the eye, each by its own light
                let faces = [
                    ((ux, uy), [(a1, b0), (a1, b1)]),
                    ((-ux, -uy), [(a0, b1), (a0, b0)]),
                    ((px, py), [(a1, b1), (a0, b1)]),
                    ((-px, -py), [(a0, b0), (a1, b0)]),
                ];
                for ((nx, ny), e) in faces {
                    if nx + ny <= 0.0 {
                        continue;
                    }
                    let k = 0.71 + 0.09 * (nx - ny);
                    c.fill(shade(col, k));
                    c.poly(&[
                        pt(e[0].0, e[0].1, h0),
                        pt(e[1].0, e[1].1, h0),
                        pt(e[1].0, e[1].1, h1),
                        pt(e[0].0, e[0].1, h1),
                    ]);
                }
                c.fill(col);
                c.poly(&[
                    pt(a0, b0, h1),
                    pt(a1, b0, h1),
                    pt(a1, b1, h1),
                    pt(a0, b1, h1),
                ]);
            };
        // the long side turned to the eye
        let side = if px + py > 0.0 { 0.28f32 } else { -0.28 };
        // a shadow under it
        c.outline(0, 0.0);
        c.fill(0x00000050);
        c.poly(&[
            pt(-0.8, -0.34, 0.0),
            pt(0.8, -0.34, 0.0),
            pt(0.8, 0.34, 0.0),
            pt(-0.8, 0.34, 0.0),
        ]);
        if car.loco {
            block(c, -0.75, 0.72, -0.25, 0.25, 3.0, 9.0, IRON);
            // the driving wheels, red, and the rod between them
            c.outline(INK, ink);
            for a in [-0.4f32, 0.0, 0.4] {
                let (wx, wy) = pt(a, side * 1.05, 6.0);
                c.fill(0xa82a1aff);
                c.ell(wx, wy, 5.0 * z, 4.5 * z);
                c.fill(0x3a0e0aff);
                c.ell(wx, wy, 1.6 * z, 1.5 * z);
            }
            c.outline(0, 0.0);
            c.stroke(0xb8b8b0ff, 1.5 * ink);
            let (r0, r1) = (pt(-0.4, side * 1.12, 7.0), pt(0.4, side * 1.12, 7.0));
            c.line(r0.0, r0.1, r1.0, r1.1);
            // the cab at the back, the boiler forward of it, the smokebox
            // at its front, the chimney and the dome on top
            block(c, -0.75, -0.3, -0.27, 0.27, 9.0, 33.0, GREEN);
            block(c, -0.78, -0.27, -0.3, 0.3, 33.0, 36.0, IRON);
            block(c, -0.3, 0.58, -0.21, 0.21, 9.0, 24.0, GREEN);
            block(c, 0.58, 0.72, -0.22, 0.22, 9.0, 24.0, IRON);
            block(c, 0.08, 0.2, -0.08, 0.08, 24.0, 29.0, BRASS);
            block(c, 0.46, 0.56, -0.06, 0.06, 24.0, 36.0, IRON);
            // brass bands round the boiler, and the cab's window
            c.outline(0, 0.0);
            c.stroke(BRASS, 1.2 * ink);
            for a in [-0.1f32, 0.25] {
                let (b0, b1) = (pt(a, side * 0.76, 9.5), pt(a, side * 0.76, 23.5));
                c.line(b0.0, b0.1, b1.0, b1.1);
            }
            c.fill(if night { 0xffc870ff } else { 0x22303aff });
            c.poly(&[
                pt(-0.66, side * 0.98, 22.0),
                pt(-0.4, side * 0.98, 22.0),
                pt(-0.4, side * 0.98, 30.0),
                pt(-0.66, side * 0.98, 30.0),
            ]);
            // the headlamp
            let (lx, ly) = pt(0.74, 0.0, 17.0);
            c.fill(if night { 0xfff0b0ff } else { 0xd8d0b0ff });
            c.ell(lx, ly, 2.4 * z, 2.4 * z);
            if night {
                c.alpha(0.4);
                c.glow(lx, ly, 14.0 * z, 0xffe0a0ff);
                c.alpha(1.0);
                lights.push((lx, ly, 120.0, 0xffe0a0ff));
            }
            if car.leading {
                let (cx, cy) = pt(0.51, 0.0, 38.0);
                self.smoke_from(tx, ty, cx, cy, 1.3, SMOKE_FIRE);
            }
        } else {
            block(c, -0.6, 0.6, -0.2, 0.2, 2.0, 7.0, IRON);
            c.outline(INK, ink);
            for a in [-0.45f32, -0.25, 0.25, 0.45] {
                let (wx, wy) = pt(a, side * 0.85, 4.0);
                c.fill(0x2a2a2eff);
                c.ell(wx, wy, 3.0 * z, 2.8 * z);
            }
            block(c, -0.76, 0.76, -0.28, 0.28, 7.0, 30.0, MAROON);
            block(c, -0.8, 0.8, -0.31, 0.31, 30.0, 34.0, ROOF);
            // its windows, a gold line under them, the door at each end
            c.outline(0, 0.0);
            c.stroke(BRASS, ink);
            let (g0, g1) = (pt(-0.74, side * 1.01, 13.0), pt(0.74, side * 1.01, 13.0));
            c.line(g0.0, g0.1, g1.0, g1.1);
            for j in 0..4 {
                let a = -0.48 + j as f32 * 0.32;
                c.fill(if night { 0xffd890ff } else { 0x2a3440ff });
                c.poly(&[
                    pt(a - 0.1, side * 1.01, 16.0),
                    pt(a + 0.1, side * 1.01, 16.0),
                    pt(a + 0.1, side * 1.01, 26.0),
                    pt(a - 0.1, side * 1.01, 26.0),
                ]);
            }
            if night {
                let (cx, cy) = pt(0.0, side, 20.0);
                lights.push((cx, cy, 70.0, 0xffc070ff));
            }
        }
        c.outline(INK, ink);
        let _ = CARS;
    }
}
