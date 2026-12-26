//! Black powder, and what it throws about: the physics of the Powder Yard
//! (`world/yard.rs`), and of every keg and flask the player sets off
//! anywhere else.
//!
//! **Bodies** are the loose things a blast can throw: bottles, ale kegs,
//! powder kegs, the purple flask, and what a test wall comes apart into
//! (bricks, logs, blocks of stone) or a keg bursts into (staves). Each is a
//! small rigid body, a cylinder or a box, with a place, a velocity, an
//! orientation and a spin. Gravity pulls it, the air hardly slows it; it
//! strikes the ground, the walls and whatever stands about as the columns
//! of the tiles under it (every tile's ground stands up from below, with
//! what is on it on top: a trestle, a crate, a berm of sandbags, a test
//! wall as high as what is left of it), bouncing with its own give and
//! sliding against friction; a keg on its side rolls, a bottle tips over,
//! a brick settles on a face. Bodies knock into each other as spheres.
//! Kegs, logs and staves float in the canals and bob there; glass, brick
//! and stone sink. What has lain still a moment sleeps, and costs nothing
//! until something wakes it.
//!
//! A **blast** throws everything within its reach outward and upward, the
//! harder the nearer, the lighter the further, unless a wall stands
//! between; it hurts and floors whoever stands near, lights the powder kegs
//! about it, bursts bottles near it, and beats at the test walls: each
//! blast knocks bricks off a wall and lowers it, and a wall that has taken
//! enough comes down, its pieces flying. A powder keg goes off when its
//! fuse burns down or when it is struck hard enough; the flask goes off
//! where it shatters, or in the hand of whoever holds it too long.
//!
//! Nothing here is saved: the yard is set out again as it was from the map
//! (`Map::yard`) when the player comes back to it, or the powder-master is
//! asked.
use super::*;
use crate::world::yard::*;

pub type V3 = [f32; 3];

/// the tool target that throws the lit flask (`Pl::tool_target`)
pub const THROW: usize = usize::MAX - 7;
/// seconds the flask's fuse burns once lit, and a powder keg's
pub const FLASK_FUSE: f32 = 4.0;
pub const KEG_FUSE: f32 = 5.0;
/// how far the flask can be thrown, in tiles
pub const THROW_REACH: f32 = 10.0;
/// a blast's power: a powder keg's, the flask's, the Explosion spell's
pub const POW_KEG: f32 = 1.0;
pub const POW_FLASK: f32 = 0.6;
pub const POW_SPELL: f32 = 0.45;
/// gravity, in tiles (metres) per second per second
const G: f32 = 9.8;
/// the longest step the bodies are moved in at once, and most steps a frame
const STEP: f32 = 1.0 / 90.0;
const MAX_STEPS: usize = 4;
/// the fastest anything flies
const VMAX: f32 = 30.0;
/// how many bodies and bits there may be at once
const MAX_BODIES: usize = 320;
const MAX_BITS: usize = 600;
/// bodies further from the player than this, or in another realm, wait
const AWAKE_R: f32 = 40.0;
/// seconds the player must be away from a disturbed yard before it is set
/// out again
const YARD_AWAY: f32 = 60.0;

#[inline]
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline]
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
pub fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
#[inline]
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
#[inline]
pub fn len(a: V3) -> f32 {
    dot(a, a).sqrt()
}
#[inline]
pub fn norm(a: V3) -> V3 {
    let l = len(a);
    if l < 1e-6 {
        [0.0, 0.0, 1.0]
    } else {
        mul(a, 1.0 / l)
    }
}
/// `v` turned about the unit axis `k` by `ang` radians (Rodrigues)
fn rotate(v: V3, k: V3, ang: f32) -> V3 {
    let (s, c) = ang.sin_cos();
    add(
        add(mul(v, c), mul(cross(k, v), s)),
        mul(k, dot(k, v) * (1.0 - c)),
    )
}

/// What a body is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BK {
    Bottle,
    Keg,
    Powder,
    Flask,
    Brick,
    Log,
    Block,
    Stave,
    /// a crate, or a sack, torn loose by a tornado (`twister.rs`)
    Crate,
}

impl BK {
    /// drawn and struck as a cylinder about its first axis (else a box)
    pub fn round(self) -> bool {
        matches!(
            self,
            BK::Bottle | BK::Keg | BK::Powder | BK::Flask | BK::Log
        )
    }
    pub fn floats(self) -> bool {
        matches!(self, BK::Keg | BK::Powder | BK::Log | BK::Stave | BK::Crate)
    }
    /// how much of its speed it keeps off the ground, and its friction
    fn give(self) -> (f32, f32) {
        match self {
            BK::Bottle | BK::Flask => (0.35, 0.45),
            BK::Keg | BK::Powder => (0.3, 0.55),
            BK::Brick => (0.18, 0.8),
            BK::Block | BK::Crate => (0.12, 0.9),
            BK::Log | BK::Stave => (0.28, 0.6),
        }
    }
    /// how upright a cylinder must land to stay standing
    fn stands(self) -> f32 {
        match self {
            BK::Bottle | BK::Flask => 0.88,
            BK::Log => 1.1,
            _ => 0.62,
        }
    }
}

/// One loose thing.
#[derive(Clone, Debug)]
pub struct Body {
    pub id: u32,
    pub k: BK,
    /// its middle, in tiles (z in ground levels: a level is about a metre)
    pub p: V3,
    pub v: V3,
    /// spin, radians a second about each world axis
    pub w: V3,
    /// its own axes in the world: the first along a cylinder's length or a
    /// box's longest side
    pub rot: [V3; 3],
    /// half its size along its own axes (a cylinder: half its length, its
    /// radius, its radius)
    pub half: V3,
    pub mass: f32,
    pub col: u32,
    pub asleep: bool,
    /// seconds it has lain still
    pub still: f32,
    /// on the ground (or something on it) this step
    pub ground: bool,
    /// seconds left on its lit fuse; below 0 when not lit
    pub fuse: f32,
    pub age: f32,
    /// set out by the yard, or made of what was: cleared when it is set out
    /// again
    pub yard: bool,
    /// seconds under the water
    pub wet: f32,
    pub gone: bool,
    /// lit or thrown by the player
    pub by_player: bool,
    /// the hardest knock it took this step, in tiles a second
    pub hit: f32,
    /// carried over the player's head (`carry.rs`): out of the world's
    /// physics till thrown or set down
    pub held: bool,
    /// seconds it has lain burning in a fire (`douse.rs`)
    pub burnt: f32,
    /// set out on the Proving Ground (`world/course.rs`): cleared when it
    /// is set out again
    pub course: bool,
}

impl Body {
    pub fn new(id: u32, k: BK, p: V3) -> Body {
        let (half, mass, col) = match k {
            BK::Bottle => ([0.2, 0.07, 0.07], 0.7, 0x2a6a3aff),
            BK::Keg => ([0.32, 0.27, 0.27], 9.0, 0x8a5a30ff),
            BK::Powder => ([0.32, 0.27, 0.27], 14.0, 0x3a2418ff),
            BK::Flask => ([0.09, 0.075, 0.075], 0.5, 0x7a2aa8ff),
            BK::Brick => ([0.16, 0.08, 0.05], 2.2, 0x9a4a32ff),
            BK::Log => ([0.6, 0.1, 0.1], 7.0, 0x6a4a2aff),
            BK::Block => ([0.18, 0.14, 0.11], 11.0, 0x8a8478ff),
            BK::Stave => ([0.3, 0.05, 0.016], 0.5, 0x7a5030ff),
            BK::Crate => ([0.3, 0.28, 0.26], 12.0, 0x7a5632ff),
        };
        Body {
            id,
            k,
            p,
            v: [0.0; 3],
            w: [0.0; 3],
            // standing: its length up
            rot: [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            half,
            mass,
            col,
            asleep: false,
            still: 0.0,
            ground: false,
            fuse: -1.0,
            age: 0.0,
            yard: false,
            wet: 0.0,
            gone: false,
            by_player: false,
            hit: 0.0,
            held: false,
            burnt: 0.0,
            course: false,
        }
    }

    /// Lying along `axis` rather than standing.
    pub fn lying(mut self, axis: V3) -> Body {
        let a = norm(axis);
        let b = norm(cross([0.0, 0.0, 1.0], a));
        self.rot = [a, b, cross(a, b)];
        self
    }

    /// How far it reaches from its middle along each world axis.
    pub fn ext(&self) -> V3 {
        let mut e = [0.0; 3];
        if self.k.round() {
            let a = self.rot[0];
            let r = self.half[1];
            for (i, ei) in e.iter_mut().enumerate() {
                *ei = a[i].abs() * self.half[0] + r * (1.0 - a[i] * a[i]).max(0.0).sqrt();
            }
        } else {
            for (i, ei) in e.iter_mut().enumerate() {
                *ei = (0..3).map(|j| self.rot[j][i].abs() * self.half[j]).sum();
            }
        }
        e
    }

    /// Its size as a ball, for knocking into others.
    pub fn radius(&self) -> f32 {
        if self.k.round() {
            self.half[1].max(self.half[0] * 0.55)
        } else {
            (self.half[0] * 0.7).max(self.half[1])
        }
    }

    pub fn speed(&self) -> f32 {
        len(self.v)
    }

    /// Wake it with a knock of `dv`, spinning it by `spin`.
    pub fn knock(&mut self, dv: V3, spin: V3) {
        self.v = add(self.v, dv);
        self.w = add(self.w, spin);
        let s = len(self.v);
        if s > VMAX {
            self.v = mul(self.v, VMAX / s);
        }
        self.asleep = false;
        self.still = 0.0;
    }

    /// Turn it by its spin over `h` seconds, keeping its axes square.
    fn spin(&mut self, h: f32) {
        let wl = len(self.w);
        if wl < 1e-4 {
            return;
        }
        let k = mul(self.w, 1.0 / wl);
        let a = wl * h;
        for r in self.rot.iter_mut() {
            *r = rotate(*r, k, a);
        }
        self.square();
    }

    /// Keep the axes square to each other and of unit length.
    fn square(&mut self) {
        let a = norm(self.rot[0]);
        let b = norm(sub(self.rot[1], mul(a, dot(a, self.rot[1]))));
        self.rot = [a, b, cross(a, b)];
    }

    /// Turn it a part `k` of the way towards lying at rest: a cylinder
    /// standing up or lying on its side, a box flat on its broadest face.
    fn settle(&mut self, k: f32) {
        let (from, to) = if self.k.round() {
            let a = self.rot[0];
            if a[2].abs() > self.k.stands() {
                (a, [0.0, 0.0, a[2].signum()])
            } else {
                let flat = [a[0], a[1], 0.0];
                if len(flat) < 1e-3 {
                    return;
                }
                (a, norm(flat))
            }
        } else {
            // the axis that is most nearly up goes straight up (a box lies
            // on the face across it)
            let j = (0..3)
                .max_by(|&a, &b| {
                    (self.rot[a][2].abs() / self.half[a])
                        .partial_cmp(&(self.rot[b][2].abs() / self.half[b]))
                        .unwrap()
                })
                .unwrap();
            let a = self.rot[j];
            (a, [0.0, 0.0, a[2].signum()])
        };
        let ax = cross(from, to);
        let s = len(ax);
        if s < 1e-5 {
            return;
        }
        let ang = s.atan2(dot(from, to)) * k.min(1.0);
        let kx = mul(ax, 1.0 / s);
        for r in self.rot.iter_mut() {
            *r = rotate(*r, kx, ang);
        }
        self.square();
    }
}

/// A fleck of something flung by a blast or a breakage: a spark, a shard of
/// glass, a puff of smoke, dust, a splinter, an ember, a drop.
#[derive(Clone, Debug)]
pub struct Bit {
    pub p: V3,
    pub v: V3,
    pub t: f32,
    pub life: f32,
    pub k: u8,
    pub col: u32,
    /// its size, in tiles
    pub s: f32,
}
pub const BIT_SPARK: u8 = 0;
pub const BIT_SHARD: u8 = 1;
pub const BIT_SMOKE: u8 = 2;
pub const BIT_DUST: u8 = 3;
pub const BIT_SPLINTER: u8 = 4;
pub const BIT_EMBER: u8 = 5;
pub const BIT_DROP: u8 = 6;
/// a hailstone (`storm.rs`): bounces, lies a moment, melts
pub const BIT_HAIL: u8 = 7;
/// a leaf or a wisp of chaff on the wind (`storm.rs`): it flutters and
/// hardly falls
pub const BIT_LEAF: u8 = 8;

/// A blast's fire and flash, as they are drawn.
#[derive(Clone, Debug)]
pub struct Flash {
    pub p: V3,
    pub t: f32,
    pub power: f32,
    /// how far it reached
    pub r: f32,
}
/// seconds a blast's fireball lasts
pub const FLASH_T: f32 = 0.75;

/// The bodies, bits and blasts about the world.
#[derive(Default)]
pub struct Blast {
    pub bodies: Vec<Body>,
    pub bits: Vec<Bit>,
    pub flashes: Vec<Flash>,
    pub next: u32,
    /// the yard has been set out since the game began or was loaded
    pub stocked: bool,
    /// something in the yard has been moved or broken since
    pub dirty: bool,
    /// seconds the player has been away from the disturbed yard
    pub away: f32,
    /// the fuse of the flask lit in the player's hand
    pub held: Option<f32>,
    /// seconds until the next hiss of a burning fuse
    pub hiss: f32,
    /// where the player stood last frame
    pub last_pl: (f32, f32),
    /// a stream of chance of its own, so the rest of the game's is not
    /// disturbed by every bottle
    pub seed: u32,
    /// the wake spreading behind the player's boat: x, y, age
    pub wake: Vec<[f32; 3]>,
    /// trees and bushes struck by a blast's shock, springing back: tile, how
    /// hard (across the screen), and how long ago
    pub sways: Vec<(i32, i32, f32, f32)>,
    wake_t: f32,
}

impl Blast {
    pub(super) fn rnd(&mut self) -> f32 {
        // xorshift
        let mut x = self.seed.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    /// between -1 and 1
    fn sym(&mut self) -> f32 {
        self.rnd() * 2.0 - 1.0
    }
    fn rvec(&mut self, k: f32) -> V3 {
        [self.sym() * k, self.sym() * k, self.sym() * k]
    }
    pub fn add_body(&mut self, mut b: Body) -> u32 {
        self.next += 1;
        b.id = self.next;
        if self.bodies.len() >= MAX_BODIES {
            // the oldest rubble goes first
            if let Some(i) = self
                .bodies
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    matches!(b.k, BK::Brick | BK::Block | BK::Log | BK::Stave | BK::Crate)
                })
                .max_by(|a, b| a.1.age.partial_cmp(&b.1.age).unwrap())
                .map(|(i, _)| i)
            {
                self.bodies.swap_remove(i);
            } else {
                return 0;
            }
        }
        self.bodies.push(b);
        self.next
    }
    pub(super) fn bit(&mut self, b: Bit) {
        if self.bits.len() < MAX_BITS {
            self.bits.push(b);
        }
    }
    pub fn find(&self, id: u32) -> Option<usize> {
        self.bodies.iter().position(|b| b.id == id)
    }
}

/// A tile's column, as the bodies meet it.
#[derive(Clone, Copy, Debug)]
pub struct Col {
    /// the top of the ground and what stands on it, in ground levels
    pub top: f32,
    /// the water's face where there is water (else NaN)
    pub water: f32,
    /// a house: what comes down on its roof is gone over it
    pub roof: bool,
    /// the gulf between the realms, or off the map: gone
    pub void: bool,
    /// a test wall
    pub wall: bool,
}

/// How high what stands on a tile rises over its ground, for the bodies.
fn stands_h(m: &Map, i: usize, o: u8) -> f32 {
    match o {
        O_TESTWALL => {
            let mat = m.style[i] & 3;
            wall_height(mat) * (0.3 + 0.7 * m.res[i] as f32 / wall_hp(mat) as f32)
        }
        O_SANDBAG => 0.75,
        O_TABLE | O_LONGTABLE | O_WORKTABLE => TRESTLE,
        O_CRATE => CRATE_TOP,
        O_BARREL => 0.85,
        O_WALL => 3.5,
        O_FENCE => 1.0,
        // posts and lamps are passed by, and what is walked through
        O_LAMP | O_FLAGPOLE | O_SIGN => 0.0,
        _ if !blocks(o) => 0.0,
        _ => size(o).1,
    }
}

/// The column of tile (x, y).
pub fn column(m: &Map, x: i32, y: i32) -> Col {
    let mut c = Col {
        top: 0.0,
        water: f32::NAN,
        roof: false,
        void: false,
        wall: false,
    };
    if !inb(x, y) {
        c.void = true;
        return c;
    }
    let i = idx(x, y);
    let t = m.t[i];
    if t == T_VOID {
        c.void = true;
        return c;
    }
    let base = m.surface(x, y);
    if m.bld[i] != 0 && !m.opened(m.bld[i] as usize - 1) {
        let b = &m.buildings[m.bld[i] as usize - 1];
        c.top = base + crate::render::STOREY * b.storeys() as f32 + 1.0;
        c.roof = true;
        return c;
    }
    if t == T_WATER {
        c.water = base - 0.1;
        c.top = base - 1.6;
        return c;
    }
    let o = m.o[i];
    c.wall = o == O_TESTWALL;
    c.top = base + stands_h(m, i, o);
    // the Proving Ground's kickers and bank
    if o == O_KICKER {
        c.top = base + m.course_h(x as f32, y as f32);
    }
    c
}

/// What happened to a body in a step, for the game to answer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    /// it went into the water, at this speed
    Splash(usize, f32),
    /// it struck something hard, at this speed
    Knock(usize, f32),
}

/// Move the bodies `idx` on by `h` seconds against the map. What befell
/// them goes into `ev`.
pub fn step(bl: &mut Blast, m: &Map, live: &[usize], h: f32, ev: &mut Vec<Ev>) {
    for &bi in live {
        let b = &mut bl.bodies[bi];
        if b.asleep || b.gone || b.held {
            continue;
        }
        b.hit = 0.0;
        let prev = b.p;
        let pe = b.ext();
        // under the water: floated up or sunk, slowed
        let (tx, ty) = (b.p[0].round() as i32, b.p[1].round() as i32);
        let here = column(m, tx, ty);
        let in_water = !here.water.is_nan() && b.p[2] < here.water;
        if in_water {
            if b.wet == 0.0 {
                ev.push(Ev::Splash(bi, -b.v[2]));
            }
            b.wet += h;
            let drag = (1.0 - 3.5 * h).max(0.0);
            b.v = mul(b.v, drag);
            b.w = mul(b.w, (1.0 - 3.0 * h).max(0.0));
            if b.k.floats() {
                // it rides with its middle a little under the face
                let sink = here.water - pe[2] * 0.35;
                b.v[2] += ((sink - b.p[2]) * 30.0 - b.v[2] * 4.0) * h;
                // and lies down on the water as a log does
                b.settle(2.0 * h);
            } else {
                b.v[2] -= 2.0 * h;
                if b.wet > 2.5 || b.p[2] - pe[2] < here.top + 0.05 {
                    b.gone = true;
                    continue;
                }
            }
        } else {
            b.v[2] -= G * h;
            if b.wet > 0.0 && !b.k.floats() {
                b.wet = 0.0;
            }
        }
        b.p = add(b.p, mul(b.v, h));
        b.spin(h);
        // the columns about it
        b.ground = false;
        for _pass in 0..2 {
            let e = b.ext();
            let pbottom = prev[2] - pe[2];
            let (x0, x1) = (
                (b.p[0] - e[0] + 0.5).floor() as i32,
                (b.p[0] + e[0] + 0.5).floor() as i32,
            );
            let (y0, y1) = (
                (b.p[1] - e[1] + 0.5).floor() as i32,
                (b.p[1] + e[1] + 0.5).floor() as i32,
            );
            for cy in y0..=y1 {
                for cx in x0..=x1 {
                    let c = column(m, cx, cy);
                    if c.void {
                        // over the gulf: it falls away into nothing
                        if (b.p[0] - cx as f32).abs() < 0.5 && (b.p[1] - cy as f32).abs() < 0.5 {
                            b.gone = true;
                        }
                        continue;
                    }
                    // (its bottom as it now stands, after the columns before)
                    let bottom = b.p[2] - e[2];
                    if c.top <= bottom + 1e-3 {
                        continue;
                    }
                    let pen_z = c.top - bottom;
                    let (fx, fy) = (cx as f32, cy as f32);
                    // the way out of the column's square along x and y
                    let ox = if b.p[0] < fx {
                        -((b.p[0] + e[0]) - (fx - 0.5))
                    } else {
                        (fx + 0.5) - (b.p[0] - e[0])
                    };
                    let oy = if b.p[1] < fy {
                        -((b.p[1] + e[1]) - (fy - 0.5))
                    } else {
                        (fy + 0.5) - (b.p[1] - e[1])
                    };
                    // came down onto it, or a small step up: out by the top
                    let from_above = pbottom >= c.top - 0.02 - (-b.v[2]).max(0.0) * h;
                    if from_above || pen_z < 0.1 {
                        if c.roof {
                            // on a roof: it rolls off out of sight
                            b.gone = true;
                            continue;
                        }
                        b.p[2] += pen_z;
                        let (give, fric) = b.k.give();
                        if b.v[2] < 0.0 {
                            let hit = -b.v[2];
                            b.hit = b.hit.max(hit);
                            if hit > 1.2 {
                                ev.push(Ev::Knock(bi, hit));
                                b.v[2] = hit * give;
                                // a hard landing sets it tumbling
                                let k = hit * 0.6;
                                let sp = [
                                    b.v[1] * k * 0.6 + (b.p[0] * 37.0).sin() * k,
                                    -b.v[0] * k * 0.6 + (b.p[1] * 29.0).cos() * k,
                                    (b.p[2] * 53.0).sin() * k * 0.5,
                                ];
                                b.w = add(mul(b.w, 0.5), sp);
                            } else {
                                b.v[2] = 0.0;
                            }
                            // friction takes the more off the harder it lands
                            let hv = (b.v[0] * b.v[0] + b.v[1] * b.v[1]).sqrt();
                            if hv > 1e-4 {
                                let cut = (fric * hit * 0.5).min(hv);
                                b.v[0] -= b.v[0] / hv * cut;
                                b.v[1] -= b.v[1] / hv * cut;
                            }
                        }
                        b.ground = true;
                    } else if ox.abs() < oy.abs() {
                        b.p[0] += ox;
                        if b.v[0] * ox < 0.0 {
                            let hit = b.v[0].abs();
                            b.hit = b.hit.max(hit);
                            if hit > 1.2 {
                                ev.push(Ev::Knock(bi, hit));
                            }
                            b.v[0] = -b.v[0] * b.k.give().0;
                            b.v[1] *= 0.8;
                            b.w = add(mul(b.w, 0.6), [0.0, 0.0, hit * 0.8]);
                        }
                    } else {
                        b.p[1] += oy;
                        if b.v[1] * oy < 0.0 {
                            let hit = b.v[1].abs();
                            b.hit = b.hit.max(hit);
                            if hit > 1.2 {
                                ev.push(Ev::Knock(bi, hit));
                            }
                            b.v[1] = -b.v[1] * b.k.give().0;
                            b.v[0] *= 0.8;
                            b.w = add(mul(b.w, 0.6), [0.0, 0.0, -hit * 0.8]);
                        }
                    }
                }
            }
        }
        // its middle sunk into a column (born inside a wall, or driven in):
        // up onto its top
        {
            let c = column(m, b.p[0].round() as i32, b.p[1].round() as i32);
            if !c.void && !c.roof && b.p[2] < c.top {
                b.p[2] = c.top + b.ext()[2];
                b.v[2] = b.v[2].max(0.0);
            }
            if b.p[2] < -40.0 {
                b.gone = true;
            }
        }
        // on the ground: it slides against friction, rolls if it can, and
        // comes to rest lying as such a thing lies
        if b.ground {
            let a = b.rot[0];
            let lying = b.k.round() && a[2].abs() < 0.35;
            let hv = [b.v[0], b.v[1], 0.0];
            if lying {
                // rolling: freely across its length, grudgingly along it
                let ah = norm([a[0], a[1], 0.0]);
                let along = dot(hv, ah);
                let mut across = sub(hv, mul(ah, along));
                let s = len(across);
                if s > 1e-4 {
                    let cut = ((0.4 + 0.3 * s) * h).min(s);
                    across = sub(across, mul(across, cut / s));
                }
                let slide = (1.0 - 5.0 * h).max(0.0);
                let nv = add(mul(ah, along * slide), across);
                b.v[0] = nv[0];
                b.v[1] = nv[1];
                // its spin is its roll
                let wr = mul(cross([0.0, 0.0, 1.0], nv), 1.0 / b.half[1]);
                let wa = mul(a, dot(wr, a));
                b.w = add(mul(b.w, 0.8), mul(wa, 0.2));
            } else {
                let (_, fric) = b.k.give();
                let s = len(hv);
                if s > 1e-4 {
                    let cut = (fric * G * h).min(s);
                    b.v[0] -= b.v[0] / s * cut;
                    b.v[1] -= b.v[1] / s * cut;
                }
                b.w = mul(b.w, (1.0 - 7.0 * h).max(0.0));
            }
            let slow = b.speed() < 1.6;
            if slow {
                b.settle(7.0 * h);
            }
            if b.speed() < 0.12 && len(b.w) < 0.6 && !in_water {
                b.still += h;
                if b.still > 0.4 {
                    b.asleep = true;
                    b.v = [0.0; 3];
                    b.w = [0.0; 3];
                    b.settle(1.0);
                    // settled square: lift it back onto the ground it lies on
                    let e = b.ext();
                    let c = column(m, b.p[0].round() as i32, b.p[1].round() as i32);
                    if !c.void && b.p[2] - e[2] < c.top {
                        b.p[2] = c.top + e[2];
                    }
                }
            } else {
                b.still = 0.0;
            }
        } else if in_water && b.k.floats() && b.speed() < 0.06 {
            b.still += h;
            if b.still > 3.0 {
                b.asleep = true;
                b.v = [0.0; 3];
                b.w = [0.0; 3];
            }
        } else if !in_water && b.speed() < 0.12 && len(b.w) < 0.6 {
            // held up by what it lies on (another keg, a heap of bricks)
            b.still += h;
            if b.still > 0.6 {
                b.asleep = true;
                b.v = [0.0; 3];
                b.w = [0.0; 3];
            }
        } else {
            b.still = 0.0;
        }
    }
    // bodies knock into each other, as balls
    let n = live.len();
    for a in 0..n {
        for c in a + 1..n {
            let (ia, ic) = (live[a], live[c]);
            let (ba, bc) = (&bl.bodies[ia], &bl.bodies[ic]);
            if (ba.asleep && bc.asleep) || ba.gone || bc.gone || ba.held || bc.held {
                continue;
            }
            let d = sub(bc.p, ba.p);
            let r = ba.radius() + bc.radius();
            if d[0].abs() > r || d[1].abs() > r || d[2].abs() > r {
                continue;
            }
            let dl = len(d);
            if dl >= r || dl < 1e-5 {
                continue;
            }
            let nrm = mul(d, 1.0 / dl);
            // a sleeper stands firm, unless knocked hard enough to wake
            let ima = if ba.asleep { 0.0 } else { 1.0 / ba.mass };
            let imc = if bc.asleep { 0.0 } else { 1.0 / bc.mass };
            if ima + imc == 0.0 {
                continue;
            }
            let vr = dot(sub(bc.v, ba.v), nrm);
            let pen = r - dl;
            let corr = pen * 0.8 / (ima + imc);
            let (ga, gc) = (ba.k.give().0, bc.k.give().0);
            let (ma, mc) = (ba.mass, bc.mass);
            let mut wake = [false, false];
            {
                let ba = &mut bl.bodies[ia];
                ba.p = sub(ba.p, mul(nrm, corr * ima));
            }
            {
                let bc = &mut bl.bodies[ic];
                bc.p = add(bc.p, mul(nrm, corr * imc));
            }
            if vr < 0.0 {
                let e = (ga + gc) * 0.5;
                let j = -(1.0 + e) * vr / (ima + imc);
                // what a sleeper would have taken, at its own weight
                let jr = -(1.0 + e) * vr / (1.0 / ma + 1.0 / mc);
                let hit = -vr;
                if ima > 0.0 {
                    let ba = &mut bl.bodies[ia];
                    ba.v = sub(ba.v, mul(nrm, j * ima));
                    ba.hit = ba.hit.max(hit);
                } else if jr / ma > 0.7 {
                    wake[0] = true;
                }
                if imc > 0.0 {
                    let bc = &mut bl.bodies[ic];
                    bc.v = add(bc.v, mul(nrm, j * imc));
                    bc.hit = bc.hit.max(hit);
                } else if jr / mc > 0.7 {
                    wake[1] = true;
                }
                if hit > 2.0 {
                    ev.push(Ev::Knock(ia, hit));
                }
                for (k, &i) in [ia, ic].iter().enumerate() {
                    if wake[k] {
                        let s = if k == 0 { -1.0 } else { 1.0 };
                        let m = bl.bodies[i].mass;
                        bl.bodies[i].knock(mul(nrm, s * jr / m * 0.8), [0.0, 0.0, 0.0]);
                        bl.bodies[i].hit = hit;
                    }
                }
            }
        }
    }
}

/// Is the way from `a` to `b` clear of the columns (for a blast's reach)?
/// What stands in the way: none, or how many test walls and other things.
fn shielded(m: &Map, a: V3, b: V3, skip: Option<(i32, i32)>) -> f32 {
    let d = sub(b, a);
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let n = (l / 0.25).ceil().max(1.0) as i32;
    let mut cover = 1.0f32;
    let mut last = (i32::MIN, i32::MIN);
    for k in 1..n {
        let t = k as f32 / n as f32;
        let p = add(a, mul(d, t));
        let (tx, ty) = (p[0].round() as i32, p[1].round() as i32);
        if (tx, ty) == last || Some((tx, ty)) == skip {
            continue;
        }
        let (sx, sy) = (a[0].round() as i32, a[1].round() as i32);
        if (tx, ty) == (sx, sy) {
            continue;
        }
        let c = column(m, tx, ty);
        if !c.void && c.top > p[2] {
            last = (tx, ty);
            cover *= if c.wall || c.roof { 0.25 } else { 0.5 };
        }
    }
    cover
}

impl Game {
    // ------------------------------------------------------------ the yard

    /// Set the Powder Yard out again as it stands in the map: the walls
    /// raised whole, the rubble and loose things cleared, the bottles and
    /// kegs put back.
    pub fn set_out_yard(&mut self) {
        let bl = &mut self.blast;
        bl.stocked = true;
        bl.dirty = false;
        bl.away = 0.0;
        if bl.seed == 0 {
            bl.seed = self.seed ^ 0x9e37_79b9;
        }
        let m = &self.map;
        bl.bodies
            .retain(|b| !b.yard && !m.in_yard(b.p[0].round() as i32, b.p[1].round() as i32));
        let plan = self.map.yard.clone();
        if plan.inner.2 == 0 {
            return;
        }
        let (x0, y0, x1, y1) = plan.inner;
        for y in y0..y1 {
            for x in x0..x1 {
                if self.map.o[idx(x, y)] == O_RUBBLE {
                    self.map.o[idx(x, y)] = O_NONE;
                }
            }
        }
        for &(x, y, mat) in &plan.walls {
            self.map.raise_test_wall(x, y, mat);
        }
        for &(k, x, y, up) in &plan.props {
            let ground = self.map.surface(x.round() as i32, y.round() as i32) + up;
            let (bk, lying) = match k {
                P_BOTTLE => (BK::Bottle, false),
                P_KEG => (BK::Keg, false),
                P_POWDER => (BK::Powder, false),
                _ => (BK::Keg, true),
            };
            let mut b = Body::new(0, bk, [x, y, 0.0]);
            if lying {
                b = b.lying([0.0, 1.0, 0.0]);
            }
            if bk == BK::Bottle {
                const GLASS: [u32; 4] = [0x2a6a3aff, 0x6a3a1aff, 0x8aa8a0ff, 0x4a1a2aff];
                b.col = GLASS[(x * 7.0 + y * 3.0) as usize % GLASS.len()];
            }
            b.p[2] = ground + b.ext()[2];
            b.asleep = true;
            b.yard = true;
            self.blast.add_body(b);
        }
    }

    /// Ask the powder-master to set the yard out again.
    pub fn yard_reset(&mut self) {
        let lit = self.blast.bodies.iter().any(|b| {
            b.fuse >= 0.0
                && self
                    .map
                    .in_yard(b.p[0].round() as i32, b.p[1].round() as i32)
        });
        if lit {
            self.msg("\"Not while a fuse burns! Down, fool!\"", C_WARN);
            return;
        }
        self.set_out_yard();
        self.msg(
            "The powder-master's lads sweep up the glass, raise the walls and roll out fresh kegs.",
            C_SYS,
        );
        self.touch_ui();
    }

    // ------------------------------------------------------------ each frame

    pub fn blast_tick(&mut self, dt: f32) {
        if !self.blast.stocked {
            self.set_out_yard();
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (ptx, pty) = self.ents[0].tile();
        let realm = self.map.realm(ptx, pty);
        // the flask in the hand, counting down
        if let Some(t) = self.blast.held {
            let nt = t - dt;
            if nt.ceil() < t.ceil() && nt > 0.0 {
                self.float(px, py, &format!("{}", nt.ceil() as i32), 0xd8a0ffff);
            }
            if nt <= 0.0 || self.pl.ghost {
                self.blast.held = None;
                if self.pl.tool_target == Some(THROW) {
                    self.pl.tool_target = None;
                }
                if !self.pl.ghost {
                    self.msg("The flask goes off in thy hand!", C_WARN);
                    let z = self.ents[0].anim.vz + 1.2;
                    self.boom([px, py, z], POW_FLASK, true, true);
                }
                self.hud_ver += 1;
            } else {
                self.blast.held = Some(nt);
            }
        }
        // the disturbed yard is set out again once the player has been
        // away from it a while
        if self.blast.dirty {
            let (x0, y0, x1, y1) = self.map.yard.inner;
            let near =
                realm == R_VELA && ptx > x0 - 30 && ptx < x1 + 30 && pty > y0 - 30 && pty < y1 + 30;
            if near {
                self.blast.away = 0.0;
            } else {
                self.blast.away += dt;
                if self.blast.away > YARD_AWAY {
                    self.set_out_yard();
                }
            }
        }
        // the trees struck by a shock spring back
        for s in self.blast.sways.iter_mut() {
            s.3 += dt;
        }
        self.blast.sways.retain(|s| s.3 < 2.5);
        // a boat under way leaves a wake
        for w in self.blast.wake.iter_mut() {
            w[2] += dt;
        }
        self.blast.wake.retain(|w| w[2] < 2.6);
        self.blast.wake_t -= dt;
        if self.pl.sailing && self.blast.wake_t <= 0.0 {
            let (lx, ly) = self.blast.last_pl;
            if (px - lx).hypot(py - ly) > 0.4 * dt {
                self.blast.wake_t = 0.14;
                self.blast.wake.push([px, py, 0.0]);
            }
        }
        if self.blast.bodies.is_empty()
            && self.blast.bits.is_empty()
            && self.blast.flashes.is_empty()
        {
            self.blast.last_pl = (px, py);
            return;
        }
        // which bodies move: those near the player, in their realm
        let live: Vec<usize> = (0..self.blast.bodies.len())
            .filter(|&i| {
                let b = &self.blast.bodies[i];
                (b.p[0] - px).abs() < AWAKE_R
                    && (b.p[1] - py).abs() < AWAKE_R
                    && self.map.realm(b.p[0].round() as i32, b.p[1].round() as i32) == realm
            })
            .collect();
        // the player walks into what lies about, and shoves it
        self.shove_bodies(&live, dt);
        let n = ((dt / STEP).ceil() as usize).clamp(1, MAX_STEPS);
        let h = dt.min(STEP * MAX_STEPS as f32) / n as f32;
        let mut ev = vec![];
        let mut worst: Vec<f32> = vec![0.0; self.blast.bodies.len()];
        for _ in 0..n {
            step(&mut self.blast, &self.map, &live, h, &mut ev);
            for &i in &live {
                worst[i] = worst[i].max(self.blast.bodies[i].hit);
            }
        }
        for &i in &live {
            let b = &mut self.blast.bodies[i];
            b.age += dt;
            if !b.asleep && b.yard {
                self.blast.dirty = true;
            }
        }
        // what they struck, and what struck them
        let mut booms: Vec<(V3, f32, bool)> = vec![];
        let mut seen_knock = 0;
        for e in ev {
            match e {
                Ev::Splash(i, v) => {
                    let p = self.blast.bodies[i].p;
                    if v > 1.5 {
                        self.sfx(sfx::S_SPLASH, p[0], p[1]);
                        self.splash_bits(p, v);
                    }
                    // a fuse goes out in the water
                    let b = &mut self.blast.bodies[i];
                    if b.fuse >= 0.0 && b.k == BK::Powder {
                        b.fuse = -1.0;
                        let (x, y) = (b.p[0], b.p[1]);
                        self.float(x, y, "fsss", 0xc0c8d0ff);
                    }
                }
                Ev::Knock(i, v) => {
                    if seen_knock < 6 && v > 2.5 {
                        seen_knock += 1;
                        let b = &self.blast.bodies[i];
                        let k = match b.k {
                            BK::Keg | BK::Powder | BK::Log | BK::Stave | BK::Crate => sfx::S_THUD,
                            BK::Brick | BK::Block => sfx::S_RUBBLE,
                            BK::Bottle | BK::Flask => sfx::S_CLICK,
                        };
                        let (x, y) = (b.p[0], b.p[1]);
                        self.sfx(k, x, y);
                    }
                }
            }
        }
        // breakages
        for &i in &live {
            let b = &self.blast.bodies[i];
            if b.gone {
                continue;
            }
            let hit = worst[i];
            match b.k {
                BK::Bottle if hit > 3.4 => self.shatter(i),
                BK::Flask if hit > 2.0 && b.age > 0.15 => {
                    let p = b.p;
                    let byp = b.by_player;
                    self.blast.bodies[i].gone = true;
                    booms.push((p, POW_FLASK, byp));
                }
                BK::Keg if hit > 13.0 => self.burst_keg(i),
                BK::Powder if hit > 11.0 => {
                    let p = b.p;
                    let byp = b.by_player;
                    self.blast.bodies[i].gone = true;
                    booms.push((p, POW_KEG, byp));
                }
                _ => {}
            }
        }
        // the fuses burn down
        let mut hiss = None;
        for &i in &live {
            let b = &mut self.blast.bodies[i];
            if b.fuse < 0.0 || b.gone {
                continue;
            }
            b.fuse -= dt;
            if b.fuse <= 0.0 {
                b.gone = true;
                booms.push((
                    b.p,
                    if b.k == BK::Flask { POW_FLASK } else { POW_KEG },
                    b.by_player,
                ));
            } else {
                hiss = Some(b.p);
                // sparks off the fuse
                let top = add(b.p, mul(b.rot[0], b.half[0] + 0.05));
                if self.blast.rnd() < dt * 40.0 {
                    let v = add(self.blast.rvec(1.2), [0.0, 0.0, 1.4]);
                    self.blast.bit(Bit {
                        p: top,
                        v,
                        t: 0.0,
                        life: 0.35,
                        k: BIT_SPARK,
                        col: 0xffd060ff,
                        s: 0.03,
                    });
                }
            }
        }
        self.blast.hiss -= dt;
        if let Some(p) = hiss {
            if self.blast.hiss <= 0.0 {
                self.blast.hiss = 0.55;
                self.sfx(sfx::S_FUSE, p[0], p[1]);
            }
        }
        // what floats drifts on the wind and the current
        let (wx, wy) = self.wind_way();
        for &i in &live {
            let b = &mut self.blast.bodies[i];
            if b.wet > 0.0 && b.k.floats() && !b.gone {
                b.v[0] += wx * 0.25 * dt;
                b.v[1] += wy * 0.25 * dt;
                b.asleep = false;
            }
        }
        // what flies into folk and beasts
        self.bodies_hit_ents(&live);
        self.blast.bodies.retain(|b| !b.gone);
        for (p, pow, byp) in booms {
            self.boom(p, pow, byp, true);
        }
        self.bits_tick(dt);
        for f in self.blast.flashes.iter_mut() {
            f.t += dt;
        }
        self.blast.flashes.retain(|f| f.t < FLASH_T + 2.5);
        // the rubble of long ago crumbles away
        self.blast.bodies.retain(|b| {
            !(b.asleep
                && !b.yard
                && b.age > 600.0
                && matches!(b.k, BK::Brick | BK::Block | BK::Stave | BK::Crate))
        });
        self.blast.last_pl = (px, py);
    }

    /// The player, walking, shoves what lies in their way: a keg rolls off,
    /// a bottle tips over.
    fn shove_bodies(&mut self, live: &[usize], dt: f32) {
        if self.pl.ghost || dt <= 0.0 || self.ents[0].fl != 0 {
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (lx, ly) = self.blast.last_pl;
        let (vx, vy) = ((px - lx) / dt, (py - ly) / dt);
        let sp = (vx * vx + vy * vy).sqrt();
        if !(0.3..8.0).contains(&sp) {
            return;
        }
        let feet = self.ents[0].anim.vz;
        for &i in live {
            let b = &mut self.blast.bodies[i];
            if b.gone || b.p[2] - b.ext()[2] > feet + 0.7 {
                continue;
            }
            let (dx, dy) = (b.p[0] - px, b.p[1] - py);
            let d = (dx * dx + dy * dy).sqrt();
            let reach = b.radius() + 0.28;
            if d >= reach || d < 1e-4 {
                continue;
            }
            // only what is ahead of them
            if dx * vx + dy * vy <= 0.0 {
                continue;
            }
            let (nx, ny) = (dx / d, dy / d);
            let push = (reach - d) + 0.02;
            b.p[0] += nx * push;
            b.p[1] += ny * push;
            let k = 1.25;
            let bump = [
                vx * k * 0.6 + nx * sp * 0.6,
                vy * k * 0.6 + ny * sp * 0.6,
                0.0,
            ];
            // a light thing tips over; a keg standing rocks and rolls
            let tip = if b.mass < 3.0 { 7.0 } else { 2.5 };
            let spin = mul(cross([0.0, 0.0, 1.0], [nx, ny, 0.0]), tip);
            b.knock(bump, spin);
            if b.yard {
                self.blast.dirty = true;
            }
        }
    }

    /// Heavy things flying into folk and beasts strike them.
    fn bodies_hit_ents(&mut self, live: &[usize]) {
        let mut hits: Vec<(usize, usize, f32)> = vec![];
        for &bi in live {
            let b = &self.blast.bodies[bi];
            if b.asleep || b.gone {
                continue;
            }
            let s = b.speed();
            if s < 4.0 {
                continue;
            }
            for (ei, e) in self.ents.iter().enumerate() {
                if e.dead || e.fl != 0 {
                    continue;
                }
                // (the thrower is not struck by their own flask leaving the hand)
                if ei == 0 && (b.age < 0.35 || self.pl.ghost) {
                    continue;
                }
                let (dx, dy) = (b.p[0] - e.x, b.p[1] - e.y);
                let r = b.radius() + 0.32;
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let z = b.p[2] - e.anim.vz;
                if !(-0.2..1.9).contains(&z) {
                    continue;
                }
                hits.push((bi, ei, s));
                break;
            }
        }
        for (bi, ei, s) in hits {
            let (m, k, byp) = {
                let b = &self.blast.bodies[bi];
                (b.mass, b.k, b.by_player)
            };
            // it glances off them
            {
                let b = &mut self.blast.bodies[bi];
                b.v = mul(b.v, -0.25);
                b.hit = b.hit.max(s);
            }
            let force = 0.5 * m * s * s;
            let dmg = (force / 45.0).clamp(0.0, 40.0) as i32;
            if k == BK::Bottle {
                self.shatter(bi);
            }
            if k == BK::Flask {
                let p = self.blast.bodies[bi].p;
                self.blast.bodies[bi].gone = true;
                self.boom(p, POW_FLASK, byp, true);
                continue;
            }
            self.struck(
                ei,
                dmg.max(1),
                force > 300.0,
                byp,
                "struck by flying wreckage",
            );
        }
    }

    /// One flung thing or a blast strikes `ei`: the player and the
    /// creatures are hurt, townsfolk only floored.
    pub(super) fn struck(&mut self, ei: usize, dmg: i32, floor: bool, by_player: bool, what: &str) {
        if ei >= self.ents.len() || self.ents[ei].dead {
            return;
        }
        let hurts = match self.ents[ei].k {
            EK::Player => !self.pl.ghost,
            EK::Mon(m) => !MONS[m].domestic && self.ents[ei].tame() == 0 && self.ents[ei].pet == 0,
            EK::Npc(_) => false,
        };
        if hurts && dmg > 0 {
            if ei == 0 {
                self.msg(&format!("You are {what}!"), C_WARN);
            }
            self.damage(ei, dmg, by_player && ei != 0);
        }
        if floor && !self.ents[ei].dead && self.ents[ei].down_t <= 0.0 && self.knockable(ei) {
            self.knock_down(ei, if ei == 0 { 1.4 } else { 1.8 });
            if let EK::Npc(_) = self.ents[ei].k {
                let line = *self.rng.pick(&[
                    "My ears! My ears!",
                    "Have a care with that!",
                    "Madman!",
                    "Mercy!",
                ]);
                self.ents[ei].talk(line, 0xffffffff);
            }
        }
    }

    // ------------------------------------------------------------ the blast

    /// Black powder goes off at `p` with `power`: everything about is
    /// thrown, the walls beaten, folk hurt (if `hurt`), kegs lit.
    pub fn boom(&mut self, p: V3, power: f32, by_player: bool, hurt: bool) {
        let reach = 2.5 + 3.0 * power;
        self.sfx(sfx::S_BOOM, p[0], p[1]);
        self.wake_about(p[0], p[1], 16.0);
        // the steam carriages about it are thrown (`carriage.rs`)
        if !self.garage.cars.is_empty() {
            self.blast_cars(p, power, reach);
        }
        // the sight and feel of it
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let d = ((p[0] - px).powi(2) + (p[1] - py).powi(2)).sqrt();
        if d < 16.0 {
            self.shake = self.shake.max((1.0 - d / 16.0) * 1.4 * power.sqrt());
            if d < 7.0 {
                self.hitstop = self.hitstop.max(0.05);
            }
        }
        self.blast.flashes.push(Flash {
            p,
            t: 0.0,
            power,
            r: reach,
        });
        self.decals.push(Decal {
            x: p[0],
            y: p[1],
            r: 0.5 + 0.7 * power,
            t: 0.0,
            color: 0x140c08ff,
        });
        self.blast_bits(p, power);
        let (bx, by) = (p[0].round() as i32, p[1].round() as i32);
        if self.map.in_yard(bx, by) {
            self.blast.dirty = true;
        }
        // the shock bends the trees and bushes about it away (they spring
        // back, swaying: `render/twister.rs`)
        {
            let r = (reach * 1.6).ceil() as i32;
            let (cx, cy) = (p[0].round() as i32, p[1].round() as i32);
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    if !matches!(self.map.obj(x, y), O_TREE | O_BUSH | O_BAMBOO | O_FLOWERS) {
                        continue;
                    }
                    let (dx, dy) = (x as f32 - p[0], y as f32 - p[1]);
                    let d = dx.hypot(dy).max(0.5);
                    if d > reach * 1.6 {
                        continue;
                    }
                    // across the screen, away from it
                    let across = (dx - dy) / (d * 1.414);
                    let amp = power
                        * 0.9
                        * (1.0 - d / (reach * 1.6))
                        * across.signum()
                        * across.abs().max(0.3);
                    self.blast.sways.retain(|s| (s.0, s.1) != (x, y));
                    self.blast.sways.push((x, y, amp, 0.0));
                }
            }
            if self.blast.sways.len() > 400 {
                let n = self.blast.sways.len() - 400;
                self.blast.sways.drain(..n);
            }
        }
        // and sets alight what will burn close about it (`blaze.rs`)
        self.fire_about(p[0], p[1], reach * 0.3, 0.55 * power, by_player);
        // the bodies about are thrown
        let mut lit = vec![];
        let mut shatter = vec![];
        let mut burst = vec![];
        for i in 0..self.blast.bodies.len() {
            let (q, m, k) = {
                let b = &self.blast.bodies[i];
                if b.gone {
                    continue;
                }
                (b.p, b.mass, b.k)
            };
            let dv = sub(q, p);
            let dist = len(dv);
            if dist > reach {
                continue;
            }
            let cover = shielded(&self.map, p, q, None);
            let f = (1.0 - dist / reach).max(0.0).powf(1.3) * cover;
            if f < 0.01 {
                continue;
            }
            // outward and up: what lies on the ground beside it is thrown
            // up as much as out
            let up = (q[2] - p[2]).max(0.0) + 0.45 + 0.35 * self.blast.rnd();
            let dir = norm([dv[0], dv[1], up]);
            let kick = power * 26.0 * f / m.powf(0.42);
            let spin = self.blast.rvec(4.0 + kick * 0.7);
            let b = &mut self.blast.bodies[i];
            b.knock(mul(dir, kick), spin);
            b.by_player |= by_player;
            match k {
                BK::Powder if f > 0.42 => lit.push(i),
                BK::Bottle if f > 0.55 => shatter.push(i),
                BK::Keg if f > 0.8 => burst.push(i),
                _ => {}
            }
        }
        for i in lit {
            let r = self.blast.rnd();
            let b = &mut self.blast.bodies[i];
            if b.fuse < 0.0 || b.fuse > 0.4 {
                b.fuse = 0.12 + r * 0.3;
            }
        }
        for i in shatter {
            self.shatter(i);
        }
        for i in burst {
            self.burst_keg(i);
        }
        // the test walls are beaten
        let r = reach.ceil() as i32;
        let mut hit_walls = vec![];
        for y in by - r..=by + r {
            for x in bx - r..=bx + r {
                if self.map.obj(x, y) != O_TESTWALL {
                    continue;
                }
                let i = idx(x, y);
                let mat = self.map.style[i] & 3;
                let top = self.map.surface(x, y) + stands_h(&self.map, i, O_TESTWALL);
                // the near face, at the blast's height or the wall's top
                let q = [
                    x as f32 + (p[0] - x as f32).clamp(-0.5, 0.5),
                    y as f32 + (p[1] - y as f32).clamp(-0.5, 0.5),
                    p[2].min(top - 0.1),
                ];
                let dist = len(sub(q, p));
                if dist > reach {
                    continue;
                }
                let cover = shielded(&self.map, p, q, Some((x, y)));
                let f = (1.0 - dist / reach).max(0.0).powf(1.6) * cover;
                let dmg = power * 240.0 * f * if mat == MAT_STONE { 0.8 } else { 1.0 };
                if dmg >= 2.0 {
                    hit_walls.push((x, y, dmg));
                }
            }
        }
        for (x, y, dmg) in hit_walls {
            self.beat_wall(x, y, dmg, p);
        }
        // a keg's worth or more in or against a house takes its roof off and
        // throws out what stood near it (`twister.rs`)
        if power >= 0.9 {
            self.blast_house(p, power, reach);
        }
        // and out of doors tears loose the stalls, carts, crates, barrels,
        // fences and lamps close about it (not the Powder Yard's own)
        if power >= 0.5 {
            let r = (reach * 0.4).ceil() as i32;
            let (cx, cy) = (p[0].round() as i32, p[1].round() as i32);
            let (yx0, yy0, yx1, yy1) = crate::world::yard::YARD;
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    let d = ((x as f32 - p[0]).powi(2) + (y as f32 - p[1]).powi(2)).sqrt();
                    if d > reach * 0.4 || self.map.building_at(x, y).is_some() {
                        continue;
                    }
                    if x >= yx0 && x < yx1 && y >= yy0 && y < yy1 {
                        continue;
                    }
                    if !matches!(
                        self.map.obj(x, y),
                        O_CRATE
                            | O_BARREL
                            | O_SACKS
                            | O_CART
                            | O_STALL
                            | O_FENCE
                            | O_LAMP
                            | O_CAFE
                            | O_KIOSK
                            | O_TABLE
                            | O_BENCH
                            | O_SIGN
                            | O_TENT
                            | O_WOODPILE
                            | O_URN
                    ) {
                        continue;
                    }
                    let f = 1.0 - d / (reach * 0.4);
                    let dir = norm([x as f32 - p[0], y as f32 - p[1], 0.0]);
                    self.tear(
                        x,
                        y,
                        add(mul(dir, 8.0 * f * power), [0.0, 0.0, 3.0 + 4.0 * f]),
                    );
                }
            }
        }
        // folk about are hurt and thrown down
        if hurt {
            let mut struck = vec![];
            for (i, e) in self.ents.iter().enumerate() {
                if e.dead || e.fl != 0 {
                    continue;
                }
                let q = [e.x, e.y, e.anim.vz + 0.8];
                let dist = len(sub(q, p));
                if dist > reach {
                    continue;
                }
                let cover = shielded(&self.map, p, q, None);
                let f = (1.0 - dist / reach).max(0.0).powf(1.2) * cover;
                if f > 0.03 {
                    struck.push((i, f));
                }
            }
            for (i, f) in struck {
                let dmg = (power * 48.0 * f).round() as i32;
                // near enough, it throws them off their feet and away
                // (`leap.rs`), and they come down in a heap
                let throw = f > 0.3 && !self.ents[i].dead;
                self.struck(i, dmg, false, by_player, "caught in the blast");
                if throw && !self.ents[i].dead {
                    let (ex, ey) = (self.ents[i].x, self.ents[i].y);
                    let before = self.flights.len();
                    self.fling(
                        i,
                        (ex - p[0], ey - p[1]),
                        1.0 + 3.5 * f * power,
                        0.6 + 1.6 * f * power,
                    );
                    if self.flights.len() == before {
                        self.struck(i, 0, true, by_player, "");
                    } else if let EK::Npc(_) = self.ents[i].k {
                        let line = *self.rng.pick(&["Aaagh!", "Madman!", "Mercy!"]);
                        self.ents[i].talk(line, 0xffffffff);
                    }
                }
            }
        }
    }

    /// A blast's worth `dmg` on the test wall at (x, y), from `from`: bricks
    /// knocked off it, and the wall down if it has had enough.
    pub(super) fn beat_wall(&mut self, x: i32, y: i32, dmg: f32, from: V3) {
        let i = idx(x, y);
        let mat = self.map.style[i] & 3;
        let hp = self.map.res[i] as f32;
        let full = wall_hp(mat) as f32;
        let left = hp - dmg;
        let ground = self.map.surface(x, y);
        let h_before = wall_height(mat) * (0.3 + 0.7 * hp / full);
        // pieces knocked off, more the harder it was struck; all of it
        // when it falls
        let (pieces, z0) = if left <= 0.0 {
            self.map.o[i] = O_RUBBLE;
            self.map.res[i] = 0;
            self.sfx(sfx::S_RUBBLE, x as f32, y as f32);
            let n = match mat {
                MAT_TIMBER => 6,
                MAT_STONE => 9,
                _ => 16,
            };
            (n, ground)
        } else {
            self.map.res[i] = left as u8;
            let h_after = wall_height(mat) * (0.3 + 0.7 * left / full);
            let n = ((dmg / full)
                * match mat {
                    MAT_TIMBER => 4.0,
                    MAT_STONE => 7.0,
                    _ => 12.0,
                })
            .ceil() as usize;
            (n.min(8), ground + h_after)
        };
        let top = ground + h_before;
        let away = norm([x as f32 - from[0], y as f32 - from[1], 0.0]);
        for _ in 0..pieces {
            let (ox, oy) = (self.blast.sym() * 0.4, self.blast.sym() * 0.4);
            let z = z0 + self.blast.rnd() * (top - z0).max(0.1);
            let k = match mat {
                MAT_TIMBER => BK::Log,
                MAT_STONE => BK::Block,
                _ => BK::Brick,
            };
            let mut b = Body::new(0, k, [x as f32 + ox, y as f32 + oy, z + 0.15]);
            // turned every way
            let a = norm(self.blast.rvec(1.0));
            b = b.lying(if a[2].abs() > 0.95 {
                [1.0, 0.0, 0.0]
            } else {
                a
            });
            if k == BK::Log {
                // the palisade breaks into lengths
                b.half[0] = 0.25 + self.blast.rnd() * 0.5;
                b.mass = 12.0 * b.half[0];
                b.rot = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
                if self.blast.rnd() < 0.6 {
                    b = b.lying(norm([self.blast.sym(), self.blast.sym(), 0.2]));
                }
            }
            let tone = 0.82 + self.blast.rnd() * 0.3;
            b.col = crate::render::shade(b.col, tone);
            let f = (dmg / 100.0).clamp(0.3, 1.2);
            let fly = add(
                mul(away, (2.5 + self.blast.rnd() * 5.0) * f),
                [
                    self.blast.sym() * 1.6,
                    self.blast.sym() * 1.6,
                    (1.5 + self.blast.rnd() * 3.5) * f,
                ],
            );
            let spin = self.blast.rvec(10.0);
            b.knock(fly, spin);
            b.yard = true;
            self.blast.add_body(b);
        }
        // dust off it, and splinters from timber
        for _ in 0..12 {
            let v = add(
                mul(away, 1.0 + self.blast.rnd() * 2.0),
                [self.blast.sym(), self.blast.sym(), 0.5 + self.blast.rnd()],
            );
            let p = [
                x as f32 + self.blast.sym() * 0.4,
                y as f32 + self.blast.sym() * 0.4,
                ground + self.blast.rnd() * (top - ground),
            ];
            let (k, col, s, life) = if mat == MAT_TIMBER && self.blast.rnd() < 0.5 {
                (BIT_SPLINTER, 0x8a6a40ff, 0.06, 2.5)
            } else {
                (
                    BIT_DUST,
                    if mat == MAT_BRICK {
                        0x8a5a44ff
                    } else {
                        0x8a8478ff
                    },
                    0.4,
                    1.6,
                )
            };
            self.blast.bit(Bit {
                p,
                v,
                t: 0.0,
                life,
                k,
                col,
                s,
            });
        }
        // whatever stood on its top falls
        for b in self.blast.bodies.iter_mut() {
            if b.p[0].round() as i32 == x && b.p[1].round() as i32 == y {
                b.asleep = false;
                b.still = 0.0;
            }
        }
    }

    /// A blast at `p` in or against a house: the roof goes up, and what
    /// stood near it inside is thrown.
    fn blast_house(&mut self, p: V3, power: f32, reach: f32) {
        let (bx, by) = (p[0].round() as i32, p[1].round() as i32);
        let mut houses = vec![];
        for y in by - 1..=by + 1 {
            for x in bx - 1..=bx + 1 {
                if let Some(b) = self.map.building_at(x, y) {
                    let h = self.map.house_of(b);
                    if !houses.contains(&h) {
                        houses.push(h);
                    }
                }
            }
        }
        for h in houses {
            let b = &self.map.buildings[h];
            // a stone hall stands it
            if matches!(
                b.style & 0x7f,
                WALL_CASTLE
                    | WALL_TOWER
                    | WALL_DWARF
                    | WALL_TEMPLE
                    | WALL_MANDAPA
                    | WALL_MOONHALL
                    | WALL_PALACE
                    | WALL_GOTHIC
                    | WALL_ARENA
            ) {
                continue;
            }
            if !self.map.opened(h) {
                let from = (p[0], p[1]);
                self.unroof(h, &move |x, y| {
                    let d = ((x - from.0).powi(2) + (y - from.1).powi(2))
                        .sqrt()
                        .max(0.5);
                    [
                        (x - from.0) / d * 4.0 * power,
                        (y - from.1) / d * 4.0 * power,
                        2.0,
                    ]
                });
            }
        }
        // the furniture about it, now under the open sky, is thrown
        let r = (reach * 0.45).ceil() as i32;
        for y in by - r..=by + r {
            for x in bx - r..=bx + r {
                let d = ((x as f32 - p[0]).powi(2) + (y as f32 - p[1]).powi(2)).sqrt();
                if d > reach * 0.45 || self.map.building_at(x, y).is_none() {
                    continue;
                }
                let f = (1.0 - d / (reach * 0.45)).max(0.0);
                let dir = norm([x as f32 - p[0], y as f32 - p[1], 0.0]);
                self.tear(
                    x,
                    y,
                    add(mul(dir, 9.0 * f * power), [0.0, 0.0, 3.0 + 4.0 * f]),
                );
            }
        }
    }

    /// Burst bottle `i` now (struck by an arrow: `carry.rs`).
    pub(super) fn shatter_now(&mut self, i: usize) {
        self.shatter(i);
        self.blast.bodies.retain(|b| !b.gone);
    }

    /// A bottle bursts: glass every way and what was in it on the ground.
    pub(super) fn shatter(&mut self, i: usize) {
        let b = &mut self.blast.bodies[i];
        if b.gone {
            return;
        }
        b.gone = true;
        let (p, v, col) = (b.p, b.v, b.col);
        self.sfx(sfx::S_GLASS, p[0], p[1]);
        let glass = crate::render::mix(col, 0xd8f0e8ff, 0.45);
        for _ in 0..12 {
            let dv = add(mul(v, 0.5), self.blast.rvec(2.6));
            let dv = add(dv, [0.0, 0.0, 1.2 + self.blast.rnd() * 1.5]);
            let life = 2.0 + self.blast.rnd() * 3.0;
            let s = 0.025 + self.blast.rnd() * 0.03;
            self.blast.bit(Bit {
                p,
                v: dv,
                t: 0.0,
                life,
                k: BIT_SHARD,
                col: glass,
                s,
            });
        }
        for _ in 0..6 {
            let dv = add(mul(v, 0.3), self.blast.rvec(1.5));
            self.blast.bit(Bit {
                p,
                v: dv,
                t: 0.0,
                life: 0.6,
                k: BIT_DROP,
                col: 0x6a1a1ac0,
                s: 0.03,
            });
        }
        let (x, y) = (p[0], p[1]);
        if self.map.tile(x.round() as i32, y.round() as i32) != T_WATER {
            self.decals.push(Decal {
                x,
                y,
                r: 0.22,
                t: 30.0,
                color: 0x3a1a14ff,
            });
        }
    }

    /// An ale keg bursts into its staves and hoops.
    pub(super) fn burst_keg(&mut self, i: usize) {
        let (p, v) = {
            let b = &mut self.blast.bodies[i];
            if b.gone {
                return;
            }
            b.gone = true;
            (b.p, b.v)
        };
        self.sfx(sfx::S_THUD, p[0], p[1]);
        for k in 0..7 {
            let a = k as f32 / 7.0 * std::f32::consts::TAU;
            let out = [a.cos(), a.sin(), 0.3];
            let mut s = Body::new(0, BK::Stave, add(p, mul(out, 0.2)));
            s = s.lying(norm([-a.sin(), a.cos(), self.blast.sym() * 0.6]));
            let dv = add(
                mul(v, 0.6),
                add(mul(out, 3.0 + self.blast.rnd() * 3.0), [0.0, 0.0, 2.0]),
            );
            let spin = self.blast.rvec(12.0);
            s.knock(dv, spin);
            s.yard = true;
            self.blast.add_body(s);
        }
        for _ in 0..10 {
            let dv = add(mul(v, 0.3), add(self.blast.rvec(2.5), [0.0, 0.0, 1.0]));
            self.blast.bit(Bit {
                p,
                v: dv,
                t: 0.0,
                life: 0.8,
                k: BIT_DROP,
                col: 0xc89a3ac0,
                s: 0.04,
            });
        }
        self.decals.push(Decal {
            x: p[0],
            y: p[1],
            r: 0.45,
            t: 40.0,
            color: 0x4a3218ff,
        });
    }

    /// The fire, sparks, smoke and dust of a blast.
    fn blast_bits(&mut self, p: V3, power: f32) {
        let n = (40.0 * power) as usize;
        for _ in 0..n {
            let v = mul(
                norm(add(self.blast.rvec(1.0), [0.0, 0.0, 0.5])),
                4.0 + self.blast.rnd() * 9.0 * power,
            );
            let life = 0.3 + self.blast.rnd() * 0.6;
            let col = if self.blast.rnd() < 0.5 {
                0xffe080ff
            } else {
                0xff9030ff
            };
            self.blast.bit(Bit {
                p,
                v,
                t: 0.0,
                life,
                k: BIT_SPARK,
                col,
                s: 0.03,
            });
        }
        for _ in 0..(10.0 * power) as usize {
            let v = mul(
                norm(add(self.blast.rvec(1.0), [0.0, 0.0, 1.2])),
                2.0 + self.blast.rnd() * 5.0,
            );
            let e_life = self.blast.rnd() * 1.4;
            self.blast.bit(Bit {
                p,
                v,
                t: 0.0,
                life: 1.6 + e_life,
                k: BIT_EMBER,
                col: 0xff7020ff,
                s: 0.04,
            });
        }
        for k in 0..(16.0 * power + 4.0) as usize {
            let up = k as f32 / 16.0;
            let v = add(self.blast.rvec(1.6 * power), [0.0, 0.0, 0.8 + up * 2.2]);
            let at = add(p, self.blast.rvec(0.3));
            let life = 3.0 + self.blast.rnd() * 3.0;
            self.blast.bit(Bit {
                p: at,
                v,
                t: 0.0,
                life,
                k: BIT_SMOKE,
                col: if k % 3 == 0 { 0x3a3430ff } else { 0x6a625aff },
                s: 0.45 + power * 0.4,
            });
        }
        // a ring of dust thrown along the ground
        let ground = self.map.surface(p[0].round() as i32, p[1].round() as i32);
        for k in 0..18 {
            let a = k as f32 / 18.0 * std::f32::consts::TAU + self.blast.rnd() * 0.3;
            let v = [a.cos() * 6.0 * power, a.sin() * 6.0 * power, 0.4];
            let life = 1.2 + self.blast.rnd();
            self.blast.bit(Bit {
                p: [p[0], p[1], ground + 0.15],
                v,
                t: 0.0,
                life,
                k: BIT_DUST,
                col: 0x7a6a54ff,
                s: 0.35,
            });
        }
    }

    fn splash_bits(&mut self, p: V3, v: f32) {
        for _ in 0..(6.0 + v * 2.0).min(20.0) as usize {
            let dv = [
                self.blast.sym() * 1.2,
                self.blast.sym() * 1.2,
                1.5 + self.blast.rnd() * v * 0.5,
            ];
            self.blast.bit(Bit {
                p,
                v: dv,
                t: 0.0,
                life: 0.7,
                k: BIT_DROP,
                col: 0xc8e0f0d0,
                s: 0.04,
            });
        }
    }

    /// The flecks fly, fall and fade.
    fn bits_tick(&mut self, dt: f32) {
        let (wx, wy) = self.wind_way();
        let m = &self.map;
        for b in self.blast.bits.iter_mut() {
            b.t += dt;
            match b.k {
                BIT_SMOKE => {
                    // smoke rises, slows and spreads, drifting on the wind
                    b.v = mul(b.v, (1.0 - 1.6 * dt).max(0.0));
                    b.v[2] += 0.5 * dt;
                    b.v[0] += 0.45 * wx * dt;
                    b.v[1] += 0.45 * wy * dt;
                    b.s += 0.35 * dt;
                    b.p = add(b.p, mul(b.v, dt));
                }
                BIT_LEAF => {
                    // carried on the wind, fluttering, sinking slowly
                    let fl = (b.t * 9.0 + b.p[0] * 5.0).sin();
                    b.v[0] += (wx * 8.0 - b.v[0]) * dt;
                    b.v[1] += (wy * 8.0 - b.v[1]) * dt;
                    b.v[2] += (-0.6 + fl * 2.5 - b.v[2]) * 2.0 * dt;
                    b.p = add(b.p, mul(b.v, dt));
                    let (tx, ty) = (b.p[0].round() as i32, b.p[1].round() as i32);
                    if inb(tx, ty) && b.p[2] < m.surface(tx, ty) {
                        b.p[2] = m.surface(tx, ty);
                    }
                }
                BIT_DUST => {
                    b.v = mul(b.v, (1.0 - 2.5 * dt).max(0.0));
                    b.v[2] += 0.1 * dt;
                    b.s += 0.5 * dt;
                    b.p = add(b.p, mul(b.v, dt));
                }
                _ => {
                    b.v[2] -= G * dt * if b.k == BIT_EMBER { 0.35 } else { 1.0 };
                    b.p = add(b.p, mul(b.v, dt));
                    let (tx, ty) = (b.p[0].round() as i32, b.p[1].round() as i32);
                    if !inb(tx, ty) {
                        b.t = b.life;
                        continue;
                    }
                    // (hail drums on the roofs)
                    let floor = if b.k == BIT_HAIL {
                        column(m, tx, ty).top.max(m.surface(tx, ty))
                    } else {
                        m.surface(tx, ty)
                    };
                    if b.p[2] < floor {
                        if m.tile(tx, ty) == T_WATER || b.k == BIT_DROP || b.k == BIT_SPARK {
                            b.t = b.life;
                        } else {
                            b.p[2] = floor;
                            b.v = [b.v[0] * 0.3, b.v[1] * 0.3, -b.v[2] * 0.2];
                        }
                    }
                }
            }
        }
        self.blast.bits.retain(|b| b.t < b.life);
    }

    // ------------------------------------------------------------ the player

    /// The body under a tap on the screen, if any.
    pub fn body_at(&self, sx: f32, sy: f32) -> Option<usize> {
        let z = self.zoom;
        let mut best: Option<(usize, f32)> = None;
        for (i, b) in self.blast.bodies.iter().enumerate() {
            if b.gone || b.k != BK::Powder {
                continue;
            }
            let (bx, by) = self.scr_h(b.p[0], b.p[1], b.p[2]);
            let r = (12.0 + b.radius() * 20.0) * z;
            let d = ((bx - sx).powi(2) + (by - sy).powi(2)).sqrt();
            if d < r && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    /// A tap on a powder keg: its fuse lit, walked to first.
    pub fn tap_body(&mut self, i: usize) {
        let b = &self.blast.bodies[i];
        let (id, x, y) = (b.id, b.p[0], b.p[1]);
        if b.fuse >= 0.0 {
            self.msg("The fuse is burning! Get away from it!", C_WARN);
            return;
        }
        if self.pl.ghost {
            self.msg("Thy ghostly hand passes through the fuse.", C_SYS);
            return;
        }
        self.cancel_activity();
        if self.ents[0].dist(x, y) <= 1.6 {
            self.ents[0].path.truncate(1);
            self.light_keg(id);
        } else if self.walk_to(x.round() as i32, y.round() as i32, 1) {
            self.pl.pending = Pending::Light(id);
        }
    }

    /// Light the powder keg `id`'s fuse.
    pub fn light_keg(&mut self, id: u32) {
        let Some(i) = self.blast.find(id) else {
            return;
        };
        let (x, y) = (self.blast.bodies[i].p[0], self.blast.bodies[i].p[1]);
        if self.ents[0].dist(x, y) > 1.8 || self.pl.ghost {
            return;
        }
        let b = &mut self.blast.bodies[i];
        if b.fuse >= 0.0 || b.wet > 0.0 {
            return;
        }
        b.fuse = KEG_FUSE;
        b.by_player = true;
        b.asleep = false;
        if b.yard {
            self.blast.dirty = true;
        }
        self.ents[0].dir8 = dir8_of(x - self.ents[0].x, y - self.ents[0].y);
        self.sfx(sfx::S_FUSE, x, y);
        self.msg("You light the fuse. Five breaths. Walk away.", C_WARN);
    }

    /// Use an explosion potion: its fuse is lit, and the target cursor asks
    /// where to throw it.
    pub fn use_flask(&mut self) {
        if self.pl.ghost {
            return;
        }
        if self.blast.held.is_some() {
            self.pl.tool_target = Some(THROW);
            self.msg("Throw it! Where?", C_WARN);
            self.hud_ver += 1;
            return;
        }
        if !self.pl.take(item_idx("explopotion"), 1) {
            return;
        }
        self.blast.held = Some(FLASK_FUSE);
        self.pl.targeting = -1;
        self.pl.tool_target = Some(THROW);
        self.sfx_me(sfx::S_FUSE);
        let (x, y) = (self.ents[0].x, self.ents[0].y);
        self.float(x, y, &format!("{}", FLASK_FUSE as i32), 0xd8a0ffff);
        self.msg(
            "You light the flask's fuse. Where wilt thou throw it?",
            C_WARN,
        );
        self.touch_ui();
    }

    /// Throw the lit flask at the ground at (wx, wy).
    pub fn throw_at(&mut self, wx: f32, wy: f32) {
        let Some(fuse) = self.blast.held else {
            return;
        };
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (mut dx, mut dy) = (wx - px, wy - py);
        let d = (dx * dx + dy * dy).sqrt();
        if d > THROW_REACH {
            dx *= THROW_REACH / d;
            dy *= THROW_REACH / d;
        }
        let d = (dx * dx + dy * dy).sqrt().max(0.5);
        // a steady hand throws true; a clumsy one wide
        let wild = (1.0 - self.pl.dex as f32 / 100.0).clamp(0.05, 0.6) * d * 0.15;
        let (dx, dy) = (dx + self.blast.sym() * wild, dy + self.blast.sym() * wild);
        let tx = ((px + dx).round() as i32, (py + dy).round() as i32);
        let z0 = self.ents[0].anim.vz + 1.4;
        let z1 = if inb(tx.0, tx.1) {
            self.map.surface(tx.0, tx.1)
        } else {
            z0 - 1.4
        };
        // a lob: the further, the longer it hangs
        let t = 0.45 + d * 0.06;
        let v = [dx / t, dy / t, (z1 + 0.1 - z0 + 0.5 * G * t * t) / t];
        let mut b = Body::new(0, BK::Flask, [px + dx / d * 0.3, py + dy / d * 0.3, z0]);
        b.fuse = fuse;
        b.by_player = true;
        let spin = [self.blast.sym() * 8.0, self.blast.sym() * 8.0, 0.0];
        b.knock(v, spin);
        self.blast.add_body(b);
        self.blast.held = None;
        self.ents[0].dir8 = dir8_of(dx, dy);
        self.ents[0].anim.atk = 1.0;
        self.sfx_me(sfx::S_SWING);
        self.hud_ver += 1;
    }

    /// Set a powder keg down from the pack, before the player.
    pub fn set_down_keg(&mut self) {
        if self.pl.ghost || self.pl.riding || self.pl.sailing {
            self.msg("Thou canst not set a keg down here.", C_WARN);
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (dx, dy) = DIRS[self.ents[0].dir8 as usize % 8];
        let (x, y) = (px + dx as f32 * 0.8, py + dy as f32 * 0.8);
        let (tx, ty) = (x.round() as i32, y.round() as i32);
        let c = column(&self.map, tx, ty);
        if c.void || !c.water.is_nan() || c.roof || c.top > self.map.surface(tx, ty) + 0.05 {
            self.msg("There is no room there for a keg.", C_WARN);
            return;
        }
        if !self.pl.take(item_idx("powderkeg"), 1) {
            return;
        }
        let mut b = Body::new(0, BK::Powder, [x, y, 0.0]);
        b.p[2] = c.top + b.ext()[2];
        b.asleep = true;
        self.blast.add_body(b);
        self.sfx(sfx::S_THUD, x, y);
        self.msg("You set the keg down. Tap it to light the fuse.", C_SYS);
        self.touch_ui();
    }

    /// The kick, with no foe in reach: a keg or a bottle before the player
    /// is booted away. Whether there was one.
    pub fn kick_body(&mut self) -> bool {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let feet = self.ents[0].anim.vz;
        let (fx, fy) = DIRS[self.ents[0].dir8 as usize % 8];
        let fwd = norm([fx as f32, fy as f32, 0.0]);
        let mut best: Option<(usize, f32)> = None;
        for (i, b) in self.blast.bodies.iter().enumerate() {
            if b.gone || b.p[2] - b.ext()[2] > feet + 0.6 {
                continue;
            }
            let (dx, dy) = (b.p[0] - px, b.p[1] - py);
            let d = (dx * dx + dy * dy).sqrt();
            if d > 1.5 {
                continue;
            }
            // in front, more or less
            let ahead = (dx * fwd[0] + dy * fwd[1]) / d.max(1e-3);
            if ahead < 0.2 && d > 0.5 {
                continue;
            }
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        let Some((i, _)) = best else {
            return false;
        };
        let b = &mut self.blast.bodies[i];
        let dir = norm([b.p[0] - px, b.p[1] - py, 0.0]);
        let dir = norm(add(dir, fwd));
        let k = (40.0 / b.mass.max(0.5)).sqrt().min(9.0) + 2.0;
        let spin = mul(cross([0.0, 0.0, 1.0], dir), 9.0);
        b.knock([dir[0] * k, dir[1] * k, 1.5 + k * 0.25], spin);
        b.by_player = true;
        if b.yard {
            self.blast.dirty = true;
        }
        self.ents[0].dir8 = dir8_of(dir[0], dir[1]);
        true
    }

    /// The Explosion spell, landing at (x, y), throws things about too (its
    /// harm to the one it struck is the spell's own).
    pub fn spell_blast(&mut self, x: f32, y: f32, by_player: bool) {
        let z = self.map.surface(x.round() as i32, y.round() as i32) + 0.8;
        self.boom([x, y, z], POW_SPELL, by_player, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_map() -> Map {
        // a bare stretch of the yard is enough: take the real world's
        crate::world::generate(1997)
    }

    #[test]
    fn a_dropped_keg_comes_to_rest_on_the_ground() {
        let m = flat_map();
        let (x0, y0, x1, y1) = m.yard.inner;
        assert!(x1 > x0 && y1 > y0, "the city has its Powder Yard");
        let (x, y) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0 - 0.5);
        let mut bl = Blast::default();
        let g = m.surface(x.round() as i32, y.round() as i32);
        bl.add_body(Body::new(0, BK::Keg, [x, y, g + 3.0]));
        let mut ev = vec![];
        for _ in 0..600 {
            step(&mut bl, &m, &[0], 1.0 / 90.0, &mut ev);
        }
        let b = &bl.bodies[0];
        assert!(b.asleep, "it settles");
        let e = b.ext();
        assert!(
            (b.p[2] - e[2] - g).abs() < 0.08,
            "it rests on the ground: bottom {} ground {g}",
            b.p[2] - e[2]
        );
        assert!(ev.iter().any(|e| matches!(e, Ev::Knock(_, _))));
    }

    #[test]
    fn a_keg_on_its_side_rolls_further_than_a_brick_slides() {
        let m = flat_map();
        let (x0, y0, _, _) = m.yard.inner;
        let (x, y) = (x0 as f32 + 1.0, y0 as f32 + 4.0);
        let g = m.surface(x as i32, y as i32);
        let mut bl = Blast::default();
        let mut keg = Body::new(0, BK::Keg, [x, y, 0.0]).lying([0.0, 1.0, 0.0]);
        keg.p[2] = g + keg.ext()[2];
        keg.v = [3.0, 0.0, 0.0];
        bl.add_body(keg);
        let mut brick = Body::new(0, BK::Brick, [x, y + 2.0, 0.0]).lying([1.0, 0.0, 0.0]);
        brick.p[2] = g + brick.ext()[2];
        brick.v = [3.0, 0.0, 0.0];
        bl.add_body(brick);
        let mut ev = vec![];
        for _ in 0..90 {
            step(&mut bl, &m, &[0, 1], 1.0 / 90.0, &mut ev);
        }
        let (k, b) = (bl.bodies[0].p[0] - x, bl.bodies[1].p[0] - x);
        assert!(k > b * 1.5, "the keg rolled {k}, the brick slid {b}");
    }

    #[test]
    fn a_body_does_not_pass_through_a_test_wall() {
        let m = flat_map();
        let &(wx, wy, _) = m.yard.walls.first().expect("the yard has walls");
        let g = m.surface(wx, wy);
        let mut bl = Blast::default();
        // thrown at the wall from the south, low
        let mut b = Body::new(0, BK::Brick, [wx as f32, wy as f32 + 1.5, g + 0.4]);
        b.v = [0.0, -12.0, 1.0];
        bl.add_body(b);
        let mut ev = vec![];
        for _ in 0..60 {
            step(&mut bl, &m, &[0], 1.0 / 90.0, &mut ev);
        }
        assert!(
            bl.bodies[0].p[1] > wy as f32 + 0.4,
            "it bounced back off the wall"
        );
    }

    /// A game with the player stood by the powder-master's post.
    fn at_the_yard() -> Game {
        let mut g = Game::new(1997);
        g.create("Sapper", false, 0, "warrior", [0, 0, 0]);
        let (mx, my) = g.map.yard.master;
        g.ents[0].x = mx as f32;
        g.ents[0].y = my as f32;
        g.ents[0].path.clear();
        g.update(1.0 / 60.0);
        g
    }

    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            g.update(1.0 / 60.0);
        }
    }

    #[test]
    fn the_yard_is_set_out_with_walls_kegs_and_bottles() {
        let g = at_the_yard();
        assert_eq!(g.map.yard.walls.len(), 13);
        for &(x, y, m) in &g.map.yard.walls {
            assert_eq!(g.map.obj(x, y), O_TESTWALL);
            assert_eq!(g.map.res[idx(x, y)], wall_hp(m));
        }
        let count = |k: BK| g.blast.bodies.iter().filter(|b| b.k == k).count();
        assert_eq!(count(BK::Powder), 4);
        assert!(count(BK::Bottle) >= 15);
        assert!(count(BK::Keg) >= 10);
        // all at rest, on what they stand on
        assert!(g.blast.bodies.iter().all(|b| b.asleep));
        // the powder-master keeps his post
        assert!(g
            .ents
            .iter()
            .any(|e| e.k == EK::Npc(V_POWDER) && e.home == g.map.yard.master));
    }

    #[test]
    fn a_powder_keg_breaches_the_brick_wall_and_the_yard_is_set_out_again() {
        let mut g = at_the_yard();
        let hp0 = g.ents[0].hp;
        let k = g
            .blast
            .bodies
            .iter()
            .position(|b| b.k == BK::Powder && (b.p[0] - 52.0).abs() < 0.5)
            .expect("the brick wall's keg");
        g.blast.bodies[k].fuse = 0.05;
        g.blast.bodies[k].asleep = false;
        run(&mut g, 8.0);
        let fallen = g
            .map
            .yard
            .walls
            .iter()
            .filter(|&&(x, y, m)| m == MAT_BRICK && g.map.obj(x, y) == O_RUBBLE)
            .count();
        assert!(fallen >= 1, "the brick wall is breached");
        // the stone wall, further off and harder, stands
        assert!(g
            .map
            .yard
            .walls
            .iter()
            .filter(|w| w.2 == MAT_STONE)
            .all(|&(x, y, _)| g.map.obj(x, y) == O_TESTWALL));
        assert!(
            g.blast.bodies.iter().any(|b| b.k == BK::Brick),
            "bricks flew"
        );
        assert!(g.blast.dirty);
        // behind the berm, the powder-master's post is safe
        assert_eq!(g.ents[0].hp, hp0);
        // and it all comes to rest
        let awake = g.blast.bodies.iter().filter(|b| !b.asleep).count();
        assert!(awake <= 2, "{awake} bodies still moving");
        g.yard_reset();
        assert!(!g.blast.dirty);
        assert!(g
            .map
            .yard
            .walls
            .iter()
            .all(|&(x, y, _)| g.map.obj(x, y) == O_TESTWALL));
        assert!(!g.blast.bodies.iter().any(|b| b.k == BK::Brick));
        assert_eq!(
            g.blast.bodies.iter().filter(|b| b.k == BK::Powder).count(),
            4
        );
    }

    #[test]
    fn a_thrown_flask_goes_off_where_it_lands() {
        let mut g = at_the_yard();
        let (x0, y0, x1, y1) = g.map.yard.inner;
        // stood in the yard's middle, throwing to its west end
        g.ents[0].x = ((x0 + x1) / 2) as f32;
        g.ents[0].y = (y0 + 2) as f32;
        g.blast.last_pl = (g.ents[0].x, g.ents[0].y);
        g.pl.add(Item::new(item_idx("explopotion"), 1));
        g.use_flask();
        assert_eq!(g.pl.tool_target, Some(THROW));
        assert!(g.blast.held.is_some());
        let (tx, ty) = ((x0 + 1) as f32, (y1 - 2) as f32);
        g.throw_at(tx, ty);
        assert!(g.blast.held.is_none());
        assert_eq!(g.pl.count(item_idx("explopotion")), 0);
        let mut went = None;
        for _ in 0..240 {
            g.update(1.0 / 60.0);
            if let Some(f) = g.blast.flashes.first() {
                went = Some(f.p);
                break;
            }
        }
        let p = went.expect("it went off");
        let d = ((p[0] - tx).powi(2) + (p[1] - ty).powi(2)).sqrt();
        assert!(d < 3.0, "it went off {d} tiles from where it was thrown");
    }

    #[test]
    fn a_flask_held_too_long_goes_off_in_the_hand() {
        let mut g = at_the_yard();
        let hp0 = g.ents[0].hp;
        g.pl.add(Item::new(item_idx("explopotion"), 1));
        g.use_flask();
        run(&mut g, FLASK_FUSE + 0.5);
        assert!(g.blast.held.is_none());
        assert!(!g.blast.flashes.is_empty());
        assert!(g.ents[0].hp < hp0, "it hurt");
        assert_eq!(g.pl.tool_target, None);
    }

    #[test]
    fn a_keg_set_down_and_lit_goes_off_after_its_fuse() {
        let mut g = at_the_yard();
        g.pl.add(Item::new(item_idx("powderkeg"), 1));
        // (east, onto the avenue: west of the post is the berm)
        g.ents[0].dir8 = 2;
        let n = g.blast.bodies.len();
        g.set_down_keg();
        assert_eq!(g.blast.bodies.len(), n + 1);
        let id = g.blast.bodies.last().unwrap().id;
        g.light_keg(id);
        assert!(g.blast.bodies.last().unwrap().fuse > 0.0);
        run(&mut g, KEG_FUSE - 0.5);
        assert!(g.blast.find(id).is_some(), "not yet");
        run(&mut g, 1.0);
        assert!(g.blast.find(id).is_none(), "gone off");
        assert!(!g.blast.flashes.is_empty());
    }

    #[test]
    fn a_keg_set_off_in_a_house_blows_its_roof_off_and_its_furniture_out() {
        let mut g = at_the_yard();
        let (sx, sy) = g.map.start;
        let (h, x, y) = g
            .map
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| b.part_of.is_none() && b.w >= 6 && b.style < WALL_CASTLE)
            .min_by_key(|(_, b)| (b.x - sx).abs() + (b.y - sy).abs())
            .map(|(k, b)| (k, b.x + b.w / 2, b.y + b.h / 2))
            .unwrap();
        g.ents[0].x = sx as f32;
        g.ents[0].y = sy as f32;
        let n0 = g.blast.bodies.len();
        let z = g.map.surface(x, y) + 0.4;
        g.boom([x as f32, y as f32, z], POW_KEG, false, true);
        assert!(g.map.opened(h), "the roof is off");
        assert!(g.blast.bodies.len() > n0 + 5, "slates and timbers fly");
        // and the blast set it alight
        assert!(!g.blaze.burning.is_empty());
    }

    #[test]
    fn a_keg_floats_and_a_brick_sinks() {
        let m = flat_map();
        // the canal west of the yard
        let (x0, y0, _, y1) = crate::world::yard::YARD;
        let (x, y) = ((x0 - 2) as i32, y0 + 3);
        let _ = y1;
        assert_eq!(m.tile(x, y), T_WATER);
        let water = column(&m, x, y).water;
        let mut bl = Blast::default();
        bl.add_body(Body::new(0, BK::Keg, [x as f32, y as f32, water + 2.0]));
        bl.add_body(Body::new(
            0,
            BK::Brick,
            [x as f32, y as f32 + 0.6, water + 2.0],
        ));
        let mut ev = vec![];
        for _ in 0..400 {
            step(&mut bl, &m, &[0, 1], 1.0 / 90.0, &mut ev);
        }
        assert!(!bl.bodies[0].gone, "the keg floats");
        assert!((bl.bodies[0].p[2] - water).abs() < 0.4);
        assert!(bl.bodies[1].gone, "the brick sank");
        assert!(ev.iter().any(|e| matches!(e, Ev::Splash(_, _))));
    }
}
