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
        if o == O_ARCH {
            // the threshold
            c.outline(0, 0.0);
            c.fill(0x00000030);
            let q = if along_x {
                [
                    at(-0.5, -th, 0.0),
                    at(0.5, -th, 0.0),
                    at(0.5, th, 0.0),
                    at(-0.5, th, 0.0),
                ]
            } else {
                [
                    at(-th, -0.5, 0.0),
                    at(th, -0.5, 0.0),
                    at(th, 0.5, 0.0),
                    at(-th, 0.5, 0.0),
                ]
            };
            c.poly(&q);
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
        let timber = matches!(bs, 1 | 2 | 3 | 4 | WALL_CHINA | WALL_PAGODA);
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
const RUG_PAL: [(u32, u32, u32); 15] = [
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
    /// `lift` pixels up.
    pub(super) fn house_rug(
        &self,
        c: &mut Canvas,
        r: &crate::world::Rug,
        area: (f32, f32, f32, f32),
        lift: f32,
        z: f32,
    ) {
        let (field, border, motif) = RUG_PAL[r.pal as usize % RUG_PAL.len()];
        let (xa, xb, ya, yb) = (
            r.x0 as f32 - 0.42,
            r.x1 as f32 + 0.42,
            r.y0 as f32 - 0.42,
            r.y1 as f32 + 0.42,
        );
        let ink = self.pix.max(z);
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
        // drawn as pieces that do not overlap (each colour once), so a rug
        // drawn tile by tile upstairs meets itself without a seam
        let rect = |x0: f32, x1: f32, y0: f32, y1: f32| [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        let _ = ink;
        c.outline(0, 0.0);
        // its shadow, beside it to the south and east
        c.fill(0x00000038);
        draw(c, &rect(xb, xb + 0.07, ya + 0.06, yb + 0.07));
        draw(c, &rect(xa + 0.06, xb, yb, yb + 0.07));
        // the border, and a thin line of the motif's colour inside it
        let frame = |c: &mut Canvas, o: f32, i: f32| {
            draw(c, &rect(xa + o, xb - o, ya + o, ya + i));
            draw(c, &rect(xa + o, xb - o, yb - i, yb - o));
            draw(c, &rect(xa + o, xa + i, ya + i, yb - i));
            draw(c, &rect(xb - i, xb - o, ya + i, yb - i));
        };
        c.fill(border);
        frame(c, 0.0, 0.1);
        frame(c, 0.13, 0.16);
        c.fill(mix_col(border, motif, 0.55));
        frame(c, 0.1, 0.13);
        // the field about the medallion, a quarter at a time
        let (fx0, fx1, fy0, fy1) = (xa + 0.16, xb - 0.16, ya + 0.16, yb - 0.16);
        let (mx, my) = ((xa + xb) / 2.0, (ya + yb) / 2.0);
        let (rx, ry) = (((xb - xa) * 0.3).min(1.2), ((yb - ya) * 0.3).min(1.2));
        c.fill(field);
        for (sx, sy) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let (ex, ey) = (
                if sx > 0.0 { fx1 } else { fx0 },
                if sy > 0.0 { fy1 } else { fy0 },
            );
            draw(
                c,
                &[
                    (mx + sx * rx, my),
                    (ex, my),
                    (ex, ey),
                    (mx, ey),
                    (mx, my + sy * ry),
                ],
            );
        }
        // the medallion: rings of diamonds, a quarter at a time
        let ring = |c: &mut Canvas, k0: f32, k1: f32| {
            for (sx, sy) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                draw(
                    c,
                    &[
                        (mx + sx * rx * k0, my),
                        (mx + sx * rx * k1, my),
                        (mx, my + sy * ry * k1),
                        (mx, my + sy * ry * k0),
                    ],
                );
            }
        };
        c.fill(motif);
        ring(c, 0.6, 1.0);
        c.fill(border);
        ring(c, 0.28, 0.6);
        c.fill(field);
        ring(c, 0.0, 0.28);
    }

    /// The rugs on storey `f` of the house about tile (x, y), the part on
    /// that tile, its floor `lift` pixels up.
    pub(super) fn rugs_on_tile(&self, c: &mut Canvas, x: i32, y: i32, f: u8, lift: f32, z: f32) {
        let Some(b) = self.map.building_at(x, y) else {
            return;
        };
        for r in self.map.rugs.iter() {
            if r.b == b && r.fl == f && x >= r.x0 && x <= r.x1 && y >= r.y0 && y <= r.y1 {
                // a hair over the tile's edges, so the next tile's piece
                // closes over the seam its floor leaves
                let e = 0.52;
                let area = (x as f32 - e, y as f32 - e, x as f32 + e, y as f32 + e);
                self.house_rug(c, r, area, lift, z);
            }
        }
    }
}

/// a mix of two colours, t of the way from a to b
fn mix_col(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xff) as f32, ((b >> s) & 0xff) as f32);
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(24) | ch(16) | ch(8) | 0xff
}
