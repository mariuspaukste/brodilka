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
//!   and home again;
//! - and in **Velaquara**, from noon until the small hours, three dancers in
//!   plumes keep the stage of the Scarlet Parrot, to a drum and a lute.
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
    Revue,
}
const ALL: [What; 5] = [
    What::Legion,
    What::Games,
    What::Temple,
    What::Water,
    What::Revue,
];
/// the middle of the Scarlet Parrot's stage
const STAGE: (i32, i32) = (152, 839);

/// Where each of the Scarlet Parrot's people is, and which way they look.
const PLACES: [(f32, f32, f32); 10] = [
    (150.0, 838.8, 1.0),
    (152.0, 838.8, 1.0),
    (154.0, 838.8, 1.0),
    (147.0, 840.0, 1.0),
    (157.0, 839.0, 1.0),
    (146.0, 842.0, -1.0),
    (150.0, 841.0, -1.0),
    (149.0, 842.0, -1.0),
    (156.0, 842.0, -1.0),
    (155.0, 841.0, -1.0),
];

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

impl Show {
    /// Is there dancing in it, to be seen now?
    pub fn dances(&self) -> bool {
        self.what == What::Revue && !self.cast.is_empty()
    }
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
            What::Revue => vec![STAGE, (STAGE.0, STAGE.1 + 1)],
        }
    }
    /// Which of the painted dancers was tapped, in the room the player is in.
    pub(super) fn painting_at(&self, sx: f32, sy: f32) -> Option<usize> {
        let (px, py) = self.ents[0].tile();
        let b = &self.map.buildings[self.map.building_at(px, py)?];
        let z = self.zoom;
        let near = |v: i32, a: i32, n: i32| (v - 9).max(a)..(v + 10).min(a + n);
        for y in near(py, b.y, b.h) {
            for x in near(px, b.x, b.w) {
                let i = idx(x, y);
                let k = (self.map.res[i] as usize).wrapping_sub(crate::bake::P_REVUE);
                if self.map.o[i] != O_PROP_SOFT || self.map.style[i] & 3 != 0 || k >= 4 {
                    continue;
                }
                let (a, c) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
                let side = if self.map.style[i] & FACE_S != 0 {
                    12.0
                } else {
                    -12.0
                };
                let up = c - sy;
                if (sx - a - side * z).abs() < 17.0 * z && up > 5.0 * z && up < 62.0 * z {
                    return Some(k);
                }
            }
        }
        None
    }

    /// Is this its hour?
    fn show_on(&self, w: What) -> bool {
        let h = self.hour();
        match w {
            What::Legion | What::Water => h < 0.55,
            What::Games => (0.04..0.52).contains(&h),
            What::Temple => (0.4..0.66).contains(&h),
            // (the day begins at six: noon, till three in the morning)
            What::Revue => (0.25..0.875).contains(&h),
        }
    }

    pub(super) fn shows_tick(&mut self, dt: f32) {
        let (px, py) = self.ents[0].tile();
        let here = self.map.realm(px, py);
        let city = here == R_VELA;
        // (Velaquara has its own, and is not near the others)
        let other = (self.shows.first()).is_some_and(|s| (s.what == What::Revue) != city);
        if other || !matches!(here, R_ROME | R_TROPICS | R_DESERT | R_VELA) {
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
                if (what == What::Revue) != city {
                    continue;
                }
                // (nor where the house has been pulled down in the studio)
                if city && self.map.res[idx(STAGE.0, STAGE.1)] != crate::bake::P_STAGE as u8 {
                    continue;
                }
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
        } else if !matches!(s.what, What::Games | What::Revue) {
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
        } else if self.shows[k].what == What::Revue {
            self.revue_tick(k, dt);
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
            What::Revue => {
                for (j, name) in ["Rosalva", "Iracema", "Celeste"].into_iter().enumerate() {
                    add(self, name, V_FOLK, 0.0, 0.0, Some(4 << 8 | j));
                }
                add(self, "Zeca the drummer", V_FOLK, 0.0, 0.0, None);
                add(self, "Old Nonato, on the lute", V_MINSTREL, 0.0, 0.0, None);
                for _ in 5..PLACES.len() {
                    add(self, "a patron", V_FOLK, 0.0, 0.0, None);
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
        if what == What::Revue {
            let ids: Vec<u32> = cast.iter().map(|c| c.0).collect();
            for (id, (x, y, dy)) in ids.into_iter().zip(PLACES) {
                let i = self.alive(id).unwrap();
                let e = &mut self.ents[i];
                (e.x, e.y) = (x, y);
                e.home = e.tile();
                e.dir8 = dir8_of(0.0, dy);
                e.anim.vdir = e.dir8;
                e.anim.face = -dy;
                e.anim.back = dy < 0.0;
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

    /// The Scarlet Parrot: the drum, the lute, and now and then the house.
    fn revue_tick(&mut self, k: usize, dt: f32) {
        self.shows[k].next -= dt;
        if self.shows[k].next > 0.0 {
            return;
        }
        let beat = self.shows[k].blows;
        self.shows[k].blows = beat.wrapping_add(1);
        // (two steps of the dance to a beat of the drum)
        self.shows[k].next = 0.625;
        let near = |g: &Game, i: usize| g.ents[0].dist(g.ents[i].x, g.ents[i].y) < 11.0;
        let who = |g: &Game, m: usize| g.alive(g.shows[k].cast[m].0);
        if let Some(i) = who(self, 3).filter(|&i| near(self, i)) {
            if beat % 8 != 7 {
                self.sfx_at(sfx::S_DRUM, i);
            }
            self.ents[i].anim.ready = 1.0;
        }
        if beat % 8 == 0 {
            if let Some(i) = who(self, 4).filter(|&i| near(self, i)) {
                self.sfx_at(sfx::S_LUTE, i);
            }
        }
        if beat % 24 == 20 {
            let m = self.rng.range(5, PLACES.len() as i32 - 1) as usize;
            let line = *self.rng.pick(&[
                "Bravo!",
                "Again! Again!",
                "Mind thy hat, sir, I cannot see.",
                "My feet hurt only to look at them.",
                "Iracema! Over here!",
                "They say the feathers come from Orchid Hill.",
            ]);
            if let Some(i) = who(self, m).filter(|&i| near(self, i)) {
                self.ents[i].talk(line, 0xf0ead8ff);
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

    #[test]
    fn they_dance_at_the_scarlet_parrot_from_noon() {
        let plan = include_str!("../../web/studio/plan.txt");
        for seed in [640, 1997] {
            assert_eq!(studio::hand_plan(plan, false), "");
            let mut g = Game::new(seed);
            studio::hand_plan("", false);
            g.create("Wren", false, 0, "warrior", [0, 0, 0]);
            let go = |g: &mut Game, hour: f32, (x, y): (i32, i32)| {
                g.time = crate::sim::DAY * (3.0 + hour);
                (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
                g.ents[0].path.clear();
                for _ in 0..20 {
                    g.update(0.1);
                }
            };
            // one can walk in at the door
            let way = g.map.find_path_as(152, 846, 152, 841, 0, PERSON);
            assert!(way.is_some_and(|w| !w.is_empty()), "{seed}: shut in");
            go(&mut g, 0.6, (152, 841));
            assert_eq!(g.shows.len(), 1);
            assert!(g.shows[0].dances());
            let ids: Vec<u32> = g.shows[0].cast.iter().map(|c| c.0).collect();
            assert_eq!(ids.len(), PLACES.len());
            for (k, id) in ids.iter().enumerate() {
                let i = g.alive(*id).unwrap();
                assert_eq!((g.ents[i].x, g.ents[i].y), (PLACES[k].0, PLACES[k].1));
                assert_eq!(g.show_prop(*id).is_some(), k < 3);
                let (x, y) = g.ents[i].tile();
                assert!(
                    k < 3 || g.map.passable(x, y),
                    "{seed}: {k} stands in something"
                );
            }
            // the paintings can be looked at
            let mut seen = [false; 4];
            for sy in 0..80 {
                for sx in 0..80 {
                    if let Some(k) =
                        g.painting_at(sx as f32 * 20.0 - 400.0, sy as f32 * 20.0 - 400.0)
                    {
                        seen[k] = true;
                    }
                }
            }
            assert_eq!(seen, [true; 4]);
            g.win = Win::Painting(1);
            assert!(g.ui_json().contains("painting:1"));
            assert!(crate::bake::plates::plate("painting:3").is_some());
            assert!(!crate::bake::plates::known("painting:4"));
            // in the morning they are asleep; and in Rome it is the legion
            go(&mut g, 0.1, (152, 841));
            assert!(!g.shows[0].dances());
            go(&mut g, 0.3, (60, 676));
            assert!(g.shows.len() > 1 && g.shows.iter().all(|s| s.what != What::Revue));
        }
    }
}
