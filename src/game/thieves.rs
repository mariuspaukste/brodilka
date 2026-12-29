//! Thieves in the night.
//!
//! **To catch.** When a town sleeps (`rounds.rs`) somebody may come in from
//! between the houses, without a light, let themselves into one of them, and
//! come out with a sack. Now and then they wake the house. Seen, they run:
//! faster than one walks, and slower than one runs. Whoever lays a hand on
//! them has the say: the guard, the sack put back and no more about it, or
//! half of what is in it.
//!
//! **To join.** Or one may ask to be taken along. From then on Nobody (it
//! saves time at the gate) waits somewhere about the town of a night, and
//! has a house: there is a chalk mark at its door, and a strongbox inside,
//! by the wall. Every step in there may wake whoever sleeps: running most,
//! walking less, hidden (`hiding.rs`) hardly. Woken, they shout; the watch
//! comes at a run; and whoever they catch gives it all back, and a fine. What
//! is got out is sold to Nobody, or carried back to whose it was.
//!
//! Nobody is hurt in any of it. How far one is in the trade is saved; what
//! is going on tonight is not, but for the sack.
use super::*;
use crate::sim::Sim;

/// the hours it is done in (`clock_hour`, the small ones past midnight)
const FROM: f32 = 22.5;
const TILL: f32 = 28.3;
/// seconds between one and the next, about
const EVERY: f32 = 75.0;
/// how near one lays a hand on them
const HAND: f32 = 1.45;
/// how far off a thief is gone for good
const GONE: f32 = 23.0;
const RUMMAGE: f32 = 13.0;
/// how long the watch looks for one
const HUE: f32 = 26.0;
/// from so many jobs on one treads softly; and then softer
pub const SOFT: u32 = 3;
pub const SOFTER: u32 = 7;
const C_THIEF: u32 = 0xc8c0d8ff;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Creep,
    In,
    Out,
    Flee,
    Held,
    /// waiting for the watch
    Taken,
}

#[derive(Clone, Debug)]
pub struct Prowl {
    pub id: u32,
    pub phase: Phase,
    /// the house, whose it is, and where in it the box stands
    whose: Vec<String>,
    at: (i32, i32),
    out: (i32, i32),
    t: f32,
    think: f32,
    pub sack: i64,
    cried: bool,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub house: usize,
    pub chest: u32,
    /// where the chalk mark is: before the door, in the street
    pub door: (i32, i32),
    at: (i32, i32),
    whose: String,
    opened: bool,
}

#[derive(Default)]
pub struct Thieves {
    // ---- saved
    pub joined: bool,
    pub jobs: u32,
    /// the last night's work (a day of the calendar)
    pub last: i64,
    /// what the player carries that is somebody else's, and whose
    pub sack: i64,
    pub whose: String,
    // ---- of tonight
    pub prowl: Option<Prowl>,
    /// Nobody, while he is about
    pub nobody: Option<u32>,
    pub job: Option<Job>,
    /// seconds the watch goes on looking for the player, and who of it does
    pub hue: f32,
    watch: Vec<u32>,
    think: f32,
    wait: f32,
    step: (i32, i32),
    /// what is said of it in the streets, and till which day
    pub told: Option<(i64, Vec<String>)>,
}

impl Game {
    /// One of them: no townsman to greet, to put to bed or to talk to of the
    /// weather.
    pub fn is_thief(&self, id: u32) -> bool {
        self.thieves.nobody == Some(id) || self.thieves.prowl.as_ref().is_some_and(|p| p.id == id)
    }
    /// Has this one a sack over the shoulder?
    pub fn has_sack(&self, id: u32) -> bool {
        if id == self.ents[0].id {
            return self.thieves.sack > 0 && !self.pl.ghost;
        }
        (self.thieves.prowl.as_ref()).is_some_and(|p| p.id == id && p.sack > 0)
    }
    /// A guard who is after somebody just now.
    pub(super) fn on_the_hue(&self, id: u32) -> bool {
        self.thieves.watch.contains(&id)
    }
    pub(super) fn small_hours(&self) -> bool {
        let h = self.clock_hour();
        let t = if h < 12.0 { h + 24.0 } else { h };
        // (not under a red moon. Not even they)
        (FROM..TILL).contains(&t) && !self.blood_moon_day()
    }

    /// The houses about here where people sleep: and who does.
    fn sleeping_houses(&self, far: f32) -> Vec<(usize, Vec<usize>)> {
        let mut v: Vec<(usize, Vec<usize>)> = vec![];
        let p = &self.ents[0];
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            if !self.abed(e.id) || e.dist(p.x, p.y) > far {
                continue;
            }
            let (x, y) = e.tile();
            let Some(b) = self.map.building_at(x, y) else {
                continue;
            };
            match v.iter_mut().find(|h| h.0 == b) {
                Some(h) => h.1.push(i),
                None => v.push((b, vec![i])),
            }
        }
        v
    }
    /// Where a strongbox would stand in there: by a wall, not at the door,
    /// and not under anybody's nose.
    fn box_spot(&mut self, b: usize, who: &[usize]) -> Option<(i32, i32)> {
        let floor = self.floor_of(b);
        let free: Vec<(i32, i32)> = (floor.iter().copied())
            .filter(|&(x, y)| {
                let shut = |a: i32, b: i32| !floor.contains(&(x + a, y + b));
                (shut(-1, 0) || shut(0, -1))
                    && who.iter().all(|&i| {
                        let t = self.ents[i].tile();
                        (t.0 - x).abs().max((t.1 - y).abs()) > 1
                    })
                    && !(-1..=1).any(|a| (-1..=1).any(|b| self.map.obj(x + a, y + b) == O_DOOR))
            })
            .collect();
        // (at the back, where it is seen by whoever comes in)
        let mut free = free;
        free.sort_by_key(|t| t.0 + t.1);
        free.truncate(free.len().div_ceil(3));
        (!free.is_empty()).then(|| *self.rng.pick(&free))
    }
    /// Open ground out of doors, `near` to `far` tiles from there.
    pub(super) fn street_spot(
        &mut self,
        at: (i32, i32),
        near: i32,
        far: i32,
    ) -> Option<(i32, i32)> {
        for _ in 0..70 {
            let (dx, dy) = (self.rng.range(-far, far), self.rng.range(-far, far));
            let (x, y) = (at.0 + dx, at.1 + dy);
            if dx.abs().max(dy.abs()) >= near
                && self.map.passable(x, y)
                && self.map.obj(x, y) == O_NONE
                && self.map.building_at(x, y).is_none()
                && !self.ents.iter().any(|e| e.tile() == (x, y))
            {
                return Some((x, y));
            }
        }
        None
    }
    pub(super) fn a_thief(&mut self, name: &str, at: (i32, i32)) -> u32 {
        let id = self.nid();
        let mut e = Ent::new(id, EK::Npc(V_FOLK), name.into(), at.0, at.1, 500);
        e.look = self.rng.next_u32();
        e.anim.vz = self.map.surface(at.0, at.1);
        self.ents.push(e);
        id
    }
    fn say_thief(&mut self, id: u32, s: &str) {
        if let Some(i) = self.find(id) {
            self.ents[i].talk(s, C_THIEF);
        }
    }
    pub(super) fn send_to(&mut self, id: u32, to: (i32, i32), near: i32) -> bool {
        let Some(i) = self.find(id) else { return false };
        let (x, y) = self.ents[i].tile();
        let w = self.walker(i);
        let way = self.map.find_path_as(x, y, to.0, to.1, near, w);
        let ok = way.is_some();
        self.ents[i].path = way.unwrap_or_default();
        ok
    }

    // ------------------------------------------------------------ once a frame

    pub(super) fn thieves_tick(&mut self, dt: f32) {
        self.prowl_tick(dt);
        self.job_tick();
        self.hue_tick(dt);
        self.thieves.wait -= dt;
        if self.thieves.wait > 0.0 {
            return;
        }
        self.thieves.wait = 2.0;
        self.nobody_look();
        if self.thieves.prowl.is_none()
            && self.thieves.job.is_none()
            && self.thieves.hue <= 0.0
            && self.small_hours()
            && !self.in_scene()
            && self.sleep.is_none()
            && !self.pl.ghost
            && self.ents[0].fl == 0
            // (whoever walks a round meets one on the way: `watch.rs`)
            && self.watch.round.is_none()
            && self.rng.chance(2.0 / EVERY)
        {
            self.prowl_begin();
        }
    }

    /// Somebody comes in from between the houses.
    pub(super) fn prowl_begin(&mut self) -> bool {
        let p = &self.ents[0];
        let mine = self.map.building_at(p.tile().0, p.tile().1);
        let mut houses = self.sleeping_houses(24.0);
        houses.retain(|h| Some(h.0) != mine);
        for _ in 0..4 {
            if houses.is_empty() {
                return false;
            }
            let k = self.rng.range(0, houses.len() as i32 - 1) as usize;
            let (b, who) = houses.swap_remove(k);
            let Some(at) = self.box_spot(b, &who) else {
                continue;
            };
            let Some(from) = self.street_spot(at, 9, 15) else {
                continue;
            };
            let id = self.a_thief("somebody in a hood", from);
            if !self.send_to(id, at, 0) {
                self.despawn(&[id]);
                continue;
            }
            self.thieves.prowl = Some(Prowl {
                id,
                phase: Phase::Creep,
                whose: who.iter().map(|&i| self.ents[i].name.clone()).collect(),
                at,
                out: from,
                t: 60.0,
                think: 0.0,
                sack: 0,
                cried: false,
            });
            self.msg(
                "Something moves between the houses, without a light.",
                C_LORE,
            );
            return true;
        }
        false
    }

    fn prowl_tick(&mut self, dt: f32) {
        let Some(mut p) = self.thieves.prowl.take() else {
            return;
        };
        let Some(i) = self.find(p.id) else {
            return;
        };
        let pace = match p.phase {
            Phase::Flee => 4.1,
            Phase::Out => 2.6,
            _ => 1.9,
        };
        if matches!(p.phase, Phase::Creep | Phase::Out | Phase::Flee) {
            self.ents[i].running = p.phase == Phase::Flee;
            self.move_ent(i, pace, dt);
        }
        p.t -= dt;
        p.think -= dt;
        let (x, y) = (self.ents[i].x, self.ents[i].y);
        let d = self.ents[0].dist(x, y);
        let seen = d < 5.5 && !self.pl.hidden && !self.pl.ghost && self.ents[0].fl == 0;
        // a hand on the collar
        if matches!(p.phase, Phase::Creep | Phase::In | Phase::Out | Phase::Flee)
            && d < HAND
            && !self.pl.ghost
            && !self.in_scene()
            && self.ents[0].fl == 0
            // (one of the trade does not run into another by mistake)
            && !self.thieves.joined
        {
            self.hold(&mut p, i);
            self.thieves.prowl = Some(p);
            return;
        }
        match p.phase {
            Phase::Creep => {
                if self.ents[i].tile() == p.at {
                    p.phase = Phase::In;
                    p.t = RUMMAGE;
                    self.ents[i].path.clear();
                } else if self.ents[i].path.is_empty() || p.t <= 0.0 {
                    self.send_to(p.id, p.at, 0);
                    if p.t <= 0.0 || self.ents[i].path.is_empty() {
                        self.despawn(&[p.id]);
                        return;
                    }
                }
            }
            Phase::In => {
                let house = self.map.building_at(p.at.0, p.at.1);
                if !p.cried && p.t < RUMMAGE * 0.45 {
                    p.cried = true;
                    p.sack = self.rng.range(60, 190) as i64;
                    if self.rng.chance(0.4) {
                        self.cry_thief(house, false);
                        p.phase = Phase::Flee;
                        p.t = 40.0;
                    }
                }
                if p.t <= 0.0 {
                    p.phase = Phase::Out;
                    p.t = 60.0;
                    self.send_to(p.id, p.out, 1);
                }
            }
            Phase::Out => {
                if self.ents[i].path.is_empty() || p.t <= 0.0 {
                    self.away(p);
                    return;
                }
            }
            Phase::Flee => {
                if d < 14.0 && p.t < 38.5 && self.whistle(p.id) {
                    // (he looks round: it is what whistles are for)
                    self.ents[i].path.clear();
                    self.ents[i].talk("What was THAT?", C_THIEF);
                    p.think = 2.6;
                }
                if d > GONE || p.t <= 0.0 {
                    self.msg("Over a wall, and away. There is nobody there.", C_WARN);
                    self.away(p);
                    return;
                }
                if p.think <= 0.0 {
                    p.think = 1.1;
                    let from = self.ents[i].path.len();
                    if from < 3 {
                        self.run_away(p.id);
                    }
                }
            }
            Phase::Held => {
                if self.win != Win::Ctx(p.id) || d > 3.0 {
                    // (looked away)
                    self.say_thief(p.id, "Obliged to thee!");
                    p.phase = Phase::Flee;
                    p.t = 25.0;
                    // (with a start, or there would be no letting go)
                    self.thieves.think = self.clock + 1.2;
                    self.run_away(p.id);
                    if self.win == Win::Ctx(p.id) {
                        self.win = Win::None;
                        self.touch_ui();
                    }
                }
            }
            Phase::Taken => {
                let near = (self.thieves.watch.iter())
                    .filter_map(|&g| self.find(g))
                    .any(|g| self.ents[g].dist(x, y) < 1.8);
                if near || p.t <= 0.0 {
                    self.msg("The watch takes them away between two lanterns.", C_SYS);
                    self.thieves.watch.clear();
                    self.despawn(&[p.id]);
                    return;
                }
            }
        }
        if seen && matches!(p.phase, Phase::Creep | Phase::In | Phase::Out) && !self.thieves.joined
        {
            let says = *self.rng.pick(&[
                "Oh, bother.",
                "I am the cat!",
                "Wrong house! Wrong house!",
                "Thou hast not seen me!",
            ]);
            self.say_thief(p.id, says);
            p.phase = Phase::Flee;
            p.t = 40.0;
            self.run_away(p.id);
        }
        self.thieves.prowl = Some(p);
    }

    /// As far from the player as the streets go.
    fn run_away(&mut self, id: u32) {
        let Some(i) = self.find(id) else { return };
        let here = self.ents[i].tile();
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let mut to: Vec<(f32, (i32, i32))> = vec![];
        for _ in 0..7 {
            if let Some(t) = self.street_spot(here, 7, 16) {
                let far = (t.0 as f32 - px).hypot(t.1 as f32 - py);
                let toward = (t.0 as f32 - here.0 as f32) * (px - here.0 as f32)
                    + (t.1 as f32 - here.1 as f32) * (py - here.1 as f32);
                to.push((toward.max(0.0) * 0.3 - far, t));
            }
        }
        to.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, t) in to.into_iter().take(3) {
            if self.send_to(id, t, 1) {
                return;
            }
        }
    }

    /// They got away with it.
    fn away(&mut self, p: Prowl) {
        self.despawn(&[p.id]);
        if p.sack == 0 {
            return;
        }
        let who = p.whose.first().cloned().unwrap_or_default();
        self.tell(vec![
            format!("Thieves were in at {who}'s in the night."),
            "What did they take?".into(),
            "The spoons. And the good cheese.".into(),
            "Not the CHEESE.".into(),
        ]);
    }
    fn tell(&mut self, lines: Vec<String>) {
        self.thieves.told = Some((Sim::day(self.time) + 1, lines));
    }
    /// What there is to say of the night just gone.
    pub(super) fn thief_word(&self) -> Option<Vec<String>> {
        let (till, l) = self.thieves.told.as_ref()?;
        (Sim::day(self.time) <= *till).then(|| l.clone())
    }

    /// The house wakes. If it is `for the player`, the watch comes for them.
    fn cry_thief(&mut self, house: Option<usize>, for_player: bool) {
        let Some(b) = house else { return };
        let who: Vec<usize> = (self.sleeping_houses(40.0).into_iter())
            .filter(|h| h.0 == b)
            .flat_map(|h| h.1)
            .collect();
        for (n, &i) in who.iter().enumerate() {
            self.wake(i);
            if n == 0 {
                self.ents[i].talk("THIEF! Thief in the house! THIEF!", 0xffe0a0ff);
                let (x, y) = (self.ents[i].x, self.ents[i].y);
                self.sfx(sfx::S_HIT, x, y);
            }
            if for_player && !self.pl.hidden {
                self.regard_by(i, -12);
            }
        }
        if for_player {
            self.thieves.hue = HUE;
            self.thieves.think = 0.0;
            self.msg(
                "The house is awake! The watch is coming: get out, or get out of sight.",
                C_WARN,
            );
        } else {
            self.msg("A cry goes up from one of the houses: THIEF!", C_WARN);
        }
    }

    /// A hand on the collar.
    fn hold(&mut self, p: &mut Prowl, i: usize) {
        if p.phase == Phase::Flee && self.clock < self.thieves.think {
            return;
        }
        p.phase = Phase::Held;
        self.ents[i].path.clear();
        self.ents[i].running = false;
        self.ents[0].path.clear();
        self.cancel_activity();
        self.reveal("You step out of the dark.");
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let e = &mut self.ents[i];
        e.dir8 = dir8_of(px - e.x, py - e.y);
        let line = if p.sack > 0 {
            "All right! All right. It is only spoons."
        } else {
            "All right! I have not even DONE anything yet."
        };
        self.say_thief(p.id, line);
        self.win = Win::Ctx(p.id);
        self.touch_ui();
    }

    // ------------------------------------------------------------ Nobody

    /// He is about of a night, where there is work, for one of the trade.
    fn nobody_look(&mut self) {
        let on = self.thieves.joined
            && self.small_hours()
            && (self.thieves.last != self.night() || self.thieves.sack > 0);
        if let Some(id) = self.thieves.nobody {
            let near = self.find(id).is_some_and(|i| {
                let e = &self.ents[i];
                e.dist(self.ents[0].x, self.ents[0].y) < 45.0
            });
            if !near || (!on && self.win != Win::Ctx(id)) {
                self.despawn(&[id]);
                self.thieves.nobody = None;
            }
            return;
        }
        if !on || self.in_scene() || self.ents[0].fl != 0 || self.sleeping_houses(26.0).is_empty() {
            return;
        }
        let at = self.ents[0].tile();
        if let Some(t) = self.street_spot(at, 4, 9) {
            let id = self.a_thief("Nobody", t);
            // (somewhere one can walk to)
            if !self.send_to(id, at, 2) {
                self.despawn(&[id]);
                return;
            }
            let i = self.find(id).unwrap();
            self.ents[i].path.clear();
            self.thieves.nobody = Some(id);
            let way = self.compass_to(t);
            self.msg(
                &format!("A dark lantern opens and shuts, once, to the {way}. It is Nobody."),
                C_LORE,
            );
        }
    }
    /// The night as one, before and after midnight (and the calendar's day
    /// begins at six in the morning, so it is one).
    fn night(&self) -> i64 {
        Sim::day(self.time)
    }

    /// Tonight's house.
    fn give_job(&mut self) -> bool {
        let mut houses = self.sleeping_houses(30.0);
        while !houses.is_empty() {
            let k = self.rng.range(0, houses.len() as i32 - 1) as usize;
            let (b, who) = houses.swap_remove(k);
            let q = &self.map.buildings[b];
            // (the one onto the street, not one between two rooms; or that of
            // the house this was built onto)
            let door = (q.y..q.y + q.h)
                .flat_map(|y| (q.x..q.x + q.w).map(move |x| (x, y)))
                .filter(|t| self.map.obj(t.0, t.1) == O_DOOR)
                .find_map(|t| {
                    [(0, 1), (1, 0), (-1, 0), (0, -1)]
                        .map(|d| (t.0 + d.0, t.1 + d.1))
                        .into_iter()
                        .find(|o| self.map.building_at(o.0, o.1).is_none())
                });
            let Some(door) = door else {
                continue;
            };
            let Some(at) = self.box_spot(b, &who) else {
                continue;
            };
            let chest = self.nid();
            self.corpses.push(Corpse {
                id: chest,
                x: at.0,
                y: at.1,
                name: treasure::CHEST.into(),
                items: vec![],
                gold: 15 + self.rng.range(5, 30) as i64,
                t: 900.0,
                player: false,
                size: 0.8,
                color: 0x6a4628ff,
                look: None,
                dir8: 3,
                age: 10.0,
            });
            self.lock_chest(chest, 40 + 35 * self.thieves.jobs.min(14) as i32);
            self.thieves.job = Some(Job {
                house: b,
                chest,
                door,
                at,
                whose: self.ents[who[0]].name.clone(),
                opened: false,
            });
            return true;
        }
        false
    }
    fn job_over(&mut self) {
        if let Some(j) = self.thieves.job.take() {
            self.corpses.retain(|c| c.id != j.chest);
            self.locks.retain(|l| l.0 != j.chest);
            if self.win == Win::Loot(j.chest) {
                self.win = Win::None;
                self.touch_ui();
            }
        }
    }

    /// How likely one step wakes one who sleeps `d` tiles off.
    pub fn step_wakes(&self, d: f32) -> f32 {
        let gait = if self.pl.hidden {
            0.02
        } else if self.ents[0].running {
            0.3
        } else {
            0.075
        };
        let skill = 1.0 - self.pl.skills[HIDING] as f32 / 2000.0;
        let foot = match self.thieves.jobs {
            SOFTER.. => 0.45,
            SOFT.. => 0.7,
            _ => 1.0,
        };
        gait * skill * foot * (1.35 - d / 6.0).clamp(0.0, 1.2)
    }

    fn job_tick(&mut self) {
        let Some(j) = self.thieves.job.clone() else {
            return;
        };
        let at = self.ents[0].tile();
        let far = (at.0 - j.at.0).abs().max((at.1 - j.at.1).abs());
        if !self.small_hours() || far > 60 || self.pl.ghost {
            self.job_over();
            if !self.pl.ghost {
                self.msg(
                    "It is too late for that house now. There is always a house.",
                    C_SYS,
                );
            }
            return;
        }
        // the box is open
        if !j.opened && self.locked(j.chest).is_none() {
            let worth = 90 + 25 * self.thieves.jobs.min(12) as i64 + self.rng.range(0, 60) as i64;
            self.thieves.sack += worth;
            self.thieves.whose = j.whose.clone();
            if let Some(j) = &mut self.thieves.job {
                j.opened = true;
            }
            self.msg(
                "Candlesticks, a silver cup, somebody's christening spoon. It goes into the sack.",
                C_GOLD,
            );
            self.hud_ver += 1;
        }
        let inside = self.map.building_at(at.0, at.1) == Some(j.house) && self.ents[0].fl == 0;
        if at == self.thieves.step || !inside {
            self.thieves.step = at;
            return;
        }
        self.thieves.step = at;
        if self.thieves.hue > 0.0 {
            return;
        }
        let who: Vec<usize> = (self.sleeping_houses(12.0).into_iter())
            .filter(|h| h.0 == j.house)
            .flat_map(|h| h.1)
            .collect();
        for i in who {
            let d = self.ents[i].dist(at.0 as f32, at.1 as f32);
            if self.rng.chance(self.step_wakes(d)) {
                self.cry_thief(Some(j.house), true);
                return;
            }
        }
    }

    // ------------------------------------------------------------ the watch

    fn hue_tick(&mut self, dt: f32) {
        let held = self.thieves.prowl.as_ref();
        let taken = held.filter(|p| p.phase == Phase::Taken).map(|p| p.id);
        let hue = self.thieves.hue > 0.0;
        if !hue && taken.is_none() {
            if !self.thieves.watch.is_empty() {
                self.thieves.watch.clear();
            }
            return;
        }
        let on = if hue {
            self.thieves.hue -= dt;
            0
        } else {
            match self.find(taken.unwrap()) {
                Some(i) => i,
                None => return,
            }
        };
        let (x, y) = (self.ents[on].x, self.ents[on].y);
        for g in self.thieves.watch.clone() {
            if let Some(i) = self.find(g) {
                self.ents[i].running = !self.ents[i].path.is_empty();
                self.move_ent(i, 4.0, dt);
            }
        }
        if hue {
            // a hand on THE PLAYER'S collar
            let near = (self.thieves.watch.iter())
                .filter_map(|&g| self.find(g))
                .find(|&g| {
                    // (he may have stopped in the middle of a step: on the
                    // next tile, with no wall between, he has hold of one)
                    let e = &self.ents[g];
                    let ((gx, gy), (tx, ty)) = (e.tile(), self.ents[0].tile());
                    let (dx, dy) = (tx - gx, ty - gy);
                    e.dist(x, y) < HAND
                        || (e.fl == self.ents[0].fl
                            && dx.abs().max(dy.abs()) == 1
                            && self.map.can_step_as(gx, gy, dx, dy, self.walker(g)))
                });
            if let Some(g) = near.filter(|_| !self.pl.hidden && !self.pl.ghost) {
                self.caught(g);
                return;
            }
            if self.thieves.hue <= 0.0 || self.pl.ghost {
                self.thieves.hue = 0.0;
                self.thieves.watch.clear();
                self.msg(
                    "The lanterns go off the other way. They have lost thee.",
                    C_GOOD,
                );
                return;
            }
        }
        self.thieves.think -= dt;
        if self.thieves.think > 0.0 {
            return;
        }
        self.thieves.think = 0.7;
        let mut near: Vec<(f32, u32)> = (self.ents.iter())
            .filter(|e| e.k == EK::Npc(V_GUARD) && !e.dead && e.fl == 0)
            .filter(|e| self.info_of(e.id).is_none())
            .map(|e| (e.dist(x, y), e.id))
            .filter(|e| e.0 < 38.0)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(2);
        self.thieves.watch = near.iter().map(|e| e.1).collect();
        let to = self.ents[on].tile();
        for (d, g) in near {
            // (out of sight one is looked for round about)
            if hue && self.pl.hidden && d < 5.0 {
                if self.rng.chance(0.3) {
                    let away = self.street_spot(to, 3, 8).unwrap_or(to);
                    self.send_to(g, away, 0);
                }
                continue;
            }
            // (all the way: a step short may be the wrong side of a wall)
            if !self.send_to(g, to, 0) {
                self.send_to(g, to, 1);
            }
            if self.rng.chance(0.12) {
                if let Some(i) = self.find(g) {
                    let l = *self
                        .rng
                        .pick(&["Halt, in there!", "This way!", "I see a sack!"]);
                    self.ents[i].talk(l, 0xffffffff);
                }
            }
        }
    }
    fn info_of(&self, id: u32) -> Option<()> {
        let i = self.find(id)?;
        self.info(i).filter(|f| !f.name.is_empty()).map(|_| ())
    }

    /// The watch has the player.
    fn caught(&mut self, g: usize) {
        let fine = (self.pl.gold / 4).clamp(0, 150);
        self.pl.gold -= fine;
        self.pl.karma = (self.pl.karma - 150).max(-15000);
        let had = std::mem::take(&mut self.thieves.sack) > 0;
        self.thieves.hue = 0.0;
        self.thieves.watch.clear();
        self.thieves.last = self.night();
        self.ents[0].path.clear();
        self.cancel_activity();
        self.job_over();
        self.ents[g].talk(
            if had {
                "I will have that sack. And thou wilt go home."
            } else {
                "In at a stranger's door, at this hour? Go HOME."
            },
            0xffffffff,
        );
        self.msg(
            &format!("The watch has thee by the collar. A fine of {fine} gold; the rest goes back where it was. You have lost some karma."),
            C_WARN,
        );
        self.tell(vec![
            "They caught somebody in the night, with a sack.".into(),
            "Who was it?".into(),
            "I will not say. But do not turn round.".into(),
        ]);
        self.hud_ver += 1;
        self.touch_ui();
    }

    // ------------------------------------------------------------ talk

    /// What one of them says when come to.
    pub(super) fn thief_says(&mut self, id: u32) -> Option<String> {
        if !self.is_thief(id) {
            return None;
        }
        if self.thieves.nobody != Some(id) {
            // (a colleague)
            if self.thieves.joined {
                return Some("Evening. This one is mine. Mind the third stair.".into());
            }
            let mut p = self.thieves.prowl.take()?;
            let line = match p.phase {
                Phase::Taken => "Go on, look. Everybody else does.",
                _ => {
                    if let Some(i) = self.find(id) {
                        self.hold(&mut p, i);
                    }
                    "All right! All right. It is only spoons."
                }
            };
            self.thieves.prowl = Some(p);
            return Some(line.into());
        }
        let t = &self.thieves;
        Some(if t.sack > 0 {
            "Set it down softly. Let us see what they were keeping from thee.".into()
        } else if let Some(j) = &t.job {
            let way = self.compass_to(j.door);
            format!(
                "{}'s, to the {way}. Chalk at the door, a box by the wall. Do not RUN in there.",
                j.whose
            )
        } else {
            match t.jobs {
                0 => "They call me Nobody. It saves time at the gate.".into(),
                1 | 2 => "Thou walkest like a cow, but thou hast come back.".to_string(),
                _ => "I did not hear thee come. That is the best thing I have said to anybody."
                    .into(),
            }
        })
    }
    pub(crate) fn thief_asks(&self, id: u32) -> Option<Vec<(String, String)>> {
        if !self.is_thief(id) {
            return None;
        }
        let ask = |l: String, c: &str| (l, format!("thief:{c}:{id}"));
        let t = &self.thieves;
        if t.nobody == Some(id) {
            let mut v = vec![];
            if t.sack > 0 {
                v.push(ask(
                    format!("What wilt thou give me? · {} gp", self.fence()),
                    "sell",
                ));
            } else if t.job.is_none() && t.last != self.night() {
                v.push(ask("Is there a house?".into(), "job"));
            }
            v.push(ask("I am done with this trade".into(), "quit"));
            return Some(v);
        }
        let p = t.prowl.as_ref()?;
        if p.phase != Phase::Held {
            return Some(vec![]);
        }
        let mut v = vec![ask("Guard! Over here!".into(), "guard")];
        if p.sack > 0 {
            v.push(ask("Put it back, and go home".into(), "back"));
            v.push(ask(
                format!("Half, and I saw nothing · {} gp", p.sack / 2),
                "half",
            ));
        } else {
            v.push(ask("Go home".into(), "back"));
        }
        if !t.joined && !self.watch.joined {
            v.push(ask("Take me along next time".into(), "join"));
        }
        Some(v)
    }
    /// What Nobody gives for the sack.
    fn fence(&self) -> i64 {
        self.thieves.sack * (60 + self.thieves.jobs.min(10) as i64 * 2) / 100
    }
    /// Is this the one whose things the player carries?
    pub(super) fn is_theirs(&self, i: usize) -> bool {
        self.thieves.sack > 0 && self.ents[i].name == self.thieves.whose
    }

    pub(crate) fn thief_cmd(&mut self, what: &str, id: u32) {
        if self.pl.ghost {
            return;
        }
        let Some(i) = self.find(id) else { return };
        if what == "return" {
            if self.is_theirs(i) && self.ents[i].dist(self.ents[0].x, self.ents[0].y) < 5.0 {
                self.thieves.sack = 0;
                self.thieves.last = self.night();
                self.job_over();
                self.pl.karma = (self.pl.karma + 120).min(15000);
                self.regard_by(i, 30);
                self.ents[i].talk(
                    "My mother's spoon! Where didst thou... no. I will not ask. Thank thee.",
                    0xf0ead8ff,
                );
                self.msg("You have gained some karma.", C_GOOD);
                self.win = Win::None;
                self.hud_ver += 1;
                self.touch_ui();
            }
            return;
        }
        let asked = format!("thief:{what}:{id}");
        if !(self.thief_asks(id)).is_some_and(|a| a.iter().any(|a| a.1 == asked)) {
            return;
        }
        self.win = Win::None;
        self.touch_ui();
        match what {
            "job" => {
                if self.give_job() {
                    let l = self.thief_says(id).unwrap_or_default();
                    self.say_thief(id, &l);
                    let j = self.thieves.job.as_ref().unwrap();
                    let (whose, way) = (j.whose.clone(), self.compass_to(j.door));
                    self.msg(
                        &format!("Tonight: {whose}'s house, to the {way}, with chalk at the door. Walk, do not run; hidden is better still. Tap the box to pick its lock, and bring the sack to Nobody."),
                        C_LORE,
                    );
                } else {
                    self.say_thief(id, "Nothing tonight. They are all awake, or all poor.");
                }
                return;
            }
            "sell" => {
                let gold = self.fence();
                self.thieves.sack = 0;
                self.thieves.jobs += 1;
                self.thieves.last = self.night();
                self.job_over();
                self.pl.gold += gold;
                self.pl.karma = (self.pl.karma - 60).max(-15000);
                self.sfx_me(sfx::S_COIN);
                self.msg(&format!("Nobody counts out {gold} gold, in the dark, and does not miscount. You have lost some karma."), C_GOLD);
                let l = match self.thieves.jobs {
                    SOFT => {
                        self.msg("Nobody has shown thee how to walk on the side of the foot. Thy steps wake people less.", C_GOOD);
                        "Come here. Not on the heel. On the SIDE of the foot. So."
                    }
                    SOFTER => {
                        self.msg(
                            "Thou breathest with the sleepers now. Thy steps wake hardly anybody.",
                            C_GOOD,
                        );
                        "Breathe when they breathe. There. Now thou art nobody too."
                    }
                    _ => "A pleasure. I was never here.",
                };
                self.say_thief(id, l);
                self.tell(vec![
                    format!("There was somebody in at {}'s.", self.thieves.whose),
                    "Did they see who?".into(),
                    "Nobody, they say.".into(),
                    "Him AGAIN.".into(),
                ]);
                self.hud_ver += 1;
                return;
            }
            "quit" => {
                self.thieves.joined = false;
                self.thieves.sack = 0;
                self.job_over();
                self.say_thief(id, "Good. It is no trade for anybody. That is why I do it.");
                self.msg("You are out of the thieves' trade.", C_SYS);
                return;
            }
            _ => {}
        }
        let Some(mut p) = self.thieves.prowl.take() else {
            return;
        };
        let owner = (p.whose.first()).and_then(|n| self.ents.iter().position(|e| e.name == *n));
        match what {
            "guard" => {
                let gold = 45 + p.sack / 3 + self.watch_bounty();
                self.pl.gold += gold;
                self.pl.karma = (self.pl.karma + 150).min(15000);
                self.pl.fame = (self.pl.fame + 40).min(15000);
                if let Some(o) = owner {
                    self.regard_by(o, 25);
                }
                self.sfx_me(sfx::S_COIN);
                self.say_thief(p.id, "Oh, WELL. I suppose that is fair.");
                self.msg(
                    &format!("The watch pays {gold} gold for a thief. You have gained some karma."),
                    C_GOLD,
                );
                let who = p.whose.first().cloned().unwrap_or_default();
                self.tell(vec![
                    format!("They caught the thief who was in at {who}'s."),
                    "Who did?".into(),
                    "That one there. By the collar!".into(),
                ]);
                p.sack = 0;
                p.phase = Phase::Taken;
                p.t = 9.0;
                self.thieves.think = 0.0;
            }
            "back" => {
                if p.sack > 0 {
                    self.pl.karma = (self.pl.karma + 80).min(15000);
                    if let Some(o) = owner {
                        self.regard_by(o, 10);
                    }
                    self.msg(
                        "The sack goes back in at the window. You have gained some karma.",
                        C_GOOD,
                    );
                }
                self.say_thief(p.id, "Thou art a strange one. Good night.");
                self.leave(&mut p);
            }
            "half" => {
                let gold = p.sack / 2;
                self.pl.gold += gold;
                self.pl.karma = (self.pl.karma - 100).max(-15000);
                self.sfx_me(sfx::S_COIN);
                self.msg(
                    &format!("{gold} gold, still warm. You have lost some karma."),
                    C_GOLD,
                );
                self.say_thief(p.id, "And they call ME a thief.");
                self.leave(&mut p);
            }
            _ => {
                self.thieves.joined = true;
                self.thieves.last = -1;
                self.pl.karma = (self.pl.karma - 40).max(-15000);
                self.pl.add(Item::new(item_idx("lockpick"), 4));
                self.say_thief(
                    p.id,
                    "Thou? Ha! ...Well. Ask for Nobody. He will find thee.",
                );
                self.msg("Four lockpicks are pressed into thy hand. Of a night, when the town sleeps, Nobody will be about.", C_LORE);
                self.leave(&mut p);
            }
        }
        self.hud_ver += 1;
        self.thieves.prowl = Some(p);
    }
    fn leave(&mut self, p: &mut Prowl) {
        p.sack = 0;
        p.phase = Phase::Flee;
        p.t = 6.0;
        self.thieves.think = self.clock + 9.0;
        self.run_away(p.id);
    }

    // ------------------------------------------------------------ saved

    pub fn thieves_line(&self) -> String {
        let t = &self.thieves;
        format!(
            "{} {} {} {} {}",
            t.joined as u8, t.jobs, t.last, t.sack, t.whose
        )
    }
    pub fn thieves_from(s: &str) -> Thieves {
        let mut w = s.splitn(5, ' ');
        let mut n = || w.next().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        let (joined, jobs, last, sack) = (n() == 1, n().max(0) as u32, n(), n().max(0));
        Thieves {
            joined,
            jobs,
            last,
            sack,
            whose: w.next().unwrap_or("").to_string(),
            ..Default::default()
        }
    }

    /// `thief`: one comes; `thief join`, `thief nobody`, `thief job`.
    pub(super) fn thieves_console(&mut self, a: &[&str]) -> String {
        if !self.small_hours() {
            return "! they come when the town sleeps, and not under a red moon (time 0.8)".into();
        }
        match a.first().copied() {
            Some("join") => {
                self.thieves.joined = true;
                self.thieves.last = -1;
                self.pl.add(Item::new(item_idx("lockpick"), 4));
                self.nobody_look();
                match self.thieves.nobody.and_then(|id| self.find(id)) {
                    Some(i) => {
                        let (x, y) = self.ents[i].tile();
                        format!("thou art of the trade: Nobody is at {x} {y}")
                    }
                    None => "thou art of the trade: Nobody will be about".into(),
                }
            }
            Some("job") => {
                self.job_over();
                if !self.give_job() {
                    return "! nobody sleeps near here".into();
                }
                let j = self.thieves.job.as_ref().unwrap();
                format!(
                    "{}'s, the door at {} {}, the box at {} {}",
                    j.whose, j.door.0, j.door.1, j.at.0, j.at.1
                )
            }
            _ => {
                if let Some(p) = self.thieves.prowl.take() {
                    self.despawn(&[p.id]);
                }
                if !self.prowl_begin() {
                    return "! nobody sleeps near here".into();
                }
                let p = self.thieves.prowl.as_ref().unwrap();
                format!(
                    "one comes from {} {}, for {}'s ({} {})",
                    p.out.0, p.out.1, p.whose[0], p.at.0, p.at.1
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DAY;

    /// Thornmere, asleep.
    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Rowan", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        (g.ents[0].x, g.ents[0].y) = (88.0, 78.0);
        g.time = DAY * 2.8;
        run(&mut g, 0.1);
        g
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs / 0.05) as usize {
            g.ents[0].hp = g.ents[0].mhp;
            g.time = DAY * 2.8;
            g.update(0.05);
        }
    }
    /// Beside the thief, wherever they are.
    fn grab(g: &mut Game) -> u32 {
        for _ in 0..200 {
            let Some(p) = &g.thieves.prowl else { break };
            if p.phase == Phase::Held {
                return p.id;
            }
            let i = g.find(p.id).unwrap();
            let (x, y) = (g.ents[i].x, g.ents[i].y);
            (g.ents[0].x, g.ents[0].y) = (x, y);
            run(g, 0.05);
        }
        panic!("not caught");
    }

    #[test]
    fn a_thief_comes_goes_in_and_is_away_with_a_sack() {
        let mut g = game();
        let (mut done, mut nabbed) = (0, 0);
        // (nine in ten get in, or are caught at it; now and then one is not up to it)
        for _ in 0..10 {
            assert!(g.prowl_begin());
            let p = g.thieves.prowl.clone().unwrap();
            // (watched from a rooftop)
            g.pl.hidden = true;
            (g.ents[0].x, g.ents[0].y) = (88.0, 78.0);
            let mut inside = false;
            for _ in 0..2700 {
                run(&mut g, 0.05);
                g.pl.hidden = true;
                let Some(q) = &g.thieves.prowl else { break };
                inside |= q.phase == Phase::In;
                assert!(q.id == p.id);
            }
            // (or straight into the arms of whoever lay in wait)
            if (g.thieves.prowl.as_ref()).is_some_and(|q| q.phase == Phase::Held) {
                g.thieves.prowl = None;
                g.despawn(&[p.id]);
                g.win = Win::None;
                nabbed += 1;
            }
            assert!(g.thieves.prowl.is_none(), "still about");
            assert!(g.find(p.id).is_none());
            done += (inside && g.thief_word().is_some()) as i32;
            g.thieves.told = None;
            // (whoever was woken, back to bed)
            g.rounds = Default::default();
            run(&mut g, 0.1);
        }
        assert!(done >= 4 && done + nabbed >= 7, "{done} {nabbed}");
    }

    #[test]
    fn a_hand_on_the_collar_has_the_say() {
        for what in ["guard", "back", "half", "join"] {
            let mut g = game();
            assert!(g.prowl_begin());
            g.thieves.prowl.as_mut().unwrap().sack = 100;
            let id = grab(&mut g);
            assert!(g.win == Win::Ctx(id));
            let (gold, karma) = (g.pl.gold, g.pl.karma);
            g.thief_cmd(what, id);
            assert!(g.win == Win::None);
            match what {
                "guard" => assert!(g.pl.gold > gold && g.pl.karma > karma),
                "back" => assert!(g.pl.gold == gold && g.pl.karma > karma),
                "half" => assert!(g.pl.gold == gold + 50 && g.pl.karma < karma),
                _ => assert!(g.thieves.joined && g.pl.count(item_idx("lockpick")) >= 4),
            }
            run(&mut g, 14.0);
            assert!(g.find(id).is_none(), "{what}: still there");
        }
    }

    #[test]
    fn they_run_faster_than_one_walks_and_let_go_they_are_off() {
        let mut g = game();
        assert!(g.prowl_begin());
        let id = grab(&mut g);
        g.win = Win::None;
        run(&mut g, 1.0);
        let i = g.find(id).unwrap();
        assert!(g.ents[i].dist(g.ents[0].x, g.ents[0].y) > 2.0);
        assert_eq!(g.thieves.prowl.as_ref().unwrap().phase, Phase::Flee);
        const { assert!(4.1 > PLAYER_SPEED && 4.1 < PLAYER_SPEED * RUN_SPEED) };
    }

    #[test]
    fn a_nights_work_is_done_and_paid() {
        let mut g = game();
        g.thieves.joined = true;
        g.thieves.last = -1;
        run(&mut g, 6.0);
        let id = g.thieves.nobody.expect("Nobody about");
        g.thief_cmd("job", id);
        let j = g.thieves.job.clone().expect("a house");
        assert!(g.locked(j.chest).is_some());
        assert_eq!(g.map.building_at(j.at.0, j.at.1), Some(j.house));
        assert!(g.map.building_at(j.door.0, j.door.1).is_none());
        // (on the quietest of feet)
        g.pl.skills[HIDING] = 1000;
        g.pl.skills[LOCKPICK] = 1000;
        g.pl.add(Item::new(item_idx("lockpick"), 40));
        (g.ents[0].x, g.ents[0].y) = (j.at.0 as f32, j.at.1 as f32);
        for _ in 0..12 {
            if g.locked(j.chest).is_some() {
                g.arrive(Pending::Loot(j.chest));
                run(&mut g, 3.0);
            }
        }
        run(&mut g, 0.2);
        assert!(g.thieves.sack > 0 && g.has_sack(g.ents[0].id));
        // it is there after a save, and whose
        let t = Game::thieves_from(&g.thieves_line());
        assert!(t.sack == g.thieves.sack && t.whose == j.whose && t.joined);
        let i = g.find(id).expect("he waits");
        (g.ents[0].x, g.ents[0].y) = (g.ents[i].x + 1.0, g.ents[i].y);
        let gold = g.pl.gold;
        g.thief_cmd("sell", id);
        assert!(g.pl.gold > gold && g.thieves.jobs == 1 && g.thieves.sack == 0);
        // and that is all for tonight
        assert!(!g
            .thief_asks(id)
            .unwrap()
            .iter()
            .any(|a| a.1.contains("job")));
        run(&mut g, 5.0);
        assert!(g.thieves.nobody.is_none());
    }

    #[test]
    fn the_house_wakes_and_the_watch_comes() {
        let mut g = game();
        // (a house that is not a long way from every guard)
        let mut j = None;
        for _ in 0..40 {
            assert!(g.give_job());
            let at = g.thieves.job.as_ref().unwrap().at;
            let near = (g.ents.iter())
                .filter(|e| e.k == EK::Npc(V_GUARD) && !e.dead && e.fl == 0)
                .any(|e| e.dist(at.0 as f32, at.1 as f32) < 14.0);
            if near {
                j = g.thieves.job.clone();
                break;
            }
        }
        let j = j.expect("a house with a guard near it");
        (g.ents[0].x, g.ents[0].y) = (j.at.0 as f32, j.at.1 as f32);
        g.pl.gold = 400;
        g.thieves.sack = 120;
        g.thieves.whose = j.whose.clone();
        g.cry_thief(Some(j.house), true);
        assert!(g.sleeping_houses(12.0).iter().all(|h| h.0 != j.house));
        run(&mut g, HUE + 1.0);
        assert!(g.thieves.hue <= 0.0 && g.thieves.watch.is_empty());
        assert!(
            g.thieves.sack == 0 && g.pl.gold == 300,
            "stood there, and caught"
        );
        assert!(g.thieves.job.is_none());
        // running wakes more than walking, hidden least; and it is learnt
        g.ents[0].running = true;
        let run_ = g.step_wakes(2.0);
        g.ents[0].running = false;
        let walk = g.step_wakes(2.0);
        g.pl.hidden = true;
        let hid = g.step_wakes(2.0);
        g.pl.hidden = false;
        g.thieves.jobs = SOFTER;
        assert!(run_ > walk && walk > hid && g.step_wakes(2.0) < walk * 0.6);
    }

    #[test]
    fn it_may_be_carried_back() {
        let mut g = game();
        let (_, who) = g.sleeping_houses(30.0).remove(0);
        let i = who[0];
        g.thieves.sack = 90;
        g.thieves.whose = g.ents[i].name.clone();
        (g.ents[0].x, g.ents[0].y) = (g.ents[i].x, g.ents[i].y);
        let (id, r, k) = (g.ents[i].id, g.regard(i), g.pl.karma);
        g.arrive(Pending::Talk(id));
        assert!(g
            .heart_asks(i)
            .iter()
            .any(|a| a.1 == format!("thief:return:{id}")));
        g.thief_cmd("return", id);
        assert!(g.thieves.sack == 0 && g.regard(i) > r && g.pl.karma > k);
    }
}
