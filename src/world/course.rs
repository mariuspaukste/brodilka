//! **The Proving Ground**: where Velaquara's arsenal tries its steam
//! carriages (`game/carriage.rs`), on the blocks east of the Powder Yard,
//! both sides of the canal there.
//!
//! The north part runs the width of two blocks, the avenue between them
//! taken in: a long straight of basalt setts from a gate on the avenue to a
//! **crash wall** of crates and kegs against the west berm, a **slalom** of
//! red-painted barrels along it, a **skid pad** of setts kept oiled and wet,
//! a stretch of **mud** and a pit of **sand**, and at its east end a timber
//! **kicker** at the quay's edge to jump the canal. Across the canal, the
//! south part: the landing, a **banked turn** of rammed earth in its far
//! corner, and two small kickers along the way back to its gate on the
//! avenue, whose bridge leads round into the north part again: a lap.
//!
//! A berm of sandbags rings it all. The engine-master keeps by the north
//! gate, two carriages of the arsenal's standing ready for whoever would try
//! them. The barrels, crates, kegs and bottles are not part of the map: it
//! keeps only where they are set out (`Map::course`), as the Powder Yard
//! keeps its own.
use super::yard::{P_BOTTLE, P_KEG};
use super::*;

/// the north part, x0, y0, x1, y1 (one past the last), berm and all
pub const NORTH: (i32, i32, i32, i32) = (47, 848, 92, 860);
/// the south part
pub const SOUTH: (i32, i32, i32, i32) = (71, 863, 92, 875);

/// what the ground is, for a carriage's grip (`course_surf`)
pub const SURF_SETTS: u8 = 0;
/// setts oiled and kept wet: the skid pad
pub const SURF_WET: u8 = 1;
pub const SURF_MUD: u8 = 2;

/// A ramp of timber: it rises along `dir` from `at` for `len` tiles to a
/// lip `h` levels up, `half` tiles either side of its middle line.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kicker {
    pub at: (f32, f32),
    pub dir: (f32, f32),
    pub len: f32,
    pub half: f32,
    pub h: f32,
}

impl Kicker {
    /// Along it from its foot and across it from its middle line.
    pub fn local(&self, x: f32, y: f32) -> (f32, f32) {
        let (dx, dy) = (x - self.at.0, y - self.at.1);
        (
            dx * self.dir.0 + dy * self.dir.1,
            -dx * self.dir.1 + dy * self.dir.0,
        )
    }
    /// Its height at (x, y), if (x, y) is on it.
    pub fn height(&self, x: f32, y: f32) -> Option<f32> {
        let (u, v) = self.local(x, y);
        if u < 0.0 || u > self.len || v.abs() > self.half {
            return None;
        }
        // a little curved, steepening to the lip
        let t = u / self.len;
        Some(self.h * (0.55 * t + 0.45 * t * t))
    }
    /// The world point `u` along it and `v` across.
    pub fn point(&self, u: f32, v: f32) -> (f32, f32) {
        (
            self.at.0 + self.dir.0 * u - self.dir.1 * v,
            self.at.1 + self.dir.1 * u + self.dir.0 * v,
        )
    }
}

/// A banked turn: a quarter ring about `c` from radius `r0` to `r1`,
/// between the angles `a0` and `a1` (radians, from +x towards +y), rising
/// outward to `h` levels at its rim.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bank {
    pub c: (f32, f32),
    pub r0: f32,
    pub r1: f32,
    pub a0: f32,
    pub a1: f32,
    pub h: f32,
}

impl Bank {
    pub fn height(&self, x: f32, y: f32) -> Option<f32> {
        let (dx, dy) = (x - self.c.0, y - self.c.1);
        let r = (dx * dx + dy * dy).sqrt();
        if r < self.r0 || r > self.r1 {
            return None;
        }
        let a = dy.atan2(dx);
        if a < self.a0 - 0.001 || a > self.a1 + 0.001 {
            return None;
        }
        let t = (r - self.r0) / (self.r1 - self.r0);
        Some(self.h * t * t * (3.0 - 2.0 * t) * 0.6 + self.h * 0.4 * t)
    }
    /// The world point at radius `r`, angle `a`.
    pub fn point(&self, r: f32, a: f32) -> (f32, f32) {
        (self.c.0 + r * a.cos(), self.c.1 + r * a.sin())
    }
}

/// A carriage of the arsenal's, kept ready on its stand: model, x, y, heading.
pub type Stand = (usize, f32, f32, f32);

/// How the Proving Ground is set out.
#[derive(Clone, Default, Debug)]
pub struct CoursePlan {
    /// its parts' insides (within the berm): x0, y0, x1, y1 (exclusive);
    /// empty when the world has none
    pub parts: Vec<(i32, i32, i32, i32)>,
    pub kickers: Vec<Kicker>,
    pub bank: Option<Bank>,
    /// the skid pad and the mud: x0, y0, x1, y1 (exclusive), what
    pub patches: Vec<(i32, i32, i32, i32, u8)>,
    /// what stands about, as the yard's (`yard::P_*`, and `P_CRATE`): kind,
    /// x, y, height above the ground
    pub props: Vec<(u8, f32, f32, f32)>,
    /// the carriages' stands
    pub stands: Vec<Stand>,
    /// where the engine-master keeps
    pub master: (i32, i32),
    /// the tile each kicker (then the bank) is drawn from: its first in
    /// drawing order, so whatever stands on it is drawn after
    pub anchors: Vec<(i32, i32)>,
}

/// a crate, set out in the course's crash wall
pub const P_CRATE: u8 = 10;
/// a marker barrel of the slalom, painted red
pub const P_MARKER: u8 = 11;
/// how big a crate of the crash wall is (half its side)
pub const CRATE_HALF: f32 = 0.3;

impl Map {
    /// On the Proving Ground, within its berm.
    pub fn in_course(&self, x: i32, y: i32) -> bool {
        self.course
            .parts
            .iter()
            .any(|&(x0, y0, x1, y1)| x >= x0 && y >= y0 && x < x1 && y < y1)
    }

    /// How high the course's kickers and bank raise the ground at (x, y),
    /// over the ground itself, in levels.
    pub fn course_h(&self, x: f32, y: f32) -> f32 {
        let c = &self.course;
        if c.parts.is_empty() {
            return 0.0;
        }
        let mut h = 0.0f32;
        for k in &c.kickers {
            if let Some(v) = k.height(x, y) {
                h = h.max(v);
            }
        }
        if let Some(b) = &c.bank {
            if let Some(v) = b.height(x, y) {
                h = h.max(v);
            }
        }
        h
    }

    /// The course's ground at tile (x, y): setts, the skid pad, the mud.
    pub fn course_surf(&self, x: i32, y: i32) -> u8 {
        for &(x0, y0, x1, y1, k) in &self.course.patches {
            if x >= x0 && y >= y0 && x < x1 && y < y1 {
                return k;
            }
        }
        SURF_SETTS
    }

    /// Lay out the Proving Ground: after the rest of the city, over what
    /// stood there.
    pub(super) fn proving_ground(&mut self) {
        let (nx0, ny0, nx1, ny1) = NORTH;
        let (sx0, sy0, sx1, sy1) = SOUTH;
        // the setts, everything cleared off them; the two footbridges that
        // crossed the canal here are gone (the avenue's bridge stays)
        for (x0, y0, x1, y1) in [NORTH, SOUTH] {
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = idx(x, y);
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_NONE;
                    self.style[i] = 0;
                    self.road[i] = true;
                    self.res[i] = 12;
                }
            }
        }
        for y in ny1..sy0 {
            for x in nx0..nx1 {
                if !(68..71).contains(&x) {
                    let i = idx(x, y);
                    self.t[i] = T_WATER;
                    self.o[i] = O_NONE;
                    self.road[i] = false;
                }
            }
        }
        // whoever the city set to stroll or stand watch here goes elsewhere
        self.npcs.retain(|&(_, x, y)| {
            !((x >= nx0 && y >= ny0 && x < nx1 && y < ny1)
                || (x >= sx0 && y >= sy0 && x < sx1 && y < sy1))
        });
        // the berm round the north part: a gate on the avenue, the gap at
        // the kicker, and the way out onto the avenue's bridge
        let jump_gap = 84..=86;
        for x in nx0..nx1 {
            if !(57..=59).contains(&x) {
                self.set_o(x, ny0, O_SANDBAG);
            }
            if !jump_gap.contains(&x) && !(68..=70).contains(&x) {
                self.set_o(x, ny1 - 1, O_SANDBAG);
            }
        }
        for y in ny0..ny1 {
            self.set_o(nx0, y, O_SANDBAG);
            self.set_o(nx1 - 1, y, O_SANDBAG);
        }
        // and round the south part: open along the canal where the jump
        // comes down, a gate onto the avenue in the west
        for x in sx0..sx1 {
            self.set_o(x, sy1 - 1, O_SANDBAG);
            if x < 83 {
                self.set_o(x, sy0, O_SANDBAG);
            }
        }
        for y in sy0..sy1 {
            if !(868..=872).contains(&y) {
                self.set_o(sx0, y, O_SANDBAG);
            }
            self.set_o(sx1 - 1, y, O_SANDBAG);
        }
        // red flags at the gates
        for (x, y) in [(56, ny0), (60, ny0), (sx0, 867), (sx0, 873)] {
            self.set_o(x, y, O_FLAGPOLE);
        }
        self.course.parts = vec![
            (nx0 + 1, ny0 + 1, nx1 - 1, ny1),
            (68, ny1, 71, sy0),
            (sx0 + 1, sy0, sx1 - 1, sy1 - 1),
        ];
        // the sand pit, the skid pad, the mud
        for y in ny0 + 1..ny1 - 1 {
            for x in 87..nx1 - 1 {
                let i = idx(x, y);
                self.t[i] = T_SAND;
                self.road[i] = false;
            }
        }
        for y in 856..ny1 - 1 {
            for x in 72..80 {
                let i = idx(x, y);
                self.t[i] = T_DIRT;
                self.road[i] = false;
            }
        }
        self.course.patches = vec![(72, 849, 81, 853, SURF_WET), (72, 856, 80, 859, SURF_MUD)];
        // the kicker at the quay's edge, rising south to its lip over the
        // water; the bank in the south part's far corner; two small kickers
        // on the way back
        self.course.kickers = vec![
            Kicker {
                at: (85.0, 855.6),
                dir: (0.0, 1.0),
                len: 3.9,
                half: 1.4,
                h: 1.4,
            },
            Kicker {
                at: (79.2, 871.8),
                dir: (-1.0, 0.0),
                len: 2.0,
                half: 1.1,
                h: 0.5,
            },
            Kicker {
                at: (75.6, 871.8),
                dir: (-1.0, 0.0),
                len: 2.0,
                half: 1.1,
                h: 0.5,
            },
        ];
        self.course.bank = Some(Bank {
            c: (80.8, 867.8),
            r0: 2.8,
            r1: 5.6,
            a0: 0.0,
            a1: std::f32::consts::FRAC_PI_2,
            h: 1.3,
        });
        // what stands on a kicker or the bank is not walked over
        for y in ny0..sy1 {
            for x in nx0..nx1 {
                let (fx, fy) = (x as f32, y as f32);
                let on = [
                    (0.0, 0.0),
                    (0.3, 0.3),
                    (-0.3, 0.3),
                    (0.3, -0.3),
                    (-0.3, -0.3),
                ]
                .iter()
                .any(|&(dx, dy)| self.course_h(fx + dx, fy + dy) > 0.05);
                if on && self.in_course(x, y) {
                    let i = idx(x, y);
                    self.o[i] = O_KICKER;
                    self.road[i] = true;
                    self.t[i] = T_COBBLE;
                }
            }
        }
        // each one drawn from its first tile in drawing order
        let n = self.course.kickers.len() + 1;
        let mut anchors: Vec<Option<(i32, i32)>> = vec![None; n];
        for y in ny0..sy1 {
            for x in nx0..nx1 {
                if self.o[idx(x, y)] != O_KICKER {
                    continue;
                }
                let (fx, fy) = (x as f32, y as f32);
                for (k, a) in anchors.iter_mut().enumerate() {
                    let on = [
                        (0.0, 0.0),
                        (0.3, 0.3),
                        (-0.3, 0.3),
                        (0.3, -0.3),
                        (-0.3, -0.3),
                    ]
                    .iter()
                    .any(|&(dx, dy)| {
                        let (px, py) = (fx + dx, fy + dy);
                        if k < n - 1 {
                            self.course.kickers[k]
                                .height(px, py)
                                .is_some_and(|h| h > 0.05)
                        } else {
                            self.course
                                .bank
                                .is_some_and(|b| b.height(px, py).is_some_and(|h| h > 0.05))
                        }
                    });
                    if on && a.is_none_or(|(ax, ay)| (x + y, x) < (ax + ay, ax)) {
                        *a = Some((x, y));
                    }
                }
            }
        }
        self.course.anchors = anchors.into_iter().map(|a| a.unwrap_or((-1, -1))).collect();
        let mut props = vec![];
        // the crash wall: crates two high against the west berm, a row of
        // ale kegs before them, bottles along their tops
        for k in 0..12 {
            let y = 850.4 + k as f32 * 0.62;
            for z in 0..2 {
                props.push((P_CRATE, 49.0, y, z as f32 * CRATE_HALF * 1.72));
            }
            if k % 2 == 0 {
                props.push((P_BOTTLE, 49.0, y + 0.3, CRATE_HALF * 3.44));
            }
        }
        for k in 0..8 {
            props.push((P_KEG, 50.0, 850.6 + k as f32 * 0.95, 0.0));
        }
        // the slalom down the straight
        for (k, x) in [55.0f32, 58.5, 62.0, 65.5].into_iter().enumerate() {
            let _ = k;
            props.push((P_MARKER, x, 854.5, 0.0));
        }
        // and a pair of marker barrels each side of the kicker's foot
        for x in [83.2f32, 86.8] {
            props.push((P_MARKER, x, 854.6, 0.0));
        }
        self.course.props = props;
        // the arsenal's carriages on their stands by the gate, the
        // engine-master beside them with his bench and coal
        self.course.stands = vec![
            (crate::bake::carriage::PHAETON, 53.6, 851.0, 0.0),
            (crate::bake::carriage::TRACTION, 64.0, 851.0, 0.0),
        ];
        let (mx, my) = (61, 849);
        self.set_o(mx + 1, my, O_WORKTABLE);
        self.set_o(mx - 6, my, O_WOODPILE);
        self.set_o(mx - 7, my, O_BARREL);
        self.course.master = (mx, my);
        self.npcs.push((V_ENGINE, mx, my));
        self.pois.push(("The Proving Ground", 70, 852));
    }
}
