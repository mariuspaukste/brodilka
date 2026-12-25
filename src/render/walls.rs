//! Thin walls: a house's walls stand on the outer edges of its footprint
//! (see `Map::thin_walls`), each a slab a fraction of a tile thick, so the
//! rooms inside run right up to them.
//!
//! A wall belongs to the tile of the house's outer ring it bounds. The back
//! walls (toward -y and -x) are drawn with that tile, so whoever stands on
//! it is drawn in front of them; the front walls (toward +y and +x) are
//! drawn with the tile just outside, so they hide whoever stands inside and
//! are hidden by whoever stands out in the street. Their outward faces sit
//! where a thick wall's did, and carry its windows, timbers and torches.

use super::*;

/// How thick a wall is, in tiles.
const THICK: f32 = 0.16;
/// The height of a doorway, as a share of a storey.
const DOOR_H: f32 = 0.82;

#[derive(Clone, Copy, PartialEq)]
enum Side {
    N,
    W,
    S,
    E,
}

impl Game {
    /// Draw the thin walls drawn with tile (x, y): the back walls of the
    /// house it is in, and the front walls of the houses it is just
    /// outside of. `floor` is the storey the player stands on in the house
    /// of the back walls, when upstairs in it: those are drawn from there up.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn thin_walls_at(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        in_front: bool,
        back: bool,
        floor: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        if back {
            // (from outside, behind the house, these hide the player too:
            // see-through inside the circle about them, as the front walls)
            let from = c.cmd.len();
            if let Some(b) = self.map.thin_at(x, y) {
                // where two parts of one house meet, the wall between them is
                // the front wall of the part behind, drawn from this side
                let joined = |nx: i32, ny: i32| match (
                    self.map.building_at(x, y),
                    self.map.building_at(nx, ny),
                ) {
                    (Some(i), Some(j)) => self.map.house_of(i) == self.map.house_of(j),
                    _ => false,
                };
                if y == b.y && !joined(x, y - 1) {
                    self.thin_wall(c, x, y, Side::N, b.style, floor, false, z, t, lights);
                }
                if x == b.x && !joined(x - 1, y) {
                    self.thin_wall(c, x, y, Side::W, b.style, floor, false, z, t, lights);
                }
            }
            self.veil(c, from, in_front, None, z);
            return;
        }
        let here = self.map.building_at(x, y);
        // the front walls of a house just behind this tile, see-through
        // inside the circle about the player when they are behind them
        for (ox, oy, side) in [(x, y - 1, Side::S), (x - 1, y, Side::E)] {
            let Some(bi) = self.map.building_at(ox, oy) else {
                continue;
            };
            let b = &self.map.buildings[bi];
            if here == Some(bi) || !b.thin() {
                continue;
            }
            let from = c.cmd.len();
            self.thin_wall(c, ox, oy, side, b.style, 0, false, z, t, lights);
            self.veil(c, from, in_front, None, z);
        }
    }

    /// One tile's run of wall on one side of ring tile (x, y), from storey
    /// `floor` up to the top of what is drawn of the house.
    #[allow(clippy::too_many_arguments)]
    fn thin_wall(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        side: Side,
        style: u8,
        floor: u8,
        faded: bool,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let Some(bi) = self.map.building_at(x, y) else {
            return;
        };
        let b = &self.map.buildings[bi];
        // (from without, a howe is a hill: its walls are under it)
        if style == WALL_HOWE && !faded && matches!(side, Side::S | Side::E) {
            return;
        }
        let storeys = self.wall_storeys(x, y);
        let hgt = STOREY_PX * z * wall_h(style) * storeys as f32;
        let (sx, sy) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
        let (hw, hh) = (32.0 * z, 16.0 * z);
        // a point on the tile: u along x, v along y from its centre, h up
        let at = |u: f32, v: f32, h: f32| (sx + (u - v) * hw, sy + (u + v) * hh - h);
        let th = THICK;
        let door = self.map.obj(x, y) == O_DOOR;
        // the slab: u0..u1 along x, v0..v1 along y
        let (u0, u1, v0, v1) = match side {
            Side::N => (-0.5, 0.5, -0.5, -0.5 + th),
            Side::W => (
                -0.5,
                -0.5 + th,
                if y == b.y { -0.5 + th } else { -0.5 },
                0.5,
            ),
            Side::S => (-0.5, 0.5, 0.5 - th, 0.5),
            Side::E => (0.5 - th, 0.5, -0.5, 0.5),
        };
        let lo = floor as f32 * STOREY_PX * z;
        let ink = self.pix.max(z);
        let tex = wall_tex(style);
        let inner = matches!(side, Side::N | Side::W);
        // a doorway leaves the wall standing only over the door
        let bottom = if door && !inner {
            DOOR_H * STOREY_PX * z
        } else {
            lo
        };
        // the visible upright face: south-facing (along x) or east-facing
        let along_x = matches!(side, Side::N | Side::S);
        let face = |h0: f32, h1: f32| -> [(f32, f32); 4] {
            if along_x {
                [
                    at(u0, v1, h0),
                    at(u1, v1, h0),
                    at(u1, v1, h1),
                    at(u0, v1, h1),
                ]
            } else {
                [
                    at(u1, v1, h0),
                    at(u1, v0, h0),
                    at(u1, v0, h1),
                    at(u1, v1, h1),
                ]
            }
        };
        // the end of a run, where a doorway opens beside it
        let cap = |h0: f32, h1: f32| -> [(f32, f32); 4] {
            if along_x {
                [
                    at(u1, v1, h0),
                    at(u1, v0, h0),
                    at(u1, v0, h1),
                    at(u1, v1, h1),
                ]
            } else {
                [
                    at(u0, v1, h0),
                    at(u1, v1, h0),
                    at(u1, v1, h1),
                    at(u0, v1, h1),
                ]
            }
        };
        let open_end = match side {
            Side::S => self.map.obj(x + 1, y) == O_DOOR && !door,
            Side::E => self.map.obj(x, y + 1) == O_DOOR && !door,
            _ => false,
        };
        let top = [
            at(u0, v0, hgt),
            at(u1, v0, hgt),
            at(u1, v1, hgt),
            at(u0, v1, hgt),
        ];
        if style == WALL_HAVELI {
            // lime-wash runs on unbroken from tile to tile
            c.outline(0x12100c30, ink);
        } else {
            c.outline(INK, ink);
        }
        self.face_pat(c, tex, !along_x);
        let f = face(bottom, hgt);
        c.poly(&f);
        c.outline(0, 0.0);
        let tint = if vela::vela_style(style) {
            vela::vela_tint(b)
        } else {
            empire::style_tint(style)
        };
        if tint != 0 {
            c.fill(tint);
            c.poly(&f);
        }
        // shading: the south faces darker than the east, the inside of a
        // house darker still, and soot toward the ground
        let pale = style == WALL_GOTHIC && self.map.in_magd(x, y);
        let shade_a = match (style, along_x, inner) {
            // the cathedral's stone, kept clean
            _ if pale && inner => 0x1c120820,
            _ if pale && along_x => 0xa89a80a0,
            _ if pale => 0xc4b59ca8,
            (WALL_ELVEN | WALL_MOONHALL, _, _) => 0,
            // soapstone, by daylight and within
            (WALL_MANDAPA, true, false) => 0x5c4a38a0,
            (WALL_MANDAPA, false, false) => 0xa88c68c0,
            (WALL_DWARF, true, _) => 0x10141aa8,
            (WALL_DWARF, false, _) => 0x10141a70,
            // the chapel's soot-black stone, greened with damp
            (WALL_GOTHIC, true, false) => 0x080e0cb8,
            (WALL_GOTHIC, false, false) => 0x080e0c88,
            (WALL_GOTHIC, true, true) => 0x0a0a10c8,
            (WALL_GOTHIC, false, true) => 0x0a0a10a8,
            (4, true, _) => 0xa0,
            (4, false, _) => 0x70,
            (_, true, false) => 0x68,
            (_, false, false) => 0x28,
            (_, true, true) => 0x78,
            (_, false, true) => 0x50,
        };
        if style == WALL_ELVEN {
            c.fill(if along_x { 0xe8ecf070 } else { 0xf0f4f890 });
            c.poly(&f);
            if along_x {
                c.fill(0x2a3a5020);
                c.poly(&f);
            }
        } else {
            c.fill(shade_a);
            c.poly(&f);
        }
        if style == WALL_DWARF {
            // a band of bronze knotwork high on each face, where the old
            // runes are cut
            let band = hgt * 0.8;
            if band > bottom {
                let q = face(band, band);
                c.stroke(0x8a6a2aff, 2.0 * ink);
                c.line(q[0].0, q[0].1, q[1].0, q[1].1);
                c.stroke(0xd8b050c0, ink);
                c.line(q[0].0, q[0].1 - z, q[1].0, q[1].1 - z);
            }
        }
        if bottom < hgt * 0.3 {
            c.fill(0x0a060430);
            c.poly(&face(bottom, hgt * 0.3));
        }
        // blackened by fire (`game/blaze.rs`)
        if !self.blaze.char.is_empty() {
            let ch = if self.blaze.gutted(bi) {
                0.8
            } else {
                self.blaze.charred(idx(x, y)) * 0.6
            };
            if ch > 0.0 {
                c.fill(with_a(0x0a0604ff, ch));
                c.poly(&f);
            }
        }
        if open_end {
            // the reveal of the doorway: the wall's cut end, lit from the side
            c.outline(INK, ink);
            self.face_pat(c, tex, along_x);
            let k = cap(0.0, hgt);
            c.poly(&k);
            c.outline(0, 0.0);
            c.fill(if along_x { 0x00000038 } else { 0x00000060 });
            c.poly(&k);
        }
        if style == WALL_GOTHIC && !faded {
            // buttresses between the bays, a lancet window in each bay
            let (k, last) = if along_x {
                (x - b.x, x == b.x + b.w - 1)
            } else {
                (y - b.y, y == b.y + b.h - 1)
            };
            let corner = if along_x {
                x == b.x || last
            } else {
                y == b.y || last
            };
            let f = |s: f32, h: f32| {
                if along_x {
                    at(u0 + (u1 - u0) * s, v1, h)
                } else {
                    at(u1, v1 + (v0 - v1) * s, h)
                }
            };
            let out = |s: f32, h: f32, d: f32| {
                if along_x {
                    at(u0 + (u1 - u0) * s, v1 + d, h)
                } else {
                    at(u1 + d, v1 + (v0 - v1) * s, h)
                }
            };
            // piers stand at the bays' ends: on a south face at the left of
            // every other tile and at the corner, on an east face at the far
            // (right) end of every other tile and at the near corner
            let mut piers = vec![];
            if !inner && !door {
                let (every, end) = if along_x { (0.0, 1.0) } else { (1.0, 0.0) };
                if k % 2 == 0 {
                    piers.push(every);
                }
                if last {
                    piers.push(end);
                }
            }
            let window = k % 2 == 1 && !corner && !door;
            self.gothic_face(
                c, x, y, &f, &out, hgt, bottom, !inner, window, &piers, z, lights,
            );
        }
        if vela::vela_style(style) && !faded && !inner {
            // Velaquara's faces: on the street side only
            let (ox, oy) = if along_x { (x, y + 1) } else { (x + 1, y) };
            let outward = self.map.tile(ox, oy) != T_FLOOR
                && !matches!(self.map.obj(ox, oy), O_WALL | O_DOOR);
            if outward {
                let f = |s: f32, h: f32| {
                    if along_x {
                        at(u0 + (u1 - u0) * s, v1, h)
                    } else {
                        at(u1, v1 + (v0 - v1) * s, h)
                    }
                };
                let out = |s: f32, h: f32, d: f32| {
                    if along_x {
                        at(u0 + (u1 - u0) * s, v1 + d, h)
                    } else {
                        at(u1 + d, v1 + (v0 - v1) * s, h)
                    }
                };
                let corner = if along_x {
                    (x == b.x, x == b.x + b.w - 1)
                } else {
                    (y == b.y + b.h - 1, y == b.y)
                };
                self.vela_face(c, x, y, b, &f, &out, hgt, storeys, door, corner, z, lights);
            }
        }
        // the top of the wall, a thin strip
        c.outline(INK, ink);
        self.pat(c, tex, hgt);
        c.poly(&top);
        c.outline(0, 0.0);
        c.fill(0x0c080660);
        c.poly(&top);
        c.outline(INK, ink);

        // the face's own tile, as a thick wall's left (along x) or right
        // face would have it
        let (fx, fy) = match side {
            Side::N => (sx + (1.0 - th) * hw, sy - (1.0 - th) * hh),
            Side::W => (sx - (1.0 - th) * hw, sy - (1.0 - th) * hh),
            _ => (sx, sy),
        };
        let mask = if along_x { 1 } else { 2 };
        if door && !inner {
            self.thin_door(c, x, y, side, &at, (u0, u1, v0, v1), z);
        } else {
            if style == 3 {
                // half-timbering, outside and in
                self.timbers_on(c, x, y, fx, fy, storeys, z, mask, floor as f32);
            }
            let p = P {
                x: sx,
                y: sy,
                s: z,
                f: 1.0,
            };
            let out = side == Side::S
                && self.map.tile(x, y + 1) != T_FLOOR
                && !matches!(self.map.obj(x, y + 1), O_WALL | O_DOOR);
            if style == WALL_TOWERHOUSE && !inner && floor == 0 {
                // Shabwa's tower houses: white gypsum bands and windows
                // under coloured fanlights on both outward faces
                let (ox, oy) = if along_x { (x, y + 1) } else { (x + 1, y) };
                let outward = self.map.tile(ox, oy) != T_FLOOR
                    && !matches!(self.map.obj(ox, oy), O_WALL | O_DOOR);
                if outward {
                    let f = |u: f32, h: f32| {
                        if along_x {
                            at(-0.5 + u / 32.0, v1, h * z)
                        } else {
                            at(u1, 0.5 - u / 32.0, h * z)
                        }
                    };
                    self.tower_face(c, x, y, &f, storeys, (x + y) % 2 == 0, z, lights);
                }
            }
            if out
                && (x + y) % 3 == 0
                && !vela::vela_style(style)
                && style != WALL_TEMPLE
                && style != WALL_MANDAPA
                && style != WALL_MOONHALL
                && style != WALL_LONGHOUSE
                && style != WALL_RORBU
                && style != WALL_HOWE
                && style != WALL_CROOK
                && style != 4
                && style != WALL_TOWERHOUSE
                && style != WALL_GOTHIC
            {
                for k in 0..storeys {
                    if south::southern(style) {
                        self.jharokha(c, x, y, &p, k, style, z, lights);
                    } else {
                        self.house_window(c, x, y, &p, k, style, z, lights);
                    }
                }
            }
            if !inner && !faded && !vela::vela_style(style) {
                let m = if side == Side::S { 2 } else { 1 };
                self.wall_deco_on(c, x, y, sx, sy, style, z, t, lights, m);
            }
        }
        // a window in the wall seen from inside, the day coming in at it
        if inner && !faded && !door && self.inner_window_here(x, y, side, b) {
            let plane = if along_x { v1 } else { u1 };
            for k in floor..storeys {
                self.inner_window(c, x, y, &at, along_x, plane, k, k == floor, z);
            }
        }
        // the shade under the eaves, outside; a beam where each storey
        // meets the next
        c.outline(0, 0.0);
        if !inner && style != 4 && style != WALL_ELVEN && style != WALL_MOONHALL {
            let e = 5.0 * z;
            c.fill(0x00000050);
            c.poly(&face(hgt - e, hgt));
        }
        if storeys > 1 && style != WALL_TOWERHOUSE {
            c.stroke(0x2a1a10ff, 1.5 * ink);
            for k in 1..storeys {
                let up = k as f32 * STOREY_PX * z;
                if up <= bottom {
                    continue;
                }
                let q = face(up, up);
                c.line(q[0].0, q[0].1, q[1].0, q[1].1);
            }
        }
        if matches!(style, WALL_MANDAPA | WALL_MOONHALL) && !inner && !faded {
            // its carved face, a bay to a tile, all along the outside
            let (ox, oy) = if along_x { (x, y + 1) } else { (x + 1, y) };
            if let (true, Some(id)) = (self.map.tile(ox, oy) != T_FLOOR, self.sprites.props) {
                const ALONG: [usize; 7] = [0, 3, 1, 5, 3, 4, 2];
                let k = if along_x { x - b.x } else { y - b.y + 3 };
                let elves = style == WALL_MOONHALL;
                let k = match door {
                    true if elves => bake::P_MOON + 5,
                    true => bake::P_LINTEL,
                    // (dancers and windows by turns)
                    _ if elves => bake::P_MOON + [0, 1, 2, 3, 4, 1][k as usize % 6],
                    _ => bake::P_CARVED + ALONG[k as usize % 7],
                };
                let pierced = k == bake::P_CARVED + 3 || elves && (k - bake::P_MOON) % 2 == 1;
                let (ax, ay) = bake::PROP_ANCHOR;
                let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
                c.outline(0, 0.0);
                let (u, v) = if along_x { (0.0, 0.5) } else { (0.5, 0.0) };
                let (fx, fy) = at(u, v, 0.0);
                c.sprite(id, k, fw, fh, ax, ay, fx, fy, z, along_x as u32);
                // by night the lamps within show through what is pierced, and
                // fall on the stone about it
                if self.lamps_lit() && (door || pierced) {
                    let r = if door { 80.0 } else { 105.0 };
                    let c = if elves { 0x90b8ffff } else { 0xffa858ff };
                    lights.push((fx, fy - 30.0 * z, r, c));
                }
            }
        }
        if matches!(style, WALL_LONGHOUSE | WALL_RORBU | WALL_CROOK) && !inner && !faded {
            let (ox, oy) = if along_x { (x, y + 1) } else { (x + 1, y) };
            if self.map.tile(ox, oy) != T_FLOOR {
                let (u, v) = if along_x { (0.0, 0.5) } else { (0.5, 0.0) };
                self.longhouse_wall(c, b, x, y, along_x, door, at(u, v, 0.0), z, lights);
            }
        }
        c.outline(INK, ink);
    }

    /// A shut door in a thin wall: a plank leaf filling the doorway, with
    /// its frame. (An open one is drawn swung in, with the door's own tile.)
    #[allow(clippy::too_many_arguments)]
    fn thin_door(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        side: Side,
        at: &dyn Fn(f32, f32, f32) -> (f32, f32),
        (u0, u1, v0, v1): (f32, f32, f32, f32),
        z: f32,
    ) {
        let ink = self.pix.max(z);
        let dh = DOOR_H * STOREY_PX * z;
        let along_x = side == Side::S;
        // the doorway's back: the gloom of the house beyond
        let (fu, fv) = if along_x {
            (0.0, (v0 + v1) * 0.5)
        } else {
            ((u0 + u1) * 0.5, 0.0)
        };
        let pt = |s: f32, h: f32| {
            if along_x {
                at(u0 + (u1 - u0) * s, fv, h)
            } else {
                at(fu, v1 + (v0 - v1) * s, h)
            }
        };
        if self.map.door_shut(x, y) {
            c.outline(INK, ink);
            c.fill(if along_x { 0x4a2e18ff } else { 0x5a3a20ff });
            c.poly(&[pt(0.0, 0.0), pt(1.0, 0.0), pt(1.0, dh), pt(0.0, dh)]);
            c.outline(0, 0.0);
            // planks, an iron strap or two, and a ring on the meeting side
            c.stroke(0x2a180cff, ink);
            for k in 1..4 {
                let s = k as f32 / 4.0;
                let (a, b) = (pt(s, 0.0), pt(s, dh - 1.0 * z));
                c.line(a.0, a.1, b.0, b.1);
            }
            c.stroke(0x2e2e30ff, 1.2 * ink);
            for hh in [0.22, 0.72] {
                let (a, b) = (pt(0.05, dh * hh), pt(0.95, dh * hh));
                c.line(a.0, a.1, b.0, b.1);
            }
            let meet = if self.map.obj(x - 1, y) == O_DOOR || self.map.obj(x, y - 1) == O_DOOR {
                0.15
            } else {
                0.85
            };
            let (rx, ry) = pt(meet, dh * 0.45);
            c.fill(0x8a7a50ff);
            c.ell(rx, ry, 1.2 * z, 1.2 * z);
        }
        // the lintel beam over the doorway
        c.outline(0, 0.0);
        c.stroke(0x2a1a10ff, 2.0 * ink);
        let fa = if along_x {
            at(u0, v1, dh)
        } else {
            at(u1, v1, dh)
        };
        let fb = if along_x {
            at(u1, v1, dh)
        } else {
            at(u1, v0, dh)
        };
        c.line(fa.0, fa.1, fb.0, fb.1);
        c.outline(INK, ink);
    }

    /// Does the wall on this side of ring tile (x, y) have a window?
    /// (`Map::wall_window`)
    fn inner_window_here(&self, x: i32, y: i32, side: Side, _b: &Building) -> bool {
        match side {
            Side::N => self.map.wall_window(x, y, true),
            Side::W => self.map.wall_window(x, y, false),
            _ => false,
        }
    }

    /// A window on the inner face of a back wall at storey `k`: its deep
    /// reveal, the sky (or the night) in its panes, the mullions, a sill;
    /// and by day a pool of light on the floor below it.
    #[allow(clippy::too_many_arguments)]
    fn inner_window(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        at: &dyn Fn(f32, f32, f32) -> (f32, f32),
        along_x: bool,
        plane: f32,
        k: u8,
        pool: bool,
        z: f32,
    ) {
        let ink = self.pix.max(z);
        let sh = STOREY_PX * z;
        let base = k as f32 * sh;
        // a point on the face: s along it (-0.5..0.5, left to right as the
        // eye sees it), h up from the storey's floor
        let f = |s: f32, h: f32| {
            if along_x {
                at(s, plane + 0.004, base + h)
            } else {
                at(plane + 0.004, -s, base + h)
            }
        };
        let quad = |c: &mut Canvas, s0: f32, s1: f32, h0: f32, h1: f32| {
            c.poly(&[f(s0, h0), f(s1, h0), f(s1, h1), f(s0, h1)]);
        };
        let (s0, s1) = (-0.19, 0.19);
        let (h0, h1) = (sh * 0.36, sh * 0.82);
        let dark = self.view_light().0;
        let day = (1.0 - dark / 0.55).clamp(0.0, 1.0);
        // the pool of light it lets in, on the floor before it
        if pool && day > 0.05 {
            c.outline(0, 0.0);
            c.fill(with_a(0xfff0c8ff, 0.16 * day));
            let g = |s: f32, d: f32| {
                if along_x {
                    at(s, plane + d, base)
                } else {
                    at(plane + d, -s, base)
                }
            };
            c.poly(&[
                g(s0 + 0.06, 0.02),
                g(s1 + 0.06, 0.02),
                g(s1 + 0.3, 0.62),
                g(s0 + 0.3, 0.62),
            ]);
        }
        c.outline(INK, ink);
        // the reveal, and the glass in it
        c.fill(0x1e140cff);
        quad(c, s0 - 0.04, s1 + 0.04, h0 - sh * 0.04, h1 + sh * 0.03);
        c.outline(0, 0.0);
        let sky = if day > 0.5 {
            0x9ab4c8ffu32
        } else if day > 0.1 {
            0x6a7a96ff
        } else {
            0x161e30ff
        };
        c.fill(sky);
        quad(c, s0, s1, h0, h1);
        // the light on the glass: a streak by day, the moon's glint by night
        c.fill(if day > 0.1 { 0xffffff50 } else { 0x8aa0c040 });
        c.poly(&[
            f(s0 + 0.03, h0 + sh * 0.1),
            f(s0 + 0.09, h0 + sh * 0.1),
            f(s0 + 0.2, h1 - sh * 0.03),
            f(s0 + 0.14, h1 - sh * 0.03),
        ]);
        // the mullions and the transom
        c.stroke(0x2a1a10ff, 1.2 * ink);
        let (a, b) = (f(0.0, h0), f(0.0, h1));
        c.line(a.0, a.1, b.0, b.1);
        let hm = h0 + (h1 - h0) * 0.62;
        let (a, b) = (f(s0, hm), f(s1, hm));
        c.line(a.0, a.1, b.0, b.1);
        // the sill
        c.outline(INK, ink);
        c.fill(0x6a4a30ff);
        quad(c, s0 - 0.06, s1 + 0.06, h0 - sh * 0.07, h0 - sh * 0.03);
        c.outline(0, 0.0);
        let _ = (x, y);
    }
}
