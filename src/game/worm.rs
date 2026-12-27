//! The worms of the Burning Sea (`world/erg.rs`), and the spice.
//!
//! What walks on the open sand is **heard**. Running is loud and riding
//! louder, walking is quiet, standing still is nothing; on rock, on salt,
//! in a city or a camp nobody hears anything. Heard long enough, and
//! something comes: a ridge in the sand, a long way off, straight for
//! thee. Get on to rock, or stand quite still, or play it something slow,
//! and it loses interest. Otherwise the ground boils for a moment, which is
//! the time there is to be somewhere else, and it comes up.
//!
//! Where a worm has turned the sand **emberspice** blooms: walk over it to
//! gather it. A little of it lies about from worms gone by, new each day.
//! It sells dear, and a pinch on the tongue clears the head and the eyes.
use super::*;
use crate::sim::DAY;

/// how fast one goes under the sand, in tiles a second
const PACE: f32 = 6.4;
/// how long the sand boils before it comes up, and how long it is up
pub const BOIL: f32 = 1.25;
pub const LEAP: f32 = 3.2;
/// how far it goes from where it comes up to where it goes down
pub const SPAN: f32 = 7.0;
/// how many rings there are to it
pub const RINGS: usize = 20;
/// how much of the leap lies between one ring and the next
pub const LAG: f32 = 0.055;

/// Some spice on the sand; `n` pinches of it.
#[derive(Clone, Copy, Debug)]
pub struct Spice {
    pub x: f32,
    pub y: f32,
    pub n: u8,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    /// under the sand, after what it heard; and for how long it has not
    /// heard it
    Hunt(f32),
    /// under the sand, going away
    Leave(f32),
    /// coming up, or up, for this long
    Rise(f32),
}
#[derive(Clone, Debug)]
pub struct Worm {
    pub x: f32,
    pub y: f32,
    /// the way it is going
    pub dx: f32,
    pub dy: f32,
    pub way: Way,
    /// where the sand has been heaved up behind it, the newest last
    pub trail: Vec<(f32, f32)>,
    bit: bool,
    rumble: f32,
}
#[derive(Default)]
pub struct Worms {
    /// how loud it has been lately, 0..1: at 1 something comes
    pub noise: f32,
    pub worm: Option<Worm>,
    pub spice: Vec<Spice>,
    day: Option<i64>,
    rest: f32,
    warned: u8,
    /// where the player was when last listened to
    at: (f32, f32),
}

impl Worm {
    /// How far along its leap ring `k` is (0 the head): 0 as it leaves the
    /// sand, 1 as it goes back in; None while it is under it.
    pub fn along(&self, k: usize) -> Option<f32> {
        let Way::Rise(t) = self.way else {
            return None;
        };
        let u = (t - BOIL) / (LEAP * 0.5) - k as f32 * LAG;
        (0.0..=1.0).contains(&u).then_some(u)
    }
}

impl Game {
    /// Where the player is heard by what is under the sand.
    fn on_worm_sand(&self) -> bool {
        let (x, y) = self.ents[0].tile();
        self.map.worm_sand(x, y) && self.ents[0].fl == 0 && !self.pl.ghost
    }

    /// The spice that lies about, a day's worth.
    fn strew_spice(&mut self, day: i64) {
        self.worms.day = Some(day);
        self.worms.spice.clear();
        let mut rng = Rng::new((day as u64).wrapping_mul(0x9e37_79b9) ^ self.seed as u64);
        for _ in 0..46 {
            let (x, y) = (
                rng.range(10, W - 10),
                rng.range(
                    crate::world::erg::ERG_Y0 + 8,
                    crate::world::erg::ERG_END - 8,
                ),
            );
            for j in 0..rng.range(2, 5) {
                let a = j as f32 * 2.4;
                let r = 0.6 + j as f32 * 0.35;
                self.bloom(x as f32 + a.cos() * r, y as f32 + a.sin() * r, 1);
            }
        }
    }
    fn bloom(&mut self, x: f32, y: f32, n: u8) {
        let (tx, ty) = (x.round() as i32, y.round() as i32);
        if self.map.worm_sand(tx, ty) && self.map.passable(tx, ty) {
            self.worms.spice.push(Spice { x, y, n });
        }
    }

    pub(super) fn worm_tick(&mut self, dt: f32) {
        let (px, py) = self.ents[0].tile();
        if !self.map.in_erg(px, py) {
            if self.worms.worm.is_some() || self.worms.noise > 0.0 {
                self.worms.worm = None;
                self.worms.noise = 0.0;
            }
            return;
        }
        let day = (self.time / DAY).floor() as i64;
        if self.worms.day != Some(day) {
            self.strew_spice(day);
        }
        self.gather_spice();
        self.listen(dt);
        self.worms.rest = (self.worms.rest - dt).max(0.0);
        if let Some(mut w) = self.worms.worm.take() {
            if self.worm_goes(&mut w, dt) {
                self.worms.worm = Some(w);
            }
        } else if self.worms.noise >= 1.0 && self.worms.rest <= 0.0 {
            self.wake_worm();
        }
    }

    fn gather_spice(&mut self) {
        if self.pl.ghost {
            return;
        }
        let (x, y) = (self.ents[0].x, self.ents[0].y);
        let mut got = 0;
        self.worms.spice.retain(|s| {
            let near = (s.x - x).hypot(s.y - y) < 0.95;
            got += if near { s.n as u32 } else { 0 };
            !near
        });
        if got > 0 {
            self.pl.add(Item::new(item_idx("emberspice"), got));
            self.float(x, y, &format!("+{got} spice"), 0xffb040ff);
            self.sfx(sfx::S_COIN, x, y);
            self.touch_ui();
        }
    }

    /// How loud the player is on the sand.
    fn listen(&mut self, dt: f32) {
        let e = &self.ents[0];
        let going = (e.x - self.worms.at.0).hypot(e.y - self.worms.at.1) > 0.4 * dt;
        self.worms.at = (e.x, e.y);
        let playing = matches!(self.pl.action, Action::Play { .. });
        let rate = if !self.on_worm_sand() || playing {
            -0.4
        } else if !going {
            -0.18
        } else if self.pl.riding {
            0.14
        } else if e.running {
            0.085
        } else if self.pl.hidden {
            -0.05
        } else {
            0.012
        };
        let w = &mut self.worms;
        w.noise = (w.noise + rate * dt).clamp(0.0, 1.0);
        let at = if w.worm.is_some() {
            3
        } else if w.noise > 0.8 {
            2
        } else if w.noise > 0.45 {
            1
        } else if w.noise < 0.1 {
            0
        } else {
            w.warned
        };
        if at > w.warned && at < 3 {
            self.msg(
                [
                    "The sand hums, very faintly, under thy feet.",
                    "The humming is louder. Somewhere out there, something has turned to listen.",
                ][at as usize - 1],
                C_WARN,
            );
        }
        self.worms.warned = at;
    }

    /// One has heard, a long way off.
    fn wake_worm(&mut self) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let a = self.rng.f() * std::f32::consts::TAU;
        let far = 26.0;
        self.worms.worm = Some(Worm {
            x: px + a.cos() * far,
            y: py + a.sin() * far,
            dx: -a.cos(),
            dy: -a.sin(),
            way: Way::Hunt(0.0),
            trail: vec![],
            bit: false,
            rumble: 0.0,
        });
        self.msg(
            "Far off a dune gets up and moves. It is coming this way. Stone! Or stand still!",
            C_WARN,
        );
    }
    /// The console's: heard, whatever one does.
    pub(super) fn call_worm(&mut self) -> String {
        if !self.on_worm_sand() {
            return "! stand on the open sand of the Burning Sea first (tp zafaran, and walk out)"
                .into();
        }
        self.worms.noise = 1.0;
        self.wake_worm();
        "it has heard thee".into()
    }

    /// The worm goes on its way; false once it is gone.
    fn worm_goes(&mut self, w: &mut Worm, dt: f32) -> bool {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let far = (w.x - px).hypot(w.y - py);
        w.rumble -= dt;
        match w.way {
            Way::Hunt(lost) => {
                let heard = self.on_worm_sand() && self.worms.noise > 0.42;
                let lost = if heard { 0.0 } else { lost + dt };
                w.way = Way::Hunt(lost);
                if lost > 3.5 {
                    w.way = Way::Leave(0.0);
                    self.msg(
                        "The ridge in the sand slows, and turns, and goes away. It has lost thee.",
                        C_GOOD,
                    );
                } else if far < 1.3 && heard {
                    w.way = Way::Rise(0.0);
                    self.msg("The sand boils under thee!", C_WARN);
                    self.sfx(sfx::S_QUAKE, px, py);
                    return true;
                }
                // it turns no faster than a thing that long can
                let (tx, ty) = ((px - w.x) / far.max(0.1), (py - w.y) / far.max(0.1));
                let k = (dt * 2.6).min(1.0);
                let (dx, dy) = (w.dx + (tx - w.dx) * k, w.dy + (ty - w.dy) * k);
                let l = dx.hypot(dy).max(0.01);
                (w.dx, w.dy) = (dx / l, dy / l);
                self.worm_slides(w, dt, far);
            }
            Way::Leave(t) => {
                w.way = Way::Leave(t + dt);
                self.worm_slides(w, dt, far);
                if t > 6.0 {
                    self.worms.rest = 20.0;
                    self.worms.noise = 0.0;
                    return false;
                }
            }
            Way::Rise(t) => {
                let now = t + dt;
                w.way = Way::Rise(now);
                self.shake = self
                    .shake
                    .max(if now < BOIL { 0.35 } else { 0.7 } * (1.0 - far / 18.0).max(0.0));
                if now >= BOIL && !w.bit {
                    w.bit = true;
                    self.sfx(sfx::S_ROAR, w.x, w.y);
                    self.sfx(sfx::S_QUAKE, w.x, w.y);
                    self.worm_bites(w.x, w.y);
                    for j in 0..14 {
                        let a = j as f32 * 2.4;
                        let r = 0.9 + j as f32 * 0.2;
                        self.bloom(w.x + a.cos() * r, w.y + a.sin() * r, 1 + (j % 3 == 0) as u8);
                    }
                }
                if now >= BOIL + LEAP * 0.5 * (1.0 + RINGS as f32 * LAG) {
                    let (x, y) = (w.x + w.dx * SPAN, w.y + w.dy * SPAN);
                    for j in 0..8 {
                        let a = j as f32 * 2.4;
                        let r = 0.7 + j as f32 * 0.26;
                        self.bloom(x + a.cos() * r, y + a.sin() * r, 1);
                    }
                    self.msg(
                        "It goes down again, for what seems a long while. Where it was, the sand is turning the colour of embers.",
                        C_LORE,
                    );
                    self.worms.rest = 26.0;
                    self.worms.noise = 0.0;
                    return false;
                }
            }
        }
        true
    }

    /// Along under the sand, heaving it up.
    fn worm_slides(&mut self, w: &mut Worm, dt: f32, far: f32) {
        // (rock turns it: it goes round, slowly)
        let at = |x: f32, y: f32| self.map.worm_sand(x.round() as i32, y.round() as i32);
        let free = at(w.x + w.dx * 0.8, w.y + w.dy * 0.8) || !at(w.x, w.y);
        if free {
            w.x += w.dx * PACE * dt;
            w.y += w.dy * PACE * dt;
        } else {
            (w.dx, w.dy) = (w.dx * 0.94 - w.dy * 0.34, w.dy * 0.94 + w.dx * 0.34);
        }
        let new = w
            .trail
            .last()
            .is_none_or(|p| (p.0 - w.x).hypot(p.1 - w.y) > 0.55);
        if new {
            w.trail.push((w.x, w.y));
            if w.trail.len() > 16 {
                w.trail.remove(0);
            }
        }
        if w.rumble <= 0.0 && far < 24.0 {
            w.rumble = 1.5;
            self.sfx(sfx::S_QUAKE, w.x, w.y);
        }
        self.shake = self.shake.max(0.3 * (1.0 - far / 14.0).max(0.0));
    }

    /// What was standing where it came up.
    fn worm_bites(&mut self, x: f32, y: f32) {
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            if !e.dead && matches!(e.k, EK::Mon(_)) && e.pet == 0 && e.dist(x, y) < 1.7 {
                self.kill_mon(i, false);
            }
        }
        let near = self.ents[0].dist(x, y);
        if near < 1.75 && self.on_worm_sand() {
            // (it has a wide mouth, and is not careful with it: more than
            // half of whoever it is, armour or none)
            let armour = 1.0 + self.pl.ar() as f32 * 0.015;
            let d = self.ents[0].mhp as f32 * (0.68 - near * 0.12) * armour;
            self.msg("It comes up under thee, all teeth!", C_WARN);
            self.damage_player(d as i32);
        } else if near < 4.5 {
            self.msg("It comes up where thou wast.", C_GOOD);
        }
    }

    /// A pinch upon the tongue.
    pub(super) fn taste_spice(&mut self) {
        if !self.pl.take(item_idx("emberspice"), 1) {
            return;
        }
        self.pl.nightsight = self.pl.nightsight.max(90.0);
        let p = self.pm();
        p.mana = (p.mana + 14).min(p.mmana);
        self.msg(
            "Cinnamon, and iron, and then every edge in the world is sharp. For a moment thou knowest what thou art about to think.",
            C_GOOD,
        );
        self.hud_ver += 1;
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out_on_the_sand() -> Game {
        let mut g = Game::new(640);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let (x, y) = (crate::world::erg::ERG_Y0..crate::world::erg::ERG_END)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .find(|&(x, y)| {
                (-6..=6).all(|dy| {
                    (-6..=6)
                        .all(|dx| g.map.worm_sand(x + dx, y + dy) && g.map.passable(x + dx, y + dy))
                })
            })
            .expect("open sand");
        g.dev_tp(x, y);
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        g
    }

    /// to and fro, on the spot
    fn pace(g: &mut Game, n: usize) {
        g.ents[0].x += if n % 2 == 0 { 0.1 } else { -0.1 };
    }

    #[test]
    fn a_worm_comes_to_one_who_runs_and_leaves_spice_behind_it() {
        let mut g = out_on_the_sand();
        g.worm_tick(0.03);
        for n in 0..30 * 20 {
            pace(&mut g, n);
            g.ents[0].running = true;
            g.worm_tick(1.0 / 30.0);
            if g.worms.worm.is_some() {
                break;
            }
        }
        assert!(g.worms.worm.is_some(), "it hears");
        // (from a side with no rock in the way: rock would turn it)
        let (px, py) = (g.ents[0].x, g.ents[0].y);
        let (a, far) = (0..32)
            .map(|k| k as f32 * std::f32::consts::TAU / 32.0)
            .map(|a| {
                let open = |r: &i32| {
                    let r = *r as f32;
                    let (x, y) = (px + a.cos() * r, py + a.sin() * r);
                    g.map.worm_sand(x.round() as i32, y.round() as i32)
                };
                (a, (1..=26).take_while(open).count())
            })
            .max_by_key(|v| v.1)
            .unwrap();
        let w = g.worms.worm.as_mut().unwrap();
        (w.x, w.y) = (px + a.cos() * far as f32, py + a.sin() * far as f32);
        (w.dx, w.dy) = (-a.cos(), -a.sin());
        let hp = g.ents[0].hp;
        g.worms.spice.clear();
        for n in 0..30 * 25 {
            pace(&mut g, n);
            g.ents[0].running = true;
            g.worm_tick(1.0 / 30.0);
            if g.worms.worm.is_none() {
                break;
            }
        }
        assert!(g.worms.worm.is_none());
        assert!(
            g.ents[0].hp < hp && g.ents[0].hp > 0,
            "{} of {hp}",
            g.ents[0].hp
        );
        let had = g.pl.count(item_idx("emberspice"));
        assert!(g.worms.spice.len() + had as usize > 6, "spice blooms");
        let mana = g.ents[0].mana;
        g.pl.add(Item::new(item_idx("emberspice"), 1));
        g.taste_spice();
        assert!(g.pl.nightsight > 60.0 && g.ents[0].mana >= mana);
    }

    #[test]
    fn standing_still_or_a_tune_sends_it_away() {
        for tune in [false, true] {
            let mut g = out_on_the_sand();
            g.call_worm();
            let hp = g.ents[0].hp;
            for n in 0..30 * 30 {
                // (to stand still is only safe if one does it soon enough)
                if tune && n < 30 {
                    pace(&mut g, n);
                }
                g.ents[0].running = tune && n < 30;
                if tune && n >= 30 {
                    g.pl.action = Action::Play { t: 1.0 };
                }
                g.worm_tick(1.0 / 30.0);
            }
            assert!(g.worms.worm.is_none() && g.ents[0].hp == hp, "tune {tune}");
        }
    }
}
