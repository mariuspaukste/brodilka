//! **The one who goes the same roads.** There is another adventurer in the
//! land, and always the same one: proud, quick, no worse than the player and
//! never much better, and with a memory.
//!
//! - **What they think of the player** (`regard`, -100 to 100) moves with what is
//!   said and done between the two, and what it was is remembered (`notes`):
//!   ask, and they will say. Of itself a grudge wears off slowly, and so does a
//!   liking; and whoever is talked of more than they are is a little hated for it.
//! - **What they do**, once a day, is one of a few moves (`fates.rs`): go on to
//!   another town, set a trouble right before the player does, ride along for a
//!   day, bring a present, boast, tell tales, ask for a duel, rob the player, or
//!   make it up. The decision server has a say in which.
//! - **A duel** is to the first who can hardly stand, and nobody dies of it:
//!   neither can be struck below that. What was taken can be won back so.
//! - **Riding along**, they shoot at whatever comes near, and count.
//!
//! They keep to the part of the world that the player is in, and can be found in
//! the square of the town that the Chronicle says. All of it is in the save, but
//! for where they stand.
use super::*;
use crate::economy::{name, region_of, there, TOWNS};
use crate::fates::{Odds, MOST, RIVAL};
use crate::sim::Sim;
use crate::ui::Row;

pub const ROAD: usize = 0;
pub const DEED: usize = 1;
pub const JOIN: usize = 2;
pub const GIFT: usize = 3;
pub const BOAST: usize = 4;
pub const SLANDER: usize = 5;
pub const CHALLENGE: usize = 6;
pub const ROB: usize = 7;
pub const MEND: usize = 8;

const FULL: i32 = 100;
/// from here they are a friend; and from here down, an enemy
const FOND: i32 = 25;
const SORE: i32 = -35;
/// the share of their health at which either has lost
const DOWN: f32 = 0.2;
const STAKE: i64 = 60;
const DRINK: i64 = 5;
const TAKES: i64 = 180;
/// how near the middle of their town they are looked for
const FAR: f32 = 30.0;
/// how long they look for the player, with something to say
const LOOK: f32 = 300.0;
/// how much is remembered
const NOTES: usize = 8;
const C_RIVAL: u32 = 0xf0d8a8ff;

const NAMES: [(&str, bool); 10] = [
    ("Isbeth Crane", true),
    ("Corvin Ashe", false),
    ("Sabra Quill", true),
    ("Tam Reddick", false),
    ("Ysolt Marrow", true),
    ("Hale Varrick", false),
    ("Bryn Halloran", true),
    ("Jory Pell", false),
    ("Maren Voss", true),
    ("Osric Thane", false),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Rival {
    pub name: String,
    pub female: bool,
    pub coat: u8,
    pub regard: i32,
    pub fame: i32,
    pub town: usize,
    pub since: i64,
    pub last: [usize; 2],
    /// what they have of the player's
    pub purse: i64,
    /// duels: won by the player, and by them
    pub duels: (u32, u32),
    /// till what day they ride along
    pub with: i64,
    /// what they are looking for the player to say, and till what day
    pub due: Option<(usize, i64)>,
    /// the day it was last talked over, and drunk to
    pub said: i64,
    pub drunk: i64,
    /// what there has been between the two, by day
    pub notes: Vec<(i64, String)>,
}

/// Where they are, while they are to be seen.
#[derive(Default)]
pub struct Beside {
    pub ent: Option<u32>,
    /// in a duel: the one who fights
    pub foe: Option<u32>,
    /// how it ended, till it is seen to: the player won it, or not
    pub ended: Option<bool>,
    /// they have come up to the player with what is `due`
    came: bool,
    t: f32,
    shot: f32,
    look: f32,
    felled: u32,
}

impl Rival {
    fn he(&self) -> &'static str {
        ["he", "she"][self.female as usize]
    }
    fn him(&self) -> &'static str {
        ["him", "her"][self.female as usize]
    }
    fn his(&self) -> &'static str {
        ["his", "her"][self.female as usize]
    }
    fn first(&self) -> &str {
        self.name.split(' ').next().unwrap_or("")
    }
    pub fn warm(&mut self, by: i32) {
        self.regard = (self.regard + by).clamp(-FULL, FULL);
    }
    fn note(&mut self, day: i64, s: String) {
        self.notes.push((day, s.replace(['|', '~', '\n'], " ")));
        if self.notes.len() > NOTES {
            self.notes.remove(0);
        }
    }
    pub fn word(&self) -> &'static str {
        match self.regard {
            r if r >= 60 => "a sworn friend",
            r if r >= FOND => "a friend, on most days",
            r if r > -15 => "a rival",
            r if r > SORE => "a rival, with a grudge",
            r if r > -70 => "an enemy",
            _ => "a sworn enemy",
        }
    }
    pub fn save(&self) -> String {
        let notes: Vec<String> = (self.notes.iter())
            .map(|n| format!("{}:{}", n.0, n.1))
            .collect();
        let (d, until) = self.due.unwrap_or((0, 0));
        format!(
            "{}|{}|{}|{}",
            self.name,
            self.female as u8,
            [
                self.coat as i64,
                self.regard as i64,
                self.fame as i64,
                crate::economy::kept_as(self.town) as i64,
                self.since,
                self.last[0] as i64,
                self.last[1] as i64,
                self.purse,
                self.duels.0 as i64,
                self.duels.1 as i64,
                self.with,
                d as i64,
                until,
                self.said,
                self.drunk
            ]
            .map(|n| n.to_string())
            .join(","),
            notes.join("~")
        )
    }
    pub fn load(s: &str) -> Option<Rival> {
        let v: Vec<&str> = s.splitn(4, '|').collect();
        let [name, female, n, notes] = v[..] else {
            return None;
        };
        let n: Vec<i64> = n.split(',').filter_map(|x| x.parse().ok()).collect();
        let [coat, regard, fame, town, since, a, b, purse, won, lost, with, due, until, said, drunk] =
            n[..]
        else {
            return None;
        };
        let m = |x: i64| (x.max(0) as usize).min(MEND);
        Some(Rival {
            name: name.to_string(),
            female: female == "1",
            coat: coat as u8,
            regard: regard.clamp(-FULL as i64, FULL as i64) as i32,
            fame: fame.clamp(0, 1 << 30) as i32,
            town: Some(crate::economy::kept_town(town.max(0) as usize))
                .filter(|&t| t < TOWNS && there(t))?,
            since,
            last: [m(a), m(b)],
            purse: purse.max(0),
            duels: (won.max(0) as u32, lost.max(0) as u32),
            with,
            due: Some((m(due), until)).filter(|d| matches!(d.0, GIFT | CHALLENGE | MEND | JOIN)),
            said,
            drunk,
            notes: (notes.split('~'))
                .filter_map(|x| x.split_once(':'))
                .filter_map(|(d, s)| Some((d.parse().ok()?, s.to_string())))
                .take(NOTES)
                .collect(),
        })
    }
}

impl Game {
    pub(crate) fn is_rival(&self, id: u32) -> bool {
        self.beside.ent == Some(id) || self.beside.foe == Some(id)
    }
    /// How they go about: a coat of their own colour, a headcloth, and a sword.
    pub(crate) fn rival_look(&self, l: &mut crate::bake::Look) {
        let Some(r) = &self.rival else { return };
        let coats = [
            (0x7a2430ff, 0xd8a838ff),
            (0x24506cff, 0xd8d0c0ff),
            (0x2e5c3cff, 0xc88030ff),
            (0x5a3a70ff, 0xd8c060ff),
            (0x8a5a20ff, 0x24303cff),
        ];
        let (coat, sash) = coats[r.coat as usize % coats.len()];
        let mut n = crate::bake::Look::human(0xe0b090ff, coat, 0x2c2824ff);
        n.role = l.role;
        n.female = r.female;
        n.long_hair = r.female;
        n.sash = sash;
        n.boots = 0x3a2418ff;
        n.hair = [0x2c1c14ff, 0x8a3c18ff, 0xd8b060ff, 0x18141cff][r.coat as usize % 4];
        n.turban = sash;
        n.weapon = crate::bake::Weapon::Sword;
        *l = n;
    }
    /// Somebody there is, from the second day on.
    fn rival_comes(&mut self, day: i64) {
        let Some(n) = self.rival_region() else { return };
        let towns: Vec<usize> = (0..TOWNS)
            .filter(|&t| there(t) && region_of(t) == n)
            .collect();
        if towns.is_empty() {
            return;
        }
        let k = self.rng.range(0, NAMES.len() as i32 - 1) as usize;
        let town = *self.rng.pick(&towns);
        let r = Rival {
            name: NAMES[k].0.into(),
            female: NAMES[k].1,
            coat: self.rng.range(0, 59) as u8,
            regard: 0,
            fame: self.pl.fame / 2 + 200,
            town,
            since: day,
            last: [ROAD; 2],
            purse: 0,
            duels: (0, 0),
            with: -1,
            due: None,
            said: -1,
            drunk: -1,
            notes: vec![],
        };
        self.msg(
            &format!(
                "There is somebody else about on these roads, looking for the same sort of trouble as thou: {}. They say in {} that {} has done in a week what takes others a month. They say that {} says so.",
                r.name,
                name(town),
                r.he(),
                r.he()
            ),
            C_LORE,
        );
        self.rival = Some(r);
    }
    fn rival_region(&self) -> Option<usize> {
        let (x, y) = self.ents[0].tile();
        self.map.trade_region(x, y)
    }
    /// A trouble that they could set right.
    fn rival_deed(&self) -> Option<crate::economy::Key> {
        let n = self.rival_region()?;
        (self.sim.economy.troubles.iter())
            .filter(|t| region_of(t.key.1) == n && t.key.0 != crate::economy::fever::FEVER)
            .find(|t| t.kind().camp || t.kind().help.is_some())
            .map(|t| t.key)
    }

    pub(super) fn rival_may(&self) -> Vec<usize> {
        let Some(r) = self.rival.as_ref().filter(|_| self.rival_region().is_some()) else {
            return vec![];
        };
        let day = Sim::day(self.time);
        (ROAD..=MEND)
            .filter(|&m| m == ROAD || r.last[0] != m)
            .filter(|&m| match m {
                DEED => self.rival_deed().is_some(),
                JOIN => r.regard >= FOND && r.with <= day,
                GIFT => r.regard >= 15,
                BOAST => r.regard < 40,
                SLANDER => r.regard <= -15,
                CHALLENGE => r.regard.abs() < 70 && r.last[1] != m,
                ROB => r.regard <= SORE && r.purse == 0 && self.pl.gold >= 60,
                MEND => r.regard <= -15 && (r.purse > 0 || r.regard <= SORE),
                _ => true,
            })
            .collect()
    }
    pub(super) fn rival_own(&self) -> Odds {
        let mut o = [0.0; MOST];
        let Some(r) = &self.rival else { return o };
        let (fond, cold) = (
            r.regard.max(0) as f32 / FULL as f32,
            (-r.regard).max(0) as f32 / FULL as f32,
        );
        o[ROAD] = 1.6;
        o[DEED] = 1.2;
        o[JOIN] = 2.0 * fond;
        o[GIFT] = 1.5 * fond;
        o[BOAST] = 0.7;
        o[SLANDER] = 2.0 * cold;
        o[CHALLENGE] = 0.8 + cold;
        o[ROB] = 2.5 * cold;
        o[MEND] = 0.5 + if r.purse > 0 { 0.3 } else { 0.0 };
        o
    }
    pub(super) fn rival_facts(&self) -> Vec<String> {
        let Some(r) = &self.rival else { return vec![] };
        let day = Sim::day(self.time);
        let mut v = vec![
            format!("The rival is {}, to the traveller {}.", r.name, r.word()),
            format!(
                "The traveller is {} than the rival.",
                match self.pl.fame - r.fame {
                    d if d > 500 => "much more famous",
                    d if d > 0 => "a little more famous",
                    d if d > -500 => "a little less famous",
                    _ => "much less famous",
                }
            ),
            format!(
                "What the rival did last: {}, and before that: {}.",
                crate::fates::KINDS[RIVAL].1[r.last[0]],
                crate::fates::KINDS[RIVAL].1[r.last[1]]
            ),
        ];
        if r.duels != (0, 0) {
            v.push(format!(
                "Duels so far: the traveller won {}, the rival {}.",
                r.duels.0, r.duels.1
            ));
        }
        if r.purse > 0 {
            v.push(format!("The rival still has {} gold that was the traveller's.", r.purse));
        }
        if let Some(k) = self.rival_deed() {
            v.push(format!("There is a trouble at {} that nobody has set right.", name(k.1)));
        }
        for (d, s) in r.notes.iter().rev().take(4) {
            v.push(format!("{} days ago: {s}", day - d));
        }
        v
    }

    /// The day has begun, and this is what they are about.
    pub(super) fn rival_day(&mut self, day: i64) {
        if self.rival.is_none() {
            if day >= 1 {
                self.rival_comes(day);
            }
            return;
        }
        let fame = self.pl.fame;
        if let Some(r) = &mut self.rival {
            // (it wears off; but not to be talked of less than somebody)
            if day % 3 == 0 {
                r.regard -= r.regard.signum();
            }
            if fame > r.fame * 3 / 2 + 400 && r.regard > -40 {
                r.regard -= 1;
            }
            r.fame += 15;
            if r.due.is_some_and(|d| d.1 < day) {
                r.due = None;
            }
        }
        if self.beside.foe.is_some() {
            return;
        }
        let (may, own) = (self.rival_may(), self.rival_own());
        let lot = self.rng.f();
        if let Some(m) = (self.fates.word).settle((RIVAL, 0, day), &may, &own, lot) {
            self.rival_does(m, day);
        }
    }
    pub(super) fn rival_does(&mut self, m: usize, day: i64) {
        let deed = self.rival_deed();
        let near = self.nearest_town();
        let region = self.rival_region();
        let Some(mut r) = self.rival.take() else { return };
        r.last = [m, r.last[0]];
        let (n, he, his) = (r.name.clone(), r.he(), r.his());
        let mut told: Option<(String, u32)> = None;
        match m {
            DEED => {
                if let Some(k) = deed {
                    let what = (self.sim.economy.troubles.iter())
                        .find(|t| t.key == k)
                        .map(|t| {
                            let w = t.told(t.kind().name);
                            // (a town's own name keeps its great letter)
                            match w.chars().next() {
                                Some(c) if !t.kind().name.starts_with('{') => {
                                    c.to_lowercase().chain(w.chars().skip(1)).collect()
                                }
                                _ => w,
                            }
                        });
                    self.sim.economy.end(k);
                    r.town = k.1;
                    r.fame += 120;
                    if let Some(w) = what {
                        told = Some((format!("It is {n} who has seen to it ({w}), and before breakfast. In {} they are drinking {his} health; {he} has bought the first round.", name(k.1)), C_LORE));
                    }
                }
            }
            JOIN | GIFT | CHALLENGE | MEND => {
                r.due = Some((m, day));
                self.beside.came = false;
                self.beside.look = LOOK;
                let s = match m {
                    CHALLENGE => format!("{n} has been asking where thou art, and has had {his} sword ground."),
                    MEND => format!("{n} has been asking where thou art. {} asked quite quietly.", cap(he)),
                    _ => format!("{n} is looking for thee."),
                };
                told = Some((s, C_LORE));
            }
            BOAST => {
                r.fame += 40;
                let t = name(r.town);
                told = Some((
                    if r.duels.1 > r.duels.0 {
                        format!("In the tavern at {t}, {n} has told how thou didst fall over. {} did all the voices.", cap(he))
                    } else if self.pl.fame > r.fame {
                        format!("In the tavern at {t}, {n} has told them that {he} taught thee everything thou knowest.")
                    } else {
                        format!("In the tavern at {t}, {n} has told about the troll. It is a larger troll than it was last week.")
                    },
                    C_LORE,
                ));
            }
            SLANDER => {
                if let Some(t) = near {
                    r.town = t;
                    self.sim.economy.regard(t, -0.07);
                    let why = r.notes.last().map_or("nobody knows what for".to_string(), |x| {
                        format!("it is about this: {}", x.1.trim_end_matches('.'))
                    });
                    told = Some((format!("{n} has been telling them in {} what thou art. They say {why}. Some of them have begun to count their hens.", name(t)), C_WARN));
                    let folk: Vec<usize> = (1..self.ents.len())
                        .filter(|&i| {
                            let h = self.ents[i].home;
                            matches!(self.ents[i].k, EK::Npc(_))
                                && self.map.trade_town(h.0, h.1) == Some(t)
                        })
                        .filter(|&i| self.ents[i].id % 4 == 0 && self.at_large(i))
                        .collect();
                    for i in folk {
                        self.regard_by(i, -5);
                    }
                }
            }
            ROB => {
                let took = (self.pl.gold / 6).clamp(20, TAKES).min(self.pl.gold);
                self.pl.gold -= took;
                r.purse = took;
                r.note(day, format!("{} took {took} gold out of the traveller's purse.", r.first()));
                told = Some((format!("Thy purse is lighter by {took} gold, and there is a feather in it. {n} wears one like it behind the ear. {} did not even take the trouble to deny it.", cap(he)), C_WARN));
            }
            _ => {
                let towns: Vec<usize> = (0..TOWNS)
                    .filter(|&t| there(t) && Some(region_of(t)) == region && t != r.town)
                    .collect();
                if !towns.is_empty() {
                    r.town = *self.rng.pick(&towns);
                }
            }
        }
        self.rival = Some(r);
        if let Some((s, c)) = told {
            self.msg(&s, c);
        }
    }

    // ------------------------------------------------- where they are

    fn rival_gone(&mut self) {
        let ids: Vec<u32> = (self.beside.ent.take().into_iter())
            .chain(self.beside.foe.take())
            .collect();
        if matches!(self.win, Win::Ctx(id) if ids.contains(&id)) {
            self.win = Win::None;
        }
        self.despawn(&ids);
    }
    fn rival_put(&mut self, at: (i32, i32)) -> u32 {
        let called = self.rival.as_ref().map_or(String::new(), |r| r.name.clone());
        let id = self.add_soul(&called, at);
        self.beside.ent = Some(id);
        id
    }
    /// Is there no house in front of (x, y), as one looks at it?
    pub(super) fn in_view(&self, (x, y): (i32, i32)) -> bool {
        (1..7).all(|k| {
            [(k, k), (k, 0), (0, k), (k, k - 1), (k - 1, k)]
                .iter()
                .all(|d| self.map.building_at(x + d.0, y + d.1).is_none())
        })
    }
    /// A place in the square of town `t`.
    pub(super) fn rival_spot(&self, t: usize) -> Option<(i32, i32)> {
        let (cx, cy) = self.map.city_mid(t);
        // (where they can be seen, if there is such a place)
        let mut may = (4..18i32)
            .flat_map(|r| (-r..=r).flat_map(move |a| [(a, r), (r, a), (a, -r), (-r, a)]))
            .map(|(a, b)| (cx + a, cy + b))
            .filter(|&(x, y)| {
                inb(x, y)
                    && self.map.passable(x, y)
                    && self.map.reach[idx(x, y)]
                    && self.map.obj(x, y) == 0
                    && self.map.building_at(x, y).is_none()
                    && (self.ents.iter()).all(|e| e.dead || e.dist(x as f32, y as f32) > 2.0)
            });
        let first = may.next()?;
        Some(first)
            .filter(|&p| self.in_view(p))
            .or_else(|| may.find(|&p| self.in_view(p)))
            .or(Some(first))
    }
    pub(super) fn rival_tick(&mut self, dt: f32) {
        if self.beside.ended.is_some() {
            self.duel_over();
            return;
        }
        self.beside.shot -= dt;
        self.beside.t -= dt;
        if self.beside.t > 0.0 || self.rival.is_none() {
            return;
        }
        self.beside.t = 0.4;
        let day = Sim::day(self.time);
        let r = self.rival.as_ref().unwrap();
        let (with, due, town) = (r.with >= day, r.due, r.town);
        let (p, away) = (&self.ents[0], self.pl.ghost || self.pl.sailing);
        let (px, py, fl) = (p.x, p.y, p.fl);
        // a duel: it is broken off when one of them is not there any more
        if let Some(id) = self.beside.foe {
            let i = self.alive(id);
            if away || i.is_none_or(|i| self.ents[i].dist(px, py) > 34.0) {
                self.rival_gone();
                if !self.pl.ghost {
                    let r = self.rival.as_mut().unwrap();
                    r.warm(-10);
                    r.note(day, "The traveller ran away from a duel.".into());
                    let s = format!("{} calls something after thee. It is not a kind word.", r.name);
                    self.msg(&s, C_WARN);
                }
            }
            return;
        }
        let ent = self.beside.ent.and_then(|id| self.alive(id));
        if ent.is_none() {
            self.beside.ent = None;
        }
        if with && !away {
            let Some(i) = ent else {
                if fl == 0 && self.map.building_at(px as i32, py as i32).is_none() {
                    let at = self.beside(px as i32, py as i32);
                    self.rival_put(at);
                }
                return;
            };
            self.rides_along(i);
            return;
        }
        if let (Some((m, _)), false) = (due, away) {
            match ent {
                Some(i) if self.beside.came => {
                    let d = self.ents[i].dist(px, py);
                    self.beside.look -= 0.4;
                    if d > 40.0 || self.beside.look < 0.0 {
                        self.rival_gone();
                        self.beside.came = false;
                        self.rival.as_mut().unwrap().due = None;
                    } else if d > 3.0 && d < 24.0 && self.ents[i].path.is_empty() {
                        self.soul_to(i, 2);
                    }
                    return;
                }
                _ => {
                    self.beside.look -= 0.4;
                    let ready = self.beside.look < LOOK - 20.0
                        && fl == 0
                        && !self.in_scene()
                        && self.sleep.is_none()
                        && self.win == Win::None
                        && self.teller.on.is_none()
                        && !self.foes_near()
                        && (self.map.building_at(px as i32, py as i32)).is_none();
                    if ready {
                        if let Some(at) = self.meeting_place(false) {
                            self.rival_gone();
                            let id = self.rival_put(at);
                            self.beside.came = true;
                            self.beside.look = LOOK;
                            if let Some(i) = self.alive(id) {
                                let line = match m {
                                    CHALLENGE => "There thou art! Hast thou a sword on thee, or only an opinion?",
                                    MEND => "Wait. I have not come to fight. I have even washed.",
                                    JOIN => "I am bored. Where are we going?",
                                    _ => "Hold on! I had two of these!",
                                };
                                self.ents[i].talk(line, C_RIVAL);
                                self.soul_to(i, 2);
                            }
                            return;
                        }
                    }
                }
            }
        }
        // else in the square of their town
        let (x, y) = self.map.city_mid(town);
        let near = !away && self.ents[0].dist(x as f32, y as f32) < FAR;
        match ent {
            None if near => {
                if let Some(at) = self.rival_spot(town) {
                    self.rival_put(at);
                }
            }
            Some(i) if self.ents[i].dist(px, py) > FAR + 14.0 || away => self.rival_gone(),
            _ => {}
        }
    }
    /// On foot to within so many steps of the player.
    pub(super) fn soul_to(&mut self, i: usize, near: i32) {
        let ((x, y), (px, py)) = (self.ents[i].tile(), self.ents[0].tile());
        let w = self.walker(i);
        if let Some(p) = self.map.find_path_as(x, y, px, py, near, w) {
            self.ents[i].path = p;
        }
    }
    fn rides_along(&mut self, i: usize) {
        let (px, py, fl) = (self.ents[0].x, self.ents[0].y, self.ents[0].fl);
        // (they wait at the door, and by the stairs)
        if fl != self.ents[i].fl {
            return;
        }
        let d = self.ents[i].dist(px, py);
        if d > 18.0 {
            let at = self.beside(px as i32, py as i32);
            (self.ents[i].x, self.ents[i].y) = (at.0 as f32, at.1 as f32);
            self.ents[i].path.clear();
        } else if d > 3.2 {
            self.ents[i].running = d > 5.0 || self.ents[0].running;
            self.soul_to(i, 1);
        } else {
            self.ents[i].running = false;
        }
        if self.beside.shot > 0.0 {
            return;
        }
        let pid = self.ents[0].id;
        let foe = (1..self.ents.len())
            .filter(|&k| {
                let e = &self.ents[k];
                !e.dead
                    && e.pet == 0
                    && e.fl == fl
                    && e.calm_t <= 0.0
                    && matches!(e.k, EK::Mon(m) if !MONS[m].passive && !MONS[m].domestic)
                    && (e.combat.target == pid || e.combat.provoked)
                    && e.dist(self.ents[i].x, self.ents[i].y) < 9.0
            })
            .min_by(|&a, &b| {
                let d = |k: usize| self.ents[k].dist(px, py);
                d(a).total_cmp(&d(b))
            });
        let Some(k) = foe else { return };
        let dmg = self.rng.range(4, 8) + 2 * self.mettle() as i32;
        let (fx, fy) = (self.ents[k].x, self.ents[k].y);
        let e = &mut self.ents[i];
        e.path.truncate(1);
        e.dir8 = dir8_of(fx - e.x, fy - e.y);
        let last = self.ents[k].hp <= dmg;
        self.spell_fx(FX_SHAFT, i, k, dmg, false);
        self.sfx_at(sfx::S_SWING, i);
        self.beside.shot = 1.9;
        if last {
            self.beside.felled += 1;
            let line = match self.beside.felled % 4 {
                1 => "One! I am counting. Art thou counting?".to_string(),
                2 => "That one was MINE.".into(),
                3 => format!("{}. It is not a race. It is, though.", self.beside.felled),
                _ => "Thou art welcome!".into(),
            };
            self.ents[i].talk(&line, C_RIVAL);
        }
    }

    // --------------------------------------------------------- a duel

    /// How much of a blow one in a duel takes: never so much that they fall.
    pub(super) fn duel_spares(&mut self, i: usize, dmg: i32) -> i32 {
        if self.beside.foe.is_none() || self.beside.foe != Some(self.ents[i].id) {
            return dmg;
        }
        let e = &self.ents[i];
        if e.hp - dmg <= (e.mhp as f32 * DOWN) as i32 {
            self.beside.ended.get_or_insert(true);
        }
        dmg.min(e.hp - 1).max(0)
    }
    /// The same of the player, while the duel is on.
    pub(super) fn duel_spares_me(&mut self, dmg: i32) -> i32 {
        if self.beside.foe.is_none() {
            return dmg;
        }
        let p = &self.ents[0];
        if p.hp - dmg <= (p.mhp as f32 * DOWN) as i32 {
            self.beside.ended.get_or_insert(false);
        }
        dmg.min(p.hp - 1).max(0)
    }
    fn duel_begin(&mut self) {
        let Some(id) = self.beside.ent.take() else { return };
        let Some(i) = self.alive(id) else { return };
        let at = self.ents[i].tile();
        self.despawn(&[id]);
        let kind = ["bandit", "corsair", "dacoitchief"][self.mettle() as usize];
        let foe = self.add_mon(kind, at, 0);
        let called = self.rival.as_ref().map_or(String::new(), |r| r.name.clone());
        let (pid, mhp) = (self.ents[0].id, self.ents[0].mhp);
        if let Some(k) = self.alive(foe) {
            let e = &mut self.ents[k];
            e.name = called;
            // (no worse than the player, and never much better)
            e.mhp = (mhp as f32 * 0.95) as i32;
            e.hp = e.mhp;
            e.home = at;
            e.combat.provoked = true;
            e.combat.target = pid;
            e.talk("To the first who can hardly stand!", C_RIVAL);
        }
        self.beside.foe = Some(foe);
        self.beside.ended = None;
        self.win = Win::None;
        self.msg("It is a duel. Neither will be let die of it.", C_WARN);
        self.touch_ui();
    }
    fn duel_over(&mut self) {
        let Some(won) = self.beside.ended.take() else { return };
        let at = (self.beside.foe.and_then(|id| self.alive(id))).map(|i| self.ents[i].tile());
        self.rival_gone();
        self.blows.clear();
        let pid = self.ents[0].id;
        let p = &mut self.ents[0];
        p.combat.target = 0;
        self.pl.war = false;
        let day = Sim::day(self.time);
        let Some(mut r) = self.rival.take() else { return };
        r.due = None;
        let line;
        if won {
            r.duels.0 += 1;
            // (beaten fairly, one thinks the better of whoever did it; mostly)
            r.warm(if r.regard > -60 { 8 } else { 3 });
            r.note(day, "The traveller won a duel with the rival, fairly.".into());
            let back = std::mem::take(&mut r.purse);
            let gold = STAKE + back;
            self.pl.gold += gold;
            self.pl.fame += 150;
            self.sfx_me(sfx::S_COIN);
            let more = if back > 0 { ", and what was thine is with it" } else { "" };
            self.msg(&format!("{} sits down in the road, and laughs, and holds {} side. There are {gold} gold for thee{more}.", r.name, r.his()), C_GOLD);
            line = "Again. Tomorrow. No: next week.";
        } else {
            r.duels.1 += 1;
            r.fame += 150;
            r.warm(4);
            r.note(day, "The rival won a duel with the traveller, and was pleased.".into());
            let gold = self.pl.gold.min(STAKE);
            self.pl.gold -= gold;
            let p = &mut self.ents[0];
            p.hp = p.hp.max((p.mhp as f32 * 0.35) as i32);
            self.hud_ver += 1;
            self.msg(&format!("{} puts up {} sword, and gives thee a hand up, and takes {gold} gold for the hand.", r.name, r.his()), C_WARN);
            line = "Thy left side. Thou leavest it open. Everybody will have noticed.";
        }
        r.town = self.nearest_town().unwrap_or(r.town);
        self.rival = Some(r);
        for e in self.ents.iter_mut().filter(|e| e.combat.target == pid) {
            e.combat.target = 0;
        }
        if let Some(at) = at {
            let id = self.rival_put(at);
            if let Some(i) = self.alive(id) {
                self.ents[i].talk(line, C_RIVAL);
            }
        }
        self.beside.came = false;
        self.touch_ui();
    }

    // ----------------------------------------------------------- talk

    pub(super) fn rival_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        if self.beside.ent != Some(id) {
            return None;
        }
        let r = self.rival.as_ref()?;
        let day = Sim::day(self.time);
        let mut asks = vec![];
        let mut ask = |l: String, c: &str| asks.push((l, format!("rival:{c}")));
        let mine = r.purse > 0;
        let due = r.due.filter(|_| self.beside.came).map(|d| d.0);
        let line = match due {
            Some(CHALLENGE) => {
                ask(format!("Draw, then · {STAKE} gp on it"), "duel");
                ask("I will not fight thee".into(), "refuse");
                ask("Thou art the better, and everybody knows it".into(), "yield");
                match r.notes.last() {
                    Some((_, s)) if r.regard < -10 => format!("\"I have not forgotten. {} So. To the first who can hardly stand; and {STAKE} gold.\"", about(s)),
                    _ => format!("\"They talk about thee in every tavern, and about me in every OTHER tavern. I want it settled. To the first who can hardly stand; and {STAKE} gold.\""),
                }
            }
            Some(JOIN) => {
                ask("Come along, then".into(), "along");
                ask("I go alone".into(), "alone");
                "\"There is nobody here worth hitting. I thought that I might come with thee for a day. I shoot straight; and I hardly ever sing.\"".into()
            }
            Some(GIFT) => {
                ask("I thank thee".into(), "take");
                "\"I had two. That is all it is. Do not make a face about it.\"".into()
            }
            Some(MEND) => {
                ask("Let it be forgotten".into(), "mend");
                ask("I shall not forget it".into(), "nurse");
                format!("\"I have been thinking. I do not like it; it gives me a headache. {}Can we stop?\"", if mine { "Here is thy gold. All of it; count it. " } else { "" })
            }
            _ => {
                let s = match r.regard {
                    x if x >= 60 => "\"There is my favourite idiot. What are we going to do today?\"",
                    x if x >= FOND => "\"Thou again. Good. It was getting dull; everybody here agrees with me.\"",
                    x if x > -15 => "\"Oh. It is thee. I have done three things already this morning. What hast thou done?\"",
                    x if x > SORE => "\"I am not talking to thee. That was all I wanted to say.\"",
                    _ => "\"Take thy hand off thy purse. If I wanted it I should have it.\"",
                };
                if r.with >= day {
                    ask("Let us part here".into(), "part");
                }
                if mine {
                    ask("I will have my gold back".into(), "duel");
                } else if r.last[0] != CHALLENGE && r.duels.0 + r.duels.1 < day.max(1) as u32 {
                    ask(format!("A bout, the two of us? · {STAKE} gp"), "duel");
                }
                if r.said < day {
                    ask("I heard what thou didst. It was well done".into(), "praise");
                    ask("They tell a very funny story about thee".into(), "mock");
                }
                if r.drunk < day && self.pl.gold >= DRINK {
                    ask(format!("Have a drink on me · {DRINK} gp"), "drink");
                }
                if r.regard >= FOND && r.with < day {
                    ask("Come with me today".into(), "along");
                }
                if !r.notes.is_empty() {
                    ask("What is it between us two?".into(), "why");
                }
                s.into()
            }
        };
        Some((vec![line], asks))
    }
    pub(crate) fn rival_cmd(&mut self, what: &str) {
        let Some(id) = self.beside.ent else { return };
        let Some(i) = self.alive(id).filter(|_| !self.pl.ghost) else {
            return;
        };
        let cmd = format!("rival:{what}");
        let may = (self.rival_talk(id)).is_some_and(|t| t.1.iter().any(|a| a.1 == cmd));
        if !may || self.ents[0].dist(self.ents[i].x, self.ents[i].y) > 6.0 {
            return;
        }
        let day = Sim::day(self.time);
        if what == "duel" {
            if self.pl.gold < STAKE && self.rival.as_ref().is_some_and(|r| r.purse == 0) {
                self.ents[i].talk("With what? Thou hast not sixty gold in the world.", C_RIVAL);
                return;
            }
            self.duel_begin();
            return;
        }
        let Some(mut r) = self.rival.take() else { return };
        let line: String = match what {
            "praise" => {
                r.said = day;
                r.warm(7);
                r.note(day, "The traveller said a kind word to the rival.".into());
                "It was, was it not? ... I mean: it was nothing.".into()
            }
            "mock" => {
                r.said = day;
                r.warm(-14);
                r.note(day, "The traveller made people laugh at the rival.".into());
                // (they do laugh)
                let (x, y) = (self.ents[i].x, self.ents[i].y);
                let near: Vec<usize> = (1..self.ents.len())
                    .filter(|&k| k != i && self.ents[k].dist(x, y) < 9.0 && self.at_large(k))
                    .take(4)
                    .collect();
                for k in near {
                    self.regard_by(k, 3);
                }
                "Who told thee about the goose? WHO?".into()
            }
            "drink" => {
                self.pl.gold -= DRINK;
                r.drunk = day;
                r.warm(9);
                r.note(day, "The two of them had a drink together.".into());
                self.sfx_at(sfx::S_GULP, i);
                "To thy health. To my own, chiefly; but to thine.".into()
            }
            "why" => {
                let s: Vec<String> = (r.notes.iter().rev().take(4))
                    .map(|(d, s)| {
                        let when = match day - d {
                            0 => "Today".to_string(),
                            1 => "Yesterday".into(),
                            n => format!("{n} days ago"),
                        };
                        format!("{when}: {}", about(s))
                    })
                    .collect();
                self.msg(&format!("\"I keep a list. {}\"", s.join(" ")), C_LORE);
                match r.regard {
                    x if x >= FOND => "And on the whole I find that I do not mind thee.".into(),
                    x if x > -15 => "It about comes out even. I shall see to that.".into(),
                    _ => "I have not forgotten ONE of them.".into(),
                }
            }
            "refuse" => {
                r.due = None;
                r.warm(-6);
                r.fame += 40;
                r.note(day, "The traveller would not fight a duel.".into());
                "Then I shall say that I won. I shall say that it was CLOSE; I am not unkind.".into()
            }
            "yield" => {
                r.due = None;
                r.warm(12);
                r.fame += 100;
                self.pl.fame = (self.pl.fame - 40).max(0);
                r.note(day, "The traveller owned that the rival was the better.".into());
                "Oh. ... I had a whole speech.".into()
            }
            "along" => {
                r.due = None;
                r.with = day;
                self.beside.felled = 0;
                r.warm(4);
                r.note(day, "The two of them rode together for a day.".into());
                "Right! Whatever comes at thee, I had it first.".into()
            }
            "alone" => {
                r.due = None;
                r.warm(-5);
                "As thou wilt. I had only thought. It does not matter what I had thought.".into()
            }
            "part" => {
                r.with = day - 1;
                "Till the next one, then. I got more of them than thou. I am only saying.".into()
            }
            "take" => {
                r.due = None;
                r.warm(3);
                let (it, n) = [("healpotion", 2), ("bandage", 12), ("arrow", 40), ("curepotion", 2)]
                    [(day.rem_euclid(4)) as usize];
                let it = Item::new(item_idx(it), n);
                self.msg(&format!("{} gives thee {}.", r.name, it.label()), C_GOOD);
                self.pl.add(it);
                r.note(day, "The rival gave the traveller a present.".into());
                "There. Now we shall not talk about it any more.".into()
            }
            "mend" => {
                r.due = None;
                r.regard = r.regard.max(-5) + 12;
                let back = std::mem::take(&mut r.purse);
                if back > 0 {
                    self.pl.gold += back;
                    self.sfx_me(sfx::S_COIN);
                    self.msg(&format!("There are {back} gold in it. It is thine; it is even the same purse."), C_GOLD);
                }
                r.note(day, "They made up their quarrel.".into());
                "Good. Good! I was running out of things to call thee.".into()
            }
            "nurse" => {
                r.due = None;
                r.warm(-10);
                r.note(day, "The rival asked for peace, and the traveller would not have it.".into());
                "No. No, I thought not.".into()
            }
            _ => String::new(),
        };
        self.rival = Some(r);
        self.beside.came = false;
        self.ents[i].talk(&line, C_RIVAL);
        self.touch_ui();
    }

    /// For the Chronicle.
    pub(crate) fn rival_row(&self) -> Option<Row> {
        let r = self.rival.as_ref()?;
        let day = Sim::day(self.time);
        let at = if r.with >= day {
            "rides with thee today".to_string()
        } else {
            format!("last heard of in {}", name(r.town))
        };
        let mut sub = format!("{} · {at}", cap(r.word()));
        if r.duels != (0, 0) {
            sub += &format!(" · duels {} to {}", r.duels.0, r.duels.1);
        }
        if r.purse > 0 {
            sub += &format!(" · has {} gold of thine", r.purse);
        }
        let mut row = Row::new("🪶", &r.name, &sub);
        row.bar = (r.regard + FULL) as f32 / (2 * FULL) as f32;
        Some(row)
    }
    pub(super) fn rival_mark(&self) -> Option<(&'static str, String, (f32, f32))> {
        let r = self.rival.as_ref()?;
        let i = self.alive(self.beside.ent.or(self.beside.foe)?)?;
        Some(("🪶", r.name.clone(), (self.ents[i].x, self.ents[i].y)))
    }
    /// What the townsfolk say of the two.
    pub(super) fn rival_gossip(&self) -> Option<Vec<String>> {
        let r = self.rival.as_ref()?;
        let last = r.notes.last();
        Some(match last {
            Some((_, s)) => vec![
                format!("What is it between those two? That one, and {}?", r.name),
                s.clone(),
                format!("And what will {} do?", r.he()),
                format!("I have put a penny on {}.", r.him()),
            ],
            None => vec![
                format!("{} was here.", r.name),
                "Was anything left standing?".into(),
                format!("The inn. {} paid. It was in the wrong money.", cap(r.he())),
            ],
        })
    }
}

/// A note of theirs, as they would say it to the player's face.
fn about(s: &str) -> String {
    let s = s
        .replace("a duel with the traveller", "a duel with thee")
        .replace("a duel with the rival", "a duel with me")
        .replace("the traveller's", "thy")
        .replace("The traveller would", "Thou wouldst")
        .replace("the traveller would", "thou wouldst")
        .replace("The traveller owned", "Thou didst own")
        .replace("The traveller won", "Thou didst win")
        .replace("The traveller ran", "Thou didst run")
        .replace("The traveller said", "Thou didst say")
        .replace("The traveller made people", "Thou didst make people")
        .replace("the traveller", "thee")
        .replace("The two of them", "We")
        .replace("They made up their", "We made up our")
        .replace("and was pleased", "and I was pleased")
        .replace("that the rival was", "that I was")
        .replace("the rival", "me")
        .replace("The rival", "I");
    // (whoever took a purse says so in the first person as well)
    match s.split_once(" took ") {
        Some((_, rest)) => format!("I took {rest}"),
        None => s,
    }
}
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::TOWN;
    use crate::sim::DAY;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        for s in g.spawners.iter_mut() {
            s.t = 1e9;
        }
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        g.pl.gold = 900;
        g.update(0.05);
        g.rival_day(1);
        assert!(g.rival.is_some());
        g
    }
    fn come(g: &mut Game, m: usize) -> u32 {
        let day = Sim::day(g.time);
        g.rival_does(m, day);
        g.beside.look = LOOK - 30.0;
        for _ in 0..200 {
            g.beside.t = 0.0;
            g.rival_tick(0.05);
            if g.beside.came {
                break;
            }
        }
        assert!(g.beside.came, "did not come: {m}");
        by(g)
    }
    fn by(g: &mut Game) -> u32 {
        let id = g.beside.ent.unwrap();
        let i = g.alive(id).unwrap();
        g.ents[i].path.clear();
        (g.ents[0].x, g.ents[0].y) = (g.ents[i].x + 1.0, g.ents[i].y);
        id
    }

    #[test]
    fn a_duel_is_won_or_lost_and_nobody_dies_of_it() {
        for won in [true, false] {
            let mut g = game();
            g.rival.as_mut().unwrap().purse = 100;
            come(&mut g, CHALLENGE);
            g.ui_cmd("rival:duel");
            let foe = g.beside.foe.unwrap();
            let i = g.alive(foe).unwrap();
            assert!(g.look_for(i).unwrap().sash == g.look_for(i).unwrap().turban);
            if won {
                g.damage(i, 10_000, true);
                assert!(!g.ents[i].dead && g.ents[i].hp == 1);
            } else {
                g.damage(0, 10_000, false);
                assert!(!g.pl.ghost && g.ents[0].hp == 1);
            }
            g.rival_tick(0.05);
            let r = g.rival.as_ref().unwrap();
            assert_eq!(r.duels, (won as u32, !won as u32));
            assert_eq!(g.pl.gold, if won { 900 + 160 } else { 900 - STAKE });
            assert_eq!(r.purse, if won { 0 } else { 100 });
            assert!(g.alive(foe).is_none() && g.beside.ent.is_some() && !r.notes.is_empty());
            // (and after it one can be hurt again)
            g.damage_player_for_test(10_000);
            assert!(g.pl.ghost);
        }
    }

    #[test]
    fn whatever_they_come_with_can_be_answered() {
        for (m, cmd, better) in [
            (CHALLENGE, "refuse", false),
            (CHALLENGE, "yield", true),
            (GIFT, "take", true),
            (JOIN, "along", true),
            (JOIN, "alone", false),
            (MEND, "mend", true),
            (MEND, "nurse", false),
        ] {
            let mut g = game();
            let was = if m == MEND { -50 } else { 30 };
            g.rival.as_mut().unwrap().regard = was;
            g.rival.as_mut().unwrap().purse = 40;
            let id = come(&mut g, m);
            let t = g.rival_talk(id).unwrap();
            assert!(t.1.iter().any(|a| a.1 == format!("rival:{cmd}")), "{cmd}");
            g.ui_cmd(&format!("rival:{cmd}"));
            let r = g.rival.as_ref().unwrap();
            assert!(r.due.is_none() && (r.regard > was) == better, "{cmd} {}", r.regard);
            assert_eq!(r.purse, if cmd == "mend" { 0 } else { 40 });
        }
    }

    #[test]
    fn they_ride_along_and_shoot() {
        let mut g = game();
        g.rival.as_mut().unwrap().regard = 40;
        come(&mut g, JOIN);
        g.ui_cmd("rival:along");
        let (x, y) = g.ents[0].tile();
        let at = g.free_near((x, y), 2, 9).or(Some((x + 2, y))).unwrap();
        let id = g.add_mon("orc", at, 0);
        let k = g.alive(id).unwrap();
        g.ents[k].combat.provoked = true;
        let i = g.alive(g.beside.ent.unwrap()).unwrap();
        (g.ents[i].x, g.ents[i].y) = (at.0 as f32 + 1.0, at.1 as f32);
        let was = g.ents[k].hp;
        for _ in 0..60 {
            g.beside.t = 0.0;
            g.update(0.05);
        }
        assert!(g.alive(id).is_none_or(|k| g.ents[k].hp < was));
        // the day after they go their own way
        g.time += DAY * 1.0;
        g.beside.t = 0.0;
        g.rival_tick(0.05);
        assert!(g.rival.as_ref().unwrap().with < Sim::day(g.time));
    }

    #[test]
    fn they_do_as_they_feel_and_it_is_remembered() {
        let mut g = game();
        let mut n = [[0; 9]; 2];
        for (k, regard) in [60, -60].into_iter().enumerate() {
            for day in 2..160 {
                g.pl.gold = 900;
                let r = g.rival.as_mut().unwrap();
                (r.regard, r.purse) = (regard, 0);
                g.rival_day(day);
                n[k][g.rival.as_ref().unwrap().last[0]] += 1;
                assert!(g.rival_facts().iter().all(|s| s.len() < 160));
            }
        }
        println!("{n:?}");
        assert!(n[0][ROB] + n[0][SLANDER] == 0 && n[0][JOIN] > 10 && n[0][GIFT] > 10);
        assert!(n[1][ROB] > 10 && n[1][SLANDER] > 10 && n[1][MEND] > 3 && n[1][JOIN] == 0);
        let r = g.rival.clone().unwrap();
        assert!(r.notes.len() <= NOTES);
        assert_eq!(Rival::load(&r.save()).unwrap(), Rival { due: r.due.filter(|d| d.0 != 0), ..r });
        assert!(Rival::load("x|1|2").is_none());
        // and it is told as they would tell it
        assert_eq!(about("The traveller won a duel with the rival, fairly."), "Thou didst win a duel with me, fairly.");
        assert_eq!(about("Isbeth took 40 gold out of the traveller's purse."), "I took 40 gold out of thy purse.");
    }

    #[test]
    fn they_are_in_the_square_of_their_town() {
        let mut g = game();
        g.rival.as_mut().unwrap().town = TOWN;
        let (x, y) = g.map.city_mid(TOWN);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.beside.t = 0.0;
        g.rival_tick(0.05);
        let id = by(&mut g);
        for c in ["praise", "drink", "why"] {
            g.ui_cmd(&format!("rival:{c}"));
        }
        assert_eq!(g.rival.as_ref().unwrap().regard, 16);
        assert!(!g.rival_talk(id).unwrap().1.iter().any(|a| a.1 == "rival:mock"), "once a day");
        assert!(g.rival_row().is_some() && g.rival_mark().is_some());
        // it is kept
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.rival, g.rival);
    }
}
