//! **What there is to see in a street**: every so often some of the townsfolk do
//! something together, from its beginning to its end, whoever looks on.
//!
//! What it is follows from how the town does. Where bread is short they stand
//! for it; where there is a fever somebody is carried out; at war they are
//! drilled; two who have fallen out (`lives.rs`) have it out, two who are courting go
//! for a walk; and what the council has settled on is shouted for and shouted
//! down, and the louder side gains a little by it (`economy/polity.rs`).
//! Otherwise there is dancing, a goose at large, a hand in somebody's pocket.
//!
//! One of these is a list of steps (`Beat`), done one after another by its cast:
//! idle folk who are near, and a stranger or two who come for it and go. If one
//! of them has better things to do (a monster; the player, who greets them) it
//! is over. It is only where the player looks (`crow.rs`: or the crow), one at a
//! time, and nothing of it is saved but what came of it.
use super::*;
use crate::economy::council::MOVES;
use crate::economy::polity::{HOUSES, N_HOUSES, SHIELDS};
use crate::economy::{name, GRAIN};
use std::collections::VecDeque;

/// how far off the cast may be fetched from, and how far away it is let go
const FETCH: f32 = 17.0;
const LEFT: f32 = 30.0;
/// seconds between two of them: for one who walks by, and for one who watches
const PAUSE: (f32, f32) = (45.0, 70.0);
const SOON: (f32, f32) = (5.0, 9.0);
/// how many steps to one side people stand about
const RING: [(i32, i32); 8] = [
    (3, 0),
    (0, 3),
    (3, 2),
    (-2, 2),
    (2, 3),
    (2, -2),
    (-3, 0),
    (0, -3),
];
/// what the louder side in the square gains
const LOUD: f32 = 0.012;
const C_SAY: u32 = 0xe8e4d4ff;
const C_CRY: u32 = 0xf0d890ff;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Quarrel,
    Stroll,
    Speaker,
    Queue,
    Dance,
    Cutpurse,
    Goose,
    Burial,
    Doom,
    Beggar,
    Drunk,
    Drill,
}
use What::*;
pub const ALL: [(What, &str); 12] = [
    (Quarrel, "quarrel"),
    (Stroll, "stroll"),
    (Speaker, "speaker"),
    (Queue, "queue"),
    (Dance, "dance"),
    (Cutpurse, "cutpurse"),
    (Goose, "goose"),
    (Burial, "burial"),
    (Doom, "doom"),
    (Beggar, "beggar"),
    (Drunk, "drunk"),
    (Drill, "drill"),
];

/// One step. Whose it is goes by their place in the cast.
#[derive(Clone, Debug)]
enum Beat {
    /// set off for a place, so far from the middle of it
    To(usize, i32, i32),
    /// wait until all are where they were going, or so long
    Meet(f32),
    Say(usize, String),
    /// one of those who look on, without anybody waiting for it
    Cry(&'static [&'static str]),
    /// all look at one
    Look(usize),
    Wait(f32),
    Run(usize, bool),
    /// flat on their back
    Down(usize, f32),
    Petals(usize),
    Sound(u8, usize),
    /// what is to be said of it from now on
    Now(String),
    /// one who only came for this is gone
    Gone(usize),
    /// what came of it: a house is the stronger; a pair is reconciled, or closer
    Louder(usize, usize),
    Mended(u32),
    Closer(u32),
}
use Beat::*;

pub struct Doing {
    pub what: What,
    /// what it is called, and how it stands
    pub title: String,
    pub now: String,
    pub cast: Vec<u32>,
    /// those of them who came for it, and go again
    came: Vec<u32>,
    pub at: (i32, i32),
    beats: VecDeque<Beat>,
    t: f32,
    /// it is over when all have got to where they go
    meet: bool,
}
#[derive(Default)]
pub struct Doings {
    pub on: Option<Doing>,
    next: f32,
    /// what there was lately
    had: VecDeque<What>,
    /// how many there have been
    pub count: u32,
}

fn s(x: &str) -> String {
    x.to_string()
}

impl Game {
    /// Is this one busy with it?
    pub(super) fn in_doing(&self, id: u32) -> bool {
        (self.doings.on.as_ref()).is_some_and(|d| d.cast.contains(&id))
    }
    pub(super) fn doings_tick(&mut self, dt: f32) {
        if let Some(d) = self.doings.on.take() {
            self.doing_goes(d, dt);
            return;
        }
        self.doings.next -= dt;
        if self.doings.next > 0.0 {
            return;
        }
        self.doings.next = 3.0;
        if self.in_scene()
            || self.sleep.is_some()
            || self.pl.ghost
            || self.studio.on
            || self.pl.sailing
            || self.streets_busy()
            || self.foes_near()
        {
            return;
        }
        if let Some(t) = self.trade_town() {
            if let Some(what) = self.doing_pick(t) {
                self.doing_begin(what);
            }
        }
    }
    /// How likely each is, in a town that is as it is.
    fn doing_odds(&self, t: usize) -> [f32; ALL.len()] {
        let e = &self.sim.economy;
        let h = self.clock_hour();
        let day = (6.5..19.5).contains(&h);
        let short = e.towns[t].short[GRAIN];
        let (ill, war) = (e.ill(t), e.war_of(t).is_some());
        let glad = ill <= 0.0 && !war && short < 0.05;
        let (w, much) = self.weather();
        let foul = !matches!(w, sky::Weather::Clear | sky::Weather::Snow) && much > 0.5;
        let on = |b: bool, v: f32| if b { v } else { 0.0 };
        let (fallen, court) = self.ties_near(FETCH);
        ALL.map(|(k, _)| {
            let v = match k {
                Quarrel => 0.35 + on(fallen.is_some(), 1.4) + 2.0 * short,
                Stroll => on(court.is_some() && !foul, 1.6),
                Speaker => on(day && !foul, 0.9),
                Queue => on(day, (12.0 * short).min(2.5)),
                Dance => on(glad && !foul && h > 10.0, 0.6) + on(glad && h > 17.0, 0.7),
                Cutpurse => 0.5 + on(e.wealth(t) < 0.6, 0.5),
                Goose => on(day, 0.7),
                Burial => on(day, 0.08) + on(day && ill > 0.0, 1.2 + 3.0 * ill) + on(war && day, 0.8),
                Doom => 0.2 + on(self.blood_moon_day() || ill > 0.0 || war, 0.8),
                Beggar => on(day, 0.45) + on(day && e.wealth(t) < 0.6, 0.6),
                Drunk => on(!(5.0..18.5).contains(&h), 1.6),
                Drill => on(day && war, 1.8) + on(day && e.polity.halls[t].rules == SHIELDS, 0.5),
            };
            // (not the same again so soon)
            match self.doings.had.iter().rev().position(|&x| x == k) {
                Some(n) => v * [0.0, 0.05, 0.2, 0.5][n.min(3)],
                None => v,
            }
        })
    }
    fn doing_pick(&mut self, t: usize) -> Option<What> {
        let odds = self.doing_odds(t);
        let mut left = self.rng.f() * odds.iter().sum::<f32>();
        ALL.iter().zip(odds).find_map(|(k, v)| {
            left -= v;
            (v > 0.0 && left <= 0.0).then_some(k.0)
        })
    }
    /// Open ground a little way from the player, where all can be seen.
    fn stage(&mut self) -> Option<(i32, i32)> {
        let (px, py) = self.ents[0].tile();
        // (one who watches from the air looks where it is; one who walks by
        // comes upon it)
        let r0 = if self.crow.is_some() { 2.0 } else { 4.0 };
        for n in 0..50 {
            let a = self.rng.f() * std::f32::consts::TAU;
            let r = r0 + self.rng.f() * 7.0;
            let (x, y) = (px + (a.cos() * r) as i32, py + (a.sin() * r) as i32);
            if !inb(x - 4, y - 4) || !inb(x + 4, y + 4) {
                continue;
            }
            let m = &self.map;
            let lv = m.level(x, y);
            let open = |x: i32, y: i32| {
                m.passable(x, y) && m.level(x, y) == lv && m.building_at(x, y).is_none()
            };
            let room = (-2..=2)
                .flat_map(|b| (-2..=2).map(move |a| (x + a, y + b)))
                .filter(|&(x, y)| open(x, y))
                .count();
            if room >= 20
                && open(x, y)
                && m.reach[idx(x, y)]
                && m.obj(x, y) == 0
                && (n > 34 || self.in_view((x, y)))
            {
                return Some((x, y));
            }
        }
        None
    }
    fn can_play(&self, i: usize) -> bool {
        let e = &self.ents[i];
        matches!(e.k, EK::Npc(V_FOLK | V_VILLAGER | V_ELF | V_GUARD))
            && e.fl == 0
            && self.at_large(i)
            && self.info(i).is_none_or(|f| f.name.is_empty())
            && !self.frightened(e.id)
            && !self.is_child(e.id)
            && !self.occupied_in_street(e.id)
            && !self.weds(e.id)
            && !self.throne_holds(e.id)
            && !self.moss.ents.contains(&e.id)
            && self.win != Win::Ctx(e.id)
            && (self.map.building_at(e.tile().0, e.tile().1).is_none() || !self.off_street(e.id))
    }
    /// Whoever could come to `at`, the nearest first; guards apart.
    fn players(&self, at: (i32, i32), guards: bool) -> Vec<usize> {
        let mut v: Vec<(f32, usize)> = (1..self.ents.len())
            .map(|i| (self.ents[i].dist(at.0 as f32, at.1 as f32), i))
            .filter(|&(d, i)| {
                d < FETCH && matches!(self.ents[i].k, EK::Npc(V_GUARD)) == guards && self.can_play(i)
            })
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().map(|p| p.1).collect()
    }
    fn called(&self, i: usize) -> String {
        let n = &self.ents[i].name;
        n.split(" the ").next().unwrap_or(n).to_string()
    }
    /// Somebody who comes for this alone.
    fn comes(&mut self, called: &str, at: (i32, i32), guard: bool) -> usize {
        let from = (0..12)
            .find_map(|k| {
                let (dx, dy) = RING[k % 8];
                let m = [3, 2][k / 8 % 2];
                self.map.nearest_open(at.0 + dx * m, at.1 + dy * m, 2)
            })
            .unwrap_or(at);
        let id = self.add_soul(called, from);
        let i = self.find(id).unwrap();
        if guard {
            self.ents[i].k = EK::Npc(V_GUARD);
        }
        i
    }

    /// Have one of them begin near the player. False if there is no room for it,
    /// or nobody to do it.
    pub(super) fn doing_begin(&mut self, what: What) -> bool {
        let Some(t) = self.trade_town() else {
            return false;
        };
        let Some(at) = self.stage() else {
            return false;
        };
        // (whoever goes by a name that has been called already looks on)
        let mut folk = self.players(at, false);
        let mut had: Vec<String> = vec![];
        folk.sort_by_key(|&i| {
            let n = self.called(i);
            let again = had.contains(&n);
            had.push(n);
            again
        });
        let least = match what {
            Doom | Goose | Beggar | Drunk => 1,
            Queue | Dance | Burial | Drill | Speaker => 3,
            _ => 2,
        };
        if folk.len() < least {
            return false;
        }
        let mut came: Vec<u32> = vec![];
        let made = self.doing_made(what, t, at, &folk, &mut came);
        let Some((title, now, mut cast, beats)) = made else {
            self.despawn(&came);
            return false;
        };
        // and those who stop to look
        let n = cast.len();
        let busy = matches!(what, Stroll | Dance | Goose);
        for (k, &i) in (folk.iter())
            .filter(|&&i| !cast.contains(&i))
            .take(if busy { 2 } else { 5 })
            .collect::<Vec<_>>()
            .into_iter()
            .enumerate()
        {
            cast.push(i);
            let (dx, dy) = RING[k + (n % 2)];
            self.sent(i, (at.0 + dx, at.1 + dy));
        }
        self.doings.had.push_back(what);
        if self.doings.had.len() > 4 {
            self.doings.had.pop_front();
        }
        self.doings.count += 1;
        self.doings.on = Some(Doing {
            what,
            title,
            now,
            cast: cast.into_iter().map(|i| self.ents[i].id).collect(),
            came,
            at,
            beats: beats.into(),
            t: 0.0,
            meet: false,
        });
        true
    }
    fn sent(&mut self, i: usize, at: (i32, i32)) {
        let Some(to) = self.map.nearest_open(at.0, at.1, 2) else {
            return;
        };
        let (x, y) = self.ents[i].tile();
        let w = self.walker(i);
        self.ents[i].path = (self.map.find_path_as(x, y, to.0, to.1, 0, w)).unwrap_or_default();
    }
    fn doing_over(&mut self, d: Doing) {
        for &id in &d.cast {
            if let Some(i) = self.find(id) {
                self.ents[i].running = false;
                self.ents[i].ai_t = 0.4 + self.rng.f() * 3.0;
            }
        }
        if matches!(self.win, Win::Ctx(id) if d.came.contains(&id)) {
            self.win = Win::None;
            self.touch_ui();
        }
        self.despawn(&d.came);
        let (a, b) = if self.crow.is_some() { SOON } else { PAUSE };
        self.doings.next = a + self.rng.f() * b;
    }
    /// Let go of whatever is on, at once.
    pub(super) fn doing_stop(&mut self) {
        if let Some(d) = self.doings.on.take() {
            self.doing_over(d);
        }
        self.doings.next = 1.5;
    }
    fn doing_goes(&mut self, mut d: Doing, dt: f32) {
        let lead = d.beats.is_empty();
        let who: Vec<Option<usize>> = d.cast.iter().map(|&id| self.find(id)).collect();
        let away = self.ents[0].dist(d.at.0 as f32, d.at.1 as f32) > LEFT;
        let broken = away
            || self.in_scene()
            || (d.cast.iter()).any(|&id| self.frightened(id) || self.win == Win::Ctx(id))
            || who.iter().flatten().any(|&i| self.ents[i].dead);
        if broken || (lead && d.t <= 0.0) {
            self.doing_over(d);
            return;
        }
        d.t -= dt;
        if d.meet {
            let there = who.iter().flatten().all(|&i| self.ents[i].path.is_empty());
            if !there && d.t > 0.0 {
                self.doings.on = Some(d);
                return;
            }
            d.meet = false;
            d.t = 0.0;
        }
        while d.t <= 0.0 {
            let Some(b) = d.beats.pop_front() else {
                // (they stand a moment longer)
                if !lead {
                    d.t = 1.2;
                }
                break;
            };
            self.beat_goes(&mut d, b);
            if d.meet {
                break;
            }
        }
        self.doings.on = Some(d);
    }
    fn beat_goes(&mut self, d: &mut Doing, b: Beat) {
        let who = |g: &Game, k: usize| d.cast.get(k).and_then(|&id| g.find(id));
        match b {
            To(k, dx, dy) => {
                if let Some(i) = who(self, k) {
                    self.sent(i, (d.at.0 + dx, d.at.1 + dy));
                }
            }
            Meet(t) => (d.meet, d.t) = (true, t),
            Wait(t) => d.t = t,
            Say(k, line) => {
                if let Some(i) = who(self, k) {
                    // (one at a time)
                    for &id in &d.cast {
                        if let Some(j) = self.find(id) {
                            self.ents[j].say.t = 0.0;
                        }
                    }
                    self.ents[i].talk(&line, C_SAY);
                    d.t = (self.ents[i].say.t - 0.7).min(5.0);
                }
            }
            Cry(lines) => {
                let near: Vec<usize> = (d.cast.iter().skip(1).rev().take(5))
                    .filter_map(|&id| self.find(id))
                    .filter(|&i| self.ents[i].say.t <= 0.0)
                    .filter(|&i| matches!(self.ents[i].k, EK::Npc(_)))
                    .collect();
                if !near.is_empty() {
                    let (i, l) = (*self.rng.pick(&near), *self.rng.pick(lines));
                    self.ents[i].talk(l, C_CRY);
                    self.ents[i].say.t = 2.4;
                    d.t = 1.5;
                }
            }
            Look(k) => {
                if let Some(i) = who(self, k) {
                    let (x, y) = (self.ents[i].x, self.ents[i].y);
                    for &id in &d.cast {
                        if let Some(j) = self.find(id).filter(|&j| j != i) {
                            if self.ents[j].path.is_empty() {
                                self.face_to(j, x, y);
                            }
                        }
                    }
                }
            }
            Run(k, on) => {
                if let Some(i) = who(self, k) {
                    self.ents[i].running = on;
                }
            }
            Down(k, t) => {
                if let Some(i) = who(self, k) {
                    self.ents[i].path.clear();
                    self.ents[i].down_t = t;
                    self.sfx_at(sfx::S_THUD, i);
                }
            }
            Petals(k) => {
                if let Some(i) = who(self, k) {
                    self.spell_fx(FX_PETALS, i, i, 0, false);
                }
            }
            Sound(n, k) => {
                if let Some(i) = who(self, k) {
                    self.sfx_at(n, i);
                }
            }
            Now(line) => d.now = line,
            Gone(k) => {
                if let Some(&id) = d.cast.get(k).filter(|id| d.came.contains(id)) {
                    self.despawn(&[id]);
                }
            }
            Louder(t, h) => {
                self.sim.economy.louder(t, h, LOUD);
            }
            Mended(id) => self.bond_mends(id),
            Closer(id) => self.bond_closer(id),
        }
    }

    // ------------------------------------------------- what each of them is

    /// The title, how it begins, who (by their places among all), and the steps.
    #[allow(clippy::type_complexity)]
    fn doing_made(
        &mut self,
        what: What,
        t: usize,
        at: (i32, i32),
        folk: &[usize],
        came: &mut Vec<u32>,
    ) -> Option<(String, String, Vec<usize>, Vec<Beat>)> {
        let n = self.rng.range(0, 2) as usize;
        let town = name(t);
        let (a, b) = (folk[0], *folk.get(1).unwrap_or(&folk[0]));
        let (na, nb) = (self.called(a), self.called(b));
        Some(match what {
            Quarrel => {
                let bond = self.ties_near(FETCH).0;
                let (a, b, id) = bond.unwrap_or((a, b, 0));
                let (na, nb) = (self.called(a), self.called(b));
                let short = self.sim.economy.towns[t].short[GRAIN] > 0.05;
                let mut v = vec![To(0, 0, 0), To(1, 1, 0), Meet(8.0), Look(0), Look(1)];
                let words: [&str; 5] = if short {
                    ["That was MY loaf.", "It had no name on it.", "It had my TEETH in it!", "Then it is a used loaf, and I had it cheap.", "THIEF!"]
                } else {
                    [
                        ["Say that again.", "I said NOTHING.", "Thou didst say it with thy face!", "It is the only one I have!", "I can see that!"],
                        ["Thou owest me four coppers.", "Three.", "FOUR. There was the nail.", "I gave thee back the nail!", "It was BENT!"],
                        ["Thy dog has been in my kitchen.", "I have no dog.", "Then WHAT was it?", "...How large?", "Do not change the SUBJECT!"],
                    ][n]
                };
                for (k, w) in words.iter().enumerate() {
                    v.push(Say(k % 2, s(w)));
                    if k == 2 {
                        v.push(Cry(&["Hit him!", "Oh, let them.", "Two coppers on the short one!", "Not in front of the hens!"]));
                    }
                }
                v.push(Now(s("It has come to pushing.")));
                v.extend([Sound(sfx::S_HIT, 1), Down(1, 2.2), Cry(&["OOOH.", "That will be blue tomorrow.", "Somebody fetch somebody!"]), Wait(2.0)]);
                if id != 0 && self.rng.chance(0.4) {
                    v.extend([
                        Say(0, s("...Art thou hurt?")),
                        Say(1, s("Only where I sit.")),
                        Say(0, s("Give me thy hand. Thou old goat.")),
                        Now(format!("{na} and {nb} have made it up. The others are a little disappointed.")),
                        Mended(id),
                        Say(1, s("It was a good push, though.")),
                    ]);
                } else {
                    v.extend([
                        Say(1, s("I shall tell my BROTHER!")),
                        To(1, -7, 5),
                        Say(0, s("Tell him! I owe HIM four as well!")),
                        Now(format!("{nb} has gone home. {na} looks as if winning were less than was promised.")),
                        Wait(1.5),
                    ]);
                }
                (format!("{na} and {nb} have words"), s("It has been coming for days. People are putting down their buckets."), vec![a, b], v)
            }
            Stroll => {
                let (a, b, id) = self.ties_near(FETCH).1?;
                let (na, nb) = (self.called(a), self.called(b));
                let talk: [&str; 4] = [
                    ["Is that a new collar?", "This? No. Yes.", "It is on backwards.", "It is how they wear it. Somewhere."],
                    ["What art thou thinking of?", "Nothing.", "I was thinking of nothing too.", "THE SAME nothing?"],
                    ["My mother asks who thou art.", "What didst thou say?", "That I do not know yet.", "Tell me when thou dost."],
                ][n];
                let mut v = vec![To(0, 0, 0), To(1, 1, 0), Meet(8.0), Look(0), Say(0, s("Oh! Thou here?")), Say(1, s("I live here. So dost thou."))];
                for (k, (x, y)) in [(3, 2), (0, 4), (-3, 1), (0, 0)].into_iter().enumerate() {
                    v.extend([To(0, x, y), To(1, x + 1, y), Meet(5.0), Look(1), Say(k % 2, s(talk[k]))]);
                }
                v.extend([Petals(1), Now(s("They have been round the same well four times. Neither has noticed the well.")), Closer(id), Wait(2.5)]);
                (format!("{na} and {nb} are out walking"), s("They have met by chance, as they did yesterday, and the day before."), vec![a, b], v)
            }
            Speaker => {
                let hall = &self.sim.economy.polity.halls[t];
                let rules = hall.rules;
                let part = hall.part;
                let against = (0..N_HOUSES)
                    .filter(|&h| h != rules)
                    .max_by(|&x, &y| part[x].total_cmp(&part[y]))?;
                let (us, them) = (HOUSES[rules].name, HOUSES[against].name);
                let on = self.sim.economy.council(t);
                let done = if on == 0 {
                    s("The council has settled on doing nothing, and it is being done WELL!")
                } else {
                    format!("Neighbours! Your council {}!", MOVES[on].name)
                };
                let wins = self.rng.f() < 0.5 + 0.5 * (part[rules] - part[against]);
                let mut v = vec![
                    To(0, 0, 0),
                    To(1, 2, 1),
                    Meet(9.0),
                    Look(0),
                    Say(0, done),
                    Cry(&["Hear, hear!", "What did he say?", "Louder!", "Shorter!"]),
                    Say(1, s(["And who PAYS for it?", "My cousin says that it is a swindle!", "Thou saidst that LAST year!"][n])),
                    Say(0, format!("That is what {them} would have you think!")),
                    Say(1, format!("{} want {}. What do YOU want?", cap(them), HOUSES[against].creed)),
                    Cry(&["Bread!", "He has a point.", "He has a cold.", "Let him finish! Then throw it!"]),
                    Now(s("Somebody has gone to fetch an egg.")),
                ];
                if wins {
                    v.extend([
                        Say(0, format!("{}! And {}!", cap(us), HOUSES[rules].creed)),
                        Cry(&["Hurrah!", "Hurrah! What for?", "Well said! I think!"]),
                        Cry(&["Hurrah!", "And no more speeches!"]),
                        Now(format!("They have shouted for {us}. It will be remembered at the council.")),
                        Say(1, s("I was not finished...")),
                        Louder(t, rules),
                        To(1, 7, 5),
                    ]);
                } else {
                    v.extend([
                        Sound(sfx::S_SPLASH, 0),
                        Down(0, 1.8),
                        Cry(&["Got him!", "A good egg, that. It was.", "Boo!"]),
                        Now(format!("He is off the barrel, and {them} have the square. It will be remembered at the council.")),
                        Say(1, format!("Neighbours! What {us} have forgotten to tell you...")),
                        Louder(t, against),
                        Say(0, s("Whose egg WAS that?")),
                        To(0, -7, 5),
                    ]);
                }
                v.push(Wait(1.6));
                (format!("A speech, for {us}"), format!("{na} has got up on a barrel. {nb} has come to listen, and has not come to agree."), vec![a, b], v)
            }
            Queue => {
                let c = folk[2];
                let days = self.sim.economy.bread_days(t).max(0.0);
                let baker = self.comes("a baker", at, false);
                came.push(self.ents[baker].id);
                let mut cast = vec![baker, a, b, c];
                cast.extend(folk.iter().skip(3).take(2));
                let mut v = vec![To(0, 0, 0)];
                for k in 1..cast.len() {
                    v.push(To(k, k as i32, 0));
                }
                v.extend([
                    Meet(10.0),
                    Look(0),
                    Say(0, s("One each. ONE. I can count, and I know your faces.")),
                    Say(1, s("I have five at home.")),
                    Say(0, s("Thou hadst four yesterday.")),
                    Say(1, s("It was a long night.")),
                    To(1, -4, 3),
                    To(2, 1, 0),
                    To(3, 2, 0),
                    Meet(3.0),
                    Say(2, s("Is that a loaf, or is it what is left of one?")),
                    Say(0, s("It is what is left of the flour. The rest is sawdust. It is GOOD sawdust.")),
                    To(2, -5, 1),
                    To(3, 1, 0),
                    Meet(3.0),
                    Say(0, s("That is all. That was the last one.")),
                    Now(s("The last loaf went to the one before.")),
                    Wait(1.4),
                    Say(3, s("I have been standing here since it was dark.")),
                    Say(0, s("I know. I saw thee. ...Here. It is my own. Do not tell the others.")),
                    Cry(&["I SAW that.", "Come again tomorrow, he says.", "Tomorrow!"]),
                    Wait(1.2),
                ]);
                (format!("The line for bread, in {town}"), format!("There is bread here for {} days, if nobody is very hungry.", days.ceil() as i32), cast, v)
            }
            Dance => {
                let c = folk[2];
                let fiddler = self.comes("a fiddler", at, false);
                came.push(self.ents[fiddler].id);
                let ring = [(2, 0), (0, 2), (-2, 0), (0, -2)];
                let mut cast = vec![fiddler, a, b, c];
                cast.extend(folk.get(3));
                let m = cast.len() - 1;
                let mut v = vec![To(0, 0, 0)];
                for k in 0..m {
                    v.push(To(k + 1, ring[k].0, ring[k].1));
                }
                v.extend([Meet(9.0), Look(0), Say(0, s(["This one is called The Widow's Goat!", "Everybody knows this one! If not, it is short!", "One, and two, and mind the well!"][n]))]);
                for turn in 1..=7 {
                    v.push(Sound(sfx::S_LUTE, 0));
                    for k in 0..m {
                        let p = ring[(k + turn) % 4];
                        v.push(Run(k + 1, turn > 3));
                        v.push(To(k + 1, p.0, p.1));
                    }
                    v.push(Meet(2.0));
                    if turn == 3 {
                        v.extend([Now(s("It goes faster now. It always does.")), Cry(&["Hey!", "Faster!", "My shoe!", "Hup!"])]);
                    }
                    if turn == 5 {
                        v.push(Cry(&["Hey!", "Whose foot is that?", "I cannot stop!"]));
                    }
                }
                v.extend([Petals(0), Down(2, 1.6), Say(1, s("Again!")), Say(2, s("Not again.")), Now(s("They have danced till one of them sat down. It is considered a success.")), Wait(1.5)]);
                (format!("Dancing, in {town}"), s("Somebody has a fiddle, and nobody has had the heart to stop him."), cast, v)
            }
            Cutpurse => {
                let thief = self.comes("somebody in a hurry", at, false);
                came.push(self.ents[thief].id);
                let guard = match self.players(at, true).first() {
                    Some(&g) => g,
                    None => {
                        let g = self.comes("a guard", at, true);
                        came.push(self.ents[g].id);
                        g
                    }
                };
                let caught = self.rng.chance(0.6);
                let mut v = vec![
                    To(1, 0, 0),
                    To(2, -5, -2),
                    To(0, 1, 0),
                    Meet(8.0),
                    Say(0, s("I beg thy pardon. So clumsy of me.")),
                    Say(1, s("Not at all.")),
                    Run(0, true),
                    To(0, 5, 4),
                    Wait(0.9),
                    Sound(sfx::S_SHOUT, 1),
                    Say(1, s("My PURSE! Stop him! THIEF!")),
                    Now(s("He is off, and the guard is after him.")),
                    Run(2, true),
                    To(0, -4, 5),
                    To(2, 2, 4),
                    Cry(&["That way!", "Which way?", "Not me! HIM!"]),
                    Meet(2.6),
                    To(0, -5, -3),
                    To(2, -4, 1),
                    Meet(2.6),
                ];
                if caught {
                    v.extend([
                        To(0, 0, -3),
                        To(2, 0, -2),
                        Meet(3.0),
                        Down(0, 5.0),
                        Look(0),
                        Say(2, s("There. Lie still. It is better for the coat.")),
                        Say(1, s("There were eleven in it!")),
                        Say(2, s("There are nine.")),
                        Say(1, s("...There were nine in it.")),
                        Now(s("He is caught, and the purse is back; and so is most of what was in it.")),
                        Wait(1.5),
                    ]);
                } else {
                    v.extend([
                        To(0, 9, -7),
                        To(2, 3, -3),
                        Meet(4.0),
                        Gone(0),
                        Say(2, s("He went... over the... give me a moment...")),
                        Say(1, s("I pay a TAX for thee!")),
                        Say(2, s("Not for the running.")),
                        Now(s("He got away. The guard is sitting down.")),
                        Wait(1.5),
                    ]);
                }
                (s("A hand in a pocket"), format!("{na} is standing quite still, and has a purse. Somebody has noticed both."), vec![thief, a, guard], v)
            }
            Goose => {
                let from = self.map.nearest_open(at.0 - 1, at.1, 2)?;
                let id = self.add_mon("hen", from, 0);
                came.push(id);
                let g = self.find(id)?;
                self.ents[g].name = s("a goose");
                self.ents[g].size = 100;
                let mut v = vec![To(1, 0, 0), Meet(7.0), Look(0), Say(1, s("Come here. Nice goose. Come here, thou DEVIL.")), Now(s("It has heard the word 'supper' before."))];
                for (k, (x, y)) in [(4, 2), (1, 5), (-4, 2), (-2, -4), (4, -2)].into_iter().enumerate() {
                    v.extend([Run(0, true), Run(1, true), To(0, x, y), Wait(0.5), To(1, x - 1, y), Meet(2.8)]);
                    if k == 1 {
                        v.push(Cry(&["Head it off!", "My money is on the goose.", "Left! No! HER left!"]));
                    }
                    if k == 3 {
                        v.extend([Down(1, 1.4), Cry(&["He is down!", "The goose! The goose!"]), Wait(1.0)]);
                    }
                }
                if self.rng.chance(0.4) {
                    v.extend([To(1, 4, -2), Meet(2.0), Say(1, s("HA! Got thee! ...It bites! IT BITES!")), Now(format!("{na} has the goose. Or it is the other way about."))]);
                } else {
                    v.extend([Run(0, true), To(0, 9, -7), Say(1, s("Go, then! GO! See if I care! ...Come back!")), Now(s("The goose has left town. It did not look round."))]);
                }
                v.push(Wait(1.6));
                (s("A goose at large"), format!("{na} has left a gate open."), vec![g, a], v)
            }
            Burial => {
                let c = folk[2];
                let ill = self.sim.economy.ill(t) > 0.0;
                let foe = self.sim.economy.war_of(t).map(|w| name(w.foe(t)));
                let priest = self.comes("a gravedigger", at, false);
                came.push(self.ents[priest].id);
                let dead = *self.rng.pick(&["Old Wat", "Maud's youngest", "The tinker", "Hob, who had the ferry", "The miller's widow"]);
                let of = match &foe {
                    Some(f) if !ill => format!("before {f}, of a Tuesday"),
                    _ if ill => s("of the fever, in two days"),
                    _ => s("of being eighty-one"),
                };
                let mut cast = vec![priest, a, b, c];
                cast.extend(folk.get(3));
                let mut v = vec![];
                for k in 0..cast.len() {
                    v.push(To(k, -4 - k as i32, 0));
                }
                v.extend([Meet(10.0), Sound(sfx::S_BELL, 0)]);
                for x in [-1, 2] {
                    for k in 0..cast.len() {
                        v.push(To(k, x - k as i32, 0));
                    }
                    v.extend([Meet(6.0), Sound(sfx::S_BELL, 0), Wait(0.8)]);
                }
                v.extend([
                    Look(0),
                    Say(0, format!("{dead}. Went {of}.")),
                    Wait(1.0),
                    Say(1, s(["He still has my ladder.", "I was going to say something to him. I was going to say it today.", "There was more to come. There was always more to come, with that one."][n])),
                    Say(2, s("The ground is hard.")),
                    Say(0, s("It gets used to it.")),
                    Now(s("They stand a while. Then somebody remembers that there are hens to feed.")),
                    Wait(2.0),
                ]);
                (s("Somebody is carried out"), format!("{dead}, {of}. There are {} to follow, and one bell.", cast.len() - 1), cast, v)
            }
            Doom => {
                let p = self.comes("a man in a sack", at, false);
                came.push(self.ents[p].id);
                let e = &self.sim.economy;
                let sign = if self.blood_moon_day() {
                    s("The moon will come up RED tonight! I have seen the inside of it!")
                } else if e.ill(t) > 0.0 {
                    s("They cough! And who sent the cough? THINK!")
                } else if let Some(w) = e.war_of(t) {
                    format!("They come from {}! I have counted their boots!", name(w.foe(t)))
                } else {
                    s(["It is written! I cannot read; but it is WRITTEN!", "The hens lay on the wrong side! I have looked!", "The Shadow has a longer arm than ye have roofs!"][n])
                };
                let v = vec![
                    To(0, 0, 0),
                    To(1, 2, 1),
                    Meet(8.0),
                    Look(0),
                    Sound(sfx::S_BELL, 0),
                    Say(0, s("REPENT!")),
                    Say(1, s("Of which?")),
                    Say(0, sign),
                    Cry(&["When, exactly?", "Will there still be market?", "He said that at midsummer."]),
                    Say(0, s("THURSDAY!")),
                    Say(1, s("I have washing out on Thursday.")),
                    Now(s("The end is on Thursday. People are asking whether it will be in the morning.")),
                    Say(0, s("...Hath anybody a crust?")),
                    Say(1, s("Here. Sit down. Tell me about the hens.")),
                    Wait(1.5),
                ];
                (s("The end is near"), format!("A man in a sack has come to {town}, to tell them so."), vec![p, a], v)
            }
            Beggar => {
                let p = self.comes("a beggar", at, false);
                came.push(self.ents[p].id);
                let kind = self.rng.chance(0.65);
                let mut v = vec![To(0, 0, 0), Meet(6.0), Say(0, s(["A copper, for one who was at the Ford.", "A copper? I had a shop once. I had two.", "Alms! Or a kind word! Alms are better!"][n])), To(1, 1, 0), Meet(8.0), Look(0), Say(1, s("What didst thou do with the last one?")), Say(0, s("I ate it. It was a turnip, by then."))];
                if kind {
                    v.extend([Sound(sfx::S_COIN, 1), Say(1, s("Here. Do not say that it was me.")), Say(0, format!("IT WAS {}! EVERYBODY! A SAINT!", na.to_uppercase())), Say(1, s("...I said.")), Now(format!("{na} is a saint now, and cannot go anywhere without paying for it.")), Cry(&["A saint? THAT one?", "He owes me money!", "Bless us!"])]);
                } else {
                    v.extend([Say(1, s("Then thou hast eaten today. I have not.")), Wait(1.0), Say(0, s("...Here. Take half.")), Now(format!("The beggar has given {na} half a turnip. Neither knows where to look.")), Say(1, s("I will bring it back."))]);
                }
                v.push(Wait(1.6));
                (s("A copper, if thou hast one"), format!("Somebody is sitting where people have to step over him. Here comes {na}."), vec![p, a], v)
            }
            Drunk => {
                let mut cast = vec![a];
                cast.extend((folk.len() > 1).then_some(b));
                let mut v = vec![Say(0, s(["Oh, the MILLER had a DAUGHTER...", "I love this town. I love this WALL.", "Who put the street here?"][n]))];
                for (x, y) in [(3, 1), (0, 3), (3, 4)] {
                    v.extend([To(0, x - 1, y - 2), Meet(4.0), Wait(0.5)]);
                }
                v.extend([Down(0, 4.5), Wait(1.0), Say(0, s("I am not lying down. It is the ground that has got up."))]);
                if cast.len() > 1 {
                    v.extend([To(1, 2, 1), Meet(8.0), Look(0), Say(1, s("Come. Thy bed is that way.")), Say(0, s("Is it far?")), Say(1, s("It is thy own door thou art leaning on.")), Now(format!("{nb} is seeing {na} home. It is eleven steps."))]);
                } else {
                    v.push(Now(format!("{na} has made peace with the ground.")));
                }
                v.push(Wait(1.8));
                (format!("{na} is on the way home"), s("It is a matter of finding the right street, and of its keeping still."), cast, v)
            }
            Drill => {
                let c = folk[2];
                let sergeant = match self.players(at, true).first() {
                    Some(&g) => g,
                    None => {
                        let g = self.comes("a sergeant", at, true);
                        came.push(self.ents[g].id);
                        g
                    }
                };
                let foe = self.sim.economy.war_of(t).map_or(s("somebody"), |w| name(w.foe(t)));
                let nc = self.called(c);
                let mut v = vec![To(0, 0, 0)];
                let row = |v: &mut Vec<Beat>, x: i32, y: i32| (0..3).for_each(|k| v.push(To(k + 1, x + k as i32 - 1, y)));
                row(&mut v, 0, 2);
                v.extend([Meet(10.0), Look(0), Say(0, s("A line! That is a LINE, not a hedge!")), Sound(sfx::S_DRUM, 0), Say(0, s("Forward!"))]);
                row(&mut v, 0, 4);
                v.extend([Meet(4.0), Sound(sfx::S_DRUM, 0), Say(0, s("To the LEFT!"))]);
                v.extend([To(1, -4, 4), To(2, 3, 4), To(3, -2, 4), Meet(3.5), Look(0), Say(0, s("Thy OTHER left, neighbour.")), Cry(&["It is the shield side!", "What if we are standing the other way?", "I am a baker."]), Say(1, s("When do we get the swords?")), Say(0, format!("When {foe} has dropped some.")), Sound(sfx::S_DRUM, 0), Say(0, s("And FALL IN!"))]);
                v.extend([Down(3, 2.0), Say(3, s("I fell IN.")), Now(format!("{nc} has fallen. It is the first loss of the day.")), Wait(1.6)]);
                (format!("They are learning to be soldiers, in {town}"), format!("They have broomsticks. {} has been told to be afraid.", cap(&foe)), vec![sergeant, a, b, c], v)
            }
        })
    }

    pub(super) fn doings_console(&mut self, a: &[&str]) -> String {
        if let Some(k) = a.first() {
            let Some(what) = ALL.iter().find(|x| x.1 == *k) else {
                return format!("one of: {}", ALL.map(|x| x.1).join(" "));
            };
            self.doing_stop();
            for _ in 0..12 {
                if self.doing_begin(what.0) {
                    let d = self.doings.on.as_ref().unwrap();
                    return format!("{}: {} (at {} {})", d.title, d.now, d.at.0, d.at.1);
                }
            }
            return "there is no room for it here, or nobody to do it".into();
        }
        match &self.doings.on {
            Some(d) => format!("{}: {}", d.title, d.now),
            None => format!("nothing now; {} so far", self.doings.count),
        }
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
    use crate::economy::{there, TOWN, TOWNS};

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Look", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        for s in g.spawners.iter_mut() {
            s.t = 1e9;
        }
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        let (x, y) = g.map.city_mid(TOWN);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.time = crate::sim::DAY * 2.2;
        g.update(0.05);
        g
    }

    #[test]
    fn each_is_played_to_its_end_and_leaves_nobody_behind() {
        let mut g = game();
        g.lives_look();
        for (what, id) in ALL {
            // (all of them in good heart, and back where they belong)
            g.doing_stop();
            let mut n = 0;
            while !g.doing_begin(what) {
                g.doings.next = 1e9;
                g.update(0.05);
                n += 1;
                if what == Stroll && n == 40 {
                    break;
                }
                assert!(n < 400, "{id}: nobody to do it");
            }
            let Some(d) = &g.doings.on else { continue };
            let (came, cast) = (d.came.clone(), d.cast.clone());
            assert!(!d.title.is_empty() && !d.now.is_empty());
            let mut t = 0.0;
            let mut said = 0;
            while g.doings.on.is_some() {
                g.update(0.05);
                t += 0.05;
                said = said.max(cast.iter().filter_map(|&c| g.find(c)).filter(|&i| g.ents[i].say.t > 0.0).count());
                assert!(t < 120.0, "{id} does not end");
            }
            println!("{id}: {t:.0} s, {} in it", cast.len());
            assert!(t > 9.0, "{id} was broken off after {t}");
            assert!(said > 0, "{id}: not a word");
            assert!(came.iter().all(|&c| g.find(c).is_none()), "{id}");
            assert!(cast.iter().all(|&c| !g.in_doing(c)));
        }
    }

    #[test]
    fn they_do_what_the_times_make_them_do() {
        let mut g = game();
        let ix = |w: What| ALL.iter().position(|x| x.0 == w).unwrap();
        let glad = g.doing_odds(TOWN);
        g.sim.economy.towns[TOWN].short[GRAIN] = 0.4;
        let poor = g.doing_odds(TOWN);
        assert!(poor[ix(Queue)] > 1.0 && glad[ix(Queue)] < 0.2);
        assert!(poor[ix(Dance)] == 0.0);
        g.doings.had.push_back(Queue);
        assert_eq!(g.doing_odds(TOWN)[ix(Queue)], 0.0);
    }

    #[test]
    fn whoever_is_shouted_for_gains_by_it() {
        let mut g = game();
        let was = g.sim.economy.polity.halls[TOWN].part;
        g.sim.economy.louder(TOWN, 2, LOUD);
        let now = g.sim.economy.polity.halls[TOWN].part;
        assert!(now[2] > was[2] && (now.iter().sum::<f32>() - 1.0).abs() < 1e-4);
        assert!((0..TOWNS).any(there));
    }
}
