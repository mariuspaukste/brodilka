//! Inner walls (`world/rooms.rs`): a low cut-away wall through the middle
//! of its tiles, in the house's own wall, with a timber or stone cap; and
//! the open doorway in it, a worn threshold between two cut ends.

use super::*;

impl Game {
    /// An inner wall or its doorway on tile (x, y), drawn about (sx, sy),
    /// the middle of the tile at its floor.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn inner_wall(
        &self,
        c: &mut Canvas,
        o: u8,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
    ) {
        let along_x = style & PART_X != 0;
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let at = |u: f32, v: f32, h: f32| (sx + (u - v) * hw, sy + (u + v) * hh - h);
        let ink = self.pix.max(z);
        let bi = self.map.building_at(x, y);
        let bs = bi.map(|b| self.map.buildings[b].style & 0x7f).unwrap_or(1);
        // a cut-away wall: a little over half a storey, so the room beyond
        // shows over it
        let hgt = STOREY_PX * z * 0.5;
        let th = 0.09;
        let timber = matches!(bs, 1 | 2 | 3 | 4 | WALL_CHINA | WALL_PAGODA);
        if o == O_ARCH {
            // the threshold, worn, and the jambs either side of the opening
            c.outline(0, 0.0);
            let sill = if timber { 0x5a3a22ff } else { 0x7a746aff };
            let q = if along_x {
                [
                    at(-0.42, -th, 0.0),
                    at(0.42, -th, 0.0),
                    at(0.42, th, 0.0),
                    at(-0.42, th, 0.0),
                ]
            } else {
                [
                    at(-th, -0.42, 0.0),
                    at(th, -0.42, 0.0),
                    at(th, 0.42, 0.0),
                    at(-th, 0.42, 0.0),
                ]
            };
            c.fill(sill);
            c.poly(&q);
            c.fill(0x00000030);
            let q2 = if along_x {
                [
                    at(-0.42, 0.0, 0.0),
                    at(0.42, 0.0, 0.0),
                    at(0.42, th, 0.0),
                    at(-0.42, th, 0.0),
                ]
            } else {
                [
                    at(0.0, -0.42, 0.0),
                    at(th, -0.42, 0.0),
                    at(th, 0.42, 0.0),
                    at(0.0, 0.42, 0.0),
                ]
            };
            c.poly(&q2);
            let (post, post_dk, post_lt) = if timber {
                (0x5a3a22ffu32, 0x3a2414ffu32, 0x7a5434ffu32)
            } else {
                (0x8a8478ff, 0x5e5a52ff, 0xa8a294ff)
            };
            let pw = 0.07;
            let ph = hgt * 1.12;
            // the far jamb first, then the near
            for s0 in [-0.5f32, 0.5 - 2.0 * pw] {
                let (u0, u1, v0, v1) = if along_x {
                    (s0, s0 + 2.0 * pw, -th - 0.01, th + 0.01)
                } else {
                    (-th - 0.01, th + 0.01, s0, s0 + 2.0 * pw)
                };
                c.outline(INK, ink);
                c.fill(post);
                c.poly(&[
                    at(u0, v1, 0.0),
                    at(u1, v1, 0.0),
                    at(u1, v1, ph),
                    at(u0, v1, ph),
                ]);
                c.fill(post_dk);
                c.poly(&[
                    at(u1, v1, 0.0),
                    at(u1, v0, 0.0),
                    at(u1, v0, ph),
                    at(u1, v1, ph),
                ]);
                c.fill(post_lt);
                c.poly(&[
                    at(u0, v0, ph),
                    at(u1, v0, ph),
                    at(u1, v1, ph),
                    at(u0, v1, ph),
                ]);
                c.outline(0, 0.0);
            }
            return;
        }
        // which neighbour along the wall is more of it
        let (nx, ny) = if along_x { (x + 1, y) } else { (x, y + 1) };
        let fl = self.ents[0].fl;
        let more = |px: i32, py: i32| self.map.obj_on(px, py, fl).0 == O_PARTWALL;
        let end = !more(nx, ny);
        let (u0, u1, v0, v1) = if along_x {
            (-0.5, 0.5, -th, th)
        } else {
            (-th, th, -0.5, 0.5)
        };
        let tex = wall_tex(bs);
        let tint = match bi {
            Some(b) if vela::vela_style(bs) => vela::vela_tint(&self.map.buildings[b]),
            _ => empire::style_tint(bs),
        };
        // the face the eye sees: south (along x) or east (along y)
        let face = if along_x {
            [
                at(u0, v1, 0.0),
                at(u1, v1, 0.0),
                at(u1, v1, hgt),
                at(u0, v1, hgt),
            ]
        } else {
            [
                at(u1, v1, 0.0),
                at(u1, v0, 0.0),
                at(u1, v0, hgt),
                at(u1, v1, hgt),
            ]
        };
        c.outline(INK, ink);
        self.face_pat(c, tex, !along_x);
        c.poly(&face);
        c.outline(0, 0.0);
        if tint != 0 {
            c.fill(tint);
            c.poly(&face);
        }
        c.fill(if along_x { 0x00000058 } else { 0x00000030 });
        c.poly(&face);
        // soot and scuffs toward the floor
        c.fill(0x0a060428);
        let low = hgt * 0.25;
        let skirt = if along_x {
            [
                at(u0, v1, 0.0),
                at(u1, v1, 0.0),
                at(u1, v1, low),
                at(u0, v1, low),
            ]
        } else {
            [
                at(u1, v1, 0.0),
                at(u1, v0, 0.0),
                at(u1, v0, low),
                at(u1, v1, low),
            ]
        };
        c.poly(&skirt);
        // the cut end, where the wall stops (at a doorway, or the room's end)
        if end {
            let cap = if along_x {
                [
                    at(u1, v1, 0.0),
                    at(u1, v0, 0.0),
                    at(u1, v0, hgt),
                    at(u1, v1, hgt),
                ]
            } else {
                [
                    at(u0, v1, 0.0),
                    at(u1, v1, 0.0),
                    at(u1, v1, hgt),
                    at(u0, v1, hgt),
                ]
            };
            c.outline(INK, ink);
            self.face_pat(c, tex, along_x);
            c.poly(&cap);
            c.outline(0, 0.0);
            c.fill(if along_x { 0x00000030 } else { 0x00000060 });
            c.poly(&cap);
        }
        // the cap: a beam in a timber house, a coping of stone elsewhere
        let cap_c = if timber { 0x4a2e1aff } else { 0x8a8478ff };
        let e = 0.02;
        c.outline(INK, ink);
        c.fill(cap_c);
        c.poly(&[
            at(u0 - e, v0 - e, hgt),
            at(u1 + e, v0 - e, hgt),
            at(u1 + e, v1 + e, hgt),
            at(u0 - e, v1 + e, hgt),
        ]);
        c.outline(0, 0.0);
        c.fill(0xffffff18);
        let (a, b) = if along_x {
            (at(u0, v0, hgt), at(u1, v0, hgt))
        } else {
            (at(u0, v0, hgt), at(u0, v1, hgt))
        };
        c.stroke(0xffffff20, ink);
        c.line(a.0, a.1, b.0, b.1);
    }
}

/// A rug's colours, by `Rug::pal`: field, border, motif. Three for each
/// land: the North's reds and greens, Rome's ochre and black, China's blue
/// and gold, the desert's kilims, Velaquara's sea-washed pastels.
const RUG_PAL: [(u32, u32, u32); 18] = [
    (0x7a2a20ff, 0x2a2a3aff, 0xd8b060ff),
    (0x2a4a3aff, 0x6a3020ff, 0xd8c890ff),
    (0x5a3a2aff, 0x1e1a16ff, 0xb89050ff),
    (0xb8803aff, 0x2a1e16ff, 0xe8dcc0ff),
    (0x8a2a1aff, 0xd8c8a0ff, 0x1e1a16ff),
    (0xd8ccb0ff, 0x8a3a1aff, 0x2a2a2aff),
    (0x2a3a6aff, 0xc89a3aff, 0xe8e0c0ff),
    (0x8a1c14ff, 0x1e2a4aff, 0xd8b050ff),
    (0xc8a850ff, 0x2a3a6aff, 0x8a1c14ff),
    (0x9a2a1aff, 0x2a2a5aff, 0xe8b040ff),
    (0x2a2a5aff, 0xa83a1aff, 0xe8d8b0ff),
    (0xc87a2aff, 0x5a1a1aff, 0x2a3a6aff),
    (0x6a8aa8ff, 0xe8e0d0ff, 0xd88a6aff),
    (0xd8b8a0ff, 0x3a6a8aff, 0xf0e8d8ff),
    (0x7aa898ff, 0xe8dcc8ff, 0x3a5a7aff),
    // the elves'
    (0x2c3c80ff, 0xc0ccecff, 0xe8f0ffff),
    (0x3c2c68ff, 0xc0ccecff, 0xe8c868ff),
    (0x1c5058ff, 0xd8dcc0ff, 0xe8c868ff),
];

/// Clip a polygon in the ground plane to an axis-aligned box.
fn clip(poly: &[(f32, f32)], (x0, y0, x1, y1): (f32, f32, f32, f32)) -> Vec<(f32, f32)> {
    let mut v: Vec<(f32, f32)> = poly.to_vec();
    // each edge of the box: keep the side where `inside` holds
    let edges: [(&dyn Fn((f32, f32)) -> f32, usize); 4] = [
        (&|p| p.0 - x0, 0),
        (&|p| x1 - p.0, 0),
        (&|p| p.1 - y0, 1),
        (&|p| y1 - p.1, 1),
    ];
    for (d, _) in edges {
        if v.is_empty() {
            break;
        }
        let mut out = vec![];
        for i in 0..v.len() {
            let (a, b) = (v[i], v[(i + 1) % v.len()]);
            let (da, db) = (d(a), d(b));
            if da >= 0.0 {
                out.push(a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                let t = da / (da - db);
                out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
        }
        v = out;
    }
    v
}

impl Game {
    /// The part of a house's rug inside `area` (world tiles), on a floor
    /// `lift` pixels up. Each land weaves its own: the North a medallion in
    /// a field bordered with lozenges, Rome a key border about a roundel,
    /// China a gold key border and a flower in a round medallion, the
    /// desert's kilims bands of zigzags, Velaquara's pastel cottons a
    /// scatter of little flowers.
    pub(super) fn house_rug(
        &self,
        c: &mut Canvas,
        r: &crate::world::Rug,
        area: (f32, f32, f32, f32),
        lift: f32,
        z: f32,
    ) {
        let (field, border, motif) = RUG_PAL[r.pal as usize % RUG_PAL.len()];
        let land = r.pal / 3;
        let _ = z;
        let (xa, xb, ya, yb) = (
            r.x0 as f32 - 0.42,
            r.x1 as f32 + 0.42,
            r.y0 as f32 - 0.42,
            r.y1 as f32 + 0.42,
        );
        let draw = |c: &mut Canvas, poly: &[(f32, f32)]| {
            let q = clip(poly, area);
            if q.len() >= 3 {
                let pts: Vec<(f32, f32)> = q
                    .iter()
                    .map(|&(x, y)| {
                        let (a, b) = self.to_screen(x, y);
                        (a, b - lift)
                    })
                    .collect();
                c.poly(&pts);
            }
        };
        let rect = |x0: f32, x1: f32, y0: f32, y1: f32| [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        let dia = |cx: f32, cy: f32, rx: f32, ry: f32| {
            [(cx - rx, cy), (cx, cy - ry), (cx + rx, cy), (cx, cy + ry)]
        };
        let oct = |cx: f32, cy: f32, rr: f32| -> Vec<(f32, f32)> {
            (0..8)
                .map(|k| {
                    let a = (k as f32 + 0.5) * std::f32::consts::TAU / 8.0;
                    (cx + a.cos() * rr, cy + a.sin() * rr)
                })
                .collect()
        };
        c.outline(0, 0.0);
        // its shadow, the border, the field
        c.fill(0x00000038);
        draw(c, &rect(xa + 0.05, xb + 0.07, ya + 0.05, yb + 0.07));
        c.fill(border);
        draw(c, &rect(xa, xb, ya, yb));
        let bw = 0.17;
        let (fx0, fx1, fy0, fy1) = (xa + bw, xb - bw, ya + bw, yb - bw);
        c.fill(field);
        draw(c, &rect(fx0, fx1, fy0, fy1));
        let (mx, my) = ((xa + xb) / 2.0, (ya + yb) / 2.0);
        let (lx, ly) = (fx1 - fx0, fy1 - fy0);
        // a run of little things round the border, every `step`
        let round_border = |c: &mut Canvas, step: f32, f: &dyn Fn(&mut Canvas, f32, f32)| {
            let m = bw * 0.5;
            let nx = ((xb - xa - 2.0 * m) / step).round().max(1.0) as i32;
            let ny = ((yb - ya - 2.0 * m) / step).round().max(1.0) as i32;
            for k in 0..=nx {
                let u = xa + m + (xb - xa - 2.0 * m) * k as f32 / nx as f32;
                f(c, u, ya + m);
                f(c, u, yb - m);
            }
            for k in 1..ny {
                let v = ya + m + (yb - ya - 2.0 * m) * k as f32 / ny as f32;
                f(c, xa + m, v);
                f(c, xb - m, v);
            }
        };
        match land {
            // the North: lozenges round the border, a stepped medallion,
            // the field's corners picked out
            0 => {
                c.fill(motif);
                round_border(c, 0.3, &|c, u, v| draw(c, &dia(u, v, 0.06, 0.06)));
                let (rx, ry) = ((lx * 0.32).min(1.2), (ly * 0.32).min(1.2));
                c.fill(motif);
                draw(c, &dia(mx, my, rx, ry));
                c.fill(border);
                draw(c, &dia(mx, my, rx * 0.68, ry * 0.68));
                c.fill(field);
                draw(c, &dia(mx, my, rx * 0.42, ry * 0.42));
                c.fill(motif);
                draw(c, &dia(mx, my, rx * 0.16, ry * 0.16));
                // a hook either side of the medallion along the rug
                for s in [-1.0f32, 1.0] {
                    if lx >= ly {
                        draw(c, &dia(mx + s * (rx + 0.2), my, 0.12, 0.12));
                    } else {
                        draw(c, &dia(mx, my + s * (ry + 0.2), 0.12, 0.12));
                    }
                }
                c.fill(border);
                for (cx, cy, sx, sy) in [
                    (fx0, fy0, 1.0, 1.0),
                    (fx1, fy0, -1.0, 1.0),
                    (fx0, fy1, 1.0, -1.0),
                    (fx1, fy1, -1.0, -1.0),
                ] {
                    draw(c, &[(cx, cy), (cx + sx * 0.4, cy), (cx, cy + sy * 0.4)]);
                }
            }
            // Rome: a key border, black on the pale, about a roundel
            1 => {
                c.fill(motif);
                round_border(c, 0.22, &|c, u, v| {
                    draw(c, &rect(u - 0.05, u + 0.05, v - 0.05, v + 0.05))
                });
                c.fill(border);
                round_border(c, 0.22, &|c, u, v| {
                    draw(c, &rect(u - 0.02, u + 0.05, v - 0.05, v - 0.01))
                });
                let rr = (lx.min(ly) * 0.36).min(1.1);
                c.fill(motif);
                draw(c, &oct(mx, my, rr));
                c.fill(border);
                draw(c, &oct(mx, my, rr * 0.8));
                c.fill(field);
                draw(c, &oct(mx, my, rr * 0.62));
                // a rosette of four
                c.fill(motif);
                for (dx, dy) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    draw(
                        c,
                        &dia(
                            mx + dx * rr * 0.28,
                            my + dy * rr * 0.28,
                            rr * 0.16,
                            rr * 0.16,
                        ),
                    );
                }
                draw(c, &oct(mx, my, rr * 0.1));
            }
            // China: gold key border, the round medallion and a flower in it,
            // clouds at the corners
            2 => {
                c.fill(motif);
                round_border(c, 0.26, &|c, u, v| {
                    draw(c, &rect(u - 0.06, u + 0.06, v - 0.015, v + 0.015));
                    draw(c, &rect(u - 0.015, u + 0.015, v - 0.06, v + 0.06));
                });
                let rr = (lx.min(ly) * 0.38).min(1.15);
                c.fill(border);
                draw(c, &oct(mx, my, rr));
                c.fill(field);
                draw(c, &oct(mx, my, rr * 0.86));
                c.fill(motif);
                for k in 0..5 {
                    let a = k as f32 / 5.0 * std::f32::consts::TAU - 1.57;
                    let (px, py) = (mx + a.cos() * rr * 0.4, my + a.sin() * rr * 0.4);
                    draw(c, &oct(px, py, rr * 0.22));
                }
                c.fill(border);
                draw(c, &oct(mx, my, rr * 0.18));
                c.fill(with_a(motif, 0.8));
                for (cx, cy) in [
                    (fx0 + 0.25, fy0 + 0.25),
                    (fx1 - 0.25, fy0 + 0.25),
                    (fx0 + 0.25, fy1 - 0.25),
                    (fx1 - 0.25, fy1 - 0.25),
                ] {
                    draw(c, &oct(cx, cy, 0.1));
                    draw(c, &oct(cx + 0.1, cy + 0.04, 0.07));
                }
            }
            // the desert's kilim: bands of zigzags across it
            3 => {
                let along_x = lx >= ly;
                let (len, wid) = if along_x { (lx, ly) } else { (ly, lx) };
                let bands = ((len / 0.7).round() as i32).max(2);
                for k in 0..bands {
                    let t0 = (k as f32 + 0.3) / bands as f32;
                    let t1 = (k as f32 + 0.7) / bands as f32;
                    c.fill(if k % 2 == 0 { motif } else { border });
                    // a band of triangles, points along the rug
                    let teeth = ((wid / 0.3).round() as i32).max(2);
                    for q in 0..teeth {
                        let w0 = q as f32 / teeth as f32;
                        let w1 = (q as f32 + 1.0) / teeth as f32;
                        let wm = (w0 + w1) * 0.5;
                        let pt = |t: f32, w: f32| {
                            if along_x {
                                (fx0 + t * lx, fy0 + w * ly)
                            } else {
                                (fx0 + w * lx, fy0 + t * ly)
                            }
                        };
                        draw(c, &[pt(t0, w0), pt(t1, wm), pt(t0, w1)]);
                    }
                }
                // a row of hooks down the border
                c.fill(motif);
                round_border(c, 0.34, &|c, u, v| draw(c, &dia(u, v, 0.05, 0.05)));
            }
            // Velaquara: a thin pale border and little flowers about the field
            _ => {
                c.fill(with_a(motif, 0.9));
                let n = ((lx / 0.45).round() as i32).max(1);
                let m = ((ly / 0.45).round() as i32).max(1);
                for i in 0..n {
                    for j in 0..m {
                        let u = fx0 + lx * (i as f32 + 0.5) / n as f32;
                        let v = fy0 + ly * (j as f32 + 0.5) / m as f32;
                        if (i + j) % 2 == 0 {
                            for (dx, dy) in
                                [(0.06f32, 0.0f32), (-0.06, 0.0), (0.0, 0.06), (0.0, -0.06)]
                            {
                                draw(c, &oct(u + dx, v + dy, 0.045));
                            }
                        } else {
                            draw(c, &oct(u, v, 0.03));
                        }
                    }
                }
                c.fill(border);
                draw(c, &oct(mx, my, 0.05));
            }
        }
        // a pale line just inside the border
        c.fill(with_a(motif, 0.5));
        for (x0, x1, y0, y1) in [
            (xa + 0.13, xb - 0.13, ya + 0.13, ya + 0.155),
            (xa + 0.13, xb - 0.13, yb - 0.155, yb - 0.13),
            (xa + 0.13, xa + 0.155, ya + 0.155, yb - 0.155),
            (xb - 0.155, xb - 0.13, ya + 0.155, yb - 0.155),
        ] {
            draw(c, &rect(x0, x1, y0, y1));
        }
    }

    /// The rug on storey `f` over tile (x, y) of the house the player is
    /// up in, if it can be laid whole (no stairwell opens in it).
    pub(super) fn whole_rug(&self, x: i32, y: i32, f: u8) -> Option<&crate::world::Rug> {
        let b = self.map.building_at(x, y)?;
        self.map.rugs.iter().find(|r| {
            r.b == b
                && r.fl == f
                && x >= r.x0
                && x <= r.x1
                && y >= r.y0
                && y <= r.y1
                && (r.y0..=r.y1).all(|ry| {
                    (r.x0..=r.x1).all(|rx| {
                        let (o, s) = self.map.obj_on(rx, ry, f);
                        !(matches!(o, O_STAIRS | O_FLIGHT) && s & STAIR_DOWN != 0)
                    })
                })
        })
    }

    /// The rugs on storey `f` of the house about tile (x, y), the part on
    /// that tile, its floor `lift` pixels up.
    pub(super) fn rugs_on_tile(&self, c: &mut Canvas, x: i32, y: i32, f: u8, lift: f32, z: f32) {
        let Some(b) = self.map.building_at(x, y) else {
            return;
        };
        for r in self.map.rugs.iter() {
            if self.whole_rug(x, y, f).is_none()
                && r.b == b
                && r.fl == f
                && x >= r.x0
                && x <= r.x1
                && y >= r.y0
                && y <= r.y1
            {
                // a hair over the tile's edges, so the next tile's piece
                // closes over the seam its floor leaves
                let e = 0.52;
                let area = (x as f32 - e, y as f32 - e, x as f32 + e, y as f32 + e);
                self.house_rug(c, r, area, lift, z);
            }
        }
    }
}

#[allow(dead_code)]
/// a mix of two colours, t of the way from a to b
fn mix_col(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xff) as f32, ((b >> s) & 0xff) as f32);
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(24) | ch(16) | ch(8) | 0xff
}
