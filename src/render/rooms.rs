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
