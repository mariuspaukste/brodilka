//! **Steam carriages**: Velaquara's, and nowhere else's (the moongates are
//! too narrow and the North's roads too poor). The engine-master of the
//! arsenal's Proving Ground (`world/course.rs`) lends two of them to try on
//! the course, and sells them; a carriage bought is the player's own, kept
//! (and saved) where it was left in the city.
//!
//! - **The steam phaeton**: quick and light, a gentleman's carriage. It
//!   clears the canal off the kicker at full steam, slides on the wet,
//!   bogs in the mud, and a hard knock or two will burst its boiler.
//! - **The traction engine**: slow and heavy, the arsenal's hauler. Its
//!   strakes grip the mud and the sand, it shoulders kegs and crates aside
//!   and goes through stalls and fences, and it will not jump the canal.
//!
//! **Driving** on a phone is as walking is: hold and drag towards where to
//! go and the carriage makes for it, harder the further the drag; let go
//! and it coasts and stops; point behind and it brakes, and from a
//! standstill backs that way. A tap on the ground drives there. At the
//! **keys** it is driven as a motor-car is, from the driver's seat: Up (W)
//! opens the steam, Down (S) brakes and, once stopped, backs; Left and
//! Right (A, D) turn the wheel, less of it the faster she goes. Let go of
//! the keys and she coasts. Tap the carriage, or yourself in it, or press
//! E, to get out (slow her first).
//!
//! **Its physics**: a body on four wheels, its weight shared between its
//! axles, the front pair steered. Each axle grips the ground sideways as
//! far as the ground lets it (setts, wet setts, mud, sand, grass) and slides
//! past that, so it drifts and can spin; the engine drives the back wheels,
//! strongest from a standstill as steam is. It climbs and is thrown by the
//! course's kickers and banks and leaves the ground off a lip or a quay,
//! falling under gravity and landing hard or soft; it strikes the walls,
//! the posts and the trees as solids, glancing and spinning off them; it
//! tears loose and flings the stalls, crates, barrels, benches and lamps it
//! hits hard enough (`twister.rs`), shoves the kegs, crates and bottles of
//! the yard and the course (`blast.rs`), sets off a powder keg it rams, and
//! runs down whoever does not get out of its way. Driven into the water,
//! it sinks; knocked about enough, its boiler bursts.
//!
//! The townsfolk step aside from a carriage coming at them, the driver
//! blowing the whistle; those who don't are knocked flying (`leap.rs`),
//! cursing. Only the carriages near the player move; one left standing
//! sleeps and costs nothing.
use super::*;
use crate::bake::carriage::{driver_seat, TRACTION};
use crate::world::course::*;
use blast::{Body, BK};

/// How each model goes.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub name: &'static str,
    /// the item it is sold as
    pub item: &'static str,
    /// half its length and width, in tiles
    pub hl: f32,
    pub hw: f32,
    /// from its middle to the front axle and to the back
    pub fa: f32,
    pub ra: f32,
    /// its weight
    pub mass: f32,
    /// how hard it pulls away, tiles a second a second, how that falls off
    /// towards its top speed (2: it holds its pull, 1: it fades), and its
    /// top speed forward and back
    pub accel: f32,
    pub fade: i32,
    pub vmax: f32,
    pub vrev: f32,
    pub brake: f32,
    /// the most its front wheels turn, radians
    pub steer: f32,
    /// its grip against the ground's, and against soft ground's
    pub grip: f32,
    pub soft: f32,
    /// how much knocking about its boiler takes
    pub hp: f32,
    /// how high a step it climbs, levels
    pub climb: f32,
    /// how fast it must strike a loose thing to tear it loose
    pub tear: f32,
}

pub const SPECS: [Spec; 2] = [
    Spec {
        name: "steam phaeton",
        item: "phaeton",
        hl: 1.22,
        hw: 0.62,
        fa: 0.72,
        ra: 0.57,
        mass: 700.0,
        accel: 4.6,
        fade: 2,
        vmax: 8.4,
        vrev: 2.2,
        brake: 7.0,
        steer: 0.58,
        grip: 1.0,
        soft: 1.0,
        hp: 100.0,
        climb: 0.3,
        tear: 2.6,
    },
    Spec {
        name: "traction engine",
        item: "traction",
        hl: 1.36,
        hw: 0.72,
        fa: 0.87,
        ra: 0.6,
        mass: 3200.0,
        accel: 4.4,
        fade: 1,
        vmax: 3.8,
        vrev: 1.6,
        brake: 5.0,
        steer: 0.48,
        grip: 1.1,
        soft: 1.6,
        hp: 280.0,
        climb: 0.45,
        tear: 1.2,
    },
];

/// gravity, tiles (metres) a second a second
const G: f32 = 9.8;
/// the brake let on gently, when the reins (the pointer) are let go
const GENTLE: f32 = 0.45;
/// the step the carriages are moved in
const STEP: f32 = 1.0 / 120.0;
const MAX_STEPS: usize = 8;
/// carriages further from the player than this wait
const AWAKE_R: f32 = 40.0;
/// how tall a carriage stands, levels: what it strikes below this
const TALL: f32 = 1.7;
/// a borrowed carriage left this long off its stand, the player away, is
/// taken back to it; one wrecked or sunk, after this long
const BACK_T: f32 = 30.0;
const WRECK_T: f32 = 12.0;
/// what the engine-master asks to mend a wreck, to fish one out of the
/// water, and to send for one left in the city
pub const MEND: i64 = 300;
pub const FISH: i64 = 120;
pub const FETCH: i64 = 20;
/// where a carriage is brought out to: on the avenue by the Proving
/// Ground's north gate
pub const DELIVER: (f32, f32, f32) = (58.5, 846.0, 0.0);
/// the course is set out again once the player has been away this long
const COURSE_AWAY: f32 = 60.0;

/// Whose a carriage is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whose {
    Mine,
    /// the arsenal's, on its stand on the Proving Ground
    Course(usize),
}

/// One steam carriage.
#[derive(Clone, Debug)]
pub struct Car {
    pub id: u32,
    pub model: usize,
    pub whose: Whose,
    pub x: f32,
    pub y: f32,
    /// the height of its wheels' foot, levels
    pub z: f32,
    pub vz: f32,
    /// its heading, radians from +x towards +y
    pub th: f32,
    pub vx: f32,
    pub vy: f32,
    /// its turning, radians a second
    pub w: f32,
    /// its front wheels' turn now
    pub steer: f32,
    /// off the ground
    pub air: bool,
    /// its wheels' turning, radians
    pub roll: f32,
    /// its nose up (+) or down, for the drawing
    pub pitch: f32,
    /// its lean, for the drawing (+ to its right)
    pub lean: f32,
    pub hp: f32,
    /// how hard it is sliding, tiles a second
    pub skid: f32,
    /// the engine's beat, and the steam up (0..1, for the smoke)
    pub beat: f32,
    pub steam: f32,
    /// at rest, and costing nothing
    pub asleep: bool,
    /// seconds left alone away from its stand (a borrowed one)
    pub idle: f32,
    /// wrecked or sunk: seconds since
    pub lost: Option<f32>,
    /// on soft ground, throwing it up
    pub churn: f32,
}

impl Car {
    pub fn new(id: u32, model: usize, whose: Whose, x: f32, y: f32, th: f32) -> Car {
        Car {
            id,
            model,
            whose,
            x,
            y,
            z: 0.0,
            vz: 0.0,
            th,
            vx: 0.0,
            vy: 0.0,
            w: 0.0,
            steer: 0.0,
            air: false,
            roll: 0.0,
            pitch: 0.0,
            lean: 0.0,
            hp: SPECS[model].hp,
            skid: 0.0,
            beat: 0.0,
            steam: 0.0,
            asleep: false,
            idle: 0.0,
            lost: None,
            churn: 0.0,
        }
    }
    pub fn spec(&self) -> &'static Spec {
        &SPECS[self.model]
    }
    pub fn fwd(&self) -> (f32, f32) {
        (self.th.cos(), self.th.sin())
    }
    pub fn speed(&self) -> f32 {
        self.vx.hypot(self.vy)
    }
    /// Its speed along its heading (+ forward).
    pub fn along(&self) -> f32 {
        let (fx, fy) = self.fwd();
        self.vx * fx + self.vy * fy
    }
    /// The world point `u` along it and `v` to its right.
    pub fn point(&self, u: f32, v: f32) -> (f32, f32) {
        let (fx, fy) = self.fwd();
        (self.x + fx * u - fy * v, self.y + fy * u + fx * v)
    }
    /// Where (x, y) lies on it: along and to its right.
    pub fn local(&self, x: f32, y: f32) -> (f32, f32) {
        let (fx, fy) = self.fwd();
        let (dx, dy) = (x - self.x, y - self.y);
        (dx * fx + dy * fy, -dx * fy + dy * fx)
    }
    fn inertia(&self) -> f32 {
        let s = self.spec();
        s.mass * ((2.0 * s.hl).powi(2) + (2.0 * s.hw).powi(2)) / 12.0
    }
    /// The velocity of its point at (x, y).
    fn vel_at(&self, x: f32, y: f32) -> (f32, f32) {
        let (rx, ry) = (x - self.x, y - self.y);
        (self.vx - self.w * ry, self.vy + self.w * rx)
    }
    /// A push `j` at (x, y): its speed and its turning both change.
    fn impulse(&mut self, x: f32, y: f32, j: (f32, f32)) {
        let s = self.spec();
        let (rx, ry) = (x - self.x, y - self.y);
        self.vx += j.0 / s.mass;
        self.vy += j.1 / s.mass;
        self.w += (rx * j.1 - ry * j.0) / self.inertia();
        self.asleep = false;
    }
}

/// A skid mark, where wheels slid: from, to, how dark, its age.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub a: (f32, f32),
    pub b: (f32, f32),
    pub k: f32,
    pub t: f32,
    /// a rut in soft ground rather than rubber on the setts
    pub rut: bool,
}

/// What the driver means to do.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Intent {
    /// the way to go, radians, and how hard (0..1)
    pub want: Option<(f32, f32)>,
    /// tapped somewhere to drive to
    pub goal: Option<(f32, f32)>,
    /// `want` comes from the pointer, and goes when it is let go
    pub by_hand: bool,
    /// the keys, as a car's pedals and wheel: steam (+1 ahead, -1 the
    /// brake, and backing once stopped) and the wheel (-1 left .. +1 right)
    pub pedals: Option<(f32, f32)>,
}

/// The player's own carriage, when not in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Owned {
    pub model: usize,
    /// at the arsenal's works, wrecked or fished out: what it costs to have
    /// it back (0: it is out in the city)
    pub works: i64,
}

#[derive(Default)]
pub struct Garage {
    pub cars: Vec<Car>,
    pub next: u32,
    pub marks: Vec<Mark>,
    pub intent: Intent,
    /// the course set out, and disturbed since
    pub stocked: bool,
    pub dirty: bool,
    pub away: f32,
    /// seconds till the whistle may be blown again, the time since the
    /// last chuff of the player's carriage
    pub toot_cd: f32,
    /// the last place a goal could not be reached from
    pub stuck: f32,
    /// the player has been told how to drive, this visit
    pub told: bool,
    rng: u32,
}

impl Garage {
    fn rnd(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.rng >> 8) as f32 / 16_777_216.0
    }
    pub fn find(&self, id: u32) -> Option<usize> {
        self.cars.iter().position(|c| c.id == id)
    }
}

/// What a tile is to a carriage.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Block {
    /// open: drive on
    Open,
    /// a solid, rising so high over the ground
    Wall(f32),
    /// a post or a tree trunk in the middle of the tile
    Post(f32),
    /// a loose thing it can tear away
    Loose(f32),
}

/// The angle `a` brought into -pi..pi.
fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    let mut a = a % t;
    if a > std::f32::consts::PI {
        a -= t;
    }
    if a < -std::f32::consts::PI {
        a += t;
    }
    a
}

impl Game {
    // ------------------------------------------------------------ the ground

    /// The ground's height at (x, y) for a carriage, levels: a slope's own
    /// slant, the course's kickers and bank on top.
    pub fn car_ground(&self, x: f32, y: f32) -> f32 {
        let (tx, ty) = (x.round() as i32, y.round() as i32);
        if !inb(tx, ty) {
            return -4.0;
        }
        let i = idx(tx, ty);
        let base = if self.map.ramp[i] {
            let c = self.map.corners(tx, ty);
            let (u, v) = (x - (tx as f32 - 0.5), y - (ty as f32 - 0.5));
            c[0] * (1.0 - u) * (1.0 - v)
                + c[1] * u * (1.0 - v)
                + c[2] * u * v
                + c[3] * (1.0 - u) * v
        } else {
            self.map.surface(tx, ty)
        };
        if self.map.t[i] == T_WATER {
            return base - 1.6;
        }
        if self.map.o[i] == O_KICKER {
            return base + self.map.course_h(x, y);
        }
        base
    }

    /// Is (x, y) open water?
    fn car_wet(&self, x: f32, y: f32) -> bool {
        let (tx, ty) = (x.round() as i32, y.round() as i32);
        inb(tx, ty) && self.map.t[idx(tx, ty)] == T_WATER && !blocks(self.map.o[idx(tx, ty)])
    }

    /// How the ground at (x, y) grips a carriage's wheels, and how it drags
    /// at them rolling (soft ground, mud).
    fn car_grip(&self, s: &Spec, x: f32, y: f32) -> (f32, f32) {
        let (tx, ty) = (x.round() as i32, y.round() as i32);
        if !inb(tx, ty) {
            return (0.8, 0.02);
        }
        let i = idx(tx, ty);
        let (mut mu, mut roll, soft) = match self.map.t[i] {
            T_COBBLE | T_FLOOR | T_BRIDGE => (0.95, 0.016, false),
            T_DIRT => (0.72, 0.05, true),
            T_GRASS => (0.62, 0.07, true),
            T_SAND => (0.5, 0.24, true),
            _ => (0.7, 0.05, true),
        };
        if self.map.o[i] == O_KICKER {
            (mu, roll) = (0.9, 0.02);
        } else if self.map.in_course(tx, ty) {
            match self.map.course_surf(tx, ty) {
                SURF_WET => (mu, roll) = (0.3, 0.016),
                SURF_MUD => (mu, roll) = (0.36, 0.32),
                _ => {}
            }
        }
        let soft = soft || self.map.course_surf(tx, ty) == SURF_MUD && self.map.in_course(tx, ty);
        // the rain on the setts
        let (wx, k) = self.weather();
        if matches!(wx, sky::Weather::Rain | sky::Weather::Storm) && !soft {
            mu *= 1.0 - 0.25 * k;
        }
        if soft {
            mu *= s.soft.min(1.3);
            roll /= s.soft;
        }
        (mu * s.grip, roll)
    }

    /// What tile (x, y) is to a carriage whose wheels stand at `z`.
    fn car_block(&self, x: i32, y: i32, z: f32, model: usize) -> Block {
        if !inb(x, y) {
            return Block::Wall(99.0);
        }
        let i = idx(x, y);
        let t = self.map.t[i];
        if matches!(t, T_VOID | T_MOUNT | T_CAVE) {
            return Block::Wall(99.0);
        }
        if self.map.bld[i] != 0 {
            return Block::Wall(99.0);
        }
        let base = if t == T_WATER {
            -1.6
        } else if self.map.ramp[i] {
            // a slope is driven up, not struck
            self.map.surface(x, y) - 0.5
        } else {
            self.map.surface(x, y)
        };
        let s = &SPECS[model];
        // a ledge up too high to climb
        if t != T_WATER && base > z + s.climb {
            return Block::Wall(base);
        }
        let o = self.map.o[i];
        let top = |h: f32| base + h;
        match o {
            O_NONE | O_KICKER | O_RUBBLE | O_BONES | O_SKULLS | O_FLOWERS | O_BUSH | O_CROP
            | O_BEARRUG | O_PELT | O_CABBAGES | O_PUMPKINS | O_ROSES => Block::Open,
            O_TREE | O_BAMBOO => Block::Post(top(4.0)),
            O_LAMP | O_FLAGPOLE | O_SIGN => Block::Loose(top(2.0)),
            O_CRATE | O_BARREL | O_SACKS | O_CART | O_STALL | O_FENCE | O_CAFE | O_KIOSK
            | O_TABLE | O_BENCH | O_TENT | O_WOODPILE | O_URN | O_PLANT | O_JARS | O_CHAIR
            | O_STOOL | O_LONGTABLE => Block::Loose(top(size(o).1)),
            O_BOAT => Block::Open,
            O_SANDBAG => Block::Wall(top(0.75)),
            O_TESTWALL => Block::Wall(top(blast::column(&self.map, x, y).top - base)),
            _ if !blocks(o) && o != O_MOONGATE => Block::Open,
            _ => Block::Wall(top(size(o).1.max(1.0))),
        }
    }

    // ------------------------------------------------------------ the course

    /// Set the Proving Ground out again: the crash wall stacked, the
    /// marker barrels stood up, the arsenal's carriages back on their stands.
    pub fn set_out_course(&mut self) {
        self.garage.stocked = true;
        self.garage.dirty = false;
        self.garage.away = 0.0;
        if self.garage.rng == 0 {
            self.garage.rng = self.seed ^ 0x51ea_c0de;
        }
        let m = &self.map;
        self.blast
            .bodies
            .retain(|b| !b.course && !m.in_course(b.p[0].round() as i32, b.p[1].round() as i32));
        let plan = self.map.course.clone();
        if plan.parts.is_empty() {
            return;
        }
        for &(k, x, y, up) in &plan.props {
            let ground = self.map.surface(x.round() as i32, y.round() as i32) + up;
            let bk = match k {
                P_CRATE => BK::Crate,
                crate::world::yard::P_BOTTLE => BK::Bottle,
                _ => BK::Keg,
            };
            let mut b = Body::new(0, bk, [x, y, 0.0]);
            if bk == BK::Crate {
                b.half = [CRATE_HALF, CRATE_HALF, CRATE_HALF];
                b.mass = 12.0;
                b.col = if (x * 3.0 + y * 7.0) as i32 % 3 == 0 {
                    0x8a6236ff
                } else {
                    0x7a5632ff
                };
            }
            if k == P_MARKER {
                b.col = 0xb02a20ff;
            }
            if bk == BK::Bottle {
                const GLASS: [u32; 3] = [0x2a6a3aff, 0x6a3a1aff, 0x8aa8a0ff];
                b.col = GLASS[(y * 5.0) as usize % GLASS.len()];
            }
            b.p[2] = ground + b.ext()[2];
            b.asleep = true;
            b.course = true;
            self.blast.add_body(b);
        }
        for (k, &(model, x, y, th)) in plan.stands.iter().enumerate() {
            if self.pl.driving.is_some_and(|id| {
                self.garage
                    .find(id)
                    .is_some_and(|ci| self.garage.cars[ci].whose == Whose::Course(k))
            }) {
                continue;
            }
            self.garage.cars.retain(|c| c.whose != Whose::Course(k));
            self.park_new(model, Whose::Course(k), x, y, th);
        }
    }

    /// A carriage, standing still, at (x, y) heading `th`.
    pub(crate) fn park_new(&mut self, model: usize, whose: Whose, x: f32, y: f32, th: f32) -> u32 {
        self.garage.next += 1;
        let id = self.garage.next;
        let mut c = Car::new(id, model, whose, x, y, th);
        c.z = self.car_ground(x, y);
        c.asleep = true;
        self.garage.cars.push(c);
        id
    }

    /// Ask the engine-master to set the course out again.
    pub fn course_reset(&mut self) {
        self.set_out_course();
        self.msg(
            "The engine-master's lads restack the crates, stand the barrels up and run the carriages back onto their stands.",
            C_SYS,
        );
        self.touch_ui();
    }

    // ------------------------------------------------------------ owning one

    /// The player's own carriage in the world, if it is out.
    pub fn my_car(&self) -> Option<usize> {
        self.garage
            .cars
            .iter()
            .position(|c| c.whose == Whose::Mine && c.lost.is_none())
    }

    /// A blast at `p` of `power` reaching `reach` tiles throws the carriages
    /// about it: away and up, the nearer the harder, and knocks them about.
    pub(super) fn blast_cars(&mut self, p: [f32; 3], power: f32, reach: f32) {
        let mut hurt = vec![];
        for (k, c) in self.garage.cars.iter_mut().enumerate() {
            if c.lost.is_some() {
                continue;
            }
            let (dx, dy) = (c.x - p[0], c.y - p[1]);
            let d = dx.hypot(dy);
            if d > reach || (c.z - p[2]).abs() > 3.0 {
                continue;
            }
            let f = (1.0 - d / reach).max(0.0);
            let heavy = (700.0 / c.spec().mass).sqrt();
            let push = 9.0 * power * f * heavy;
            let (ux, uy) = if d > 1e-3 {
                (dx / d, dy / d)
            } else {
                (1.0, 0.0)
            };
            c.vx += ux * push;
            c.vy += uy * push;
            c.w += (ux * c.th.sin() - uy * c.th.cos()) * push * 0.8;
            c.vz = c.vz.max(push * 0.6);
            if push > 1.0 {
                c.air = true;
                c.z += 0.02;
            }
            c.asleep = false;
            hurt.push((k, 40.0 * power * f * f));
        }
        for (k, dmg) in hurt {
            if self.garage.cars.get(k).is_some_and(|c| c.lost.is_none()) && dmg > 1.0 {
                self.car_hurt(k, dmg, "is caught in the blast");
            }
        }
    }

    /// The engine-master sells a carriage: it is brought out onto the
    /// avenue by the gate. Returns whether it was bought.
    pub fn buy_carriage(&mut self, model: usize, price: i64) -> bool {
        if self.pl.carriage.is_some() {
            self.msg(
                "\"Thou hast one of mine already. Two would only fight over the coal.\"",
                C_WARN,
            );
            return false;
        }
        if self.pl.gold < price {
            self.msg("Thou canst not afford that.", C_WARN);
            return false;
        }
        self.pl.gold -= price;
        self.sfx_me(sfx::S_COIN);
        self.pl.carriage = Some(Owned { model, works: 0 });
        let (x, y, th) = DELIVER;
        self.park_new(model, Whose::Mine, x, y, th);
        self.msg(
            &format!(
                "You buy a {} for {price} gold. The lads run it out onto the avenue by the gate, steam up. Tap it to climb aboard.",
                SPECS[model].name
            ),
            C_GOLD,
        );
        self.touch_ui();
        true
    }

    /// What the engine-master asks to bring the player's carriage out to the
    /// gate: to mend it, to fish it out, or to send for it.
    pub fn fetch_price(&self) -> Option<i64> {
        let o = self.pl.carriage?;
        if o.works > 0 {
            return Some(o.works);
        }
        Some(FETCH)
    }

    /// Have the player's carriage brought out to the gate.
    pub fn fetch_carriage(&mut self) {
        let Some(o) = self.pl.carriage else {
            return;
        };
        if self.pl.driving.is_some() {
            return;
        }
        let Some(price) = self.fetch_price() else {
            return;
        };
        if self.pl.gold < price {
            self.msg("Thou canst not afford that.", C_WARN);
            return;
        }
        self.pl.gold -= price;
        self.sfx_me(sfx::S_COIN);
        self.garage.cars.retain(|c| c.whose != Whose::Mine);
        let (x, y, th) = DELIVER;
        self.park_new(o.model, Whose::Mine, x, y, th);
        self.pl.carriage = Some(Owned {
            model: o.model,
            works: 0,
        });
        let line = if o.works == MEND {
            "The lads wheel it out mended, a new boiler in it and the paint touched up."
        } else if o.works > 0 {
            "The lads haul it out, drained and dried, and get the fire going again."
        } else {
            "A lad runs off for it, and brings it round to the gate."
        };
        self.msg(line, C_SYS);
        self.touch_ui();
    }

    // ------------------------------------------------------------ aboard

    /// The carriage drawn at screen point (sx, sy), if any.
    pub fn car_at(&self, sx: f32, sy: f32) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (k, c) in self.garage.cars.iter().enumerate() {
            if c.lost.is_some() {
                continue;
            }
            let (cx, cy) = self.scr_h(c.x, c.y, c.z);
            let cy = cy - 20.0 * self.zoom;
            let (dx, dy) = ((sx - cx).abs(), (sy - cy).abs());
            let (rw, rh) = (44.0 * self.zoom, 30.0 * self.zoom);
            if dx < rw && dy < rh {
                let d = dx / rw + dy / rh;
                if best.is_none_or(|b| d < b.1) {
                    best = Some((k, d));
                }
            }
        }
        best.map(|b| b.0)
    }

    /// Tapped a carriage: walk up to it and climb aboard.
    pub fn tap_car(&mut self, k: usize) {
        let (id, x, y) = {
            let c = &self.garage.cars[k];
            (c.id, c.x, c.y)
        };
        if self.pl.ghost {
            self.msg("Thy hand passes through the brass.", C_WARN);
            return;
        }
        self.cancel_activity();
        if self.ents[0].dist(x, y) <= 2.2 {
            self.board(id);
        } else if self.walk_to(x.round() as i32, y.round() as i32, 2) {
            self.pl.pending = Pending::Board(id);
        } else {
            self.msg("Thou canst not reach it.", C_WARN);
        }
    }

    /// Climb aboard carriage `id`.
    pub fn board(&mut self, id: u32) {
        let Some(k) = self.garage.find(id) else {
            return;
        };
        if self.pl.driving.is_some() || self.pl.ghost || self.pl.sailing {
            return;
        }
        if self.pl.riding {
            let w = self.steed_word();
            self.msg(&format!("Get down from thy {w} first."), C_WARN);
            return;
        }
        if self.pl.carry.is_some() {
            self.msg("Set down what thou carriest first.", C_WARN);
            return;
        }
        if self.ents[0].down_t > 0.0 {
            return;
        }
        let c = &self.garage.cars[k];
        if self.ents[0].dist(c.x, c.y) > 2.6 || c.lost.is_some() {
            self.msg("Thou art too far from it.", C_WARN);
            return;
        }
        let (whose, model) = (c.whose, c.model);
        self.pl.driving = Some(id);
        self.pl.blocking = false;
        self.pl.hidden = false;
        self.cancel_activity();
        self.ents[0].path.clear();
        self.garage.intent = Intent::default();
        let c = &mut self.garage.cars[k];
        c.asleep = false;
        c.idle = 0.0;
        let msg = match whose {
            Whose::Mine => format!("You climb up into thy {}.", SPECS[model].name),
            Whose::Course(_) => format!(
                "You climb up into the arsenal's {}. \"Bring her back in one piece,\" calls the engine-master.",
                SPECS[model].name
            ),
        };
        self.msg(&msg, C_SYS);
        if !self.garage.told {
            self.garage.told = true;
            self.msg(
                "Hold and drag where to go; tap the ground to drive there. Let go and she stops. At the keys: Up for steam, Down to brake and back, Left and Right to steer. JUMP blows the whistle; tap thyself or press E to get down.",
                C_SYS,
            );
        }
        self.sync_driver();
        self.touch_ui();
    }

    /// Get down from the carriage, if it is slow enough; true if down.
    pub fn alight_car(&mut self, force: bool) -> bool {
        let Some(id) = self.pl.driving else {
            return false;
        };
        let Some(k) = self.garage.find(id) else {
            self.pl.driving = None;
            return true;
        };
        let c = self.garage.cars[k].clone();
        if !force && (c.speed() > 1.2 || c.air) {
            self.msg("Slow her first! Let go and she stops.", C_WARN);
            return false;
        }
        self.pl.driving = None;
        self.garage.intent = Intent::default();
        // step down on the driver's side, or whichever side is open
        let s = c.spec();
        let mut spot = None;
        for (u, v) in [
            (0.0, -(s.hw + 0.6)),
            (0.0, s.hw + 0.6),
            (-(s.hl + 0.6), 0.0),
            (s.hl + 0.6, 0.0),
            (0.6, -(s.hw + 0.9)),
            (-0.6, s.hw + 0.9),
        ] {
            let (x, y) = c.point(u, v);
            let (tx, ty) = (x.round() as i32, y.round() as i32);
            if inb(tx, ty) && self.map.passable(tx, ty) && self.map.tile(tx, ty) != T_WATER {
                spot = Some((tx, ty));
                break;
            }
        }
        let (tx, ty) = spot.unwrap_or((c.x.round() as i32, c.y.round() as i32));
        let p = &mut self.ents[0];
        p.x = tx as f32;
        p.y = ty as f32;
        p.path.clear();
        p.anim.vz = self.map.surface(tx, ty);
        if !force {
            self.msg(&format!("You climb down from the {}.", s.name), C_SYS);
        }
        let c = &mut self.garage.cars[k];
        c.steer = 0.0;
        self.touch_ui();
        true
    }

    /// The player sits where the driver sits, faces where it faces.
    fn sync_driver(&mut self) {
        let Some(k) = self.pl.driving.and_then(|id| self.garage.find(id)) else {
            return;
        };
        let c = &self.garage.cars[k];
        let (x, y, z, th) = (c.x, c.y, c.z, c.th);
        let p = &mut self.ents[0];
        p.x = x;
        p.y = y;
        p.anim.vz = z;
        p.path.clear();
        p.running = false;
        // the facing, in the eight ways a figure is drawn
        p.dir8 = dir8_of(th.cos(), th.sin());
        p.anim.vdir = p.dir8;
    }

    /// The player's carriage, while they drive.
    pub fn driven(&self) -> Option<&Car> {
        let id = self.pl.driving?;
        self.garage.cars.iter().find(|c| c.id == id)
    }

    // ------------------------------------------------------------ the controls

    /// The driver's hands on the controls, from the pointer or the keys
    /// (called each frame in place of walking): a screen direction, and how
    /// far the pointer is from the carriage.
    pub fn drive_input(&mut self, dir: Option<(f32, f32)>, far: f32) {
        match dir {
            Some((sx, sy)) => {
                // screen direction to world: inverse iso
                let tx = sx / 64.0 + sy / 32.0;
                let ty = sy / 32.0 - sx / 64.0;
                let a = ty.atan2(tx);
                let thr = (far / (150.0 * self.zoom.max(0.3))).clamp(0.3, 1.0);
                self.garage.intent.want = Some((a, thr));
                self.garage.intent.goal = None;
                self.garage.intent.by_hand = true;
                self.garage.intent.pedals = None;
            }
            None => {
                if self.garage.intent.by_hand {
                    self.garage.intent.want = None;
                    self.garage.intent.by_hand = false;
                }
                self.garage.intent.pedals = None;
            }
        }
    }

    /// The keys held while driving, as pedals and wheel (called each frame
    /// in place of `drive_input`): `gas` +1 Up, -1 Down; `turn` -1 Left,
    /// +1 Right.
    pub fn drive_keys(&mut self, gas: f32, turn: f32) {
        let i = &mut self.garage.intent;
        i.pedals = Some((gas, turn));
        i.want = None;
        i.by_hand = false;
        if i.goal.take().is_some() {
            self.dest = None;
        }
    }

    /// Tapped while driving: on the carriage or the driver, get down; on
    /// the ground, drive there.
    pub fn tap_driving(&mut self, sx: f32, sy: f32) {
        let mine = self
            .pl
            .driving
            .and_then(|id| self.garage.find(id))
            .is_some_and(|k| self.car_at(sx, sy) == Some(k));
        if mine {
            self.alight_car(false);
            return;
        }
        let (wx, wy) = self.to_world_ground(sx, sy);
        self.garage.intent.goal = Some((wx, wy));
        self.garage.intent.want = None;
        self.garage.stuck = 0.0;
        self.dest = Some((wx.round() as i32, wy.round() as i32));
    }

    /// Blow the whistle.
    pub fn toot(&mut self) {
        if self.garage.toot_cd > 0.0 {
            return;
        }
        self.garage.toot_cd = 2.5;
        let (x, y) = (self.ents[0].x, self.ents[0].y);
        self.sfx(sfx::S_TOOT, x, y);
    }

    // ------------------------------------------------------------ each frame

    pub fn carriage_tick(&mut self, dt: f32) {
        if !self.garage.stocked {
            self.set_out_course();
        }
        self.garage.toot_cd = (self.garage.toot_cd - dt).max(0.0);
        for m in self.garage.marks.iter_mut() {
            m.t += dt;
        }
        self.garage.marks.retain(|m| m.t < 90.0);
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (ptx, pty) = self.ents[0].tile();
        let realm = self.map.realm(ptx, pty);
        // a driver dead, thrown or gone through a gate is out of it
        // (or carried off by a spell or a gate)
        if let Some(id) = self.pl.driving {
            let k = self.garage.find(id);
            let away = k.is_none_or(|k| {
                let c = &self.garage.cars[k];
                (c.x - px).abs() > 3.0 || (c.y - py).abs() > 3.0
            });
            if away || self.pl.ghost || realm != R_VELA {
                self.pl.driving = None;
                self.garage.intent = Intent::default();
            }
        }
        // the course set out again once the player has been away a while
        if self.garage.dirty {
            let (x0, y0, x1, _) = NORTH;
            let near = realm == R_VELA
                && ptx > x0 - 30
                && ptx < x1 + 30
                && pty > y0 - 30
                && pty < SOUTH.3 + 30;
            if near {
                self.garage.away = 0.0;
            } else {
                self.garage.away += dt;
                if self.garage.away > COURSE_AWAY {
                    self.set_out_course();
                }
            }
        }
        if self.garage.cars.is_empty() {
            return;
        }
        self.borrowed_tick(dt);
        let driving = self.pl.driving.and_then(|id| self.garage.find(id));
        let live: Vec<usize> = (0..self.garage.cars.len())
            .filter(|&k| {
                let c = &self.garage.cars[k];
                c.lost.is_none()
                    && (!c.asleep || Some(k) == driving)
                    && (c.x - px).abs() < AWAKE_R
                    && (c.y - py).abs() < AWAKE_R
                    && realm == R_VELA
            })
            .collect();
        if live.is_empty() {
            return;
        }
        // the driver's will, as steering and steam
        let control = driving.map(|k| self.control(k, dt));
        let n = ((dt / STEP).ceil() as usize).clamp(1, MAX_STEPS);
        let h = dt.min(STEP * MAX_STEPS as f32) / n as f32;
        for _ in 0..n {
            for &k in &live {
                let ctl = if Some(k) == driving {
                    control.unwrap_or((0.0, 0.0, 0.0))
                } else {
                    (0.0, 0.0, GENTLE)
                };
                self.car_step(k, h, ctl);
            }
        }
        for &k in &live {
            if self.garage.cars[k].lost.is_some() {
                continue;
            }
            self.car_frame(k, dt, Some(k) == driving);
        }
        if driving.is_some() {
            self.sync_driver();
        }
    }

    /// The arsenal's carriages go back to their stands once left alone; a
    /// wreck of the player's goes to the works.
    fn borrowed_tick(&mut self, dt: f32) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let driving = self.pl.driving;
        let stands = self.map.course.stands.clone();
        let mut back = vec![];
        for c in self.garage.cars.iter_mut() {
            if Some(c.id) == driving {
                c.idle = 0.0;
                continue;
            }
            if let Some(t) = c.lost.as_mut() {
                *t += dt;
                if *t > WRECK_T {
                    back.push(c.id);
                }
                continue;
            }
            if let Whose::Course(s) = c.whose {
                let (_, sx, sy, _) = stands[s];
                let off = (c.x - sx).hypot(c.y - sy) > 1.0;
                let far = (c.x - px).hypot(c.y - py) > 14.0;
                if off && far {
                    c.idle += dt;
                    if c.idle > BACK_T {
                        back.push(c.id);
                    }
                } else {
                    c.idle = 0.0;
                }
            }
        }
        for id in back {
            let Some(k) = self.garage.find(id) else {
                continue;
            };
            let c = self.garage.cars.remove(k);
            match c.whose {
                Whose::Course(s) => {
                    let (m, x, y, th) = stands[s];
                    self.park_new(m, c.whose, x, y, th);
                }
                Whose::Mine => {
                    // hauled off to the works, to wait there till paid for
                }
            }
        }
    }

    /// The driver's will for carriage `k`: steering (radians), steam (-1
    /// back .. 1 ahead), and the brake (0 off, ~0.45 gentle, 1 hard).
    fn control(&mut self, k: usize, dt: f32) -> (f32, f32, f32) {
        let c = &self.garage.cars[k];
        let s = c.spec();
        let v = c.along();
        let mut intent = self.garage.intent;
        // at the keys: pedals and wheel, from the driver's seat
        if let Some((gas, turn)) = intent.pedals {
            // less wheel the faster she goes, or she spins at the first touch
            let lock = s.steer / (1.0 + 0.11 * v.abs());
            let steer = turn.clamp(-1.0, 1.0) * lock;
            return if gas > 0.0 {
                if v < -0.4 {
                    // going back: Up is the brake first
                    (steer, 0.0, 1.0)
                } else {
                    (steer, gas.min(1.0), 0.0)
                }
            } else if gas < 0.0 {
                if v > 0.4 {
                    // going ahead: Down is the brake, hard
                    (steer, 0.0, 1.0)
                } else {
                    // stopped, or backing: back her
                    (steer, -0.7, 0.0)
                }
            } else {
                // no pedal: she coasts, the wheel still turning her
                (steer, 0.0, 0.0)
            };
        }
        // driving to a tapped point: make for it, slowing as it nears
        if let Some((gx, gy)) = intent.goal {
            let (dx, dy) = (gx - c.x, gy - c.y);
            let d = dx.hypot(dy);
            if d < 0.9 + c.speed() * 0.15 {
                self.garage.intent.goal = None;
                self.dest = None;
                return (0.0, 0.0, GENTLE);
            }
            if c.speed() < 0.2 {
                self.garage.stuck += dt;
                if self.garage.stuck > 2.5 {
                    self.garage.intent.goal = None;
                    self.dest = None;
                    return (0.0, 0.0, GENTLE);
                }
            } else {
                self.garage.stuck = 0.0;
            }
            let thr = (d / 6.0).clamp(0.35, 1.0);
            intent.want = Some((dy.atan2(dx), thr));
        }
        let Some((a, thr)) = intent.want else {
            // let go: the brake comes on gently
            return (0.0, 0.0, GENTLE);
        };
        let off = wrap(a - c.th);
        if off.abs() < 1.9 || v > 1.5 {
            if off.abs() > 2.3 && v > 0.4 {
                // pointing behind at speed: brake
                return (0.0, 0.0, GENTLE);
            }
            let steer = (off * 1.6).clamp(-s.steer, s.steer);
            // ease off into a sharp turn
            let k = 1.0 - (off.abs() / 1.9).min(1.0) * 0.5;
            (steer, thr * k, 0.0)
        } else {
            // behind, from a standstill: back that way, the wheels turned
            // the other way
            if v > 0.4 {
                return (0.0, 0.0, GENTLE);
            }
            let back = wrap(a + std::f32::consts::PI - c.th);
            let steer = (-back * 1.6).clamp(-s.steer, s.steer);
            (steer, -thr.min(0.7), 0.0)
        }
    }

    /// Move carriage `k` on by `h` seconds, under steering, steam and brake.
    fn car_step(&mut self, k: usize, h: f32, (steer, thr, brake): (f32, f32, f32)) {
        let mut c = self.garage.cars[k].clone();
        if c.lost.is_some() {
            return;
        }
        let s = *c.spec();
        // the front wheels turn towards where they are steered
        let rate = 2.6 * h;
        c.steer += (steer - c.steer).clamp(-rate, rate);
        let (fx, fy) = c.fwd();
        let (nx, ny) = (-fy, fx);
        let mut ax = 0.0f32;
        let mut ay = 0.0f32;
        let mut torque = 0.0f32;
        let (mu, roll) = self.car_grip(&s, c.x, c.y);
        c.skid = 0.0;
        if !c.air {
            let v = c.vx * fx + c.vy * fy;
            let m = s.mass;
            let l = s.fa + s.ra;
            // the weight on each axle
            let (nf, nr) = (m * G * s.ra / l, m * G * s.fa / l);
            // each axle grips sideways as far as the ground lets it
            let (sa, ca) = (c.th + c.steer).sin_cos();
            let (wfx, wfy) = (ca, sa);
            let (lfx, lfy) = (-wfy, wfx);
            let (fpx, fpy) = (c.x + fx * s.fa, c.y + fy * s.fa);
            let (rpx, rpy) = (c.x - fx * s.ra, c.y - fy * s.ra);
            let vf = c.vel_at(fpx, fpy);
            let vr = c.vel_at(rpx, rpy);
            let slip_f = vf.0 * lfx + vf.1 * lfy;
            let slip_r = vr.0 * nx + vr.1 * ny;
            // (what each axle would need to stop its slip in half a step,
            // as far as its grip goes: stiff, but never past stopping it)
            let cap_f = mu * nf;
            let cap_r = mu * nr;
            let need_f = -slip_f * (m * s.ra / l) / h * 0.5;
            let need_r = -slip_r * (m * s.fa / l) / h * 0.5;
            let ff = need_f.clamp(-cap_f, cap_f);
            let mut fr = need_r.clamp(-cap_r, cap_r);
            // the drive, on the back wheels: steam pulls hardest from a stand
            let mut drive = 0.0;
            if thr > 0.0 {
                let k = (1.0 - (v.max(0.0) / s.vmax).powi(s.fade)).max(0.0);
                drive = thr * s.accel * k * m;
            } else if thr < 0.0 {
                let k = (1.0 - (v.min(0.0).abs() / s.vrev).powi(2)).max(0.0);
                drive = thr * s.accel * 0.6 * k * m;
            }
            // wheelspin: what the ground will not take, it throws up
            let spare = (cap_r * cap_r - fr * fr).max(0.0).sqrt();
            if drive.abs() > spare {
                c.churn = c.churn.max((drive.abs() - spare) / m);
                drive = drive.signum() * spare;
            }
            // braking, rolling, the air
            let mut stop = roll * G * m + 0.004 * v * v * m;
            if brake > 0.0 {
                stop += brake * s.brake * m;
            }
            if thr == 0.0 && brake == 0.0 {
                stop += 0.5 * m;
            }
            let stop = stop.min(mu * m * G * 1.1);
            let along = drive - v.signum() * stop.min(v.abs() * m / h * 0.9);
            // sideways slip past the grip is a slide
            if (need_r.abs() > cap_r || need_f.abs() > cap_f)
                && slip_r.abs().max(slip_f.abs()) > 0.3
            {
                c.skid = slip_r.abs().max(slip_f.abs());
            }
            if brake > 0.0 && v.abs() > 2.0 && stop >= mu * m * G {
                c.skid = c.skid.max(v.abs() * 0.5);
            }
            fr = fr.clamp(-cap_r, cap_r);
            let fsum = (
                lfx * ff + nx * fr + fx * along,
                lfy * ff + ny * fr + fy * along,
            );
            ax += fsum.0 / m;
            ay += fsum.1 / m;
            // turning: the front's sideways push about the middle, and the back's
            torque += s.fa * (fx * (lfy * ff) - fy * (lfx * ff));
            torque += -s.ra * (fx * (ny * fr) - fy * (nx * fr));
            // the slope of the ground pulls it down
            let d = 0.18;
            let gx = (self.car_ground(c.x + d, c.y) - self.car_ground(c.x - d, c.y)) / (2.0 * d);
            let gy = (self.car_ground(c.x, c.y + d) - self.car_ground(c.x, c.y - d)) / (2.0 * d);
            let gs = (gx * gx + gy * gy).sqrt();
            if gs < 2.0 {
                ax -= G * gx / (1.0 + gs * gs);
                ay -= G * gy / (1.0 + gs * gs);
            }
            // resting: it does not creep
            if brake > 0.0 && thr == 0.0 && c.speed() < 0.25 && c.w.abs() < 0.3 && gs < 0.15 {
                c.vx *= 0.8;
                c.vy *= 0.8;
                c.w *= 0.8;
            }
            let inertia = c.inertia();
            c.w += torque / inertia * h;
            // a little damping of the spin
            c.w *= 1.0 - (1.5 * h).min(0.5);
        }
        c.vx += ax * h;
        c.vy += ay * h;
        let sp = c.speed();
        if sp > 30.0 {
            c.vx *= 30.0 / sp;
            c.vy *= 30.0 / sp;
        }
        c.x += c.vx * h;
        c.y += c.vy * h;
        c.th = wrap(c.th + c.w * h);
        c.roll += c.along() * h / 0.55;
        // up and down: on the ground it follows it (and leaves it where the
        // ground drops away faster than it falls); in the air it falls
        let g = self.car_ground(c.x, c.y);
        if c.air {
            c.vz -= G * h;
            c.z += c.vz * h;
            if c.z <= g {
                let hit = -c.vz;
                c.z = g;
                c.air = false;
                if self.car_wet(c.x, c.y) {
                    c.vz = 0.0;
                } else {
                    self.garage.cars[k] = c;
                    self.landed(k, hit);
                    c = self.garage.cars[k].clone();
                    if c.lost.is_some() {
                        return;
                    }
                }
            }
        } else {
            let fall = c.z - g;
            if fall > 0.06 + 0.02 * c.speed() {
                // off the edge
                c.air = true;
            } else {
                let rise = (g - c.z) / h;
                c.vz = c.vz * 0.6 + rise * 0.4;
                c.z = g;
            }
        }
        // its nose and its lean, from the ground under its ends and sides
        if !c.air {
            let (f, b) = (c.point(s.fa, 0.0), c.point(-s.ra, 0.0));
            let p = (self.car_ground(f.0, f.1) - self.car_ground(b.0, b.1)) / (s.fa + s.ra);
            c.pitch += (p.atan() - c.pitch) * (h * 12.0).min(1.0);
            let (l, r) = (c.point(0.0, -s.hw), c.point(0.0, s.hw));
            let q = (self.car_ground(r.0, r.1) - self.car_ground(l.0, l.1)) / (2.0 * s.hw);
            c.lean += (q.atan() - c.lean) * (h * 12.0).min(1.0);
        } else {
            let p = (c.vz / c.speed().max(1.0)).atan() * 0.6;
            c.pitch += (p - c.pitch) * (h * 3.0).min(1.0);
            c.lean *= 1.0 - h;
        }
        self.garage.cars[k] = c;
        self.car_walls(k);
        self.car_posts(k);
        self.car_cars(k);
        // into the water
        let c = &self.garage.cars[k];
        if self.car_wet(c.x, c.y)
            && c.z < self.map.surface(c.x.round() as i32, c.y.round() as i32) - 0.3
        {
            self.car_sinks(k);
        }
    }

    /// Carriage `k` comes down from the air at `hit` levels a second.
    fn landed(&mut self, k: usize, hit: f32) {
        let (x, y, driven) = {
            let c = &self.garage.cars[k];
            (c.x, c.y, Some(c.id) == self.pl.driving)
        };
        if hit > 2.2 {
            self.sfx(sfx::S_THUD, x, y);
            self.land_puff(x, y, hit);
        }
        if hit > 4.0 {
            let c = &mut self.garage.cars[k];
            c.vz = hit * 0.22;
            c.air = true;
            c.z += 0.01;
            let dmg = (hit - 5.0).max(0.0) * 8.0;
            if driven {
                self.shake = self.shake.max((hit / 10.0).min(0.6));
            }
            self.car_hurt(k, dmg, "comes down hard");
        } else {
            self.garage.cars[k].vz = 0.0;
        }
    }

    /// Dust thrown up where a carriage lands.
    fn land_puff(&mut self, x: f32, y: f32, hit: f32) {
        let z = self.car_ground(x, y);
        let n = (hit * 2.0) as usize;
        for _ in 0..n.min(14) {
            let a = self.garage.rnd() * std::f32::consts::TAU;
            let s = 1.0 + self.garage.rnd() * 2.0;
            self.blast.bits.push(blast::Bit {
                p: [x + a.cos() * 0.8, y + a.sin() * 0.8, z + 0.1],
                v: [a.cos() * s, a.sin() * s, 0.6 + self.garage.rnd()],
                t: 0.0,
                life: 1.2,
                k: blast::BIT_DUST,
                col: 0xa89878ff,
                s: 0.2,
            });
        }
    }

    /// Carriage `k` against the walls, posts and loose things about it.
    fn car_walls(&mut self, k: usize) {
        let c = self.garage.cars[k].clone();
        let s = *c.spec();
        let z = c.z;
        // what it strikes: the corners, the middles of its sides and ends,
        // and between
        let pts = [
            (s.hl, -s.hw),
            (s.hl, s.hw),
            (-s.hl, -s.hw),
            (-s.hl, s.hw),
            (s.hl, 0.0),
            (-s.hl, 0.0),
            (0.0, -s.hw),
            (0.0, s.hw),
            (s.hl * 0.5, -s.hw),
            (s.hl * 0.5, s.hw),
            (-s.hl * 0.5, -s.hw),
            (-s.hl * 0.5, s.hw),
        ];
        for (u, v) in pts {
            let c = &self.garage.cars[k];
            let (qx, qy) = c.point(u, v);
            let (tx, ty) = (qx.round() as i32, qy.round() as i32);
            let b = self.car_block(tx, ty, z, c.model);
            match b {
                Block::Open => {}
                Block::Wall(top) | Block::Loose(top) if top <= z + 0.05 => {}
                // (trunks are struck below, whole)
                Block::Post(_) => {}
                Block::Wall(_) | Block::Loose(_) => {
                    // out of the square by its nearest open side
                    let (dx, dy) = (qx - tx as f32, qy - ty as f32);
                    let mut best: Option<((f32, f32), f32)> = None;
                    for (n, d) in [
                        ((1.0f32, 0.0f32), 0.5 - dx),
                        ((-1.0, 0.0), 0.5 + dx),
                        ((0.0, 1.0), 0.5 - dy),
                        ((0.0, -1.0), 0.5 + dy),
                    ] {
                        let (ox, oy) = (tx + n.0 as i32, ty + n.1 as i32);
                        let open = matches!(
                            self.car_block(ox, oy, z, c.model),
                            Block::Open | Block::Post(_)
                        );
                        let d = if open { d } else { d + 2.0 };
                        if best.is_none_or(|bb| d < bb.1) {
                            best = Some((n, d));
                        }
                    }
                    if let Some((n, d)) = best {
                        let d = if d > 2.0 { d - 2.0 } else { d };
                        let loose = matches!(b, Block::Loose(_)).then_some((tx, ty));
                        self.car_hit(k, qx, qy, n, d + 0.001, loose);
                    }
                }
            }
        }
    }

    /// Carriage `k` against the other carriages: where a corner or side of
    /// it is into another, the two are pushed apart and knock each other
    /// on, by their weights.
    fn car_cars(&mut self, k: usize) {
        let n = self.garage.cars.len();
        for j in 0..n {
            if j == k || self.garage.cars[j].lost.is_some() {
                continue;
            }
            let (a, b) = (&self.garage.cars[k], &self.garage.cars[j]);
            if (a.x - b.x).abs() > 4.0 || (a.y - b.y).abs() > 4.0 || (a.z - b.z).abs() > 1.4 {
                continue;
            }
            let (sa, sb) = (*a.spec(), *b.spec());
            let pts = [
                (sa.hl, -sa.hw),
                (sa.hl, sa.hw),
                (-sa.hl, -sa.hw),
                (-sa.hl, sa.hw),
                (sa.hl, 0.0),
                (-sa.hl, 0.0),
                (0.0, -sa.hw),
                (0.0, sa.hw),
            ];
            for (u, v) in pts {
                let (a, b) = (&self.garage.cars[k], &self.garage.cars[j]);
                let (qx, qy) = a.point(u, v);
                let (bu, bv) = b.local(qx, qy);
                let (pu, pv) = (sb.hl - bu.abs(), sb.hw - bv.abs());
                if pu <= 0.0 || pv <= 0.0 {
                    continue;
                }
                let (fx, fy) = b.fwd();
                let (nrm, d) = if pu < pv {
                    let sg = bu.signum();
                    ((fx * sg, fy * sg), pu)
                } else {
                    let sg = bv.signum();
                    ((-fy * sg, fx * sg), pv)
                };
                // apart, by their weights
                let (ma, mb) = (sa.mass, sb.mass);
                let ka = mb / (ma + mb);
                {
                    let a = &mut self.garage.cars[k];
                    a.x += nrm.0 * d * ka;
                    a.y += nrm.1 * d * ka;
                }
                {
                    let b = &mut self.garage.cars[j];
                    b.x -= nrm.0 * d * (1.0 - ka);
                    b.y -= nrm.1 * d * (1.0 - ka);
                }
                let (a, b) = (&self.garage.cars[k], &self.garage.cars[j]);
                let va = a.vel_at(qx, qy);
                let vb = b.vel_at(qx, qy);
                let vn = (va.0 - vb.0) * nrm.0 + (va.1 - vb.1) * nrm.1;
                if vn >= 0.0 {
                    continue;
                }
                let (rax, ray) = (qx - a.x, qy - a.y);
                let (rbx, rby) = (qx - b.x, qy - b.y);
                let (rna, rnb) = (rax * nrm.1 - ray * nrm.0, rbx * nrm.1 - rby * nrm.0);
                let im = 1.0 / ma + 1.0 / mb + rna * rna / a.inertia() + rnb * rnb / b.inertia();
                let jn = -(1.25) * vn / im;
                self.garage.cars[k].impulse(qx, qy, (nrm.0 * jn, nrm.1 * jn));
                self.garage.cars[j].impulse(qx, qy, (-nrm.0 * jn, -nrm.1 * jn));
                let hit = -vn;
                if hit > 1.6 {
                    self.sfx(if hit > 4.0 { sfx::S_CLANG } else { sfx::S_THUD }, qx, qy);
                }
                if hit > 3.2 {
                    let dmg = (hit - 3.2).powf(1.4) * 3.0;
                    self.car_hurt(k, dmg * (mb / (ma + mb)) * 2.0, "strikes another");
                    if self.garage.cars.get(j).is_some_and(|c| c.lost.is_none()) {
                        self.car_hurt(j, dmg * (ma / (ma + mb)) * 2.0, "is struck");
                    }
                }
                if self
                    .garage
                    .cars
                    .get(j)
                    .is_none_or(|c| c.whose != Whose::Mine)
                {
                    self.garage.dirty = true;
                }
                if k >= self.garage.cars.len() || self.garage.cars[k].lost.is_some() {
                    return;
                }
                break;
            }
            if k >= self.garage.cars.len() {
                return;
            }
        }
    }

    /// Carriage `k` against the trunks of the trees and the posts about it,
    /// each a ring at its tile's middle, struck by the whole of its side.
    fn car_posts(&mut self, k: usize) {
        let c = self.garage.cars[k].clone();
        let s = *c.spec();
        let reach = s.hl + 1.0;
        let (x0, x1) = ((c.x - reach).floor() as i32, (c.x + reach).ceil() as i32);
        let (y0, y1) = ((c.y - reach).floor() as i32, (c.y + reach).ceil() as i32);
        let r = 0.24;
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let Block::Post(top) = self.car_block(tx, ty, c.z, c.model) else {
                    continue;
                };
                if top <= c.z {
                    continue;
                }
                let c = &self.garage.cars[k];
                let (px, py) = (tx as f32, ty as f32);
                let (u, v) = c.local(px, py);
                let (cu, cv) = (u.clamp(-s.hl, s.hl), v.clamp(-s.hw, s.hw));
                let (du, dv) = (u - cu, v - cv);
                let d = du.hypot(dv);
                let (q, n, depth) = if d > 1e-4 {
                    if d >= r {
                        continue;
                    }
                    // the nearest point of its side, pushed away from the trunk
                    let q = c.point(cu, cv);
                    let (nx, ny) = (q.0 - px, q.1 - py);
                    let l = nx.hypot(ny).max(1e-4);
                    (q, (nx / l, ny / l), r - d)
                } else {
                    // the trunk inside it: out the nearest way
                    let (pu, pv) = (s.hl - u.abs(), s.hw - v.abs());
                    let (fx, fy) = c.fwd();
                    if pu < pv {
                        let sg = -u.signum();
                        (c.point(u.signum() * s.hl, v), (fx * sg, fy * sg), pu + r)
                    } else {
                        let sg = -v.signum();
                        (c.point(u, v.signum() * s.hw), (-fy * sg, fx * sg), pv + r)
                    }
                };
                self.car_hit(k, q.0, q.1, n, depth, None);
            }
        }
    }

    /// Carriage `k`'s point (qx, qy) is `d` into something, `n` the way out:
    /// it is put out and glances off. A loose thing struck hard enough is
    /// torn away instead.
    fn car_hit(
        &mut self,
        k: usize,
        qx: f32,
        qy: f32,
        n: (f32, f32),
        d: f32,
        loose: Option<(i32, i32)>,
    ) {
        let c = &self.garage.cars[k];
        let s = *c.spec();
        let (vx, vy) = c.vel_at(qx, qy);
        let vn = vx * n.0 + vy * n.1;
        let hit = -vn;
        if let Some((tx, ty)) = loose {
            if hit > s.tear {
                // through it: it flies, the carriage hardly checked
                let push = [vx * 0.9, vy * 0.9, 2.0 + hit * 0.35];
                self.tear(tx, ty, push);
                self.sfx(sfx::S_THUD, qx, qy);
                let keep = if s.mass > 2000.0 { 0.96 } else { 0.86 };
                let c = &mut self.garage.cars[k];
                c.vx *= keep;
                c.vy *= keep;
                c.asleep = false;
                if c.whose != Whose::Mine && self.map.in_course(tx, ty) {
                    self.garage.dirty = true;
                }
                return;
            }
        }
        {
            let c = &mut self.garage.cars[k];
            c.x += n.0 * d;
            c.y += n.1 * d;
        }
        if vn >= 0.0 {
            return;
        }
        let c = &self.garage.cars[k];
        let (rx, ry) = (qx - c.x, qy - c.y);
        let rn = rx * n.1 - ry * n.0;
        let im = 1.0 / s.mass + rn * rn / c.inertia();
        let e = if hit > 3.0 { 0.28 } else { 0.12 };
        let j = -(1.0 + e) * vn / im;
        // and it scrapes along
        let (tx_, ty_) = (-n.1, n.0);
        let vt = vx * tx_ + vy * ty_;
        let rt = rx * ty_ - ry * tx_;
        let jt = (-vt / (1.0 / s.mass + rt * rt / c.inertia())).clamp(-0.4 * j, 0.4 * j);
        self.garage.cars[k].impulse(qx, qy, (n.0 * j + tx_ * jt, n.1 * j + ty_ * jt));
        if hit > 1.6 {
            self.sfx(if hit > 4.0 { sfx::S_CLANG } else { sfx::S_THUD }, qx, qy);
            let driven = Some(self.garage.cars[k].id) == self.pl.driving;
            if driven && hit > 2.5 {
                self.shake = self.shake.max((hit / 14.0).min(0.5));
            }
        }
        if hit > 3.2 {
            let dmg = (hit - 3.2).powf(1.4) * 4.0 * (700.0 / s.mass).sqrt();
            self.car_hurt(k, dmg, "strikes hard");
            // and whoever drives is thrown about
            if Some(self.garage.cars.get(k).map(|c| c.id).unwrap_or(0)) == self.pl.driving
                && hit > 6.0
                && !self.pl.ghost
            {
                let dmg = ((hit - 6.0) * 3.0) as i32;
                if dmg > 0 {
                    self.msg("You are thrown against the dash!", C_WARN);
                    self.damage(0, dmg, false);
                }
            }
        }
    }

    /// Carriage `k` takes `dmg` of knocking about; past what it can take,
    /// its boiler bursts.
    fn car_hurt(&mut self, k: usize, dmg: f32, _how: &str) {
        let Some(c) = self.garage.cars.get_mut(k) else {
            return;
        };
        c.hp -= dmg;
        let (x, y, z, hp, id, max) = (c.x, c.y, c.z, c.hp, c.id, c.spec().hp);
        let driven = Some(id) == self.pl.driving;
        if hp <= 0.0 {
            self.boiler_bursts(k);
            return;
        }
        if driven && dmg > 4.0 {
            let w = if hp < max * 0.3 {
                Some("The boiler groans. Another knock like that and she goes.")
            } else if hp < max * 0.6 && hp + dmg >= max * 0.6 {
                Some("Steam hisses from a sprung seam.")
            } else {
                None
            };
            if let Some(w) = w {
                self.msg(w, C_WARN);
            }
        }
        let _ = (x, y, z);
    }

    /// The boiler of carriage `k` bursts: a blast, the driver thrown, the
    /// carriage a wreck.
    fn boiler_bursts(&mut self, k: usize) {
        let c = self.garage.cars[k].clone();
        let driven = Some(c.id) == self.pl.driving;
        if driven {
            self.alight_car(true);
        }
        self.garage.cars[k].lost = Some(0.0);
        self.garage.cars[k].hp = 0.0;
        let p = [c.x, c.y, c.z + 1.0];
        self.msg("The boiler bursts!", C_WARN);
        self.boom(p, 0.75, true, true);
        // wreckage: the canopy's timbers, the wheels, the boiler's plates
        for j in 0..7 {
            let a = j as f32 * 0.9 + self.garage.rnd();
            let kind = if j < 4 { BK::Stave } else { BK::Log };
            let mut b = Body::new(
                0,
                kind,
                [c.x + a.cos() * 0.4, c.y + a.sin() * 0.4, c.z + 1.0],
            );
            b.col = match j % 3 {
                0 => 0x7a1c24ff,
                1 => 0x24242aff,
                _ => 0xc89a3cff,
            };
            b = b.lying([a.cos(), a.sin(), 0.4]);
            b.knock([a.cos() * 5.0, a.sin() * 5.0, 5.0], [4.0, -3.0, 6.0]);
            b.yard = true;
            self.blast.add_body(b);
        }
        if let Whose::Mine = c.whose {
            self.pl.carriage = Some(Owned {
                model: c.model,
                works: MEND,
            });
            self.msg(
                &format!(
                    "Thy {} is a wreck. The engine-master's lads will haul it to the works; he will mend it, for {MEND} gold.",
                    c.spec().name
                ),
                C_SYS,
            );
        } else {
            self.garage.dirty = true;
        }
    }

    /// Carriage `k` goes into the water and sinks.
    fn car_sinks(&mut self, k: usize) {
        let c = self.garage.cars[k].clone();
        let driven = Some(c.id) == self.pl.driving;
        self.sfx(sfx::S_SPLASH, c.x, c.y);
        self.sfx(sfx::S_FUSE, c.x, c.y);
        for _ in 0..16 {
            let a = self.garage.rnd() * std::f32::consts::TAU;
            let s = 1.5 + self.garage.rnd() * 3.0;
            self.blast.bits.push(blast::Bit {
                p: [
                    c.x,
                    c.y,
                    self.map.surface(c.x.round() as i32, c.y.round() as i32),
                ],
                v: [a.cos() * s, a.sin() * s, 3.0 + self.garage.rnd() * 3.0],
                t: 0.0,
                life: 1.0,
                k: blast::BIT_DROP,
                col: 0xd8e8f4ff,
                s: 0.06,
            });
        }
        for _ in 0..6 {
            self.blast.bits.push(blast::Bit {
                p: [c.x, c.y, c.z + 1.0],
                v: [0.0, 0.0, 1.2],
                t: 0.0,
                life: 2.5,
                k: blast::BIT_SMOKE,
                col: 0xe8ecf0ff,
                s: 0.5,
            });
        }
        if driven {
            // out, and onto the quay, wet through
            self.alight_car(true);
            let (px, py) = (c.x.round() as i32, c.y.round() as i32);
            if let Some((x, y)) = self.map.nearest_open(px, py, 5) {
                self.ents[0].x = x as f32;
                self.ents[0].y = y as f32;
                self.ents[0].anim.vz = self.map.surface(x, y);
            }
            self.msg(
                "She goes under in a cloud of steam. You scramble out onto the quay, wet through.",
                C_WARN,
            );
        }
        match c.whose {
            Whose::Mine => {
                self.pl.carriage = Some(Owned {
                    model: c.model,
                    works: FISH,
                });
                self.msg(
                    &format!(
                        "The engine-master will have it fished out and dried for {FISH} gold."
                    ),
                    C_SYS,
                );
            }
            Whose::Course(_) => {
                self.garage.dirty = true;
            }
        }
        // (gone from the world, though it waits out the tick where it was:
        // `borrowed_tick` takes it away)
        self.garage.cars[k].lost = Some(0.0);
    }

    /// Once a frame for carriage `k`: the bodies and folk it runs into, its
    /// smoke and beat, its skid marks, and the folk ahead warned off.
    fn car_frame(&mut self, k: usize, dt: f32, driven: bool) {
        self.car_bodies(k);
        self.car_folk(k, driven);
        if self.garage.cars.get(k).is_none_or(|c| c.lost.is_some()) {
            return;
        }
        let c = &mut self.garage.cars[k];
        let sp = c.speed();
        let s = *c.spec();
        // steam up while driven, the beat of the engine with the wheels
        let want = if driven { 1.0 } else { 0.0 };
        c.steam += (want - c.steam) * (dt * 0.6).min(1.0);
        let before = c.beat;
        // (four beats to a turn of the driving wheels: about one a tile)
        c.beat += c.along().abs() * dt * if c.model == TRACTION { 1.3 } else { 0.9 };
        let chuff = driven && before.floor() != c.beat.floor();
        let (x, y) = (c.x, c.y);
        // at rest: asleep, once it has stood a moment (one driven never sleeps)
        if !driven && sp < 0.05 && c.w.abs() < 0.05 && !c.air {
            c.asleep = true;
            c.vx = 0.0;
            c.vy = 0.0;
            c.w = 0.0;
        }
        if c.whose != Whose::Mine && sp > 0.3 {
            self.garage.dirty = true;
        }
        let (skid, churn) = (c.skid, c.churn);
        c.churn = (c.churn - dt * 3.0).max(0.0);
        if chuff {
            self.sfx(sfx::S_CHUFF, x, y);
        }
        // smoke from the chimney: a puff each beat, and a thread at rest
        let roll = self.garage.rnd();
        let jit = self.garage.rnd();
        let c = &self.garage.cars[k];
        let idle = c.steam > 0.2 && roll < dt * 2.5;
        if (chuff || idle) && c.steam > 0.1 {
            let (u, up) = crate::bake::carriage::chimney_top(c.model);
            let (cx, cy) = c.point(u, 0.0);
            let (vx, vy, z) = (
                c.vx,
                c.vy,
                c.z + up * crate::bake::K * 0.8 / crate::bake::ASPECT / crate::render::LH,
            );
            let big = if chuff { 0.22 } else { 0.14 };
            let grey = if c.model == TRACTION {
                0x3a3a3eff
            } else {
                0x6a686aff
            };
            self.blast.bits.push(blast::Bit {
                p: [cx, cy, z],
                v: [vx * 0.4, vy * 0.4, 1.6 + jit * 0.6],
                t: 0.0,
                life: if chuff { 2.0 } else { 1.4 },
                k: blast::BIT_SMOKE,
                col: grey,
                s: big,
            });
        }
        // the marks the wheels leave sliding, or in soft ground
        let (tx, ty) = (x.round() as i32, y.round() as i32);
        let soft = matches!(self.map.tile(tx, ty), T_SAND | T_DIRT | T_GRASS)
            || (self.map.in_course(tx, ty) && self.map.course_surf(tx, ty) == SURF_MUD);
        let c = self.garage.cars[k].clone();
        if !c.air && (skid > 1.0 || (soft && sp > 0.5) || churn > 0.5) {
            for side in [-1.0f32, 1.0] {
                let (u, v) = (-s.ra, side * (s.hw - 0.12));
                let (bx, by) = c.point(u, v);
                let (ax, ay) = (bx - c.vx * dt, by - c.vy * dt);
                self.garage.marks.push(Mark {
                    a: (ax, ay),
                    b: (bx, by),
                    k: if soft {
                        0.5
                    } else {
                        (skid / 4.0).clamp(0.25, 0.8)
                    },
                    t: 0.0,
                    rut: soft,
                });
            }
            if self.garage.marks.len() > 900 {
                self.garage.marks.drain(..100);
            }
            // a spray of what is under the wheels
            if (churn > 0.5 || (soft && skid > 1.0)) && self.garage.rnd() < 0.6 {
                let (bx, by) = c.point(-s.ra, 0.0);
                let a = c.th + std::f32::consts::PI + (self.garage.rnd() - 0.5) * 1.2;
                let col = match self.map.tile(tx, ty) {
                    T_SAND => 0xd8c08aff,
                    T_GRASS => 0x4a6a2aff,
                    _ => 0x4a3a28ff,
                };
                self.blast.bits.push(blast::Bit {
                    p: [bx, by, c.z + 0.2],
                    v: [a.cos() * 3.0, a.sin() * 3.0, 2.0 + self.garage.rnd() * 2.0],
                    t: 0.0,
                    life: 0.8,
                    k: blast::BIT_DUST,
                    col,
                    s: 0.08,
                });
            }
        }
    }

    /// Carriage `k` against the loose bodies about it: it shoves them aside
    /// and flings them, harder the faster it comes.
    fn car_bodies(&mut self, k: usize) {
        if self.blast.bodies.is_empty() {
            return;
        }
        let c = self.garage.cars[k].clone();
        let s = *c.spec();
        let mut hits: Vec<(usize, f32)> = vec![];
        for (bi, b) in self.blast.bodies.iter_mut().enumerate() {
            if b.gone || b.held {
                continue;
            }
            let (dx, dy) = (b.p[0] - c.x, b.p[1] - c.y);
            if dx.abs() > 3.0 || dy.abs() > 3.0 {
                continue;
            }
            let zb = b.p[2] - c.z;
            if !(-0.3..TALL).contains(&zb) {
                continue;
            }
            let r = b.radius();
            let (u, v) = c.local(b.p[0], b.p[1]);
            let (pu, pv) = (s.hl + r - u.abs(), s.hw + r - v.abs());
            if pu <= 0.0 || pv <= 0.0 {
                continue;
            }
            let (fx, fy) = c.fwd();
            let n = if pu < pv {
                let sg = u.signum();
                (fx * sg, fy * sg)
            } else {
                let sg = v.signum();
                (-fy * sg, fx * sg)
            };
            let depth = pu.min(pv);
            let (vx, vy) = c.vel_at(b.p[0], b.p[1]);
            let rel = (vx - b.v[0]) * n.0 + (vy - b.v[1]) * n.1;
            b.p[0] += n.0 * depth;
            b.p[1] += n.1 * depth;
            if rel > 0.3 {
                let up = if rel > 1.5 { rel * 0.35 + 0.6 } else { 0.0 };
                let kick = [
                    n.0 * rel * 1.15 + vx * 0.25 - b.v[0] * 0.2,
                    n.1 * rel * 1.15 + vy * 0.25 - b.v[1] * 0.2,
                    up,
                ];
                b.knock(kick, [rel * 1.5, -rel, rel * 2.0]);
                hits.push((bi, rel));
            } else {
                b.asleep = false;
                b.still = 0.0;
            }
        }
        for (bi, rel) in hits {
            let (kind, mass, p, byp) = {
                let b = &self.blast.bodies[bi];
                (b.k, b.mass, b.p, b.by_player)
            };
            if self.blast.bodies[bi].course {
                self.garage.dirty = true;
            }
            if self.blast.bodies[bi].yard {
                self.blast.dirty = true;
            }
            // the carriage feels it, a little
            {
                let c = &mut self.garage.cars[k];
                let keep = 1.0 - (mass / (mass + s.mass)) * 0.8;
                c.vx *= keep;
                c.vy *= keep;
            }
            match kind {
                BK::Powder if rel > 2.5 => {
                    self.blast.bodies[bi].gone = true;
                    self.boom(p, blast::POW_KEG, byp || self.pl.driving.is_some(), true);
                    return;
                }
                BK::Bottle | BK::Flask if rel > 2.0 => {
                    self.shatter(bi);
                }
                BK::Keg if rel > 5.5 => {
                    self.burst_keg(bi);
                }
                _ => {
                    if rel > 1.5 {
                        self.sfx(sfx::S_THUD, p[0], p[1]);
                    }
                }
            }
        }
    }

    /// Carriage `k` and the folk and beasts about it: those ahead step
    /// aside (the driver blows the whistle at them); those it runs into
    /// are knocked flying.
    fn car_folk(&mut self, k: usize, driven: bool) {
        let c = self.garage.cars[k].clone();
        let s = *c.spec();
        let sp = c.speed();
        let v = c.along();
        let mut warn = false;
        let mut hits: Vec<(usize, f32, (f32, f32))> = vec![];
        let mut aside: Vec<(usize, (i32, i32))> = vec![];
        for (i, e) in self.ents.iter().enumerate().skip(1) {
            if e.dead || e.fl != 0 {
                continue;
            }
            if (e.x - c.x).abs() > 8.0 || (e.y - c.y).abs() > 8.0 {
                continue;
            }
            if self.flight(e.id).is_some() {
                continue;
            }
            let (u, w) = c.local(e.x, e.y);
            let r = 0.3;
            if u.abs() < s.hl + r && w.abs() < s.hw + r {
                let (vx, vy) = c.vel_at(e.x, e.y);
                let rel = vx.hypot(vy);
                if rel > 1.2 {
                    let away = if u.abs() > s.hl * 0.6 {
                        (vx, vy)
                    } else {
                        let (fx, fy) = c.fwd();
                        let sg = w.signum();
                        (-fy * sg + vx * 0.3, fx * sg + vy * 0.3)
                    };
                    hits.push((i, rel, away));
                }
                continue;
            }
            // in its way ahead (or behind, backing): out of it
            let ahead = if v >= 0.0 { u } else { -u };
            let reach = 2.5 + sp * 1.1;
            if sp > 0.8 && ahead > 0.0 && ahead < reach && w.abs() < s.hw + 0.9 {
                if matches!(e.k, EK::Npc(_)) || e.mon().is_some_and(|m| m.domestic) {
                    if e.down_t <= 0.0 && e.path.len() <= 1 {
                        let (fx, fy) = c.fwd();
                        let sg = if w >= 0.0 { 1.0 } else { -1.0 };
                        let (nx, ny) = (-fy * sg, fx * sg);
                        let to = (
                            (e.x + nx * 2.0).round() as i32,
                            (e.y + ny * 2.0).round() as i32,
                        );
                        aside.push((i, to));
                    }
                    warn = true;
                }
            }
        }
        for (i, to) in aside {
            let (ex, ey) = self.ents[i].tile();
            let p = if self.map.passable(to.0, to.1) {
                self.map.find_path(ex, ey, to.0, to.1, 0)
            } else {
                None
            };
            if let Some(p) = p.filter(|p| p.len() <= 4) {
                self.ents[i].path = p;
                if let EK::Npc(_) = self.ents[i].k {
                    if self.garage.rnd() < 0.08 {
                        let line = *self.rng.pick(&[
                            "Mind the road!",
                            "Whoa!",
                            "Smoke and brass, the lot of them!",
                            "Look where thou'rt going!",
                        ]);
                        self.ents[i].talk(line, 0xffffffff);
                    }
                }
            }
        }
        if warn && driven {
            self.toot();
        }
        for (i, rel, away) in hits {
            let byp = driven;
            let dmg = ((rel - 1.0) * s.mass / 120.0).clamp(0.0, 60.0) as i32;
            match self.ents[i].k {
                EK::Npc(_) => {
                    self.fling(i, away, 0.8 + rel * 0.35, 0.4 + rel * 0.12);
                    self.struck(i, 0, true, byp, "");
                    let line =
                        *self
                            .rng
                            .pick(&["Aaagh!", "Madman!", "My leg!", "Smoke and brass!"]);
                    self.ents[i].talk(line, 0xffffffff);
                    if driven {
                        self.karma_hit(2);
                    }
                }
                _ => {
                    self.struck(i, dmg.max(1), rel > 2.5, byp, "run down");
                    if rel > 2.5 {
                        self.fling(i, away, 0.6 + rel * 0.3, 0.3 + rel * 0.1);
                    }
                }
            }
            // the carriage checked by it
            let c = &mut self.garage.cars[k];
            let keep = if s.mass > 2000.0 { 0.97 } else { 0.85 };
            c.vx *= keep;
            c.vy *= keep;
            let (x, y) = (c.x, c.y);
            self.sfx(sfx::S_HIT, x, y);
        }
    }

    /// A small loss of karma for running townsfolk down.
    fn karma_hit(&mut self, n: i32) {
        self.pl.karma -= n;
    }

    /// A carriage of the player's own or the arsenal's, for the console:
    /// set down beside the player.
    pub fn spawn_car(&mut self, model: usize) -> Option<u32> {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (tx, ty) = self
            .map
            .nearest_open(px.round() as i32 + 2, py.round() as i32, 4)?;
        if self.pl.carriage.is_none() {
            self.pl.carriage = Some(Owned { model, works: 0 });
        } else if self.my_car().is_some() {
            self.garage.cars.retain(|c| c.whose != Whose::Mine);
        }
        self.pl.carriage = Some(Owned { model, works: 0 });
        Some(self.park_new(model, Whose::Mine, tx as f32, ty as f32, 0.0))
    }

    /// The driver's seat of carriage `c`, in the world: x, y and height.
    pub fn seat_of(c: &Car) -> (f32, f32, f32) {
        let (u, up, _) = driver_seat(c.model);
        let (x, y) = c.point(u, 0.0);
        (x, y, c.z + up)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::carriage::PHAETON;

    fn at_course() -> Game {
        let mut g = Game::new(1997);
        g.create("Stoker", false, 0, "warrior", [0, 0, 0]);
        let (_, x, y, _) = g.map.course.stands[0];
        g.ents[0].x = x;
        g.ents[0].y = (y + 1.5).round();
        g.ents[0].path.clear();
        g.update(1.0 / 60.0);
        g
    }

    fn run(g: &mut Game, secs: f32) {
        let n = (secs * 60.0) as usize;
        for _ in 0..n {
            g.update(1.0 / 60.0);
        }
    }

    fn board_phaeton(g: &mut Game) -> u32 {
        let id = g
            .garage
            .cars
            .iter()
            .find(|c| c.whose == Whose::Course(0))
            .unwrap()
            .id;
        g.board(id);
        assert_eq!(g.pl.driving, Some(id));
        id
    }

    fn car(g: &Game, id: u32) -> &Car {
        g.garage.cars.iter().find(|c| c.id == id).unwrap()
    }

    #[test]
    fn the_course_has_its_carriages_on_their_stands() {
        let g = at_course();
        assert_eq!(g.garage.cars.len(), 2);
        assert!(g.blast.bodies.iter().filter(|b| b.course).count() > 30);
        assert!(g.ents.iter().any(|e| e.k == EK::Npc(V_ENGINE)));
        let (cx, cy) = (85.0, 857.5);
        assert!(g.map.course_h(cx, cy) > 0.3);
    }

    #[test]
    fn a_carriage_pulls_away_and_stops_when_let_go() {
        let mut g = at_course();
        let id = board_phaeton(&mut g);
        g.garage.intent.want = Some((0.0, 1.0));
        run(&mut g, 1.5);
        let v = car(&g, id).speed();
        assert!(v > 3.0, "speed {v}");
        let x1 = car(&g, id).x;
        assert!(x1 > 54.5);
        g.garage.intent.want = None;
        run(&mut g, 4.0);
        assert!(car(&g, id).speed() < 0.1);
        // the player sits in it
        assert!((g.ents[0].x - car(&g, id).x).abs() < 0.01);
    }

    #[test]
    fn it_turns_where_it_is_steered() {
        let mut g = at_course();
        let id = board_phaeton(&mut g);
        // south-east, from heading east
        g.garage.intent.want = Some((std::f32::consts::FRAC_PI_2 * 0.6, 0.6));
        run(&mut g, 1.6);
        let th = car(&g, id).th;
        assert!(th > 0.4, "heading {th}");
    }

    #[test]
    fn at_the_keys_up_drives_right_turns_down_brakes_then_backs() {
        let mut g = at_course();
        let id = board_phaeton(&mut g);
        let th0 = car(&g, id).th;
        // Up alone: straight ahead, whichever way she faces on screen
        g.keys = 1;
        run(&mut g, 1.2);
        let c = car(&g, id);
        assert!(c.along() > 2.5, "speed {}", c.along());
        assert!(wrap(c.th - th0).abs() < 0.1, "wandered {}", c.th - th0);
        // Up and Right: she turns to her right (heading grows)
        g.keys = 1 | 2;
        run(&mut g, 0.8);
        let th1 = car(&g, id).th;
        assert!(wrap(th1 - th0) > 0.25, "turned {}", wrap(th1 - th0));
        // let go of the keys: she coasts, not braked to a stop at once
        g.keys = 0;
        let v0 = car(&g, id).along();
        run(&mut g, 0.3);
        let v1 = car(&g, id).along();
        assert!(v1 > v0 * 0.6, "coast {v0} -> {v1}");
        // Down: the brake, hard, then backing once stopped
        g.keys = 4;
        let mut stopped = false;
        for _ in 0..120 {
            run(&mut g, 1.0 / 60.0 * 2.0);
            if car(&g, id).along().abs() < 0.3 {
                stopped = true;
                break;
            }
        }
        assert!(stopped, "still going {}", car(&g, id).along());
        run(&mut g, 1.2);
        assert!(
            car(&g, id).along() < -0.5,
            "not backing {}",
            car(&g, id).along()
        );
        g.keys = 0;
    }

    #[test]
    fn a_wall_stops_it_and_it_does_not_pass_through() {
        let mut g = at_course();
        let id = board_phaeton(&mut g);
        // west, at the crash wall and the berm behind it
        if let Some(k) = g.garage.find(id) {
            g.garage.cars[k].th = std::f32::consts::PI;
        }
        g.garage.intent.want = Some((std::f32::consts::PI, 1.0));
        run(&mut g, 4.0);
        let c = car(&g, id);
        assert!(c.x > 47.6, "through the berm: {}", c.x);
        // and the crash wall flew
        assert!(
            g.blast
                .bodies
                .iter()
                .any(|b| b.course && !b.asleep && b.speed() > 0.1)
                || g.garage.dirty
        );
    }

    #[test]
    fn off_the_kicker_at_full_steam_it_clears_the_canal() {
        let mut g = at_course();
        let id = board_phaeton(&mut g);
        // set it at the foot of the run-up, heading south
        let k = g.garage.find(id).unwrap();
        g.garage.cars[k].x = 85.0;
        g.garage.cars[k].y = 849.6;
        g.garage.cars[k].th = std::f32::consts::FRAC_PI_2;
        g.garage.cars[k].z = g.car_ground(85.0, 849.6);
        g.ents[0].x = 85.0;
        g.ents[0].y = 849.6;
        g.garage.intent.want = Some((std::f32::consts::FRAC_PI_2, 1.0));
        let mut flew = false;
        for _ in 0..(5.0 * 60.0) as usize {
            g.update(1.0 / 60.0);
            if let Some(c) = g.garage.cars.iter().find(|c| c.id == id) {
                if std::env::var("CARDBG").is_ok() {
                    eprintln!(
                        "x {:.2} y {:.2} z {:.2} g {:.2} v {:.2} air {} th {:.2} hp {:.0}",
                        c.x,
                        c.y,
                        c.z,
                        g.car_ground(c.x, c.y),
                        c.speed(),
                        c.air,
                        c.th,
                        c.hp
                    );
                }
                flew |= c.air;
                if c.y > 866.0 {
                    break;
                }
            }
        }
        assert!(flew, "it never left the ground");
        let c = car(&g, id);
        assert!(c.lost.is_none(), "it went in the canal");
        assert!(c.y > 863.0, "came down at {}", c.y);
        assert_eq!(g.pl.driving, Some(id));
    }

    #[test]
    fn the_traction_engine_cannot_jump_it_and_sinks() {
        let mut g = at_course();
        let id = g
            .garage
            .cars
            .iter()
            .find(|c| c.whose == Whose::Course(1))
            .unwrap()
            .id;
        let k = g.garage.find(id).unwrap();
        g.ents[0].x = g.garage.cars[k].x;
        g.ents[0].y = g.garage.cars[k].y + 1.5;
        g.board(id);
        assert_eq!(g.pl.driving, Some(id));
        g.garage.cars[k].x = 85.0;
        g.garage.cars[k].y = 851.0;
        g.garage.cars[k].th = std::f32::consts::FRAC_PI_2;
        g.garage.cars[k].z = g.car_ground(85.0, 851.0);
        g.ents[0].x = 85.0;
        g.ents[0].y = 851.0;
        g.garage.intent.want = Some((std::f32::consts::FRAC_PI_2, 1.0));
        for _ in 0..360 {
            g.update(1.0 / 60.0);
            if let Some(c) = g.garage.cars.iter().find(|c| c.id == id) {
                if std::env::var("CARDBG").is_ok() {
                    eprintln!(
                        "x {:.2} y {:.2} z {:.2} v {:.2} air {} lost {:?}",
                        c.x,
                        c.y,
                        c.z,
                        c.speed(),
                        c.air,
                        c.lost
                    );
                }
            }
        }
        assert!(g.pl.driving.is_none(), "still aboard");
        let c = car(&g, id);
        assert!(c.lost.is_some());
        // and it is back on its stand after a while
        run(&mut g, WRECK_T + 1.0);
        assert!(g
            .garage
            .cars
            .iter()
            .any(|c| c.whose == Whose::Course(1) && c.lost.is_none()));
    }

    #[test]
    fn a_bought_carriage_is_saved_and_loaded() {
        let mut g = at_course();
        g.pl.gold = 5000;
        assert!(g.buy_carriage(PHAETON, 2200));
        assert_eq!(g.pl.gold, 2800);
        let k = g.my_car().unwrap();
        g.garage.cars[k].x = 60.5;
        g.garage.cars[k].th = 1.0;
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        let k = h.my_car().expect("no carriage after loading");
        assert!((h.garage.cars[k].x - 60.5).abs() < 0.01);
        assert!((h.garage.cars[k].th - 1.0).abs() < 0.01);
        assert_eq!(h.pl.carriage.map(|o| o.model), Some(PHAETON));
    }

    #[test]
    fn carriages_do_not_pass_through_each_other() {
        let mut g = at_course();
        let id = board_phaeton(&mut g);
        // the arsenal's engine stands east along the line of the stands
        g.garage.intent.want = Some((0.0, 1.0));
        run(&mut g, 3.0);
        let a = car(&g, id).clone();
        let b = g
            .garage
            .cars
            .iter()
            .find(|c| c.whose == Whose::Course(1))
            .unwrap()
            .clone();
        let (u, v) = b.local(a.x, a.y);
        assert!(
            u.abs() > b.spec().hl || v.abs() > b.spec().hw,
            "the phaeton sits inside the engine"
        );
        // and the engine was shoved
        let (_, sx, sy, _) = g.map.course.stands[1];
        assert!((b.x - sx).hypot(b.y - sy) > 0.05);
    }

    #[test]
    fn a_powder_keg_throws_a_carriage_and_a_burst_boiler_is_mended_at_the_works() {
        let mut g = at_course();
        g.pl.gold = 5000;
        assert!(g.buy_carriage(PHAETON, 2200));
        let k = g.my_car().unwrap();
        let (x, y) = (g.garage.cars[k].x, g.garage.cars[k].y);
        g.dev.god = true;
        g.boom([x + 1.0, y, g.garage.cars[k].z + 0.3], 1.0, true, false);
        let c = g.garage.cars[k].clone();
        assert!(c.air && c.vz > 0.5, "not thrown");
        assert!(c.vx < -1.0, "not thrown away from the blast");
        // a few more and its boiler goes
        for _ in 0..6 {
            if let Some(k) = g.my_car() {
                let (x, y, z) = (g.garage.cars[k].x, g.garage.cars[k].y, g.garage.cars[k].z);
                g.boom([x + 0.5, y, z + 0.3], 1.0, true, false);
            }
            run(&mut g, 0.5);
        }
        assert!(g.my_car().is_none());
        assert_eq!(g.pl.carriage.map(|o| o.works), Some(MEND));
        run(&mut g, WRECK_T + 1.0);
        assert!(!g.garage.cars.iter().any(|c| c.whose == Whose::Mine));
        // the engine-master mends it and brings it round
        g.fetch_carriage();
        assert!(g.my_car().is_some());
        assert_eq!(g.pl.carriage.map(|o| o.works), Some(0));
    }

    #[test]
    fn folk_in_the_way_step_aside() {
        let mut g = at_course();
        let id = board_phaeton(&mut g);
        let k = g.garage.find(id).unwrap();
        let (x, y) = (g.garage.cars[k].x, g.garage.cars[k].y);
        // a townsman stood in the road ahead
        let fid = g.nid();
        let mut e = Ent::new(
            fid,
            EK::Npc(V_FOLK),
            "a townsman".into(),
            (x + 6.0) as i32,
            y as i32,
            20,
        );
        e.home = ((x + 6.0) as i32, y as i32);
        g.ents.push(e);
        g.garage.intent.want = Some((0.0, 0.5));
        let mut moved = false;
        for _ in 0..24 {
            run(&mut g, 0.1);
            let e = g.ents.iter().find(|e| e.id == fid).unwrap();
            moved |= !e.path.is_empty() || e.down_t > 0.0 || e.tile() != e.home;
            moved |= g.flight(fid).is_some();
        }
        assert!(moved);
    }
}
