//! **Earthquakes.** Seldom, the ground heaves. For some seconds everything
//! shakes: the view, and every loose thing about (kegs walk and topple,
//! bottles dance off their trestles and break), folk are thrown off their
//! feet and cry out. Near its heart, houses give: the tall ones first (the
//! Hives' towers, storey on storey), their roofs and upper floors coming
//! down in a roar of brick and dust on whoever is inside, while stone halls
//! stand; trees topple; the Powder Yard's walls crack and fall; and rocks
//! break off the faces of the mountains and come bounding down. The
//! ground is left cracked.
//!
//! It comes of itself once in a long while; the console's `quake` brings
//! one. Like the fires and the tornadoes, its ruin is not saved.
use super::*;
use blast::{Body, BK};

/// One earthquake.
#[derive(Clone, Copy, Debug)]
pub struct Quake {
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub dur: f32,
    pub power: f32,
}

impl Quake {
    /// How hard it shakes now, 0..1: a jolt, the long heaving, dying away.
    pub fn now(&self) -> f32 {
        let k = self.t / self.dur;
        let swell = (k / 0.08).min(1.0);
        let fade = ((1.0 - k) / 0.4).clamp(0.0, 1.0);
        swell * fade * self.power * (0.75 + 0.25 * (self.t * 13.0).sin().abs())
    }
}

/// The quakes, and when one last came.
#[derive(Default)]
pub struct Quakes {
    pub now: Option<Quake>,
    /// the last day looked at for one
    day: i64,
    jolt: f32,
    fell: f32,
    rumble: f32,
    seed: u32,
}

impl Quakes {
    fn rnd(&mut self) -> f32 {
        let mut x = self.seed.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// how far from its heart a quake is felt, and how far it brings houses down
const FELT: f32 = 60.0;
const RUIN: f32 = 22.0;

impl Game {
    /// The ground heaves about (x, y), with `power` (about 1).
    pub fn start_quake(&mut self, x: f32, y: f32, power: f32) {
        if self.quakes.seed == 0 {
            self.quakes.seed = self.seed ^ 0x9ea7_e;
        }
        let dur = 7.0 + power * 6.0;
        self.quakes.now = Some(Quake {
            x,
            y,
            t: 0.0,
            dur,
            power,
        });
        self.msg("The ground heaves under you! An earthquake!", C_WARN);
    }

    pub(super) fn quake_tick(&mut self, dt: f32) {
        // once in a long while, of itself, on land
        let day = crate::sim::Sim::day(self.time);
        if day != self.quakes.day {
            self.quakes.day = day;
            let h = ((day.wrapping_mul(0x5851_f42d) ^ 0x3a7) % 1000) as f32 / 1000.0;
            let (px, py) = self.ents[0].tile();
            if h < 0.02 && self.created && !self.map.in_void(px, py) {
                let (x, y) = (self.ents[0].x + 15.0, self.ents[0].y - 10.0);
                self.start_quake(x, y, 0.8 + h * 10.0);
            }
        }
        let Some(mut q) = self.quakes.now else {
            return;
        };
        q.t += dt;
        if q.t >= q.dur {
            self.quakes.now = None;
            self.msg("The shaking stops.", C_SYS);
            return;
        }
        self.quakes.now = Some(q);
        let s = q.now();
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let far = ((px - q.x).powi(2) + (py - q.y).powi(2)).sqrt();
        let felt = (1.0 - far / FELT).clamp(0.0, 1.0) * s;
        self.shake = self.shake.max(felt * 0.9);
        self.quakes.rumble -= dt;
        if self.quakes.rumble <= 0.0 && felt > 0.05 {
            self.quakes.rumble = 1.3;
            self.sfx(sfx::S_QUAKE, px, py);
        }
        // the jolts: every loose thing about is shaken
        self.quakes.jolt -= dt;
        if self.quakes.jolt <= 0.0 {
            self.quakes.jolt = 0.12;
            for i in 0..self.blast.bodies.len() {
                let (bx, by) = (self.blast.bodies[i].p[0], self.blast.bodies[i].p[1]);
                let f = (1.0 - ((bx - q.x).powi(2) + (by - q.y).powi(2)).sqrt() / FELT)
                    .clamp(0.0, 1.0)
                    * s;
                if f < 0.1 || self.blast.bodies[i].held {
                    continue;
                }
                let kick = [
                    (self.quakes.rnd() - 0.5) * 2.4 * f,
                    (self.quakes.rnd() - 0.5) * 2.4 * f,
                    self.quakes.rnd() * 1.6 * f,
                ];
                let spin = [
                    (self.quakes.rnd() - 0.5) * 6.0 * f,
                    (self.quakes.rnd() - 0.5) * 6.0 * f,
                    0.0,
                ];
                self.blast.bodies[i].knock(kick, spin);
                if self.blast.bodies[i].yard {
                    self.blast.dirty = true;
                }
            }
        }
        // what falls: folk, houses, trees, walls, rocks, a few times a second
        self.quakes.fell -= dt;
        if self.quakes.fell > 0.0 {
            return;
        }
        self.quakes.fell = 0.4;
        // folk thrown off their feet
        for i in 0..self.ents.len() {
            let e = &self.ents[i];
            if e.dead || e.down_t > 0.0 || self.flight(e.id).is_some() {
                continue;
            }
            let f = (1.0 - ((e.x - q.x).powi(2) + (e.y - q.y).powi(2)).sqrt() / FELT)
                .clamp(0.0, 1.0)
                * s;
            if self.quakes.rnd() < f * 0.18 && self.knockable(i) {
                self.knock_down(i, 1.2);
                if let EK::Npc(_) = self.ents[i].k {
                    if self.ents[i].say.t <= 0.0 {
                        let line = *self.rng.pick(&[
                            "The earth! The earth moves!",
                            "Gods, spare us!",
                            "Get out of the houses!",
                            "It's coming down!",
                        ]);
                        self.ents[i].talk(line, 0xffe0c0ff);
                    }
                } else if i == 0 {
                    self.msg("You are thrown off your feet!", C_WARN);
                }
            }
        }
        // houses near its heart give way, the tall ones first
        for h in 0..self.map.buildings.len() {
            let b = &self.map.buildings[h];
            if b.part_of.is_some() || self.map.opened(h) {
                continue;
            }
            let (cx, cy) = (b.x as f32 + b.w as f32 / 2.0, b.y as f32 + b.h as f32 / 2.0);
            if (cx - px).abs() > 40.0 || (cy - py).abs() > 40.0 {
                continue;
            }
            let d = ((cx - q.x).powi(2) + (cy - q.y).powi(2)).sqrt();
            if d > RUIN {
                continue;
            }
            let stone = matches!(
                b.style & 0x7f,
                WALL_CASTLE
                    | WALL_TOWER
                    | WALL_DWARF
                    | WALL_TEMPLE
                    | WALL_MANDAPA
                    | WALL_MOONHALL
                    | WALL_PALACE
                    | WALL_VPALACE
                    | WALL_GOTHIC
                    | WALL_ARENA
            );
            let tall = b.storeys() as f32;
            let odds =
                (1.0 - d / RUIN) * s * (0.03 + 0.05 * (tall - 1.0)) * if stone { 0.2 } else { 1.0 };
            if self.quakes.rnd() < odds {
                self.collapse(h);
            }
        }
        // trees topple, walls crack, rocks fall
        for _ in 0..(10.0 * s) as usize {
            let a = self.quakes.rnd() * std::f32::consts::TAU;
            let r = self.quakes.rnd() * 18.0;
            let (x, y) = (
                (px + a.cos() * r).round() as i32,
                (py + a.sin() * r).round() as i32,
            );
            if !inb(x, y) {
                continue;
            }
            let o = self.map.obj(x, y);
            if o == O_TREE && self.map.res[idx(x, y)] > 0 && self.quakes.rnd() < 0.3 {
                let push = [a.cos() * 2.0, a.sin() * 2.0, 1.0];
                self.tear(x, y, push);
            } else if o == O_TESTWALL {
                self.beat_wall(
                    x,
                    y,
                    25.0 * s,
                    [x as f32 + 0.3, y as f32 + 0.3, self.map.surface(x, y)],
                );
            } else if self.map.tile(x, y) == T_MOUNT && self.quakes.rnd() < 0.4 {
                self.rockfall(x, y);
            }
        }
        // the ground cracks
        if self.quakes.rnd() < s * 0.6 {
            let (x, y) = (
                px + (self.quakes.rnd() - 0.5) * 16.0,
                py + (self.quakes.rnd() - 0.5) * 16.0,
            );
            self.decals.push(Decal {
                x,
                y,
                r: 0.25,
                t: 0.0,
                color: 0x0e0a08ff,
            });
        }
    }

    /// House `h` comes down: its roof and upper floors fall in, in a roar of
    /// brick and dust, on whoever is inside.
    pub fn collapse(&mut self, h: usize) {
        let b = &self.map.buildings[h];
        let (bx, by, bw, bh, st) = (b.x, b.y, b.w, b.h, b.storeys());
        let wall = crate::render::shade(0x9a8a74ff, 0.9);
        self.unroof(h, &|_, _| [0.0, 0.0, -4.0]);
        // brick and plaster from the walls above, down into it and out
        let top = self.map.surface(bx, by) + crate::render::STOREY * st as f32;
        for _ in 0..(bw + bh) {
            let (x, y) = (
                bx as f32 + self.quakes.rnd() * bw as f32,
                by as f32 + self.quakes.rnd() * bh as f32,
            );
            let mut b = Body::new(0, BK::Brick, [x, y, top]);
            b.col = wall;
            let a = self.quakes.rnd() * 6.3;
            b = b.lying([a.cos(), a.sin(), 0.5]);
            b.knock([a.cos() * 1.5, a.sin() * 1.5, -1.0], [5.0, -3.0, 2.0]);
            b.yard = true;
            self.blast.add_body(b);
        }
        for k in 0..16 {
            let a = k as f32 * 0.4;
            self.blast.bits.push(blast::Bit {
                p: [
                    bx as f32 + bw as f32 / 2.0,
                    by as f32 + bh as f32 / 2.0,
                    top * 0.5,
                ],
                v: [a.cos() * 2.5, a.sin() * 2.5, 1.0],
                t: 0.0,
                life: 3.5,
                k: blast::BIT_DUST,
                col: 0x8a7a64ff,
                s: 0.9,
            });
        }
        // whoever is inside is struck by what falls
        for i in 0..self.ents.len() {
            let (ex, ey) = self.ents[i].tile();
            if ex >= bx && ex < bx + bw && ey >= by && ey < by + bh && !self.ents[i].dead {
                if i == 0 {
                    self.msg("The house comes down on you!", C_WARN);
                }
                if matches!(self.ents[i].k, EK::Player | EK::Mon(_)) {
                    let dmg = self.rng.range(8, 20);
                    self.damage(i, dmg, false);
                }
                if self.knockable(i) && !self.ents[i].dead {
                    self.knock_down(i, 2.0);
                }
            }
        }
        self.sfx(sfx::S_RUBBLE, bx as f32, by as f32);
        self.sfx(sfx::S_BOOM, bx as f32, by as f32);
    }

    /// A rock breaks off the mountain face at (x, y) and bounds down onto
    /// the open ground beside it.
    fn rockfall(&mut self, x: i32, y: i32) {
        let Some(&(dx, dy)) = DIRS.iter().find(|&&(dx, dy)| {
            let (nx, ny) = (x + dx, y + dy);
            self.map.tile(nx, ny) != T_MOUNT && self.map.passable(nx, ny)
        }) else {
            return;
        };
        let top = self.map.surface(x, y) + 1.5;
        let mut b = Body::new(0, BK::Block, [x as f32, y as f32, top]);
        let s = 0.15 + self.quakes.rnd() * 0.25;
        b.half = [s * 1.2, s, s * 0.9];
        b.mass = 120.0 * s * s * s + 2.0;
        b.col = 0x6a645cff;
        b.knock([dx as f32 * 3.0, dy as f32 * 3.0, 1.0], [4.0, 6.0, 1.0]);
        self.blast.add_body(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quake_in_velaquara_brings_towers_down_and_throws_folk_about() {
        let mut g = Game::new(1997);
        g.create("Atlas", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        // in the middle of the Hives
        g.ents[0].x = 180.0;
        g.ents[0].y = 857.0;
        g.ents[0].path.clear();
        g.update(1.0 / 60.0);
        g.start_quake(181.0, 858.0, 1.2);
        let mut downs = 0;
        for _ in 0..(16 * 60) {
            g.update(1.0 / 60.0);
            downs = downs.max(g.ents.iter().filter(|e| e.down_t > 0.0).count());
        }
        let fell = (0..g.map.buildings.len())
            .filter(|&h| g.map.opened(h))
            .count();
        assert!(fell >= 1, "a house came down");
        assert!(downs >= 2, "folk thrown off their feet: {downs}");
        assert!(g.quakes.now.is_none(), "it is over");
    }
}
