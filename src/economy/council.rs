//! The town councils. Every town's council sits once in `SIT` days, and
//! settles on one of the `MOVES` for the days until it sits again: guards for
//! the roads, a full granary, a feast, higher tolls or none.
//!
//! Who sits on them, and what they make of the neighbours, is in `polity.rs`.
//!
//! What it settles on is drawn by lot, and how likely each move is comes from
//! one of two places: from the town's own needs (`own`: a little arithmetic,
//! always there), or from the decision server, where one is set up
//! (`server/`): a decision model that is told how the town stands, and says how
//! likely each move is. The page asks it a day ahead (`ask`, `hear`;
//! `web/main.js`). When it has not answered by the time the council sits,
//! whether for being slow, away, or done for the day, nothing waits for it:
//! the town's own arithmetic is used, as if there were no server.
//!
//! The server only ever chooses among these moves. What each one does is
//! reckoned here, and no choice, however foolish, can ruin a town (see the
//! tests).
use super::polity::{draw, What};
use super::*;

/// days from one sitting of a council to its next
/// (a day is twenty minutes: whoever follows a town should not have to wait an
/// evening to hear of it)
pub const SIT: i64 = 3;

pub struct Move {
    /// its name in a save, and to the server (`server/src/index.js`)
    pub id: &'static str,
    /// for the books
    pub name: &'static str,
    /// what is told when it is settled on, and said in the street after
    pub comes: &'static str,
    pub say: &'static str,
    /// what it costs a day, in parts of what the town has in a quiet year
    /// (below 0: what it brings in)
    cost: f32,
}
pub const WAIT: usize = 0;
pub const GUARDS: usize = 1;
pub const GRANARY: usize = 2;
pub const FIELDS: usize = 3;
pub const WORKS: usize = 4;
pub const FEAST: usize = 5;
pub const TOLLS: usize = 6;
pub const FREE: usize = 7;
pub const QUARANTINE: usize = 8;
pub const PHYSIC: usize = 9;
pub const N_MOVES: usize = 10;
pub const MOVES: [Move; N_MOVES] = [
    Move {
        id: "wait",
        name: "leaves well alone",
        comes: "",
        say: "The council sat till midnight, and resolved to sit again.",
        cost: 0.0,
    },
    Move {
        id: "guards",
        name: "pays for guards on the roads",
        comes: "{t} has put guards on its roads.",
        say: "There are guards on the roads now, and we are paying for their boots.",
        cost: 0.004,
    },
    Move {
        id: "granary",
        name: "fills its granaries",
        comes: "The council of {t} is buying in bread against bad days.",
        say: "They are filling the granary. Somebody on the council has had a dream.",
        cost: 0.0015,
    },
    Move {
        id: "fields",
        name: "has new fields cleared",
        comes: "{t} is clearing new fields, and pays by the furrow.",
        say: "My back! They pay for every furrow, and I have found out how long a furrow is.",
        cost: 0.0035,
    },
    Move {
        id: "works",
        name: "lends to its workshops",
        comes: "The council of {t} is lending money to the workshops.",
        say: "The council lends to anybody with a hammer. I have bought a hammer.",
        cost: 0.004,
    },
    Move {
        id: "feast",
        name: "keeps open table",
        comes: "There is open table in {t}, at the council's cost.",
        say: "Eat! It is the council that pays. That is to say, we do; so eat.",
        cost: 0.005,
    },
    Move {
        id: "tolls",
        name: "has raised its tolls",
        comes: "{t} has raised the tolls at its gates.",
        say: "They ask a toll at the gate now for what is in the cart, and for the cart.",
        cost: -0.004,
    },
    Move {
        id: "free",
        name: "asks no tolls",
        comes: "The gates of {t} stand open: no tolls are asked there.",
        say:
            "No tolls at the gate this week. The toll-man sits there all the same, and looks at us.",
        cost: 0.003,
    },
    Move {
        id: "quarantine",
        name: "has shut its gates to the fever",
        comes: "{t} has shut its gates to the fever: whoever comes is looked at first, and whoever coughs is thanked for coming.",
        say: "They look at thy tongue at the gate now. I put it out at the priest, from habit.",
        cost: 0.001,
    },
    Move {
        id: "physic",
        name: "pays for medicine",
        comes: "The council of {t} is paying for medicine: potions are to be laid in, whatever they cost.",
        say: "There is a draught for everybody, by order of the council. It tastes as if there were an order.",
        cost: 0.003,
    },
];

/// What a council has settled on, until when, and whether the server had a
/// say in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub on: usize,
    pub until: i64,
    pub advised: bool,
}
impl Seat {
    pub const NONE: Seat = Seat {
        on: WAIT,
        until: i64::MIN,
        advised: false,
    };
}
/// How likely each move is; for one sitting, on that day.
pub type Odds = [f32; N_MOVES];

impl Economy {
    /// Does the council of town `t` sit on this day?
    pub(super) fn sits(t: usize, day: i64) -> bool {
        (day + t as i64 * 2).rem_euclid(SIT) == 0
    }
    /// What the council of town `t` holds to today.
    pub fn council(&self, t: usize) -> usize {
        let s = self.seats[t];
        if self.day < s.until {
            s.on
        } else {
            WAIT
        }
    }
    /// What it may settle on: what it has the money and the land for.
    pub fn may(&self, t: usize, m: usize) -> bool {
        let rich = self.wealth(t);
        let b = book();
        match m {
            WAIT => true,
            GUARDS => {
                rich > 0.4 && (0..TOWNS).any(|o| o != t && b.road[t][o].1 > 0 && !by_water(t, o))
            }
            GRANARY => rich > 0.2 && b.want[t][GRAIN] > 0.0,
            FIELDS => rich > 0.4 && b.cap[t][GRAIN] > 0.0,
            WORKS => rich > 0.5 && (1..GOODS).any(|g| b.cap[t][g] > 0.0),
            FEAST => rich > 0.7 && self.towns[t].short[GRAIN] < 0.02,
            TOLLS => rich < 1.8,
            FREE => rich > 0.5,
            QUARANTINE => self.ill(t) > 0.0 || self.fever_near(t),
            PHYSIC => rich > 0.3 && b.want[t][POTIONS] > 0.0,
            _ => false,
        }
    }
    /// The days there is bread for.
    pub(super) fn bread(&self, t: usize) -> f32 {
        self.towns[t].store[GRAIN] / book().want[t][GRAIN].max(1e-3)
    }
    /// How much it wants for bread, 0 to 1.
    pub(super) fn lean(&self, t: usize) -> f32 {
        (1.3 - self.bread(t) / STORE_DAYS).clamp(0.0, 1.0)
    }
    /// Is there trouble on its roads?
    pub(super) fn beset(&self, t: usize) -> bool {
        (self.troubles.iter())
            .any(|x| (x.key.1 == t || x.key.2 == t) && x.kind().roads != Roads::Open)
    }
    /// How likely each move is by the town's own needs, and by who rules it.
    fn own(&self, t: usize) -> Odds {
        let (rich, lean) = (self.wealth(t), self.lean(t));
        let (ill, near) = (self.ill(t) > 0.0, self.fever_near(t));
        let mut o = [4.0, 0.8, 0.3, 0.4, 0.7, 0.4, 0.4, 0.5, 0.0, 0.15];
        o[QUARANTINE] += if near { 3.0 } else { 0.0 } + if ill { 1.5 } else { 0.0 };
        o[PHYSIC] += if ill {
            5.0
        } else if near {
            2.0
        } else {
            0.0
        };
        o[GUARDS] += if self.beset(t) { 2.5 } else { 0.0 };
        o[GRANARY] += 5.0 * lean;
        o[FIELDS] += 2.5 * lean;
        o[FEAST] += (rich - 1.1).clamp(0.0, 1.0) * 2.5;
        o[TOLLS] += (0.8 - rich).clamp(0.0, 1.0) * 5.0;
        o[FREE] += (rich - 1.2).clamp(0.0, 1.0) * 1.5;
        for (m, v) in o.iter_mut().enumerate() {
            *v *= self.liked(t, m);
        }
        o
    }
    /// The councils that sit today settle on something: what is told of it.
    pub(super) fn sit(&mut self) -> Vec<Told> {
        let mut out = vec![];
        let day = self.day;
        for t in (0..TOWNS).filter(|&t| there(t) && Self::sits(t, day)) {
            let heard = self.advice[t].take().filter(|a| a.0 == self.day);
            let mut odds = heard.map_or_else(|| self.own(t), |a| a.1);
            // (and somebody may have talked it into something: `plea.rs`)
            let mut told = None;
            match self.heeds(t) {
                Some(plea::Ask::Move(m)) => {
                    odds = [0.0; N_MOVES];
                    odds[m] = 1.0;
                }
                Some(plea::Ask::Envoy(k, o)) => told = Some((k, o)),
                None => {}
            }
            for (m, o) in odds.iter_mut().enumerate() {
                if !self.may(t, m) {
                    *o = 0.0;
                }
            }
            let lot = crate::world::hash(self.day as i32, 900 + t as i32, self.seed ^ 0x0c00_0c11);
            let on = draw(&odds, lot);
            let was = self.seats[t].on;
            self.seats[t] = Seat {
                on,
                until: self.day + SIT,
                advised: heard.is_some(),
            };
            if on != was && on != WAIT {
                let why = self.why(t, on);
                self.note(t, What::Settled(on), 0, why);
                let s = MOVES[on].comes.replace("{t}", &name(t));
                out.push((region_of(t), cap(&s)));
            }
            out.extend(self.send_envoy(t, told));
        }
        out
    }
    /// What a day of it costs, and what it does for the people.
    pub(super) fn sat(&mut self) {
        for t in (0..TOWNS).filter(|&t| there(t)) {
            let on = self.council(t);
            // (little enough: most of what a council pays out is spent again
            // in the same street)
            self.towns[t].gold -= MOVES[on].cost * book().par[t];
            if on == FEAST {
                let full = self.full(t);
                let w = &mut self.towns[t];
                w.people = (w.people + 0.003).min(full).max(w.people);
                if let Some(k) = t.checked_sub(FOUNDED) {
                    self.fortune(k, 0.15);
                }
            }
        }
    }
    /// How many times the usual the town makes of good `g`, for its council.
    pub(super) fn made_more(&self, t: usize, g: usize) -> f32 {
        match self.council(t) {
            FIELDS if g == GRAIN => 1.12,
            WORKS if g != GRAIN => 1.12,
            PHYSIC if g == POTIONS => 1.25,
            _ => 1.0,
        }
    }
    /// And how many times the usual it asks for.
    pub(super) fn asked_more(&self, t: usize, g: usize) -> f32 {
        match self.council(t) {
            FEAST if matches!(g, GRAIN | WINE | TEA) => 1.1,
            _ => 1.0,
        }
    }
    /// How full a store the town would like, in times the usual.
    pub(super) fn laid_by(&self, t: usize, g: usize) -> f32 {
        if g == GRAIN && self.council(t) == GRANARY {
            1.5
        } else if matches!(g, POTIONS | HERBS) && self.council(t) == PHYSIC {
            2.0
        } else {
            1.0
        }
    }
    /// What the tolls of both towns make of the cost of the road.
    pub(super) fn toll(&self, a: usize, b: usize) -> f32 {
        let at = |t: usize| match self.council(t) {
            TOLLS => 1.25,
            FREE => 0.8,
            QUARANTINE => 1.4,
            _ => 1.0,
        };
        at(a) * at(b) * self.between(a, b)
    }
    /// How likely robbers are on the road between two towns, of the usual.
    pub fn watched(&self, a: usize, b: usize) -> f32 {
        let on = [a, b].iter().any(|&t| self.council(t) == GUARDS);
        if on {
            0.35
        } else {
            1.0
        }
    }
    /// What they say of it in the street.
    pub fn council_said(&self, t: usize) -> Option<&'static str> {
        let s = self.seats[t];
        (self.day < s.until).then_some(MOVES[s.on].say)
    }

    // ------------------------------------------------------ the server

    /// What the decision server is to be asked: how each town stands whose
    /// council sits tomorrow, as JSON. Once for each day; None when there is
    /// nothing to ask.
    pub fn ask(&mut self) -> Option<String> {
        let day = self.day + 1;
        if self.asked == day {
            return None;
        }
        self.asked = day;
        let q = crate::ui::esc;
        let list = |v: Vec<String>| {
            let v: Vec<String> = v.iter().map(|s| q(s)).collect();
            format!("[{}]", v.join(","))
        };
        let b = book();
        let sitting: Vec<usize> = (0..TOWNS)
            .filter(|&t| there(t) && Self::sits(t, day))
            .collect();
        let towns: Vec<String> = (sitting.into_iter())
            .map(|t| {
                let polity = self.ask_polity(t, day);
                let w = &self.towns[t];
                let goods = |f: &dyn Fn(usize) -> bool| {
                    list(
                        (0..GOODS)
                            .filter(|&g| deals(t, g) && made_in(region_of(t), g) && f(g))
                            .map(|g| GOOD_NAMES[g].to_string())
                            .collect(),
                    )
                };
                let dear = goods(&|g| w.price[g] / b.cost[t][g] >= 1.4);
                let cheap = goods(&|g| w.price[g] / b.cost[t][g] <= 0.75);
                let makes = goods(&|g| b.cap[t][g] >= 1.0);
                let woes: Vec<String> = (self.troubles.iter())
                    .filter(|x| x.key.1 == t || x.key.2 == t)
                    .map(|x| x.told(x.kind().name))
                    .collect();
                let may = (0..N_MOVES).filter(|&m| self.may(t, m));
                format!(
                    "{{\"id\":{t},\"name\":{},\"purse\":{:.0},\"people\":{:.0},\"bread\":{:.1},\
                     \"makes\":{makes},\"dear\":{dear},\"cheap\":{cheap},\"troubles\":{},\
                     \"last\":\"{}\",\"may\":{}{polity}}}",
                    q(&name(t)),
                    self.wealth(t) * 100.0,
                    w.people * 100.0,
                    self.bread(t),
                    list(woes),
                    MOVES[self.seats[t].on].id,
                    list(may.map(|m| MOVES[m].id.to_string()).collect()),
                )
            })
            .collect();
        (!towns.is_empty()).then(|| format!("{{\"day\":{day},\"towns\":[{}]}}", towns.join(",")))
    }
    /// What it answered: `day;town:move=0.4,move=0.2;…`, and `etown:pact=0.4,…` of
    /// its neighbour. How many answers were of use. (What is not to be made sense of, or comes too late, is let
    /// be.)
    pub fn hear(&mut self, s: &str) -> usize {
        let mut p = s.trim().split(';');
        let day = p.next().and_then(|d| d.parse::<i64>().ok());
        let Some(day) = day.filter(|&d| d > self.day && d <= self.day + SIT) else {
            return 0;
        };
        let mut n = 0;
        for one in p {
            let Some((t, of)) = one.split_once(':') else {
                continue;
            };
            let (envoy, t) = t.strip_prefix('e').map_or((false, t), |t| (true, t));
            let t = t.parse::<usize>().ok().filter(|&t| t < TOWNS && there(t));
            let Some(t) = t.filter(|&t| Self::sits(t, day)) else {
                continue;
            };
            if envoy {
                n += self.hear_envoy(t, day, of) as usize;
                continue;
            }
            let mut odds: Odds = [0.0; N_MOVES];
            for (id, v) in of.split(',').filter_map(|x| x.split_once('=')) {
                let m = MOVES.iter().position(|m| m.id == id);
                let v = v.parse::<f32>().ok().filter(|v| v.is_finite());
                if let (Some(m), Some(v)) = (m, v) {
                    odds[m] = v.clamp(0.0, 1.0);
                }
            }
            if odds.iter().sum::<f32>() > 0.01 {
                self.advice[t] = Some((day, odds));
                n += 1;
            }
        }
        n
    }
    /// The councils, for the console.
    pub fn councils(&self, of: impl Fn(usize) -> bool) -> String {
        let row = |t: usize| {
            let s = self.seats[t];
            if self.day >= s.until {
                return format!("{} has not sat yet", cap(&name(t)));
            }
            format!(
                "{} {} · {} days more · by {}",
                cap(&name(t)),
                MOVES[s.on].name,
                s.until - self.day,
                if s.advised { "the server" } else { "the dice" }
            )
        };
        let v: Vec<String> = (0..TOWNS).filter(|&t| there(t) && of(t)).map(row).collect();
        v.join("\n")
    }

    pub(super) fn seats_kept(&self) -> String {
        let one = |k: usize| {
            let s = self.seats[kept_town(k)];
            if s.until <= self.day {
                return String::new();
            }
            format!("{},{},{}", MOVES[s.on].id, s.until, s.advised as u8)
        };
        (0..TOWNS).map(one).collect::<Vec<_>>().join(";")
    }
    pub(super) fn seats_from(s: &str, day: i64) -> [Seat; TOWNS] {
        let mut out = [Seat::NONE; TOWNS];
        for (k, one) in s.split(';').take(TOWNS).enumerate() {
            let v: Vec<&str> = one.split(',').collect();
            let [id, until, by] = v[..] else { continue };
            let on = MOVES.iter().position(|m| m.id == id);
            if let (Some(on), Ok(until)) = (on, until.parse::<i64>()) {
                out[kept_town(k)] = Seat {
                    on,
                    until: until.min(day + SIT),
                    advised: by == "1",
                };
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever every council settles on, and goes on settling on for years,
    /// nobody is ruined by it: a server that answers nonsense does no harm.
    #[test]
    fn no_council_can_ruin_a_town() {
        for m in 0..=N_MOVES {
            let mut e = Economy::new(0);
            e.seed = 7;
            let mut taken = 0;
            for _ in 0..1500 {
                e.day += 1;
                for t in 0..TOWNS {
                    let mut odds = [0.0; N_MOVES];
                    // (and once with a move after another)
                    odds[(m < N_MOVES)
                        .then_some(m)
                        .unwrap_or((e.day / SIT) as usize % N_MOVES)] = 1.0;
                    e.advice[t] = Some((e.day, odds));
                }
                // (and the neighbours are dealt with as foolishly)
                for t in 0..TOWNS {
                    let near = e.neighbours(t);
                    if !near.is_empty() {
                        let o = near[e.day as usize % near.len()];
                        let mut odds = [0.0; super::super::polity::N_ENVOYS];
                        odds[(m + e.day as usize / 40) % odds.len()] = 1.0;
                        e.polity.advice[t] = Some((e.day, o, odds));
                    }
                }
                e.politics();
                e.sit();
                e.step();
                e.sat();
                for t in (0..TOWNS).filter(|&t| there(t)) {
                    taken += (e.council(t) == m) as usize;
                    let w = &e.towns[t];
                    let id = MOVES.get(m).map_or("all", |m| m.id);
                    // (some of what they are told here is to make war)
                    assert!(w.people > 0.65, "{id}: {}", e.table(Some(t)));
                    assert!(e.wealth(t) > -0.45, "{id}: {}", e.table(Some(t)));
                    for g in 0..GOODS {
                        let k = w.price[g] / book().cost[t][g];
                        assert!((0.38..=3.02).contains(&k), "{id}: {}", e.table(Some(t)));
                    }
                }
            }
            assert!(m >= QUARANTINE || taken > 5000, "{m}: {taken}");
        }
    }

    #[test]
    fn left_to_the_dice_they_settle_on_this_and_that() {
        let mut e = Economy::new(0);
        e.seed = 41;
        let mut n = [0; N_MOVES];
        let mut told = 0;
        for day in 1..=1000 {
            told += e.run_to(day).len();
            for t in (0..TOWNS).filter(|&t| there(t) && Economy::sits(t, day)) {
                assert!(!e.seats[t].advised && e.seats[t].until == day + SIT);
                n[e.seats[t].on] += 1;
            }
        }
        println!("{n:?}");
        // (gates are shut only when there is a fever about)
        assert!(n[QUARANTINE] > 12, "{n:?}");
        assert!((0..N_MOVES).all(|m| m == QUARANTINE || n[m] > 60), "{n:?}");
        assert!(n[WAIT] * 10 > n.iter().sum::<i32>() * 2, "{n:?}");
        assert!(told > 0);
    }

    #[test]
    fn the_server_is_asked_a_day_ahead_and_late_answers_let_be() {
        let mut e = Economy::new(0);
        e.run_to(10);
        let q = e.ask().unwrap();
        assert!(q.starts_with("{\"day\":11,\"towns\":[{\"id\":"), "{q}");
        assert!(q.contains("\"may\":[\"wait\""));
        assert!(e.ask().is_none(), "asked twice");
        let t = (0..TOWNS)
            .find(|&t| there(t) && Economy::sits(t, 11))
            .unwrap();
        // nonsense, another day's, and a town that does not sit
        assert_eq!(e.hear("what?"), 0);
        assert_eq!(e.hear(&format!("10;{t}:feast=1")), 0);
        assert_eq!(
            e.hear(&format!("11;{}:feast=1;99:feast=1;{t}:gold=1", t + 1)),
            0
        );
        assert_eq!(e.hear(&format!("11;{t}:feast=NaN,guards=0")), 0);
        assert_eq!(e.hear(&format!("11;{t}:granary=0.9,nothing=4")), 1);
        e.run_to(11);
        assert_eq!((e.council(t), e.seats[t].advised), (GRANARY, true));
        assert!(e.councils(|o| o == t).ends_with("by the server"));
        // kept, and taken up again
        assert_eq!(Economy::load(&e.save()).unwrap().seats, e.seats);
        // and with no answer the next time, the dice
        e.run_to(11 + SIT);
        assert!(!e.seats[t].advised && e.seats[t].until == 11 + 2 * SIT);
    }

    /// The server speaks of the same moves.
    #[test]
    fn the_server_knows_every_move() {
        let s = include_str!("../../server/src/index.js");
        for m in &MOVES {
            assert!(s.contains(&format!("\n  {}: '", m.id)), "{}", m.id);
        }
    }
}
