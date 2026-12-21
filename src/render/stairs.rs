//! Stairs, as they are built (`world/stairs.rs` lays them out): a flight of
//! timber or of stone, one tile or two long, climbing north or west; a
//! lacquered stair; a ladder leaning on the wall; a spiral of stone, timber
//! or iron winding about its newel.
//!
//! A flight is drawn in its own frame: `a` runs along it from its foot (0)
//! to the wall it climbs to (1), `b` across it (its open side, +b, the one
//! the eye sees). A long flight's foot tile holds its lower half and the
//! head behind it the upper; each is drawn with its own tile, the head
//! first, as tiles are.

use super::*;
use crate::world::stairs::*;

/// The colours of a flight: tread, riser, side (the stringer or the
/// stone's face), and its rail.
#[derive(Clone, Copy)]
struct Hue {
    tread: u32,
    riser: u32,
    side: u32,
    rail: u32,
}

const TIMBER: Hue = Hue {
    tread: 0x7a5634ff,
    riser: 0x4e3420ff,
    side: 0x3a2616ff,
    rail: 0x2a1a0eff,
};
const LACQUER: Hue = Hue {
    tread: 0x6a3a24ff,
    riser: 0x3e1e14ff,
    side: 0x5a1c14ff,
    rail: 0xa8281cff,
};
const BAMBOO: Hue = Hue {
    tread: 0xb09a58ff,
    riser: 0x7a6838ff,
    side: 0x6a5830ff,
    rail: 0x8a7440ff,
};
const IRON: Hue = Hue {
    tread: 0x4a5450ff,
    riser: 0x2a3230ff,
    side: 0x1e2422ff,
    rail: 0x1a2020ff,
};

impl Game {
    /// The stone a house's stairs are cut from.
    fn stair_stone(&self, x: i32, y: i32) -> Hue {
        let style = self
            .map
            .building_at(x, y)
            .map(|b| self.map.buildings[b].style & 0x7f)
            .unwrap_or(0);
        match style {
            // the dwarves' granite
            WALL_DWARF => Hue {
                tread: 0x77726aff,
                riser: 0x55514bff,
                side: 0x45423dff,
                rail: 0x2a2826ff,
            },
            // marble: Rome, the villas and the palace
            WALL_ROMAN | WALL_MARBLE | WALL_VILLA | WALL_VPALACE | WALL_PALACE => Hue {
                tread: 0xd6cebeff,
                riser: 0xa9a191ff,
                side: 0x8c8576ff,
                rail: 0x5e584eff,
            },
            // the desert's mud plaster, the havelis' sandstone
            WALL_TOWERHOUSE | WALL_HAVELI | WALL_MUDWALL | WALL_MUDTOWER => Hue {
                tread: 0xbc9a6eff,
                riser: 0x94724fff,
                side: 0x7a5c40ff,
                rail: 0x4e3a28ff,
            },
            _ => Hue {
                tread: 0x8c867aff,
                riser: 0x5f5b53ff,
                side: 0x4b4741ff,
                rail: 0x2e2c28ff,
            },
        }
    }

    fn stair_hue(&self, kind: u8, x: i32, y: i32) -> Hue {
        let eastern = self.map.building_at(x, y).is_some_and(|b| {
            matches!(
                self.map.buildings[b].style & 0x7f,
                WALL_CHINA | WALL_CHPALACE | WALL_PAGODA
            )
        });
        match kind {
            SK_STONE | SK_SPIRAL => self.stair_stone(x, y),
            SK_RED => LACQUER,
            SK_IRON => IRON,
            SK_LADDER if eastern => BAMBOO,
            _ => TIMBER,
        }
    }

    /// Stairs (`O_STAIRS`) or the head of a long flight (`O_FLIGHT`) on
    /// tile (x, y), the flight's foot at height `base` (in levels).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn stairs(
        &self,
        c: &mut Canvas,
        o: u8,
        x: i32,
        y: i32,
        base: f32,
        style: u8,
        z: f32,
    ) {
        let kind = stair_kind(style);
        let west = style & STAIR_WEST != 0;
        let hue = self.stair_hue(kind, x, y);
        if winds(kind) {
            self.spiral(c, x, y, base, kind, hue, z);
            return;
        }
        if kind == SK_LADDER {
            self.ladder(c, x, y, base, west, hue, z);
            return;
        }
        let long = style & STAIR_LONG != 0 || o == O_FLIGHT;
        // a long flight's tile holds half its steps
        let (n, k0, k1) = match (long, o == O_FLIGHT) {
            (false, _) => (6, 0, 6),
            (true, false) => (10, 0, 5),
            (true, true) => (10, 5, 10),
        };
        self.stair_flight(c, x, y, base, west, kind, hue, n, k0, k1, z);
    }

    /// The point `a` along a flight on (x, y), `b` across it, `h` levels up.
    fn fpt(&self, x: i32, y: i32, west: bool, a: f32, b: f32, h: f32) -> (f32, f32) {
        let (wx, wy) = if west {
            (x as f32 + 0.5 - a, y as f32 + b)
        } else {
            (x as f32 + b, y as f32 + 0.5 - a)
        };
        let (sx, sy) = self.to_screen(wx, wy);
        (sx, sy - h * LH * self.zoom)
    }

    /// Steps k0..k1 of a flight of n, on this tile.
    #[allow(clippy::too_many_arguments)]
    fn stair_flight(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        base: f32,
        west: bool,
        kind: u8,
        hue: Hue,
        n: usize,
        k0: usize,
        k1: usize,
        z: f32,
    ) {
        let ink = self.pix.max(z);
        let m = (k1 - k0) as f32;
        // a lacquered stair is narrow and steep, railed both sides
        let half = if kind == SK_RED { 0.34 } else { 0.42 };
        let (b0, b1) = (-half, half);
        let p = |a: f32, b: f32, h: f32| self.fpt(x, y, west, a, b, h);
        let top_of = |k: usize| base + STOREY * (k + 1) as f32 / n as f32;
        // a timber flight stands on a stringer, open beneath its upper
        // steps; stone is solid to the floor
        let solid = kind == SK_STONE;
        // back to front, so each step hides the one behind it
        for k in (k0..k1).rev() {
            let j = (k - k0) as f32;
            let (a0, a1) = (j / m, (j + 1.0) / m);
            let top = top_of(k);
            let low = if solid {
                base
            } else {
                (top - STOREY * 2.6 / n as f32).max(base)
            };
            c.outline(INK, ink);
            // its side, toward +b
            c.fill(hue.side);
            c.poly(&[
                p(a0, b1, low),
                p(a1, b1, low),
                p(a1, b1, top),
                p(a0, b1, top),
            ]);
            // its riser, toward its foot
            c.fill(hue.riser);
            c.poly(&[
                p(a0, b0, top - STOREY / n as f32),
                p(a0, b1, top - STOREY / n as f32),
                p(a0, b1, top),
                p(a0, b0, top),
            ]);
            // its tread
            c.fill(hue.tread);
            c.poly(&[
                p(a0, b0, top),
                p(a0, b1, top),
                p(a1, b1, top),
                p(a1, b0, top),
            ]);
            c.outline(0, 0.0);
            // the nosing worn pale along the tread's edge, and the shadow
            // the step above casts at its back
            c.stroke(
                if kind == SK_STONE {
                    0xffffff30
                } else {
                    0xffe0b028
                },
                ink,
            );
            let (l, r) = (p(a0, b0 + 0.04, top), p(a0, b1 - 0.04, top));
            c.line(l.0, l.1, r.0, r.1);
            if k + 1 < k1 {
                c.fill(0x00000030);
                let back = a0 + (a1 - a0) * 0.7;
                c.poly(&[
                    p(back, b0, top),
                    p(back, b1, top),
                    p(a1, b1, top),
                    p(a1, b0, top),
                ]);
            }
            // timber: a nail head at either end of the board
            if !solid && kind != SK_RED {
                c.fill(0x2a1a10c0);
                for b in [b0 + 0.08, b1 - 0.08] {
                    let q = p((a0 + a1) * 0.5, b, top);
                    c.rect(q.0 - 0.5 * ink, q.1 - 0.5 * ink, ink, ink);
                }
            }
        }
        // the stringer's underside, timber: the board the steps sit on,
        // down to the floor at the foot
        if !solid {
            c.outline(INK, ink);
            c.fill(hue.side);
            let (ha, hb) = (top_of(k0), top_of(k1 - 1));
            let drop = STOREY * 2.6 / n as f32;
            c.poly(&[
                p(0.0, b1, (ha - drop).max(base)),
                p(1.0, b1, (hb - drop).max(base)),
                p(1.0, b1, (hb - drop).max(base) + 0.12),
                p(0.0, b1, (ha - drop).max(base) + 0.12),
            ]);
            c.outline(0, 0.0);
        }
        // the rail up its open side (both, lacquered), posts at its foot
        // and head
        if kind != SK_STONE {
            let rail = 0.9;
            let (ha, hb) = (base + STOREY * k0 as f32 / n as f32, top_of(k1 - 1));
            let sides: &[f32] = if kind == SK_RED { &[b0, b1] } else { &[b1] };
            for &b in sides {
                let (a, e) = (p(0.0, b, ha + rail), p(1.0, b, hb + rail));
                c.ink_line(a, e, hue.rail, 1.4 * ink);
                if k0 == 0 {
                    let (f0, f1) = (
                        p(0.06, b, ha + STOREY / n as f32),
                        p(0.06, b, ha + rail + 0.12),
                    );
                    c.ink_line(f0, f1, hue.rail, 2.0 * ink);
                    if kind == SK_RED {
                        // a gilt knob on the newel
                        c.fill(0xd8a838ff);
                        c.ell(f1.0, f1.1, 1.6 * ink, 1.2 * ink);
                    }
                }
                // balusters
                let posts = (k1 - k0) / 2;
                for q in 1..=posts {
                    let a = q as f32 / (posts as f32 + 0.5);
                    let hh = ha + (hb - ha) * a;
                    let (s0, s1) = (p(a, b, hh), p(a, b, hh + rail));
                    c.stroke(hue.rail, 0.8 * ink);
                    c.line(s0.0, s0.1, s1.0, s1.1);
                }
            }
        }
    }

    /// A ladder leaning on the wall it climbs to.
    #[allow(clippy::too_many_arguments)]
    fn ladder(&self, c: &mut Canvas, x: i32, y: i32, base: f32, west: bool, hue: Hue, z: f32) {
        let ink = self.pix.max(z);
        let p = |a: f32, b: f32, h: f32| self.fpt(x, y, west, a, b, h);
        let (a0, a1) = (0.18, 0.94);
        let (h0, h1) = (base, base + STOREY + 0.45);
        let at = |t: f32, b: f32| p(a0 + (a1 - a0) * t, b, h0 + (h1 - h0) * t);
        // its shadow on the floor
        c.fill(0x00000038);
        c.poly(&[
            p(a0, -0.3, base),
            p(a0, 0.3, base),
            p(a1, 0.3, base),
            p(a1, -0.3, base),
        ]);
        // the far rail, the rungs, the near rail
        c.ink_line(at(0.0, -0.27), at(1.0, -0.27), hue.riser, 1.6 * ink);
        let rungs = 8;
        for k in 1..=rungs {
            let t = k as f32 / (rungs as f32 + 1.0) * (STOREY / (h1 - h0)) * 1.05;
            if t >= 1.0 {
                break;
            }
            c.ink_line(at(t, -0.27), at(t, 0.27), hue.tread, 1.1 * ink);
        }
        c.ink_line(at(0.0, 0.27), at(1.0, 0.27), hue.tread, 1.8 * ink);
    }

    /// A spiral stair about its newel, a turn and a little less to the
    /// storey; the lowest step toward the room.
    #[allow(clippy::too_many_arguments)]
    fn spiral(&self, c: &mut Canvas, x: i32, y: i32, base: f32, kind: u8, hue: Hue, z: f32) {
        let ink = self.pix.max(z);
        let (cx, cy) = (x as f32, y as f32);
        let pt = |r: f32, th: f32, h: f32| {
            let (sx, sy) = self.to_screen(cx + r * th.cos(), cy + r * th.sin());
            (sx, sy - h * LH * self.zoom)
        };
        let n = 13;
        let sweep = std::f32::consts::TAU * 0.88;
        let dth = sweep / n as f32;
        // the first step faces the room (+x +y), and they climb round
        // anticlockwise as the eye sees them
        let th0 = std::f32::consts::FRAC_PI_4 - dth * 0.5;
        let (r_in, r_out) = (0.09, 0.47);
        let thick = match kind {
            SK_IRON => 0.07,
            SK_WSPIRAL => 0.14,
            _ => 0.26,
        };
        let newel = match kind {
            SK_IRON => 0.05,
            SK_WSPIRAL => 0.1,
            _ => 0.11,
        };
        // the steps, and the newel among them, farthest first
        let mut order: Vec<(f32, Option<usize>)> = (0..n)
            .map(|k| {
                let m = th0 + dth * (k as f32 + 0.5);
                (m.cos() + m.sin(), Some(k))
            })
            .collect();
        order.push((0.0, None));
        order.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let top_h = base + STOREY;
        for (_, k) in order {
            let Some(k) = k else {
                // the newel, floor to the storey above (and a little over)
                let (b0, b1) = (pt(0.0, 0.0, base), pt(0.0, 0.0, top_h + 0.3));
                let w = newel * 64.0 * self.zoom;
                c.outline(INK, ink);
                c.fill(hue.side);
                c.rect(b1.0 - w / 2.0, b1.1, w, b0.1 - b1.1);
                c.fill(hue.tread);
                c.rect(b1.0 - w / 2.0, b1.1, w * 0.45, b0.1 - b1.1);
                c.outline(0, 0.0);
                if kind == SK_IRON {
                    c.fill(0xc8a040ff);
                    c.ell(b1.0, b1.1, 2.0 * ink, 1.5 * ink);
                }
                continue;
            };
            let (ta, tb) = (th0 + dth * k as f32, th0 + dth * (k as f32 + 1.0));
            let tm = (ta + tb) * 0.5;
            let h = base + STOREY * (k + 1) as f32 / n as f32;
            let hl = h - thick;
            c.outline(INK, ink);
            // the outer edge, where it faces the eye
            if tm.cos() + tm.sin() > -0.5 {
                c.fill(hue.riser);
                c.poly(&[
                    pt(r_out, ta, hl),
                    pt(r_out, tm, hl),
                    pt(r_out, tb, hl),
                    pt(r_out, tb, h),
                    pt(r_out, tm, h),
                    pt(r_out, ta, h),
                ]);
            }
            // the leading edge of the step (its riser), where it shows
            let face = |th: f32| -(th.sin()) + th.cos();
            if face(ta) < 0.4 {
                c.fill(hue.side);
                c.poly(&[
                    pt(r_in, ta, hl),
                    pt(r_out, ta, hl),
                    pt(r_out, ta, h),
                    pt(r_in, ta, h),
                ]);
            }
            // the tread
            c.fill(hue.tread);
            c.poly(&[
                pt(r_in, ta, h),
                pt(r_out, ta, h),
                pt(r_out, tm, h),
                pt(r_out, tb, h),
                pt(r_in, tb, h),
            ]);
            c.outline(0, 0.0);
            // its leading edge catches the light
            c.stroke(
                if kind == SK_IRON {
                    0xc8d0d040
                } else {
                    0xffffff2a
                },
                ink,
            );
            let (l, r) = (pt(r_in + 0.04, ta, h), pt(r_out - 0.02, ta, h));
            c.line(l.0, l.1, r.0, r.1);
            // iron: a baluster from each step's outer corner, and the
            // handrail over it to the next
            if kind == SK_IRON {
                let r = r_out - 0.03;
                let (s0, s1) = (pt(r, ta, h), pt(r, ta, h + 0.85));
                c.stroke(hue.rail, 0.9 * ink);
                c.line(s0.0, s0.1, s1.0, s1.1);
                let rise = STOREY / n as f32;
                c.ink_line(s1, pt(r, tb, h + rise + 0.85), 0x3a4440ff, 1.0 * ink);
            }
        }
    }
}
