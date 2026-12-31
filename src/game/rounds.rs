//! The daily round of the townsfolk.
//!
//! They are up with the light, each at an hour of their own, and about the
//! streets as ever; at noon some of them go to the inn for a bite, and in
//! the evening more; and one after another they go home, lie down and are
//! asleep till morning. Those who keep a shop sleep in it. A few sit late.
//! On the day of a red moon nobody sits at all: they are indoors by dusk.
//! When there is a celebration they stay up for it.
//!
//! Nothing is ever refused for the hour: a sleeper who is spoken to gets up
//! (and says what they think of it), and will sell, heal, or tell their tale
//! as by day. A blast or a fire wakes them, and some sleep lightly.
//!
//! Who goes where is found the first time it is wanted, and kept; where they
//! are to be follows from the hour, so none of it is saved. It is walked
//! when the player may see it, and otherwise simply so.
//!
//! Not for the guards (they walk by night too), the innkeepers (they let
//! rooms), lords, monks and minstrels, nor for anybody a plan or a quest has
//! named: those are where their own story has them.
use super::*;
use std::collections::{HashMap, HashSet};

/// how near the player must be for it to be walked
const SEEN: f32 = 26.0;
/// how far from where they stroll they may lodge, and go for supper
const LODGE: i32 = 30;
const TABLE: i32 = 44;
/// seconds one who was woken stays up
const UP: f32 = 25.0;
/// a jump in the day (a fraction of it), or in place, after which everybody
/// is put where they would be by now
const LEAP: f32 = 0.03;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Whereabouts {
    Abed,
    ToBed,
    Table,
    ToTable,
    About,
}

/// The trades that sleep where they work.
const KEEPS: [usize; 8] = [
    V_SMITH,
    V_MAGE,
    V_PROV,
    V_HEALER,
    V_BANKER,
    V_LIBRARIAN,
    V_STABLE,
    V_ALCHEMIST,
];

const WOKEN: [&str; 8] = [
    "Wh... who is it? What hour is this?",
    "*yawns* It could not wait for the morning?",
    "I was having such a good dream. There was soup.",
    "By all that is holy. It is the middle of the night!",
    "I am awake. I am awake. I am not awake.",
    "If the house is not on fire, speak softly.",
    "Mmf. Be quick, and mind my foot.",
    "Oh, it is thee. Of course it is thee.",
];
const HEARD: [&str; 4] = [
    "Who is there?",
    "I can hear thee, thou knowest.",
    "Is that the cat?",
    "*sits up* Hello?",
];
const AT_TABLE: [&str; 10] = [
    "The stew is yesterday's. Yesterday it was better.",
    "One more, and then home.",
    "Sit, sit! There is room on the bench.",
    "My feet have been waiting for this since noon.",
    "Who has had my bread?",
    "To those who are not here!",
    "They put more water in it every year.",
    "Pass the salt. No, the SALT.",
    "I said one more an hour ago.",
    "It is warm in here. That is all I ask of a place.",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Duty {
    /// about their day, as ever
    Out,
    Table,
    Bed,
}

/// Where one lies: the tile, the one they get up onto, and whether it is a
/// bed (turned so) or a mat.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    at: (i32, i32),
    by: (i32, i32),
    bed: Option<bool>,
}

#[derive(Clone, Copy, Debug)]
struct Day {
    bed: Place,
    table: Option<(i32, i32)>,
    rise: f32,
    noon: bool,
    supper: f32,
    down: f32,
}

#[derive(Default)]
pub struct Rounds {
    /// by who it is; None for those there was no bed for
    days: HashMap<u32, Option<Day>>,
    /// the free places in each building, once looked for
    beds: HashMap<usize, Vec<Place>>,
    seats: HashMap<usize, Vec<(i32, i32)>>,
    /// buildings that are somebody's in particular
    kept: Option<HashSet<usize>>,
    abed: HashSet<u32>,
    /// until when one who was woken is up (by `Game::clock`)
    up: HashMap<u32, f32>,
    /// they have left the street, and are to be brought back to it
    gone: HashSet<u32>,
    /// ways not found
    lost: HashMap<u32, u8>,
    was: Option<(f32, f32, f32)>,
}

impl Game {
    pub fn abed(&self, id: u32) -> bool {
        self.rounds.abed.contains(&id)
    }
    /// At the inn, or on the way there or home.
    pub(super) fn off_street(&self, id: u32) -> bool {
        self.rounds.gone.contains(&id)
    }
    /// Which way round the bed is that they lie in; None on a mat.
    pub fn bed_of(&self, id: u32) -> Option<bool> {
        self.rounds.days.get(&id)?.as_ref()?.bed.bed
    }

    /// One who has a round: of the town, and nobody in particular.
    fn has_round(&self, i: usize) -> bool {
        let e = &self.ents[i];
        let EK::Npc(v) = e.k else { return false };
        (KEEPS.contains(&v) || matches!(v, V_FOLK | V_VILLAGER | V_ELF | V_STALL))
            && e.fl == 0
            && !e.dead
            && self.at_large(i)
            && !self.is_child(e.id)
            && !self.tales.sent.contains_key(&e.name.to_lowercase())
            && self
                .info(i)
                .is_none_or(|f| f.name.is_empty() && f.day.is_empty() && f.says.is_empty())
    }

    /// The houses where nobody else is put to bed: a named person's, a
    /// lord's, a witch's, the bank, the player's own.
    fn kept_houses(&self) -> HashSet<usize> {
        let mut kept = HashSet::new();
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            let EK::Npc(v) = e.k else { continue };
            let plain = KEEPS.contains(&v)
                || matches!(
                    v,
                    V_FOLK | V_VILLAGER | V_ELF | V_STALL | V_BARKEEP | V_MINSTREL | V_GUARD
                );
            let named = self.info(i).is_some_and(|f| !f.name.is_empty());
            if v == V_BANKER || !plain || named || e.guise.is_some() {
                kept.extend(self.map.building_at(e.home.0, e.home.1));
            }
        }
        if let Some((x, y)) = self.pl.house {
            for d in [(0, 0), (1, 1), (3, 3)] {
                kept.extend(self.map.building_at(x + d.0, y + d.1));
            }
        }
        kept
    }

    /// The tiles in building `b` where one may stand, and which can be come to
    /// from its door.
    pub(super) fn floor_of(&self, b: usize) -> Vec<(i32, i32)> {
        let q = &self.map.buildings[b];
        let mut to: Vec<(i32, i32)> = (q.y..q.y + q.h)
            .flat_map(|y| (q.x..q.x + q.w).map(move |x| (x, y)))
            .filter(|t| self.map.obj(t.0, t.1) == O_DOOR)
            .collect();
        let mut seen: HashSet<(i32, i32)> = to.iter().copied().collect();
        let mut v = vec![];
        while let Some((x, y)) = to.pop() {
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let t = (x + a, y + b);
                if q.contains(t.0, t.1)
                    && self.map.obj(t.0, t.1) == O_NONE
                    && self.map.passable(t.0, t.1)
                    && seen.insert(t)
                {
                    v.push(t);
                    to.push(t);
                }
            }
        }
        v.sort();
        v
    }
    fn beds_in(&self, b: usize) -> Vec<Place> {
        let floor = self.floor_of(b);
        let q = &self.map.buildings[b];
        let mut out: Vec<Place> = vec![];
        for y in q.y..q.y + q.h {
            for x in q.x..q.x + q.w {
                if self.map.obj(x, y) != O_BED {
                    continue;
                }
                let by = DIRS.iter().find_map(|d| {
                    let t = (x + d.0, y + d.1);
                    (d.0 == 0 || d.1 == 0).then_some(t)?;
                    floor.contains(&t).then_some(t)
                });
                if let Some(by) = by {
                    let turned = self.map.style[idx(x, y)] & crate::world::FACE_S != 0;
                    out.push(Place {
                        at: (x, y),
                        by,
                        bed: Some(turned),
                    });
                }
            }
        }
        // then mats, along the walls and out of the way
        let door = |x: i32, y: i32| {
            (-2..=2).any(|a| {
                (-2..=2).any(|b| {
                    matches!(
                        self.map.obj(x + a, y + b),
                        O_DOOR | O_STAIRS | O_HATCH | O_ARCH
                    )
                })
            })
        };
        let most = (floor.len() / 6).clamp(1, 6);
        let mut mats: Vec<(i32, (i32, i32))> = (floor.iter())
            .filter(|t| !door(t.0, t.1))
            .map(|&(x, y)| {
                // (by the back walls: what lies under a front one is not seen)
                let shut = |a: i32, b: i32| !floor.contains(&(x + a, y + b)) as i32;
                let front = |a: i32, b: i32| {
                    let k = self.map.building_at(x + a, y + b);
                    let wall =
                        blocks(self.map.obj(x + a, y + b)) && self.map.obj(x + a, y + b) == O_WALL;
                    (k.is_none() || wall) as i32
                };
                let good = 2 * (shut(-1, 0) + shut(0, -1)) - 3 * (front(1, 0) + front(0, 1));
                (-good * 100 + x + y - q.x - q.y, (x, y))
            })
            .filter(|m| m.0 < 0)
            .collect();
        mats.sort();
        let mut n = 0;
        for (_, t) in mats {
            if n >= most {
                break;
            }
            let near = |o: (i32, i32)| (o.0 - t.0).abs().max((o.1 - t.1).abs()) <= 1;
            // (the one behind the counter keeps their own place)
            let taken = (self.ents.iter())
                .any(|e| matches!(e.k, EK::Npc(v) if !KEEPS.contains(&v)) && e.home == t);
            if taken || out.iter().any(|p| near(p.at) || near(p.by)) {
                continue;
            }
            out.push(Place {
                at: t,
                by: t,
                bed: None,
            });
            n += 1;
        }
        out
    }
    /// Places at the tables of an inn.
    fn seats_in(&self, b: usize) -> Vec<(i32, i32)> {
        let floor = self.floor_of(b);
        let mut v: Vec<(i32, i32)> = (floor.iter().copied())
            .filter(|&(x, y)| {
                DIRS.iter().any(|d| {
                    matches!(
                        self.map.obj(x + d.0, y + d.1),
                        O_TABLE | O_STOOL | O_BENCH | O_CHAIR | O_BARREL
                    )
                }) && !(self.ents.iter()).any(|e| matches!(e.k, EK::Npc(_)) && e.home == (x, y))
            })
            .collect();
        // (room to go between them)
        v.retain(|t| (t.0 + 2 * t.1).rem_euclid(3) != 0);
        v
    }

    /// Find somebody a bed and a table.
    fn day_for(&mut self, i: usize) -> Option<Day> {
        let e = &self.ents[i];
        let EK::Npc(v) = e.k else { return None };
        let (id, (hx, hy)) = (e.id, e.home);
        let realm = self.map.realm(hx, hy);
        let r = |k: u32| {
            let mut h = id.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b);
            h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
            ((h >> 12) & 0xffff) as f32 / 65536.0
        };
        if self.rounds.kept.is_none() {
            self.rounds.kept = Some(self.kept_houses());
        }
        let keeper = KEEPS.contains(&v);
        let within = |b: &crate::world::Building, most: i32| {
            let d = (b.x + b.w / 2 - hx).abs().max((b.y + b.h / 2 - hy).abs());
            (d <= most).then_some(d)
        };
        let mut near: Vec<(i32, usize)> = if keeper {
            // (the inn's provisioner lets rooms all night)
            let b = self.map.building_at(hx, hy)?;
            if self.map.buildings[b].vendor == V_BARKEEP {
                return None;
            }
            vec![(0, b)]
        } else {
            let kept = self.rounds.kept.as_ref().unwrap();
            (self.map.buildings.iter().enumerate())
                .filter(|(k, b)| {
                    !kept.contains(k)
                        && !self.map.opened(*k)
                        && (KEEPS.contains(&b.vendor)
                            || matches!(b.vendor, V_FOLK | V_BARKEEP | V_VILLAGER | V_ELF))
                        && self.map.realm(b.x, b.y) == realm
                })
                .filter_map(|(k, b)| Some((within(b, LODGE)?, k)))
                .collect()
        };
        near.sort();
        let mut bed = None;
        for (_, b) in near {
            if !self.rounds.beds.contains_key(&b) {
                let v = self.beds_in(b);
                self.rounds.beds.insert(b, v);
            }
            let v = self.rounds.beds.get_mut(&b).unwrap();
            if !v.is_empty() {
                bed = Some(v.remove(0));
                break;
            }
        }
        let bed = bed?;
        let mut table = None;
        if !keeper {
            let mut inns: Vec<(i32, usize)> = (self.map.buildings.iter().enumerate())
                .filter(|(_, b)| b.vendor == V_BARKEEP && self.map.realm(b.x, b.y) == realm)
                .filter_map(|(k, b)| Some((within(b, TABLE)?, k)))
                .collect();
            inns.sort();
            for (_, b) in inns {
                if !self.rounds.seats.contains_key(&b) {
                    let v = self.seats_in(b);
                    self.rounds.seats.insert(b, v);
                }
                let v = self.rounds.seats.get_mut(&b).unwrap();
                if !v.is_empty() {
                    let k = (r(5) * v.len() as f32) as usize;
                    table = Some(v.swap_remove(k));
                    break;
                }
            }
        }
        // (in Velaquara the evening is only beginning)
        let late = if realm == R_VELA { 1.6 } else { 0.0 };
        let owl = table.is_some() && r(3) < 0.18;
        Some(Day {
            bed,
            table,
            rise: 5.6 + 1.5 * r(1) + late * 0.5,
            noon: r(2) < 0.5,
            supper: 18.0 + 1.6 * r(4) + late * 0.5,
            down: late
                + if owl {
                    24.4 + 1.6 * r(6)
                } else {
                    20.9 + 2.3 * r(6)
                },
        })
    }

    /// Where somebody with this day is to be now.
    /// (Those who are down with a fever keep their beds: `halls.rs`.)
    fn duty_of(&self, i: usize, d: &Day) -> Duty {
        if self.poorly(i) {
            Duty::Bed
        } else {
            self.duty(d)
        }
    }
    fn duty(&self, d: &Day) -> Duty {
        let h = self.clock_hour();
        // (the small hours belong to the evening before)
        let t = if h < 5.0 { h + 24.0 } else { h };
        let table = |on: bool| {
            if on && d.table.is_some() {
                Duty::Table
            } else {
                Duty::Out
            }
        };
        if t < d.rise {
            return Duty::Bed;
        }
        if self.blood_moon_day() {
            // (home, all of them, as the light goes)
            let down = 18.0 + (d.down - 20.0).clamp(0.0, 5.0) * 0.3;
            return if t >= down {
                Duty::Bed
            } else {
                table(d.noon && (12.0..13.4).contains(&t))
            };
        }
        if self.feast_near() || self.fair.is_some() {
            return if t >= d.down.max(24.0) + 0.6 {
                Duty::Bed
            } else {
                Duty::Out
            };
        }
        if t >= d.down {
            return Duty::Bed;
        }
        table(t >= d.supper || d.noon && (12.0..13.4).contains(&t))
    }

    fn day_of(&mut self, i: usize) -> Option<Day> {
        let id = self.ents[i].id;
        if let Some(d) = self.rounds.days.get(&id) {
            return *d;
        }
        let d = self.day_for(i);
        self.rounds.days.insert(id, d);
        d
    }

    fn place_at(&mut self, i: usize, (x, y): (i32, i32)) {
        let e = &mut self.ents[i];
        (e.x, e.y) = (x as f32, y as f32);
        e.path.clear();
        e.running = false;
        e.anim.vz = self.map.surface(x, y);
    }
    fn lie_abed(&mut self, i: usize, p: Place) {
        self.place_at(i, p.at);
        let id = self.ents[i].id;
        self.ents[i].say.t = 0.0;
        self.rounds.abed.insert(id);
        self.rounds.gone.insert(id);
        self.rounds.up.remove(&id);
    }
    fn get_up(&mut self, i: usize) {
        let id = self.ents[i].id;
        if !self.rounds.abed.remove(&id) {
            return;
        }
        if let Some(Some(d)) = self.rounds.days.get(&id) {
            let by = d.bed.by;
            self.place_at(i, by);
        }
        self.ents[i].ai_t = 0.5 + self.rng.f() * 2.0;
    }

    /// Somebody is spoken to in bed: they sit up, and say so.
    pub(super) fn wake(&mut self, i: usize) -> Option<&'static str> {
        let id = self.ents[i].id;
        if !self.abed(id) {
            return None;
        }
        self.get_up(i);
        self.rounds.up.insert(id, self.clock + UP);
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let e = &mut self.ents[i];
        e.dir8 = dir8_of(px - e.x, py - e.y);
        Some(self.rng.pick(&WOKEN))
    }
    /// A noise that would wake anybody, at (x, y).
    pub(super) fn wake_about(&mut self, x: f32, y: f32, r: f32) {
        if self.rounds.abed.is_empty() {
            return;
        }
        for i in 1..self.ents.len() {
            let id = self.ents[i].id;
            if self.abed(id) && self.ents[i].dist(x, y) < r {
                self.get_up(i);
                self.rounds.up.insert(id, self.clock + UP * 2.0);
                if self.rng.chance(0.4) {
                    self.ents[i].talk("What was THAT?", 0xffffffff);
                }
            }
        }
    }

    /// Once a frame: has the day, or the player, jumped?
    pub(super) fn rounds_tick(&mut self) {
        let now = (self.time / crate::sim::DAY, self.ents[0].x, self.ents[0].y);
        let was = self.rounds.was.replace(now);
        let jumped = was.is_none_or(|w| {
            !(0.0..LEAP).contains(&(now.0 - w.0))
                || (now.1 - w.1).abs().max((now.2 - w.2).abs()) > 12.0
        });
        if !jumped || self.in_scene() {
            return;
        }
        let (tx, ty) = self.ents[0].tile();
        let here = self.map.realm(tx, ty);
        for i in 1..self.ents.len() {
            let (x, y) = self.ents[i].tile();
            let (hx, hy) = self.ents[i].home;
            let off = |x: i32, y: i32| (x - tx).abs().max((y - ty).abs());
            if off(x, y).min(off(hx, hy)) > 60
                || self.map.realm(hx, hy) != here
                || !(self.abed(self.ents[i].id) || self.has_round(i))
            {
                continue;
            }
            let id = self.ents[i].id;
            let Some(d) = self.day_of(i) else { continue };
            match self.duty_of(i, &d) {
                Duty::Bed => {
                    if !self.abed(id) {
                        self.lie_abed(i, d.bed);
                    }
                }
                Duty::Table => {
                    self.get_up(i);
                    self.place_at(i, d.table.unwrap());
                    self.rounds.gone.insert(id);
                }
                Duty::Out => {
                    self.get_up(i);
                    if self.rounds.gone.remove(&id) {
                        let home = self.ents[i].home;
                        self.place_at(i, home);
                    }
                }
            }
        }
    }

    /// The turn of one who is in bed. True if they are, and stay there.
    pub(super) fn sleeper_tick(&mut self, i: usize, dt: f32) -> bool {
        let id = self.ents[i].id;
        if self.rounds.abed.is_empty() || !self.abed(id) {
            return false;
        }
        self.ents[i].ai_t -= dt;
        if self.ents[i].ai_t > 0.0 {
            return true;
        }
        self.ents[i].ai_t = 1.0 + self.rng.f() * 2.0;
        let (x, y) = self.ents[i].tile();
        let day = self.rounds.days.get(&id).copied().flatten();
        let fire = (self.blaze.burning.iter()).any(|b| (b.x - x).abs().max((b.y - y).abs()) <= 7);
        if fire || !self.has_round_abed(i) || day.is_none_or(|d| self.duty_of(i, &d) != Duty::Bed) {
            self.get_up(i);
            if fire {
                self.rounds.up.insert(id, self.clock + UP * 3.0);
                self.ents[i].talk("FIRE! Up, everybody, up!", 0xffffffff);
            }
            return false;
        }
        // one in four sleeps lightly
        let p = &self.ents[0];
        let at_work = (self.thieves.job.as_ref())
            .is_some_and(|j| self.map.building_at(x, y) == Some(j.house));
        if id % 4 == 0
            // (there every step is weighed: `thieves.rs`)
            && !at_work
            && !self.pl.hidden
            && p.dist(x as f32, y as f32) < 4.0
            && self.map.building_at(p.tile().0, p.tile().1) == self.map.building_at(x, y)
            && self.rng.chance(0.12)
        {
            self.wake(i);
            let line = *self.rng.pick(&HEARD);
            self.ents[i].talk(line, 0xffffffff);
        }
        true
    }
    /// (a quest may have come for one who was asleep)
    fn has_round_abed(&self, i: usize) -> bool {
        let id = self.ents[i].id;
        !self.ents[i].dead
            && !self.tales.away.contains(&id)
            && !self
                .tales
                .sent
                .contains_key(&self.ents[i].name.to_lowercase())
    }

    /// Where one is in their day, for whoever looks on (`crow.rs`).
    pub(super) fn whereabouts(&self, i: usize) -> Whereabouts {
        let e = &self.ents[i];
        if self.abed(e.id) {
            return Whereabouts::Abed;
        }
        let day = self.rounds.days.get(&e.id).copied().flatten();
        let Some(d) = day.filter(|_| self.off_street(e.id)) else {
            return Whereabouts::About;
        };
        match (self.duty_of(i, &d), e.path.is_empty()) {
            (Duty::Bed, _) => Whereabouts::ToBed,
            (Duty::Table, true) => Whereabouts::Table,
            (Duty::Table, false) => Whereabouts::ToTable,
            _ => Whereabouts::About,
        }
    }

    /// On the way there, on foot if the player may see it. True once there.
    fn on_foot(&mut self, i: usize, at: (i32, i32), near: i32) -> bool {
        let (x, y) = self.ents[i].tile();
        let id = self.ents[i].id;
        if (x - at.0).abs().max((y - at.1).abs()) <= near && self.ents[i].path.is_empty() {
            self.rounds.lost.remove(&id);
            return true;
        }
        self.ents[i].ai_t = 0.6;
        let p = &self.ents[0];
        let far = p.dist(x as f32, y as f32) > SEEN && p.dist(at.0 as f32, at.1 as f32) > SEEN;
        if far {
            self.place_at(i, at);
            return true;
        }
        if !self.ents[i].path.is_empty() {
            return false;
        }
        let w = self.walker(i);
        if let Some(way) = self.map.find_path_as(x, y, at.0, at.1, near, w) {
            self.ents[i].path = way;
            return false;
        }
        // no way there: try again now and then, and in the end stay
        self.ents[i].ai_t = 5.0;
        let n = self.rounds.lost.entry(id).or_default();
        *n += 1;
        if *n > 3 {
            self.rounds.lost.remove(&id);
            self.rounds.days.insert(id, None);
        }
        false
    }

    /// The round of townsman `i`, when it is time they thought of it. True if
    /// they are at it, and not about the street.
    pub(super) fn round_turn(&mut self, i: usize, pd: f32) -> bool {
        if self.in_scene() || !self.has_round(i) {
            return false;
        }
        let id = self.ents[i].id;
        // (up in the night, and not for long)
        if let Some(&t) = self.rounds.up.get(&id) {
            if self.win == Win::Ctx(id) {
                self.rounds.up.insert(id, self.clock + UP * 0.5);
                return true;
            }
            if t > self.clock && t < self.clock + UP * 4.0 {
                return true;
            }
            self.rounds.up.remove(&id);
        }
        let Some(d) = self.day_of(i) else {
            return false;
        };
        match self.duty_of(i, &d) {
            Duty::Bed => {
                self.rounds.gone.insert(id);
                if self.win == Win::Ctx(id) {
                    return true;
                }
                if self.on_foot(i, d.bed.by, 0) {
                    self.lie_abed(i, d.bed);
                }
                true
            }
            Duty::Table => {
                self.rounds.gone.insert(id);
                let at = d.table.unwrap();
                if self.on_foot(i, at, 1) {
                    self.ents[i].ai_t = 3.0 + self.rng.f() * 6.0;
                    let (x, y) = self.ents[i].tile();
                    let to = DIRS.iter().position(|q| {
                        matches!(
                            self.map.obj(x + q.0, y + q.1),
                            O_TABLE | O_BENCH | O_STOOL | O_CHAIR
                        )
                    });
                    if let Some(k) = to {
                        let q = DIRS[k];
                        self.ents[i].dir8 = dir8_of(q.0 as f32, q.1 as f32);
                    }
                    if pd < 8.0
                        && self.ents[i].say.t <= 0.0
                        && !self.hush()
                        && self.rng.chance(0.16)
                    {
                        let line = *self.rng.pick(&AT_TABLE);
                        self.ents[i].talk(line, 0xffffffff);
                    }
                }
                true
            }
            Duty::Out => {
                if !self.rounds.gone.contains(&id) {
                    return false;
                }
                let home = self.ents[i].home;
                if self.on_foot(i, home, 1) {
                    self.rounds.gone.remove(&id);
                    return false;
                }
                true
            }
        }
    }

    /// `rounds`: who near by is where, and when they go to bed.
    pub(super) fn rounds_console(&mut self) -> String {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let mut near: Vec<usize> = (1..self.ents.len())
            .filter(|&i| self.ents[i].dist(px, py) < 40.0)
            .filter(|&i| self.abed(self.ents[i].id) || self.has_round(i))
            .collect();
        near.sort_by(|&a, &b| {
            let d = |i: usize| self.ents[i].dist(px, py);
            d(a).total_cmp(&d(b))
        });
        let (mut out, mut bed, mut table) = (0, 0, 0);
        let mut lines = vec![];
        for i in near {
            let id = self.ents[i].id;
            let day = self.day_of(i);
            let what = match day.map(|d| self.duty_of(i, &d)) {
                _ if self.abed(id) => {
                    bed += 1;
                    "asleep"
                }
                Some(Duty::Bed) => {
                    bed += 1;
                    "going home to bed"
                }
                Some(Duty::Table) => {
                    table += 1;
                    "at the inn"
                }
                _ => {
                    out += 1;
                    "about their day"
                }
            };
            if lines.len() < 12 {
                let e = &self.ents[i];
                let when = day.map_or("no bed for them".to_string(), |d| {
                    format!(
                        "up {:02}, to bed {:02} (at {} {})",
                        d.rise as i32,
                        d.down as i32 % 24,
                        d.bed.at.0,
                        d.bed.at.1
                    )
                });
                lines.push(format!(
                    "{} at {} {}: {what}; {when}",
                    e.name, e.x as i32, e.y as i32
                ));
            }
        }
        format!(
            "{:02} o'clock: {out} about, {table} at the inn, {bed} in bed\n{}",
            self.clock_hour() as i32,
            lines.join("\n")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DAY;

    /// In the square of the first town, at this hour of a fair third day.
    fn at(h: f32) -> Game {
        let mut g = Game::new(1997);
        g.create("Rowan", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        (g.ents[0].x, g.ents[0].y) = (88.0, 78.0);
        hour(&mut g, h);
        run(&mut g, 0.2);
        g
    }
    fn hour(g: &mut Game, h: f32) {
        g.time = DAY * (2.0 + ((h - 6.0) / 24.0).rem_euclid(1.0));
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs / 0.05) as usize {
            g.ents[0].hp = g.ents[0].mhp;
            g.update(0.05);
        }
    }
    fn near(g: &Game) -> Vec<usize> {
        (1..g.ents.len())
            .filter(|&i| g.ents[i].dist(88.0, 78.0) < 40.0)
            .collect()
    }
    fn abed(g: &Game) -> Vec<usize> {
        let v = near(g).into_iter();
        v.filter(|&i| g.abed(g.ents[i].id)).collect()
    }

    #[test]
    fn they_sleep_by_night_each_in_a_place_of_their_own() {
        let g = at(2.5);
        let v = abed(&g);
        assert!(v.len() >= 12, "{} asleep", v.len());
        let mut at = HashSet::new();
        for &i in &v {
            let t = g.ents[i].tile();
            assert!(at.insert(t), "two in one bed at {t:?}");
            assert!(
                g.map.building_at(t.0, t.1).is_some(),
                "out of doors at {t:?}"
            );
        }
        // the guards walk, and an innkeeper is up
        let up = |v: usize| {
            (g.ents.iter())
                .filter(|e| e.k == EK::Npc(v))
                .all(|e| !g.abed(e.id))
        };
        assert!(up(V_GUARD) && up(V_BARKEEP) && up(V_MINSTREL));
        // and hardly anybody is left in the street
        let out = near(&g)
            .into_iter()
            .filter(|&i| g.ents[i].k == EK::Npc(V_FOLK) && g.has_round(i))
            .filter(|&i| {
                let t = g.ents[i].tile();
                g.map.building_at(t.0, t.1).is_none()
            })
            .count();
        assert!(out <= 3, "{out} still out");
    }

    #[test]
    fn in_the_morning_they_are_all_about_again() {
        let mut g = at(3.0);
        let v = abed(&g);
        hour(&mut g, 10.0);
        run(&mut g, 1.0);
        assert!(abed(&g).is_empty());
        for i in v {
            let (hx, hy) = g.ents[i].home;
            assert!(g.ents[i].dist(hx as f32, hy as f32) < 8.0);
        }
    }

    /// Nobody put anywhere: from the evening on, on their own feet.
    #[test]
    fn they_walk_home_and_out_again() {
        let mut g = at(20.6);
        let before = abed(&g).len();
        // (an hour is twenty seconds then)
        run(&mut g, 100.0);
        let v = abed(&g);
        assert!(v.len() >= before + 8, "{before}, then {}", v.len());
        for i in v.iter().copied() {
            g.ents[i].ai_t = 0.0;
        }
        // and at first light they come out by the door
        let day = (g.time / DAY).floor();
        g.time = (day + 0.965) * DAY;
        g.rounds.was = None;
        run(&mut g, 0.1);
        let n = abed(&g).len();
        assert!(n >= 8);
        run(&mut g, 160.0);
        assert!(abed(&g).len() < n / 2, "{n}, then {}", abed(&g).len());
    }

    #[test]
    fn some_eat_at_the_inn_in_the_evening() {
        let g = at(20.2);
        let n = near(&g)
            .into_iter()
            .filter(|&i| g.has_round(i))
            .filter(|&i| {
                let t = g.ents[i].tile();
                let b = g.map.building_at(t.0, t.1);
                b.is_some_and(|b| g.map.buildings[b].vendor == V_BARKEEP)
            })
            .count();
        assert!(n >= 4, "{n} at the inn");
    }

    #[test]
    fn a_shopkeeper_woken_still_sells() {
        let mut g = at(1.0);
        let i = abed(&g)
            .into_iter()
            .find(|&i| g.ents[i].k == EK::Npc(V_SMITH) || g.ents[i].k == EK::Npc(V_MAGE))
            .expect("a shopkeeper asleep");
        let id = g.ents[i].id;
        let (x, y) = g.rounds.days[&id].unwrap().bed.by;
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.arrive(Pending::Talk(id));
        assert!(!g.abed(id) && g.win == Win::Ctx(id));
        assert!(WOKEN.contains(&g.ents[i].say.text.as_str()));
        assert!(!g.wares(i).is_empty());
        // (and is up as long as they are wanted, then not)
        run(&mut g, 60.0);
        assert!(!g.abed(id));
        g.win = Win::None;
        run(&mut g, 60.0);
        assert!(g.abed(id), "back to bed");
    }

    #[test]
    fn a_blast_wakes_the_street_and_a_red_moon_empties_it() {
        let mut g = at(2.0);
        let v = abed(&g);
        let (x, y) = g.ents[v[0]].tile();
        g.wake_about(x as f32, y as f32, 6.0);
        assert!(!g.abed(g.ents[v[0]].id));
        let mut g = at(20.2);
        let before = abed(&g).len();
        g.dev.blood = true;
        g.rounds.was = None;
        run(&mut g, 0.1);
        assert!(abed(&g).len() > before + 8);
    }
}
