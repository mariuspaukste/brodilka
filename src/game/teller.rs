//! **The teller**: whoever it is that settles what the player's own tale has in
//! it next. Once a day, at dawn, it is one of these (`fates.rs`):
//!
//! - *quiet*: nothing;
//! - somebody is to be met with, by the road or in the street: a merchant
//!   **beset** by robbers, somebody **hurt**, a **hungry** family out of a town
//!   in trouble, a messenger with a **gift**, an old woman with an **omen**, or
//!   **robbers**, who have heard of a full purse (or of a price on a head:
//!   `powers.rs`);
//! - something befalls a town near by: **woe**, or **plenty**;
//! - a **raid** sets out.
//!
//! It goes by how the days have been: how hard pressed the player was
//! (`strain`), how long nothing has happened, what they have in their purse,
//! and how the country does. After a bad day come a rest and a kindness, and
//! after three idle ones something comes over the hill. Why it is what it is
//! is said, by whoever may have noticed, when it begins.
//!
//! What is due waits till the player is somewhere where it can be: out of
//! doors, and not in the midst of something else. Whoever was to be met with is
//! not saved, only that they are due.
use super::*;
use crate::economy::{self, name, region_of, GRAIN};
use crate::fates::{Odds, KINDS, TALE};
use crate::sim::{Sim, RAID_AT};

pub const QUIET: usize = 0;
pub const BESET: usize = 1;
pub const HURT: usize = 2;
pub const HUNGRY: usize = 3;
pub const GIFT: usize = 4;
pub const OMEN: usize = 5;
pub const ROBBERS: usize = 6;
pub const WOE: usize = 7;
pub const PLENTY: usize = 8;
pub const RAID: usize = 9;

/// how near they are put, and from how far away they are gone again
const NEAR: (i32, i32) = (8, 13);
const GONE: f32 = 46.0;
/// how far to walk to them, at most
const STEPS: usize = 26;
/// seconds after a day has begun before anybody turns up; and how long they stay
const FIRST: f32 = 25.0;
const STAY: f32 = 240.0;
/// seconds till those who are talking lose patience
const PATIENCE: f32 = 25.0;
const LOAVES: u32 = 3;
const PENNY: i64 = 10;
/// what is worth robbing
const PURSE: i64 = 300;

/// Somebody met with.
pub struct Met {
    pub kind: usize,
    /// who does the talking, and those who only stand by
    pub ents: Vec<u32>,
    pub foes: Vec<u32>,
    at: (i32, i32),
    t: f32,
    say_t: f32,
    /// it has been seen to: they go when nobody looks
    pub done: bool,
    /// it has come to blows
    pub fight: bool,
}

#[derive(Default)]
pub struct Teller {
    /// how hard pressed the player has been, 0 to 1
    pub strain: f32,
    /// days since anything happened
    pub idle: i64,
    /// what the last three days had in them
    pub last: [usize; 3],
    /// who is to be met with, and till what day
    pub due: Option<(usize, i64)>,
    pub on: Option<Met>,
    /// there is a price on the player's head (`powers.rs`)
    pub price: bool,
    /// a present is on its way from the Empress
    pub thanks: bool,
    hp: f32,
    wait: f32,
    since: f32,
}

impl Teller {
    /// Do not wait for a better moment (the console's, and the tests').
    pub fn hurry(&mut self) {
        (self.since, self.wait) = (FIRST + 1.0, 0.0);
    }
}

impl Game {
    pub(super) fn is_met(&self, id: u32) -> bool {
        (self.teller.on.as_ref()).is_some_and(|m| m.ents.contains(&id))
    }
    fn tale_region(&self) -> Option<usize> {
        let (x, y) = self.ents[0].tile();
        self.map.trade_region(x, y)
    }
    fn raid_site(&self) -> Option<usize> {
        (0..self.sim.sites.len())
            .filter(|&k| self.sim.sites[k].strength >= RAID_AT)
            .max_by(|&a, &b| {
                let s = |k: usize| self.sim.sites[k].strength;
                s(a).total_cmp(&s(b))
            })
    }
    fn troubles_of(&self, n: usize) -> usize {
        (self.sim.economy.troubles.iter())
            .filter(|t| region_of(t.key.1) == n && (t.kind().help.is_some() || t.kind().camp))
            .count()
    }

    /// What there may be tomorrow. (Nothing, where there is no country to speak
    /// of: at sea, or under the earth.)
    pub(super) fn tale_may(&self) -> Vec<usize> {
        let Some(n) = self.tale_region() else {
            return vec![QUIET];
        };
        let t = &self.teller;
        let (bad, strong) = (self.troubles_of(n), self.mettle());
        let poor = self.pl.gold + self.pl.bank_gold < 80;
        (0..KINDS[TALE].1.len())
            .filter(|&m| m == QUIET || !t.last[..2].contains(&m))
            .filter(|&m| match m {
                BESET => t.strain < 0.7,
                HUNGRY => bad > 0,
                GIFT => t.strain > 0.4 || poor || t.thanks,
                ROBBERS => strong > 0 && t.strain < 0.5 && (self.pl.gold >= PURSE || t.price),
                WOE => bad < 2 && t.idle >= 1,
                RAID => n == 1 && strong > 1 && t.strain < 0.4 && self.raid_site().is_some(),
                _ => true,
            })
            .collect()
    }
    /// How likely each is by the teller's own reckoning.
    pub(super) fn tale_own(&self) -> Odds {
        let t = &self.teller;
        let bad = self.tale_region().map_or(0, |n| self.troubles_of(n)) as f32;
        let (hard, idle) = (t.strain, t.idle.min(4) as f32 / 4.0);
        let ease = 1.0 - hard;
        [
            1.0 + 3.0 * hard - 0.9 * idle,
            1.3 * ease + 0.8 * idle,
            1.0,
            0.6 + 0.5 * bad,
            0.2 + 3.0 * hard + if t.thanks { 3.0 } else { 0.0 },
            0.7,
            (0.5 + idle) * ease + if t.price { 3.0 } else { 0.0 },
            0.5 * idle,
            0.2 + 0.4 * bad,
            0.7 * idle * ease,
        ]
    }
    /// What is known, for the server.
    pub(super) fn tale_facts(&self) -> Vec<String> {
        let t = &self.teller;
        let g = self.pl.gold;
        let mut v = vec![
            match t.strain {
                s if s > 0.8 => "The traveller was killed or nearly killed of late.",
                s if s > 0.4 => "The traveller has had hard fights of late.",
                s if s > 0.1 => "The traveller has had a scratch or two.",
                _ => "The traveller has had it easy.",
            }
            .to_string(),
            match t.idle {
                0 => "Something happened only today.".into(),
                n => format!("Nothing out of the way has happened for {n} days."),
            },
            format!(
                "The traveller is {}.",
                ["a newcomer", "a fair fighter", "a seasoned fighter"][self.mettle() as usize]
            ),
            match g {
                ..=40 => "The traveller has hardly a coin.".into(),
                g if g >= PURSE => format!("The traveller has a full purse: {g} gold."),
                _ => "The traveller has some money.".to_string(),
            },
            format!(
                "What the last days had in them, the latest first: {}.",
                t.last.map(|m| KINDS[TALE].1[m]).join(", ")
            ),
        ];
        if let Some(n) = self.tale_region() {
            let on: Vec<String> = (self.sim.economy.troubles.iter())
                .filter(|x| region_of(x.key.1) == n)
                .take(3)
                .map(|x| x.told(x.kind().name))
                .collect();
            v.push(if on.is_empty() {
                "All is well in the towns near by.".into()
            } else {
                format!("In the country round about: {}.", on.join("; "))
            });
            let wars = self.sim.economy.strife().wars.iter();
            if let Some(w) = wars.into_iter().find(|w| region_of(w.a) == n) {
                v.push(format!("{} is at war with {}.", name(w.a), name(w.b)));
            }
        }
        if t.price {
            v.push("Emperor Vanth has put a price on the traveller's head.".into());
        }
        if t.thanks {
            v.push("Empress Sujavani has sent the traveller a present, which is on its way.".into());
        }
        v
    }

    /// The day has begun, and this is what is in it.
    pub(super) fn tale_begins(&mut self, m: usize, day: i64) {
        let t = &mut self.teller;
        t.strain *= 0.55;
        t.last = [m, t.last[0], t.last[1]];
        t.idle = if m == QUIET { t.idle + 1 } else { 0 };
        t.since = 0.0;
        let lot = (self.rng.f(), self.rng.f());
        let n = self.tale_region();
        match m {
            WOE | PLENTY => {
                if let Some(s) = n.and_then(|n| self.sim.economy.befall(n, m == PLENTY, lot)) {
                    self.msg(&s, C_LORE);
                }
            }
            RAID => {
                if let Some(k) = self.raid_site() {
                    self.launch_raid(k);
                }
            }
            QUIET => {}
            _ => {
                self.teller.due = Some((m, day + 1));
                if let Some(s) = self.tale_why(m) {
                    self.msg(&s, C_LORE);
                }
            }
        }
    }
    /// Why it is this, as somebody might have noticed.
    fn tale_why(&self, m: usize) -> Option<String> {
        let t = &self.teller;
        let bad = self
            .tale_region()
            .and_then(|n| {
                (self.sim.economy.troubles.iter())
                    .find(|x| region_of(x.key.1) == n && x.kind().help.is_some())
            })
            .map(|x| name(x.key.1));
        Some(match m {
            ROBBERS if t.price => "They say that there is a paper nailed up in every tavern, with a sum on it, and a face. It is not a good likeness. It is good enough.".into(),
            ROBBERS => "Somebody in the tavern asked last night whose purse that was, and how heavy.".into(),
            BESET if t.last[1] == QUIET => "The carters say that it has been too quiet on the roads. They touch wood when they say it.".into(),
            BESET => "A merchant went by before dawn, alone. The dogs did not like it.".into(),
            HUNGRY => format!("There are people on the road out of {}, with all they have on their backs.", bad?),
            GIFT if t.thanks => "A white ship put in last night, and left again; and somebody is asking for thee by name.".into(),
            GIFT if t.strain > 0.3 => "It is known that thou hast had the worst of it lately. Somebody has asked where thou art.".into(),
            GIFT => "Somebody has been asking for thee; and not, they say, about money.".into(),
            _ => return None,
        })
    }

    // -------------------------------------------------- how the day goes

    pub(super) fn teller_tick(&mut self, dt: f32) {
        self.teller.since += dt;
        self.teller.wait -= dt;
        if self.teller.wait > 0.0 {
            return;
        }
        self.teller.wait = 0.5;
        // how hard pressed they are
        let p = &self.ents[0];
        let hp = p.hp as f32 / p.mhp.max(1) as f32;
        let lost = (self.teller.hp - hp).max(0.0);
        self.teller.hp = hp;
        self.teller.strain = if self.pl.ghost {
            1.0
        } else {
            (self.teller.strain + 0.22 * lost).min(1.0)
        };
        if self.teller.on.is_some() {
            self.met_tick();
            return;
        }
        let Some((m, until)) = self.teller.due else {
            return;
        };
        if Sim::day(self.time) > until {
            self.teller.due = None;
        } else if self.teller.since > FIRST && self.can_meet(m) {
            if let Some(at) = self.meeting_place(matches!(m, BESET | ROBBERS)) {
                self.meet_put(m, at);
            } else {
                // (another time, then, and another place)
                self.teller.since = FIRST - 6.0;
            }
        }
    }
    fn can_meet(&self, m: usize) -> bool {
        let (x, y) = self.ents[0].tile();
        !self.pl.ghost
            && self.sleep.is_none()
            && !self.in_scene()
            && !self.pl.sailing
            && self.ents[0].fl == 0
            && self.win == Win::None
            && self.tale_region().is_some()
            && self.map.building_at(x, y).is_none()
            && !self.foes_near()
            && !(matches!(m, BESET | ROBBERS) && self.near_guarded((x, y), 9))
    }
    /// Somewhere a little way off that can be walked to.
    pub(super) fn meeting_place(&mut self, wild: bool) -> Option<(i32, i32)> {
        let (px, py) = self.ents[0].tile();
        let w = self.walker(0);
        for n in 0..24 {
            let a = self.rng.f() * std::f32::consts::TAU;
            let r = self.rng.range(NEAR.0, NEAR.1) as f32;
            let (x, y) = (px + (a.cos() * r) as i32, py + (a.sin() * r) as i32);
            if !inb(x - 2, y - 2) || !inb(x + 2, y + 2) {
                continue;
            }
            let m = &self.map;
            let ok = (-1..=1).all(|b| {
                (-1..=1).all(|a| {
                    let (x, y) = (x + a, y + b);
                    m.passable(x, y) && m.obj(x, y) == 0 && m.building_at(x, y).is_none()
                })
            }) && m.reach[idx(x, y)]
                && !(wild && self.near_guarded((x, y), 6))
                && (n > 15 || self.in_view((x, y)))
                && !self.posts.iter().any(|p| {
                    (p.spot.0 - x).abs().max((p.spot.1 - y).abs()) < 4
                })
                && !self.occupied(x, y, usize::MAX);
            if !ok {
                continue;
            }
            let way = self.map.find_path_as(px, py, x, y, 0, w);
            if way.is_some_and(|p| !p.is_empty() && p.len() <= STEPS) {
                return Some((x, y));
            }
        }
        None
    }
    pub(super) fn add_soul(&mut self, called: &str, at: (i32, i32)) -> u32 {
        let id = self.nid();
        let mut e = Ent::new(id, EK::Npc(V_FOLK), called.into(), at.0, at.1, 500);
        e.look = self.rng.next_u32() | 1;
        self.ents.push(e);
        id
    }
    pub(super) fn robber_of(&self, n: usize) -> &'static str {
        match n {
            0 | 1 => "bandit",
            2 => "dacoit",
            _ => "nomad",
        }
    }
    fn robbers_put(&mut self, at: (i32, i32), n: usize, called: &str) -> Vec<u32> {
        let kind = self.robber_of(self.tale_region().unwrap_or(1));
        let mut v = vec![];
        for _ in 0..n {
            if let Some(p) = self.free_near(at, 1, 4) {
                let id = self.add_mon(kind, p, 0);
                if let Some(i) = self.alive(id) {
                    self.ents[i].home = at;
                    if !called.is_empty() {
                        self.ents[i].name = called.into();
                    }
                }
                v.push(id);
            }
        }
        v
    }
    /// They are there.
    pub(super) fn meet_put(&mut self, m: usize, at: (i32, i32)) {
        let strong = self.mettle() as usize;
        let (x, y) = at;
        let (mut foes, mut ents) = (vec![], vec![]);
        let say;
        match m {
            BESET => {
                ents.push(self.add_soul("a merchant", at));
                foes = self.robbers_put(at, 1 + strong, "");
                say = "Help! Over here! Thieves!";
                self.msg("Somebody is shouting, not far off.", C_WARN);
            }
            HURT => {
                ents.push(self.add_soul("a wounded man", at));
                say = "Hast thou a bandage? It is only that I seem to have run out of leg.";
            }
            HUNGRY => {
                ents.push(self.add_soul("a woman with a bundle", at));
                ents.push(self.add_soul("a man with a bundle", (x + 1, y)));
                ents.push(self.add_soul("a child with a bundle", (x, y + 1)));
                if let Some(i) = self.alive(ents[2]) {
                    self.ents[i].size = 64;
                }
                say = "Hast thou bread? For the small one. We others have eaten; it was Tuesday.";
            }
            GIFT => {
                ents.push(self.add_soul("a messenger", at));
                say = "Wait! Thou there! I have something for thee!";
            }
            OMEN => {
                ents.push(self.add_soul("an old woman", at));
                say = "I know something that thou dost not know, dearie.";
            }
            _ => {
                let who = if self.teller.price {
                    "a man with a paper"
                } else {
                    "a man in the road"
                };
                ents.push(self.add_soul(who, at));
                say = if self.teller.price {
                    "Hold still. I want to compare thee with the picture."
                } else {
                    "That is a heavy purse. Let me help thee with it."
                };
                self.msg("Somebody steps out into the way; and he is not alone.", C_WARN);
            }
        }
        if let Some(i) = self.alive(ents[0]) {
            let (px, py) = self.ents[0].tile();
            self.ents[i].talk(say, 0xf0ead8ff);
            if matches!(m, GIFT | ROBBERS) {
                let w = self.walker(i);
                if let Some(p) = self.map.find_path_as(x, y, px, py, 2, w) {
                    self.ents[i].path = p;
                }
            }
        }
        self.teller.on = Some(Met {
            kind: m,
            ents,
            foes,
            at,
            t: 0.0,
            say_t: 6.0,
            done: false,
            fight: m == BESET,
        });
    }
    fn met_over(&mut self) {
        if let Some(m) = self.teller.on.take() {
            if matches!(self.win, Win::Ctx(id) if m.ents.contains(&id)) {
                self.win = Win::None;
            }
            self.despawn(&m.ents);
            self.despawn(&m.foes);
        }
        self.teller.due = None;
    }
    fn met_tick(&mut self) {
        let Some(mut m) = self.teller.on.take() else {
            return;
        };
        m.t += 0.5;
        m.say_t -= 0.5;
        let away = self.ents[0].dist(m.at.0 as f32, m.at.1 as f32);
        let left = (m.foes.iter()).filter(|&&id| self.alive(id).is_some()).count();
        let (kind, who) = (m.kind, m.ents[0]);
        let gone = away > GONE || self.pl.ghost || (m.t > STAY && away > 16.0);
        if gone {
            let lost = kind == BESET && !m.done && left > 0;
            self.teller.on = Some(m);
            self.met_over();
            if lost && !self.pl.ghost {
                self.msg("The shouting has stopped.", C_WARN);
            }
            return;
        }
        if m.done {
            self.teller.on = Some(m);
            return;
        }
        match kind {
            BESET if left == 0 => {
                m.done = true;
                m.fight = false;
                self.teller.on = Some(m);
                self.saved_merchant(who);
                return;
            }
            BESET if m.say_t <= 0.0 => {
                m.say_t = 7.0;
                let line = *self.rng.pick(&[
                    "Help! Here! HERE!",
                    "Take the cloth! Not the ledger! Not the LEDGER!",
                    "Is there nobody on this road?",
                ]);
                if let Some(i) = self.alive(who) {
                    self.ents[i].talk(line, 0xffe080ff);
                }
            }
            // (he does not stand there all day)
            ROBBERS if !m.fight => {
                let talks = self.win == Win::Ctx(who);
                if m.t > if talks { PATIENCE * 2.0 } else { PATIENCE } || away > 20.0 {
                    self.teller.on = Some(m);
                    self.robbers_rise();
                    return;
                }
            }
            ROBBERS if left == 0 => {
                m.done = true;
                self.teller.on = Some(m);
                self.teller.price = false;
                self.pl.fame += 60;
                self.msg("The road is quiet again. It will be told that it was not worth their while.", C_GOOD);
                self.met_over();
                return;
            }
            _ => {}
        }
        self.teller.on = Some(m);
    }
    fn saved_merchant(&mut self, who: u32) {
        let n = self.mettle() as i64;
        let gold = 70 + 45 * n;
        self.pl.gold += gold;
        self.pl.karma = (self.pl.karma + 200).min(15000);
        self.pl.fame += 60;
        self.sfx_me(sfx::S_COIN);
        // (what he had goes where it was going)
        if let Some(t) = self.nearest_town() {
            self.sim.economy.regard(t, 0.08);
            self.sim.economy.towns[t].store[GRAIN] += 3.0;
            self.msg(
                &format!("The merchant counts his bales, and then his fingers. He gives thee {gold} gold; and in {} they will hear of it.", name(t)),
                C_GOLD,
            );
        }
        if let Some(i) = self.alive(who) {
            self.ents[i].talk("All of it! It is all here! And so am I!", 0xd8f0c0ff);
        }
    }
    /// The town nearest to the player, in this part of the world.
    pub(super) fn nearest_town(&self) -> Option<usize> {
        let n = self.tale_region()?;
        (0..economy::TOWNS)
            .filter(|&t| economy::there(t) && region_of(t) == n)
            .min_by_key(|&t| {
                let (x, y) = self.map.city_mid(t);
                (self.ents[0].dist(x as f32, y as f32) * 4.0) as i32
            })
    }
    fn robbers_rise(&mut self) {
        let strong = self.mettle() as usize;
        let price = self.teller.price;
        let Some(mut m) = self.teller.on.take() else {
            return;
        };
        let at = self.alive(m.ents[0]).map_or(m.at, |i| self.ents[i].tile());
        if self.win == Win::Ctx(m.ents[0]) {
            self.win = Win::None;
            self.touch_ui();
        }
        self.despawn(&m.ents);
        m.fight = true;
        let called = if price { "a hunter of heads" } else { "" };
        m.foes = self.robbers_put(at, 1 + strong, called);
        let none = m.foes.is_empty();
        self.teller.on = Some(m);
        if none {
            self.met_over();
        } else {
            self.msg("\"Have it thy own way.\" There were more of them behind the trees.", C_WARN);
        }
    }

    // ------------------------------------------------------------- talk

    /// What they want to go home.
    fn robbers_want(&self) -> i64 {
        let part = self.pl.gold / if self.teller.price { 4 } else { 6 };
        part.clamp(20, 250).min(self.pl.gold)
    }
    pub(super) fn met_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let m = self.teller.on.as_ref().filter(|m| m.ents.contains(&id))?;
        let has = |s: &str| self.pl.count(item_idx(s));
        let mut asks = vec![];
        let mut ask = |l: String, c: &str| asks.push((l, format!("met:{c}")));
        let line = match m.kind {
            BESET if m.done => "\"I shall tell everybody. I shall make it four of them; nobody believes three.\"".to_string(),
            BESET => "\"Not NOW! BEHIND thee!\"".into(),
            HURT if m.done => "\"It holds. I shall go home by the long way, where it is flat.\"".into(),
            HURT => {
                if has("bandage") > 0 {
                    ask("Bind it for him · a bandage".into(), "bind");
                }
                if has("healpotion") > 0 {
                    ask("Give him a potion of healing".into(), "potion");
                }
                "\"There were two of them, or one, twice. It is not deep. It only looks as if it were somebody else's.\"".into()
            }
            HUNGRY if m.done => "\"She has gone to sleep with it in her hand. Look.\"".into(),
            HUNGRY => {
                let n = has("bread");
                if n >= LOAVES {
                    ask(format!("Give them bread · {LOAVES}"), "bread");
                }
                if self.pl.gold >= 15 {
                    ask("Give them money for it · 15 gp".into(), "money");
                }
                "\"We had a house. It is still there; it is only that there is nothing in it, and nothing to put in it. They say that it is better where thou comest from. Is it?\"".into()
            }
            GIFT if m.done => "\"I am paid already. I am to say that, and to go away.\"".into(),
            GIFT => {
                ask("I am the one".into(), "gift");
                if self.teller.thanks {
                    "\"From HER. I have come over the sea with it, and I have not opened it, and I have been asked by everybody. Art thou the one who carried the rice?\"".into()
                } else {
                    "\"Art thou the one? I was told: boots, a tired face, and people talking about it. I have asked nine already.\"".into()
                }
            }
            OMEN if m.done => "\"That is all there is. I only have the one, of a morning.\"".into(),
            OMEN => {
                if self.pl.gold >= PENNY {
                    ask(format!("Tell me · {PENNY} gp"), "omen");
                }
                "\"It costs ten. It is worth more; but I have found that people who have paid more do not listen.\"".into()
            }
            _ => {
                let n = self.robbers_want();
                if n >= 20 {
                    ask(format!("Take it, and go · {n} gp"), "pay");
                }
                ask("Come and take it".into(), "fight");
                if self.teller.price {
                    "\"It says three hundred, for the whole of thee, and that he would rather it were done politely. I have a family. Make me an offer.\"".into()
                } else {
                    "\"I have six friends behind that tree. Well: friends. Let us not disturb them.\"".into()
                }
            }
        };
        Some((vec![line], asks))
    }
    pub(crate) fn met_cmd(&mut self, what: &str) {
        let Some(m) = self.teller.on.as_ref().filter(|m| !m.done) else {
            return;
        };
        let (kind, who) = (m.kind, m.ents[0]);
        let Some(i) = self.alive(who).filter(|_| !self.pl.ghost) else {
            return;
        };
        if self.ents[0].dist(self.ents[i].x, self.ents[i].y) > 6.0 {
            return;
        }
        let good = |g: &mut Game, karma: i32| g.pl.karma = (g.pl.karma + karma).min(15000);
        match (kind, what) {
            (HURT, "bind" | "potion") => {
                let it = item_idx(if what == "bind" { "bandage" } else { "healpotion" });
                if !self.pl.take(it, 1) {
                    return;
                }
                self.gain(HEALING, true);
                good(self, 200);
                self.ents[i].talk("Thou hast done that before.", 0xd8f0c0ff);
                let word = self.true_word();
                self.msg(&format!("\"I have nothing to give thee; but I hear things, lying here. {word}\""), C_LORE);
                if let Some(t) = self.nearest_town() {
                    self.sim.economy.regard(t, 0.05);
                }
            }
            (HUNGRY, "bread" | "money") => {
                let ok = if what == "bread" {
                    self.pl.take(item_idx("bread"), LOAVES)
                } else {
                    let ok = self.pl.gold >= 15;
                    self.pl.gold -= if ok { 15 } else { 0 };
                    ok
                };
                if !ok {
                    return;
                }
                good(self, 300);
                self.pl.fame += 30;
                // (and they stay, where they have been fed)
                if let Some(t) = self.nearest_town() {
                    let w = &mut self.sim.economy.towns[t];
                    w.people = (w.people + 0.01).min(1.3);
                    self.sim.economy.regard(t, 0.1);
                    self.msg(&format!("They will go to {}, they think, and say who sent them. The child gives thee a button.", name(t)), C_GOOD);
                }
                self.ents[i].talk("Say thank you. She says thank you.", 0xd8f0c0ff);
            }
            (GIFT, "gift") => self.gift_given(i),
            (OMEN, "omen") if self.pl.gold >= PENNY => {
                self.pl.gold -= PENNY;
                self.sfx_me(sfx::S_COIN);
                let s = self.true_word();
                self.msg(&format!("\"{s}\""), C_LORE);
                self.ents[i].talk("There. Now thou canst not say that nobody told thee.", 0xf0ead8ff);
            }
            (ROBBERS, "pay") => {
                let n = self.robbers_want();
                self.pl.gold -= n;
                self.teller.price = false;
                self.sfx_me(sfx::S_COIN);
                self.msg(&format!("He takes the {n} gold, and wishes thee a safe journey. He seems to mean it."), C_WARN);
            }
            (ROBBERS, "fight") => {
                self.robbers_rise();
                return;
            }
            _ => return,
        }
        if let Some(m) = &mut self.teller.on {
            m.done = true;
            m.t = STAY - 40.0;
        }
        self.touch_ui();
    }
    /// What they need most, from somebody who thinks well of them.
    fn gift_given(&mut self, i: usize) {
        let from = if std::mem::take(&mut self.teller.thanks) {
            "Empress Sujavani, in her own hand".to_string()
        } else {
            self.best_friend()
                .unwrap_or_else(|| "somebody who does not sign it".into())
        };
        let has = |s: &str| self.pl.count(item_idx(s));
        let low = self.pl.gold + self.pl.bank_gold < 80;
        let (item, n) = if has("bandage") < 8 {
            ("bandage", 15)
        } else if has("healpotion") < 3 {
            ("healpotion", 3)
        } else if low {
            ("", 60)
        } else {
            ("greaterheal", 1)
        };
        let what = if item.is_empty() {
            self.pl.gold += n as i64;
            self.sfx_me(sfx::S_COIN);
            format!("{n} gold")
        } else {
            let it = Item::new(item_idx(item), n);
            let l = it.label();
            self.pl.add(it);
            l
        };
        self.msg(&format!("He has {what} for thee, and a letter, from {from}. \"I heard how it went. It went like that for me too, once.\""), C_GOLD);
        self.ents[i].talk("Sign here. Anything will do.", 0xf0ead8ff);
    }
    /// Something that is so, and that it is of use to know.
    pub(super) fn true_word(&mut self) -> String {
        let mut v = vec![];
        let e = &self.sim.economy;
        let Some(n) = self.tale_region() else {
            return "It will rain; sooner or later.".into();
        };
        if let Some((t, d)) = e.hungriest(n).filter(|x| x.1 < 7.0) {
            v.push(format!("There is bread for {} days in {}, and they tell people that there is more.", d.ceil().max(1.0) as i32, name(t)));
        }
        for w in e.strife().wars.iter().filter(|w| region_of(w.a) == n) {
            let (win, lose) = if w.score >= 0.0 { (w.a, w.b) } else { (w.b, w.a) };
            if w.score.abs() > 0.2 {
                v.push(format!("{} will win that war, unless somebody does something. In {} they know it.", name(win), name(lose)));
            }
        }
        for a in (0..economy::TOWNS).filter(|&t| economy::there(t) && region_of(t) == n) {
            for b in e.neighbours(a).into_iter().filter(|&b| b > a) {
                if e.feeling(a, b) < -0.55 && e.tie(a, b) != crate::economy::polity::WAR {
                    v.push(format!("They are sharpening things in {}, and they look towards {} while they do it.", name(a), name(b)));
                }
            }
        }
        if let Some(k) = self.raid_site().filter(|_| n == 1) {
            v.push(format!("They are too many in {} now. They will come out.", self.sim.sites[k].name));
        }
        let plan = self.sim.powers.foretell(e);
        if !plan.is_empty() {
            v.push(plan);
        }
        if v.is_empty() {
            return "All is well. It is that which I do not like.".into();
        }
        let k = self.rng.range(0, v.len() as i32 - 1) as usize;
        let s = v.swap_remove(k);
        // (what has been told of tomorrow is so)
        if s.starts_with("I have seen what will") {
            self.sim.powers.swear(&self.sim.economy);
        }
        s
    }

    // --------------------------------------------------- shown, and kept

    pub(super) fn met_marks(&self) -> Vec<(&'static str, String, (f32, f32))> {
        let Some(m) = self.teller.on.as_ref().filter(|m| !m.done) else {
            return vec![];
        };
        let s = match m.kind {
            BESET => "Somebody calling for help",
            ROBBERS => "Men who are waiting for thee",
            GIFT => "A messenger, who is looking for thee",
            _ => "Somebody by the way",
        };
        vec![("❗", s.into(), (m.at.0 as f32, m.at.1 as f32))]
    }
    pub fn teller_line(&self) -> String {
        let t = &self.teller;
        let (d, until) = t.due.unwrap_or((0, 0));
        format!(
            "{:.2},{},{},{},{},{},{},{},{}",
            t.strain, t.idle, t.last[0], t.last[1], t.last[2], d, until, t.price as u8, t.thanks as u8
        )
    }
    pub fn teller_from(s: &str) -> Teller {
        let v: Vec<f32> = s.split(',').filter_map(|x| x.parse().ok()).collect();
        let [strain, idle, a, b, c, d, until, price, thanks] = v[..] else {
            return Teller::default();
        };
        let m = |x: f32| (x as usize).min(RAID);
        Teller {
            strain: strain.clamp(0.0, 1.0),
            idle: idle.clamp(0.0, 999.0) as i64,
            last: [m(a), m(b), m(c)],
            due: Some((m(d), until as i64)).filter(|x| (BESET..=ROBBERS).contains(&x.0)),
            price: price > 0.0,
            thanks: thanks > 0.0,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{TOWN, TOWNS};
    use crate::sim::DAY;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        for s in g.spawners.iter_mut() {
            s.t = 1e9;
        }
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        g.pl.gold = 900;
        g.update(0.05);
        g
    }
    /// Out in the fields, off the guards' ground.
    fn wild(g: &mut Game) {
        let (x, y) = g.map.city_mid(TOWN);
        let at = (20..90)
            .flat_map(|r| [(x + r, y), (x, y + r), (x - r, y), (x, y - r)])
            .find(|&(x, y)| {
                inb(x, y)
                    && g.map.passable(x, y)
                    && g.map.reach[idx(x, y)]
                    && g.map.building_at(x, y).is_none()
                    && !g.near_guarded((x, y), 16)
            })
            .unwrap();
        (g.ents[0].x, g.ents[0].y) = (at.0 as f32, at.1 as f32);
        g.ents[0].path.clear();
    }
    fn begin(g: &mut Game, m: usize) {
        let day = Sim::day(g.time);
        g.tale_begins(m, day);
        for _ in 0..200 {
            g.teller.hurry();
            g.teller_tick(0.05);
            if g.teller.on.is_some() {
                return;
            }
        }
        panic!("nobody came: {m}");
    }
    fn by(g: &mut Game) {
        let id = g.teller.on.as_ref().unwrap().ents[0];
        let i = g.alive(id).unwrap();
        (g.ents[0].x, g.ents[0].y) = (g.ents[i].x + 1.0, g.ents[i].y);
    }
    fn asks(g: &Game) -> Vec<String> {
        let id = g.teller.on.as_ref().unwrap().ents[0];
        let w = g.met_talk(id).unwrap();
        assert!(!w.0[0].is_empty());
        w.1.into_iter().map(|a| a.1).collect()
    }

    #[test]
    fn whoever_is_met_with_can_be_helped() {
        for (m, cmd) in [
            (HURT, "bind"),
            (HURT, "potion"),
            (HUNGRY, "bread"),
            (HUNGRY, "money"),
            (GIFT, "gift"),
            (OMEN, "omen"),
        ] {
            let mut g = game();
            g.pl.add(Item::new(item_idx("bread"), 5));
            g.pl.add(Item::new(item_idx("bandage"), 2));
            g.pl.add(Item::new(item_idx("healpotion"), 2));
            begin(&mut g, m);
            by(&mut g);
            let (stand, n) = (g.sim.economy.standing(TOWN), g.pl.pack.len());
            assert!(asks(&g).contains(&format!("met:{cmd}")), "{cmd}");
            g.ui_cmd(&format!("met:{cmd}"));
            assert!(g.teller.on.as_ref().unwrap().done, "{cmd}");
            assert!(asks(&g).is_empty());
            match m {
                GIFT => assert!(g.pl.pack.len() >= n),
                OMEN => assert_eq!(g.pl.gold, 890),
                _ => assert!(
                    (0..TOWNS).any(|t| g.sim.economy.standing(t) > 0.0) && stand == 0.0
                ),
            }
            // and they are gone when one has gone away
            let who = g.teller.on.as_ref().unwrap().ents.clone();
            wild(&mut g);
            g.ents[0].x += 60.0;
            g.teller.wait = 0.0;
            g.teller_tick(0.05);
            assert!(g.teller.on.is_none() && who.iter().all(|&id| g.alive(id).is_none()));
        }
    }

    #[test]
    fn robbers_are_paid_or_fought_and_a_merchant_is_saved() {
        let mut g = game();
        wild(&mut g);
        begin(&mut g, ROBBERS);
        by(&mut g);
        let want = g.robbers_want();
        g.ui_cmd("met:pay");
        assert_eq!(g.pl.gold, 900 - want);
        assert!(g.teller.on.as_ref().unwrap().done);
        let mut g = game();
        wild(&mut g);
        g.teller.price = true;
        begin(&mut g, ROBBERS);
        by(&mut g);
        g.ui_cmd("met:fight");
        let foes = g.teller.on.as_ref().unwrap().foes.clone();
        assert!(!foes.is_empty());
        g.despawn(&foes);
        g.teller.wait = 0.0;
        g.teller_tick(0.05);
        assert!(g.teller.on.is_none() && !g.teller.price && g.teller.due.is_none());

        let mut g = game();
        wild(&mut g);
        begin(&mut g, BESET);
        let foes = g.teller.on.as_ref().unwrap().foes.clone();
        assert!(!foes.is_empty());
        g.despawn(&foes);
        g.teller.wait = 0.0;
        g.teller_tick(0.05);
        assert!(g.pl.gold > 900 && g.teller.on.as_ref().unwrap().done);
    }

    #[test]
    fn a_tale_goes_up_and_down() {
        let mut g = game();
        for s in g.pl.skills.iter_mut() {
            *s = 900;
        }
        let mut seen = [0; 10];
        let (mut hard, mut easy) = ([0; 10], [0; 10]);
        for day in 0..400 {
            g.teller.strain = if day % 8 < 3 { 0.9 } else { 0.0 };
            let (may, own) = (g.tale_may(), g.tale_own());
            assert!(may.len() > 1 && g.tale_facts().iter().all(|s| s.len() < 160));
            let lot = g.rng.f();
            let m = crate::fates::draw(&may, &own, lot).unwrap();
            seen[m] += 1;
            [&mut hard, &mut easy][(g.teller.strain < 0.5) as usize][m] += 1;
            g.teller.last = [m, g.teller.last[0], g.teller.last[1]];
            g.teller.idle = if m == QUIET { g.teller.idle + 1 } else { 0 };
        }
        println!("{seen:?} hard {hard:?} easy {easy:?}");
        assert_eq!(hard[ROBBERS] + hard[RAID], 0);
        assert!(hard[GIFT] > 10 && easy[ROBBERS] > 5 && seen[BESET] > 20);
        assert!(hard[QUIET] * 5 > easy[QUIET] * 4, "after a hard day comes a rest");
    }

    #[test]
    fn it_is_settled_at_dawn_on_the_servers_word() {
        let mut g = game();
        assert!(g.fates_ask().is_none(), "not in the morning");
        g.time = DAY * 2.7;
        g.fates_tick(0.0);
        let q = g.fates_ask().unwrap();
        assert!(q.starts_with("{\"day\":3,") && q.contains("\"of\":\"tale\""), "{q}");
        assert!(g.fates_ask().is_none(), "once");
        assert!(g.fates_hear("3;0:omen=1") == 1);
        g.time = DAY * 3.01;
        g.fates_tick(0.0);
        assert_eq!(g.teller.last[0], OMEN);
        assert_eq!(g.teller.due, Some((OMEN, 4)));
        // and is kept
        let t = Game::teller_from(&g.teller_line());
        assert_eq!((t.due, t.last), (g.teller.due, g.teller.last));
        assert!(Game::teller_from("rubbish").due.is_none());
    }

    #[test]
    fn what_befalls_a_town_is_good_or_bad_as_it_was_meant() {
        for n in 0..crate::economy::REGIONS {
            for (good, k) in [(true, 0), (false, 0), (false, 7)] {
                let mut g = game();
                g.sim.economy.troubles.clear();
                let lot = (k as f32 / 8.0, 0.5);
                if g.sim.economy.befall(n, good, lot).is_some() {
                    let t = g.sim.economy.troubles[0];
                    assert_eq!(region_of(t.key.1), n);
                    assert_eq!(t.kind().help.is_none() && !t.kind().camp, good, "{}", t.kind().id);
                } else {
                    assert!(good, "{n}");
                }
            }
        }
    }
}
