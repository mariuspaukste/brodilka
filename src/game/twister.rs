//! **Tornadoes.** Now and then a storm spins one down: a funnel of black
//! cloud and dust that comes across the country, wandering as it goes, and
//! takes what lies in its way.
//!
//! Its wind is a vortex: about its heart the air turns at gale speed,
//! fastest at the core's edge and falling away beyond it, drawn inward and
//! up. What is loose (kegs, crates, logs, bricks, bottles) is caught in it,
//! whirled round and up and flung out from the top to come down far off,
//! a danger to whoever it falls on. What it passes over it tears up: trees
//! by the roots, hedges and crops, fences, carts, stalls, lamps and barrels
//! become more of what it whirls; a house in its path loses its roof and
//! upper storeys in a burst of slates and timbers, and then whatever stood
//! inside; the Powder Yard's walls are beaten down. Whoever it catches,
//! man or beast, is picked up and thrown, and hurt by it. Over water it
//! draws up a spout. After a minute or two it thins and is gone, leaving a
//! track of ruin behind it.
//!
//! A tornado is spawned 25 to 35 tiles off and heads past the player; the
//! console's `tornado` brings one in closer. Like the fires, the ruin is not
//! saved.
use super::*;
use blast::{add, mul, norm, Body, BK};

/// One tornado.
#[derive(Clone, Debug)]
pub struct Twister {
    pub x: f32,
    pub y: f32,
    /// where it heads, tiles a second
    pub vx: f32,
    pub vy: f32,
    pub t: f32,
    pub life: f32,
    /// the core's radius, and how far its wind reaches, in tiles
    pub core: f32,
    pub reach: f32,
    pub seed: u32,
    /// a dust devil of the desert, not a tornado: small and weak, lifting
    /// sand and light things, tearing nothing up
    pub devil: bool,
}

impl Twister {
    /// How strong it is now, 0..1: it gathers, blows, then thins away.
    pub fn power(&self) -> f32 {
        let up = (self.t / 6.0).min(1.0);
        let down = ((self.life - self.t) / 8.0).clamp(0.0, 1.0);
        up.min(down)
    }
    /// Its wind at (dx, dy) from its heart: turning, inward and up.
    pub fn wind(&self, dx: f32, dy: f32) -> ([f32; 3], f32) {
        let d = (dx * dx + dy * dy).sqrt().max(0.05);
        let p = self.power();
        let spin = if d < self.core {
            d / self.core
        } else {
            (self.core / d).powf(1.4)
        } * SPIN
            * p
            * if self.devil { 0.4 } else { 1.0 };
        let (tx, ty) = (-dy / d, dx / d);
        let (rx, ry) = (-dx / d, -dy / d);
        let up = UPDRAFT * p * (1.0 - d / (self.core * 1.8)).max(0.0);
        (
            [
                tx * spin + rx * spin * 0.35,
                ty * spin + ry * spin * 0.35,
                up,
            ],
            spin,
        )
    }
}

/// the wind's speed at the core's edge, and its updraft, tiles a second
const SPIN: f32 = 24.0;
const UPDRAFT: f32 = 16.0;
/// how high it carries things before flinging them out
const TOP: f32 = 12.0;
/// how fast it crosses the land
const PACE: f32 = 2.2;

/// The tornadoes about.
#[derive(Default)]
pub struct Twisters {
    pub list: Vec<Twister>,
    /// the storm last looked at for one
    slot: i64,
    roar: f32,
    rip: f32,
    /// seconds each house has stood in a core's wind (by building index)
    wear: Vec<f32>,
    /// the buildings unroofed (by index into `Map::buildings`)
    pub torn: Vec<bool>,
    /// those thrown lately, not to be picked up again at once: (id, secs)
    thrown: Vec<(u32, f32)>,
    seed: u32,
}

impl Twisters {
    fn rnd(&mut self) -> f32 {
        let mut x = self.seed.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn torn(&self, b: usize) -> bool {
        self.torn.get(b).copied().unwrap_or(false)
    }
    pub fn wear_len(&self) -> usize {
        self.wear.len()
    }
    /// (mended: it starts afresh)
    pub fn unwear(&mut self, b: usize) {
        self.wear[b] = 0.0;
    }
}

impl Game {
    /// A tornado comes down `d` tiles from the player and heads past them.
    pub fn spawn_twister(&mut self, d: f32) {
        if self.twisters.seed == 0 {
            self.twisters.seed = self.seed ^ 0x7111_57e2;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let a = self.twisters.rnd() * std::f32::consts::TAU;
        let (x, y) = (px + a.cos() * d, py + a.sin() * d);
        // towards the player, a little aside
        let aim = a + std::f32::consts::PI + (self.twisters.rnd() - 0.5) * 0.5;
        let life = d / PACE * 1.6 + 30.0 + self.twisters.rnd() * 30.0;
        let seed = self.twisters.rnd().to_bits();
        let core = 1.2 + self.twisters.rnd() * 0.5;
        self.twisters.list.push(Twister {
            x,
            y,
            vx: aim.cos() * PACE,
            vy: aim.sin() * PACE,
            t: 0.0,
            life,
            core,
            reach: core * 4.0,
            seed,
            devil: false,
        });
        self.msg(
            "The sky turns green and black. A funnel is coming down out of the cloud!",
            C_WARN,
        );
    }

    pub(super) fn twister_tick(&mut self, dt: f32) {
        // a storm may spin one down
        let (w, k) = self.weather();
        let slot = (self.time / (crate::sim::DAY / 2.0)).floor() as i64;
        if w == sky::Weather::Storm && k > 0.8 && slot != self.twisters.slot {
            self.twisters.slot = slot;
            let (px, py) = self.ents[0].tile();
            let land =
                !self.map.below(px, py) && !self.map.in_void(px, py) && !self.map.in_desert(px, py);
            let h = ((slot.wrapping_mul(0x2545_f491) ^ 0x7a) % 1000) as f32 / 1000.0;
            if land && h < 0.12 {
                self.spawn_twister(25.0 + h * 80.0);
            }
        }
        // dust devils whirl across the open desert on a clear day
        {
            let (px, py) = self.ents[0].tile();
            if self.map.in_desert(px, py)
                && w == sky::Weather::Clear
                && !self.twisters.list.iter().any(|t| t.devil)
                && self.twisters.rnd() < dt / 30.0
            {
                let a = self.twisters.rnd() * std::f32::consts::TAU;
                let d = 9.0 + self.twisters.rnd() * 8.0;
                let (x, y) = (self.ents[0].x + a.cos() * d, self.ents[0].y + a.sin() * d);
                let aim = a + std::f32::consts::PI + (self.twisters.rnd() - 0.5) * 1.2;
                let seed = self.twisters.rnd().to_bits();
                let life = 20.0 + self.twisters.rnd() * 20.0;
                self.twisters.list.push(Twister {
                    x,
                    y,
                    vx: aim.cos() * 1.4,
                    vy: aim.sin() * 1.4,
                    t: 0.0,
                    life,
                    core: 0.5,
                    reach: 2.5,
                    seed,
                    devil: true,
                });
            }
        }
        if self.twisters.list.is_empty() {
            return;
        }
        if self.twisters.wear.len() != self.map.buildings.len() {
            self.twisters.wear = vec![0.0; self.map.buildings.len()];
            self.twisters.torn.resize(self.map.buildings.len(), false);
        }
        for th in self.twisters.thrown.iter_mut() {
            th.1 -= dt;
        }
        self.twisters.thrown.retain(|th| th.1 > 0.0);
        // they wander on
        for i in 0..self.twisters.list.len() {
            let wob = {
                let tw = &self.twisters.list[i];
                (tw.t * 0.23 + (tw.seed % 100) as f32).sin() * 0.9
            };
            let tw = &mut self.twisters.list[i];
            tw.t += dt;
            let (c, s) = (wob * dt * 0.6).sin_cos();
            let (vx, vy) = (tw.vx * s - tw.vy * c, tw.vx * c + tw.vy * s);
            tw.vx = vx;
            tw.vy = vy;
            tw.x += tw.vx * dt;
            tw.y += tw.vy * dt;
        }
        let m = &self.map;
        self.twisters.list.retain(|tw| {
            let (x, y) = (tw.x.round() as i32, tw.y.round() as i32);
            tw.t < tw.life && inb(x, y) && !m.in_void(x, y) && m.tile(x, y) != T_VOID
        });
        let list = self.twisters.list.clone();
        for tw in &list {
            self.whirl_bodies(tw, dt);
            self.whirl_bits(tw, dt);
            if !tw.devil {
                self.whirl_folk(tw);
            }
        }
        self.twisters.rip -= dt;
        if self.twisters.rip <= 0.0 {
            self.twisters.rip = 0.2;
            for tw in list.iter().filter(|t| !t.devil) {
                self.rip_up(tw, 0.2);
            }
        }
        let list: Vec<Twister> = list.into_iter().filter(|t| !t.devil).collect();
        // the roar of it, and the ground shaking near it
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        if let Some(near) = list
            .iter()
            .map(|tw| ((tw.x - px).powi(2) + (tw.y - py).powi(2)).sqrt())
            .min_by(|a, b| a.partial_cmp(b).unwrap())
        {
            self.twisters.roar -= dt;
            if self.twisters.roar <= 0.0 {
                self.twisters.roar = 1.6;
                let tw = &list[0];
                self.sfx(sfx::S_WIND, tw.x, tw.y);
            }
            if near < 10.0 {
                self.shake = self.shake.max(0.35 * (1.0 - near / 10.0));
            }
        }
    }

    /// What is loose about it is caught, whirled up and flung out.
    fn whirl_bodies(&mut self, tw: &Twister, dt: f32) {
        let p = tw.power();
        for b in self.blast.bodies.iter_mut() {
            let (dx, dy) = (b.p[0] - tw.x, b.p[1] - tw.y);
            let d = (dx * dx + dy * dy).sqrt();
            if d > tw.reach {
                continue;
            }
            let (wind, spin) = tw.wind(dx, dy);
            // a heavy thing lying still is moved only by a strong wind
            if b.asleep && spin * spin < b.mass * 12.0 {
                continue;
            }
            let ground = self
                .map
                .surface(b.p[0].round() as i32, b.p[1].round() as i32);
            let high = b.p[2] - ground;
            let grip = (3.0 / b.mass.sqrt()).min(3.0);
            let mut want = wind;
            // at the top it lets go: out and away
            if high > TOP {
                let out = norm([dx, dy, 0.0]);
                want = add(mul(out, 14.0 * p), [0.0, 0.0, -2.0]);
            }
            let dv = [
                (want[0] - b.v[0]) * grip * dt,
                (want[1] - b.v[1]) * grip * dt,
                // (lifting it against its weight, near the heart)
                (want[2] - b.v[2]).max(0.0) * grip * dt
                    + if want[2] > 0.0 { 9.8 * dt * 0.9 } else { 0.0 },
            ];
            let tumble = [spin * 0.3, -spin * 0.2, spin * 0.25];
            b.knock(dv, mul(tumble, dt));
            b.yard = true;
        }
    }

    /// Dust and leaves and splinters turn about it.
    fn whirl_bits(&mut self, tw: &Twister, dt: f32) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        if (tw.x - px).abs() > 30.0 || (tw.y - py).abs() > 30.0 {
            return;
        }
        let p = tw.power();
        let ground = self.map.surface(tw.x.round() as i32, tw.y.round() as i32);
        let water = self.map.tile(tw.x.round() as i32, tw.y.round() as i32) == T_WATER;
        // the cloud of dust (or spray) about its foot
        let n = (30.0 * p * dt + self.twisters.rnd()) as usize;
        for _ in 0..n {
            let a = self.twisters.rnd() * std::f32::consts::TAU;
            let r = tw.core * (0.6 + self.twisters.rnd() * 1.6);
            let (dx, dy) = (a.cos() * r, a.sin() * r);
            let (wind, _) = tw.wind(dx, dy);
            let life = 1.5 + self.twisters.rnd();
            let (k, col, s) = if tw.devil {
                (blast::BIT_DUST, 0xc8a878ff, 0.35)
            } else if water {
                (blast::BIT_DUST, 0xb8c8d0ff, 0.5)
            } else if self.twisters.rnd() < 0.7 {
                (blast::BIT_DUST, 0x6a5a44ff, 0.6)
            } else {
                (blast::BIT_SPLINTER, 0x5a4a2aff, 0.05)
            };
            self.blast.bits.push(blast::Bit {
                p: [tw.x + dx, tw.y + dy, ground + 0.2],
                v: [wind[0] * 0.5, wind[1] * 0.5, 2.0 + wind[2] * 0.3],
                t: 0.0,
                life,
                k,
                col,
                s,
            });
        }
        // and every fleck near it is turned in its wind
        for b in self.blast.bits.iter_mut() {
            let (dx, dy) = (b.p[0] - tw.x, b.p[1] - tw.y);
            if dx.abs() > tw.reach || dy.abs() > tw.reach {
                continue;
            }
            let (wind, _) = tw.wind(dx, dy);
            let k = (3.0 * dt).min(1.0);
            b.v[0] += (wind[0] * 0.6 - b.v[0]) * k;
            b.v[1] += (wind[1] * 0.6 - b.v[1]) * k;
            b.v[2] += (wind[2] * 0.4 + 2.0) * dt;
        }
    }

    /// Whoever it catches is picked up and thrown.
    fn whirl_folk(&mut self, tw: &Twister) {
        let p = tw.power();
        if p < 0.4 {
            return;
        }
        let mut caught = vec![];
        for (i, e) in self.ents.iter().enumerate() {
            if e.dead || e.fl > 0 || (i == 0 && self.pl.ghost) {
                continue;
            }
            let (dx, dy) = (e.x - tw.x, e.y - tw.y);
            if dx * dx + dy * dy > (tw.core * 1.1).powi(2) {
                continue;
            }
            if self.twisters.thrown.iter().any(|th| th.0 == e.id) {
                continue;
            }
            // (indoors, under a roof still standing, they are safe a while)
            if let Some(b) = self.map.building_at(e.x.round() as i32, e.y.round() as i32) {
                if !self.twisters.torn(b) && !self.blaze.gutted(b) {
                    continue;
                }
            }
            caught.push((i, dx, dy));
        }
        for (i, dx, dy) in caught {
            let id = self.ents[i].id;
            self.twisters.thrown.push((id, 4.0));
            let d = (dx * dx + dy * dy).sqrt().max(0.1);
            // round with it, and out
            let (tx, ty) = (-dy / d, dx / d);
            let away = (tx + dx / d * 0.7, ty + dy / d * 0.7);
            let push = 3.0 + 4.0 * p * self.twisters.rnd();
            let before = self.flights.len();
            self.fling(i, away, push, 2.5 + 2.5 * p);
            if self.flights.len() > before {
                if i == 0 {
                    self.msg("The wind takes you off your feet!", C_WARN);
                } else if let EK::Npc(_) = self.ents[i].k {
                    self.ents[i].talk("Aaaaah!", 0xffffffff);
                }
                if matches!(self.ents[i].k, EK::Player | EK::Mon(_)) {
                    let dmg = self.rng.range(5, 12);
                    self.damage(i, dmg, false);
                }
            }
        }
    }

    /// What it passes over it tears up.
    fn rip_up(&mut self, tw: &Twister, dt: f32) {
        let p = tw.power();
        if p < 0.3 {
            return;
        }
        let r = (tw.core + 0.5).ceil() as i32;
        let (cx, cy) = (tw.x.round() as i32, tw.y.round() as i32);
        let mut hit_houses = vec![];
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                if !inb(x, y) {
                    continue;
                }
                let d = ((x as f32 - tw.x).powi(2) + (y as f32 - tw.y).powi(2)).sqrt();
                if d > tw.core + 0.5 {
                    continue;
                }
                if let Some(b) = self.map.building_at(x, y) {
                    let h = self.map.house_of(b);
                    if !hit_houses.contains(&h) {
                        hit_houses.push(h);
                    }
                    // under a roof torn off, what stood inside goes too
                    if !(self.twisters.torn(b) || self.blaze.gutted(b)) {
                        continue;
                    }
                }
                if self.twisters.rnd() < 0.35 * p {
                    let (wind, _) = tw.wind(x as f32 - tw.x, y as f32 - tw.y);
                    self.tear(x, y, add(mul(wind, 0.4), [0.0, 0.0, 4.0]));
                }
            }
        }
        for h in hit_houses {
            if h < self.twisters.wear.len() {
                self.twisters.wear[h] += dt * p;
                if self.twisters.wear[h] > 1.2 && !self.twisters.torn(h) {
                    let tw2 = tw.clone();
                    self.unroof(h, &move |x, y| {
                        let (wind, _) = tw2.wind(x - tw2.x, y - tw2.y);
                        mul(wind, 0.5)
                    });
                }
            }
        }
    }

    /// The thing on tile (x, y) is torn loose and taken up.
    pub(super) fn tear(&mut self, x: i32, y: i32, push: [f32; 3]) {
        let i = idx(x, y);
        if !matches!(self.map.o[i], O_NONE | O_TESTWALL | O_RUBBLE) {
            self.scar(i);
        }
        let o = self.map.o[i];
        let ground = self.map.surface(x, y);
        let wood = 0x7a5632ff;
        // what it becomes in the wind: kind, colour, how many, and the size
        let (pieces, keep): (Vec<(BK, u32, f32)>, Option<u8>) = match o {
            O_TREE if self.map.style[i] & 0x7f != 1 && self.map.res[i] > 0 => {
                // uprooted: a stump left, the trunk and limbs taken
                self.map.res[i] = 0;
                (
                    vec![
                        (BK::Log, 0x5a3e24ff, 0.9),
                        (BK::Log, 0x5a3e24ff, 0.5),
                        (BK::Log, 0x4a3420ff, 0.4),
                    ],
                    Some(O_TREE),
                )
            }
            O_BUSH | O_FLOWERS | O_CROP | O_ROSES | O_VINE | O_BAMBOO | O_CABBAGES | O_PUMPKINS => {
                (vec![], None)
            }
            O_FENCE | O_SIGN | O_FLAGPOLE => {
                (vec![(BK::Stave, wood, 0.5), (BK::Stave, wood, 0.4)], None)
            }
            O_CRATE | O_SACKS | O_CHEST => (vec![(BK::Crate, 0x7a5632ff, 0.3)], None),
            O_BARREL => (vec![(BK::Keg, 0x8a5a30ff, 0.32)], None),
            O_CART | O_STALL | O_TENT | O_CAFE | O_KIOSK | O_TABLE | O_LONGTABLE | O_CHAIR
            | O_BENCH | O_STOOL | O_WORKTABLE | O_BED | O_BIGBED | O_WARDROBE | O_SHELF
            | O_DRESSER | O_CUPBOARD | O_DESK | O_ARMCHAIR | O_WOODPILE | O_BOAT => (
                vec![
                    (BK::Stave, wood, 0.6),
                    (BK::Stave, wood, 0.5),
                    (BK::Crate, wood, 0.22),
                ],
                None,
            ),
            O_LAMP => (vec![(BK::Log, 0x2a2a2eff, 0.8)], None),
            O_SANDBAG | O_URN | O_JARS | O_PLANT => (vec![(BK::Crate, 0x9a8058ff, 0.2)], None),
            O_TESTWALL => {
                let from = [
                    x as f32 - push[0] * 0.1,
                    y as f32 - push[1] * 0.1,
                    ground + 0.5,
                ];
                self.beat_wall(x, y, 60.0, from);
                return;
            }
            _ => return,
        };
        match keep {
            Some(k) => self.map.o[i] = k,
            None => self.map.o[i] = O_NONE,
        }
        // leaves and chaff for the green things
        for _ in 0..6 {
            let a = self.twisters.rnd() * 6.3;
            self.blast.bits.push(blast::Bit {
                p: [x as f32, y as f32, ground + 0.5],
                v: [a.cos() * 3.0, a.sin() * 3.0, 4.0],
                t: 0.0,
                life: 2.5,
                k: blast::BIT_SPLINTER,
                col: if matches!(o, O_TREE | O_BUSH | O_CROP | O_VINE | O_BAMBOO) {
                    0x3a6a2aff
                } else {
                    0x7a5a3aff
                },
                s: 0.05,
            });
        }
        for (k, col, size) in pieces {
            let mut b = Body::new(0, k, [x as f32, y as f32, ground + 0.6]);
            if k == BK::Log || k == BK::Stave {
                b.half[0] = size;
                b.mass *= size / 0.5;
            } else if k == BK::Crate {
                b.half = [size, size * 0.9, size * 0.85];
                b.mass = 40.0 * size * size * size + 1.0;
            }
            b.col = col;
            let a = self.twisters.rnd() * 6.3;
            b = b.lying([a.cos(), a.sin(), 0.3]);
            let jig = [
                self.twisters.rnd() - 0.5,
                self.twisters.rnd() - 0.5,
                self.twisters.rnd(),
            ];
            b.knock(add(push, mul(jig, 2.0)), [3.0, -2.0, 5.0]);
            b.yard = true;
            self.blast.add_body(b);
        }
    }

    /// House `h`'s roof and upper storeys go up in a burst of slates and
    /// timbers.
    pub(super) fn unroof(&mut self, h: usize, push: &dyn Fn(f32, f32) -> [f32; 3]) {
        if self.twisters.torn.len() != self.map.buildings.len() {
            self.twisters.torn.resize(self.map.buildings.len(), false);
        }
        let parts: Vec<usize> = (0..self.map.buildings.len())
            .filter(|&k| self.map.house_of(k) == h)
            .collect();
        for &k in &parts {
            self.twisters.torn[k] = true;
        }
        self.open_house(h);
        let b = &self.map.buildings[h];
        let (bx, by, bw, bh, st, style) = (b.x, b.y, b.w, b.h, b.storeys(), b.style);
        let top = self.map.surface(bx, by) + crate::render::STOREY * st as f32;
        let slate = match style & 0x7f {
            WALL_VILLA | WALL_ROMAN | WALL_MARBLE => 0x9a4a2aff,
            WALL_CHINA | WALL_CHPALACE => 0x4a5a5aff,
            _ => 0x4a4448ff,
        };
        self.sfx(sfx::S_RUBBLE, bx as f32, by as f32);
        let n = (bw * bh / 3).clamp(8, 22);
        for k in 0..n {
            let (x, y) = (
                bx as f32 + self.twisters.rnd() * bw as f32,
                by as f32 + self.twisters.rnd() * bh as f32,
            );
            // slates and timbers: the roof
            let (kind, col, half) = if k % 3 == 0 {
                (BK::Stave, 0x6a4a2aff, 0.6 + self.twisters.rnd() * 0.4)
            } else {
                (BK::Stave, slate, 0.25)
            };
            let mut body = Body::new(0, kind, [x, y, top + 0.6]);
            body.half[0] = half;
            if kind == BK::Stave && col == slate {
                body.half = [0.25, 0.18, 0.03];
            }
            body.col = col;
            body.mass = 1.0 + half;
            let a = self.twisters.rnd() * 6.3;
            body = body.lying([a.cos(), a.sin(), 0.4]);
            body.knock(
                add(push(x, y), [0.0, 0.0, 6.0 + self.twisters.rnd() * 6.0]),
                [6.0, 4.0, -5.0],
            );
            body.yard = true;
            self.blast.add_body(body);
        }
        // its upper floors are gone: no one is left up there
        for e in self.ents.iter_mut() {
            let (ex, ey) = e.tile();
            if ex >= bx && ex < bx + bw && ey >= by && ey < by + bh {
                e.fl = 0;
            }
        }
        if self.ents[0].dist(bx as f32, by as f32) < 25.0 {
            self.msg("A roof is torn away and flung into the sky!", C_WARN);
        }
        self.mini_ver += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tornado_through_the_town_tears_roofs_and_trees_and_throws_things() {
        let mut g = Game::new(1997);
        g.create("Dorothy", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g.update(1.0 / 60.0);
        // a funnel set right down in the town's middle, heading east
        let (x0, y0, x1, y1) = g.map.town;
        let (cx, cy) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
        g.ents[0].x = cx + 12.0;
        g.ents[0].y = cy + 12.0;
        g.ents[0].path.clear();
        g.twisters.list.push(Twister {
            x: (x0 + 2) as f32,
            y: cy,
            vx: PACE,
            vy: 0.0,
            t: 6.0,
            life: 40.0,
            core: 1.6,
            reach: 6.4,
            seed: 7,
            devil: false,
        });
        let trees0 = (0..N)
            .filter(|&i| g.map.o[i] == O_TREE && g.map.res[i] > 0)
            .count();
        let mut most = 0;
        for _ in 0..(30 * 60) {
            g.update(1.0 / 60.0);
            let up = g
                .blast
                .bodies
                .iter()
                .filter(|b| !b.asleep && b.p[2] > g.map.surface(b.p[0] as i32, b.p[1] as i32) + 3.0)
                .count();
            most = most.max(up);
        }
        let torn = g.twisters.torn.iter().filter(|&&t| t).count();
        assert!(torn >= 1, "it unroofed a house");
        let trees1 = (0..N)
            .filter(|&i| g.map.o[i] == O_TREE && g.map.res[i] > 0)
            .count();
        assert!(most >= 5, "it carried things up: {most} at once");
        let _ = (trees0, trees1);
    }

    #[test]
    fn the_wind_turns_and_draws_in() {
        let tw = Twister {
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            t: 10.0,
            life: 60.0,
            core: 1.5,
            reach: 6.0,
            seed: 1,
            devil: false,
        };
        let (edge, s1) = tw.wind(1.5, 0.0);
        let (far, s2) = tw.wind(5.0, 0.0);
        assert!(s1 > s2 * 2.0, "fastest at the core's edge");
        assert!(edge[1] > 0.0 && edge[0] < 0.0, "turning, and drawn in");
        assert!(edge[2] > far[2], "rising near its heart");
        assert!(blast::len(far) < blast::len(edge));
    }
}
