//! **Grumholm**. It is on the charts as an island. Once in a week or two it
//! gets up, comes ashore, and walks into some town by the sea.
//!
//! It means no harm. There is a steeple on its back, from a parish that it lay
//! down too near to, and the bell is still in it; when it hears another bell
//! it goes to see who that is. But it is as large as a market place, and does
//! not look where it puts its feet: trees, stalls and fences go, people are
//! thrown about, and a house that is trodden on twice has no roof. It sits
//! down in the square for a while, tolls, is not answered as it would like to
//! be, and goes home the way it came.
//!
//! Nobody can fight it. But it is fond of music: whoever plays it three tunes
//! (`music.rs`), and plays them well, sends it home on the tips of its feet; and it leaves them
//! something out of the ship.
//!
//! What it breaks is mended as after a tornado (`rebuild.rs`), and a town that
//! has lost houses wants timber for some days (`economy::TRODDEN`). When it
//! will next come is saved; where it is, is not: it lies down again with the
//! game.
use super::*;
use crate::economy::{name, there, DUSKHOLD, KINDS, TOWNS, TRODDEN};
use crate::rng::Rng;
use crate::sim::Sim;

/// tiles a second, and how far it goes in six steps of its feet
const PACE: f32 = 1.15;
pub const STRIDE: f32 = 2.3;
/// how long it is in coming up or going down; sits in the square; sits after
/// a tune, for another
const RISES: f32 = 5.0;
const SITS: f32 = 16.0;
const HEARS: f32 = 9.0;
/// how near one must play, and how many tunes it takes
const EARSHOT: f32 = 15.0;
const TUNES: u8 = 3;
/// how much of it a foot covers; and how many houses it may have, at most
const FOOT: f32 = 1.25;
const HOUSES: usize = 4;
/// how near to open water one must stand to be heard with the little bell; and
/// how far off it hears it when it is abroad
const SHORE: i32 = 7;
const RINGS: f32 = 45.0;
/// the quest of why it does it, and who was to have answered
pub(super) const TALE: &str = "The Other Bell";
/// the sea it lies in: no nearer to a town than this, and no further
const SEA: (i32, i32) = (16, 70);
/// further off than this it is not seen, and no splinters fly
const SIGHT: f32 = 42.0;
const C_HILL: u32 = 0xa8e0c8ff;

const CRIES: [&str; 8] = [
    "It has a STEEPLE on it!",
    "That is not on the chart. That IS the chart!",
    "Not the cabbages!",
    "I paid rent on that island!",
    "Has nobody a lute?",
    "Mind the feet! All of them!",
    "It looked at me. Six times.",
    "Ring nothing! Nobody ring anything!",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// coming up out of the sea
    Rise,
    Walk,
    /// sitting: in the square, or for a tune
    Sit,
    Sink,
}
#[derive(Clone, Debug)]
pub struct Walk {
    pub town: usize,
    pub x: f32,
    pub y: f32,
    /// the way it faces, along the one axis or the other: it has not learned
    /// to go slantwise
    pub to: (i32, i32),
    pub way: Way,
    /// how long it has been at that
    pub t: f32,
    /// how far it has gone, for its feet
    pub gone: f32,
    route: Vec<(f32, f32)>,
    leg: usize,
    home: bool,
    tunes: u8,
    /// it minds its feet from the first
    calm: bool,
    /// it comes no nearer than the bay; and is there till it is told (a
    /// quest's: `script.rs`)
    bay: bool,
    moor: bool,
    /// houses trodden on, and how often
    hit: Vec<(usize, u8)>,
    pub crushed: usize,
    bell: f32,
    fright: f32,
    near: bool,
    rng: Rng,
}
impl Walk {
    /// It has been played to, and minds its feet.
    pub fn lulled(&self) -> bool {
        self.calm || self.tunes >= TUNES
    }
    /// How much of it there is above the water, 0 to 1.
    pub fn up(&self) -> f32 {
        match self.way {
            Way::Rise => (self.t / RISES).min(1.0),
            Way::Sink => (1.0 - self.t / RISES).max(0.0),
            _ => 1.0,
        }
    }
    /// Back to the corner behind it, if it was not going there already.
    fn turn_home(&mut self) {
        self.leg -= !self.home as usize;
        (self.way, self.home, self.t) = (Way::Walk, true, 0.0);
    }
    /// Where its feet are, three and three.
    fn feet(&self, first: bool) -> [(f32, f32); 3] {
        let (dx, dy) = (self.to.0 as f32, self.to.1 as f32);
        [0usize, 1, 2].map(|k| {
            let ahead = 2.2 - 2.2 * k as f32;
            let side = if (k % 2 == 0) == first { 2.7 } else { -2.7 };
            (
                self.x + dx * ahead - dy * side,
                self.y + dy * ahead + dx * side,
            )
        })
    }
}

#[derive(Default)]
pub struct Hill {
    pub on: Option<Walk>,
    /// the day it next gets up
    next: Option<i64>,
    /// how often it has been
    pub times: u32,
    /// the day it last carried the player anywhere
    rode: i64,
}

impl Game {
    pub(crate) fn hill_line(&self) -> String {
        let h = &self.hill;
        format!("{},{},{}", h.next.unwrap_or(-1), h.times, h.rode)
    }
    pub(crate) fn hill_from(s: &str) -> Hill {
        let mut v = s.split(',').map(|n| n.parse::<i64>().ok());
        let mut n = || v.next().flatten();
        Hill {
            on: None,
            next: n().filter(|n| *n >= 0),
            times: n().unwrap_or(0) as u32,
            rode: n().unwrap_or(0),
        }
    }

    /// The water off the longship's jetty.
    fn hill_bay(&self) -> (i32, i32) {
        let (x, y) = self.map.ferry[0];
        (x - 9, y - 4)
    }
    /// The open water by town `t`, if there is any: the middle of it, and the
    /// corner it would turn at on its way to the square.
    fn hill_sea(&self, t: usize) -> Option<((i32, i32), (i32, i32))> {
        if !KINDS[TRODDEN].at.contains(&(t, t)) {
            return None;
        }
        let (mx, my) = self.map.city_mid(t);
        let realm = self.map.realm(mx, my);
        let wet = |x: i32, y: i32| {
            inb(x, y) && self.map.tile(x, y) == T_WATER && self.map.realm(x, y) == realm
        };
        let mut best: Option<(i32, (i32, i32))> = None;
        for dy in (-SEA.1..=SEA.1).step_by(2) {
            for dx in (-SEA.1..=SEA.1).step_by(2) {
                let far = dx.abs() + dy.abs();
                if dx.abs().max(dy.abs()) < SEA.0 || best.is_some_and(|b| b.0 <= far) {
                    continue;
                }
                let (x, y) = (mx + dx, my + dy);
                let deep = [
                    (0, 0),
                    (4, 0),
                    (-4, 0),
                    (0, 4),
                    (0, -4),
                    (3, 3),
                    (-3, 3),
                    (3, -3),
                    (-3, -3),
                ];
                // (and the whole way is in the one land)
                let way = (0..=dx.abs()).all(|k| {
                    let x = x - k * dx.signum();
                    inb(x, y) && self.map.realm(x, y) == realm && !self.map.in_void(x, y)
                });
                if way && deep.iter().all(|d| wet(x + d.0, y + d.1)) {
                    best = Some((far, (x, y)));
                }
            }
        }
        best.map(|b| (b.1, (mx, b.1 .1)))
    }

    /// It gets up, and sets out for `town`, or for one that it takes a fancy
    /// to: more often than not the one the player is near.
    pub fn rouse_hill(&mut self, town: Option<usize>) -> bool {
        let day = Sim::day(self.time);
        let mut rng =
            Rng::new(self.seed as u64 ^ (day as u64).wrapping_mul(0x9e37_79b9_7f4a) ^ 0x6872);
        let (px, py) = self.ents[0].tile();
        // what came of its bell (`web/studio/plan.txt`, quest 39)
        let end = self.tale_ending(TALE).unwrap_or_default();
        let hung = end == "hung";
        let may: Vec<usize> = match town {
            Some(t) => vec![t],
            // (there is a bell by the water there, and it goes to that first)
            None if hung && rng.f() < 0.5 => vec![DUSKHOLD],
            None => {
                let realm = self.map.realm(px, py);
                let far = |t: &usize| {
                    let (x, y) = self.map.city_mid(*t);
                    (x - px).abs().max((y - py).abs())
                };
                let all: Vec<usize> = (0..TOWNS).filter(|&t| there(t)).collect();
                let by = (all.iter().copied())
                    .filter(|t| {
                        far(t) < 60
                            && self
                                .map
                                .realm(self.map.city_mid(*t).0, self.map.city_mid(*t).1)
                                == realm
                    })
                    .min_by_key(|t| far(t))
                    .filter(|_| rng.f() < 0.7);
                let mut rest = all;
                for k in (1..rest.len()).rev() {
                    rest.swap(k, rng.range(0, k as i32) as usize);
                }
                by.into_iter().chain(rest).collect()
            }
        };
        let Some((town, sea, turn)) =
            (may.into_iter()).find_map(|t| self.hill_sea(t).map(|s| (t, s.0, s.1)))
        else {
            return false;
        };
        let mid = self.map.city_mid(town);
        let bay = hung && town == DUSKHOLD;
        let f = |p: (i32, i32)| (p.0 as f32, p.1 as f32);
        let mut route = vec![f(sea), f(turn), f(mid)];
        if bay {
            // (off the longship's jetty, where the bell hangs)
            route = vec![f(self.hill_bay()); 2];
        } else {
            route.dedup();
        }
        let to = heading(route[0], route[1]);
        self.hill.times += 1;
        let near = self.ents[0].dist(route[0].0, route[0].1) < 70.0
            && self.map.realm(px, py) == self.map.realm(mid.0, mid.1);
        self.hill.on = Some(Walk {
            town,
            x: route[0].0,
            y: route[0].1,
            to,
            way: Way::Rise,
            t: 0.0,
            gone: 0.0,
            route,
            leg: 1,
            home: false,
            tunes: 0,
            calm: bay || end == "home",
            bay,
            moor: false,
            hit: vec![],
            crushed: 0,
            bell: 1.0,
            fright: 0.0,
            near: false,
            rng,
        });
        if near && bay {
            self.msg(
                "Somebody is ringing a little bell by the longship's jetty. And out in the bay the island of Grumholm has got up, and is listening to it.",
                C_HILL,
            );
        } else if near {
            self.shake = self.shake.max(0.5);
            self.sfx_me(sfx::S_QUAKE);
            self.msg(
                &format!(
                    "The sea goes out, and comes back in the wrong place. The island of Grumholm has got up, and is walking to {}!",
                    name(town)
                ),
                C_WARN,
            );
        } else {
            self.news(
                format!(
                    "The island of Grumholm is not where it was. It has been seen going ashore by {}.",
                    name(town)
                ),
                C_LORE,
            );
        }
        true
    }
    /// The console's.
    pub(super) fn hill_cmd(&mut self, a: &[&str]) -> String {
        match a.first() {
            Some(&"home") => match self.hill.on.as_mut() {
                Some(w) => {
                    w.home = true;
                    (w.way, w.t) = (Way::Walk, 0.0);
                    "it turns round".into()
                }
                None => "! it is lying down".into(),
            },
            _ if self.hill.on.is_some() => {
                let w = self.hill.on.as_ref().unwrap();
                format!(
                    "{:?} by {} at {} {}, {} houses",
                    w.way,
                    name(w.town),
                    w.x as i32,
                    w.y as i32,
                    w.crushed
                )
            }
            _ => {
                let (x, y) = self.ents[0].tile();
                let t = match a.is_empty() {
                    true => self.map.trade_town(x, y),
                    _ => {
                        let q = a.join(" ").to_lowercase();
                        (0..TOWNS).find(|&t| there(t) && name(t).to_lowercase().contains(&q))
                    }
                };
                if !self.rouse_hill(t) {
                    return "! there is no sea by that town".into();
                }
                let w = self.hill.on.as_ref().unwrap();
                format!(
                    "it gets up, at {} {}, and sets out for {}",
                    w.x,
                    w.y,
                    name(w.town)
                )
            }
        }
    }

    pub(super) fn hill_tick(&mut self, dt: f32) {
        if !self.created || self.studio.on {
            return;
        }
        if let Some(mut w) = self.hill.on.take() {
            if self.hill_goes(&mut w, dt) {
                self.hill.on = Some(w);
            } else {
                self.hill_gone(w);
            }
            return;
        }
        let day = Sim::day(self.time);
        let mut rng = Rng::new(self.seed as u64 ^ (day as u64) << 9 ^ 0x6873);
        match self.hill.next {
            None => self.hill.next = Some(day + 3 + rng.range(0, 7) as i64),
            Some(n) if day >= n => {
                // (some hours into the day, and not in the midst of a tale)
                let hour = (self.time / crate::sim::DAY).fract();
                if hour > 0.15 && !self.in_scene() {
                    self.hill.next = Some(day + 6 + rng.range(0, 9) as i64);
                    self.rouse_hill(None);
                }
            }
            _ => {}
        }
    }

    /// On its way; false when it is under the sea again.
    fn hill_goes(&mut self, w: &mut Walk, dt: f32) -> bool {
        w.t += dt;
        let far = self.hill_far(w);
        if far < 24.0 && !w.near && w.way == Way::Walk {
            w.near = true;
            self.msg(
                "It turns its head at every sound. They say on the quays that it is fond of music.",
                C_LORE,
            );
        }
        w.bell -= dt;
        if w.bell <= 0.0 && w.way != Way::Sink {
            w.bell = if w.way == Way::Sit { 2.6 } else { 6.5 };
            self.sfx(sfx::S_BELL, w.x, w.y);
        }
        match w.way {
            Way::Rise => {
                if w.t >= RISES {
                    (w.way, w.t) = (if w.bay { Way::Sit } else { Way::Walk }, 0.0);
                }
                if far < SIGHT {
                    self.spray(w.x, w.y, 3.0);
                }
            }
            Way::Sink => {
                if far < SIGHT {
                    self.spray(w.x, w.y, 3.0);
                }
                return w.t < RISES;
            }
            Way::Sit => {
                let long = if w.tunes > 0 { HEARS } else { SITS };
                let till = match w.moor {
                    true => w.t > 4.0 && !self.in_scene(),
                    _ => w.t >= long,
                };
                if till {
                    (w.way, w.t) = (if w.bay { Way::Sink } else { Way::Walk }, 0.0);
                }
            }
            Way::Walk => {
                // the next corner, out or home
                let Some(&(tx, ty)) = w.route.get(w.leg) else {
                    return false;
                };
                let (dx, dy) = (tx - w.x, ty - w.y);
                let left = dx.abs() + dy.abs();
                let go = PACE * dt;
                if left <= go {
                    (w.x, w.y) = (tx, ty);
                    if w.home && w.leg == 0 {
                        (w.way, w.t) = (Way::Sink, 0.0);
                    } else if w.home {
                        w.leg -= 1;
                    } else if w.leg + 1 < w.route.len() {
                        w.leg += 1;
                    } else {
                        w.home = true;
                        w.leg -= 1;
                        (w.way, w.t) = (Way::Sit, 0.0);
                        if far < SIGHT {
                            self.hill_sat(w, far);
                        }
                    }
                } else {
                    w.to = heading((w.x, w.y), (tx, ty));
                    w.x += dx / left * go;
                    w.y += dy / left * go;
                    let was = (w.gone / STRIDE * 2.0) as i64;
                    w.gone += go;
                    let now = (w.gone / STRIDE * 2.0) as i64;
                    if now != was {
                        for (x, y) in w.feet(now % 2 == 0) {
                            self.hill_steps(w, x, y);
                        }
                    }
                }
            }
        }
        w.fright -= dt;
        if w.fright <= 0.0 && far < SIGHT {
            w.fright = 0.6;
            self.hill_frights(w);
        }
        true
    }
    /// In the square.
    fn hill_sat(&mut self, w: &mut Walk, far: f32) {
        if !w.calm {
            self.msg(
                "It has sat down in the middle of it all, and tolls its bell, and listens.",
                C_HILL,
            );
            return;
        }
        self.msg(
            "It has sat down in the square. The one bell rings, and the other answers it. People have brought chairs.",
            C_HILL,
        );
        if far < EARSHOT && !self.pl.ghost && self.crow.is_none() {
            self.msg("It looks at thee, with all six. And something rolls down off the ship, and stops by thy foot.", C_GOOD);
            self.hill_gift(w);
        }
    }

    // ------------------------------------------------------ the other bell

    /// For a quest: up out of the water at `at`, and there till it is let go.
    pub(super) fn hill_comes_to(&mut self, at: Option<(i32, i32)>) {
        let Some((x, y)) = at else {
            if let Some(w) = self.hill.on.as_mut().filter(|w| w.moor) {
                (w.way, w.t) = (Way::Sink, 0.0);
            }
            return;
        };
        self.hill.on = Some(self.hill_calm(DUSKHOLD, vec![(x as f32, y as f32)], Way::Rise));
        let w = self.hill.on.as_mut().unwrap();
        (w.bay, w.moor) = (true, true);
    }
    /// It, minding its feet, at the end of `route` and with its face to us.
    fn hill_calm(&self, town: usize, route: Vec<(f32, f32)>, way: Way) -> Walk {
        let &(x, y) = route.last().unwrap();
        Walk {
            town,
            x,
            y,
            to: (0, 1),
            way,
            t: 0.0,
            gone: 0.0,
            leg: route.len().saturating_sub(2),
            route,
            home: true,
            tunes: 0,
            calm: true,
            bay: false,
            moor: false,
            hit: vec![],
            crushed: 0,
            bell: 3.0,
            fright: 0.0,
            near: true,
            rng: Rng::new(self.time.to_bits() as u64),
        }
    }
    /// The town by whose water the player stands, of those it goes to.
    fn hill_quay(&self) -> Option<usize> {
        let (px, py) = self.ents[0].tile();
        let wet = (-SHORE..=SHORE)
            .flat_map(|dy| (-SHORE..=SHORE).map(move |dx| (px + dx, py + dy)))
            .filter(|&(x, y)| inb(x, y) && self.map.tile(x, y) == T_WATER)
            .count();
        if wet < 12 {
            return None;
        }
        let realm = self.map.realm(px, py);
        let far = |(x, y): (i32, i32)| (x - px).abs().max((y - py).abs());
        (KINDS[TRODDEN].at.iter())
            .map(|a| a.0)
            .filter(|&t| {
                let (x, y) = self.map.city_mid(t);
                self.map.realm(x, y) == realm
            })
            .filter_map(|t| {
                let sea = self.hill_sea(t)?.0;
                // (the jetty is Duskhold's, if it is anybody's)
                let bay = match t == DUSKHOLD {
                    true => far(self.hill_bay()),
                    _ => i32::MAX,
                };
                Some((far(sea).min(far(self.map.city_mid(t))).min(bay), t))
            })
            .min()
            .filter(|d| d.0 < 75)
            .map(|d| d.1)
    }
    /// Little Agnes, rung.
    pub(super) fn ring_little(&mut self) {
        if self.pl.ghost || self.in_scene() {
            return;
        }
        self.sfx_me(sfx::S_BELL);
        if let Some(mut w) = self.hill.on.take() {
            let far = self.hill_far(&w);
            if far < RINGS && !w.lulled() && matches!(w.way, Way::Walk | Way::Sit) {
                w.calm = true;
                w.turn_home();
                self.msg(
                    "It stops, with a foot in the air. Then the great bell rings once, low, and the island turns round, and goes home, looking where it treads.",
                    C_GOOD,
                );
                self.pl.fame += 20;
            } else {
                let s = if far < RINGS {
                    "The great bell answers. It knows that thou art there."
                } else {
                    "A long way off another bell answers. It is out, somewhere, and cannot come."
                };
                self.msg(s, C_HILL);
            }
            self.hill.on = Some(w);
            return;
        }
        let Some(t) = self.hill_quay() else {
            self.msg(
                "She rings, and hums a little afterwards. Nothing answers. She wants open water, by one of the towns where it has been.",
                C_SYS,
            );
            return;
        };
        if self.foes_near() {
            self.msg("Not with foes at thy heels.", C_WARN);
        } else if self.hill.rode == Sim::day(self.time) + 1 {
            self.msg(
                "Out on the water the great bell answers, slowly. It has only just lain down. Ask it tomorrow.",
                C_HILL,
            );
        } else {
            self.win = Win::Bell(t);
        }
        self.touch_ui();
    }
    /// Where it will carry one from town `t`.
    pub(crate) fn hill_ways(&self, t: usize) -> Vec<usize> {
        (KINDS[TRODDEN].at.iter().map(|a| a.0))
            .filter(|&o| o != t && there(o))
            .collect()
    }
    /// Up, between the crabs and the sea-pinks, and off.
    pub(crate) fn ride_hill(&mut self, to: usize) {
        let Win::Bell(from) = self.win else { return };
        self.win = Win::None;
        self.touch_ui();
        let bell = self.pl.count(item_idx("littlebell")) > 0;
        if !bell || self.hill_quay() != Some(from) || !self.hill_ways(from).contains(&to) {
            return;
        }
        let Some((sea, turn)) = self.hill_sea(to) else {
            return;
        };
        let mid = self.map.city_mid(to);
        // (out of doors, and clear of its feet)
        let street = |&(x, y): &(i32, i32)| {
            inb(x, y)
                && self.map.passable(x, y)
                && self.map.reach[idx(x, y)]
                && self.map.building_at(x, y).is_none()
        };
        let (x, y) = (4..14)
            .flat_map(|r| DIRS.map(|(dx, dy)| (mid.0 + dx * r, mid.1 + dy * r)))
            .find(street)
            .unwrap_or(mid);
        self.dev_tp(x, y);
        self.time += crate::sim::DAY * 0.3;
        // (days are told from nought, and nought is never)
        self.hill.rode = Sim::day(self.time) + 1;
        self.scene_shade = 1.0;
        let f = |p: (i32, i32)| (p.0 as f32, p.1 as f32);
        let mut route = vec![f(sea), f(turn), f(mid)];
        route.dedup();
        self.hill.on = Some(self.hill_calm(to, route, Way::Sit));
        self.msg(
            &format!(
                "It puts one foot up on the shore, and waits. There is a bench by the steeple door, with a name cut in it. Then there is only weather, and the deep going by below with lamps in it; and by and by the smell of chimneys. It sets thee down in {}, and somebody brings it a chair.",
                name(to)
            ),
            C_LORE,
        );
    }

    /// How far the player is from it (very far, in another land).
    fn hill_far(&self, w: &Walk) -> f32 {
        let e = &self.ents[0];
        let (x, y) = e.tile();
        if self.map.realm(x, y) != self.map.realm(w.x as i32, w.y as i32) {
            return 9999.0;
        }
        e.dist(w.x, w.y)
    }

    fn spray(&mut self, x: f32, y: f32, r: f32) {
        let a = self.hill_rnd() * std::f32::consts::TAU;
        let (c, s) = (a.cos(), a.sin());
        let ground = self.map.surface(x as i32, y as i32);
        self.blast.bits.push(blast::Bit {
            p: [x + c * r, y + s * r, ground + 0.2],
            v: [c * 1.4, s * 1.4, 3.5],
            t: 0.0,
            life: 1.4,
            k: blast::BIT_DUST,
            col: 0xc8d8dcff,
            s: 0.55,
        });
    }
    /// (for what nobody would reckon up afterwards)
    fn hill_rnd(&mut self) -> f32 {
        let t = (self.time * 977.0) as i32;
        crate::render::h2(t, self.blast.bits.len() as i32, 0x6874)
    }

    /// A foot comes down.
    fn hill_steps(&mut self, w: &mut Walk, x: f32, y: f32) {
        let (cx, cy) = (x.round() as i32, y.round() as i32);
        if !inb(cx, cy) {
            return;
        }
        let far = self.hill_far(w);
        let seen = far < SIGHT;
        if seen {
            self.sfx(sfx::S_THUD, x, y);
            let k = if w.lulled() { 0.12 } else { 0.5 };
            self.shake = self.shake.max(k * (1.0 - far / 20.0).max(0.0));
        }
        if self.map.tile(cx, cy) == T_WATER {
            if seen {
                for _ in 0..4 {
                    self.spray(x, y, 0.8);
                }
            }
            return;
        }
        if w.lulled() {
            return;
        }
        // what is under it
        let (bodies, bits) = (self.blast.bodies.len(), self.blast.bits.len());
        let mut houses = vec![];
        for ty in cy - 1..=cy + 1 {
            for tx in cx - 1..=cx + 1 {
                if !inb(tx, ty) || (tx as f32 - x).hypot(ty as f32 - y) > FOOT {
                    continue;
                }
                if let Some(b) = self.map.building_at(tx, ty) {
                    let h = self.map.house_of(b);
                    if !houses.contains(&h) {
                        houses.push(h);
                    }
                    if !self.twisters.torn(b) {
                        continue;
                    }
                }
                let out = [(tx as f32 - x) * 2.0, (ty as f32 - y) * 2.0, 3.0];
                self.tear(tx, ty, out);
            }
        }
        for h in houses {
            let k = match w.hit.iter().position(|o| o.0 == h) {
                Some(k) => k,
                None => {
                    w.hit.push((h, 0));
                    w.hit.len() - 1
                }
            };
            w.hit[k].1 += 1;
            // (twice, and it gives way)
            if w.hit[k].1 == 2 && w.crushed < HOUSES && !self.twisters.torn(h) {
                w.crushed += 1;
                self.unroof(h, &move |a, b| [(a - x) * 1.2, (b - y) * 1.2, 1.0]);
            }
        }
        if !seen {
            self.blast.bodies.truncate(bodies);
            self.blast.bits.truncate(bits);
            return;
        }
        // and who
        for i in 0..self.ents.len() {
            let e = &self.ents[i];
            if e.dead || e.fl > 0 || i == 0 && (self.pl.ghost || self.crow.is_some()) {
                continue;
            }
            let (dx, dy) = (e.x - x, e.y - y);
            if dx.hypot(dy) > FOOT + 0.5 {
                continue;
            }
            // (under a roof that stands one is safe)
            let (tx, ty) = e.tile();
            if self
                .map
                .building_at(tx, ty)
                .is_some_and(|b| !self.twisters.torn(b))
            {
                continue;
            }
            self.fling(i, (dx + 0.01, dy), 3.5, 2.5);
            match self.ents[i].k {
                EK::Player => {
                    self.msg(
                        "A foot as large as a cart comes down beside thee, and thou goest up!",
                        C_WARN,
                    );
                    let n = w.rng.range(8, 16);
                    self.damage(0, n, false);
                }
                EK::Mon(_) => {
                    let n = w.rng.range(20, 40);
                    self.damage(i, n, false);
                }
                EK::Npc(_) => self.ents[i].talk("Aaaaah!", 0xffffffff),
            }
        }
    }

    /// People get out of its way, and say what they think of it.
    fn hill_frights(&mut self, w: &mut Walk) {
        if self.in_scene() {
            return;
        }
        let mut ran = 0;
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            let d = e.dist(w.x, w.y);
            if e.dead || e.fl > 0 || d > 9.0 || !matches!(e.k, EK::Npc(_)) {
                continue;
            }
            if !w.calm && e.say.t <= 0.0 && w.rng.f() < 0.12 {
                let s = CRIES[w.rng.range(0, CRIES.len() as i32 - 1) as usize];
                self.ents[i].talk(s, 0xffffffff);
            }
            if w.way == Way::Sit
                || w.lulled()
                || d > 7.0
                || ran >= 3
                || !self.ents[i].path.is_empty()
            {
                continue;
            }
            let (x, y) = self.ents[i].tile();
            if self.map.building_at(x, y).is_some() {
                continue;
            }
            let (ux, uy) = ((x as f32 - w.x) / d.max(0.5), (y as f32 - w.y) / d.max(0.5));
            let to = ((x as f32 + ux * 6.0) as i32, (y as f32 + uy * 6.0) as i32);
            let Some((tx, ty)) = self.map.nearest_open(to.0, to.1, 3) else {
                continue;
            };
            let k = self.walker(i);
            if let Some(p) = self
                .map
                .find_path_as(x, y, tx, ty, 0, k)
                .filter(|p| p.len() < 14)
            {
                self.ents[i].path = p;
                self.ents[i].running = true;
                ran += 1;
            }
        }
    }

    /// A tune has been played, and played well: does it hear?
    pub(super) fn hill_hears(&mut self) -> bool {
        let Some(mut w) = self.hill.on.take() else {
            return false;
        };
        if self.hill_far(&w) > EARSHOT || !matches!(w.way, Way::Walk | Way::Sit) || w.lulled() {
            self.hill.on = Some(w);
            return false;
        }
        w.tunes += 1;
        (w.way, w.t) = (Way::Sit, 0.0);
        if w.lulled() {
            // it has had what it came for
            w.turn_home();
            let name = name(w.town);
            self.msg(
                &format!("It has shut all six eyes. Then it gets up, and goes home on the tips of its feet; and something falls out of the ship. They will talk of this in {name}."),
                C_GOOD,
            );
            self.pl.fame += 40;
            self.hill_gift(&mut w);
        } else {
            let s = if w.tunes == 1 {
                "It stops, with one foot in the air, and sits down to listen. Play on!"
            } else {
                "Two of its eyes have shut. One more!"
            };
            self.msg(s, C_GOOD);
        }
        self.hill.on = Some(w);
        self.touch_ui();
        true
    }
    /// What falls out of the ship.
    fn hill_gift(&mut self, w: &mut Walk) {
        let (x, y) = self.ents[0].tile();
        let at = self.free_near((x, y), 1, 4).unwrap_or((x, y));
        let id = self.nid();
        let items = vec![
            Item::new(item_idx("pearl"), 1 + (w.rng.f() < 0.4) as u32),
            Item::new(item_idx("amber"), 2),
        ];
        self.corpses.push(Corpse {
            id,
            x: at.0,
            y: at.1,
            name: treasure::CHEST.into(),
            items,
            gold: w.rng.range(180, 420) as i64,
            t: 900.0,
            player: false,
            size: 1.0,
            color: 0x6a4628ff,
            look: None,
            dir8: 3,
            age: 10.0,
        });
        self.sfx(sfx::S_THUD, at.0 as f32, at.1 as f32);
    }

    /// It has lain down again.
    fn hill_gone(&mut self, w: Walk) {
        let s = match (w.crushed, w.lulled()) {
            (_, true) => "Grumholm lies where the charts have it, and the gulls have gone back to it.",
            (0, _) => "Grumholm has lain down in the sea again. It has left a great many puddles, all of one shape.",
            _ => "Grumholm has lain down in the sea again. Behind it there is rather less of everything.",
        };
        self.news(s.into(), C_LORE);
        if w.crushed > 0 {
            if let Some(s) = (self.sim.economy).begin((TRODDEN, w.town, w.town), 4) {
                self.news(s, C_LORE);
            }
        }
    }

    /// Where it is, for the map.
    pub(super) fn hill_mark(&self) -> Option<(&'static str, String, (f32, f32))> {
        let w = self.hill.on.as_ref()?;
        let s = format!("The island of Grumholm, gone to {}", name(w.town));
        (self.hill_far(w) < 9999.0).then(|| ("🏝️", s, (w.x, w.y)))
    }
}

fn heading(a: (f32, f32), b: (f32, f32)) -> (i32, i32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    if dx.abs() >= dy.abs() {
        (if dx < 0.0 { -1 } else { 1 }, 0)
    } else {
        (0, if dy < 0.0 { -1 } else { 1 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Mason", false, 0, "bard", [0, 0, 0]);
        g.dev.god = true;
        g.spawners.iter_mut().for_each(|s| s.t = 1e9);
        g
    }
    fn by_the_sea(g: &Game) -> Vec<usize> {
        (0..TOWNS)
            .filter(|&t| there(t) && g.hill_sea(t).is_some())
            .collect()
    }
    fn till(g: &mut Game, most: f32, f: impl Fn(&Game) -> bool) {
        for _ in 0..(most / 0.05) as i32 {
            if f(g) {
                return;
            }
            g.update(0.05);
        }
        panic!("never: {:?}", g.hill.on);
    }

    #[test]
    fn there_are_towns_by_the_sea_and_the_books_know_them() {
        let g = game();
        assert_eq!(KINDS[TRODDEN].id, "trodden");
        for &(t, _) in KINDS[TRODDEN].at {
            assert!(there(t) && g.hill_sea(t).is_some(), "{t} {}", name(t));
        }
    }

    #[test]
    fn it_comes_of_itself_and_goes_home_and_the_town_is_mended() {
        let mut g = game();
        let t = by_the_sea(&g)[0];
        assert!(g.rouse_hill(Some(t)));
        let (mx, my) = g.map.city_mid(t);
        let p = g.map.nearest_open(mx + 6, my, 9).unwrap();
        g.dev_tp(p.0, p.1);
        till(&mut g, 200.0, |g| {
            g.hill.on.as_ref().unwrap().way == Way::Sit
        });
        let w = g.hill.on.clone().unwrap();
        assert!((w.x - mx as f32).abs() < 0.1 && (w.y - my as f32).abs() < 0.1);
        assert!(
            !g.scars.tiles.is_empty() || w.crushed > 0,
            "it broke nothing"
        );
        till(&mut g, 300.0, |g| g.hill.on.is_none());
        assert!(w.crushed <= HOUSES);
        // (out of sight, a day on)
        g.dev_tp(5, 5);
        g.time += rebuild::DONE_AT + 1.0;
        for _ in 0..400 {
            g.update(0.05);
        }
        assert!(g.scars.houses.is_empty());
    }

    #[test]
    fn three_tunes_send_it_home_on_tiptoe() {
        let mut g = game();
        let t = by_the_sea(&g)[0];
        g.rouse_hill(Some(t));
        till(&mut g, 60.0, |g| g.hill.on.as_ref().unwrap().gone > 4.0);
        assert!(!g.hill_hears(), "too far to hear");
        for k in 1..=3 {
            let w = g.hill.on.clone().unwrap();
            (g.ents[0].x, g.ents[0].y) = (w.x + 5.0, w.y);
            let chests = g.corpses.len();
            assert!(g.hill_hears(), "tune {k}");
            assert_eq!(g.corpses.len(), chests + (k == 3) as usize);
        }
        let w = g.hill.on.clone().unwrap();
        assert!(w.lulled() && w.home);
        let (scars, houses) = (g.scars.tiles.len(), w.crushed);
        assert!(!g.hill_hears(), "it has had enough");
        till(&mut g, 200.0, |g| {
            let Some(w) = &g.hill.on else { return true };
            assert_eq!(w.crushed, houses);
            false
        });
        assert_eq!(g.scars.tiles.len(), scars);
        assert!(!g.sim.economy.troubles.iter().any(|t| t.key.0 == TRODDEN));
    }

    #[test]
    fn it_turns_up_by_chance_and_when_is_saved() {
        let mut g = game();
        g.update(0.05);
        let next = g.hill.next.unwrap();
        assert!((3..=10).contains(&(next - Sim::day(g.time))));
        let h = Game::hill_from(&g.hill_line());
        assert_eq!((h.next, h.times), (Some(next), 0));
        assert!(Game::hill_from("").next.is_none());
        g.time = (next as f32 + 0.5) * crate::sim::DAY;
        till(&mut g, 30.0, |g| g.hill.on.is_some());
        assert!(g.hill.next.unwrap() >= next + 6);
    }

    /// As if the quest had been told, to this end.
    fn told(g: &mut Game, how: &str) {
        let text = format!(
            "quest 1 {TALE}\nlua keep.ending = \"{how}\"\nlua finish(\"So.\", \"{how}\")\n"
        );
        g.console("studio");
        assert!(g.studio_take(&text));
        g.studio_cmd("leave");
        (0..20).for_each(|_| g.update(0.05));
        assert_eq!(g.tale_ending(TALE).as_deref(), Some(how));
    }

    #[test]
    fn with_the_bell_it_is_sent_home_or_carries_one() {
        let mut g = game();
        g.pl.add(Item::new(item_idx("littlebell"), 1));
        g.rouse_hill(Some(DUSKHOLD));
        till(&mut g, 60.0, |g| g.hill.on.as_ref().unwrap().gone > 3.0);
        let w = g.hill.on.clone().unwrap();
        (g.ents[0].x, g.ents[0].y) = (w.x + 9.0, w.y + 9.0);
        g.ring_little();
        let w = g.hill.on.clone().unwrap();
        assert!(w.lulled() && w.home && w.way == Way::Walk);
        till(&mut g, 100.0, |g| g.hill.on.is_none());
        // inland nobody hears
        let (x, y) = g.map.city_mid(crate::economy::TOWN);
        g.dev_tp(x, y);
        g.ring_little();
        assert!(!matches!(g.win, Win::Bell(_)));
        // by the water it comes, wherever it goes to: and sets one down dry
        for &(t, _) in KINDS[TRODDEN].at {
            g.hill.on = None;
            g.hill.rode = 0;
            let (x, y) = g.map.ferry[0];
            g.dev_tp(x, y + 2);
            g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
            g.ring_little();
            let Win::Bell(from) = g.win else {
                panic!("{t}: {:?}", g.journal.back())
            };
            assert_eq!(from, DUSKHOLD);
            if t == from {
                g.ui_cmd(&format!("agnes:{t}"));
                assert!(g.hill.on.is_none(), "where one is already");
                continue;
            }
            assert!(g.ui_json().contains(&format!("agnes:{t}\"")));
            g.ui_cmd(&format!("agnes:{t}"));
            let (px, py) = g.ents[0].tile();
            assert!(g.map.passable(px, py), "{t}");
            assert!(g.map.building_at(px, py).is_none(), "{t}: indoors");
            let (mx, my) = g.map.city_mid(t);
            assert!((px - mx).abs().max((py - my).abs()) < 16, "{t}");
            assert_eq!(g.hill.on.as_ref().unwrap().way, Way::Sit);
            (0..30).for_each(|_| g.update(0.05));
        }
        // and not twice in a day
        g.hill.on = None;
        g.win = Win::None;
        let (x, y) = g.map.ferry[0];
        g.dev_tp(x, y + 2);
        g.ring_little();
        assert!(!matches!(g.win, Win::Bell(_)));
        let h = Game::hill_from(&g.hill_line());
        assert_eq!(h.rode, g.hill.rode);
    }

    #[test]
    fn how_the_tale_ended_is_how_it_goes_about() {
        let mut g = game();
        told(&mut g, "hung");
        g.rouse_hill(Some(DUSKHOLD));
        let at = (g.hill.on.as_ref().unwrap().x, g.hill.on.as_ref().unwrap().y);
        till(&mut g, 60.0, |g| {
            g.hill.on.as_ref().is_none_or(|w| (w.x, w.y) != at)
        });
        assert!(g.hill.on.is_none(), "it stays in the bay");
        g.rouse_hill(Some(3));
        assert!(!g.hill.on.as_ref().unwrap().lulled(), "but not elsewhere");

        let mut g = game();
        told(&mut g, "home");
        let (x, y) = g.map.city_mid(3);
        let (x, y) = g.map.nearest_open(x + 5, y, 9).unwrap();
        g.dev_tp(x, y);
        g.rouse_hill(Some(3));
        let (scars, chests) = (g.scars.tiles.len(), g.corpses.len());
        till(&mut g, 120.0, |g| g.hill.on.as_ref().unwrap().home);
        assert_eq!(g.scars.tiles.len(), scars);
        assert_eq!(g.corpses.len(), chests + 1);
    }

    #[test]
    fn nothing_wild_lives_by_the_jetty_where_people_wait() {
        let g = game();
        let (x, y) = g.map.ferry[0];
        for s in &g.spawners {
            let d = &MONS[s.mon];
            let far = (s.x - x).abs().max((s.y - y).abs());
            assert!(
                d.passive || d.domestic || far > s.r + 12,
                "{} at {} {}",
                d.name,
                s.x,
                s.y
            );
        }
    }
}
