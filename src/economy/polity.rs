//! Who sits on the councils, and how the towns stand with one another.
//!
//! **Four houses** share every council: the Guild, the Commons, the Shields
//! and the Healers. A house is as strong as the times make it (`pull`): hunger
//! brings the Commons in, trouble on the roads the Shields, money the Guild, a
//! fever the Healers; and people tire of whoever rules. The strongest **rules**,
//! until another is stronger by a good bit, and a council likes to settle on
//! what its ruling house likes (`council.rs`). The decision server is told who
//! rules, and may think otherwise.
//!
//! **Neighbours** (towns with a road between them) think well or ill of one
//! another (`feel`, -1 to 1). Trade and open gates bring them closer; tolls,
//! quarrels, and a fever that came with a caravan do not. Whenever a council
//! sits it looks at one neighbour too, and may offer it a **pact** (low tolls
//! between the two), shut its trade out (**embargo**), or send **relief** when
//! that neighbour is in need. Again the server may say how likely each is, and
//! again the dice do when it does not.
//!
//! What has happened in each town is written down (`Note`): the last few things,
//! with how the town stood at the time, so that one can see what came of them.
//! One may **follow** a town, and is written to of whatever is told of it; and
//! in the town itself one may **back** a house with gold.
//!
//! Hatred may come to **war** (`war.rs`). What the player says to a council, and
//! what it thinks of him, is in `plea.rs`.
//!
//! None of this can ruin a town (`council.rs`, the tests).
use super::council::*;
use super::*;
use crate::world::hash;

pub const GUILD: usize = 0;
pub const COMMONS: usize = 1;
pub const SHIELDS: usize = 2;
pub const HEALERS: usize = 3;
pub const N_HOUSES: usize = 4;
pub struct House {
    /// to the server (`server/src/index.js`)
    pub id: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    /// what they want
    pub creed: &'static str,
    /// what is told when they come to rule in {t}
    pub comes: &'static str,
    /// what is said of them in the street
    pub say: &'static str,
    /// what they like to settle on
    likes: &'static [usize],
}
pub const HOUSES: [House; N_HOUSES] = [
    House {
        id: "guild",
        icon: "🪙",
        name: "the Guild",
        creed: "open gates, busy workshops, and pacts",
        comes: "The Guild has the council of {t}. The first thing it did was to count the chairs.",
        say: "It is the Guild that rules now. One can tell: everything has a ticket on it.",
        likes: &[FREE, WORKS],
    },
    House {
        id: "commons",
        icon: "🌾",
        name: "the Commons",
        creed: "bread first, and then more bread",
        comes: "The Commons have the council of {t}. They came in by the front door, all of them at once.",
        say: "My cousin sits on the council, for the Commons. He has bought a hat for it.",
        likes: &[GRANARY, FIELDS, FEAST],
    },
    House {
        id: "shields",
        icon: "🛡️",
        name: "the Shields",
        creed: "guards, tolls, and no nonsense from the neighbours",
        comes: "The Shields have the council of {t}. The doors are shut, and there is somebody in front of them.",
        say: "The Shields rule here. It is very quiet of an evening. I do not say that I like it.",
        likes: &[GUARDS, TOLLS],
    },
    House {
        id: "healers",
        icon: "🕯️",
        name: "the Healers",
        creed: "clean wells, full shelves, and gates that can be shut",
        comes: "The Healers have the council of {t}. Everybody has been told to wash.",
        say: "The Healers rule now. They looked at my tongue before they would hear me.",
        likes: &[PHYSIC, QUARANTINE],
    },
];

/// How the council of a town is made up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hall {
    /// the part each house has of it; together 1
    pub part: [f32; N_HOUSES],
    pub rules: usize,
    /// since that day
    pub since: i64,
    /// the last day the player put gold behind a house here
    pub backed: i64,
}

/// What a council may do about a neighbour.
pub const PEACE: usize = 0;
pub const PACT: usize = 1;
pub const EMBARGO: usize = 2;
pub const RELIEF: usize = 3;
pub const WAR: usize = 4;
/// to make peace, in a war
pub const TERMS: usize = 5;
pub const N_ENVOYS: usize = 6;
/// by their names in a save, and to the server
pub const ENVOYS: [&str; N_ENVOYS] = ["nothing", "pact", "embargo", "relief", "war", "peace"];
pub type EnvoyOdds = [f32; N_ENVOYS];

/// A pact or an embargo, between two towns; whoever began it is first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tie {
    pub a: usize,
    pub b: usize,
    /// `PACT` or `EMBARGO`
    pub kind: usize,
    pub until: i64,
}
const PACT_DAYS: i64 = 20;
const EMBARGO_DAYS: i64 = 12;

/// What may be written down of a town. (With `Note::with`, the other town or
/// the house.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// its council settled on that move
    Settled(usize),
    /// a house came to rule
    House,
    Pact,
    PactOver,
    /// it shut the other out; or was shut out
    Shuts,
    ShutOut,
    ShutOver,
    Sent,
    WasSent,
    Quarrel,
    Fever,
    FeverOver,
    /// (`war.rs`)
    War,
    Peace,
    Raids,
    Raided,
    Refugees,
    Holds,
    Held,
    Rises,
    Loses,
}
use What::*;
const WHATS: [(&str, What); 20] = [
    ("atwar", War),
    ("peacemade", Peace),
    ("raids", Raids),
    ("raidedby", Raided),
    ("refugees", Refugees),
    ("holds", Holds),
    ("held", Held),
    ("rises", Rises),
    ("loses", Loses),
    ("house", House),
    ("pact", Pact),
    ("pactover", PactOver),
    ("shuts", Shuts),
    ("shutout", ShutOut),
    ("shutover", ShutOver),
    ("sent", Sent),
    ("wassent", WasSent),
    ("quarrel", Quarrel),
    ("fever", Fever),
    ("feverover", FeverOver),
];
/// Why a council settled on what it did: the first of these that was so.
const WHYS: [&str; 8] = [
    "",
    "there was little bread left",
    "the purse was thin",
    "there was money to spare",
    "the roads were not safe",
    "there was fever in the town",
    "there was fever a day's ride away",
    "the house that ruled would have it so",
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub day: i64,
    pub what: What,
    pub with: usize,
    why: usize,
    /// how the town stood: days of bread, and the purse in hundredths
    pub bread: f32,
    pub purse: f32,
}
/// so many are kept of each town
const KEPT: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct Polity {
    pub halls: [Hall; TOWNS],
    /// what neighbours think of one another (the same both ways)
    feel: Vec<[f32; TOWNS]>,
    pub ties: Vec<Tie>,
    /// the towns the player follows, a bit for each
    pub follow: u32,
    pub notes: Vec<Vec<Note>>,
    /// what is to be written to the player of the towns followed: which part
    /// of the world, and what (not kept)
    pub letters: Vec<Told>,
    pub strife: war::Strife,
    pub word: plea::Word,
    pub cases: origin::Cases,
    /// the neighbour the server was asked about, and what it said (not kept)
    asked: [usize; TOWNS],
    pub advice: [Option<(i64, usize, EnvoyOdds)>; TOWNS],
}
impl Polity {
    pub fn new(day: i64) -> Polity {
        let halls = std::array::from_fn(|t| {
            let w: [f32; N_HOUSES] = std::array::from_fn(|h| leaning(t, h));
            let all: f32 = w.iter().sum();
            let part = w.map(|v| v / all);
            Hall {
                part,
                rules: strongest(&part),
                since: day,
                backed: i64::MIN,
            }
        });
        Polity {
            halls,
            feel: (0..TOWNS)
                .map(|a| std::array::from_fn(|b| old_feeling(a, b)))
                .collect(),
            ties: vec![],
            follow: 0,
            notes: vec![vec![]; TOWNS],
            letters: vec![],
            strife: war::Strife::new(),
            word: Default::default(),
            cases: Default::default(),
            asked: [TOWNS; TOWNS],
            advice: [None; TOWNS],
        }
    }
}
/// What sort of town it is: how strong each house is there in quiet times.
fn leaning(t: usize, h: usize) -> f32 {
    [0.82, 0.78, 0.84, 0.82][h] + 0.9 * hash(t as i32, h as i32, 0x4a11)
}
/// What two towns have always thought of one another.
fn old_feeling(a: usize, b: usize) -> f32 {
    0.9 * hash(a.min(b) as i32, a.max(b) as i32, 0xfee1) - 0.38
}
fn strongest(part: &[f32; N_HOUSES]) -> usize {
    (0..N_HOUSES)
        .max_by(|&a, &b| part[a].total_cmp(&part[b]))
        .unwrap_or(0)
}
/// Drawn by lot, each as likely as `odds` says.
pub(super) fn draw(odds: &[f32], lot: f32) -> usize {
    let mut lot = lot * odds.iter().sum::<f32>();
    let mut on = 0;
    for (m, o) in odds.iter().enumerate() {
        if *o > 0.0 {
            on = m;
            if lot < *o {
                break;
            }
        }
        lot -= o;
    }
    on
}
/// How they came to be friends.
const PACTS: [&str; 5] = [
    "{t} and {o} have made a pact: low tolls between them, and a dinner that nobody can remember the end of.",
    "{t} and {o} have a pact. It is four pages long, and three of them are about cheese.",
    "There is a pact between {t} and {o}: half tolls, and each is to lend the other its fire bucket.",
    "{t} has sent {o} a bell with both their names on it, and {o} has sent back a pact.",
    "{t} and {o} are to be friends, for twenty days. They have it in writing, so it must be so.",
];
/// What towns fall out about.
const QUARRELS: [&str; 8] = [
    "{t} and {o} have fallen out over a pair of scales. Each says that the other's is the crooked one.",
    "There is bad blood between {t} and {o}: somebody has moved a boundary stone, and somebody has moved it back.",
    "A bell has been stolen from {t}. In {o} they have a new bell, and are very quiet about it.",
    "{t} has found stones in the flour out of {o}; and {o} has found the flour short that went to {t}.",
    "A bride out of {o} has gone home from {t} after three days, and will not say why. Both towns are saying it for her.",
    "They have hanged a man in {t} who was from {o}. It seems that it was the wrong man.",
    "{o} has sent {t} a bill for a bridge. {t} has sent back the bridge.",
    "The graves on the hill between {t} and {o} have been opened. Each town has gone to count its shovels.",
];
/// a quarrel somewhere in each part of the world, once in so many days
const QUARREL_EVERY: f32 = 16.0;

impl Economy {
    pub(super) fn lots(&self, salt: usize) -> f32 {
        hash(self.day as i32, salt as i32, self.seed ^ 0x90_117)
    }
    /// The towns with a road (or a crossing) to this one.
    pub fn neighbours(&self, t: usize) -> Vec<usize> {
        let b = book();
        (0..TOWNS)
            .filter(|&o| o != t && there(o) && there(t) && b.road[t][o].1 > 0)
            .collect()
    }
    /// What two towns think of one another, -1 to 1.
    pub fn feeling(&self, a: usize, b: usize) -> f32 {
        self.polity.feel[a][b]
    }
    pub(crate) fn warm(&mut self, a: usize, b: usize, by: f32) {
        let v = (self.polity.feel[a][b] + by).clamp(-1.0, 1.0);
        self.polity.feel[a][b] = v;
        self.polity.feel[b][a] = v;
    }
    /// What there is between them: `WAR`, `PACT`, `EMBARGO`, or none (`PEACE`).
    pub fn tie(&self, a: usize, b: usize) -> usize {
        let at_war = |w: &war::War| (w.a, w.b) == (a, b) || (w.b, w.a) == (a, b);
        if self.polity.strife.wars.iter().any(at_war) {
            return WAR;
        }
        (self.polity.ties.iter())
            .find(|x| (x.a, x.b) == (a, b) || (x.b, x.a) == (a, b))
            .map_or(PEACE, |x| x.kind)
    }
    /// How they call one another.
    pub fn feeling_word(&self, a: usize, b: usize) -> &'static str {
        match (self.tie(a, b), self.feeling(a, b)) {
            (PACT, _) => "a pact between them",
            (EMBARGO, _) => "no trade between them",
            (WAR, _) => "at war",
            _ if self.lord_of(a) == Some(b) => "it holds this town",
            _ if self.lord_of(b) == Some(a) => "held by this town",
            (_, v) if v > 0.45 => "fast friends",
            (_, v) if v > 0.15 => "on good terms",
            (_, v) if v > -0.15 => "civil",
            (_, v) if v > -0.45 => "on bad terms",
            _ => "cannot bear one another",
        }
    }
    pub(super) fn note(&mut self, t: usize, what: What, with: usize, why: usize) {
        let n = Note {
            day: self.day,
            what,
            with,
            why,
            bread: self.bread(t).min(99.0),
            purse: self.wealth(t) * 100.0,
        };
        let v = &mut self.polity.notes[t];
        v.push(n);
        if v.len() > KEPT {
            v.remove(0);
        }
    }

    // ------------------------------------------------------- the houses

    /// How likely a move is with that house ruling, of what it would be.
    pub(super) fn liked(&self, t: usize, m: usize) -> f32 {
        let h = &HOUSES[self.polity.halls[t].rules];
        if h.likes.contains(&m) {
            2.6
        } else {
            1.0
        }
    }
    /// How strongly the times pull for each house.
    fn pull(&self, t: usize) -> [f32; N_HOUSES] {
        let hall = &self.polity.halls[t];
        let mut w: [f32; N_HOUSES] = std::array::from_fn(|h| leaning(t, h));
        w[GUILD] += (self.wealth(t) - 1.0).clamp(0.0, 1.0) * 1.6;
        w[COMMONS] += 3.0 * self.lean(t) + 2.0 * self.towns[t].short[GRAIN];
        let foes = self
            .neighbours(t)
            .iter()
            .any(|&o| self.tie(t, o) == EMBARGO);
        w[SHIELDS] += if self.beset(t) { 1.5 } else { 0.0 } + if foes { 0.4 } else { 0.0 };
        w[HEALERS] += if self.ill(t) > 0.0 {
            2.5
        } else if self.fever_near(t) {
            0.7
        } else {
            0.0
        };
        // (nobody is thanked for long)
        w[hall.rules] *= 1.0 - 0.45 * ((self.day - hall.since) as f32 / 90.0).clamp(0.0, 1.0);
        let all: f32 = w.iter().sum();
        w.map(|v| v / all)
    }
    /// They have been shouted for, in the square (`game/doings.rs`).
    pub fn louder(&mut self, t: usize, h: usize, by: f32) {
        let hall = &mut self.polity.halls[t];
        hall.part[h] += by;
        let all: f32 = hall.part.iter().sum();
        hall.part = hall.part.map(|v| v / all);
    }
    /// Gold behind a house: it has that much more of the council, and the
    /// others so much less. (Once a day in each town.)
    pub fn back(&mut self, t: usize, h: usize, by: f32) -> bool {
        let day = self.day;
        let hall = &mut self.polity.halls[t];
        if h >= N_HOUSES || hall.backed >= day {
            return false;
        }
        hall.backed = day;
        hall.part[h] += by;
        let all: f32 = hall.part.iter().sum();
        hall.part = hall.part.map(|v| v / all);
        true
    }
    /// A day of politics: the houses rise and sink, neighbours grow closer or
    /// fall out, and what was agreed on runs out.
    pub(super) fn politics(&mut self) -> Vec<Told> {
        let mut out = vec![];
        for t in (0..TOWNS).filter(|&t| there(t)) {
            let to = self.pull(t);
            let hall = &mut self.polity.halls[t];
            for h in 0..N_HOUSES {
                hall.part[h] += (to[h] - hall.part[h]) * 0.05;
            }
            let h = strongest(&hall.part);
            // (a town that is held is ruled from elsewhere: `war.rs`)
            let held = self.polity.strife.lord[t] < TOWNS;
            if !held && h != hall.rules && hall.part[h] > hall.part[hall.rules] + 0.03 {
                (hall.rules, hall.since) = (h, self.day);
                self.note(t, House, h, 0);
                let s = HOUSES[h].comes.replace("{t}", &name(t));
                out.push((region_of(t), cap(&s)));
            }
        }
        // (each pair once)
        let mut sent = [[false; TOWNS]; TOWNS];
        for l in self.road.iter().filter(|l| l.sent == self.day - 1) {
            sent[l.from][l.to] = true;
        }
        for a in (0..TOWNS).filter(|&t| there(t)) {
            for b in self.neighbours(a).into_iter().filter(|&b| b > a) {
                let mut by = (old_feeling(a, b) - self.feeling(a, b)) * 0.01;
                by += if sent[a][b] || sent[b][a] { 0.001 } else { 0.0 };
                for t in [a, b] {
                    by += match self.council(t) {
                        TOLLS => -0.008,
                        FREE => 0.006,
                        _ => 0.0,
                    };
                }
                self.warm(a, b, by);
            }
        }
        out.extend(self.warfare());
        self.judge();
        let day = self.day;
        let over: Vec<Tie> = (self.polity.ties.iter().copied())
            .filter(|x| x.until <= day)
            .collect();
        self.polity.ties.retain(|x| x.until > day);
        for x in over.iter().filter(|x| there(x.a) && there(x.b)) {
            let (what, s) = if x.kind == PACT {
                (PactOver, "The pact between {t} and {o} has run out.")
            } else {
                (
                    ShutOver,
                    "There are carts again between {t} and {o}. Nobody has said that he was sorry.",
                )
            };
            self.note(x.a, what, x.b, 0);
            self.note(x.b, what, x.a, 0);
            out.push((region_of(x.a), two(s, x.a, x.b)));
        }
        for n in 0..REGIONS {
            if self.lots(100 + n) > 1.0 / QUARREL_EVERY {
                continue;
            }
            let pairs: Vec<(usize, usize)> = (towns_of(n).into_iter())
                .flat_map(|a| self.neighbours(a).into_iter().map(move |b| (a, b)))
                .collect();
            if pairs.is_empty() {
                continue;
            }
            let (a, b) = pairs[(self.lots(110 + n) * pairs.len() as f32) as usize % pairs.len()];
            self.warm(a, b, -0.4);
            self.note(a, Quarrel, b, 0);
            self.note(b, Quarrel, a, 0);
            let s = QUARRELS[(self.lots(120 + n) * 8.0) as usize % QUARRELS.len()];
            out.push((n, two(s, a, b)));
        }
        out
    }

    // --------------------------------------------------- the neighbours

    /// Is a town in need: of bread, or with a fever, or in some trouble?
    pub(super) fn needy(&self, t: usize) -> bool {
        self.ill(t) > 0.0 || self.lean(t) > 0.5 || self.towns[t].short[GRAIN] > 0.05
    }
    /// The neighbour a council will look at when it sits on that day: the one
    /// there is most to be said about.
    fn regards(&self, t: usize, day: i64) -> Option<usize> {
        let weight = |o: usize| {
            self.feeling(t, o).abs()
                + if self.needy(o) { 0.6 } else { 0.0 }
                + 0.7 * hash(day as i32, (t * TOWNS + o) as i32, self.seed ^ 0x3a7e)
        };
        // (in a war there is only the one)
        if let Some(w) = self.war_of(t) {
            return Some(w.foe(t));
        }
        (self.neighbours(t).into_iter()).max_by(|&a, &b| weight(a).total_cmp(&weight(b)))
    }
    /// What it may do about that one.
    pub(super) fn may_send(&self, t: usize, o: usize, m: usize) -> bool {
        let (feel, tie) = (self.feeling(t, o), self.tie(t, o));
        // (those who are held have no dealings of their own)
        let own = self.lord_of(t).is_none() && self.lord_of(o).is_none();
        match m {
            PEACE => true,
            TERMS => tie == WAR && self.war_of(t).is_some_and(|w| self.day - w.since > 4),
            _ if tie == WAR => false,
            WAR => self.may_war(t, o),
            PACT | EMBARGO if !own => false,
            PACT => tie == PEACE && feel > 0.05,
            EMBARGO => tie == PEACE && feel < -0.2,
            RELIEF => {
                self.needy(o)
                    && !self.needy(t)
                    && feel > -0.5
                    && self.wealth(t) > 0.6
                    && tie != EMBARGO
                    && self.bread(t) > 5.0
            }
            _ => false,
        }
    }
    /// How likely each is, by what the town thinks and who rules it.
    fn own_envoy(&self, t: usize, o: usize) -> EnvoyOdds {
        let feel = self.feeling(t, o);
        let rules = self.polity.halls[t].rules;
        let mut v = [
            2.0,
            2.0 * feel.max(0.0),
            1.5 * (-feel).max(0.0),
            1.2 + feel,
            1.6 * (-feel).max(0.0),
            0.0,
        ];
        if let Some(w) = self.war_of(t) {
            let days = (self.day - w.since) as f32;
            v[TERMS] = ((days - 10.0) / 60.0).max(0.0)
                + 0.8 * (-w.goes(t) - 0.3).max(0.0)
                + 0.5 * self.lean(t);
        }
        match rules {
            GUILD => {
                v[PACT] *= 2.0;
                v[EMBARGO] *= 0.4;
                v[WAR] *= 0.5;
                v[TERMS] *= 1.5;
            }
            SHIELDS => {
                v[EMBARGO] *= 2.0;
                v[WAR] *= 2.2;
                v[TERMS] *= 0.5;
            }
            HEALERS => {
                v[RELIEF] *= 2.5;
                v[WAR] *= 0.3;
                v[TERMS] *= 2.0;
            }
            _ => v[RELIEF] *= 1.4,
        }
        v
    }
    /// The council of `t` has a neighbour before it.
    /// (`told`: what the player would have it do, if it does as it is told.)
    pub(super) fn send_envoy(&mut self, t: usize, told: Option<(usize, usize)>) -> Vec<Told> {
        let mut out = vec![];
        let mut heard = self.polity.advice[t].take().filter(|a| a.0 == self.day);
        if let Some((k, o)) = told {
            let mut odds = [0.0; N_ENVOYS];
            odds[k] = 1.0;
            heard = Some((self.day, o, odds));
        }
        let Some(o) = heard.map(|a| a.1).or_else(|| self.regards(t, self.day)) else {
            return out;
        };
        if !self.neighbours(t).contains(&o) {
            return out;
        }
        let mut odds = heard.map_or_else(|| self.own_envoy(t, o), |a| a.2);
        for (m, v) in odds.iter_mut().enumerate() {
            if !self.may_send(t, o, m) {
                *v = 0.0;
            }
        }
        let n = region_of(t);
        let on = draw(&odds, self.lots(200 + t));
        match on {
            PACT | EMBARGO => {
                let days = if on == PACT { PACT_DAYS } else { EMBARGO_DAYS };
                self.polity.ties.push(Tie {
                    a: t,
                    b: o,
                    kind: on,
                    until: self.day + days,
                });
                let (mine, theirs, s) = if on == PACT {
                    self.warm(t, o, 0.15);
                    (
                        Pact,
                        Pact,
                        PACTS[(self.lots(400 + t) * 5.0) as usize % PACTS.len()],
                    )
                } else {
                    self.warm(t, o, -0.1);
                    (Shuts, ShutOut, "{t} will have nothing more to do with {o}: whatever comes from there is turned back at the gate.")
                };
                self.note(t, mine, o, 0);
                self.note(o, theirs, t, 0);
                out.push((n, two(s, t, o)));
            }
            RELIEF => {
                // (medicine for the sick, bread for the hungry; out of the one
                // store and into the other)
                let g = if self.ill(o) > 0.0 { POTIONS } else { GRAIN };
                let give = (self.towns[t].store[g] * 0.25).min(4.0 * book().want[o][g]);
                self.towns[t].store[g] -= give;
                self.towns[o].store[g] += give;
                self.warm(t, o, 0.3);
                self.note(t, Sent, o, 0);
                self.note(o, WasSent, t, 0);
                let s = if g == POTIONS {
                    "{t} has sent {o} a cart of medicine, and would not be paid for it."
                } else {
                    "{t} has sent {o} bread, and would not be paid for it."
                };
                out.push((n, two(s, t, o)));
            }
            WAR => out.push(self.declare(t, o)),
            TERMS => out.extend(self.make_peace(t)),
            _ => {}
        }
        out
    }
    /// The fever came to `t` with a caravan out of `from`.
    pub(super) fn blame(&mut self, t: usize, from: usize) {
        self.warm(t, from, -0.25);
        // (instead of its having broken out)
        self.polity.notes[t].pop();
        self.note(t, Fever, from, 0);
    }
    /// What there is between two towns makes of the cost of the road.
    pub(super) fn between(&self, a: usize, b: usize) -> f32 {
        match self.tie(a, b) {
            PACT => 0.7,
            EMBARGO => 3.0,
            // (bread goes through, by night)
            WAR => 1.5,
            _ if self.lord_of(a) == Some(b) || self.lord_of(b) == Some(a) => 0.8,
            _ => 1.0,
        }
    }

    // ------------------------------------------------------- the server

    /// What the server is told of who rules a town, and of the neighbour it
    /// will look at tomorrow; as the end of a town's JSON.
    pub(super) fn ask_polity(&mut self, t: usize, day: i64) -> String {
        let hall = self.polity.halls[t];
        let mut s = format!(
            ",\"rules\":\"{}\",\"reign\":{}",
            HOUSES[hall.rules].id,
            self.day - hall.since
        );
        self.polity.asked[t] = TOWNS;
        if let Some(o) = self.regards(t, day) {
            self.polity.asked[t] = o;
            let may: Vec<String> = (0..N_ENVOYS)
                .filter(|&m| self.may_send(t, o, m))
                .map(|m| format!("\"{}\"", ENVOYS[m]))
                .collect();
            s.push_str(&format!(
                ",\"neighbour\":{{\"name\":{},\"feeling\":{:.0},\"rules\":\"{}\",\"fever\":{},\"bread\":{:.1},\"strength\":{:.0},\"war\":{},\"may\":[{}]}}",
                crate::ui::esc(&name(o)),
                self.feeling(t, o) * 100.0,
                HOUSES[self.polity.halls[o].rules].id,
                self.ill(o) > 0.0,
                self.bread(o),
                self.strength(o) / self.strength(t).max(0.05) * 100.0,
                match self.war_of(t).filter(|w| w.foe(t) == o) {
                    Some(w) => format!("[{},{:.0}]", self.day - w.since, w.goes(t) * 100.0),
                    None => "null".into(),
                },
                may.join(",")
            ));
        }
        s
    }
    /// And what it said of that neighbour, `pact=0.4,nothing=0.6`.
    pub(super) fn hear_envoy(&mut self, t: usize, day: i64, of: &str) -> bool {
        let o = self.polity.asked[t];
        let mut odds: EnvoyOdds = [0.0; N_ENVOYS];
        for (id, v) in of.split(',').filter_map(|x| x.split_once('=')) {
            let v = v.parse::<f32>().ok().filter(|v| v.is_finite());
            if let (Some(m), Some(v)) = (ENVOYS.iter().position(|e| *e == id), v) {
                odds[m] = v.clamp(0.0, 1.0);
            }
        }
        let ok = o < TOWNS && odds.iter().sum::<f32>() > 0.01;
        if ok {
            self.polity.advice[t] = Some((day, o, odds));
        }
        ok
    }

    // ------------------------------------------------- what one reads of it

    /// Why the council settles on that, just now.
    pub(super) fn why(&self, t: usize, m: usize) -> usize {
        let (rich, lean) = (self.wealth(t), self.lean(t));
        match m {
            GRANARY | FIELDS if lean > 0.3 => 1,
            TOLLS if rich < 0.8 => 2,
            FEAST | FREE | WORKS if rich > 1.2 => 3,
            GUARDS if self.beset(t) => 4,
            QUARANTINE | PHYSIC if self.ill(t) > 0.0 => 5,
            QUARANTINE | PHYSIC if self.fever_near(t) => 6,
            _ if self.liked(t, m) > 1.0 => 7,
            _ => 0,
        }
    }
    /// A line of what is written of town `t`.
    pub fn note_line(&self, t: usize, n: &Note) -> String {
        let s = match n.what {
            Settled(m) => {
                let s = format!("The council {}", MOVES[m].name);
                return match WHYS[n.why] {
                    "" => format!("{s}."),
                    w => format!("{s}: {w}."),
                };
            }
            House => return format!("{} came to rule.", cap(HOUSES[n.with].name)),
            Pact => "A pact with {o}.",
            PactOver => "The pact with {o} ran out.",
            Shuts => "The gates were shut to all that comes from {o}.",
            ShutOut => "{o} shut its gates to us.",
            ShutOver => "There was trade with {o} again.",
            Sent => "Help was sent to {o}.",
            WasSent => "Help came from {o}.",
            Quarrel => "A quarrel with {o}.",
            Fever if n.with == t => "A fever broke out.",
            Fever => "A caravan from {o} brought the fever.",
            FeverOver => "The fever was over.",
            War => "War with {o}.",
            Peace => "Peace with {o}.",
            Raids => "A raid on {o}: it went well.",
            Raided => "A raid by {o}: fields and stores were burnt.",
            Refugees => "People came from {o}, who had nowhere else to go.",
            Holds => "{o} was taken.",
            Held => "The town fell to {o}.",
            Rises => "The town rose against {o}, and was free.",
            Loses => "{o} rose, and was lost.",
        };
        two(s, t, n.with)
    }
    /// What came of it: how the town stands now, or stood when the next thing
    /// was written, against how it stood then.
    pub fn came_of(&self, t: usize, k: usize) -> String {
        let v = &self.polity.notes[t];
        let n = &v[k];
        let (bread, purse) = (v.get(k + 1))
            .map_or((self.bread(t).min(99.0), self.wealth(t) * 100.0), |x| {
                (x.bread, x.purse)
            });
        format!(
            "bread {:.0} → {:.0} days · purse {:.0} → {:.0}%",
            n.bread, bread, n.purse, purse
        )
    }
    /// How things stand in a town, in a few sentences.
    pub fn town_page(&self, t: usize) -> Vec<String> {
        let hall = &self.polity.halls[t];
        let h = &HOUSES[hall.rules];
        let days = self.day - hall.since;
        let mut v = vec![format!(
            "{} rule{} here, and {} done so for {}. They want {}.",
            cap(h.name),
            if hall.rules == GUILD { "s" } else { "" },
            if hall.rules == GUILD { "has" } else { "have" },
            match days {
                ..=1 => "a day".to_string(),
                d => format!("{d} days"),
            },
            h.creed
        )];
        let seat = &self.seats[t];
        if self.day < seat.until {
            let why = WHYS[self.why(t, seat.on)];
            v.push(format!(
                "The council {}{}.{} It sits again in {}.",
                MOVES[seat.on].name,
                if why.is_empty() || seat.on == WAIT {
                    String::new()
                } else {
                    format!(
                        ", for {}",
                        why.replace("was ", "is ").replace("were ", "are ")
                    )
                    .replace("the house that ruled would", "the house that rules will")
                },
                // (the decision server)
                if seat.advised {
                    " It asked an oracle first."
                } else {
                    ""
                },
                match seat.until - self.day {
                    ..=1 => "a day".to_string(),
                    d => format!("{d} days"),
                }
            ));
        }
        v.push(format!(
            "There is bread for {:.0} days, the purse is at {:.0}% of the usual, and {:.0} in a hundred houses are lived in.",
            self.bread(t).min(99.0),
            self.wealth(t) * 100.0,
            (self.towns[t].people * 100.0).min(100.0)
        ));
        v.extend(self.fever_said(t));
        v.extend(self.war_said(t));
        v
    }
    /// What they say in the street of who rules them, and of the neighbours.
    pub fn polity_said(&self, t: usize) -> Vec<String> {
        let mut v = vec![HOUSES[self.polity.halls[t].rules].say.to_string()];
        for o in self.neighbours(t) {
            let s = match (self.tie(t, o), self.feeling(t, o)) {
                (PACT, _) => "We are friends with {o} now. It was in writing. I have not been told what I think of them.",
                (WAR, _) => "My boy has gone to fight {o}. He took the good knife. I had wanted to tell him that it slips.",
                (EMBARGO, _) => "Nothing from {o}, they say. My wife is from {o}. I have not brought it up.",
                (_, f) if f < -0.45 => "Never lend to anybody out of {o}. Nor a ladder; nor an ear.",
                (_, f) if f > 0.45 => "They are decent people in {o}. One would hardly know.",
                _ => continue,
            };
            v.push(two(s, t, o));
        }
        v
    }

    // --------------------------------------------------------- the save

    /// Seven fields of the save: the halls; what neighbours think, and what is
    /// between them; the towns followed; what is written; the
    /// wars; what the player has said; and whence the fever.
    pub(super) fn polity_kept(&self) -> String {
        let p = &self.polity;
        let halls: Vec<String> = (0..TOWNS)
            .map(|k| {
                let h = &p.halls[kept_town(k)];
                let part: Vec<String> = h.part.iter().map(|v| format!("{v:.4}")).collect();
                format!("{},{},{},{}", part.join(","), h.rules, h.since, h.backed)
            })
            .collect();
        let mut near = vec![];
        for a in 0..TOWNS {
            for b in self.neighbours(a).into_iter().filter(|&b| b > a) {
                near.push(format!("{},{},{:.4}", kept_as(a), kept_as(b), p.feel[a][b]));
            }
        }
        for x in &p.ties {
            let (a, b) = (kept_as(x.a), kept_as(x.b));
            near.push(format!("{a},{b},{},{}", ENVOYS[x.kind], x.until));
        }
        let follow: String = (0..TOWNS)
            .map(|k| if self.follows(kept_town(k)) { '1' } else { '0' })
            .collect();
        let notes: Vec<String> = (0..TOWNS)
            .map(|k| {
                let one = |n: &Note| {
                    let (id, with) = match n.what {
                        Settled(m) => (MOVES[m].id, 0),
                        House => ("house", n.with),
                        w => {
                            let id = WHATS.iter().find(|x| x.1 == w).map_or("", |x| x.0);
                            (id, kept_as(n.with))
                        }
                    };
                    format!(
                        "{},{id},{with},{},{:.1},{:.0}",
                        n.day, n.why, n.bread, n.purse
                    )
                };
                let v: Vec<String> = p.notes[kept_town(k)].iter().map(one).collect();
                v.join("/")
            })
            .collect();
        format!(
            "{}|{}|{follow}|{}|{}|{}|{}",
            halls.join(";"),
            near.join(";"),
            notes.join(";"),
            self.strife_kept(),
            self.word_kept(),
            self.cases_kept()
        )
    }
    /// (What is not to be made sense of is as it is in a new world.)
    pub(super) fn polity_from<'a>(p: &mut impl Iterator<Item = &'a str>, day: i64) -> Polity {
        let mut out = Polity::new(day);
        let town = |s: &str| {
            (s.parse::<usize>().ok())
                .map(kept_town)
                .filter(|&t| t < TOWNS)
        };
        let num = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite());
        for (k, one) in p.next().unwrap_or("").split(';').take(TOWNS).enumerate() {
            let v: Vec<&str> = one.split(',').collect();
            let [a, b, c, d, rules, since, backed] = v[..] else {
                continue;
            };
            let part = [a, b, c, d].map(|s| num(s).unwrap_or(0.0).clamp(0.0, 1.0));
            let rules = rules.parse::<usize>().ok().filter(|&r| r < N_HOUSES);
            let (Some(rules), Ok(since), Ok(backed)) = (rules, since.parse(), backed.parse())
            else {
                continue;
            };
            if part.iter().sum::<f32>() > 0.5 {
                out.halls[kept_town(k)] = Hall {
                    part,
                    rules,
                    since,
                    backed,
                };
            }
        }
        for one in p.next().unwrap_or("").split(';') {
            let v: Vec<&str> = one.split(',').collect();
            let (Some(a), Some(b)) = (
                v.first().and_then(|s| town(s)),
                v.get(1).and_then(|s| town(s)),
            ) else {
                continue;
            };
            match v[2..] {
                [f] => {
                    let f = num(f).unwrap_or(0.0).clamp(-1.0, 1.0);
                    out.feel[a][b] = f;
                    out.feel[b][a] = f;
                }
                [kind, until] => {
                    let kind = ENVOYS.iter().position(|e| *e == kind);
                    if let (Some(kind @ (PACT | EMBARGO)), Ok(until)) = (kind, until.parse()) {
                        out.ties.push(Tie { a, b, kind, until });
                    }
                }
                _ => {}
            }
        }
        for (k, c) in (p.next().unwrap_or("").chars()).take(TOWNS).enumerate() {
            if c == '1' {
                out.follow |= 1 << kept_town(k);
            }
        }
        for (k, all) in p.next().unwrap_or("").split(';').take(TOWNS).enumerate() {
            let one = |s: &str| -> Option<Note> {
                let v: Vec<&str> = s.split(',').collect();
                let [day, id, with, why, bread, purse] = v[..] else {
                    return None;
                };
                let (what, with) = if let Some(m) = MOVES.iter().position(|m| m.id == id) {
                    (Settled(m), 0)
                } else {
                    let w = WHATS.iter().find(|w| w.0 == id)?.1;
                    let with = if w == House {
                        with.parse().ok().filter(|&h| h < N_HOUSES)?
                    } else {
                        town(with)?
                    };
                    (w, with)
                };
                Some(Note {
                    day: day.parse().ok()?,
                    what,
                    with,
                    why: why.parse().ok().filter(|&w| w < WHYS.len())?,
                    bread: num(bread)?,
                    purse: num(purse)?,
                })
            };
            out.notes[kept_town(k)] = all.split('/').take(KEPT).filter_map(one).collect();
        }
        out.strife = Self::strife_from(p.next().unwrap_or(""));
        out.word = Self::word_from(p.next().unwrap_or(""));
        out.cases = Self::cases_from(p.next().unwrap_or(""));
        out
    }

    pub fn follows(&self, t: usize) -> bool {
        self.polity.follow >> t & 1 == 1
    }
    /// Follow a town, or leave off.
    pub fn follow(&mut self, t: usize) {
        self.polity.follow ^= 1 << t;
    }
    /// Of what is told today, what the player is to be written to about.
    pub(super) fn write_letters(&mut self, told: &[Told]) {
        let follow = self.polity.follow;
        for t in (0..TOWNS).filter(|&t| there(t) && follow >> t & 1 == 1) {
            let (name, n) = (name(t), region_of(t));
            let big = cap(&name);
            for s in told.iter().filter(|s| s.0 == n) {
                if (s.1.contains(&name) || s.1.contains(&big)) && !self.polity.letters.contains(s) {
                    self.polity.letters.push(s.clone());
                }
            }
        }
    }
}
/// A sentence with both towns' names in it.
pub(super) fn two(s: &str, t: usize, o: usize) -> String {
    cap(&s.replace("{t}", &name(t)).replace("{o}", &name(o)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn councils_change_hands_and_neighbours_come_and_go() {
        for seed in [3, 1997] {
            let mut e = Economy::new(0);
            e.seed = seed;
            let (mut ruled, mut ties, mut turns) = ([0; N_HOUSES], [0; N_ENVOYS], 0);
            let mut was: Vec<usize> = e.polity.halls.iter().map(|h| h.rules).collect();
            let n = 2000;
            for day in 1..=n {
                e.run_to(day);
                for t in (0..TOWNS).filter(|&t| there(t)) {
                    let h = e.polity.halls[t];
                    assert!((h.part.iter().sum::<f32>() - 1.0).abs() < 1e-3);
                    ruled[h.rules] += 1;
                    turns += (h.rules != was[t]) as i32;
                    was[t] = h.rules;
                }
                for x in &e.polity.ties {
                    ties[x.kind] += 1;
                }
                assert!(e.polity.notes.iter().all(|v| v.len() <= KEPT));
            }
            let towns = (0..TOWNS).filter(|&t| there(t)).count() as i32;
            // (years between changes of rule would be dull, and days silly)
            let reign = n as i32 * towns / turns.max(1);
            println!("{seed}: ruled {ruled:?}, a reign {reign} days, ties {ties:?}");
            assert!((25..200).contains(&reign), "{reign}");
            let all: i32 = ruled.iter().sum();
            assert!(ruled.iter().all(|&r| r * 12 > all), "{ruled:?}");
            assert!(
                ties[PACT] > n as i32 / 2 && ties[EMBARGO] > n as i32 / 4,
                "{ties:?}"
            );
        }
    }

    #[test]
    fn the_times_bring_a_house_in() {
        for (h, what) in [
            (HEALERS, "fever"),
            (COMMONS, "hunger"),
            (SHIELDS, "outlaws"),
        ] {
            let mut e = Economy::new(0);
            let was = e.polity.halls[TOWN].part[h];
            for _ in 0..12 {
                match what {
                    "fever" => {
                        e.begin((FEVER, TOWN, TOWN), 0);
                    }
                    "hunger" => e.towns[TOWN].store[GRAIN] = 0.0,
                    _ => {
                        let k = KINDS.iter().position(|k| k.id == what).unwrap();
                        e.begin((k, TOWN, VILLAGE), 90);
                    }
                }
                e.day += 1;
                e.politics();
            }
            let now = e.polity.halls[TOWN].part[h];
            assert!(now > was + 0.03, "{what}: {was} {now}");
        }
    }

    #[test]
    fn gold_helps_a_house_and_once_a_day() {
        let mut e = Economy::new(0);
        let h = (e.polity.halls[ROMA].rules + 1) % N_HOUSES;
        assert!(e.back(ROMA, h, 0.06) && !e.back(ROMA, h, 0.06) && !e.back(KARAK, 9, 0.06));
        for _ in 0..12 {
            e.day += 1;
            assert!(e.back(ROMA, h, 0.06));
            e.politics();
        }
        assert_eq!(e.polity.halls[ROMA].rules, h);
        assert_eq!(e.polity.notes[ROMA].last().unwrap().what, House);
    }

    #[test]
    fn friends_and_foes_are_felt_on_the_road() {
        // what goes between the two in ten days, all else the same
        let goes = |kind: usize| {
            let mut e = Economy::new(0);
            if kind != PEACE {
                e.polity.ties.push(Tie {
                    a: SURYA,
                    b: KANAK,
                    kind,
                    until: 99,
                });
            }
            let mut n = 0.0;
            for _ in 0..10 {
                e.day += 1;
                e.step();
                n += (e.road.iter())
                    .filter(|l| {
                        l.sent == e.day && matches!((l.from, l.to), (SURYA, KANAK) | (KANAK, SURYA))
                    })
                    .map(|l| l.n)
                    .sum::<f32>();
            }
            n
        };
        let (pact, peace, shut) = (goes(PACT), goes(PEACE), goes(EMBARGO));
        println!("{pact} {peace} {shut}");
        assert!(pact > peace && shut < peace * 0.8);
    }

    #[test]
    fn a_sick_neighbour_is_sent_medicine() {
        let mut e = Economy::new(0);
        e.begin((FEVER, OSTIA, OSTIA), 0);
        let (mine, theirs) = (e.towns[ROMA].store[POTIONS], e.towns[OSTIA].store[POTIONS]);
        e.polity.advice[ROMA] = Some((e.day, OSTIA, [0.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
        e.towns[ROMA].store[GRAIN] = 900.0;
        e.towns[ROMA].gold = book().par(ROMA);
        e.warm(ROMA, OSTIA, 0.6);
        let told = e.send_envoy(ROMA, None);
        assert!(told[0].1.contains("medicine"), "{told:?}");
        assert!(e.towns[ROMA].store[POTIONS] < mine && e.towns[OSTIA].store[POTIONS] > theirs);
        // and closed gates keep a fever out, as a rule
        let brought = |shut: bool| {
            let mut n = 0;
            let mut e = Economy::new(0);
            e.begin((FEVER, OSTIA, OSTIA), 0);
            e.fevers[OSTIA].ill = 0.4;
            e.seats[ROMA] = Seat {
                on: if shut { QUARANTINE } else { WAIT },
                until: 9999,
                advised: false,
            };
            for _ in 0..1000 {
                e.day += 1;
                n += e.infects(OSTIA, ROMA) as i32;
            }
            n
        };
        assert!(
            brought(true) * 5 < brought(false),
            "{} {}",
            brought(true),
            brought(false)
        );
    }

    #[test]
    fn the_server_is_asked_of_a_neighbour_too() {
        let mut e = Economy::new(0);
        e.run_to(10);
        let t = (0..TOWNS)
            .find(|&t| there(t) && Economy::sits(t, 11))
            .unwrap();
        let q = e.ask().unwrap();
        assert!(
            q.contains("\"rules\":\"") && q.contains("\"neighbour\":{\"name\":"),
            "{q}"
        );
        assert_eq!(e.hear(&format!("11;{t}:wait=1;e{t}:pact=1")), 2);
        assert_eq!(
            e.hear(&format!("11;e{}:pact=1;e:pact=1;e{t}:gold=1", t + 1)),
            0
        );
        let asked = e.polity.asked[t];
        e.polity.ties.clear();
        e.warm(t, asked, 1.5);
        e.run_to(11);
        assert_eq!(e.tie(t, asked), PACT);
    }

    #[test]
    fn it_is_kept_and_taken_up_again() {
        let mut e = Economy::new(0);
        e.seed = 5;
        e.follow(KARAK);
        e.follow(0);
        e.back(0, GUILD, 0.1);
        e.run_to(300);
        assert!(!e.polity.letters.is_empty());
        let s = e.save();
        let f = Economy::load(&s).expect("read back");
        assert_eq!(f.save(), s);
        assert!(f.follows(KARAK) && f.follows(0) && !f.follows(1));
        assert_eq!(f.polity.notes[KARAK].len(), e.polity.notes[KARAK].len());
        assert_eq!(f.polity.ties, e.polity.ties);
        // a save from before there were any
        let old = s.split('|').take(9).collect::<Vec<_>>().join("|");
        assert!(Economy::load(&old).unwrap().polity.notes[0].is_empty());
        // every line of it can be read
        for t in (0..TOWNS).filter(|&t| there(t)) {
            for (k, n) in e.polity.notes[t].iter().enumerate() {
                let s = e.note_line(t, n) + &e.came_of(t, k);
                assert!(!s.contains('{') && s.contains('→'), "{s}");
            }
            assert!(e.town_page(t).len() >= 2 && !e.polity_said(t).is_empty());
        }
        println!("{}", e.town_page(0).join("\n"));
    }

    /// The server speaks of the same houses and envoys.
    #[test]
    fn the_server_knows_every_house_and_envoy() {
        let s = include_str!("../../server/src/index.js");
        for id in HOUSES.iter().map(|h| h.id).chain(ENVOYS) {
            assert!(s.contains(&format!("\n  {id}: '")), "{id}");
        }
    }
}
