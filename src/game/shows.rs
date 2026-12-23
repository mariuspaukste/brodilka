//! What goes on in the streets of the warm lands, whether or not anybody
//! is watching:
//!
//! - a half-century of the **legion** marches between Roma and Ostia behind
//!   its eagle, and back;
//! - in the **Colosseum** two men fight, all day, to a crowd that knows
//!   better than either of them;
//! - at evening the great temple of **Kanakpur** sends its elephant down to
//!   the water with drums and lamps;
//! - in **Shabwa** the water-carriers go from the cistern to the oasis road
//!   and home again.
//!
//! They are there while the player is near and are not saved. Like the
//! caravans' people they keep their own places (`Game::in_show`).
use super::*;
use crate::bake::warm as art;
use crate::economy::{OSTIA, ROMA};

const SEEN: f32 = 30.0;
const UNSEEN: f32 = 40.0;
/// tiles a second
const MARCH: f32 = 1.5;
/// the middle of the Colosseum
const RING: (i32, i32) = (74, 691);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Legion,
    Games,
    Temple,
    Water,
}
const ALL: [What; 4] = [What::Legion, What::Games, What::Temple, What::Water];

pub struct Show {
    pub what: What,
    pub road: std::rc::Rc<Vec<(i32, i32)>>,
    /// how far along it is, and which way it goes
    pub at: f32,
    dir: f32,
    /// seconds more it stands at the end
    rest: f32,
    /// who is in it, how far behind the first and how far to the side; and
    /// the picture of a thing that is carried, not a person
    pub cast: Vec<(u32, f32, f32, Option<usize>)>,
    /// the games: blows struck in this bout, seconds to the next
    blows: u32,
    next: f32,
}

impl Game {
    pub fn in_show(&self, id: u32) -> bool {
        (self.shows.iter()).any(|s| s.cast.iter().any(|c| c.0 == id))
    }
    /// The picture of a thing that goes along in one.
    pub(super) fn show_prop(&self, id: u32) -> Option<usize> {
        (self.shows.iter())
            .flat_map(|s| &s.cast)
            .find(|c| c.0 == id)
            .and_then(|c| c.3)
    }

    fn show_road(&mut self, w: What) -> Vec<(i32, i32)> {
        let mut path = |a: (i32, i32), b: (i32, i32)| {
            (self.map.find_path(a.0, a.1, b.0, b.1, 1)).unwrap_or_default()
        };
        match w {
            What::Legion => self.goods_road((ROMA, OSTIA, 0)).to_vec(),
            What::Temple => path((138, 278), (138, 297)),
            What::Water => path((71, 367), (100, 361)),
            What::Games => vec![RING, (RING.0 + 1, RING.1)],
        }
    }
    /// Is this its hour?
    fn show_on(&self, w: What) -> bool {
        let h = self.hour();
        match w {
            What::Legion | What::Water => h < 0.55,
            What::Games => (0.04..0.52).contains(&h),
            What::Temple => (0.4..0.66).contains(&h),
        }
    }

    pub(super) fn shows_tick(&mut self, dt: f32) {
        let (px, py) = self.ents[0].tile();
        let here = self.map.realm(px, py);
        if !matches!(here, R_ROME | R_TROPICS | R_DESERT) {
            if !self.shows.is_empty() {
                let ids: Vec<u32> = (self.shows.iter())
                    .flat_map(|s| s.cast.iter().map(|c| c.0))
                    .collect();
                self.despawn(&ids);
                self.shows.clear();
            }
            return;
        }
        if self.shows.is_empty() {
            for what in ALL {
                let road = self.show_road(what);
                if road.len() < 2 {
                    continue;
                }
                let at = match what {
                    What::Legion => (road.len() as f32) * self.rng.f(),
                    _ => 0.0,
                };
                self.shows.push(Show {
                    what,
                    road: std::rc::Rc::new(road),
                    at,
                    dir: 1.0,
                    rest: 3.0,
                    cast: vec![],
                    blows: 0,
                    next: 2.0,
                });
            }
        }
        for k in 0..self.shows.len() {
            self.show_tick(k, dt);
        }
    }

    fn show_tick(&mut self, k: usize, dt: f32) {
        let on = self.show_on(self.shows[k].what);
        let s = &mut self.shows[k];
        let end = s.road.len() as f32 - 1.0;
        let mut walking = false;
        if s.rest > 0.0 {
            s.rest -= dt;
        } else if s.what != What::Games {
            s.at += s.dir * MARCH * dt;
            walking = true;
            if s.at <= 0.0 || s.at >= end {
                s.at = s.at.clamp(0.0, end);
                s.dir = -s.dir;
                s.rest = 14.0;
            }
        }
        let (x, y) = s.road[(s.at as usize).min(s.road.len() - 1)];
        let away = self.ents[0].dist(x as f32, y as f32);
        let same =
            self.map.realm(x, y) == self.map.realm(self.ents[0].tile().0, self.ents[0].tile().1);
        let shown = !self.shows[k].cast.is_empty();
        if shown && (!on || !same || away > UNSEEN) {
            let ids: Vec<u32> = self.shows[k].cast.drain(..).map(|c| c.0).collect();
            self.despawn(&ids);
            return;
        }
        if !shown && on && same && away < SEEN {
            self.show_cast(k);
        }
        if self.shows[k].cast.is_empty() {
            return;
        }
        if self.shows[k].what == What::Games {
            self.games_tick(k, dt);
        } else {
            self.show_pose(k, walking, dt);
        }
    }

    fn show_cast(&mut self, k: usize) {
        let what = self.shows[k].what;
        let (x, y) = self.shows[k].road[0];
        let mut cast = vec![];
        let mut add = |g: &mut Game, name: &str, v: usize, behind: f32, side: f32, prop| {
            let id = g.nid();
            let mut e = Ent::new(id, EK::Npc(v), name.into(), x, y, 400);
            e.look = (crate::world::hash(x, cast.len() as i32, k as u32 + 9) * 4096.0) as u32;
            g.ents.push(e);
            cast.push((id, behind, side, prop));
        };
        match what {
            What::Legion => {
                add(self, "Centurion Macro", V_GUARD, 0.0, 0.0, None);
                add(
                    self,
                    "the eagle",
                    V_FOLK,
                    1.1,
                    0.0,
                    Some(3 << 8 | art::W_EAGLE),
                );
                for j in 0..8 {
                    let side = if j % 2 == 0 { -0.45 } else { 0.45 };
                    add(
                        self,
                        "a legionary",
                        V_GUARD,
                        2.3 + (j / 2) as f32 * 1.15,
                        side,
                        None,
                    );
                }
            }
            What::Temple => {
                add(self, "a priest of the water", V_HEALER, 0.0, 0.0, None);
                for (b, side) in [(1.3, -0.8), (1.3, 0.8)] {
                    add(self, "a drummer", V_FOLK, b, side, None);
                }
                for j in 0..6 {
                    let side = if j % 2 == 0 { -0.7 } else { 0.7 };
                    add(
                        self,
                        "a lamp-bearer",
                        V_FOLK,
                        5.6 + (j / 2) as f32 * 1.2,
                        side,
                        None,
                    );
                }
            }
            What::Water => {
                for j in 0..4 {
                    add(self, "a water-carrier", V_FOLK, j as f32 * 1.3, 0.0, None);
                }
            }
            What::Games => {
                add(self, "Spiculus the secutor", V_GUARD, 0.0, 0.0, None);
                add(self, "Carpophorus of Thrace", V_SMITH, 0.0, 0.0, None);
                // the crowd, round the sand
                for _ in 0..16 {
                    add(self, "a spectator", V_FOLK, 0.0, 0.0, None);
                }
            }
        }
        if what == What::Temple {
            let i = self.spawn_tusker(x, y, "the temple's elephant", 2);
            cast.push((self.ents[i].id, 3.4, 0.0, None));
        }
        self.shows[k].cast = cast;
        if what == What::Games {
            let ids: Vec<u32> = self.shows[k].cast.iter().map(|c| c.0).collect();
            for (n, id) in ids.into_iter().enumerate() {
                let (x, y) = match n {
                    0 => (RING.0 as f32 - 0.6, RING.1 as f32),
                    1 => (RING.0 as f32 + 0.7, RING.1 as f32),
                    n => {
                        let a = (n as f32 - 1.5) / 16.0 * std::f32::consts::TAU;
                        (
                            (RING.0 as f32 + a.cos() * 6.6).round(),
                            (RING.1 as f32 + a.sin() * 4.7).round(),
                        )
                    }
                };
                let i = self.alive(id).unwrap();
                let e = &mut self.ents[i];
                (e.x, e.y) = (x, y);
                e.home = e.tile();
                let (dx, dy) = (RING.0 as f32 + 0.05 - x, RING.1 as f32 - y);
                e.dir8 = dir8_of(dx, dy);
                e.anim.vdir = e.dir8;
            }
        }
    }

    /// Everyone in their place along the road.
    fn show_pose(&mut self, k: usize, walking: bool, dt: f32) {
        let (road, at, dir) = {
            let s = &self.shows[k];
            (s.road.clone(), s.at, s.dir)
        };
        let end = road.len() as f32 - 1.0;
        let what = self.shows[k].what;
        for m in 0..self.shows[k].cast.len() {
            let (id, behind, side, _) = self.shows[k].cast[m];
            let Some(i) = self.alive(id) else { continue };
            let p = (at - behind * dir).clamp(0.0, end);
            let j = (p as usize).min(road.len() - 2);
            let (a, b, f) = (road[j], road[j + 1], p - j as f32);
            let d = ((b.0 - a.0) as f32 * dir, (b.1 - a.1) as f32 * dir);
            let l = d.0.hypot(d.1).max(0.5);
            let x = a.0 as f32 + (b.0 - a.0) as f32 * f - d.1 / l * side;
            let y = a.1 as f32 + (b.1 - a.1) as f32 * f + d.0 / l * side;
            let e = &mut self.ents[i];
            // (round the corners, and not in a jump when they turn about)
            let near = (e.x - x).hypot(e.y - y) < 9.0;
            let step = if near { (dt * 4.0).min(1.0) } else { 1.0 };
            let (mx, my) = ((x - e.x) * step, (y - e.y) * step);
            (e.x, e.y) = (e.x + mx, e.y + my);
            e.home = e.tile();
            e.path.clear();
            let gone = mx.hypot(my);
            if walking || gone > 0.4 * dt {
                e.dir8 = dir8_of(d.0, d.1);
                e.path.push((x.round() as i32, y.round() as i32));
                e.anim.walk += dt * MARCH * 3.4;
                if (d.0 - d.1).abs() > 0.01 {
                    e.anim.face = (d.0 - d.1).signum();
                }
                e.anim.back = d.0 + d.1 < 0.0;
            }
        }
        self.shows[k].next -= dt;
        if self.shows[k].next > 0.0 || !walking {
            return;
        }
        // what one hears of them
        let (gap, who, line, snd) = match what {
            What::Legion => (9.0, 0, "Sin! Dex! Sin! Dex!", Some(sfx::S_STEP_STONE)),
            What::Temple => (2.4, 1, "", Some(sfx::S_DRUM)),
            _ => (16.0, 1, "Water! Sweet water!", None),
        };
        self.shows[k].next = gap * (0.8 + 0.4 * self.rng.f());
        if let Some(i) = self.alive(self.shows[k].cast[who].0) {
            if self.ents[0].dist(self.ents[i].x, self.ents[i].y) < 16.0 {
                if !line.is_empty() {
                    self.ents[i].talk(line, 0xf0ead8ff);
                }
                if let Some(s) = snd {
                    self.sfx_at(s, i);
                }
            }
        }
    }

    /// The fight in the Colosseum: blow and blow about, and one goes down.
    fn games_tick(&mut self, k: usize, dt: f32) {
        self.shows[k].next -= dt;
        if self.shows[k].next > 0.0 {
            return;
        }
        let men = [self.shows[k].cast[0].0, self.shows[k].cast[1].0];
        let (Some(a), Some(b)) = (self.alive(men[0]), self.alive(men[1])) else {
            return;
        };
        let turn = self.rng.chance(0.5);
        let (by, at) = if turn { (a, b) } else { (b, a) };
        let blows = self.shows[k].blows;
        let crowd = |g: &mut Game, lines: &[&str], n: usize| {
            for _ in 0..n {
                let m = g.rng.range(2, g.shows[k].cast.len() as i32 - 1) as usize;
                let line = *g.rng.pick(lines);
                if let Some(i) = g.alive(g.shows[k].cast[m].0) {
                    g.ents[i].talk(line, 0xf0ead8ff);
                    g.ents[i].anim.ready = 1.0;
                }
            }
        };
        if blows > 9 && self.rng.chance(0.4) {
            // down, on the sand: and what does the crowd say?
            self.ents[by].anim.atk = 1.0;
            (self.ents[at].down_t, self.ents[at].down_total) = (6.0, 6.0);
            self.sfx_at(sfx::S_THUD, at);
            self.sfx_at(sfx::S_SHOUT, at);
            crowd(
                self,
                &[
                    "Mitte! Let him go!",
                    "He fought well!",
                    "Habet! He's had it!",
                    "Iugula!",
                ],
                5,
            );
            self.shows[k].blows = 0;
            self.shows[k].next = 11.0;
            return;
        }
        self.shows[k].blows += 1;
        self.shows[k].next = 0.7 + self.rng.f() * 1.3;
        self.ents[by].anim.atk = 1.0;
        self.ents[by].anim.ready = 1.0;
        self.ents[at].anim.ready = 1.0;
        if self.rng.chance(0.3) {
            self.ents[at].anim.hurt = 1.0;
            self.sfx_at(sfx::S_HIT, at);
            crowd(
                self,
                &[
                    "Habet!",
                    "Hit him again!",
                    "Ohé!",
                    "My grandmother is quicker!",
                ],
                1,
            );
        } else {
            self.sfx_at(sfx::S_CLANG, at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: f32, p: (i32, i32)) -> Game {
        let mut g = Game::new(640);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        (g.ents[0].x, g.ents[0].y) = (p.0 as f32, p.1 as f32);
        g.time = crate::sim::DAY * (3.0 + hour);
        g.update(1.0 / 30.0);
        g
    }
    fn show(g: &Game, w: What) -> &Show {
        g.shows.iter().find(|s| s.what == w).expect("a show")
    }

    #[test]
    fn the_temple_goes_down_to_the_water_at_evening_and_no_other_time() {
        let mut g = at(0.45, (138, 290));
        for _ in 0..900 {
            g.update(1.0 / 30.0);
        }
        let s = show(&g, What::Temple);
        assert_eq!(s.cast.len(), 10);
        assert!(s.at > 5.0, "{}", s.at);
        let ids: Vec<u32> = s.cast.iter().map(|c| c.0).collect();
        for id in &ids {
            let e = g.ents.iter().find(|e| e.id == *id).unwrap();
            assert!(
                !e.dead && e.dist(138.0, 287.0) < 16.0,
                "{} at {:?}",
                e.name,
                e.tile()
            );
        }
        g.time = crate::sim::DAY * 4.1;
        g.update(1.0 / 30.0);
        assert!(show(&g, What::Temple).cast.is_empty());
        assert!(ids.iter().all(|&id| g.alive(id).is_none()));
    }

    #[test]
    fn they_fight_in_the_colosseum_and_one_goes_down() {
        let mut g = at(0.2, (74, 696));
        let men: Vec<u32> = show(&g, What::Games).cast[..2]
            .iter()
            .map(|c| c.0)
            .collect();
        let mut down = false;
        for _ in 0..6000 {
            g.update(1.0 / 30.0);
            down |= men
                .iter()
                .any(|&id| g.ents[g.alive(id).unwrap()].down_t > 0.0);
        }
        assert!(down);
        // everyone where they were put, on the sand
        let s = show(&g, What::Games);
        for c in &s.cast {
            let e = &g.ents[g.alive(c.0).unwrap()];
            assert_eq!(g.map.tile(e.tile().0, e.tile().1), T_SAND, "{}", e.name);
        }
    }

    #[test]
    fn the_legion_keeps_the_road() {
        let g = at(0.2, (60, 690));
        let s = show(&g, What::Legion);
        assert!(s.road.len() > 60);
        // and gone when one goes home
        let mut g = g;
        (g.ents[0].x, g.ents[0].y) = (80.0, 80.0);
        g.update(1.0 / 30.0);
        assert!(g.shows.is_empty());
    }
}
