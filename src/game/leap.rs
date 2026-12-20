//! Leaping and being thrown: anyone may be in the air for a moment, on an
//! arc from one place to another, and lands where it ends.
//!
//! - **Jumping** (the JUMP button, or Q): the player leaps up to two tiles
//!   the way they are going or facing, three on horseback, over whatever is
//!   low in between (a berm of sandbags, a fence, a crate, a keg, a ditch of
//!   water) and up onto ground a level higher or down off a ledge. Where
//!   there is nowhere to land, they hop where they stand. A long way down
//!   hurts.
//! - **Thrown**: a blast (`game/blast.rs`), or a tornado, picks folk and
//!   beasts up and flings them away from it, tumbling, to come down a few
//!   tiles off in a heap.
//!
//! A flight runs on its own clock: the one in the air is moved along it,
//! not by their walk, and their height is the arc's.
use super::*;

/// Someone's way through the air.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub id: u32,
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// the height of the ground left and the ground to land on, in levels
    pub z0: f32,
    pub z1: f32,
    /// how high the arc rises over the straight way between
    pub apex: f32,
    pub t: f32,
    pub dur: f32,
    /// thrown, not leapt: tumbling, and down on landing
    pub thrown: bool,
    /// spins as it goes (thrown), radians a second
    pub spin: f32,
}

impl Flight {
    /// Where on the arc it is now: x, y and height.
    pub fn at(&self) -> (f32, f32, f32) {
        let k = (self.t / self.dur).clamp(0.0, 1.0);
        let x = self.from.0 + (self.to.0 - self.from.0) * k;
        let y = self.from.1 + (self.to.1 - self.from.1) * k;
        let z = self.z0 + (self.z1 - self.z0) * k + self.apex * 4.0 * k * (1.0 - k);
        (x, y, z)
    }
}

/// how far the player leaps on foot and on horseback, in tiles
const LEAP: i32 = 2;
const LEAP_RIDING: i32 = 3;
/// the highest thing in the way that can be leapt, over the ground left
const LEAP_OVER: f32 = 1.15;
/// a drop past this many levels hurts, more the further
const FALL_SAFE: f32 = 2.2;

impl Game {
    /// The flight `id` is on, if in the air.
    pub fn flight(&self, id: u32) -> Option<&Flight> {
        self.flights.iter().find(|f| f.id == id)
    }

    /// Leap, as the player asks.
    pub fn jump(&mut self) {
        if !self.created || self.flight(self.ents[0].id).is_some() {
            return;
        }
        // at the controls of a carriage, the whistle (`carriage.rs`)
        if self.pl.driving.is_some() {
            self.toot();
            return;
        }
        let p = &self.ents[0];
        if p.down_t > 0.0
            || self.pl.blocking
            || self.pl.sailing
            || self.pl.aboard.is_some()
            || self.pl.climb.is_some()
            || self.sleep.is_some()
            || p.fl > 0
            || self.pl.jump_cd > 0.0
        {
            return;
        }
        if self.pl.riding && self.on_elephant() {
            self.msg("An elephant does not jump.", C_SYS);
            return;
        }
        self.cancel_activity();
        self.pl.action = Action::None;
        let p = &self.ents[0];
        // the way they are going, or else the way they face
        let (px, py) = (p.x, p.y);
        let (dx, dy) = match p.path.first() {
            Some(&(nx, ny)) if (nx as f32 - px).abs() + (ny as f32 - py).abs() > 0.05 => (
                (nx as f32 - px).round().clamp(-1.0, 1.0) as i32,
                (ny as f32 - py).round().clamp(-1.0, 1.0) as i32,
            ),
            _ => DIRS[p.dir8 as usize % 8],
        };
        let (dx, dy) = if dx == 0 && dy == 0 {
            DIRS[p.dir8 as usize % 8]
        } else {
            (dx, dy)
        };
        let from = p.tile();
        let reach = if self.pl.riding { LEAP_RIDING } else { LEAP };
        let land = (1..=reach)
            .rev()
            .find(|&d| self.leap_clear(from, (dx, dy), d))
            .map(|d| (from.0 + dx * d, from.1 + dy * d));
        let z0 = self.ents[0].anim.vz;
        let (to, z1, d) = match land {
            Some(t) => {
                let d = ((t.0 - from.0).abs()).max((t.1 - from.1).abs()) as f32;
                (t, self.map.surface(t.0, t.1), d)
            }
            None => (from, z0, 0.0),
        };
        let up = (z1 - z0).max(0.0);
        let dur = 0.42 + 0.09 * d + 0.08 * up;
        let id = self.ents[0].id;
        self.ents[0].dir8 = dir8_of(dx as f32, dy as f32);
        self.ents[0].path.clear();
        self.flights.push(Flight {
            id,
            from: (px, py),
            to: (to.0 as f32, to.1 as f32),
            z0,
            z1,
            apex: 0.75 + 0.18 * d + up * 0.6,
            t: 0.0,
            dur,
            thrown: false,
            spin: 0.0,
        });
        self.pl.jump_cd = dur + 0.15;
        self.sfx_me(sfx::S_SWING);
        self.reveal("You leap out of hiding!");
        self.hud_ver += 1;
    }

    /// Can the player leap `d` tiles from `from` by (dx, dy): somewhere to
    /// land, and nothing too high or no wall in between?
    fn leap_clear(&self, from: (i32, i32), (dx, dy): (i32, i32), d: i32) -> bool {
        let w = self.walker(0);
        let base = self.map.surface(from.0, from.1);
        let to = (from.0 + dx * d, from.1 + dy * d);
        if !inb(to.0, to.1) || !self.map.passable_as(to.0, to.1, w) {
            return false;
        }
        // (the realms' gulfs are not leapt)
        if self.map.realm(to.0, to.1) != self.map.realm(from.0, from.1) {
            return false;
        }
        let top = self.map.surface(to.0, to.1);
        if top > base + 1.05 {
            return false;
        }
        if self.occupied_now(to.0, to.1, 0) {
            return false;
        }
        // no water to land in, on foot
        if self.map.tile(to.0, to.1) == T_WATER && !self.pl.sailing {
            return false;
        }
        let mut at = from;
        for k in 1..=d {
            let next = (from.0 + dx * k, from.1 + dy * k);
            // no going through a house's wall, or a closed door
            if !self.map.edges_clear(at.0, at.1, dx, dy, 0) {
                return false;
            }
            if k < d {
                let c = blast::column(&self.map, next.0, next.1);
                if c.void || c.roof || c.top > base.max(top) + LEAP_OVER {
                    return false;
                }
                // (a house's ground floor is no place to leap across)
                if self.map.building_at(next.0, next.1).is_some() {
                    return false;
                }
            }
            at = next;
        }
        true
    }

    /// Throw `i` through the air from (fx, fy) by `push` tiles: away it
    /// goes, as far as it can before something stops it, and down it comes.
    pub fn fling(&mut self, i: usize, away: (f32, f32), push: f32, up: f32) {
        if i >= self.ents.len() || self.ents[i].dead || self.ents[i].fl > 0 {
            return;
        }
        let id = self.ents[i].id;
        if self.flight(id).is_some()
            || (i == 0
                && (self.pl.aboard.is_some() || self.pl.sailing || self.pl.driving.is_some()))
        {
            return;
        }
        // the great beasts are not thrown about
        if let EK::Mon(m) = self.ents[i].k {
            if MONS[m].size > 1.6 || !self.knockable(i) {
                return;
            }
        }
        let l = (away.0 * away.0 + away.1 * away.1).sqrt().max(1e-4);
        let (ux, uy) = (away.0 / l, away.1 / l);
        let (x, y) = (self.ents[i].x, self.ents[i].y);
        let from = self.ents[i].tile();
        // along the way, tile by tile, until a wall or something high
        let w = self.walker(i);
        let base = self.map.surface(from.0, from.1);
        let mut land = from;
        let steps = push.round().max(0.0) as i32;
        let mut at = from;
        for k in 1..=steps {
            let nx = (x + ux * k as f32).round() as i32;
            let ny = (y + uy * k as f32).round() as i32;
            if (nx, ny) == at {
                continue;
            }
            let (sx, sy) = ((nx - at.0).clamp(-1, 1), (ny - at.1).clamp(-1, 1));
            if !inb(nx, ny)
                || !self.map.edges_clear(at.0, at.1, sx, sy, 0)
                || self.map.realm(nx, ny) != self.map.realm(from.0, from.1)
            {
                break;
            }
            let c = blast::column(&self.map, nx, ny);
            if c.void || c.roof || c.top > base + up + 0.5 {
                break;
            }
            at = (nx, ny);
            if self.map.passable_as(nx, ny, w) && self.map.tile(nx, ny) != T_WATER {
                land = (nx, ny);
            }
        }
        let z0 = self.ents[i].anim.vz;
        let z1 = self.map.surface(land.0, land.1);
        let d = ((land.0 - from.0).abs()).max((land.1 - from.1).abs()) as f32;
        self.ents[i].path.clear();
        if i == 0 {
            self.pl.held.clear();
            self.pl.action = Action::None;
        }
        self.flights.push(Flight {
            id,
            from: (x, y),
            to: (land.0 as f32, land.1 as f32),
            z0,
            z1,
            apex: up,
            t: 0.0,
            dur: 0.4 + 0.1 * d + up * 0.12,
            thrown: true,
            spin: if ux - uy > 0.0 { 9.0 } else { -9.0 },
        });
    }

    /// Carry everyone in the air along their arcs, and set them down at the
    /// end.
    pub(super) fn flight_tick(&mut self, dt: f32) {
        if self.flights.is_empty() {
            return;
        }
        let mut landed = vec![];
        for f in self.flights.iter_mut() {
            f.t += dt;
        }
        for k in 0..self.flights.len() {
            let f = self.flights[k];
            let Some(i) = self.find(f.id) else {
                continue;
            };
            let (x, y, z) = f.at();
            let e = &mut self.ents[i];
            e.x = x;
            e.y = y;
            e.anim.vz = z;
            e.path.clear();
            if f.t >= f.dur {
                landed.push((i, f));
            }
        }
        self.flights.retain(|f| f.t < f.dur);
        for (i, f) in landed {
            let peak = f.z0.max(f.z1) + f.apex * 0.5;
            let drop = peak - f.z1;
            let e = &mut self.ents[i];
            e.x = f.to.0;
            e.y = f.to.1;
            e.anim.vz = f.z1;
            let (x, y) = (e.x, e.y);
            self.sfx(sfx::S_STOMP, x, y);
            self.land_dust(x, y, f.z1);
            if drop > FALL_SAFE {
                let dmg = ((drop - FALL_SAFE) * 9.0).round() as i32 + 1;
                if i == 0 {
                    self.msg("You land hard.", C_WARN);
                }
                self.damage(i, dmg, false);
            }
            if f.thrown && !self.ents[i].dead && self.knockable(i) {
                self.knock_down(i, if i == 0 { 1.3 } else { 1.7 });
            }
        }
    }

    /// A puff of dust where someone comes down.
    fn land_dust(&mut self, x: f32, y: f32, z: f32) {
        for k in 0..6 {
            let a = k as f32 / 6.0 * std::f32::consts::TAU;
            self.blast.bits.push(blast::Bit {
                p: [x, y, z + 0.1],
                v: [a.cos() * 1.4, a.sin() * 1.4, 0.3],
                t: 0.0,
                life: 0.7,
                k: blast::BIT_DUST,
                col: 0x8a7a60ff,
                s: 0.22,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready() -> Game {
        let mut g = Game::new(1997);
        g.create("Leaper", false, 0, "warrior", [0, 0, 0]);
        g.update(1.0 / 60.0);
        g
    }

    fn settle(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            g.update(1.0 / 60.0);
        }
    }

    #[test]
    fn a_leap_clears_the_powder_yards_berm() {
        let mut g = ready();
        // stood just inside the yard's south berm, facing out over it
        let (x0, _, x1, y1) = g.map.yard.inner;
        let x = (x0 + x1) / 2 + 4;
        let berm = y1;
        assert_eq!(g.map.obj(x, berm), O_SANDBAG);
        g.ents[0].x = x as f32;
        g.ents[0].y = (berm - 1) as f32;
        g.ents[0].path.clear();
        g.ents[0].dir8 = 4; // (0, 1): south
        settle(&mut g, 0.3);
        g.jump();
        assert!(g.flight(g.ents[0].id).is_some(), "in the air");
        let mut top = 0.0f32;
        for _ in 0..90 {
            g.update(1.0 / 60.0);
            top = top.max(g.ents[0].anim.vz);
        }
        assert_eq!(g.ents[0].tile(), (x, berm + 1), "landed beyond the berm");
        assert!(top > g.map.surface(x, berm) + 0.7, "rose over it: {top}");
        assert!(g.flight(g.ents[0].id).is_none());
    }

    #[test]
    fn a_leap_does_not_go_through_a_wall() {
        let mut g = ready();
        let &(wx, wy, _) = g.map.yard.walls.first().unwrap();
        g.ents[0].x = wx as f32;
        g.ents[0].y = (wy + 1) as f32;
        g.ents[0].path.clear();
        g.ents[0].dir8 = 0; // (0, -1): north, into the test wall
        settle(&mut g, 0.3);
        g.jump();
        settle(&mut g, 1.5);
        assert_eq!(g.ents[0].tile(), (wx, wy + 1), "a hop on the spot");
    }

    #[test]
    fn a_blast_throws_folk_and_they_come_down() {
        let mut g = ready();
        let (x0, y0, x1, y1) = g.map.yard.inner;
        let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
        g.ents[0].x = cx as f32;
        g.ents[0].y = cy as f32;
        g.ents[0].path.clear();
        settle(&mut g, 0.2);
        let hp = g.ents[0].hp;
        let z = g.map.surface(cx, cy) + 0.4;
        g.boom(
            [cx as f32 - 1.0, cy as f32, z],
            blast::POW_FLASK,
            false,
            true,
        );
        assert!(g.flight(g.ents[0].id).is_some(), "thrown");
        settle(&mut g, 2.0);
        assert!(g.ents[0].x > cx as f32 + 0.5, "away from the blast");
        assert!(g.ents[0].hp < hp);
        assert!(g.flight(g.ents[0].id).is_none());
    }
}
