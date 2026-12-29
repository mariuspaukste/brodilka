//! When two towns cannot bear one another any longer.
//!
//! A council may declare **war** on a neighbour it hates (`polity.rs`: the dice,
//! or the decision server, among its other dealings). From then on nothing but
//! bread goes between the two, and every few days there is a **raid**: who has
//! the better of it is drawn by how strong each is (`strength`: hands, bread,
//! money, how much the Shields have of the council, guards; and nobody fights in
//! a fever). Whoever has the worse of it loses stores and money, and people: they
//! are **refugees** in a third town for a while.
//!
//! It ends in one of three ways: the councils tire of it, or are talked out of
//! it; or one of them wins outright (`War::score` at 1 or -1), and then it
//! **holds** the other. A town that is held pays tribute, is ruled by its lord's
//! ruling house, and has no dealings of its own. It is not held for good: every
//! day there is a little more **unrest**, more when it is hungry, less when its
//! lord is strong; and in the end it **rises**, and is free.
//!
//! The elves do not make war, nor do towns founded in the studio. What the
//! player may do in one is in `game/wars.rs`.
use super::council::*;
use super::polity::{What, EMBARGO, SHIELDS};
use super::*;
use crate::world::hash;

/// a raid on so many of the days
const RAIDS: f32 = 0.38;
/// how much of a victory a raid is
const BLOW: (f32, f32) = (0.2, 0.16);
/// nobody makes an end of it before, and then more and more are for it
const TIRED: i64 = 14;
/// fewer than this do not flee: somebody has to milk the goat
const STAY: f32 = 0.7;
/// the most towns one can hold
const HOLDS: usize = 3;
/// how long refugees are to be seen, and how long a spy keeps away
const SHELTER: i64 = 12;
pub const SPY_AGAIN: i64 = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct War {
    /// who declared it, and on whom
    pub a: usize,
    pub b: usize,
    /// 1: `a` has won; -1: `b` has
    pub score: f32,
    pub since: i64,
}
impl War {
    /// How it goes for one of the two, -1 to 1.
    pub fn goes(&self, t: usize) -> f32 {
        if t == self.a {
            self.score
        } else {
            -self.score
        }
    }
    pub fn foe(&self, t: usize) -> usize {
        if t == self.a {
            self.b
        } else {
            self.a
        }
    }
}
/// What the player has undertaken for a town.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    /// to carry its terms to the other
    Terms,
    /// to bring something past the guards of the other
    Crate,
    /// to see how strong the other is, and come and tell
    Spy,
}
const TASKS: [(&str, Task); 3] = [
    ("terms", Task::Terms),
    ("crate", Task::Crate),
    ("spy", Task::Spy),
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Errand {
    pub task: Task,
    pub from: usize,
    pub to: usize,
    pub day: i64,
    /// (a spy: it has been seen, and is to be told of)
    pub seen: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Strife {
    pub wars: Vec<War>,
    /// who holds each town (`TOWNS`: nobody), and how near it is to rising
    pub lord: [usize; TOWNS],
    pub unrest: [f32; TOWNS],
    /// until when there are refugees there; the last day a spy was caught
    pub shelter: [i64; TOWNS],
    pub caught: [i64; TOWNS],
    /// the player: whose side, and against whom; the last day of a fight; and
    /// what is to be done
    pub side: Option<(usize, usize)>,
    pub fought: i64,
    /// the last day a town gave one something to do: once a day is enough
    pub asked: i64,
    pub errand: Option<Errand>,
}
const LONG_AGO: i64 = -1_000_000;
impl Strife {
    pub fn new() -> Strife {
        Strife {
            wars: vec![],
            lord: [TOWNS; TOWNS],
            unrest: [0.0; TOWNS],
            shelter: [LONG_AGO; TOWNS],
            caught: [LONG_AGO; TOWNS],
            side: None,
            fought: LONG_AGO,
            asked: LONG_AGO,
            errand: None,
        }
    }
    pub(super) fn shift(&mut self, on: i64) {
        for w in &mut self.wars {
            w.since -= on;
        }
        for d in self.shelter.iter_mut().chain(&mut self.caught) {
            *d -= on;
        }
        self.fought -= on;
        self.asked -= on;
        if let Some(e) = &mut self.errand {
            e.day -= on;
        }
    }
}

const DECLARED: [&str; 4] = [
    "{t} has declared war on {o}. The letter had a spelling mistake in it, and {o} has sent it back corrected.",
    "It is war between {t} and {o}. They are taking the bells down, to make something else of them.",
    "{t} has declared war on {o}. Everybody was in the street, singing; and then they went in, and counted their sons.",
    "War, between {t} and {o}. Nobody can say any longer what was the first thing.",
];
const RAID: [&str; 6] = [
    "Men out of {t} have been in the fields of {o}, with torches. The corn was nearly in.",
    "They met on the road, {t} and {o}. {t} has the road.",
    "{t} has burnt a mill of {o}. One could read by it, in {t}.",
    "The men of {o} went out singing against {t}. They have come home one at a time.",
    "{t} has taken the cattle of {o}, and the boy who was minding them.",
    "There was fighting at the ford between {t} and {o}. {o} is asking for its dead back.",
];

impl Economy {
    pub fn strife(&self) -> &Strife {
        &self.polity.strife
    }
    /// The war a town is in.
    pub fn war_of(&self, t: usize) -> Option<War> {
        (self.polity.strife.wars.iter().copied()).find(|w| w.a == t || w.b == t)
    }
    /// Who holds it.
    pub fn lord_of(&self, t: usize) -> Option<usize> {
        Some(self.polity.strife.lord[t]).filter(|&l| l < TOWNS)
    }
    pub fn held_by(&self, l: usize) -> Vec<usize> {
        (0..TOWNS)
            .filter(|&t| self.polity.strife.lord[t] == l)
            .collect()
    }
    /// Would it ever make war at all?
    fn warlike(&self, t: usize) -> bool {
        t < FOUNDED && land_of(t) != ELVES && self.lord_of(t).is_none()
    }
    /// How strong it is in the field.
    pub fn strength(&self, t: usize) -> f32 {
        let guards = self.council(t) == GUARDS;
        book().hands[t] / 50.0
            * self.towns[t].people
            * (0.6 + 0.4 * self.wealth(t).clamp(0.0, 1.5))
            * (0.7 + 1.2 * self.polity.halls[t].part[SHIELDS])
            * (1.0 - self.ill(t))
            * if guards { 1.2 } else { 1.0 }
            * if self.bread(t) < 2.0 { 0.7 } else { 1.0 }
    }
    /// May `t` declare war on `o`?
    pub(super) fn may_war(&self, t: usize, o: usize) -> bool {
        // (it begins with a shut gate; or else with a very great hatred)
        let feel = self.feeling(t, o);
        (feel < -0.3 && self.tie(t, o) == EMBARGO || feel < -0.7)
            && [t, o]
                .iter()
                .all(|&x| self.warlike(x) && self.war_of(x).is_none())
            && self.held_by(t).len() < HOLDS
            && self.lean(t) < 0.6
            && self.ill(t) == 0.0
    }
    pub(super) fn declare(&mut self, t: usize, o: usize) -> Told {
        self.polity
            .ties
            .retain(|x| !((x.a, x.b) == (t, o) || (x.b, x.a) == (t, o)));
        self.polity.strife.wars.push(War {
            a: t,
            b: o,
            score: 0.0,
            since: self.day,
        });
        self.note(t, What::War, o, 0);
        self.note(o, What::War, t, 0);
        let k = (hash(self.day as i32, t as i32, 0xdec1) * 4.0) as usize % DECLARED.len();
        (region_of(t), polity::two(DECLARED[k], t, o))
    }
    /// They have had enough, both of them.
    pub fn make_peace(&mut self, t: usize) -> Option<Told> {
        let k = (self.polity.strife.wars.iter()).position(|w| w.a == t || w.b == t)?;
        let w = self.polity.strife.wars.remove(k);
        self.war_done(w);
        // (they do not love one another for it)
        let now = self.feeling(w.a, w.b);
        self.warm(w.a, w.b, -0.1 - now);
        self.note(w.a, What::Peace, w.b, 0);
        self.note(w.b, What::Peace, w.a, 0);
        let s = "There is peace between {t} and {o}. Each has told its own people that it won.";
        Some((region_of(w.a), polity::two(s, w.a, w.b)))
    }
    /// Nobody is sworn to a side of it any more, nor has anything to carry.
    fn war_done(&mut self, w: War) {
        let s = &mut self.polity.strife;
        let of = |a: usize, b: usize| (a, b) == (w.a, w.b) || (b, a) == (w.a, w.b);
        s.side = s.side.filter(|x| !of(x.0, x.1));
        s.errand = (s.errand).filter(|e| !(e.task != Task::Crate && of(e.from, e.to)));
    }
    /// Town `t` holds `o` from now on.
    pub(super) fn conquer(&mut self, t: usize, o: usize) -> Told {
        for x in self.held_by(o) {
            self.polity.strife.lord[x] = TOWNS;
        }
        self.polity.ties.retain(|x| x.a != o && x.b != o);
        self.polity.strife.lord[o] = t;
        self.polity.strife.unrest[o] = 0.0;
        self.polity.halls[o].rules = self.polity.halls[t].rules;
        self.polity.halls[o].since = self.day;
        let now = self.feeling(t, o);
        self.warm(t, o, -0.6 - now);
        self.note(t, What::Holds, o, 0);
        self.note(o, What::Held, t, 0);
        let s = "{o} has fallen to {t}. There is a new banner in the square, and somebody has been told to look pleased.";
        (region_of(t), polity::two(s, t, o))
    }
    /// It goes better for `side` by so much: what is told, if that ends it.
    pub fn push_war(&mut self, side: usize, by: f32) -> Option<Told> {
        let k = (self.polity.strife.wars.iter()).position(|w| w.a == side || w.b == side)?;
        let w = &mut self.polity.strife.wars[k];
        w.score += if w.a == side { by } else { -by };
        let w = *w;
        if w.score.abs() < 1.0 {
            return None;
        }
        self.polity.strife.wars.remove(k);
        self.war_done(w);
        let (won, lost) = if w.score > 0.0 {
            (w.a, w.b)
        } else {
            (w.b, w.a)
        };
        Some(self.conquer(won, lost))
    }
    fn raid(&mut self, w: War) -> Vec<Told> {
        let lot = |s: i32| {
            hash(
                self.day as i32,
                (w.a * TOWNS + w.b) as i32 * 8 + s,
                self.seed ^ 0x3a1d,
            )
        };
        let (p, q) = (self.strength(w.a), self.strength(w.b));
        let (t, o) = if lot(1) < p / (p + q).max(1e-3) {
            (w.a, w.b)
        } else {
            (w.b, w.a)
        };
        let blow = BLOW.0 + BLOW.1 * lot(2);
        let line = RAID[(lot(3) * RAID.len() as f32) as usize % RAID.len()];
        let burnt = (lot(4) * GOODS as f32) as usize % GOODS;
        let par = book().par[o];
        let x = &mut self.towns[o];
        x.store[GRAIN] *= 0.95;
        x.store[burnt] *= 0.7;
        x.gold -= 0.02 * par;
        let flee = 0.025f32.min(x.people - STAY).max(0.0);
        x.people -= flee;
        self.towns[t].gold += 0.01 * par;
        self.note(t, What::Raids, o, 0);
        self.note(o, What::Raided, t, 0);
        let mut out = vec![(region_of(t), polity::two(line, t, o))];
        // where do they go? to whoever thinks best of them
        let to = (self.neighbours(o).into_iter())
            .filter(|&n| n != t && self.war_of(n).is_none())
            .max_by(|&a, &b| self.feeling(o, a).total_cmp(&self.feeling(o, b)));
        if let Some(n) = to.filter(|_| flee > 0.0) {
            let full = self.full(n);
            self.towns[n].people =
                (self.towns[n].people + flee).min(full.max(self.towns[n].people));
            let store = &mut self.towns[n].store[GRAIN];
            *store -= (0.4 * book().want[n][GRAIN]).min(*store * 0.1);
            if self.polity.strife.shelter[n] <= self.day {
                self.note(n, What::Refugees, o, 0);
                let s = "People have come to {t} out of {o}, with what they could carry. One had brought a door.";
                out.push((region_of(n), polity::two(s, n, o)));
            }
            self.polity.strife.shelter[n] = self.day + SHELTER;
        }
        out.extend(self.push_war(t, blow));
        out
    }
    /// A day of all the wars, and of those who are held.
    pub(super) fn warfare(&mut self) -> Vec<Told> {
        let mut out = vec![];
        for w in self.polity.strife.wars.clone() {
            let lot = |s: i32| {
                hash(
                    self.day as i32,
                    (w.a * TOWNS + w.b) as i32 * 8 + s,
                    self.seed ^ 0x3a1d,
                )
            };
            let days = self.day - w.since;
            if days > TIRED && lot(5) < 0.012 + 0.0016 * (days - TIRED) as f32 {
                out.extend(self.make_peace(w.a));
            } else if days > 1 && lot(0) < RAIDS {
                out.extend(self.raid(w));
            }
        }
        for t in 0..FOUNDED {
            let Some(l) = self.lord_of(t) else { continue };
            // tribute, while there is anything to pay it out of
            if self.wealth(t) > 0.1 {
                let n = 0.004 * book().par[t];
                self.towns[t].gold -= n;
                self.towns[l].gold += n;
            }
            let ratio = (self.strength(l) / self.strength(t).max(0.05)).clamp(0.0, 2.0);
            let mut by = 0.022 - 0.006 * ratio + 0.02 * self.lean(t);
            if self.ill(l) > 0.0 || self.war_of(l).is_some() {
                by += 0.012;
            }
            self.polity.halls[t].rules = self.polity.halls[l].rules;
            self.polity.strife.unrest[t] += by;
            if self.polity.strife.unrest[t] >= 1.0 {
                out.push(self.rise(t));
            }
        }
        // (what one has undertaken is not waited for for ever)
        let s = &mut self.polity.strife;
        s.errand = s.errand.filter(|e| self.day - e.day < 20);
        out
    }
    /// It is free again.
    pub(super) fn rise(&mut self, t: usize) -> Told {
        let l = std::mem::replace(&mut self.polity.strife.lord[t], TOWNS);
        self.polity.strife.unrest[t] = 0.0;
        self.polity.halls[t].since = self.day;
        self.note(t, What::Rises, l, 0);
        self.note(l, What::Loses, t, 0);
        let now = self.feeling(t, l);
        self.warm(t, l, -0.35 - now);
        let s = "{t} has risen against {o}, and is its own again. The governor went out by the window; he had been given the choice.";
        (region_of(t), polity::two(s, t, l))
    }
    /// The council of `to` hears the other's terms: does it take them?
    pub fn hears_terms(&mut self, to: usize, lot: f32) -> Option<Told> {
        let w = self.war_of(to)?;
        let days = (self.day - w.since) as f32;
        let p =
            0.3 + 0.02 * days - 0.5 * w.goes(to) + 0.4 * self.lean(to) + 0.3 * self.standing(to)
                - 0.6 * (self.polity.halls[to].part[SHIELDS] - 0.25);
        if lot < p.clamp(0.1, 0.95) {
            self.make_peace(to)
        } else {
            None
        }
    }
    /// How it goes, for someone to say of town `t`.
    pub fn war_said(&self, t: usize) -> Option<String> {
        if let Some(w) = self.war_of(t) {
            let how = match w.goes(t) {
                v if v > 0.5 => "One more push, they say. They have said it before.",
                v if v > 0.15 => "It goes well; one hears less singing than one would think.",
                v if v > -0.15 => "Neither side has moved the other by a hedge.",
                v if v > -0.5 => "It goes badly.",
                _ => "They are burying the silver.",
            };
            return Some(polity::two(
                &format!(
                    "{{t}} has been at war with {{o}} for {} days. {how}",
                    (self.day - w.since).max(1)
                ),
                t,
                w.foe(t),
            ));
        }
        if let Some(l) = self.lord_of(t) {
            let how = match self.polity.strife.unrest[t] {
                u if u > 0.75 => "At night somebody writes on the walls, and spells it properly.",
                u if u > 0.4 => "People stop talking when the governor goes by.",
                _ => "People keep their eyes down.",
            };
            return Some(polity::two(
                &format!("{{t}} is held by {{o}}, and pays for it. {how}"),
                t,
                l,
            ));
        }
        let held: Vec<String> = self.held_by(t).into_iter().map(name).collect();
        (!held.is_empty()).then(|| format!("{} holds {}.", cap(&name(t)), held.join(" and ")))
    }

    // --------------------------------------------------------- the save

    pub(super) fn strife_kept(&self) -> String {
        let s = &self.polity.strife;
        let wars: Vec<String> = (s.wars.iter())
            .map(|w| {
                format!(
                    "{},{},{:.4},{}",
                    kept_as(w.a),
                    kept_as(w.b),
                    w.score,
                    w.since
                )
            })
            .collect();
        let of = |f: &dyn Fn(usize) -> Option<String>| {
            let v: Vec<String> = (0..TOWNS)
                .filter_map(|t| Some(format!("{},{}", kept_as(t), f(t)?)))
                .collect();
            v.join(";")
        };
        let lords = of(&|t| {
            self.lord_of(t)
                .map(|l| format!("{},{:.4}", kept_as(l), s.unrest[t]))
        });
        let days = of(&|t| {
            (s.shelter[t] > LONG_AGO / 2 || s.caught[t] > LONG_AGO / 2)
                .then(|| format!("{},{}", s.shelter[t], s.caught[t]))
        });
        let side = s.side.map_or(String::new(), |(a, b)| {
            format!("{},{}", kept_as(a), kept_as(b))
        });
        let errand = s.errand.map_or(String::new(), |e| {
            let id = TASKS.iter().find(|x| x.1 == e.task).map_or("", |x| x.0);
            format!(
                "{id},{},{},{},{}",
                kept_as(e.from),
                kept_as(e.to),
                e.day,
                e.seen as u8
            )
        });
        format!(
            "{}/{lords}/{days}/{side}/{}/{errand}",
            wars.join(";"),
            format!("{},{}", s.fought, s.asked)
        )
    }
    pub(super) fn strife_from(s: &str) -> Strife {
        let mut out = Strife::new();
        let mut p = s.split('/');
        let mut next = || p.next().unwrap_or("");
        let town = |s: &str| {
            (s.parse::<usize>().ok())
                .map(kept_town)
                .filter(|&t| t < TOWNS)
        };
        let num = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite());
        for one in next().split(';') {
            let v: Vec<&str> = one.split(',').collect();
            if let [a, b, score, since] = v[..] {
                if let (Some(a), Some(b), Some(s), Ok(since)) =
                    (town(a), town(b), num(score), since.parse())
                {
                    out.wars.push(War {
                        a,
                        b,
                        score: s.clamp(-0.99, 0.99),
                        since,
                    });
                }
            }
        }
        for one in next().split(';') {
            let v: Vec<&str> = one.split(',').collect();
            if let [t, l, u] = v[..] {
                if let (Some(t), Some(l), Some(u)) = (town(t), town(l), num(u)) {
                    if t != l {
                        (out.lord[t], out.unrest[t]) = (l, u.clamp(0.0, 1.0));
                    }
                }
            }
        }
        for one in next().split(';') {
            let v: Vec<&str> = one.split(',').collect();
            if let [t, a, b] = v[..] {
                if let (Some(t), Ok(a), Ok(b)) = (town(t), a.parse(), b.parse()) {
                    (out.shelter[t], out.caught[t]) = (a, b);
                }
            }
        }
        out.side = (next().split_once(',')).and_then(|(a, b)| Some((town(a)?, town(b)?)));
        // (a save from the first day of wars has only the one)
        let days = next();
        let (fought, asked) = days.split_once(',').unwrap_or((days, ""));
        out.fought = fought.parse().unwrap_or(LONG_AGO);
        out.asked = asked.parse().unwrap_or(LONG_AGO);
        let v: Vec<&str> = next().split(',').collect();
        if let [id, a, b, day, seen] = v[..] {
            let task = TASKS.iter().find(|x| x.0 == id).map(|x| x.1);
            if let (Some(task), Some(from), Some(to), Ok(day)) =
                (task, town(a), town(b), day.parse())
            {
                out.errand = Some(Errand {
                    task,
                    from,
                    to,
                    day,
                    seen: seen == "1",
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_wars_and_they_end_and_nobody_is_held_for_ever() {
        for seed in [3, 1997] {
            let mut e = Economy::new(0);
            e.seed = seed;
            let (mut begun, mut at_war, mut held, mut falls, mut longest, mut worst) =
                (0, 0, 0, 0, 0, 1.0f32);
            let mut since = [0i64; TOWNS];
            let mut was: (usize, [usize; TOWNS]) = (0, [TOWNS; TOWNS]);
            let n = 6000;
            for day in 1..=n {
                e.run_to(day);
                let s = e.strife();
                begun += s.wars.iter().filter(|w| w.since == day).count();
                at_war += s.wars.len();
                was.0 = s.wars.len();
                for t in 0..TOWNS {
                    let l = s.lord[t];
                    if l < TOWNS {
                        held += 1;
                        if was.1[t] == TOWNS {
                            falls += 1;
                            since[t] = day;
                        }
                        longest = longest.max(day - since[t]);
                        assert!(e.lord_of(l).is_none() && e.war_of(t).is_none());
                        assert_eq!(e.polity.halls[t].rules, e.polity.halls[l].rules);
                    }
                    if there(t) {
                        worst = worst.min(e.towns[t].people);
                    }
                }
                for w in &s.wars {
                    assert!(land_of(w.a) != ELVES && land_of(w.b) != ELVES && w.a < FOUNDED);
                    assert!(day - w.since < 150, "{w:?} {day}");
                }
                was.1 = s.lord;
            }
            println!("{seed}: {begun} wars, {:.2} at a time; {falls} towns fell, {:.2} held at a time, the longest {longest} days; worst {worst}", at_war as f32 / n as f32, held as f32 / n as f32);
            assert!(
                (n as usize / 200..n as usize / 15).contains(&begun),
                "{begun}"
            );
            assert!(
                falls * 10 > begun && falls * 10 < begun * 8,
                "{falls} of {begun}"
            );
            assert!(longest < 300 && worst > 0.5);
        }
    }

    #[test]
    fn a_war_shuts_the_road_to_all_but_bread_and_the_loser_is_held_and_rises() {
        let mut e = Economy::new(0);
        e.declare(SURYA, KANAK);
        assert_eq!(e.tie(KANAK, SURYA), polity::WAR);
        for _ in 0..6 {
            e.day += 1;
            e.step();
            let goes = |l: &&Load| {
                l.sent == e.day && matches!((l.from, l.to), (SURYA, KANAK) | (KANAK, SURYA))
            };
            assert!(e.road.iter().filter(goes).all(|l| l.good == GRAIN));
        }
        let before = e.towns[KANAK].people;
        e.polity.strife.side = Some((SURYA, KANAK));
        let told = e.push_war(SURYA, 1.2).unwrap();
        assert!(told.1.contains("fallen"), "{told:?}");
        assert_eq!((e.lord_of(KANAK), e.war_of(KANAK)), (Some(SURYA), None));
        assert!(e.strife().side.is_none() && e.towns[KANAK].people == before);
        assert!(
            e.war_said(KANAK).unwrap().contains("held by")
                && e.war_said(SURYA).unwrap().contains("holds")
        );
        for _ in 0..300 {
            e.day += 1;
            e.warfare();
        }
        assert!(e.lord_of(KANAK).is_none());
        // peace, and terms
        e.declare(ROMA, OSTIA);
        e.polity.strife.errand = Some(Errand {
            task: Task::Terms,
            from: ROMA,
            to: OSTIA,
            day: e.day,
            seen: false,
        });
        assert!(e.hears_terms(OSTIA, 1.0).is_none());
        assert!(e.hears_terms(OSTIA, 0.0).unwrap().1.contains("peace"));
        assert!(e.war_of(ROMA).is_none() && e.strife().errand.is_none());
        assert!(e.feeling(ROMA, OSTIA) > -0.2);
    }

    #[test]
    fn it_is_kept_and_taken_up_again() {
        let mut e = Economy::new(0);
        e.run_to(5);
        e.declare(SURYA, KANAK);
        e.conquer(ROMA, OSTIA);
        e.polity.strife.side = Some((KANAK, SURYA));
        e.polity.strife.errand = Some(Errand {
            task: Task::Crate,
            from: TOWN,
            to: KARAK,
            day: 4,
            seen: true,
        });
        e.polity.strife.shelter[ZHURR] = 9;
        let s = e.save();
        let f = Economy::load(&s).unwrap();
        assert_eq!(f.save(), s);
        assert_eq!(f.strife(), e.strife());
        let old = s.split('|').take(13).collect::<Vec<_>>().join("|");
        assert_eq!(Economy::load(&old).unwrap().strife(), &Strife::new());
    }
}
