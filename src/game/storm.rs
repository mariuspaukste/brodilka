//! What a storm does, beyond the rain: the **lightning** strikes, and some
//! storms bring **hail**.
//!
//! - **Lightning**: every so often in a storm a bolt comes down near the
//!   player, and it seeks what stands tallest: a lone tree, a lamp post, a
//!   flag, a tower's top, the test walls, and whoever stands in the open (the
//!   more surely in mail or plate). Where it strikes it bursts like a keg of
//!   powder, smaller, throwing what lies about and setting it alight (a
//!   struck tree splits, burns and stands black after), and whoever it
//!   strikes is hurt sorely and thrown down. Rain soon beats the fire down.
//! - **Hail**: a storm may come with hail: stones of ice drumming down,
//!   bouncing off the ground and the roofs and lying a moment before they
//!   melt. They batter whoever is out in it (a helm helps), and break
//!   bottles left out.
use super::*;

/// A bolt of lightning, as drawn: where it struck and how long ago.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    pub p: [f32; 3],
    pub t: f32,
    pub seed: u32,
}
/// how long a bolt is seen
pub const STRIKE_T: f32 = 0.35;

/// The storm's doings.
#[derive(Default)]
pub struct Storms {
    pub strikes: Vec<Strike>,
    next: f32,
    hail_hurt: f32,
    hail_told: f32,
    hail_snd: f32,
    seed: u32,
}

impl Storms {
    fn rnd(&mut self) -> f32 {
        let mut x = self.seed.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

impl Game {
    /// How hard it hails now, 0 (not at all) to 1.
    pub fn hailing(&self) -> f32 {
        let (w, k) = self.weather();
        if w != sky::Weather::Storm {
            return 0.0;
        }
        if self.dev.hail {
            return k;
        }
        // some storms bring hail, for a stretch in their middle
        let slot = (self.time / (crate::sim::DAY / 2.0)).floor() as i64;
        let f = (self.time / (crate::sim::DAY / 2.0)).fract();
        let h = ((slot.wrapping_mul(2654435761) ^ 0x51ed) % 1000) as f32 / 1000.0;
        if h < 0.35 && (0.25..0.6).contains(&f) {
            k * ((f - 0.25).min(0.6 - f) / 0.05).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Is the player out under the sky (not under a roof or in the deep)?
    fn under_sky(&self) -> bool {
        let (x, y) = self.ents[0].tile();
        self.map.building_at(x, y).is_none() && !self.map.below(x, y) && !self.map.in_void(x, y)
    }

    pub(super) fn storm_tick(&mut self, dt: f32) {
        for s in self.storm.strikes.iter_mut() {
            s.t += dt;
        }
        self.storm.strikes.retain(|s| s.t < 3.0);
        if self.storm.seed == 0 {
            self.storm.seed = self.seed ^ 0x7b0_17;
            self.storm.next = 4.0;
        }
        let (w, k) = self.weather();
        let (px, py) = self.ents[0].tile();
        let open = !self.map.below(px, py) && !self.map.in_void(px, py);
        if w == sky::Weather::Storm && k > 0.5 && open && self.sleep.is_none() {
            self.storm.next -= dt;
            if self.storm.next <= 0.0 {
                self.storm.next = 6.0 + self.storm.rnd() * 12.0;
                self.lightning();
            }
        }
        // in a storm, leaves and chaff blow across the view
        if w == sky::Weather::Storm && k > 0.4 && open {
            self.blown_leaves(dt, k);
        }
        let hail = self.hailing();
        if hail > 0.0 && open {
            self.hail_tick(dt, hail);
        }
    }

    /// A bolt comes down near the player, on what stands tallest.
    pub fn lightning(&mut self) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let mut best: Option<((i32, i32), f32)> = None;
        for _ in 0..14 {
            let a = self.storm.rnd() * std::f32::consts::TAU;
            let r = 4.0 + self.storm.rnd() * 18.0;
            let (x, y) = (
                (px + a.cos() * r).round() as i32,
                (py + a.sin() * r).round() as i32,
            );
            if !inb(x, y) || self.map.realm(x, y) != self.map.realm(px as i32, py as i32) {
                continue;
            }
            let c = blast::column(&self.map, x, y);
            if c.void {
                continue;
            }
            let ground = self.map.surface(x, y);
            let o = self.map.obj(x, y);
            let tall = match o {
                O_TREE | O_BIGTREE => 3.0,
                O_LAMP | O_FLAGPOLE | O_STATUE => 3.5,
                O_LIGHTHOUSE => 6.0,
                _ => (c.top - ground).max(0.0),
            } + self.storm.rnd() * 1.5;
            if best.is_none_or(|(_, b)| tall > b) {
                best = Some(((x, y), tall));
            }
        }
        // and the player, out in the open, the more surely in metal
        let metal = matches!(
            self.pl.armor.as_ref().map(|a| a.def().id),
            Some("chainmail") | Some("platemail") | Some("ringmail") | Some("mythrilmail")
        );
        if self.under_sky() && !self.pl.ghost {
            let odds = if metal { 0.16 } else { 0.05 };
            if self.storm.rnd() < odds {
                best = Some((self.ents[0].tile(), 99.0));
            }
        }
        let Some(((x, y), _)) = best else {
            return;
        };
        self.strike_at(x, y);
    }

    /// Lightning strikes tile (x, y).
    pub fn strike_at(&mut self, x: i32, y: i32) {
        let c = blast::column(&self.map, x, y);
        let ground = self.map.surface(x, y);
        let o = self.map.obj(x, y);
        let top = match o {
            O_TREE | O_BIGTREE => ground + 3.5,
            O_LAMP | O_FLAGPOLE => ground + 2.8,
            _ => c.top.max(ground),
        };
        let seed = self.storm.rnd().to_bits();
        self.storm.strikes.push(Strike {
            p: [x as f32, y as f32, top],
            t: 0.0,
            seed,
        });
        self.sfx(sfx::S_ZAP, x as f32, y as f32);
        // whoever it strikes
        for i in 0..self.ents.len() {
            if self.ents[i].dead || self.ents[i].tile() != (x, y) || self.ents[i].fl > 0 {
                continue;
            }
            if i == 0 {
                if self.pl.ghost {
                    continue;
                }
                self.msg("Thou art struck by lightning!", C_WARN);
                self.shake = 1.5;
            }
            if matches!(self.ents[i].k, EK::Player | EK::Mon(_)) {
                let dmg = self.rng.range(18, 32);
                self.damage(i, dmg, false);
            }
        }
        // a struck tree splits and burns
        if o == O_TREE && self.map.style[idx(x, y)] & 0x7f != 1 {
            let i = idx(x, y);
            for k in 0..3 {
                let a = k as f32 * 2.1 + self.storm.rnd();
                let mut b = blast::Body::new(
                    0,
                    blast::BK::Log,
                    [x as f32, y as f32, ground + 1.5 + k as f32 * 0.6],
                );
                b.half[0] = 0.5 + self.storm.rnd() * 0.4;
                b = b.lying([a.cos(), a.sin(), 0.5]);
                b.knock(
                    [a.cos() * 3.0, a.sin() * 3.0, 3.0],
                    [self.storm.rnd() * 6.0, 4.0, 0.0],
                );
                self.blast.add_body(b);
            }
            self.ignite(x, y, false);
            if let Some(f) = self.blaze.burning.iter_mut().find(|f| f.x == x && f.y == y) {
                f.heat = 1.0;
            }
            let _ = i;
        }
        self.boom([x as f32, y as f32, top], 0.3, false, true);
    }

    /// Leaves and chaff flying on a storm's wind, across what the screen
    /// shows, low over the ground and tumbling.
    fn blown_leaves(&mut self, dt: f32, k: f32) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (wx, wy) = self.wind_way();
        let z = self.zoom.max(0.3);
        let (dw, sh) = (self.w / (64.0 * z) + 1.0, self.h / (32.0 * z) + 3.0);
        let n = (28.0 * k * dt + self.storm.rnd()) as usize;
        for _ in 0..n {
            let d = (self.storm.rnd() - 0.5) * 2.0 * dw;
            let s = (self.storm.rnd() - 0.5) * 2.0 * sh;
            let (x, y) = (px + (s + d) / 2.0 - wx * 6.0, py + (s - d) / 2.0 - wy * 6.0);
            let (tx, ty) = (x.round() as i32, y.round() as i32);
            if !inb(tx, ty) {
                continue;
            }
            let ground = self.map.surface(tx, ty);
            let r = self.storm.rnd();
            let col = [0x4a6a2aff, 0x8a6a2aff, 0x6a4a22ff, 0x9a8a4aff][(r * 4.0) as usize % 4];
            self.blast.bits.push(blast::Bit {
                p: [x, y, ground + 0.5 + r * 2.0],
                v: [wx * (7.0 + r * 4.0), wy * (7.0 + r * 4.0), 1.5 + r],
                t: 0.0,
                life: 2.0 + r,
                k: blast::BIT_LEAF,
                col,
                s: 0.035,
            });
        }
    }

    /// The hail drums down about the player.
    fn hail_tick(&mut self, dt: f32, k: f32) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (wx, wy) = self.wind_way();
        // the stones, about the screen
        // (over what the screen shows: across it runs x - y, down it x + y)
        let z = self.zoom.max(0.3);
        let (dw, sh) = (self.w / (64.0 * z) + 1.0, self.h / (32.0 * z) + 3.0);
        let n = (150.0 * k * dt + self.storm.rnd()) as usize;
        for _ in 0..n {
            let d = (self.storm.rnd() - 0.5) * 2.0 * dw;
            let s = (self.storm.rnd() - 0.5) * 2.0 * sh + 2.0;
            let (x, y) = (px + (s + d) / 2.0, py + (s - d) / 2.0);
            let (tx, ty) = (x.round() as i32, y.round() as i32);
            if !inb(tx, ty) {
                continue;
            }
            let top = blast::column(&self.map, tx, ty)
                .top
                .max(self.map.surface(tx, ty));
            let life = 1.4 + self.storm.rnd() * 1.6;
            let r = self.storm.rnd();
            self.blast.bits.push(blast::Bit {
                p: [x, y, top + 7.0 + r * 3.0],
                v: [wx * 2.0, wy * 2.0, -15.0 - r * 4.0],
                t: 0.0,
                life,
                k: blast::BIT_HAIL,
                col: 0xe8f0f8ff,
                s: 0.03 + r * 0.025,
            });
        }
        // the rattle of it
        self.storm.hail_snd -= dt;
        if self.storm.hail_snd <= 0.0 {
            self.storm.hail_snd = 0.45;
            self.sfx(sfx::S_HAIL, px, py);
        }
        // it batters whoever is out in it
        self.storm.hail_hurt -= dt;
        self.storm.hail_told -= dt;
        if self.storm.hail_hurt <= 0.0 {
            self.storm.hail_hurt = 3.0 - k;
            if self.under_sky() && !self.pl.ghost && self.sleep.is_none() {
                let helm = self.pl.ar() > 20;
                let dmg = if helm { 1 } else { self.rng.range(1, 3) };
                if self.storm.hail_told <= 0.0 {
                    self.storm.hail_told = 12.0;
                    self.msg("Hailstones batter you! Get under a roof!", C_WARN);
                }
                self.damage(0, dmg, false);
            }
            // and breaks bottles left out
            for b in self.blast.bodies.iter_mut() {
                if b.k == blast::BK::Bottle && self.storm.rnd() < 0.08 * k {
                    b.knock([0.0, 0.0, -6.0], [3.0, 0.0, 0.0]);
                    b.hit = 9.0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stormy() -> Game {
        let mut g = Game::new(1997);
        g.create("Rainmaker", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Storm);
        g.update(1.0 / 60.0);
        g
    }

    #[test]
    fn lightning_splits_a_tree_and_sets_it_burning() {
        let mut g = stormy();
        let (sx, sy) = g.map.start;
        let (x, y) = (0..3600)
            .map(|k| (sx - 30 + k % 60, sy - 30 + k / 60))
            .find(|&(x, y)| g.map.obj(x, y) == O_TREE && g.map.style[idx(x, y)] & 0x7f != 1)
            .expect("a tree near the town");
        let logs = g.blast.bodies.len();
        // (no bucket brigade putting it out)
        g.blaze.brigade_t = f32::MAX;
        g.strike_at(x, y);
        assert!(g.blast.bodies.len() >= logs + 3, "it split");
        assert!(g.blaze.at(x, y).is_some(), "it burns");
        assert_eq!(g.storm.strikes.len(), 1);
        for _ in 0..(60 * 60) {
            g.update(1.0 / 60.0);
        }
        assert_eq!(g.map.style[idx(x, y)] & 0x7f, 1, "a black snag");
    }

    #[test]
    fn a_storm_strikes_now_and_then() {
        let mut g = stormy();
        let mut n = 0;
        for _ in 0..(60 * 60) {
            g.update(1.0 / 60.0);
            n += g.storm.strikes.iter().filter(|s| s.t == 1.0 / 60.0).count();
        }
        assert!((2..=12).contains(&n), "{n} strikes in a minute");
    }

    #[test]
    fn hail_falls_and_batters_whoever_is_out() {
        let mut g = stormy();
        g.dev.hail = true;
        // out in the open
        let (sx, sy) = g.map.start;
        g.ents[0].x = sx as f32;
        g.ents[0].y = sy as f32;
        let hp = g.ents[0].hp;
        g.dev.god = false;
        for _ in 0..(60 * 10) {
            g.update(1.0 / 60.0);
            if g.ents[0].hp < hp {
                break;
            }
        }
        assert!(g.blast.bits.iter().any(|b| b.k == blast::BIT_HAIL));
        assert!(g.ents[0].hp < hp || g.pl.ghost, "battered");
    }
}
