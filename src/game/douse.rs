//! Putting fires out (`blaze.rs`): water thrown on them.
//!
//! - **A bucket** (the provisioners sell them): use it and tap water, a
//!   well or a fountain to fill it; use it again and tap the fire to throw
//!   it. The water flies in a spray and beats the flames down where it
//!   lands (a tile that was only catching goes out; one blazing is cooled),
//!   and puts out a powder keg's fuse.
//! - **The bucket brigade**: in a town, when fire breaks out, the townsfolk
//!   about run to it with water, a few at a time, each throwing on the
//!   nearest flames and going back for more. A small fire they put out; a
//!   great one gets away from them.
use super::*;

/// The tool target that fills or empties the bucket (`Pl::tool_target`).
pub const DOUSE: usize = usize::MAX - 10;
/// how far a bucket of water can be thrown, in tiles
const THROW: i32 = 3;
/// the most townsfolk at the fire at once
const BRIGADE: usize = 5;

impl Game {
    /// Use the bucket: the cursor asks where to fill or empty it.
    pub fn use_bucket(&mut self) {
        if self.pl.ghost {
            return;
        }
        self.pl.targeting = -1;
        self.pl.tool_target = Some(DOUSE);
        self.msg(
            if self.pl.bucket_full {
                "Where wilt thou throw the water?"
            } else {
                "Where wilt thou fill the bucket? (water, a well, a fountain)"
            },
            C_SYS,
        );
        self.hud_ver += 1;
    }

    /// Water to fill from at (x, y): the sea, a river, a canal, a well, a
    /// fountain.
    fn waters(&self, x: i32, y: i32) -> bool {
        self.map.tile(x, y) == T_WATER || matches!(self.map.obj(x, y), O_WELL | O_FOUNTAIN)
    }

    /// The bucket put to tile (x, y): filled, or emptied on it, walked to
    /// first if too far.
    pub fn bucket_at(&mut self, x: i32, y: i32) {
        let (px, py) = self.ents[0].tile();
        let far = (px - x).abs().max((py - y).abs());
        if !self.pl.bucket_full {
            let probe = [(x, y), (x + 1, y + 1), (x + 1, y), (x, y + 1)];
            let Some(&(wx, wy)) = probe.iter().find(|&&(a, b)| self.waters(a, b)) else {
                self.msg("There is no water there.", C_WARN);
                return;
            };
            if (px - wx).abs().max((py - wy).abs()) <= 1 {
                self.fill_bucket(wx, wy);
            } else if self.walk_to(wx, wy, 1) {
                self.pl.pending = Pending::Fill(wx, wy);
            }
            return;
        }
        if far <= THROW {
            self.throw_water(x, y);
        } else if self.walk_to(x, y, THROW - 1) {
            self.pl.pending = Pending::Douse(x, y);
        }
    }

    pub fn fill_bucket(&mut self, x: i32, y: i32) {
        let (px, py) = self.ents[0].tile();
        if (px - x).abs().max((py - y).abs()) > 1 || !self.waters(x, y) {
            return;
        }
        self.pl.bucket_full = true;
        self.sfx(sfx::S_SPLASH, x as f32, y as f32);
        self.msg("You fill the bucket.", C_SYS);
        self.touch_ui();
    }

    /// Throw the bucket's water on tile (x, y).
    pub fn throw_water(&mut self, x: i32, y: i32) {
        if !self.pl.bucket_full {
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        self.pl.bucket_full = false;
        self.ents[0].dir8 = dir8_of(x as f32 - px, y as f32 - py);
        self.ents[0].anim.atk = 1.0;
        let z = self.ents[0].anim.vz + 1.2;
        self.water_arc([px, py, z], x, y);
        let out = self.douse(x, y, 1.0);
        self.msg(
            if out > 0 {
                "The flames hiss and die down."
            } else {
                "You throw the water."
            },
            C_SYS,
        );
        self.touch_ui();
    }

    /// A spray of water from `from` onto tile (x, y), as it is seen.
    fn water_arc(&mut self, from: blast::V3, x: i32, y: i32) {
        let ground = self.map.surface(x, y);
        let (dx, dy) = (x as f32 - from[0], y as f32 - from[1]);
        let t = 0.45;
        for k in 0..22 {
            let j = (k as f32 * 2.399).sin() * 0.25;
            let jj = (k as f32 * 1.7).cos() * 0.25;
            let v = [
                (dx + j) / t,
                (dy + jj) / t,
                (ground + 0.3 - from[2] + 0.5 * 9.8 * t * t) / t + (k % 4) as f32 * 0.2,
            ];
            self.blast.bits.push(blast::Bit {
                p: from,
                v,
                t: 0.0,
                life: 0.9,
                k: blast::BIT_DROP,
                col: 0xa8c8e8e0,
                s: 0.05,
            });
        }
        self.sfx(sfx::S_SPLASH, x as f32, y as f32);
    }

    /// Water on tile (x, y), `amount` a bucketful: the fire there and about
    /// it beaten down, fuses put out. How many tiles went out.
    pub fn douse(&mut self, x: i32, y: i32, amount: f32) -> usize {
        let mut out = 0;
        for b in self.blaze.burning.iter_mut() {
            let d = ((b.x - x) as f32).hypot((b.y - y) as f32);
            if d > 1.5 {
                continue;
            }
            b.heat -= amount * if d < 0.5 { 0.9 } else { 0.45 };
            if b.heat <= 0.12 {
                out += 1;
            }
        }
        // burning things it splashes go out, charred (burnt < 0: out)
        for b in self.blast.bodies.iter_mut() {
            if b.burnt > 0.0 && (b.p[0] - x as f32).hypot(b.p[1] - y as f32) < 1.6 {
                b.burnt = -b.burnt;
                out += 1;
            }
        }
        // what went out leaves a scorch, but no more
        let (done, left): (Vec<_>, Vec<_>) =
            self.blaze.burning.drain(..).partition(|b| b.heat <= 0.12);
        self.blaze.burning = left;
        for b in done {
            let i = idx(b.x, b.y);
            self.blaze.char[i] = self.blaze.char[i].max(90);
        }
        // steam
        for k in 0..8 {
            let a = k as f32 * 0.8;
            self.blast.bits.push(blast::Bit {
                p: [
                    x as f32 + a.cos() * 0.4,
                    y as f32 + a.sin() * 0.4,
                    self.map.surface(x, y) + 0.3,
                ],
                v: [0.0, 0.0, 1.6],
                t: 0.0,
                life: 1.8,
                k: blast::BIT_SMOKE,
                col: 0xc8ccd0ff,
                s: 0.3,
            });
        }
        // and a lit fuse
        for b in self.blast.bodies.iter_mut() {
            if b.fuse >= 0.0 && (b.p[0] - x as f32).hypot(b.p[1] - y as f32) < 1.5 {
                b.fuse = -1.0;
                b.wet = 0.1;
            }
        }
        out
    }

    /// What lies loose in the fire: a powder keg's fuse catches, wooden
    /// things burn away.
    pub(super) fn bodies_in_fire(&mut self, dt: f32) {
        if self.blast.bodies.is_empty()
            || (self.blaze.burning.is_empty() && !self.blast.bodies.iter().any(|b| b.burnt > 0.0))
        {
            return;
        }
        // hard rain puts out what burns under the open sky, a little at a time
        let (w, k) = self.weather();
        let rain = if matches!(w, sky::Weather::Rain | sky::Weather::Storm) {
            k
        } else {
            0.0
        };
        for i in 0..self.blast.bodies.len() {
            let b = &self.blast.bodies[i];
            if b.gone || b.held {
                continue;
            }
            let (tx, ty) = (b.p[0].round() as i32, b.p[1].round() as i32);
            // in water, or rained on, it goes out
            if b.burnt > 0.0
                && (b.wet > 0.0
                    || (rain > 0.3
                        && self.map.building_at(tx, ty).is_none()
                        && self.blast.rnd() < rain * dt * 0.15))
            {
                self.blast.bodies[i].burnt = -self.blast.bodies[i].burnt;
                continue;
            }
            let b = &self.blast.bodies[i];
            if b.wet > 0.0 {
                continue;
            }
            let fire = self.blaze.at(tx, ty).copied().filter(|f| f.heat >= 0.5);
            let p = b.p;
            match b.k {
                blast::BK::Powder if b.fuse < 0.0 => {
                    let Some(f) = fire else { continue };
                    let b = &mut self.blast.bodies[i];
                    b.fuse = 1.5;
                    b.asleep = false;
                    b.by_player |= f.by_player;
                    self.float(p[0], p[1], "the fuse catches!", 0xffa040ff);
                }
                // wood: once caught it burns on by itself till it is
                // consumed, and lights what will burn beneath it
                blast::BK::Keg | blast::BK::Crate | blast::BK::Log | blast::BK::Stave
                    if fire.is_some() || b.burnt > 0.0 =>
                {
                    let by_player = b.by_player || fire.is_some_and(|f| f.by_player);
                    let b = &mut self.blast.bodies[i];
                    // (what went out before catches again where it left off)
                    b.burnt = b.burnt.abs();
                    let before = b.burnt;
                    b.burnt += dt;
                    b.by_player = by_player;
                    // darkening as it chars
                    b.col = crate::render::shade(b.col, 1.0 - 0.06 * dt);
                    let (burnt, done) = (b.burnt, b.burnt > 8.0);
                    if done {
                        b.gone = true;
                        // it falls in to embers and ash
                        for k in 0..6 {
                            let a = k as f32 * 1.05;
                            self.blast.bit(blast::Bit {
                                p,
                                v: [a.cos() * 0.4, a.sin() * 0.4, 1.2],
                                t: 0.0,
                                life: 2.5,
                                k: blast::BIT_SMOKE,
                                col: 0x4a4440ff,
                                s: 0.5,
                            });
                        }
                    }
                    if before.floor() != burnt.floor() && fire.is_none() {
                        self.ignite(tx, ty, by_player);
                    }
                }
                _ => {}
            }
        }
        self.blast.bodies.retain(|b| !b.gone);
    }

    /// The townsfolk fight a fire in their town: a few run to it with water,
    /// throw it on the nearest flames, and go again.
    pub(super) fn brigade_tick(&mut self, dt: f32) {
        self.blaze.brigade_t -= dt;
        if self.blaze.brigade_t > 0.0 {
            return;
        }
        self.blaze.brigade_t = 0.5;
        if self.blaze.burning.is_empty() {
            self.blaze.brigade.clear();
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        // those at it: throw, or go nearer
        let crew = std::mem::take(&mut self.blaze.brigade);
        let mut keep = vec![];
        for (id, mut wait) in crew {
            let Some(i) = self.find(id) else {
                continue;
            };
            if self.ents[i].dead || self.ents[i].down_t > 0.0 {
                keep.push((id, wait));
                continue;
            }
            let (ex, ey) = self.ents[i].tile();
            // the nearest flames
            let Some(f) = self
                .blaze
                .burning
                .iter()
                .min_by_key(|b| (b.x - ex).abs().max((b.y - ey).abs()))
                .copied()
            else {
                continue;
            };
            let d = (f.x - ex).abs().max((f.y - ey).abs());
            if d > 16 {
                continue;
            }
            wait -= 0.5;
            if d <= 2 && wait <= 0.0 {
                // a bucket thrown, then back for another
                let z = self.ents[i].anim.vz + 1.1;
                let (x, y) = (self.ents[i].x, self.ents[i].y);
                self.ents[i].dir8 = dir8_of(f.x as f32 - x, f.y as f32 - y);
                self.ents[i].anim.atk = 1.0;
                self.water_arc([x, y, z], f.x, f.y);
                self.douse(f.x, f.y, 0.55);
                wait = 2.5 + self.blaze_rnd() * 1.5;
                if self.ents[i].say.t <= 0.0 && self.blaze_rnd() < 0.3 {
                    let line = *self.rng.pick(&[
                        "Water here!",
                        "More water!",
                        "Keep it off the next house!",
                        "Again!",
                    ]);
                    self.ents[i].talk(line, 0xd0e8ffff);
                }
            } else if d > 2 && self.ents[i].path.is_empty() {
                // to a spot beside the fire, out of it
                let w = self.walker(i);
                let near = DIRS
                    .iter()
                    .map(|&(dx, dy)| (f.x + dx * 2, f.y + dy * 2))
                    .find(|&(tx, ty)| {
                        self.map.passable_as(tx, ty, w) && self.blaze.at(tx, ty).is_none()
                    });
                if let Some((tx, ty)) = near {
                    if let Some(p) = self.map.find_path_as(ex, ey, tx, ty, 1, w) {
                        if p.len() < 30 {
                            self.ents[i].path = p;
                            self.ents[i].running = true;
                        }
                    }
                }
            }
            keep.push((id, wait));
        }
        self.blaze.brigade = keep;
        // more come to it, from those about, while the fire is in a town
        if self.blaze.brigade.len() < BRIGADE {
            let fires: Vec<(i32, i32)> = self
                .blaze
                .burning
                .iter()
                .filter(|b| self.map.guarded(b.x, b.y))
                .filter(|b| (b.x as f32 - px).abs() < 40.0 && (b.y as f32 - py).abs() < 40.0)
                .map(|b| (b.x, b.y))
                .take(40)
                .collect();
            if fires.is_empty() {
                return;
            }
            let mut best: Option<(usize, i32)> = None;
            for (i, e) in self.ents.iter().enumerate() {
                if !matches!(e.k, EK::Npc(V_FOLK | V_GUARD | V_VILLAGER | V_BARKEEP))
                    || e.dead
                    || e.fl > 0
                    || self.blaze.brigade.iter().any(|b| b.0 == e.id)
                {
                    continue;
                }
                let (ex, ey) = e.tile();
                let d = fires
                    .iter()
                    .map(|&(fx, fy)| (fx - ex).abs().max((fy - ey).abs()))
                    .min()
                    .unwrap_or(99);
                if d < 14 && best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((i, d));
                }
            }
            if let Some((i, _)) = best {
                let id = self.ents[i].id;
                self.blaze.brigade.push((id, 0.5));
                if self.ents[i].say.t <= 0.0 {
                    self.ents[i].talk("Fire! Buckets, bring buckets!", 0xffe0c0ff);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bucket_filled_at_a_well_puts_a_small_fire_out() {
        let mut g = Game::new(1997);
        g.create("Bucket", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        g.update(1.0 / 60.0);
        let (sx, sy) = g.map.start;
        // a crate or a bush near the start, to burn
        let (x, y) = (0..3600)
            .map(|k| (sx - 30 + k % 60, sy - 30 + k / 60))
            .find(|&(x, y)| {
                g.map.building_at(x, y).is_none()
                    && matches!(g.map.obj(x, y), O_CRATE | O_BUSH | O_BARREL | O_SACKS)
            })
            .expect("something to burn");
        g.ents[0].x = x as f32 + 1.0;
        g.ents[0].y = y as f32;
        g.ents[0].path.clear();
        g.ignite(x, y, false);
        g.pl.bucket_full = true;
        g.throw_water(x, y);
        assert!(g.blaze.at(x, y).is_none(), "out");
        assert!(!g.pl.bucket_full);
    }

    #[test]
    fn the_townsfolk_fight_a_fire_in_the_town() {
        let mut g = Game::new(1997);
        g.create("Watcher", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        g.update(1.0 / 60.0);
        let (sx, sy) = g.map.start;
        let (x, y) = (0..3600)
            .map(|k| (sx - 30 + k % 60, sy - 30 + k / 60))
            .find(|&(x, y)| {
                g.map.guarded(x, y)
                    && g.map.building_at(x, y).is_none()
                    && matches!(g.map.obj(x, y), O_CRATE | O_BARREL | O_SACKS)
            })
            .expect("something to burn in the town");
        g.ents[0].x = x as f32 + 3.0;
        g.ents[0].y = y as f32 + 3.0;
        g.ignite(x, y, false);
        let mut crew = 0;
        for _ in 0..(20 * 30) {
            g.update(1.0 / 30.0);
            crew = crew.max(g.blaze.brigade.len());
        }
        assert!(crew >= 2, "{crew} came with water");
    }
}

#[cfg(test)]
mod fire_tests {
    use super::*;

    #[test]
    fn fire_reaching_a_powder_keg_sets_it_off() {
        let mut g = Game::new(1997);
        g.create("Arsonist", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        g.blaze.brigade_t = f32::MAX;
        g.update(1.0 / 60.0);
        let (sx, sy) = g.map.start;
        // a bush out of town, a keg set in it
        let (x, y) = (0..3600)
            .map(|k| (sx - 30 + k % 60, sy - 30 + k / 60))
            .find(|&(x, y)| g.map.obj(x, y) == O_BUSH && g.map.building_at(x, y).is_none())
            .expect("a bush");
        g.ents[0].x = (x + 6) as f32;
        g.ents[0].y = y as f32;
        let mut keg = blast::Body::new(0, blast::BK::Powder, [x as f32, y as f32, 0.0]);
        keg.p[2] = g.map.surface(x, y) + keg.ext()[2];
        keg.asleep = true;
        let id = g.blast.add_body(keg);
        g.ignite(x, y, false);
        for _ in 0..(20 * 30) {
            g.update(1.0 / 30.0);
            if g.blast.find(id).is_none() {
                break;
            }
        }
        assert!(g.blast.find(id).is_none(), "it went up");
    }

    #[test]
    fn a_crate_in_a_fire_burns_away() {
        let mut g = Game::new(1997);
        g.create("Stoker", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        g.blaze.brigade_t = f32::MAX;
        g.update(1.0 / 60.0);
        let (sx, sy) = g.map.start;
        let (x, y) = (0..3600)
            .map(|k| (sx - 30 + k % 60, sy - 30 + k / 60))
            .find(|&(x, y)| g.map.obj(x, y) == O_BUSH && g.map.building_at(x, y).is_none())
            .expect("a bush");
        g.ents[0].x = (x + 6) as f32;
        g.ents[0].y = y as f32;
        let mut cr = blast::Body::new(0, blast::BK::Crate, [x as f32, y as f32, 0.0]);
        cr.p[2] = g.map.surface(x, y) + cr.ext()[2];
        cr.asleep = true;
        let id = g.blast.add_body(cr);
        g.ignite(x, y, false);
        let mut charred = false;
        for _ in 0..(30 * 30) {
            g.update(1.0 / 30.0);
            match g.blast.find(id) {
                Some(i) => charred |= g.blast.bodies[i].burnt > 0.0,
                None => break,
            }
        }
        assert!(charred, "it caught");
        assert!(g.blast.find(id).is_none(), "and burnt away");
    }

    #[test]
    fn water_puts_out_a_burning_crate() {
        let mut g = Game::new(1997);
        g.create("Stoker", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        g.blaze.brigade_t = f32::MAX;
        g.update(1.0 / 60.0);
        let (x, y) = (
            crate::world::yard::YARD.0 + 4,
            crate::world::yard::YARD.1 + 4,
        );
        g.ents[0].x = (x + 4) as f32;
        g.ents[0].y = y as f32;
        let mut cr = blast::Body::new(0, blast::BK::Crate, [x as f32, y as f32, 0.0]);
        cr.p[2] = g.map.surface(x, y) + cr.ext()[2];
        cr.asleep = true;
        cr.burnt = 1.0;
        let id = g.blast.add_body(cr);
        for _ in 0..30 {
            g.update(1.0 / 30.0);
        }
        let i = g.blast.find(id).unwrap();
        assert!(g.blast.bodies[i].burnt > 1.5, "it burns on by itself");
        g.douse(x, y, 1.0);
        let i = g.blast.find(id).unwrap();
        assert!(g.blast.bodies[i].burnt < 0.0, "and goes out");
        for _ in 0..(12 * 30) {
            g.update(1.0 / 30.0);
        }
        assert!(g.blast.find(id).is_some(), "out, it is not consumed");
    }
}
